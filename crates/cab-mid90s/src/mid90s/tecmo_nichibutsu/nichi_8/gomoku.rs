//! Nichibutsu Gomoku Narabe Renju arcade board driver.
//!
//! Hardware implementation derived from audited MAME `mame0289` sources:
//! - `nichibutsu/gomoku.cpp` (`BSD-3-Clause`, Takahiro Nogi, David Haywood)
//! - `nichibutsu/gomoku_a.cpp`, `nichibutsu/gomoku_a.h` (`BSD-3-Clause`, David Haywood, Takahiro Nogi)
#![forbid(unsafe_code)]

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer, Palette};
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{GomokuSound, Ls259, decode_8x8_2bpp_packed, set_px};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

const MAIN_CLOCK_HZ: f64 = 18_432_000.0 / 12.0; // 1.536 MHz
const REFRESH_HZ: f64 = 60.0;

const SCREEN_W: u32 = 256;
const SCREEN_H: u32 = 224;
const VIS_Y_MIN: usize = 16;

struct GomokuState {
    main_rom: Vec<u8>,
    work_ram: Vec<u8>, // 0x4800..=0x4FFF (2 KiB)
    videoram: Vec<u8>, // 0x5000..=0x53FF (1 KiB)
    colorram: Vec<u8>, // 0x5400..=0x57FF (1 KiB)
    bgram: Vec<u8>,    // 0x5800..=0x58FF (256 bytes)
    latch: Ls259,
    flipscreen: bool,
    bg_dispsw: bool,
    irq_pending: bool,
    sound: GomokuSound,
    inputs: [u8; 3], // IN0, IN1, DSW
    free_play: bool,
}

impl GomokuState {
    fn reset(&mut self) {
        self.work_ram.fill(0);
        self.videoram.fill(0);
        self.colorram.fill(0);
        self.bgram.fill(0);
        self.latch.reset();
        self.flipscreen = false;
        self.bg_dispsw = false;
        self.irq_pending = false;
        self.sound.reset();
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];

        let mut in0 = 0u8;
        if p1.has(ArcadePad::UP) {
            in0 |= 0x01;
        }
        if p1.has(ArcadePad::DOWN) {
            in0 |= 0x02;
        }
        if p1.has(ArcadePad::LEFT) {
            in0 |= 0x04;
        }
        if p1.has(ArcadePad::RIGHT) {
            in0 |= 0x08;
        }
        if p2.has(ArcadePad::UP) {
            in0 |= 0x10;
        }
        if p2.has(ArcadePad::DOWN) {
            in0 |= 0x20;
        }
        if p2.has(ArcadePad::LEFT) {
            in0 |= 0x40;
        }
        if p2.has(ArcadePad::RIGHT) {
            in0 |= 0x80;
        }

        // IN1: P1 BTN1, P2 BTN1, START1, START2, Upright (0x10), Service Coin, COIN1, COIN2.
        let mut in1 = 0x10u8;
        if p1.has(ArcadePad::BTN1) {
            in1 |= 0x01;
        }
        if p2.has(ArcadePad::BTN1) {
            in1 |= 0x02;
        }
        if p1.has(ArcadePad::START) {
            in1 |= 0x04;
        }
        if p2.has(ArcadePad::START) {
            in1 |= 0x08;
        }
        if p1.has(ArcadePad::SERVICE) {
            in1 |= 0x20;
        }
        if p1.has(ArcadePad::COIN) {
            in1 |= 0x40;
        }
        if p2.has(ArcadePad::COIN) {
            in1 |= 0x80;
        }

        let mut dsw = if self.free_play { 0x30u8 } else { 0x00u8 };
        if input.service_active || p1.has(ArcadePad::TEST) {
            dsw |= 0x01;
        }
        self.inputs = [in0, in1, dsw];
    }

    fn input_port_r(&self, offset: u16) -> u8 {
        let bit = (offset & 7) as u8;
        let mut res = 0u8;
        for (i, &inp) in self.inputs.iter().enumerate() {
            res |= ((inp >> bit) & 1) << i;
        }
        res | 0xF8
    }
}

struct GomokuBus<'a>(&'a mut GomokuState);

impl Z80Bus for GomokuBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        let s = &*self.0;
        match addr {
            0x0000..=0x47FF => s.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x4800..=0x4FFF => s.work_ram[usize::from(addr - 0x4800)],
            0x5000..=0x53FF => s.videoram[usize::from(addr - 0x5000)],
            0x5400..=0x57FF => s.colorram[usize::from(addr - 0x5400)],
            0x5800..=0x58FF => s.bgram[usize::from(addr - 0x5800)],
            0x7800..=0x7807 => s.input_port_r(addr - 0x7800),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        let s = &mut *self.0;
        match addr {
            0x4800..=0x4FFF => s.work_ram[usize::from(addr - 0x4800)] = val,
            0x5000..=0x53FF => s.videoram[usize::from(addr - 0x5000)] = val,
            0x5400..=0x57FF => s.colorram[usize::from(addr - 0x5400)] = val,
            0x5800..=0x58FF => s.bgram[usize::from(addr - 0x5800)] = val,
            0x6000..=0x601F => s.sound.sound1_w((addr - 0x6000) as u8, val),
            0x6800..=0x681F => s.sound.sound2_w((addr - 0x6800) as u8, val),
            0x7000..=0x7007 => {
                // `ls259_device::write_d1` uses bit 1 of data.
                let idx = (addr - 0x7000) as u8;
                let state = (val & 0x02) != 0;
                s.latch.write_bit(idx, state);
                match idx {
                    1 => s.flipscreen = !state,
                    2 => s.bg_dispsw = !state,
                    _ => {}
                }
            }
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
        self.0.irq_pending
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.0.irq_pending = false;
        0xFF
    }
}

/// Gomoku Narabe Renju arcade board driver.
pub struct GomokuBoard {
    desc: &'static RomSetDesc,
    cpu: Z80Cpu,
    state: GomokuState,
    chars: Vec<u8>,
    bg_x: Vec<u8>,
    bg_y: Vec<u8>,
    bg_d: Vec<u8>,
    bg_bitmap: Vec<u8>, // 256 * 256 static board palette indices
    palette: Palette,
    fb: Framebuffer,
    mixer: AudioMixer,
    native_audio: Vec<i16>,
    cpu_frac: f64,
    cpu_speed_percent: u32,
}

impl GomokuBoard {
    /// Constructs a new [`GomokuBoard`] from a validated ROM set.
    ///
    /// # Errors
    /// Returns an error if required ROM regions are missing.
    pub fn create(
        rom_set: &LoadedRomSet,
        config: &DriverConfig,
    ) -> Result<Box<dyn ArcadeDriver>, String> {
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let chars = decode_8x8_2bpp_packed(rom_set.require_region("chars")?);
        let sound_rom = rom_set.require_region("gomoku")?.to_vec();
        let proms = rom_set.require_region("proms")?;
        let bg_x = rom_set.require_region("bg_x")?.to_vec();
        let bg_y = rom_set.require_region("bg_y")?.to_vec();
        let bg_d = rom_set.require_region("bg_d")?.to_vec();

        let mut palette = Palette::new(64);
        for (i, &p) in proms.iter().take(64).enumerate() {
            let r = 0x21 * (p & 1) + 0x47 * ((p >> 1) & 1) + 0x97 * ((p >> 2) & 1);
            let g = 0x21 * ((p >> 3) & 1) + 0x47 * ((p >> 4) & 1) + 0x97 * ((p >> 5) & 1);
            let b = 0x47 * ((p >> 6) & 1) + 0x97 * ((p >> 7) & 1);
            palette.set_rgb(i, r, g, b);
        }

        // Pre-render static Go board background bitmap from bg_x/bg_y/bg_d PROMs.
        let mut bg_bitmap = vec![0x20u8; 256 * 256];
        for y in 0..256usize {
            let by = usize::from(bg_y.get(y).copied().unwrap_or(0));
            for x in 0..256usize {
                let bx = usize::from(bg_x.get(x).copied().unwrap_or(0));
                let bgdata = bg_d.get((bx + (by << 4)) & 0xFF).copied().unwrap_or(0);
                let mut color = 0x20u8;
                if (bgdata & 0x01) != 0 {
                    color = 0x21;
                }
                if (bgdata & 0x02) != 0 {
                    color = 0x20;
                }
                let dy = 255usize.wrapping_sub(y).wrapping_sub(1) & 0xFF;
                let dx = 255usize.wrapping_sub(x).wrapping_add(7) & 0xFF;
                bg_bitmap[dy * 256 + dx] = color;
            }
        }

        let state = GomokuState {
            main_rom,
            work_ram: vec![0u8; 0x0800],
            videoram: vec![0u8; 0x0400],
            colorram: vec![0u8; 0x0400],
            bgram: vec![0u8; 0x0100],
            latch: Ls259::default(),
            flipscreen: false,
            bg_dispsw: false,
            irq_pending: false,
            sound: GomokuSound::new(sound_rom),
            inputs: [0, 0x10, 0],
            free_play: config.free_play,
        };

        let mut board = Self {
            desc: rom_set.desc,
            cpu: crate::z80::power_on(),
            state,
            chars,
            bg_x,
            bg_y,
            bg_d,
            bg_bitmap,
            palette,
            fb: Framebuffer::new(SCREEN_W, SCREEN_H),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            native_audio: Vec::with_capacity(1024),
            cpu_frac: 0.0,
            cpu_speed_percent: config.cpu_speed_percent.clamp(25, 400),
        };
        board.reset();
        Ok(Box::new(board))
    }

    fn render_video(&mut self) {
        // 1. Background layer (board + stones + cursor).
        if self.state.bg_dispsw {
            for vis_y in 0..SCREEN_H as usize {
                let raw_y = vis_y + VIS_Y_MIN;
                for x in 0..SCREEN_W as usize {
                    let c = self.palette.get(usize::from(self.bg_bitmap[raw_y * 256 + x]));
                    set_px(&mut self.fb, x as u32, vis_y as u32, c);
                }
            }
            for y in 0..256i32 {
                let by = usize::from(self.bg_y.get(y as usize).copied().unwrap_or(0));
                let dy = (255 - y - 1) & 0xFF;
                if !(VIS_Y_MIN as i32..(VIS_Y_MIN + SCREEN_H as usize) as i32).contains(&dy) {
                    continue;
                }
                let vis_y = (dy - VIS_Y_MIN as i32) as u32;
                let row_idx = ((255 - y - 10) / 14) << 4;
                for x in 0..256i32 {
                    let bx = usize::from(self.bg_x.get(x as usize).copied().unwrap_or(0));
                    let bgdata = self.bg_d.get((bx + (by << 4)) & 0xFF).copied().unwrap_or(0);
                    if (bgdata & 0x0C) == 0 {
                        continue;
                    }
                    let bgoffs = (((255 - x - 2) / 14) | row_idx) & 0xFF;
                    let bgram = self.state.bgram[bgoffs as usize];
                    let dx = ((255 - x + 7) & 0xFF) as u32;
                    if (bgdata & 0x04) != 0 {
                        if (bgram & 0x01) != 0 {
                            set_px(&mut self.fb, dx, vis_y, self.palette.get(0x2F));
                        } else if (bgram & 0x02) != 0 {
                            set_px(&mut self.fb, dx, vis_y, self.palette.get(0x22));
                        }
                    }
                    if (bgdata & 0x08) != 0 {
                        if (bgram & 0x04) != 0 {
                            set_px(&mut self.fb, dx, vis_y, self.palette.get(0x2F));
                        } else if (bgram & 0x08) != 0 {
                            set_px(&mut self.fb, dx, vis_y, self.palette.get(0x22));
                        }
                    }
                }
            }
        } else {
            self.fb.clear(self.palette.get(0x20));
        }

        // 2. Foreground 32x32 8x8 tilemap (transparent pen 0).
        let char_count = self.chars.len() / 64;
        if char_count == 0 {
            return;
        }
        for row in 2..30usize {
            let vis_y0 = (row * 8 - VIS_Y_MIN) as u32;
            for col in 0..32usize {
                let idx = row * 32 + col;
                let code = usize::from(self.state.videoram[idx]) % char_count;
                let attr = self.state.colorram[idx];
                let color = usize::from(attr & 0x0F);
                let flipx = (attr & 0x40) != 0;
                let flipy = (attr & 0x80) != 0;
                let base = code * 64;
                for py in 0..8usize {
                    let ty = if flipy { 7 - py } else { py };
                    for px in 0..8usize {
                        let tx = if flipx { 7 - px } else { px };
                        let pen = self.chars[base + ty * 8 + tx];
                        if pen != 0 {
                            let c = self.palette.get((color * 4 + usize::from(pen)) & 0x3F);
                            set_px(&mut self.fb, (col * 8 + px) as u32, vis_y0 + py as u32, c);
                        }
                    }
                }
            }
        }
    }
}

impl ArcadeDriver for GomokuBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Z80 @ 1.536 MHz + Custom 4-ch Wave/Oneshot Sound".to_string()
    }

    fn reset(&mut self) {
        self.cpu = crate::z80::power_on();
        self.state.reset();
        self.mixer.reset();
        self.cpu_frac = 0.0;
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.state.free_play = config.free_play;
        self.cpu_speed_percent = config.cpu_speed_percent.clamp(25, 400);
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.update_inputs(input);

        let speed = f64::from(self.cpu_speed_percent) / 100.0;
        let native_samples = (f64::from(GomokuSound::NATIVE_RATE) / REFRESH_HZ).round() as usize; // 800
        let out_samples = (f64::from(DEFAULT_SAMPLE_RATE) / REFRESH_HZ).round() as usize; // 735

        // Run in 16 slices per frame so mid-frame sound writes are captured cleanly.
        const SLICES: usize = 16;
        let cycles_per_slice = (MAIN_CLOCK_HZ * speed / REFRESH_HZ) / SLICES as f64;
        let samples_per_slice = native_samples / SLICES;

        self.native_audio.clear();
        if render_audio {
            self.native_audio.reserve(native_samples);
        }

        for slice in 0..SLICES {
            if slice == SLICES - 1 {
                self.state.irq_pending = true;
            }
            self.cpu_frac += cycles_per_slice;
            let ticks = self.cpu_frac.floor() as u64;
            self.cpu_frac -= ticks as f64;
            if ticks > 0 {
                let target = self.cpu.cycles().saturating_add(ticks);
                let mut bus = GomokuBus(&mut self.state);
                self.cpu.run(&mut bus, target);
            }
            if render_audio {
                self.state.sound.generate(samples_per_slice, &mut self.native_audio);
            }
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
        Some(&mut self.state.work_ram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"GOMK", 1, |io, _| {
            self.cpu.state(io);
            self.state.work_ram.state(io);
            self.state.videoram.state(io);
            self.state.colorram.state(io);
            self.state.bgram.state(io);
            self.state.latch.state(io);
            self.state.flipscreen.state(io);
            self.state.bg_dispsw.state(io);
            self.state.irq_pending.state(io);
            self.state.sound.state(io);
            self.cpu_frac.state(io);
            self.mixer.state(io);
        });
    }
}
