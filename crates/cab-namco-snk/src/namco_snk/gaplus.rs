//! Namco Gaplus / Galaga 3 arcade board driver (`namco/gaplus.cpp`).
//!
//! Hardware architecture:
//! - Three Motorola MC6809E CPUs at `1.536 MHz` (`24.576 MHz / 16`): Main, Sub, and Sound;
//! - Sound: Namco 15XX 8-voice wavetable sound generator (`24,000 Hz`, `forge-namco-wsg`)
//!   plus Namco 62XX explosion noise trigger;
//! - Custom I/O: Namco 56XX, 58XX, and 62XX behind the 16XX interface;
//! - Video: `288x224` (`60.606 Hz`, vertical `Rotate90`), 3-layer scrolling starfield,
//!   2bpp `36x28` tilemap with per-tile priority, and 3bpp `16x16`/`32x32` sprites
//!   with 256-entry resistor-weighted 12-bit RGB PROM palette.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_m6809::{Bus as M6809Bus, Cpu as M6809};
use forge_namco_wsg::NamcoWsg;
use forge_state::{StateIo, Stateful};

use crate::namco_snk::namco_classics_mod::{NamcoIoChip, NamcoIoType, namco_rgb444_prom};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Namco Gaplus / Galaga 3.
pub const DRIVER_ID: &str = "gaplus";

const SCREEN_W: usize = 288;
const SCREEN_H: usize = 224;
const CPU_CYCLES_PER_FRAME: u32 = 25_344;
const SLICES_PER_FRAME: usize = 64;
const CYCLES_PER_SLICE: u32 = CPU_CYCLES_PER_FRAME / SLICES_PER_FRAME as u32;
const WSG_RATE_HZ: u64 = 24_000;
const REFRESH_HZ_NUM: u64 = 18_432_000 / 3;
const REFRESH_HZ_DEN: u64 = 384 * 264;
const MAX_STARS: usize = 250;
const STARFIELD_CLIPPING_X: i32 = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum GaplusVariant {
    GaplusO,
    GaplusD,
    Gaplus,
}

impl GaplusVariant {
    fn from_shortname(name: &str) -> Self {
        match name {
            "gaplus" | "gaplusa" => Self::GaplusO,
            "gaplusd" => Self::GaplusD,
            _ => Self::Gaplus,
        }
    }
}

#[derive(Clone, Copy)]
struct GaplusStar {
    x: f32,
    y: f32,
    col: u16,
    set: u8,
}

struct GaplusShared {
    variant: GaplusVariant,
    main_rom: Vec<u8>,
    sub_rom: Vec<u8>,
    sub2_rom: Vec<u8>,
    videoram: [u8; 0x800],
    spriteram: [u8; 0x1800],
    sound_ram: [u8; 0x400],
    customio_3: [u8; 16],
    wsg: NamcoWsg,
    io: [NamcoIoChip; 2],
    starfield_control: [u8; 4],
    main_irq_mask: bool,
    sub_irq_mask: bool,
    sub2_irq_mask: bool,
    sub_reset: bool,
    sub_reset_edge: bool,
    clear_main_irq: bool,
    clear_sub_irq: bool,
    clear_sub2_irq: bool,
    bang_env: f32,
    bang_lfsr: u32,
    in_coins: u8,
    in_p1: u8,
    in_p2: u8,
    in_buttons: u8,
    in_in2: u8,
    dswa_lo: u8,
    dswa_hi: u8,
    dswb_lo: u8,
    dswb_hi: u8,
}

impl GaplusShared {
    fn sound_read(&self, offset: u16) -> u8 {
        let idx = usize::from(offset & 0x3FF);
        if idx < 0x40 { self.wsg.read_reg(idx) } else { self.sound_ram[idx] }
    }

    fn sound_write(&mut self, offset: u16, val: u8) {
        let idx = usize::from(offset & 0x3FF);
        self.sound_ram[idx] = val;
        if idx < 0x40 {
            self.wsg.write_reg(idx, val);
        }
    }

    fn customio_3_read(&self, offset: u16) -> u8 {
        let off = usize::from(offset & 0x0F);
        let mode = self.customio_3[8];
        match off {
            0 => self.in_in2,
            1 => {
                if mode == 2 {
                    self.customio_3[off]
                } else {
                    0x0F
                }
            }
            2 => {
                if mode == 2 {
                    0x0F
                } else {
                    0x0E
                }
            }
            3 => {
                if mode == 2 {
                    self.customio_3[off]
                } else {
                    0x01
                }
            }
            _ => self.customio_3[off],
        }
    }

    fn customio_3_write(&mut self, offset: u16, val: u8) {
        let off = usize::from(offset & 0x0F);
        if off == 9 && val >= 0x0F {
            self.bang_env = 1.0;
        }
        self.customio_3[off] = val;
    }

    fn run_custom_io(&mut self) {
        let in0 = [self.in_coins, self.in_p1, self.in_p2, self.in_buttons];
        let in1 = [self.dswa_hi, self.dswb_lo, self.dswb_hi, self.dswa_lo];
        if !self.io[0].in_reset() {
            self.io[0].run(|p, _| in0[p & 3], |_, _| {});
        }
        if !self.io[1].in_reset() {
            self.io[1].run(|p, _| in1[p & 3], |_, _| {});
        }
    }

    fn tick_bang_24khz(&mut self) -> i32 {
        if self.bang_env <= 0.0005 {
            self.bang_env = 0.0;
            return 0;
        }
        let bit = ((self.bang_lfsr >> 16) ^ (self.bang_lfsr >> 13)) & 1;
        self.bang_lfsr = ((self.bang_lfsr << 1) | bit) & 0x1FFFF;
        if self.bang_lfsr == 0 {
            self.bang_lfsr = 1;
        }
        let s = if (self.bang_lfsr & 1) != 0 { self.bang_env } else { -self.bang_env };
        self.bang_env *= 0.999_82;
        (s * 8_000.0) as i32
    }
}

struct MainBus<'a> {
    shared: &'a mut GaplusShared,
}

impl M6809Bus for MainBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x07FF => self.shared.videoram[usize::from(addr)],
            0x0800..=0x1FFF => self.shared.spriteram[usize::from(addr - 0x0800)],
            0x6000..=0x63FF => self.shared.sound_read(addr - 0x6000),
            0x6800..=0x680F => self.shared.io[0].read(addr - 0x6800),
            0x6810..=0x681F => self.shared.io[1].read(addr - 0x6810),
            0x6820..=0x682F => self.shared.customio_3_read(addr - 0x6820),
            0x7800..=0x7FFF => 0xFF, // watchdog
            0xA000..=0xFFFF => self.shared.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x07FF => self.shared.videoram[usize::from(addr)] = val,
            0x0800..=0x1FFF => self.shared.spriteram[usize::from(addr - 0x0800)] = val,
            0x6000..=0x63FF => self.shared.sound_write(addr - 0x6000, val),
            0x6800..=0x680F => self.shared.io[0].write(addr - 0x6800, val),
            0x6810..=0x681F => self.shared.io[1].write(addr - 0x6810, val),
            0x6820..=0x682F => self.shared.customio_3_write(addr - 0x6820, val),
            0x7000..=0x7FFF => {
                let enable = ((addr - 0x7000) & 0x0800) == 0;
                self.shared.main_irq_mask = enable;
                if !enable {
                    self.shared.clear_main_irq = true;
                }
            }
            0x8000..=0x8FFF => {
                let run = ((addr - 0x8000) & 0x0800) == 0;
                if self.shared.sub_reset && run {
                    self.shared.sub_reset_edge = true;
                }
                self.shared.sub_reset = !run;
                self.shared.wsg.set_enabled(run);
            }
            0x9000..=0x9FFF => {
                let run = ((addr - 0x9000) & 0x0800) == 0;
                self.shared.io[0].set_reset(!run);
                self.shared.io[1].set_reset(!run);
            }
            0xA000..=0xA7FF => {
                self.shared.starfield_control[usize::from(addr & 3)] = val;
            }
            _ => {}
        }
    }
}

struct SubBus<'a> {
    shared: &'a mut GaplusShared,
}

impl M6809Bus for SubBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x07FF => self.shared.videoram[usize::from(addr)],
            0x0800..=0x1FFF => self.shared.spriteram[usize::from(addr - 0x0800)],
            0xA000..=0xFFFF => self.shared.sub_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x07FF => self.shared.videoram[usize::from(addr)] = val,
            0x0800..=0x1FFF => self.shared.spriteram[usize::from(addr - 0x0800)] = val,
            0x6000..=0x6FFF => {
                let enable = (addr & 1) != 0;
                self.shared.sub_irq_mask = enable;
                if !enable {
                    self.shared.clear_sub_irq = true;
                }
            }
            _ => {}
        }
    }
}

struct Sub2Bus<'a> {
    shared: &'a mut GaplusShared,
}

impl M6809Bus for Sub2Bus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x03FF => self.shared.sound_read(addr),
            0x2000..=0x3FFF => 0xFF,
            0xE000..=0xFFFF => self.shared.sub2_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x03FF => self.shared.sound_write(addr, val),
            0x4000..=0x7FFF => {
                let enable = ((addr - 0x4000) & 0x2000) == 0;
                self.shared.sub2_irq_mask = enable;
                if !enable {
                    self.shared.clear_sub2_irq = true;
                }
            }
            _ => {}
        }
    }
}

/// Namco Gaplus / Galaga 3 board driver.
pub struct GaplusDriver {
    desc: &'static RomSetDesc,
    main_cpu: M6809,
    sub_cpu: M6809,
    sub2_cpu: M6809,
    shared: GaplusShared,
    tiles: Vec<u8>,
    num_tiles: usize,
    sprites: Vec<u8>,
    num_sprites: usize,
    palette_rgb: [[u8; 4]; 256],
    pen_indirect: [u8; 64 * 4 + 64 * 8],
    stars: Vec<GaplusStar>,
    starfield_framecount: u32,
    rgba: Vec<u8>,
    mixer: AudioMixer,
    wsg_buf: Vec<i16>,
    wsg_accum: u64,
    audio_frame_accum: u64,
    cpu_speed_percent: u32,
}

impl GaplusDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let variant = GaplusVariant::from_shortname(rom_set.desc.shortname);
        let main_rom = rom_set.region("maincpu").ok_or("missing maincpu region")?.to_vec();
        let sub_rom = rom_set.region("sub").ok_or("missing sub region")?.to_vec();
        let sub2_rom = rom_set.region("sub2").ok_or("missing sub2 region")?.to_vec();
        let mut gfx1 = rom_set.region("gfx1").ok_or("missing gfx1 region")?.to_vec();
        let mut gfx2 = rom_set.region("gfx2").ok_or("missing gfx2 region")?.to_vec();
        let proms = rom_set.region("proms").ok_or("missing proms region")?;
        let sound_prom = rom_set.region("namco").ok_or("missing namco sound prom")?;

        // driver_init unpacking from MAME gaplus.cpp
        if gfx1.len() >= 0x4000 {
            for i in 0..0x2000 {
                gfx1[i + 0x2000] = gfx1[i] >> 4;
            }
        }
        if gfx2.len() >= 0xA000 {
            for i in 0..0x2000 {
                gfx2[0x8000 + i] = gfx2[0x6000 + i] << 4;
            }
        }

        let (tiles, num_tiles) = decode_gaplus_chars(&gfx1);
        let (sprites, num_sprites) = decode_gaplus_sprites(&gfx2);
        let (palette_rgb, pen_indirect) = decode_gaplus_palette(proms);
        let (io0_ty, io1_ty) = if variant == GaplusVariant::GaplusD {
            (NamcoIoType::Io58xx, NamcoIoType::Io56xx)
        } else {
            (NamcoIoType::Io56xx, NamcoIoType::Io58xx)
        };

        let mut drv = Self {
            desc: rom_set.desc,
            main_cpu: M6809::new(),
            sub_cpu: M6809::new(),
            sub2_cpu: M6809::new(),
            shared: GaplusShared {
                variant,
                main_rom,
                sub_rom,
                sub2_rom,
                videoram: [0; 0x800],
                spriteram: [0; 0x1800],
                sound_ram: [0; 0x400],
                customio_3: [0; 16],
                wsg: NamcoWsg::new_15xx(sound_prom),
                io: [NamcoIoChip::new(io0_ty), NamcoIoChip::new(io1_ty)],
                starfield_control: [0; 4],
                main_irq_mask: false,
                sub_irq_mask: false,
                sub2_irq_mask: false,
                sub_reset: true,
                sub_reset_edge: false,
                clear_main_irq: false,
                clear_sub_irq: false,
                clear_sub2_irq: false,
                bang_env: 0.0,
                bang_lfsr: 0x1FFFF,
                in_coins: 0x0F,
                in_p1: 0x0F,
                in_p2: 0x0F,
                in_buttons: 0x0F,
                in_in2: 0x0F,
                dswa_lo: 0x0F,
                dswa_hi: 0x0F,
                dswb_lo: 0x0F,
                dswb_hi: 0x0F,
            },
            tiles,
            num_tiles,
            sprites,
            num_sprites,
            palette_rgb,
            pen_indirect,
            stars: init_gaplus_stars(),
            starfield_framecount: 0,
            rgba: vec![0; SCREEN_W * SCREEN_H * 4],
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            wsg_buf: Vec::with_capacity(512),
            wsg_accum: 0,
            audio_frame_accum: 0,
            cpu_speed_percent: config.cpu_speed_percent.clamp(50, 200),
        };
        drv.reset();
        Ok(drv)
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];

        let mut coins = 0x0Fu8;
        if p1.has(ArcadePad::COIN) {
            coins &= !0x01;
        }
        if p2.has(ArcadePad::COIN) {
            coins &= !0x02;
        }
        if p1.has(ArcadePad::SERVICE) {
            coins &= !0x08;
        }
        self.shared.in_coins = coins;

        let mut d1 = 0x0Fu8;
        if p1.has(ArcadePad::UP) {
            d1 &= !0x01;
        }
        if p1.has(ArcadePad::RIGHT) {
            d1 &= !0x02;
        }
        if p1.has(ArcadePad::DOWN) {
            d1 &= !0x04;
        }
        if p1.has(ArcadePad::LEFT) {
            d1 &= !0x08;
        }
        self.shared.in_p1 = d1;

        let mut d2 = 0x0Fu8;
        if p2.has(ArcadePad::UP) {
            d2 &= !0x01;
        }
        if p2.has(ArcadePad::RIGHT) {
            d2 &= !0x02;
        }
        if p2.has(ArcadePad::DOWN) {
            d2 &= !0x04;
        }
        if p2.has(ArcadePad::LEFT) {
            d2 &= !0x08;
        }
        self.shared.in_p2 = d2;

        let mut btns = 0x0Fu8;
        if p1.has(ArcadePad::BTN1) {
            btns &= !0x01;
        }
        if p2.has(ArcadePad::BTN1) {
            btns &= !0x02;
        }
        if p1.has(ArcadePad::START) {
            btns &= !0x04;
        }
        if p2.has(ArcadePad::START) {
            btns &= !0x08;
        }
        self.shared.in_buttons = btns;

        let test = input.service_active || p1.has(ArcadePad::TEST);
        self.shared.in_in2 =
            if test && self.shared.variant == GaplusVariant::Gaplus { 0x07 } else { 0x0F };
        self.shared.dswb_hi =
            if test && self.shared.variant != GaplusVariant::Gaplus { 0x07 } else { 0x0F };
    }

    fn update_stars(&mut self) {
        self.starfield_framecount = self.starfield_framecount.wrapping_add(1);
        if (self.shared.starfield_control[0] & 1) == 0 {
            return;
        }
        for s in &mut self.stars {
            match self.shared.starfield_control[usize::from(s.set) + 1] {
                0x85 | 0x86 => s.x += 1.0,
                0x06 => s.x += 2.0,
                0x80 => s.x -= 1.0,
                0x82 => s.x -= 2.0,
                0x81 => s.x -= 3.0,
                0x9F => s.y += 3.0,
                0xAF => s.y -= 3.0,
                _ => {}
            }
            if s.x >= (SCREEN_W as i32 - STARFIELD_CLIPPING_X) as f32 {
                s.x = STARFIELD_CLIPPING_X as f32;
            } else if s.x < STARFIELD_CLIPPING_X as f32 {
                s.x = (SCREEN_W as i32 - STARFIELD_CLIPPING_X - 1) as f32;
            }
            if s.y >= SCREEN_H as f32 {
                s.y = 0.0;
            } else if s.y < 0.0 {
                s.y = (SCREEN_H - 1) as f32;
            }
        }
    }

    fn render_video(&mut self) {
        let flip = (self.shared.spriteram[0x1F7F - 0x800] & 1) != 0;
        let bg0 = self.palette_rgb[usize::from(self.pen_indirect[0])];
        for px in self.rgba.as_chunks_mut::<4>().0 {
            px.copy_from_slice(&bg0);
        }

        // 1. Starfield
        if (self.shared.starfield_control[0] & 1) != 0 {
            for (i, s) in self.stars.iter().enumerate() {
                if s.set == 1 && self.shared.starfield_control[2] != 0x85 && (i & 1) == 0 {
                    let fc = self.starfield_framecount.wrapping_add(i as u32);
                    let bit = if ((fc >> 3) & 1) != 0 { 1 } else { 2 };
                    if ((fc >> bit) & 1) != 0 {
                        continue;
                    }
                }
                let x = s.x as i32;
                let y = s.y as i32;
                if (0..SCREEN_W as i32).contains(&x) && (0..SCREEN_H as i32).contains(&y) {
                    let ind =
                        self.pen_indirect[usize::from(s.col).min(self.pen_indirect.len() - 1)];
                    let rgb = self.palette_rgb[usize::from(ind)];
                    let out = (y as usize * SCREEN_W + x as usize) * 4;
                    self.rgba[out..out + 4].copy_from_slice(&rgb);
                }
            }
        }

        // 2. Low-priority tilemap (category 0)
        self.draw_tilemap(flip, 0);

        // 3. Sprites
        self.draw_sprites(flip);

        // 4. High-priority tilemap (category 1)
        self.draw_tilemap(flip, 1);
    }

    fn draw_tilemap(&mut self, flip: bool, category: u8) {
        for sy in 0..SCREEN_H {
            let py = if flip { SCREEN_H - 1 - sy } else { sy };
            let row = py >> 3;
            let ty = py & 7;
            for sx in 0..SCREEN_W {
                let px = if flip { SCREEN_W - 1 - sx } else { sx };
                let col = px >> 3;
                let tx = px & 7;
                let tile_idx = gaplus_tilemap_scan(col, row);
                let attr = self.shared.videoram[tile_idx + 0x400];
                if ((attr & 0x40) >> 6) != category {
                    continue;
                }
                let code =
                    usize::from(self.shared.videoram[tile_idx]) + (usize::from(attr & 0x80) << 1);
                let pen = self.tiles[(code % self.num_tiles.max(1)) * 64 + ty * 8 + tx];
                let color = usize::from(attr & 0x3F);
                let ind = self.pen_indirect[(color << 2) | usize::from(pen & 3)];
                if ind == 0xFF {
                    continue;
                }
                let rgb = self.palette_rgb[usize::from(ind)];
                let out = (sy * SCREEN_W + sx) * 4;
                self.rgba[out..out + 4].copy_from_slice(&rgb);
            }
        }
    }

    fn draw_sprites(&mut self, flip: bool) {
        let base = 0x780usize;
        let spr2 = base + 0x800;
        let spr3 = spr2 + 0x800;
        let gfx_offs = [[0usize, 1], [2, 3]];

        for offs in (0..0x80).step_by(2) {
            if (self.shared.spriteram[spr3 + offs + 1] & 2) != 0 {
                continue;
            }
            let sprite = usize::from(self.shared.spriteram[base + offs])
                | (usize::from(self.shared.spriteram[spr3 + offs] & 0x40) << 2);
            let color = usize::from(self.shared.spriteram[base + offs + 1] & 0x3F);
            let sx = i32::from(self.shared.spriteram[spr2 + offs + 1])
                + 0x100 * i32::from(self.shared.spriteram[spr3 + offs + 1] & 1)
                - 71;
            let mut sy = 256 - i32::from(self.shared.spriteram[spr2 + offs]) - 8;
            let mut flipx = (self.shared.spriteram[spr3 + offs] & 0x01) != 0;
            let mut flipy = (self.shared.spriteram[spr3 + offs] & 0x02) != 0;
            let sizex = usize::from((self.shared.spriteram[spr3 + offs] >> 3) & 1);
            let sizey = usize::from((self.shared.spriteram[spr3 + offs] >> 5) & 1);
            let duplicate = (self.shared.spriteram[spr3 + offs] & 0x80) != 0;

            if flip {
                flipx = !flipx;
                flipy = !flipy;
            }

            sy -= 16 * sizey as i32;
            sy = (sy & 0xFF) - 32;

            for ty in 0..=sizey {
                for tx in 0..=sizex {
                    let delta = if duplicate {
                        0
                    } else {
                        gfx_offs[ty ^ (sizey * usize::from(flipy))]
                            [tx ^ (sizex * usize::from(flipx))]
                    };
                    let code = (sprite + delta) % self.num_sprites.max(1);
                    let gx = sx + (tx as i32) * 16;
                    let gy = sy + (ty as i32) * 16;
                    let spr_off = code * 256;
                    for py in 0..16i32 {
                        let dy = gy + py;
                        if dy < 0 || dy >= SCREEN_H as i32 {
                            continue;
                        }
                        let src_y = if flipy { 15 - py } else { py } as usize;
                        let draw_y = if flip { SCREEN_H - 1 - dy as usize } else { dy as usize };
                        for px in 0..16i32 {
                            let dx = gx + px;
                            if dx < 0 || dx >= SCREEN_W as i32 {
                                continue;
                            }
                            let src_x = if flipx { 15 - px } else { px } as usize;
                            let pen = self.sprites[spr_off + src_y * 16 + src_x];
                            let ind =
                                self.pen_indirect[64 * 4 + (color << 3) + usize::from(pen & 7)];
                            if ind != 0xFF {
                                let draw_x =
                                    if flip { SCREEN_W - 1 - dx as usize } else { dx as usize };
                                let out = (draw_y * SCREEN_W + draw_x) * 4;
                                self.rgba[out..out + 4]
                                    .copy_from_slice(&self.palette_rgb[usize::from(ind)]);
                            }
                        }
                    }
                }
            }
        }
    }
}

impl ArcadeDriver for GaplusDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Namco Gaplus / Galaga 3 (3x MC6809E 1.536 MHz + Namco 15XX WSG + Starfield)".to_owned()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        let scale = u64::from(self.cpu_speed_percent);
        let slice_cycles = ((u64::from(CYCLES_PER_SLICE) * scale) / 100).max(16) as u32;

        self.wsg_accum += WSG_RATE_HZ * REFRESH_HZ_DEN;
        let wsg_frame = (self.wsg_accum / REFRESH_HZ_NUM) as usize;
        self.wsg_accum %= REFRESH_HZ_NUM;

        self.wsg_buf.clear();
        let mut wsg_done = 0usize;

        for slice in 0..SLICES_PER_FRAME {
            if self.shared.sub_reset_edge {
                self.shared.sub_reset_edge = false;
                {
                    let mut bus = SubBus { shared: &mut self.shared };
                    self.sub_cpu.reset(&mut bus);
                }
                {
                    let mut bus = Sub2Bus { shared: &mut self.shared };
                    self.sub2_cpu.reset(&mut bus);
                }
            }

            if slice == 56 {
                if self.shared.main_irq_mask {
                    self.main_cpu.set_irq(true);
                }
                if self.shared.sub_irq_mask && !self.shared.sub_reset {
                    self.sub_cpu.set_irq(true);
                }
                if self.shared.sub2_irq_mask && !self.shared.sub_reset {
                    self.sub2_cpu.set_irq(true);
                }
            }
            if slice == 57 {
                self.shared.run_custom_io();
            }

            {
                let mut bus = MainBus { shared: &mut self.shared };
                let mut ran = 0u32;
                while ran < slice_cycles {
                    ran += self.main_cpu.step(&mut bus);
                    if bus.shared.clear_main_irq {
                        self.main_cpu.set_irq(false);
                        bus.shared.clear_main_irq = false;
                    }
                }
            }

            if !self.shared.sub_reset {
                {
                    let mut bus = SubBus { shared: &mut self.shared };
                    let mut ran = 0u32;
                    while ran < slice_cycles {
                        ran += self.sub_cpu.step(&mut bus);
                        if bus.shared.clear_sub_irq {
                            self.sub_cpu.set_irq(false);
                            bus.shared.clear_sub_irq = false;
                        }
                    }
                }
                {
                    let mut bus = Sub2Bus { shared: &mut self.shared };
                    let mut ran = 0u32;
                    while ran < slice_cycles {
                        ran += self.sub2_cpu.step(&mut bus);
                        if bus.shared.clear_sub2_irq {
                            self.sub2_cpu.set_irq(false);
                            bus.shared.clear_sub2_irq = false;
                        }
                    }
                }
            }

            let target = ((slice + 1) * wsg_frame) / SLICES_PER_FRAME;
            while wsg_done < target {
                let raw = self.shared.wsg.tick_mono() * 32 + self.shared.tick_bang_24khz();
                if render_audio {
                    self.wsg_buf.push(raw.clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16);
                }
                wsg_done += 1;
            }
        }

        self.update_stars();

        if render_video {
            self.render_video();
        }

        self.audio_frame_accum += u64::from(DEFAULT_SAMPLE_RATE) * REFRESH_HZ_DEN;
        let out_frames = (self.audio_frame_accum / REFRESH_HZ_NUM) as usize;
        self.audio_frame_accum %= REFRESH_HZ_NUM;

        if render_audio {
            self.mixer.begin_frame(out_frames);
            self.mixer.mix_resampled_mono(&self.wsg_buf, 256);
            self.mixer.finish_frame(false);
        } else {
            self.mixer.begin_frame(0);
            self.mixer.finish_frame(false);
        }
    }

    fn reset(&mut self) {
        self.shared.videoram.fill(0);
        self.shared.spriteram.fill(0);
        self.shared.sound_ram.fill(0);
        self.shared.customio_3.fill(0);
        self.shared.wsg.reset(false);
        self.shared.io[0].reset();
        self.shared.io[1].reset();
        self.shared.starfield_control = [0; 4];
        self.shared.main_irq_mask = false;
        self.shared.sub_irq_mask = false;
        self.shared.sub2_irq_mask = false;
        self.shared.sub_reset = true;
        self.shared.sub_reset_edge = false;
        self.shared.clear_main_irq = false;
        self.shared.clear_sub_irq = false;
        self.shared.clear_sub2_irq = false;
        self.shared.bang_env = 0.0;
        self.shared.bang_lfsr = 0x1FFFF;
        self.stars = init_gaplus_stars();
        self.starfield_framecount = 0;
        self.mixer.reset();
        self.wsg_accum = 0;
        self.audio_frame_accum = 0;

        {
            let mut bus = MainBus { shared: &mut self.shared };
            self.main_cpu.reset(&mut bus);
        }
        {
            let mut bus = SubBus { shared: &mut self.shared };
            self.sub_cpu.reset(&mut bus);
        }
        {
            let mut bus = Sub2Bus { shared: &mut self.shared };
            self.sub2_cpu.reset(&mut bus);
        }
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SCREEN_W as u32, height: SCREEN_H as u32, rgba: &self.rgba }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.cpu_speed_percent = config.cpu_speed_percent.clamp(50, 200);
    }

    fn fast_boot_frames(&self) -> usize {
        120
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"GPLS", 1, |io, _| {
            self.main_cpu.state(io);
            self.sub_cpu.state(io);
            self.sub2_cpu.state(io);
            self.shared.videoram.state(io);
            self.shared.spriteram.state(io);
            self.shared.sound_ram.state(io);
            self.shared.customio_3.state(io);
            self.shared.wsg.state(io);
            self.shared.io[0].state(io);
            self.shared.io[1].state(io);
            self.shared.starfield_control.state(io);
            self.shared.main_irq_mask.state(io);
            self.shared.sub_irq_mask.state(io);
            self.shared.sub2_irq_mask.state(io);
            self.shared.sub_reset.state(io);
            self.shared.sub_reset_edge.state(io);
            self.shared.bang_env.state(io);
            self.shared.bang_lfsr.state(io);
            self.starfield_framecount.state(io);
            for s in &mut self.stars {
                s.x.state(io);
                s.y.state(io);
            }
            self.wsg_accum.state(io);
            self.audio_frame_accum.state(io);
            self.mixer.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.shared.spriteram)
    }
}

/// Constructs a Namco Gaplus / Galaga 3 board driver instance.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(GaplusDriver::new(rom_set, config)?))
}

fn gaplus_tilemap_scan(col: usize, row: usize) -> usize {
    let r = row + 2;
    let c = col.wrapping_sub(2);
    if (c & 0x20) != 0 { r + ((c & 0x1F) << 5) } else { c + (r << 5) }
}

fn decode_gaplus_palette(proms: &[u8]) -> ([[u8; 4]; 256], [u8; 64 * 4 + 64 * 8]) {
    let mut rgb = [[0u8; 4]; 256];
    for (i, slot) in rgb.iter_mut().enumerate() {
        let r = proms.get(i).copied().unwrap_or(0);
        let g = proms.get(i + 0x100).copied().unwrap_or(0);
        let b = proms.get(i + 0x200).copied().unwrap_or(0);
        *slot = namco_rgb444_prom(r, g, b);
    }
    let mut pen_ind = [0u8; 64 * 4 + 64 * 8];
    for (i, slot) in pen_ind.iter_mut().take(64 * 4).enumerate() {
        *slot = 0xF0 + (proms.get(0x300 + i).copied().unwrap_or(0) & 0x0F);
    }
    for i in 0..(64 * 8) {
        let lo = proms.get(0x400 + i).copied().unwrap_or(0) & 0x0F;
        let hi = proms.get(0x600 + i).copied().unwrap_or(0) & 0x0F;
        pen_ind[64 * 4 + i] = lo | (hi << 4);
    }
    (rgb, pen_ind)
}

fn decode_gaplus_chars(rom: &[u8]) -> (Vec<u8>, usize) {
    let count = (rom.len() / 32).max(1);
    let mut out = vec![0u8; count * 64];
    let x_bytes = [16usize, 16, 24, 24, 0, 0, 8, 8];
    for t in 0..count {
        let src = t * 32;
        let dst = t * 64;
        for y in 0..8 {
            for x in 0..8 {
                let byte = rom.get(src + x_bytes[x] + y).copied().unwrap_or(0);
                let bit_off = x & 1;
                let p0 = (byte >> (3 - bit_off)) & 1;
                let p1 = (byte >> (1 - bit_off)) & 1;
                out[dst + y * 8 + x] = (p0 << 1) | p1;
            }
        }
    }
    (out, count)
}

fn decode_gaplus_sprites(rom: &[u8]) -> (Vec<u8>, usize) {
    let half = rom.len() / 2;
    let count = (half / 64).max(1);
    let mut out = vec![0u8; count * 256];
    for s in 0..count {
        let src = s * 64;
        let dst = s * 256;
        for y in 0..16 {
            let y_off = if y >= 8 { 32 } else { 0 } + (y & 7);
            for x in 0..16 {
                let off = src + y_off + (x >> 2) * 8;
                let b_hi = rom.get(half + off).copied().unwrap_or(0);
                let b_lo = rom.get(off).copied().unwrap_or(0);
                let shift = 3 - (x & 3);
                let p0 = (b_hi >> (4 + shift)) & 1;
                let p1 = (b_lo >> (4 + shift)) & 1;
                let p2 = (b_lo >> shift) & 1;
                out[dst + y * 16 + x] = (p0 << 2) | (p1 << 1) | p2;
            }
        }
    }
    (out, count)
}

fn init_gaplus_stars() -> Vec<GaplusStar> {
    let mut stars = Vec::with_capacity(MAX_STARS);
    let mut generator = 0i32;
    let mut set = 0u8;
    for y in 0..SCREEN_H {
        for x in (0..(SCREEN_W as i32 - STARFIELD_CLIPPING_X * 2)).rev() {
            generator <<= 1;
            let bit1 = (!generator >> 17) & 1;
            let bit2 = (generator >> 5) & 1;
            if (bit1 ^ bit2) != 0 {
                generator |= 1;
            }
            if (((!generator >> 16) & 1) != 0) && ((generator & 0xFF) == 0xFF) {
                let color = ((!(generator >> 8)).rem_euclid(7) + 1) as u16;
                let color_base = match set {
                    0 => 0x250u16,
                    1 => 0x230u16,
                    _ => 0x210u16,
                };
                if color != 0 && stars.len() < MAX_STARS {
                    stars.push(GaplusStar {
                        x: (x + STARFIELD_CLIPPING_X) as f32,
                        y: y as f32,
                        col: color_base + color,
                        set,
                    });
                    set = (set + 1) % 3;
                }
            }
        }
    }
    stars
}
