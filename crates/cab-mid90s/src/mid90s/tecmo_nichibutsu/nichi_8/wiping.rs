//! Nichibutsu Wiping / Rug Rats arcade board driver.
//!
//! Hardware implementation derived from audited MAME `mame0289` sources:
//! - `nichibutsu/wiping.cpp` (`BSD-3-Clause`, Allard van der Bas)
//! - `nichibutsu/wiping_a.cpp`, `nichibutsu/wiping_a.h` (`BSD-3-Clause`, Allard van der Bas)
//! - `emu/video/resnet.cpp` (`BSD-3-Clause`, Couriersud)
#![forbid(unsafe_code)]

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer, Palette};
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{
    Ls259, WipingSound, combine_weights, compute_resistor_weights, decode_8x8_2bpp_packed,
    decode_16x16_2bpp_packed, set_px,
};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

const CPU_CLOCK_HZ: f64 = 18_432_000.0 / 6.0; // 3.072 MHz (both CPUs)
const REFRESH_HZ: f64 = 18_432_000.0 / 3.0 / (384.0 * 264.0); // 60.6060606... Hz
const SOUND_IRQ_HZ: f64 = 120.0;
const SOUND_NATIVE_RATE: u32 = 48_000;

const SCREEN_W: u32 = 288;
const SCREEN_H: u32 = 224;

struct WipingShared {
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    videoram: Vec<u8>,  // 0x8000..=0x83FF (1 KiB)
    colorram: Vec<u8>,  // 0x8400..=0x87FF (1 KiB)
    spriteram: Vec<u8>, // 0x8800..=0x8BFF (1 KiB)
    shared1: Vec<u8>,   // 0x9000..=0x93FF (1 KiB)
    shared2: Vec<u8>,   // 0x9800..=0x9BFF (1 KiB)
    work_ram: Vec<u8>,  // 0xB000..=0xB7FF (2 KiB)
    main_latch: Ls259,
    main_irq_mask: bool,
    sound_irq_mask: bool,
    flipscreen: bool,
    audio_reset: bool,
    audio_reset_pulse: bool,
    main_irq_pending: bool,
    sound_irq_pending: bool,
    sound: WipingSound,
    io_ports: [u8; 8],
    free_play: bool,
}

impl WipingShared {
    fn reset(&mut self) {
        self.videoram.fill(0);
        self.colorram.fill(0);
        self.spriteram.fill(0);
        self.shared1.fill(0);
        self.shared2.fill(0);
        self.work_ram.fill(0);
        self.main_latch.reset();
        self.main_irq_mask = false;
        self.sound_irq_mask = false;
        self.flipscreen = false;
        // LS259 Q3 starts 0 -> inverted reset line holds audio CPU in reset until Q3 = 1.
        self.audio_reset = true;
        self.audio_reset_pulse = false;
        self.main_irq_pending = false;
        self.sound_irq_pending = false;
        self.sound.reset();
    }

    fn write_latch(&mut self, offset: u8, data: u8) {
        let on = (data & 1) != 0;
        let (old, new) = self.main_latch.write_bit(offset, on);
        match offset & 7 {
            0 => {
                self.main_irq_mask = new;
                if !new {
                    self.main_irq_pending = false;
                }
            }
            1 => {
                self.sound_irq_mask = new;
                if !new {
                    self.sound_irq_pending = false;
                }
            }
            2 => self.flipscreen = new,
            3 => {
                let new_reset = !new;
                if !old && new {
                    self.audio_reset_pulse = true;
                }
                self.audio_reset = new_reset;
            }
            _ => {}
        }
    }

    fn ports_r(&self, offset: u16) -> u8 {
        let bit = (offset & 7) as u8;
        let mut res = 0u8;
        for (i, &p) in self.io_ports.iter().enumerate() {
            res |= ((p >> bit) & 1) << i;
        }
        res
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];

        let mut p1b = 0u8;
        if p1.has(ArcadePad::UP) {
            p1b |= 0x01;
        }
        if p1.has(ArcadePad::DOWN) {
            p1b |= 0x02;
        }
        if p1.has(ArcadePad::RIGHT) {
            p1b |= 0x04;
        }
        if p1.has(ArcadePad::LEFT) {
            p1b |= 0x08;
        }
        if p1.has(ArcadePad::BTN1) {
            p1b |= 0x10;
        }

        let mut p2b = 0u8;
        if p2.has(ArcadePad::UP) {
            p2b |= 0x01;
        }
        if p2.has(ArcadePad::DOWN) {
            p2b |= 0x02;
        }
        if p2.has(ArcadePad::RIGHT) {
            p2b |= 0x04;
        }
        if p2.has(ArcadePad::LEFT) {
            p2b |= 0x08;
        }
        if p2.has(ArcadePad::BTN1) {
            p2b |= 0x10;
        }

        // SYSTEM: bit 1 COIN1 (active low), bits 0+2 COIN2 (active low), bit 3 START1, bit 4 START2,
        // bit 5 Cabinet Upright (0x20), bit 6 Service (active high), bit 7 Bonus (0x00).
        let mut sys = 0x02 | 0x05 | 0x20;
        if p1.has(ArcadePad::COIN) {
            sys &= !0x02;
        }
        if p2.has(ArcadePad::COIN) {
            sys &= !0x05;
        }
        if p1.has(ArcadePad::START) {
            sys |= 0x08;
        }
        if p2.has(ArcadePad::START) {
            sys |= 0x10;
        }
        if input.service_active || p1.has(ArcadePad::TEST) || p1.has(ArcadePad::SERVICE) {
            sys |= 0x40;
        }

        // DSW: Coin B 1C_1C (0x01), Coin A 1C_1C (0x08) / Free Play (0x00), 3 Lives (0x40).
        let coin_a = if self.free_play { 0x00 } else { 0x08 };
        let dsw = 0x01 | coin_a | 0x40;

        self.io_ports = [p1b, p2b, 0, 0, 0, 0, sys, dsw];
    }
}

struct WipingMainBus<'a>(&'a mut WipingShared);

impl Z80Bus for WipingMainBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        let s = &*self.0;
        match addr {
            0x0000..=0x5FFF => s.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x8000..=0x83FF => s.videoram[usize::from(addr - 0x8000)],
            0x8400..=0x87FF => s.colorram[usize::from(addr - 0x8400)],
            0x8800..=0x8BFF => s.spriteram[usize::from(addr - 0x8800)],
            0x9000..=0x93FF => s.shared1[usize::from(addr - 0x9000)],
            0x9800..=0x9BFF => s.shared2[usize::from(addr - 0x9800)],
            0xA800..=0xA807 => s.ports_r(addr - 0xA800),
            0xB000..=0xB7FF => s.work_ram[usize::from(addr - 0xB000)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        let s = &mut *self.0;
        match addr {
            0x8000..=0x83FF => s.videoram[usize::from(addr - 0x8000)] = val,
            0x8400..=0x87FF => s.colorram[usize::from(addr - 0x8400)] = val,
            0x8800..=0x8BFF => s.spriteram[usize::from(addr - 0x8800)] = val,
            0x9000..=0x93FF => s.shared1[usize::from(addr - 0x9000)] = val,
            0x9800..=0x9BFF => s.shared2[usize::from(addr - 0x9800)] = val,
            0xA000..=0xA007 => s.write_latch((addr - 0xA000) as u8, val),
            0xB000..=0xB7FF => s.work_ram[usize::from(addr - 0xB000)] = val,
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

struct WipingAudioBus<'a>(&'a mut WipingShared);

impl Z80Bus for WipingAudioBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        let s = &*self.0;
        match addr {
            0x0000..=0x1FFF => s.audio_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x9000..=0x93FF => s.shared1[usize::from(addr - 0x9000)],
            0x9800..=0x9BFF => s.shared2[usize::from(addr - 0x9800)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        let s = &mut *self.0;
        match addr {
            0x4000..=0x7FFF => s.sound.write(addr - 0x4000, val),
            0x9000..=0x93FF => s.shared1[usize::from(addr - 0x9000)] = val,
            0x9800..=0x9BFF => s.shared2[usize::from(addr - 0x9800)] = val,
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

/// Wiping / Rug Rats arcade board driver.
pub struct WipingBoard {
    desc: &'static RomSetDesc,
    main_cpu: Z80Cpu,
    audio_cpu: Z80Cpu,
    shared: WipingShared,
    chars: Vec<u8>,
    sprites: Vec<u8>,
    palette: Palette,
    pen_indirect: [u8; 512],
    fb: Framebuffer,
    mixer: AudioMixer,
    native_audio: Vec<i16>,
    out_sample_frac: f64,
    native_sample_frac: f64,
    main_frac: f64,
    audio_frac: f64,
    sound_irq_phase: f64,
    cpu_speed_percent: u32,
}

impl WipingBoard {
    /// Constructs a new [`WipingBoard`] from a validated ROM set.
    ///
    /// # Errors
    /// Returns an error if required ROM regions are missing.
    pub fn create(
        rom_set: &LoadedRomSet,
        config: &DriverConfig,
    ) -> Result<Box<dyn ArcadeDriver>, String> {
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let audio_rom = rom_set.require_region("audiocpu")?.to_vec();
        let chars = decode_8x8_2bpp_packed(rom_set.require_region("chars")?);
        let sprites = decode_16x16_2bpp_packed(rom_set.require_region("sprites")?);
        let proms = rom_set.require_region("proms")?;
        let samples = rom_set.require_region("samples")?.to_vec();

        // Build 32 indirect RGB colors using resistor network weights.
        let nets = compute_resistor_weights(
            0.0,
            255.0,
            &[(&[1000, 470, 220], 470, 0), (&[1000, 470, 220], 470, 0), (&[470, 220], 470, 0)],
        );
        let mut palette = Palette::new(32);
        for i in 0..32usize {
            let p = proms.get(i).copied().unwrap_or(0);
            let r = combine_weights(&nets[0], &[p & 1, (p >> 1) & 1, (p >> 2) & 1]);
            let g = combine_weights(&nets[1], &[(p >> 3) & 1, (p >> 4) & 1, (p >> 5) & 1]);
            let b = combine_weights(&nets[2], &[(p >> 6) & 1, (p >> 7) & 1]);
            palette.set_rgb(i, r, g, b);
        }

        let mut pen_indirect = [0u8; 512];
        for (i, slot) in pen_indirect[0..256].iter_mut().enumerate() {
            *slot = proms.get(0x20 + (i ^ 0x03)).copied().unwrap_or(0) & 0x0F;
        }
        for i in 0..256usize {
            pen_indirect[256 + i] =
                (proms.get(0x120 + (i ^ 0x03)).copied().unwrap_or(0) & 0x0F) | 0x10;
        }

        let shared = WipingShared {
            main_rom,
            audio_rom,
            videoram: vec![0u8; 0x0400],
            colorram: vec![0u8; 0x0400],
            spriteram: vec![0u8; 0x0400],
            shared1: vec![0u8; 0x0400],
            shared2: vec![0u8; 0x0400],
            work_ram: vec![0u8; 0x0800],
            main_latch: Ls259::default(),
            main_irq_mask: false,
            sound_irq_mask: false,
            flipscreen: false,
            audio_reset: true,
            audio_reset_pulse: false,
            main_irq_pending: false,
            sound_irq_pending: false,
            sound: WipingSound::new(samples, SOUND_NATIVE_RATE),
            io_ports: [0; 8],
            free_play: config.free_play,
        };

        let mut board = Self {
            desc: rom_set.desc,
            main_cpu: crate::z80::power_on(),
            audio_cpu: crate::z80::power_on(),
            shared,
            chars,
            sprites,
            palette,
            pen_indirect,
            fb: Framebuffer::new(SCREEN_W, SCREEN_H),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            native_audio: Vec::with_capacity(1024),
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

    fn draw_chars(&mut self, high_pri_only: bool) {
        let char_count = self.chars.len() / 64;
        if char_count == 0 {
            return;
        }
        let flip = self.shared.flipscreen;
        for offs in (1..=0x3FFusize).rev() {
            let color_byte = self.shared.colorram[offs];
            if high_pri_only && (color_byte & 0x80) == 0 {
                continue;
            }
            let mx = (offs % 32) as i32;
            let my = (offs / 32) as i32;
            let (mut sx, mut sy) = if my < 2 {
                (my + 34, mx - 2)
            } else if my >= 30 {
                (my - 30, mx - 2)
            } else {
                (mx + 2, my - 2)
            };
            if flip {
                sx = 35 - sx;
                sy = 27 - sy;
            }
            if !(0..36).contains(&sx) || !(0..28).contains(&sy) {
                continue;
            }
            let code = usize::from(self.shared.videoram[offs]) % char_count;
            let color = usize::from(color_byte & 0x3F);
            let base = code * 64;
            for py in 0..8usize {
                let ty = if flip { 7 - py } else { py };
                let dy = (sy * 8) as u32 + py as u32;
                for px in 0..8usize {
                    let tx = if flip { 7 - px } else { px };
                    let pen = usize::from(self.chars[base + ty * 8 + tx]);
                    let indirect = self.pen_indirect[color * 4 + pen];
                    set_px(
                        &mut self.fb,
                        (sx * 8) as u32 + px as u32,
                        dy,
                        self.palette.get(usize::from(indirect)),
                    );
                }
            }
        }
    }

    fn draw_sprites(&mut self) {
        let spr_count = self.sprites.len() / 256;
        if spr_count == 0 {
            return;
        }
        let flip = self.shared.flipscreen;
        for offs in (0..128usize).step_by(2) {
            let s0 = self.shared.spriteram[offs];
            let s1 = self.shared.spriteram[offs + 1];
            let sx = i32::from(self.shared.spriteram[offs + 0x101])
                + (i32::from(self.shared.spriteram[offs + 0x81] & 1) << 8)
                - 40;
            let mut sy = 224 - i32::from(self.shared.spriteram[offs + 0x100]);
            let color = usize::from(s1 & 0x3F);
            let otherbank = usize::from(self.shared.spriteram[offs + 0x80] & 1);
            let mut flipy = (s0 & 0x40) != 0;
            let mut flipx = (s0 & 0x80) != 0;
            if flip {
                sy = 208 - sy;
                flipx = !flipx;
                flipy = !flipy;
            }
            let code = (usize::from(s0 & 0x3F) + 64 * otherbank) % spr_count;
            let base = code * 256;
            for row in 0..16i32 {
                let py = sy + row;
                if !(0..SCREEN_H as i32).contains(&py) {
                    continue;
                }
                let ty = if flipy { 15 - row } else { row } as usize;
                for col in 0..16i32 {
                    let px = sx + col;
                    if !(0..SCREEN_W as i32).contains(&px) {
                        continue;
                    }
                    let tx = if flipx { 15 - col } else { col } as usize;
                    let pen = usize::from(self.sprites[base + ty * 16 + tx]);
                    let indirect = self.pen_indirect[256 + color * 4 + pen];
                    if indirect != 0x1F {
                        set_px(
                            &mut self.fb,
                            px as u32,
                            py as u32,
                            self.palette.get(usize::from(indirect)),
                        );
                    }
                }
            }
        }
    }

    fn render_video(&mut self) {
        self.fb.clear(self.palette.get(0));
        self.draw_chars(false);
        self.draw_sprites();
        self.draw_chars(true);
    }
}

impl ArcadeDriver for WipingBoard {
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

        let exact_native = f64::from(SOUND_NATIVE_RATE) / REFRESH_HZ + self.native_sample_frac;
        let native_samples = exact_native.floor() as usize;
        self.native_sample_frac = exact_native - native_samples as f64;

        // 100 slices/frame (~6060 Hz quantum, matching MAME's 6000 Hz quantum).
        const SLICES: usize = 100;
        let speed = f64::from(self.cpu_speed_percent) / 100.0;
        let main_per_slice = (CPU_CLOCK_HZ * speed / REFRESH_HZ) / SLICES as f64;
        let audio_per_slice = (CPU_CLOCK_HZ / REFRESH_HZ) / SLICES as f64;
        let irq_step = (SOUND_IRQ_HZ / REFRESH_HZ) / SLICES as f64;

        self.native_audio.clear();
        if render_audio {
            self.native_audio.reserve(native_samples);
        }

        let mut native_done = 0usize;
        let vblank_slice = (SLICES * 224) / 264;

        for slice in 0..SLICES {
            if slice == vblank_slice && self.shared.main_irq_mask {
                self.shared.main_irq_pending = true;
            }
            self.sound_irq_phase += irq_step;
            if self.sound_irq_phase >= 1.0 {
                self.sound_irq_phase -= 1.0;
                if self.shared.sound_irq_mask && !self.shared.audio_reset {
                    self.shared.sound_irq_pending = true;
                }
            }

            // Step Main Z80.
            self.main_frac += main_per_slice;
            let mt = self.main_frac.floor() as u64;
            self.main_frac -= mt as f64;
            if mt > 0 {
                let target = self.main_cpu.cycles().saturating_add(mt);
                let mut bus = WipingMainBus(&mut self.shared);
                self.main_cpu.run(&mut bus, target);
            }

            if self.shared.audio_reset_pulse {
                self.shared.audio_reset_pulse = false;
                self.audio_cpu = crate::z80::power_on();
            }

            // Step Audio Z80 when out of reset.
            self.audio_frac += audio_per_slice;
            let at = self.audio_frac.floor() as u64;
            self.audio_frac -= at as f64;
            if at > 0 && !self.shared.audio_reset {
                let target = self.audio_cpu.cycles().saturating_add(at);
                let mut bus = WipingAudioBus(&mut self.shared);
                self.audio_cpu.run(&mut bus, target);
            }

            let target_native = ((slice + 1) * native_samples) / SLICES;
            let gen_count = target_native.saturating_sub(native_done);
            if render_audio && gen_count > 0 {
                self.shared.sound.generate(gen_count, &mut self.native_audio);
            }
            native_done = target_native;
        }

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
        io.section(*b"WIPE", 1, |io, _| {
            self.main_cpu.state(io);
            self.audio_cpu.state(io);
            self.shared.videoram.state(io);
            self.shared.colorram.state(io);
            self.shared.spriteram.state(io);
            self.shared.shared1.state(io);
            self.shared.shared2.state(io);
            self.shared.work_ram.state(io);
            self.shared.main_latch.state(io);
            self.shared.main_irq_mask.state(io);
            self.shared.sound_irq_mask.state(io);
            self.shared.flipscreen.state(io);
            self.shared.audio_reset.state(io);
            self.shared.audio_reset_pulse.state(io);
            self.shared.main_irq_pending.state(io);
            self.shared.sound_irq_pending.state(io);
            self.shared.sound.state(io);
            self.out_sample_frac.state(io);
            self.native_sample_frac.state(io);
            self.main_frac.state(io);
            self.audio_frac.state(io);
            self.sound_irq_phase.state(io);
            self.mixer.state(io);
        });
    }
}
