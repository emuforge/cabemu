//! Wood Place / Nichibutsu Clash-Road and Fire Battle arcade board driver.
//!
//! Hardware implementation derived from audited MAME `mame0289` sources:
//! - `nichibutsu/clshroad.cpp` (`BSD-3-Clause`, Luca Elia)
//! - `nichibutsu/wiping_a.cpp`, `nichibutsu/wiping_a.h` (`BSD-3-Clause`, Allard van der Bas)
#![forbid(unsafe_code)]

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer, Palette};
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{
    Ls259, WipingSound, decode_8x8_2bpp_packed, decode_8x8_4bpp_split_halves,
    decode_16x16_4bpp_split_halves, pal4bit, set_px,
};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

const CPU_CLOCK_HZ: f64 = 18_432_000.0 / 6.0; // 3.072 MHz
const REFRESH_HZ: f64 = 18_432_000.0 / 3.0 / (384.0 * 264.0); // 60.6060606... Hz

const SCREEN_W: u32 = 288;
const SCREEN_H: u32 = 224;
const VIS_Y_MIN: i32 = 16;

struct ClshroadShared {
    is_firebatl: bool,
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    work_ram: Vec<u8>,   // 0x8000..=0x95FF (5.5 KiB)
    shared_ram: Vec<u8>, // 0x9600..=0x97FF (512 bytes)
    extra_ram: Vec<u8>,  // 0x9800..=0x9DFF (1.5 KiB)
    spriteram: Vec<u8>,  // 0x9E00..=0x9FFF (512 bytes)
    vram0: Vec<u8>,      // 0xC000..=0xC7FF (2 KiB)
    vram1: Vec<u8>,      // 0xA800..=0xAFFF (2 KiB)
    vregs: [u8; 2],      // 0xB000..=0xB001 scroll X
    color_bank: u8,      // 0xB002 & 0x0F
    main_latch: Ls259,
    main_irq_mask: bool,
    sound_irq_mask: bool,
    flip_screen: bool,
    audio_reset: bool,
    audio_reset_pulse: bool,
    main_irq_pending: bool,
    sound_irq_pending: bool,
    sound: WipingSound,
    inputs: [u8; 4], // P1, P2, DSW1, DSW2 (active-low raw)
    free_play: bool,
}

impl ClshroadShared {
    fn reset(&mut self) {
        self.work_ram.fill(0);
        self.shared_ram.fill(0);
        self.extra_ram.fill(0);
        self.spriteram.fill(0);
        // MAME `clshroad_state::machine_reset`: initialize vram0 to 0xF0.
        self.vram0.fill(0xF0);
        self.vram1.fill(0);
        self.vregs = [0; 2];
        self.color_bank = 0;
        self.main_latch.reset();
        self.main_irq_mask = false;
        self.sound_irq_mask = false;
        self.flip_screen = false;
        self.audio_reset = self.is_firebatl;
        self.audio_reset_pulse = false;
        self.main_irq_pending = false;
        self.sound_irq_pending = false;
        self.sound.reset();
    }

    fn write_latch(&mut self, offset: u8, data: u8) {
        let on = (data & 1) != 0;
        let (old, new) = self.main_latch.write_bit(offset, on);
        match offset & 7 {
            0 if self.is_firebatl => {
                if !old && new {
                    self.audio_reset_pulse = true;
                }
                self.audio_reset = !new;
            }
            1 => {
                self.main_irq_mask = new;
                if !new {
                    self.main_irq_pending = false;
                }
            }
            3 => {
                self.sound_irq_mask = new;
                if !new {
                    self.sound_irq_pending = false;
                }
            }
            4 => self.flip_screen = new,
            _ => {}
        }
    }

    fn input_r(&self, offset: u16) -> u8 {
        let bit = (offset & 7) as u8;
        let mut res = 0u8;
        for (i, &inp) in self.inputs.iter().enumerate() {
            if ((!inp) & (1u8 << bit)) != 0 {
                res |= 1u8 << i;
            }
        }
        res
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];

        let mut p1b = 0xFFu8;
        if p1.has(ArcadePad::UP) {
            p1b &= !0x01;
        }
        if p1.has(ArcadePad::DOWN) {
            p1b &= !0x02;
        }
        if p1.has(ArcadePad::LEFT) {
            p1b &= !0x04;
        }
        if p1.has(ArcadePad::RIGHT) {
            p1b &= !0x08;
        }
        if self.is_firebatl {
            if p1.has(ArcadePad::BTN1) {
                p1b &= !0x10;
            }
            if p1.has(ArcadePad::BTN2) {
                p1b &= !0x20;
            }
        } else {
            if p1.has(ArcadePad::BTN2) {
                p1b &= !0x10;
            }
            if p1.has(ArcadePad::BTN1) {
                p1b &= !0x20;
            }
        }
        if p1.has(ArcadePad::COIN) {
            p1b &= !0x40;
        }

        let mut p2b = 0xFFu8;
        if p2.has(ArcadePad::UP) {
            p2b &= !0x01;
        }
        if p2.has(ArcadePad::DOWN) {
            p2b &= !0x02;
        }
        if p2.has(ArcadePad::LEFT) {
            p2b &= !0x04;
        }
        if p2.has(ArcadePad::RIGHT) {
            p2b &= !0x08;
        }
        if self.is_firebatl {
            if p2.has(ArcadePad::BTN1) {
                p2b &= !0x10;
            }
            if p2.has(ArcadePad::BTN2) {
                p2b &= !0x20;
            }
        } else {
            if p2.has(ArcadePad::BTN2) {
                p2b &= !0x10;
            }
            if p2.has(ArcadePad::BTN1) {
                p2b &= !0x20;
            }
        }
        if p1.has(ArcadePad::START) {
            p2b &= !0x40;
        }
        if p2.has(ArcadePad::START) {
            p2b &= !0x80;
        }

        let (dsw1, dsw2) = if self.is_firebatl {
            // Fire Battle: DSW1 lives=3 (0x03) + unknown 0x80; DSW2 1C_1C (0x03), Upright (0x00),
            // Demo Sounds On (0x00), Bonus 10K 30K+ (0x10), unused 0xE0.
            (0x83, 0xF3)
        } else {
            // Clash-Road: DSW1 1C_1C (0x03), Upright (0x00), Normal (0x18), Invuln Off (0x20), unused 0xC0.
            (0xFB, 0xFF)
        };

        self.inputs = [p1b, p2b, dsw1, dsw2];
    }
}

struct ClshroadMainBus<'a>(&'a mut ClshroadShared);

impl Z80Bus for ClshroadMainBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        let s = &*self.0;
        match addr {
            0x0000..=0x7FFF => s.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x8000..=0x95FF => s.work_ram[usize::from(addr - 0x8000)],
            0x9600..=0x97FF => s.shared_ram[usize::from(addr - 0x9600)],
            0x9800..=0x9DFF => s.extra_ram[usize::from(addr - 0x9800)],
            0x9E00..=0x9FFF => s.spriteram[usize::from(addr - 0x9E00)],
            0xA100..=0xA107 => s.input_r(addr - 0xA100),
            0xA800..=0xAFFF => s.vram1[usize::from(addr - 0xA800)],
            0xC000..=0xC7FF => s.vram0[usize::from(addr - 0xC000)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        let s = &mut *self.0;
        match addr {
            0x8000..=0x95FF => s.work_ram[usize::from(addr - 0x8000)] = val,
            0x9600..=0x97FF => s.shared_ram[usize::from(addr - 0x9600)] = val,
            0x9800..=0x9DFF => s.extra_ram[usize::from(addr - 0x9800)] = val,
            0x9E00..=0x9FFF => s.spriteram[usize::from(addr - 0x9E00)] = val,
            0xA000..=0xA007 => s.write_latch((addr - 0xA000) as u8, val),
            0xA800..=0xAFFF => s.vram1[usize::from(addr - 0xA800)] = val,
            0xB000..=0xB001 => s.vregs[usize::from(addr - 0xB000)] = val,
            0xB002 => s.color_bank = val & 0x0F,
            0xB003 => {} // unknown video reg
            0xC000..=0xC7FF => s.vram0[usize::from(addr - 0xC000)] = val,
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
        self.0.main_irq_pending
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.0.main_irq_pending = false;
        0xFF
    }
}

struct ClshroadAudioBus<'a>(&'a mut ClshroadShared);

impl Z80Bus for ClshroadAudioBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        let s = &*self.0;
        match addr {
            0x0000..=0x1FFF => s.audio_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x9600..=0x97FF => s.shared_ram[usize::from(addr - 0x9600)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        let s = &mut *self.0;
        match addr {
            0x4000..=0x7FFF => s.sound.write(addr - 0x4000, val),
            0x9600..=0x97FF => s.shared_ram[usize::from(addr - 0x9600)] = val,
            0xA000..=0xA007 => s.write_latch((addr - 0xA000) as u8, val),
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
        self.0.sound_irq_pending
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.0.sound_irq_pending = false;
        0xFF
    }
}

/// Clash-Road / Fire Battle arcade board driver.
pub struct ClshroadBoard {
    desc: &'static RomSetDesc,
    main_cpu: Z80Cpu,
    audio_cpu: Z80Cpu,
    shared: ClshroadShared,
    sprites: Vec<u8>,
    layer0: Vec<u8>,
    layer1: Vec<u8>,
    palette: Palette,
    // Fire Battle indirect lookup table for Layer 1 (256 entries -> 0..255).
    fb_layer1_lut: [u8; 256],
    fb: Framebuffer,
    mixer: AudioMixer,
    native_audio: Vec<i16>,
    frame_number: u64,
    out_sample_frac: f64,
    native_sample_frac: f64,
    main_frac: f64,
    audio_frac: f64,
    sound_irq_phase: f64,
    cpu_speed_percent: u32,
}

impl ClshroadBoard {
    /// Constructs a new [`ClshroadBoard`] from a validated ROM set.
    ///
    /// # Errors
    /// Returns an error if required ROM regions are missing.
    pub fn create(
        rom_set: &LoadedRomSet,
        config: &DriverConfig,
    ) -> Result<Box<dyn ArcadeDriver>, String> {
        let is_firebatl = rom_set.desc.shortname == "firebatl";
        let mut main_rom = rom_set.require_region("maincpu")?.to_vec();
        if is_firebatl && main_rom.len() > 0x6124 {
            // MAME `firebatl_state::init_firebatl`: protection check value.
            main_rom[0x6124] = 0x02;
        }

        let audio_rom = rom_set.require_region("audiocpu")?.to_vec();

        // `ROMREGION_INVERT` on `sprites` and `layer0` for all sets.
        let spr_inv: Vec<u8> = rom_set.require_region("sprites")?.iter().map(|&b| !b).collect();
        let l0_inv: Vec<u8> = rom_set.require_region("layer0")?.iter().map(|&b| !b).collect();
        let sprites = decode_16x16_4bpp_split_halves(&spr_inv);
        let layer0 = decode_16x16_4bpp_split_halves(&l0_inv);

        // `layer1`: 8x8x2 non-inverted for `firebatl`; 8x8x4 inverted for `clshroad*`.
        let l1_raw = rom_set.require_region("layer1")?;
        let layer1 = if is_firebatl {
            decode_8x8_2bpp_packed(l1_raw)
        } else {
            let l1_inv: Vec<u8> = l1_raw.iter().map(|&b| !b).collect();
            decode_8x8_4bpp_split_halves(&l1_inv)
        };

        let proms = rom_set.require_region("proms")?;
        let mut palette = Palette::new(256);
        for i in 0..256usize {
            let r = pal4bit(proms.get(i).copied().unwrap_or(0));
            let g = pal4bit(proms.get(i | 0x100).copied().unwrap_or(0));
            let b = pal4bit(proms.get(i | 0x200).copied().unwrap_or(0));
            palette.set_rgb(i, r, g, b);
        }

        let mut fb_layer1_lut = [0u8; 256];
        if is_firebatl {
            for (i, slot) in fb_layer1_lut.iter_mut().enumerate() {
                let hi = proms.get(0x300 + i).copied().unwrap_or(0) & 0x0F;
                let lo = proms.get(0x400 + i).copied().unwrap_or(0) & 0x0F;
                *slot = (hi << 4) | lo;
            }
        }

        let samples = rom_set.require_region("samples")?.to_vec();
        let native_rate = if is_firebatl { 48_000 } else { 24_000 };

        let shared = ClshroadShared {
            is_firebatl,
            main_rom,
            audio_rom,
            work_ram: vec![0u8; 0x1600],
            shared_ram: vec![0u8; 0x0200],
            extra_ram: vec![0u8; 0x0600],
            spriteram: vec![0u8; 0x0200],
            vram0: vec![0xF0u8; 0x0800],
            vram1: vec![0u8; 0x0800],
            vregs: [0; 2],
            color_bank: 0,
            main_latch: Ls259::default(),
            main_irq_mask: false,
            sound_irq_mask: false,
            flip_screen: false,
            audio_reset: is_firebatl,
            audio_reset_pulse: false,
            main_irq_pending: false,
            sound_irq_pending: false,
            sound: WipingSound::new(samples, native_rate),
            inputs: [0xFF; 4],
            free_play: config.free_play,
        };

        let mut board = Self {
            desc: rom_set.desc,
            main_cpu: crate::z80::power_on(),
            audio_cpu: crate::z80::power_on(),
            shared,
            sprites,
            layer0,
            layer1,
            palette,
            fb_layer1_lut,
            fb: Framebuffer::new(SCREEN_W, SCREEN_H),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            native_audio: Vec::with_capacity(1024),
            frame_number: 0,
            out_sample_frac: 0.0,
            native_sample_frac: 0.0,
            main_frac: 0.0,
            audio_frac: 0.0,
            sound_irq_phase: 0.0,
            cpu_speed_percent: config.cpu_speed_percent.clamp(25, 400),
        };
        board.reset();
        Ok(Box::new(board))
    }

    fn render_layer0(&mut self, is_b: bool) {
        let tile_count = self.layer0.len() / 256;
        if tile_count == 0 {
            return;
        }
        let flip = self.shared.flip_screen;
        let scrollx = i32::from(self.shared.vregs[0]) + (i32::from(self.shared.vregs[1]) << 8);
        let (dx, dy) = if self.shared.is_firebatl {
            if flip { (-0xB3, 1) } else { (-0x2A, 0) }
        } else if flip {
            (-0xB5, 0)
        } else {
            (-0x30, 0)
        };
        let color_base = usize::from(self.shared.color_bank) * 16;
        let trans_pen = if self.shared.is_firebatl { 0u8 } else { 0x0Fu8 };
        let vram_off = if is_b { 0x00 } else { 0x40 };

        for vis_y in 0..SCREEN_H as i32 {
            let raw_y = vis_y + VIS_Y_MIN;
            let fy = if flip { 255 - raw_y } else { raw_y };
            let map_y = (fy + dy) & 0xFF;
            let row = (map_y >> 4) as usize;
            let py = (map_y & 15) as usize;

            for sx in 0..SCREEN_W as i32 {
                let map_x = layer0_map_x(sx, scrollx, dx, flip);
                let col = (map_x >> 4) as usize;
                let px = (map_x & 15) as usize;

                let tile_idx = col + (row << 6);
                let code = usize::from(self.shared.vram0[tile_idx * 2 + vram_off]) % tile_count;
                let pen = self.layer0[code * 256 + py * 16 + px];
                if is_b && pen == trans_pen {
                    continue;
                }
                let c = self.palette.get((color_base + usize::from(pen)) & 0xFF);
                set_px(&mut self.fb, sx as u32, vis_y as u32, c);
            }
        }
    }

    fn render_sprites(&mut self) {
        let spr_count = self.sprites.len() / 256;
        if spr_count == 0 {
            return;
        }
        let flip = self.shared.flip_screen;
        for i in (0..self.shared.spriteram.len()).step_by(8) {
            let mut y = 240 - i32::from(self.shared.spriteram[i + 1]);
            let code = (usize::from(self.shared.spriteram[i + 3] & 0x3F)
                + (usize::from(self.shared.spriteram[i + 2]) << 6))
                % spr_count;
            let x = i32::from(self.shared.spriteram[i + 5])
                + (i32::from(self.shared.spriteram[i + 6]) << 8)
                - 0x4A / 2;
            let color = usize::from(self.shared.spriteram[i + 7] & 0x0F);
            let mut flipx = false;
            let mut flipy = false;
            if flip {
                y = 240 - y;
                flipx = true;
                flipy = true;
            }
            let base = code * 256;
            for row in 0..16i32 {
                let py = y + row - VIS_Y_MIN;
                if !(0..SCREEN_H as i32).contains(&py) {
                    continue;
                }
                let ty = if flipy { 15 - row } else { row } as usize;
                for col in 0..16i32 {
                    let px = x + col;
                    if !(0..SCREEN_W as i32).contains(&px) {
                        continue;
                    }
                    let tx = if flipx { 15 - col } else { col } as usize;
                    let pen = self.sprites[base + ty * 16 + tx];
                    if pen != 15 {
                        let c = self.palette.get((color * 16 + usize::from(pen)) & 0xFF);
                        set_px(&mut self.fb, px as u32, py as u32, c);
                    }
                }
            }
        }
    }

    fn render_layer1(&mut self) {
        let tile_count = self.layer1.len() / 64;
        if tile_count == 0 {
            return;
        }
        let flip = self.shared.flip_screen;
        for vis_y in 0..SCREEN_H as i32 {
            let raw_y = vis_y + VIS_Y_MIN;
            let fy = if flip { 255 - raw_y } else { raw_y };
            let row = (fy >> 3) as usize;
            let py = (fy & 7) as usize;
            for sx in 0..SCREEN_W as i32 {
                let fx = if flip { 287 - sx } else { sx };
                let col = (fx >> 3) as usize;
                let px = (fx & 7) as usize;

                // `tilemap_scan_rows_extra`: 36x32 virtual map packed into 32x32 VRAM.
                let ti = if col <= 0x01 {
                    row + (col + 0x1E) * 0x20
                } else if col >= 0x22 {
                    row + (col - 0x22) * 0x20
                } else if !(0x02..0x1E).contains(&row) {
                    0
                } else {
                    (col - 2) + row * 0x20
                };

                let code_lo = usize::from(self.shared.vram1[ti]);
                let attr = self.shared.vram1[ti + 0x400];

                if self.shared.is_firebatl {
                    let code = code_lo % tile_count;
                    let color = usize::from(attr & 0x3F);
                    let pen = usize::from(self.layer1[code * 64 + py * 8 + px]);
                    let indirect = self.fb_layer1_lut[(color * 4 + pen) & 0xFF];
                    if indirect != 0x0F {
                        set_px(
                            &mut self.fb,
                            sx as u32,
                            vis_y as u32,
                            self.palette.get(usize::from(indirect)),
                        );
                    }
                } else {
                    let code = (code_lo + (usize::from(attr & 0xF0) << 4)) % tile_count;
                    let color = usize::from(attr & 0x0F);
                    let pen = self.layer1[code * 64 + py * 8 + px];
                    if pen != 0x0F {
                        let c = self.palette.get((color * 16 + usize::from(pen)) & 0xFF);
                        set_px(&mut self.fb, sx as u32, vis_y as u32, c);
                    }
                }
            }
        }
    }

    fn render_video(&mut self) {
        self.render_layer0(false);
        self.render_layer0(true);
        self.render_sprites();
        self.render_layer1();
    }
}

impl ArcadeDriver for ClshroadBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "2x Z80 @ 3.072 MHz + Custom 8-ch Wave/Oneshot Sound".to_string()
    }

    fn reset(&mut self) {
        self.main_cpu = crate::z80::power_on();
        self.audio_cpu = crate::z80::power_on();
        self.shared.reset();
        self.mixer.reset();
        self.frame_number = 0;
        self.out_sample_frac = 0.0;
        self.native_sample_frac = 0.0;
        self.main_frac = 0.0;
        self.audio_frac = 0.0;
        self.sound_irq_phase = 0.0;
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.shared.free_play = config.free_play;
        self.cpu_speed_percent = config.cpu_speed_percent.clamp(25, 400);
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.shared.update_inputs(input);

        let exact_out = f64::from(DEFAULT_SAMPLE_RATE) / REFRESH_HZ + self.out_sample_frac;
        let out_samples = exact_out.floor() as usize;
        self.out_sample_frac = exact_out - out_samples as f64;

        let native_rate = f64::from(self.shared.sound.native_rate());
        let exact_native = native_rate / REFRESH_HZ + self.native_sample_frac;
        let native_samples = exact_native.floor() as usize;
        self.native_sample_frac = exact_native - native_samples as f64;

        const SLICES: usize = 1000;
        let speed = f64::from(self.cpu_speed_percent) / 100.0;
        let main_per_slice = (CPU_CLOCK_HZ * speed / REFRESH_HZ) / SLICES as f64;
        let audio_per_slice = (CPU_CLOCK_HZ / REFRESH_HZ) / SLICES as f64;
        let sound_irq_hz = if self.shared.is_firebatl { 120.0 } else { 82.75 };
        let irq_step = (sound_irq_hz / REFRESH_HZ) / SLICES as f64;

        self.native_audio.clear();
        if render_audio {
            self.native_audio.reserve(native_samples);
        }

        let mut native_done = 0usize;
        let vblank_slice = (SLICES * 240) / 264;
        let fire_vblank = self.shared.is_firebatl || (self.frame_number & 1) == 0;

        for slice in 0..SLICES {
            if slice == vblank_slice && fire_vblank && self.shared.main_irq_mask {
                self.shared.main_irq_pending = true;
            }
            self.sound_irq_phase += irq_step;
            if self.sound_irq_phase >= 1.0 {
                self.sound_irq_phase -= 1.0;
                if self.shared.sound_irq_mask && !self.shared.audio_reset {
                    self.shared.sound_irq_pending = true;
                }
            }

            self.main_frac += main_per_slice;
            let mt = self.main_frac.floor() as u64;
            self.main_frac -= mt as f64;
            if mt > 0 {
                let target = self.main_cpu.cycles().saturating_add(mt);
                let mut bus = ClshroadMainBus(&mut self.shared);
                self.main_cpu.run(&mut bus, target);
            }

            if self.shared.audio_reset_pulse {
                self.shared.audio_reset_pulse = false;
                self.audio_cpu = crate::z80::power_on();
            }

            self.audio_frac += audio_per_slice;
            let at = self.audio_frac.floor() as u64;
            self.audio_frac -= at as f64;
            if at > 0 && !self.shared.audio_reset {
                let target = self.audio_cpu.cycles().saturating_add(at);
                let mut bus = ClshroadAudioBus(&mut self.shared);
                self.audio_cpu.run(&mut bus, target);
            }

            let target_native = ((slice + 1) * native_samples) / SLICES;
            let gen_count = target_native.saturating_sub(native_done);
            if render_audio && gen_count > 0 {
                self.shared.sound.generate(gen_count, &mut self.native_audio);
            }
            native_done = target_native;
        }

        self.frame_number = self.frame_number.wrapping_add(1);

        if render_video {
            self.render_video();
        }

        self.mixer.begin_frame(out_samples);
        if render_audio {
            self.mixer.mix_resampled_mono(&self.native_audio, 256);
        }
        self.mixer.finish_frame(false);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.shared.work_ram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"CLSH", 1, |io, _| {
            self.main_cpu.state(io);
            self.audio_cpu.state(io);
            self.shared.work_ram.state(io);
            self.shared.shared_ram.state(io);
            self.shared.extra_ram.state(io);
            self.shared.spriteram.state(io);
            self.shared.vram0.state(io);
            self.shared.vram1.state(io);
            self.shared.vregs.state(io);
            self.shared.color_bank.state(io);
            self.shared.main_latch.state(io);
            self.shared.main_irq_mask.state(io);
            self.shared.sound_irq_mask.state(io);
            self.shared.flip_screen.state(io);
            self.shared.audio_reset.state(io);
            self.shared.audio_reset_pulse.state(io);
            self.shared.main_irq_pending.state(io);
            self.shared.sound_irq_pending.state(io);
            self.shared.sound.state(io);
            self.frame_number.state(io);
            self.out_sample_frac.state(io);
            self.native_sample_frac.state(io);
            self.main_frac.state(io);
            self.audio_frac.state(io);
            self.sound_irq_phase.state(io);
            self.mixer.state(io);
        });
    }
}

/// The layer 0 map column shown at screen column `sx`. MAME puts a tilemap's origin at
/// `dx - scroll` (`tilemap.cpp` effective_rowscroll), so column `sx` shows `sx + scroll - dx`.
fn layer0_map_x(sx: i32, scrollx: i32, dx: i32, flip: bool) -> i32 {
    if flip { (511 - sx - scrollx + dx) & 0x1FF } else { (sx + scrollx - dx) & 0x1FF }
}

#[cfg(test)]
mod tests {
    use super::layer0_map_x;

    #[test]
    fn layer0_shows_map_pixel_scroll_minus_dx_at_the_left_edge() {
        assert_eq!(layer0_map_x(0, 0, -0x30, false), 0x30);
        assert_eq!(layer0_map_x(10, 0x1F0, -0x2A, false), (10 + 0x1F0 + 0x2A) & 0x1FF);
    }
}
