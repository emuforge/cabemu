//! Jaleco Field Combat hardware driver (`fcombat`).
//!
//! Hardware architecture derived from audited MAME `mame0289` `src/mame/jaleco/fcombat.cpp`
//! (BSD-3-Clause; David Haywood, Tomasz Slanina):
//! - Main CPU: Z80 at 3.328 MHz (`19.968 MHz / 6`)
//! - Audio CPU: Z80 at 3.328 MHz (`19.968 MHz / 6`)
//! - Audio: 3x YM2149 at 1.664 MHz (`19.968 MHz / 12`)
//! - Video: 320x224 (`ROT90`, ~58.04 Hz), scrolling 16x16 ROM background tilemap with terrain
//!   lookup ROM, 16x16/16x32/16x64 sprites, 8x8 foreground text layer, resistor PROM palette.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{route, ssg};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

use super::common::{
    AyRunner, DecodedGfx, GfxLayout, frame_audio_samples, put_pixel, read_pad_with_stick,
    scale_cycles,
};

/// Driver identifier registered in `cab-drivers`.
pub const DRIVER_ID: &str = "fcombat";

const MASTER_CLOCK_HZ: u64 = 19_968_000;
const CPU_CLOCK_HZ: u64 = MASTER_CLOCK_HZ / 6; // 3_328_000 Hz
const AY_CLOCK_HZ: u64 = MASTER_CLOCK_HZ / 12; // 1_664_000 Hz
const HTOTAL: u32 = 448;
const VTOTAL: u32 = 256;
const VIS_MIN_X: i32 = 96;
const VIS_MIN_Y: i32 = 16;
const VIS_W: u32 = 320;
const VIS_H: u32 = 224;
const CYCLES_PER_LINE: u64 = (HTOTAL as u64) / 2; // 224 Z80 cycles per scanline

/// Field Combat arcade board state.
pub struct FcombatDriver {
    desc: &'static RomSetDesc,
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    bgdata_rom: Vec<u8>,
    terrain_rom: Vec<u8>,
    palette_rgb: [[u8; 4]; 32],
    pen_indirect: [u8; 0x300],
    fg_gfx: DecodedGfx,
    spr_gfx: DecodedGfx,
    bg_gfx: DecodedGfx,

    main_cpu: Z80Cpu,
    audio_cpu: Z80Cpu,
    main_ram: [u8; 0x800],
    videoram: [u8; 0x800],
    spriteram: [u8; 0x100],
    audio_ram: [u8; 0x800],

    soundlatch: u8,
    cocktail_flip: u8,
    char_palette: u8,
    char_bank: u8,
    sprite_bank: u8,
    scroll_h: u8,
    scroll_v: u16,
    terrain_x: u8,
    terrain_y: u8,
    prev_coin: bool,
    cpu_speed_percent: u32,
    main_cycle_carry: u64,
    audio_cycle_carry: u64,
    audio_frac: u64,

    ay1: AyRunner,
    ay2: AyRunner,
    ay3: AyRunner,
    mixer: AudioMixer,
    fb: Framebuffer,
}

/// Constructs an [`FcombatDriver`] from a loaded ROM set and configuration.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let mut main_rom = rom_set.require_region("maincpu")?.to_vec();
    if main_rom.len() < 0x8000 {
        main_rom.resize(0x8000, 0xFF);
    }
    let mut audio_rom = rom_set.require_region("audiocpu")?.to_vec();
    if audio_rom.len() < 0x4000 {
        audio_rom.resize(0x4000, 0xFF);
    }

    // Unscramble fgtiles, sprites, and bgtiles per init_fcombat().
    let raw_fg = rom_set.require_region("fgtiles")?;
    let mut fg_rom = vec![0u8; raw_fg.len()];
    for (oldaddr, &byte) in raw_fg.iter().enumerate() {
        let newaddr = (oldaddr & 0x1F00)
            | ((oldaddr << 3) & 0x00F0)
            | ((oldaddr >> 4) & 0x000E)
            | (oldaddr & 0x0001);
        if newaddr < fg_rom.len() {
            fg_rom[newaddr] = byte;
        }
    }

    let unscramble_16x16 = |raw: &[u8]| -> Vec<u8> {
        let mut out = vec![0u8; raw.len()];
        for (oldaddr, &byte) in raw.iter().enumerate() {
            let newaddr = ((oldaddr << 1) & 0x3C00)
                | ((oldaddr >> 4) & 0x0200)
                | ((oldaddr << 4) & 0x01C0)
                | ((oldaddr >> 3) & 0x003C)
                | (oldaddr & 0xC003);
            if newaddr < out.len() {
                out[newaddr] = byte;
            }
        }
        out
    };
    let spr_rom = unscramble_16x16(rom_set.require_region("sprites")?);
    let bg_rom = unscramble_16x16(rom_set.require_region("bgtiles")?);

    let rearrange_map = |raw: &[u8]| -> Vec<u8> {
        let mut out = vec![0u8; 0x4000];
        if raw.len() >= 0x4000 {
            for row in 0..32 {
                let dst0 = row * 512;
                let src0 = row * 256;
                out[dst0..dst0 + 256].copy_from_slice(&raw[src0..src0 + 256]);
                out[dst0 + 256..dst0 + 512].copy_from_slice(&raw[src0 + 0x2000..src0 + 0x2100]);
            }
        }
        out
    };
    let bgdata_rom = rearrange_map(rom_set.require_region("bgdata")?);
    let terrain_rom = rearrange_map(rom_set.require_region("terrain")?);

    let char_layout = GfxLayout {
        width: 8,
        height: 8,
        plane_offsets: &[0, 4],
        x_offsets: &[3, 2, 1, 0, 11, 10, 9, 8],
        y_offsets: &[0, 16, 32, 48, 64, 80, 96, 112],
        char_increment: 16 * 8,
    };
    let spr_layout = GfxLayout {
        width: 16,
        height: 16,
        plane_offsets: &[0, 4],
        x_offsets: &[3, 2, 1, 0, 11, 10, 9, 8, 19, 18, 17, 16, 27, 26, 25, 24],
        y_offsets: &[0, 32, 64, 96, 128, 160, 192, 224, 256, 288, 320, 352, 384, 416, 448, 480],
        char_increment: 64 * 8,
    };
    let fg_gfx = DecodedGfx::decode(&fg_rom, &char_layout);
    let spr_gfx = DecodedGfx::decode(&spr_rom, &spr_layout);
    let bg_gfx = DecodedGfx::decode(&bg_rom, &spr_layout);

    let (palette_rgb, pen_indirect) = decode_fcombat_proms(rom_set.require_region("proms")?);

    let mut drv = FcombatDriver {
        desc: rom_set.desc,
        main_rom,
        audio_rom,
        bgdata_rom,
        terrain_rom,
        palette_rgb,
        pen_indirect,
        fg_gfx,
        spr_gfx,
        bg_gfx,
        main_cpu: crate::z80::power_on(),
        audio_cpu: crate::z80::power_on(),
        main_ram: [0; 0x800],
        videoram: [0; 0x800],
        spriteram: [0; 0x100],
        audio_ram: [0; 0x800],
        soundlatch: 0,
        cocktail_flip: 0,
        char_palette: 0,
        char_bank: 0,
        sprite_bank: 0,
        scroll_h: 0,
        scroll_v: 0,
        terrain_x: 0,
        terrain_y: 0,
        prev_coin: false,
        cpu_speed_percent: config.cpu_speed_percent,
        main_cycle_carry: 0,
        audio_cycle_carry: 0,
        audio_frac: 0,
        ay1: AyRunner::ym2149(AY_CLOCK_HZ),
        ay2: AyRunner::ym2149(AY_CLOCK_HZ),
        ay3: AyRunner::ym2149(AY_CLOCK_HZ),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        fb: Framebuffer::new(VIS_W, VIS_H),
    };
    drv.reset();
    Ok(Box::new(drv))
}

fn decode_fcombat_proms(proms: &[u8]) -> ([[u8; 4]; 32], [u8; 0x300]) {
    let rg_inv = [1.0 / 1000.0, 1.0 / 470.0, 1.0 / 220.0];
    let rg_sum = rg_inv[0] + rg_inv[1] + rg_inv[2];
    let b_inv = [1.0 / 470.0, 1.0 / 220.0];
    let b_sum = b_inv[0] + b_inv[1];

    let mut palette_rgb = [[0, 0, 0, 0xFF]; 32];
    for (i, slot) in palette_rgb.iter_mut().enumerate() {
        let v = proms.get(i).copied().unwrap_or(0);
        let r_f = (f64::from(v & 1) * rg_inv[0]
            + f64::from((v >> 1) & 1) * rg_inv[1]
            + f64::from((v >> 2) & 1) * rg_inv[2])
            * 255.0
            / rg_sum;
        let g_f = (f64::from((v >> 3) & 1) * rg_inv[0]
            + f64::from((v >> 4) & 1) * rg_inv[1]
            + f64::from((v >> 5) & 1) * rg_inv[2])
            * 255.0
            / rg_sum;
        let b_f = (f64::from((v >> 6) & 1) * b_inv[0] + f64::from((v >> 7) & 1) * b_inv[1]) * 255.0
            / b_sum;
        *slot = [
            (r_f + 0.5).clamp(0.0, 255.0) as u8,
            (g_f + 0.5).clamp(0.0, 255.0) as u8,
            (b_f + 0.5).clamp(0.0, 255.0) as u8,
            0xFF,
        ];
    }

    let mut pen_indirect = [0u8; 0x300];
    for (i, slot) in pen_indirect.iter_mut().enumerate() {
        let sw = ((i & 3) << 4) | ((i >> 2) & 0x0F);
        if i < 0x200 {
            let idx = 0x20 + ((i & 0x1C0) | sw);
            *slot = (proms.get(idx).copied().unwrap_or(0) & 0x0F) | 0x10;
        } else {
            let idx = 0x20 + ((i & 0x3C0) | sw);
            *slot = proms.get(idx).copied().unwrap_or(0) & 0x0F;
        }
    }
    (palette_rgb, pen_indirect)
}

struct MainBus<'a> {
    main_rom: &'a [u8],
    terrain_rom: &'a [u8],
    main_ram: &'a mut [u8; 0x800],
    videoram: &'a mut [u8; 0x800],
    spriteram: &'a mut [u8; 0x100],
    soundlatch: &'a mut u8,
    cocktail_flip: &'a mut u8,
    char_palette: &'a mut u8,
    char_bank: &'a mut u8,
    sprite_bank: &'a mut u8,
    scroll_h: &'a mut u8,
    scroll_v: &'a mut u16,
    terrain_x: &'a mut u8,
    terrain_y: &'a mut u8,
    p1_bits: u8,
    p2_bits: u8,
    start_bits: u8,
    dsw0: u8,
    dsw1: u8,
}

impl Z80Bus for MainBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0xC000..=0xC7FF => self.main_ram[usize::from(addr - 0xC000)],
            0xD000..=0xD7FF => self.videoram[usize::from(addr - 0xD000)],
            0xD800..=0xD8FF => self.spriteram[usize::from(addr - 0xD800)],
            0xE000 => {
                let ctrl = if (*self.cocktail_flip & 1) != 0 { self.p2_bits } else { self.p1_bits };
                (ctrl & 0x3F) | (self.start_bits & 0xC0)
            }
            0xE100 => self.dsw0,
            0xE200 => self.dsw1,
            0xE300 => {
                let wx = (usize::from(*self.terrain_x) + usize::from(*self.scroll_h)) / 16;
                let wy = (usize::from(*self.terrain_y) * 2 + usize::from(*self.scroll_v)) / 16;
                let idx = (wx * 32 * 16 + wy) & 0x3FFF;
                self.terrain_rom.get(idx).copied().unwrap_or(0)
            }
            0xE400 => 0xFF,
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0xC000..=0xC7FF => self.main_ram[usize::from(addr - 0xC000)] = val,
            0xD000..=0xD7FF => self.videoram[usize::from(addr - 0xD000)] = val,
            0xD800..=0xD8FF => self.spriteram[usize::from(addr - 0xD800)] = val,
            0xE800 => {
                *self.cocktail_flip = val & 1;
                *self.char_palette = (val & 0x06) >> 1;
                *self.char_bank = (val & 0x08) >> 3;
                *self.sprite_bank = (val >> 6) & 3;
            }
            0xE900 => *self.scroll_h = val,
            0xEA00 => *self.scroll_v = (*self.scroll_v & 0xFF00) | u16::from(val),
            0xEB00 => *self.scroll_v = (*self.scroll_v & 0x00FF) | (u16::from(val) << 8),
            0xEC00 => *self.terrain_x = val,
            0xED00 => *self.terrain_y = val,
            0xEE00 => {}
            0xEF00 => *self.soundlatch = val,
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _val: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        false
    }
}

struct AudioBus<'a> {
    audio_rom: &'a [u8],
    audio_ram: &'a mut [u8; 0x800],
    soundlatch: u8,
    ay1: &'a mut AyRunner,
    ay2: &'a mut AyRunner,
    ay3: &'a mut AyRunner,
}

impl Z80Bus for AudioBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x3FFF => self.audio_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x4000..=0x47FF => self.audio_ram[usize::from(addr - 0x4000)],
            0x6000 => self.soundlatch,
            0x8001 => self.ay1.read_data(),
            0xA001 => self.ay2.read_data(),
            0xC001 => self.ay3.read_data(),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0x4000..=0x47FF => self.audio_ram[usize::from(addr - 0x4000)] = val,
            // data_address_w: even = data, odd = address.
            0x8002 => self.ay1.write_data(val),
            0x8003 => self.ay1.write_addr(val),
            0xA002 => self.ay2.write_data(val),
            0xA003 => self.ay2.write_addr(val),
            0xC002 => self.ay3.write_data(val),
            0xC003 => self.ay3.write_addr(val),
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _val: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        false
    }
}

impl FcombatDriver {
    fn build_ports(&self, input: &FrameInput, vblank: bool) -> (u8, u8, u8, u8, u8) {
        let map_ctrl = |p: usize| -> u8 {
            let bits = read_pad_with_stick(input, p);
            let mut v = 0x3Fu8;
            if (bits & ArcadePad::UP) != 0 {
                v &= !0x01;
            }
            if (bits & ArcadePad::DOWN) != 0 {
                v &= !0x02;
            }
            if (bits & ArcadePad::RIGHT) != 0 {
                v &= !0x04;
            }
            if (bits & ArcadePad::LEFT) != 0 {
                v &= !0x08;
            }
            if (bits & ArcadePad::BTN2) != 0 {
                v &= !0x10;
            }
            if (bits & ArcadePad::BTN1) != 0 {
                v &= !0x20;
            }
            v
        };
        let p1_bits = map_ctrl(0);
        let p2_bits = map_ctrl(1);
        let mut start_bits = 0xC0u8;
        if input.pads[0].has(ArcadePad::START) {
            start_bits &= !0x40;
        }
        if input.pads[1].has(ArcadePad::START) {
            start_bits &= !0x80;
        }
        let dsw0 = if input.dip_a != 0 { input.dip_a } else { 0x02 };
        let dsw1 = 0xF0 | u8::from(vblank);
        (p1_bits, p2_bits, start_bits, dsw0, dsw1)
    }

    fn render_video(&mut self) {
        let flip = (self.cocktail_flip & 1) != 0;

        // 1. Background 16x16 tilemap (512 x 32 tiles = 8192 x 512 pixels).
        let scrollx =
            if flip { i32::from(self.scroll_v) + 6 } else { i32::from(self.scroll_v) - 8 };
        let scrolly = i32::from(self.scroll_h);
        let rgba = self.fb.rgba_mut();
        for vy in 0..(VIS_H as i32) {
            let sy_screen = VIS_MIN_Y + vy;
            let raw_y = if flip { 255 - sy_screen } else { sy_screen };
            let map_y = (raw_y + scrolly) & 0x1FF;
            let tile_y = (map_y >> 4) as usize;
            let py = (map_y & 0x0F) as usize;
            let row_off = (vy as usize) * (VIS_W as usize) * 4;
            for vx in 0..(VIS_W as i32) {
                let sx_screen = VIS_MIN_X + vx;
                let raw_x = if flip { 511 - sx_screen } else { sx_screen };
                let map_x = (raw_x + scrollx) & 0x1FFF;
                let tile_x = (map_x >> 4) as usize;
                let px = (map_x & 0x0F) as usize;

                let tileno = usize::from(self.bgdata_rom[tile_y * 512 + tile_x]);
                let palno = ((tileno >> 2) & 3) | ((tileno >> 4) & 0x0C);
                let pixel = self.bg_gfx.pixel(tileno, px, py);
                let pen = 512 + palno * 4 + usize::from(pixel);
                let col = self.palette_rgb[usize::from(self.pen_indirect[pen] & 0x1F)];
                let off = row_off + (vx as usize) * 4;
                rgba[off..off + 4].copy_from_slice(&col);
            }
        }

        // 2. Sprites.
        const HELI_MASK: [usize; 4] = [0x308, 0x300, 0x08, 0x00];
        for i in (0..self.spriteram.len()).step_by(4) {
            let flags = self.spriteram[i];
            let mut y = 256 - i32::from(self.spriteram[i + 1]);
            let mut code = usize::from(self.spriteram[i + 2]) + (usize::from(flags & 0x20) << 3);
            let mut x = i32::from(self.spriteram[i + 3]) * 2 + i32::from(flags & 0x01) + 52;
            let mut xflip = (flags & 0x80) != 0;
            let mut yflip = (flags & 0x40) != 0;
            let color = (usize::from(flags >> 1) & 0x03)
                | ((code >> 5) & 0x04)
                | (code & 0x08)
                | ((code >> 4) & 0x10);

            if (code & 0x108) == 0x108 {
                code ^= HELI_MASK[usize::from(self.sprite_bank & 3)];
            }

            if flip {
                x = 64 * 8 - 16 - x + 2;
                y = 32 * 8 - 16 - y + 2;
                xflip = !xflip;
                yflip = !yflip;
            }

            match (flags >> 3) & 3 {
                0 => {
                    self.draw_sprite_16(code, color, xflip, yflip, x - VIS_MIN_X, y - VIS_MIN_Y);
                }
                1 => {
                    if flip {
                        y -= 16;
                    }
                    let base = code & !0x10;
                    let c0 = base | if yflip { 16 } else { 0 };
                    let c1 = base | if yflip { 0 } else { 16 };
                    self.draw_sprite_16(c0, color, xflip, yflip, x - VIS_MIN_X, y - VIS_MIN_Y);
                    self.draw_sprite_16(c1, color, xflip, yflip, x - VIS_MIN_X, y + 16 - VIS_MIN_Y);
                }
                2 => {
                    if flip {
                        y -= 48;
                    }
                    let base = code & !0x30;
                    for j in 0..4usize {
                        let co = 16 * (j ^ if yflip { 3 } else { 0 });
                        self.draw_sprite_16(
                            base | co,
                            color,
                            xflip,
                            yflip,
                            x - VIS_MIN_X,
                            y + (j as i32) * 16 - VIS_MIN_Y,
                        );
                    }
                }
                _ => {}
            }
        }

        // 3. 8x8 Foreground text layer (64x32 tiles, transpen = 0).
        for sy in 0..32i32 {
            for sx in 0..64i32 {
                let x = if flip { 63 * 8 - 8 * sx } else { 8 * sx } - VIS_MIN_X;
                let y = if flip { 31 * 8 - 8 * sy } else { 8 * sy } - VIS_MIN_Y;
                if x >= VIS_W as i32 || y >= VIS_H as i32 || x + 8 <= 0 || y + 8 <= 0 {
                    continue;
                }
                let offs = (sy * 64 + sx) as usize;
                let v = self.videoram[offs];
                let tileno = usize::from(v) | (usize::from(self.char_bank) << 8);
                let palno = usize::from((v >> 4) & 0x0F) | (usize::from(self.char_palette) << 4);
                let pen_base = palno * 4;
                let tile = self.fg_gfx.tile(tileno);
                for ty in 0..8i32 {
                    let py = y + ty;
                    if !(0..VIS_H as i32).contains(&py) {
                        continue;
                    }
                    let row = if flip { 7 - ty } else { ty } as usize;
                    for tx in 0..8i32 {
                        let px_x = x + tx;
                        if !(0..VIS_W as i32).contains(&px_x) {
                            continue;
                        }
                        let col_idx = if flip { 7 - tx } else { tx } as usize;
                        let px = tile[row * 8 + col_idx];
                        if px == 0 {
                            continue;
                        }
                        let pal_idx =
                            usize::from(self.pen_indirect[pen_base + usize::from(px)] & 0x1F);
                        put_pixel(&mut self.fb, px_x as u32, py as u32, self.palette_rgb[pal_idx]);
                    }
                }
            }
        }
    }

    fn draw_sprite_16(
        &mut self,
        code: usize,
        color: usize,
        xflip: bool,
        yflip: bool,
        dst_x: i32,
        dst_y: i32,
    ) {
        if dst_x >= VIS_W as i32 || dst_y >= VIS_H as i32 || dst_x + 16 <= 0 || dst_y + 16 <= 0 {
            return;
        }
        let tile = self.spr_gfx.tile(code);
        let pen_base = 256 + (color & 0x3F) * 4;
        for ty in 0..16i32 {
            let py = dst_y + ty;
            if !(0..VIS_H as i32).contains(&py) {
                continue;
            }
            let sy = if yflip { 15 - ty } else { ty } as usize;
            for tx in 0..16i32 {
                let px_x = dst_x + tx;
                if !(0..VIS_W as i32).contains(&px_x) {
                    continue;
                }
                let sx = if xflip { 15 - tx } else { tx } as usize;
                let px = tile[sy * 16 + sx];
                if px == 0 {
                    continue;
                }
                let pal_idx = usize::from(self.pen_indirect[pen_base + usize::from(px)] & 0x1F);
                put_pixel(&mut self.fb, px_x as u32, py as u32, self.palette_rgb[pal_idx]);
            }
        }
    }
}

impl ArcadeDriver for FcombatDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Jaleco Field Combat: Dual Z80 @ 3.33 MHz, 3x YM2149, 320x224 ROT90".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let coin = input.pads[0].has(ArcadePad::COIN) || input.pads[1].has(ArcadePad::COIN);
        if coin && !self.prev_coin {
            self.main_cpu.nmi();
        }
        self.prev_coin = coin;

        self.ay1.begin_frame();
        self.ay2.begin_frame();
        self.ay3.begin_frame();

        let main_line_cycles = scale_cycles(CYCLES_PER_LINE, self.cpu_speed_percent);
        let audio_line_cycles = CYCLES_PER_LINE;

        for line in 0..VTOTAL {
            let vblank = !(16..240).contains(&line);
            let (p1_bits, p2_bits, start_bits, dsw0, dsw1) = self.build_ports(input, vblank);

            let target_main =
                self.main_cpu.cycles() + main_line_cycles.saturating_sub(self.main_cycle_carry);
            let mut main_bus = MainBus {
                main_rom: &self.main_rom,
                terrain_rom: &self.terrain_rom,
                main_ram: &mut self.main_ram,
                videoram: &mut self.videoram,
                spriteram: &mut self.spriteram,
                soundlatch: &mut self.soundlatch,
                cocktail_flip: &mut self.cocktail_flip,
                char_palette: &mut self.char_palette,
                char_bank: &mut self.char_bank,
                sprite_bank: &mut self.sprite_bank,
                scroll_h: &mut self.scroll_h,
                scroll_v: &mut self.scroll_v,
                terrain_x: &mut self.terrain_x,
                terrain_y: &mut self.terrain_y,
                p1_bits,
                p2_bits,
                start_bits,
                dsw0,
                dsw1,
            };
            self.main_cpu.run(&mut main_bus, target_main);
            self.main_cycle_carry = self.main_cpu.cycles().saturating_sub(target_main);

            let audio_start = self.audio_cpu.cycles();
            let target_audio =
                audio_start + audio_line_cycles.saturating_sub(self.audio_cycle_carry);
            let mut audio_bus = AudioBus {
                audio_rom: &self.audio_rom,
                audio_ram: &mut self.audio_ram,
                soundlatch: self.soundlatch,
                ay1: &mut self.ay1,
                ay2: &mut self.ay2,
                ay3: &mut self.ay3,
            };
            self.audio_cpu.run(&mut audio_bus, target_audio);
            self.audio_cycle_carry = self.audio_cpu.cycles().saturating_sub(target_audio);
            let audio_ran = self.audio_cpu.cycles().saturating_sub(audio_start).max(1);

            self.ay1.step_cpu_cycles(
                audio_ran,
                CPU_CLOCK_HZ,
                u64::from(DEFAULT_SAMPLE_RATE),
                render_audio,
            );
            self.ay2.step_cpu_cycles(
                audio_ran,
                CPU_CLOCK_HZ,
                u64::from(DEFAULT_SAMPLE_RATE),
                render_audio,
            );
            self.ay3.step_cpu_cycles(
                audio_ran,
                CPU_CLOCK_HZ,
                u64::from(DEFAULT_SAMPLE_RATE),
                render_audio,
            );
        }

        if render_video {
            self.render_video();
        }

        let out_frames = frame_audio_samples(
            DEFAULT_SAMPLE_RATE,
            self.desc.screen.refresh_hz,
            &mut self.audio_frac,
        );
        self.mixer.begin_frame(out_frames);
        if render_audio {
            self.mixer.mix_resampled_mono(&self.ay1.buf, route(0.25, ssg(10_000.0)));
            self.mixer.mix_resampled_mono(&self.ay2.buf, route(0.25, ssg(10_000.0)));
            self.mixer.mix_resampled_mono(&self.ay3.buf, route(0.25, ssg(10_000.0)));
        }
        self.mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        self.main_cpu.reset();
        self.audio_cpu.reset();
        self.main_ram.fill(0);
        self.videoram.fill(0);
        self.spriteram.fill(0);
        self.audio_ram.fill(0);
        self.soundlatch = 0;
        self.cocktail_flip = 0;
        self.char_palette = 0;
        self.char_bank = 0;
        self.sprite_bank = 0;
        self.scroll_h = 0;
        self.scroll_v = 0;
        self.terrain_x = 0;
        self.terrain_y = 0;
        self.prev_coin = false;
        self.main_cycle_carry = 0;
        self.audio_cycle_carry = 0;
        self.audio_frac = 0;
        self.ay1.reset();
        self.ay2.reset();
        self.ay3.reset();
        self.mixer.reset();
        self.fb.clear([0, 0, 0, 0xFF]);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.cpu_speed_percent = config.cpu_speed_percent;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"FCMB", 1, |io, _| {
            self.main_cpu.state(io);
            self.audio_cpu.state(io);
            self.main_ram.state(io);
            self.videoram.state(io);
            self.spriteram.state(io);
            self.audio_ram.state(io);
            self.soundlatch.state(io);
            self.cocktail_flip.state(io);
            self.char_palette.state(io);
            self.char_bank.state(io);
            self.sprite_bank.state(io);
            self.scroll_h.state(io);
            self.scroll_v.state(io);
            self.terrain_x.state(io);
            self.terrain_y.state(io);
            self.prev_coin.state(io);
            self.main_cycle_carry.state(io);
            self.audio_cycle_carry.state(io);
            self.audio_frac.state(io);
            self.ay1.state(io);
            self.ay2.state(io);
            self.ay3.state(io);
            self.mixer.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main_ram)
    }
}
