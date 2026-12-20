//! Konami Fast Lane (`GX752`, 1987) arcade board driver.
//!
//! Hardware:
//! - Main CPU: Hitachi HD6309E @ 3.000 MHz (`24 MHz / 8`)
//! - Video: Konami `007121` tilemap/sprite controller, 1024-entry big-endian xBGR555
//!   palette RAM + 256x4 color lookup PROM (`280x224` native, `ROT90`)
//! - Protection/Math: Konami `051733`
//! - Sound: Dual Konami `007232` PCM chips @ 3.579545 MHz
//!
//! Derived from audited MAME `mame0289` `fastlane.cpp` (`BSD-3-Clause`).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{K007232, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_hd6309::{Bus as Hd6309Bus, Cpu as Hd6309};
use forge_state::{StateIo, Stateful};

use crate::konami::chips::{
    ClipRect, GfxBank, K007121, K051733, KonamiPalFormat, KonamiPalette, KonamiSurface,
};
use crate::konami::kmid8::common::{
    K007232Runner, frame_audio_samples, read_pad_with_stick, scale_cycles,
};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Static driver family identifier for Fast Lane boards.
pub const DRIVER_ID: &str = "fastlane";

const MAIN_CLOCK_HZ: f64 = 3_000_000.0;
const AUDIO_CLOCK_HZ: u32 = 3_579_545;
const REFRESH_HZ: f64 = 24_000_000.0 / 4.0 / (384.0 * 264.0);
const TOTAL_SCANLINES: usize = 264;
const LINES_PER_SLICE: usize = 4;
const SLICES_PER_FRAME: usize = TOTAL_SCANLINES / LINES_PER_SLICE;

struct FastlaneBus {
    main_rom: Vec<u8>,
    k007232_rom: [Vec<u8>; 2],
    work_ram: Vec<u8>,
    videoram: [[u8; 0x800]; 2],
    spriteram: [u8; 0x1000],
    palette: KonamiPalette,
    k007121: K007121,
    k051733: K051733,
    k007232: [K007232Runner; 2],
    prg_bank: u8,
    main_irq_clear: bool,
    main_firq_clear: bool,
    main_nmi_clear: bool,
    port_system: u8,
    port_p1: u8,
    port_p2: u8,
    dsw1: u8,
    dsw2: u8,
    dsw3: u8,
}

impl Hd6309Bus for FastlaneBus {
    fn read(&mut self, addr: u16) -> u8 {
        let a = usize::from(addr);
        match addr {
            0x0020..=0x005F => self.k007121.scrollram[a - 0x0020],
            0x0800 => self.dsw3,
            0x0801 => self.port_p2,
            0x0802 => self.port_p1,
            0x0803 => self.port_system,
            0x0900 => self.dsw1,
            0x0901 => self.dsw2,
            0x0D00..=0x0D0D => {
                let reg = ((addr - 0x0D00) ^ 1) as u8;
                self.k007232[0].chip.read(reg, Some(&self.k007232_rom[0]))
            }
            0x0E00..=0x0E0D => {
                let reg = ((addr - 0x0E00) ^ 1) as u8;
                self.k007232[1].chip.read(reg, Some(&self.k007232_rom[1]))
            }
            0x0F00..=0x0F1F => self.k051733.read(a - 0x0F00),
            0x1000..=0x17FF => self.palette.read_u8(a - 0x1000),
            0x1800..=0x1FFF => self.work_ram[a - 0x1800],
            0x2000..=0x27FF => self.videoram[0][a - 0x2000],
            0x2800..=0x2FFF => self.videoram[1][a - 0x2800],
            0x3000..=0x3FFF => self.spriteram[a - 0x3000],
            0x4000..=0x7FFF => {
                let bank = usize::from(self.prg_bank & 3);
                let off = 0x8000 + bank * 0x4000 + (a - 0x4000);
                self.main_rom.get(off).copied().unwrap_or(0xFF)
            }
            0x8000..=0xFFFF => self.main_rom.get(a - 0x8000).copied().unwrap_or(0xFF),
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
            0x0B00 => {} // watchdog
            0x0C00 => {
                self.prg_bank = (val & 0x0C) >> 2;
                let s_bank = u32::from((val & 0x10) >> 4);
                self.k007232[1].chip.set_bank(s_bank * 0x20000, (2 + s_bank) * 0x20000);
            }
            0x0D00..=0x0D0D => {
                let reg = ((addr - 0x0D00) ^ 1) as u8;
                self.k007232[0].chip.write(reg, val, Some(&self.k007232_rom[0]));
                if reg == 0x0C {
                    let v0 = (val >> 4) & 0x0F;
                    let v1 = val & 0x0F;
                    self.k007232[0].chip.set_volume(0, v0, v0);
                    self.k007232[0].chip.set_volume(1, v1, v1);
                }
            }
            0x0E00..=0x0E0D => {
                let reg = ((addr - 0x0E00) ^ 1) as u8;
                self.k007232[1].chip.write(reg, val, Some(&self.k007232_rom[1]));
                if reg == 0x0C {
                    let v0 = (val >> 4) & 0x0F;
                    let v1 = val & 0x0F;
                    self.k007232[1].chip.set_volume(0, v0, v0);
                    self.k007232[1].chip.set_volume(1, v1, v1);
                }
            }
            0x0F00..=0x0F1F => self.k051733.write(a - 0x0F00, val),
            0x1000..=0x17FF => self.palette.write_u8(a - 0x1000, val),
            0x1800..=0x1FFF => self.work_ram[a - 0x1800] = val,
            0x2000..=0x27FF => self.videoram[0][a - 0x2000] = val,
            0x2800..=0x2FFF => self.videoram[1][a - 0x2800] = val,
            0x3000..=0x3FFF => self.spriteram[a - 0x3000] = val,
            _ => {}
        }
    }
}

/// Konami Fast Lane arcade board driver.
pub struct FastlaneDriver {
    desc: &'static RomSetDesc,
    cpu: Hd6309,
    bus: FastlaneBus,
    gfx: GfxBank,
    prom: Vec<u8>,
    surface: KonamiSurface,
    mixer: AudioMixer,
    config: DriverConfig,
    frame_number: u64,
    cpu_frac: f64,
    audio_out: Vec<i16>,
}

impl FastlaneDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let gfx_raw = rom_set.require_region("gfx")?;
        let mut prom = rom_set.require_region("proms")?.to_vec();
        if prom.len() < 0x100 {
            prom.resize(0x100, 0);
        }
        let k0_rom = rom_set.require_region("k007232_1")?.to_vec();
        let k1_rom = rom_set.require_region("k007232_2")?.to_vec();

        let gfx = GfxBank::decode_packed_4bpp_8x8(gfx_raw);
        let mut k = K007121::new();
        k.spr_dx = 40;
        k.spr_flip_dx = 16;

        let bus = FastlaneBus {
            main_rom,
            k007232_rom: [k0_rom, k1_rom],
            work_ram: vec![0; 0x800],
            videoram: [[0; 0x800]; 2],
            spriteram: [0; 0x1000],
            palette: KonamiPalette::new(0x400, KonamiPalFormat::Xbgr555Be),
            k007121: k,
            k051733: K051733::new(),
            k007232: [K007232Runner::new(AUDIO_CLOCK_HZ), K007232Runner::new(AUDIO_CLOCK_HZ)],
            prg_bank: 0,
            main_irq_clear: false,
            main_firq_clear: false,
            main_nmi_clear: false,
            port_system: 0xFF,
            port_p1: 0xFF,
            port_p2: 0xFF,
            dsw1: 0xFF,
            dsw2: 0x5A,
            dsw3: 0xFF,
        };

        let mut drv = Self {
            desc: rom_set.desc,
            cpu: Hd6309::new(),
            bus,
            gfx,
            prom,
            surface: KonamiSurface::new(280, 224, 0, 16),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            config: *config,
            frame_number: 0,
            cpu_frac: 0.0,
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
        self.bus.dsw1 = dsw1;
        self.bus.dsw2 = 0x02 | 0x18 | diff_bits;
        self.bus.dsw3 = 0xFF;
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = read_pad_with_stick(input, 0);
        let p2 = read_pad_with_stick(input, 1);

        let mut sys = 0xFFu8;
        if p1.has(ArcadePad::COIN) {
            sys &= !0x01;
        }
        if p2.has(ArcadePad::COIN) {
            sys &= !0x02;
        }
        if p1.has(ArcadePad::SERVICE) || input.service_active {
            sys &= !0x04;
        }
        if p1.has(ArcadePad::START) {
            sys &= !0x08;
        }
        if p2.has(ArcadePad::START) {
            sys &= !0x10;
        }
        self.bus.port_system = sys;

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
        self.bus.port_p1 = encode_p(p1);
        self.bus.port_p2 = encode_p(p2);

        if input.service_active || p1.has(ArcadePad::TEST) {
            self.bus.dsw3 &= !0x04;
        } else {
            self.bus.dsw3 |= 0x04;
        }
    }

    fn draw_layer(
        &mut self,
        layer: usize,
        clip: ClipRect,
        scrollx: i32,
        scrolly: i32,
        opaque: bool,
    ) {
        let k = &self.bus.k007121;
        let ctrl_3 = k.ctrlram[3];
        let ctrl_4 = k.ctrlram[4];
        let ctrl_5 = k.ctrlram[5];
        let flip = k.flipscreen;
        let bit0 = ctrl_5 & 3;
        let bit1 = (ctrl_5 >> 2) & 3;
        let bit2 = (ctrl_5 >> 4) & 3;
        let bit3 = (ctrl_5 >> 6) & 3;
        let mask = (ctrl_4 & 0xF0) >> 4;
        let vram = &self.bus.videoram[layer];

        for sy in clip.min_y..clip.max_y {
            let vy = if flip { 255 - (sy + 16) } else { sy + 16 };
            let map_y = (vy.wrapping_add(scrolly)) & 0xFF;
            let row = (map_y >> 3) as usize;
            let ty = (map_y & 7) as usize;
            for sx in clip.min_x..clip.max_x {
                let vx = if flip { 279 - sx } else { sx };
                let map_x = (vx.wrapping_add(scrollx)) & 0xFF;
                let col = (map_x >> 3) as usize;
                let tx = (map_x & 7) as usize;
                let idx = (row << 5) | col;

                let attr = vram[idx];
                let code_lo = vram[idx + 0x400];
                let mut bank = usize::from((attr >> (bit0 + 3)) & 1)
                    | (usize::from((attr >> (bit1 + 3)) & 1) << 1)
                    | (usize::from((attr >> (bit2 + 3)) & 1) << 2)
                    | (usize::from((attr >> (bit3 + 3)) & 1) << 3);
                bank = (bank & !usize::from(mask)) | usize::from(ctrl_4 & mask);
                bank =
                    usize::from((attr & 0x80) >> 7) | (bank << 1) | (usize::from(ctrl_3 & 1) << 5);
                let code = usize::from(code_lo) + (bank << 8);
                let tile = self.gfx.tile(code);
                if tile.len() < 64 {
                    continue;
                }
                let pen = tile[ty * 8 + tx];
                if pen == 0 && !opaque {
                    continue;
                }
                let pal = usize::from(attr & 0x0F);
                let mapped = usize::from(self.prom[(pal << 4) | usize::from(pen)] & 0x0F);
                let rgba = self.bus.palette.get(0x10 | mapped);
                self.surface.put_tile_pixel(sx as usize, sy as usize, rgba, 0, 0xFF);
            }
        }
    }

    fn render_video(&mut self) {
        let bg_idx = 0x10 | usize::from(self.prom[0] & 0x0F);
        self.surface.clear(self.bus.palette.get(bg_idx));

        let flip = self.bus.k007121.flipscreen;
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

        let sx0 = i32::from(self.bus.k007121.ctrlram[0]) - 40;
        let sy0 = i32::from(self.bus.k007121.ctrlram[2]);
        self.draw_layer(0, clip0, sx0, sy0, true);

        // Sprites: indirect color uses (raw_color << 4) | (prom[pen] & 0x0F)
        let mut spr_pal = KonamiPalette::new(256, KonamiPalFormat::Xbgr555Be);
        for c in 0..16usize {
            for p in 0..16usize {
                let mapped = usize::from(self.prom[p] & 0x0F);
                spr_pal.rgba[c * 16 + p] = self.bus.palette.get((c << 4) | mapped);
            }
        }
        self.bus.k007121.draw_sprites(
            &mut self.surface,
            clip0,
            &self.gfx,
            &spr_pal,
            None,
            0,
            u32::MAX,
            |num, raw_color, _| (num, raw_color),
        );

        self.draw_layer(1, clip1, 0, 0, false);
    }
}

impl ArcadeDriver for FastlaneDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Konami GX752: HD6309E @ 3.00 MHz, K007121, K051733, 2x K007232".to_owned()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);

        let samples = frame_audio_samples(DEFAULT_SAMPLE_RATE, REFRESH_HZ);
        if render_audio {
            self.mixer.begin_frame(samples);
        }
        self.bus.k007232[0].begin_frame();
        self.bus.k007232[1].begin_frame();

        let main_frame_cycles = scale_cycles(
            (MAIN_CLOCK_HZ / REFRESH_HZ).round() as u64,
            self.config.cpu_speed_percent,
        ) as f64;
        let audio_frame_clocks = f64::from(AUDIO_CLOCK_HZ) / REFRESH_HZ;

        let main_per_slice = main_frame_cycles / (SLICES_PER_FRAME as f64);
        let audio_per_slice = audio_frame_clocks / (SLICES_PER_FRAME as f64);

        for slice in 0..SLICES_PER_FRAME {
            let scanline = slice * LINES_PER_SLICE;
            if scanline.is_multiple_of(16) {
                let c7 = self.bus.k007121.ctrlram[7];
                let nmi_mask = 0x10usize << usize::from((c7 >> 4) & 1);
                if (c7 & 0x01) != 0 && (scanline & ((nmi_mask << 1) - 1)) == nmi_mask {
                    self.cpu.set_nmi(true);
                    self.cpu.set_nmi(false);
                }
                if scanline == 240 {
                    if (c7 & 0x02) != 0 {
                        self.cpu.set_irq(true);
                    }
                    self.bus.k007121.buffer_sprites(&self.bus.spriteram);
                }
            }

            self.cpu_frac += main_per_slice;
            while self.cpu_frac >= 1.0 {
                let cyc = self.cpu.step(&mut self.bus);
                self.cpu_frac -= f64::from(cyc);
                if self.bus.main_irq_clear {
                    self.bus.main_irq_clear = false;
                    self.cpu.set_irq(false);
                }
                if self.bus.main_firq_clear {
                    self.bus.main_firq_clear = false;
                    self.cpu.set_firq(false);
                }
                if self.bus.main_nmi_clear {
                    self.bus.main_nmi_clear = false;
                    self.cpu.set_nmi(false);
                }
            }

            self.bus.k007232[0].advance(audio_per_slice, &self.bus.k007232_rom[0], render_audio);
            self.bus.k007232[1].advance(audio_per_slice, &self.bus.k007232_rom[1], render_audio);
        }

        if render_video {
            self.render_video();
        }
        if render_audio {
            self.bus.k007232[0].mix_sum_into(&mut self.mixer, route(0.50, K007232));
            self.bus.k007232[1].mix_sum_into(&mut self.mixer, route(0.50, K007232));
            self.audio_out.clear();
            self.audio_out.extend_from_slice(self.mixer.finish_frame(false));
        } else {
            self.audio_out.clear();
        }
        self.frame_number = self.frame_number.wrapping_add(1);
    }

    fn reset(&mut self) {
        self.bus.work_ram.fill(0);
        self.bus.videoram[0].fill(0);
        self.bus.videoram[1].fill(0);
        self.bus.spriteram.fill(0);
        self.bus.palette.reset();
        self.bus.k007121.reset();
        self.bus.k051733.reset();
        self.bus.k007232[0].reset();
        self.bus.k007232[1].reset();
        self.bus.prg_bank = 0;
        self.bus.main_irq_clear = false;
        self.bus.main_firq_clear = false;
        self.bus.main_nmi_clear = false;

        self.cpu.reset(&mut self.bus);
        self.mixer.reset();
        self.frame_number = 0;
        self.cpu_frac = 0.0;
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
        io.section(*b"FSTL", 1, |io, _| {
            self.cpu.state(io);
            io.bytes(&mut self.bus.work_ram);
            io.bytes(&mut self.bus.videoram[0]);
            io.bytes(&mut self.bus.videoram[1]);
            io.bytes(&mut self.bus.spriteram);
            self.bus.palette.state(io);
            self.bus.k007121.state(io);
            self.bus.k051733.state(io);
            self.bus.k007232[0].state(io);
            self.bus.k007232[1].state(io);
            self.bus.prg_bank.state(io);
            self.bus.main_irq_clear.state(io);
            self.bus.main_firq_clear.state(io);
            self.bus.main_nmi_clear.state(io);
            self.frame_number.state(io);
            self.cpu_frac.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.bus.work_ram)
    }
}

/// Constructs a Konami Fast Lane driver instance.
///
/// # Errors
/// Returns an error if any required ROM region is missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(FastlaneDriver::new(rom_set, config)?))
}
