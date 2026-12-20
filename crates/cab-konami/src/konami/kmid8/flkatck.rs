//! Konami Flak Attack / MX5000 (`GX669`, 1987) arcade board driver.
//!
//! Hardware:
//! - Main CPU: Hitachi HD6309E @ 3.000 MHz (`24 MHz / 8`)
//! - Sound CPU: Zilog Z80 @ 3.579545 MHz
//! - Video: Konami `007121` tilemap/sprite controller, 512-entry direct little-endian
//!   xBGR555 palette RAM (`280x224` native, `ROT90`)
//! - Sound: Yamaha YM2151 OPM + Konami `007232` PCM @ 3.579545 MHz, Konami `007452` math
//!
//! Derived from audited MAME `mame0289` `flkatck.cpp` (`BSD-3-Clause`).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{K007232, YM2151, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_hd6309::{Bus as Hd6309Bus, Cpu as Hd6309};
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as Z80Bus, Cpu as Z80};

use crate::konami::chips::{
    ClipRect, GfxBank, K007121, K007452, KonamiPalFormat, KonamiPalette, KonamiSurface,
};
use crate::konami::kmid8::common::{
    K007232Runner, Ym2151Runner, frame_audio_samples, read_pad_with_stick, scale_cycles,
};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Static driver family identifier for Flak Attack / MX5000 boards.
pub const DRIVER_ID: &str = "flkatck";

const MAIN_CLOCK_HZ: f64 = 3_000_000.0;
const SOUND_CLOCK_HZ: f64 = 3_579_545.0;
const AUDIO_CLOCK_HZ: u32 = 3_579_545;
const REFRESH_HZ: f64 = 24_000_000.0 / 4.0 / (384.0 * 264.0);
const TOTAL_SCANLINES: usize = 264;
const LINES_PER_SLICE: usize = 4;
const SLICES_PER_FRAME: usize = TOTAL_SCANLINES / LINES_PER_SLICE;

struct FlkatckMainState {
    main_rom: Vec<u8>,
    work_ram: Vec<u8>,
    vram: [u8; 0x1000],
    spriteram: [u8; 0x1000],
    palette: KonamiPalette,
    k007121: K007121,
    main_bank: u8,
    sound_latch: u8,
    sound_irq_pulse: bool,
    main_irq_clear: bool,
    main_firq_clear: bool,
    main_nmi_clear: bool,
    port_coin: u8,
    port_p1: u8,
    port_p2: u8,
    dsw1: u8,
    dsw2: u8,
    dsw3: u8,
}

impl Hd6309Bus for FlkatckMainState {
    fn read(&mut self, addr: u16) -> u8 {
        let a = usize::from(addr);
        match addr {
            0x0020..=0x005F => self.k007121.scrollram[a - 0x0020],
            0x0400..=0x041F => {
                let off = a - 0x0400;
                match (off & 0x1C) >> 2 {
                    0 => {
                        if (off & 0x02) != 0 {
                            if (off & 0x01) != 0 { self.port_coin } else { self.dsw3 }
                        } else if (off & 0x01) != 0 {
                            self.port_p2
                        } else {
                            self.port_p1
                        }
                    }
                    1 if (off & 0x02) != 0 => {
                        if (off & 0x01) != 0 {
                            self.dsw1
                        } else {
                            self.dsw2
                        }
                    }
                    _ => 0,
                }
            }
            0x0800..=0x0BFF => self.palette.read_u8(a - 0x0800),
            0x1000..=0x1FFF => self.spriteram[a - 0x1000],
            0x2000..=0x2FFF => self.vram[a - 0x2000],
            0x3000..=0x3FFF => self.work_ram[a - 0x3000],
            0x4000..=0x5FFF => {
                let bank = usize::from(self.main_bank.min(2));
                let off = bank * 0x2000 + (a - 0x4000);
                self.main_rom.get(off).copied().unwrap_or(0xFF)
            }
            0x6000..=0xFFFF => self.main_rom.get(a).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        let a = usize::from(addr);
        match addr {
            0x0000..=0x0007 => {
                let (clr_nmi, clr_irq, clr_firq) = self.k007121.ctrl_w(a, val);
                if clr_nmi {
                    self.main_nmi_clear = true;
                }
                if clr_irq {
                    self.main_irq_clear = true;
                }
                if clr_firq {
                    self.main_firq_clear = true;
                }
            }
            0x0020..=0x005F => self.k007121.scrollram[a - 0x0020] = val,
            0x0400..=0x041F => {
                let off = a - 0x0400;
                match (off & 0x1C) >> 2 {
                    4 => {
                        if (val & 0x03) != 0x03 {
                            self.main_bank = val & 0x03;
                        }
                    }
                    5 => self.sound_latch = val,
                    6 => self.sound_irq_pulse = true,
                    _ => {} // watchdog / unused
                }
            }
            0x0800..=0x0BFF => self.palette.write_u8(a - 0x0800, val),
            0x1000..=0x1FFF => self.spriteram[a - 0x1000] = val,
            0x2000..=0x2FFF => self.vram[a - 0x2000] = val,
            0x3000..=0x3FFF => self.work_ram[a - 0x3000] = val,
            _ => {}
        }
    }
}

struct FlkatckSoundState {
    audio_rom: Vec<u8>,
    k007232_rom: Vec<u8>,
    sound_ram: [u8; 0x800],
    k007452: K007452,
    sound_latch: u8,
    irq_pending: bool,
    ym2151: Ym2151Runner,
    k007232: K007232Runner,
}

impl Z80Bus for FlkatckSoundState {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x7FFF => self.audio_rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0x8000..=0x87FF => self.sound_ram[usize::from(address - 0x8000)],
            0x9000..=0x9007 => self.k007452.read(usize::from(address - 0x9000)),
            0xA000 => self.sound_latch,
            0xB000..=0xB00D => {
                self.k007232.chip.read((address - 0xB000) as u8, Some(&self.k007232_rom))
            }
            0xC000..=0xC001 => self.ym2151.chip.read_status(),
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0x8000..=0x87FF => self.sound_ram[usize::from(address - 0x8000)] = value,
            0x9000..=0x9007 => self.k007452.write(usize::from(address - 0x9000), value),
            0xB000..=0xB00D => {
                let reg = (address - 0xB000) as u8;
                self.k007232.chip.write(reg, value, Some(&self.k007232_rom));
                if reg == 0x0C {
                    let v0 = (value >> 4) & 0x0F;
                    let v1 = value & 0x0F;
                    self.k007232.chip.set_volume(0, v0, v0);
                    self.k007232.chip.set_volume(1, v1, v1);
                }
            }
            0xC000 => self.ym2151.chip.write_address(value),
            0xC001 => self.ym2151.chip.write_data(value),
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.irq_pending
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.irq_pending = false;
        0xFF
    }
}

/// Konami Flak Attack / MX5000 arcade board driver.
pub struct FlkatckDriver {
    desc: &'static RomSetDesc,
    main_cpu: Hd6309,
    sound_cpu: Z80,
    main: FlkatckMainState,
    sound: FlkatckSoundState,
    gfx: GfxBank,
    surface: KonamiSurface,
    mixer: AudioMixer,
    config: DriverConfig,
    frame_number: u64,
    main_frac: f64,
    sound_frac: f64,
    audio_out: Vec<i16>,
}

impl FlkatckDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let audio_rom = rom_set.require_region("audiocpu")?.to_vec();
        let gfx_raw = rom_set.require_region("gfx")?;
        let k007232_rom = rom_set.require_region("k007232")?.to_vec();

        let gfx = GfxBank::decode_packed_4bpp_8x8(gfx_raw);
        let mut k = K007121::new();
        k.spr_dx = 40;
        k.spr_flip_dx = 16;

        let main = FlkatckMainState {
            main_rom,
            work_ram: vec![0; 0x1000],
            vram: [0; 0x1000],
            spriteram: [0; 0x1000],
            palette: KonamiPalette::new(512, KonamiPalFormat::Xbgr555Le),
            k007121: k,
            main_bank: 0,
            sound_latch: 0,
            sound_irq_pulse: false,
            main_irq_clear: false,
            main_firq_clear: false,
            main_nmi_clear: false,
            port_coin: 0xFF,
            port_p1: 0xFF,
            port_p2: 0xFF,
            dsw1: 0xFF,
            dsw2: 0x51,
            dsw3: 0xFF,
        };

        let sound = FlkatckSoundState {
            audio_rom,
            k007232_rom,
            sound_ram: [0; 0x800],
            k007452: K007452::new(),
            sound_latch: 0,
            irq_pending: false,
            ym2151: Ym2151Runner::new(AUDIO_CLOCK_HZ),
            k007232: K007232Runner::new(AUDIO_CLOCK_HZ),
        };

        let mut drv = Self {
            desc: rom_set.desc,
            main_cpu: Hd6309::new(),
            sound_cpu: crate::z80::power_on(),
            main,
            sound,
            gfx,
            surface: KonamiSurface::new(280, 224, 0, 16),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            config: *config,
            frame_number: 0,
            main_frac: 0.0,
            sound_frac: 0.0,
            audio_out: Vec::new(),
        };
        drv.update_dips();
        drv.reset();
        Ok(drv)
    }

    fn update_dips(&mut self) {
        let mut dsw1 = 0xFFu8;
        if self.config.free_play {
            dsw1 &= 0xF0;
        }
        let diff_bits: u8 = match self.config.difficulty {
            Difficulty::Easiest | Difficulty::Easy => 0x60,
            Difficulty::Default | Difficulty::Normal => 0x40,
            Difficulty::Hard => 0x20,
            Difficulty::Hardest => 0x00,
        };
        self.main.dsw1 = dsw1;
        self.main.dsw2 = 0x01 | 0x10 | diff_bits;
        self.main.dsw3 = 0xFF;
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = read_pad_with_stick(input, 0);
        let p2 = read_pad_with_stick(input, 1);

        let mut coin = 0xFFu8;
        if p1.has(ArcadePad::COIN) {
            coin &= !0x01;
        }
        if p2.has(ArcadePad::COIN) {
            coin &= !0x02;
        }
        if p1.has(ArcadePad::SERVICE) || input.service_active {
            coin &= !0x04;
        }
        if p1.has(ArcadePad::START) {
            coin &= !0x08;
        }
        if p2.has(ArcadePad::START) {
            coin &= !0x10;
        }
        self.main.port_coin = coin;

        let encode_p = |pad: ArcadePad| -> u8 {
            let mut b = 0xFFu8;
            if pad.has(ArcadePad::LEFT) {
                b &= !0x01;
            }
            if pad.has(ArcadePad::RIGHT) {
                b &= !0x02;
            }
            if pad.has(ArcadePad::UP) {
                b &= !0x04;
            }
            if pad.has(ArcadePad::DOWN) {
                b &= !0x08;
            }
            if pad.has(ArcadePad::BTN1) {
                b &= !0x10;
            }
            if pad.has(ArcadePad::BTN2) {
                b &= !0x20;
            }
            b
        };
        self.main.port_p1 = encode_p(p1);
        self.main.port_p2 = encode_p(p2);

        if input.service_active || p1.has(ArcadePad::TEST) {
            self.main.dsw3 &= !0x04;
        } else {
            self.main.dsw3 |= 0x04;
        }
    }

    fn render_video(&mut self) {
        let bg = self.main.palette.get(0x100);
        self.surface.clear(bg);

        let k = &self.main.k007121;
        let flip = k.flipscreen;
        let (clip0, clip1) = if flip {
            (
                ClipRect { min_x: 0, min_y: 0, max_x: 240, max_y: 224 },
                ClipRect { min_x: 240, min_y: 0, max_x: 280, max_y: 224 },
            )
        } else {
            (
                ClipRect { min_x: 40, min_y: 0, max_x: 280, max_y: 224 },
                ClipRect { min_x: 0, min_y: 0, max_x: 40, max_y: 224 },
            )
        };

        let ctrl_0 = k.ctrlram[0];
        let ctrl_2 = k.ctrlram[2];
        let ctrl_3 = k.ctrlram[3];
        let ctrl_4 = k.ctrlram[4];
        let ctrl_5 = k.ctrlram[5];
        let bit0 = ctrl_5 & 3;
        let bit1 = (ctrl_5 >> 2) & 3;
        let bit2 = (ctrl_5 >> 4) & 3;
        let bit3 = (ctrl_5 >> 6) & 3;
        let mask = (ctrl_4 & 0xF0) >> 4;
        let scrollx = i32::from(ctrl_0) - 40;
        let scrolly = i32::from(ctrl_2);

        // Tilemap A (opaque playfield)
        for sy in clip0.min_y..clip0.max_y {
            let vy = if flip { 255 - (sy + 16) } else { sy + 16 };
            let map_y = (vy.wrapping_add(scrolly)) & 0xFF;
            let row = (map_y >> 3) as usize;
            let ty = (map_y & 7) as usize;
            for sx in clip0.min_x..clip0.max_x {
                let vx = if flip { 279 - sx } else { sx };
                let map_x = (vx.wrapping_add(scrollx)) & 0xFF;
                let col = (map_x >> 3) as usize;
                let tx = (map_x & 7) as usize;
                let idx = (row << 5) | col;

                let attr = self.main.vram[idx];
                let code_lo = self.main.vram[idx + 0x400];
                let mut bank = usize::from((attr >> (bit0 + 3)) & 1)
                    | (usize::from((attr >> (bit1 + 3)) & 1) << 1)
                    | (usize::from((attr >> (bit2 + 3)) & 1) << 2)
                    | (usize::from((attr >> (bit3 + 3)) & 1) << 3);
                bank = (bank & !usize::from(mask)) | usize::from(ctrl_4 & mask);
                bank =
                    usize::from((attr & 0x80) >> 7) | (bank << 1) | (usize::from(ctrl_3 & 1) << 5);
                if attr == 0x0D && ctrl_0 == 0 && ctrl_2 == 0 {
                    bank = 0;
                }
                let code = usize::from(code_lo) + (bank << 8);
                let tile = self.gfx.tile(code);
                if tile.len() < 64 {
                    continue;
                }
                let fy = (attr & 0x20) != 0;
                let py = if fy { 7 - ty } else { ty };
                let pen = tile[py * 8 + tx];
                let pal_idx = ((usize::from(attr & 0x0F) + 16) << 4) | usize::from(pen);
                let rgba = self.main.palette.get(pal_idx);
                self.surface.put_tile_pixel(sx as usize, sy as usize, rgba, 0, 0xFF);
            }
        }

        // Sprites (direct palette 0..255)
        self.main.k007121.draw_sprites(
            &mut self.surface,
            clip0,
            &self.gfx,
            &self.main.palette,
            None,
            0,
            u32::MAX,
            |num, raw_color, _| (num, raw_color),
        );

        // Tilemap B (score/HUD layer at clip1)
        for sy in clip1.min_y..clip1.max_y {
            let vy = if flip { 255 - (sy + 16) } else { sy + 16 };
            let row = ((vy & 0xFF) >> 3) as usize;
            let ty = (vy & 7) as usize;
            for sx in clip1.min_x..clip1.max_x {
                let vx = if flip { 279 - sx } else { sx };
                let col = ((vx & 0xFF) >> 3) as usize;
                let tx = (vx & 7) as usize;
                let idx = (row << 5) | col;
                let attr = self.main.vram[idx + 0x800];
                let code = usize::from(self.main.vram[idx + 0xC00]);
                let tile = self.gfx.tile(code);
                if tile.len() < 64 {
                    continue;
                }
                let pen = tile[ty * 8 + tx];
                if pen == 0 {
                    continue;
                }
                let pal_idx = ((usize::from(attr & 0x0F) + 16) << 4) | usize::from(pen);
                let rgba = self.main.palette.get(pal_idx);
                self.surface.put_tile_pixel(sx as usize, sy as usize, rgba, 0, 0xFF);
            }
        }
    }
}

impl ArcadeDriver for FlkatckDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Konami GX669: HD6309E @ 3.00 MHz, Z80 @ 3.58 MHz, K007121, YM2151, K007232".to_owned()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);

        let samples = frame_audio_samples(DEFAULT_SAMPLE_RATE, REFRESH_HZ);
        if render_audio {
            self.mixer.begin_frame(samples);
        }
        self.sound.ym2151.begin_frame();
        self.sound.k007232.begin_frame();

        let main_frame_cycles = scale_cycles(
            (MAIN_CLOCK_HZ / REFRESH_HZ).round() as u64,
            self.config.cpu_speed_percent,
        ) as f64;
        let sound_frame_cycles = SOUND_CLOCK_HZ / REFRESH_HZ;
        let audio_frame_clocks = f64::from(AUDIO_CLOCK_HZ) / REFRESH_HZ;

        let main_per_slice = main_frame_cycles / (SLICES_PER_FRAME as f64);
        let sound_per_slice = sound_frame_cycles / (SLICES_PER_FRAME as f64);
        let audio_per_slice = audio_frame_clocks / (SLICES_PER_FRAME as f64);

        for slice in 0..SLICES_PER_FRAME {
            let scanline = slice * LINES_PER_SLICE;
            if scanline.is_multiple_of(16) {
                let c7 = self.main.k007121.ctrlram[7];
                if scanline == 240 {
                    if (c7 & 0x02) != 0 {
                        self.main_cpu.set_irq(true);
                    }
                    self.main.k007121.buffer_sprites(&self.main.spriteram);
                }
            }

            self.main_frac += main_per_slice;
            while self.main_frac >= 1.0 {
                let cyc = self.main_cpu.step(&mut self.main);
                self.main_frac -= f64::from(cyc);
                if self.main.main_irq_clear {
                    self.main.main_irq_clear = false;
                    self.main_cpu.set_irq(false);
                }
                if self.main.main_firq_clear {
                    self.main.main_firq_clear = false;
                    self.main_cpu.set_firq(false);
                }
                if self.main.main_nmi_clear {
                    self.main.main_nmi_clear = false;
                    self.main_cpu.set_nmi(false);
                }
                if self.main.sound_irq_pulse {
                    self.main.sound_irq_pulse = false;
                    self.sound.sound_latch = self.main.sound_latch;
                    self.sound.irq_pending = true;
                }
            }
            self.sound.sound_latch = self.main.sound_latch;

            self.sound_frac += sound_per_slice;
            let z80_cycles = self.sound_frac as u64;
            if z80_cycles > 0 {
                self.sound_frac -= z80_cycles as f64;
                let target = self.sound_cpu.cycles().saturating_add(z80_cycles);
                self.sound_cpu.run(&mut self.sound, target);
            }

            self.sound.ym2151.advance(audio_per_slice, render_audio);
            self.sound.k007232.advance(audio_per_slice, &self.sound.k007232_rom, render_audio);
        }

        if render_video {
            self.render_video();
        }
        if render_audio {
            self.sound.ym2151.mix_into(&mut self.mixer, route(0.60, YM2151));
            self.sound.k007232.mix_sum_into(&mut self.mixer, route(0.30, K007232));
            self.audio_out.clear();
            self.audio_out.extend_from_slice(self.mixer.finish_frame(false));
        } else {
            self.audio_out.clear();
        }
        self.frame_number = self.frame_number.wrapping_add(1);
    }

    fn reset(&mut self) {
        self.main.work_ram.fill(0);
        self.main.vram.fill(0);
        self.main.spriteram.fill(0);
        self.main.palette.reset();
        self.main.k007121.reset();
        self.main.main_bank = 0;
        self.main.sound_latch = 0;
        self.main.sound_irq_pulse = false;
        self.main.main_irq_clear = false;
        self.main.main_firq_clear = false;
        self.main.main_nmi_clear = false;

        self.sound.sound_ram.fill(0);
        self.sound.k007452.reset();
        self.sound.sound_latch = 0;
        self.sound.irq_pending = false;
        self.sound.ym2151.reset();
        self.sound.k007232.reset();
        self.sound.k007232.chip.set_bank(0, 0x20000);

        self.main_cpu.reset(&mut self.main);
        self.sound_cpu.reset();
        self.mixer.reset();
        self.frame_number = 0;
        self.main_frac = 0.0;
        self.sound_frac = 0.0;
        self.audio_out.clear();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        self.surface.as_video_frame()
    }

    fn audio_samples(&self) -> &[i16] {
        &self.audio_out
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
        self.update_dips();
    }

    fn fast_boot_frames(&self) -> usize {
        120
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"FLKA", 1, |io, _| {
            self.main_cpu.state(io);
            self.sound_cpu.state(io);
            io.bytes(&mut self.main.work_ram);
            io.bytes(&mut self.main.vram);
            io.bytes(&mut self.main.spriteram);
            self.main.palette.state(io);
            self.main.k007121.state(io);
            self.main.main_bank.state(io);
            self.main.sound_latch.state(io);
            self.main.sound_irq_pulse.state(io);
            self.main.main_irq_clear.state(io);
            self.main.main_firq_clear.state(io);
            self.main.main_nmi_clear.state(io);

            io.bytes(&mut self.sound.sound_ram);
            self.sound.k007452.state(io);
            self.sound.sound_latch.state(io);
            self.sound.irq_pending.state(io);
            self.sound.ym2151.state(io);
            self.sound.k007232.state(io);

            self.frame_number.state(io);
            self.main_frac.state(io);
            self.sound_frac.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main.work_ram)
    }
}

/// Constructs a Konami Flak Attack / MX5000 driver instance.
///
/// # Errors
/// Returns an error if any required ROM region is missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(FlkatckDriver::new(rom_set, config)?))
}
