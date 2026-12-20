//! Konami Labyrinth Runner / Trick Trap (`GX771`, 1987) arcade board driver.
//!
//! Hardware:
//! - Main CPU: Hitachi HD6309E @ 3.000 MHz (`24 MHz / 8`)
//! - Video: Konami `007121` tilemap/sprite controller with dynamic 240/256/280-px
//!   layout, 128-entry big-endian xBGR555 palette RAM + 256x4 sprite lookup PROM (`ROT90`)
//! - Protection/Math: Konami `051733`
//! - Sound: Dual Yamaha YM2203 OPN @ 3.000 MHz (`24 MHz / 8`)
//!
//! Derived from audited MAME `mame0289` `labyrunr.cpp` (`BSD-3-Clause`).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_hd6309::{Bus as Hd6309Bus, Cpu as Hd6309};
use forge_state::{StateIo, Stateful};

use crate::konami::chips::{
    ClipRect, GfxBank, K007121, K051733, KonamiPalFormat, KonamiPalette, KonamiSurface,
};
use crate::konami::kmid8::common::{
    Ym2203Runner, frame_audio_samples, read_pad_with_stick, scale_cycles,
};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Static driver family identifier for Labyrinth Runner / Trick Trap boards.
pub const DRIVER_ID: &str = "labyrunr";

const MAIN_CLOCK_HZ: f64 = 3_000_000.0;
const YM_CLOCK_HZ: u32 = 3_000_000;
const REFRESH_HZ: f64 = 24_000_000.0 / 4.0 / (384.0 * 264.0);
const TOTAL_SCANLINES: usize = 264;
const LINES_PER_SLICE: usize = 4;
const SLICES_PER_FRAME: usize = TOTAL_SCANLINES / LINES_PER_SLICE;

struct LabyrunrBus {
    main_rom: Vec<u8>,
    work_ram: Vec<u8>,
    videoram: [[u8; 0x800]; 2],
    spriteram: [u8; 0x1000],
    palette: KonamiPalette,
    k007121: K007121,
    k051733: K051733,
    ym1: Ym2203Runner,
    ym2: Ym2203Runner,
    main_bank: u8,
    main_irq_clear: bool,
    main_firq_clear: bool,
    main_nmi_clear: bool,
    port_system: u8,
    port_p1: u8,
    port_p2: u8,
}

impl Hd6309Bus for LabyrunrBus {
    fn read(&mut self, addr: u16) -> u8 {
        let a = usize::from(addr);
        match addr {
            0x0020..=0x005F => self.k007121.scrollram[a - 0x0020],
            0x0800 => self.ym1.chip.read_data(),
            0x0801 => self.ym1.chip.read_status(),
            0x0900 => self.ym2.chip.read_data(),
            0x0901 => self.ym2.chip.read_status(),
            0x0A00 => self.port_p2,
            0x0A01 => self.port_p1,
            0x0B00 => self.port_system,
            0x0D00..=0x0D1F => self.k051733.read(a - 0x0D00),
            0x1000..=0x10FF => self.palette.read_u8(a - 0x1000),
            0x1800..=0x1FFF => self.work_ram[a - 0x1800],
            0x2000..=0x2FFF => self.spriteram[a - 0x2000],
            0x3000..=0x37FF => self.videoram[0][a - 0x3000],
            0x3800..=0x3FFF => self.videoram[1][a - 0x3800],
            0x4000..=0x7FFF => {
                let bank = usize::from(self.main_bank & 7);
                let off = bank * 0x4000 + (a - 0x4000);
                self.main_rom.get(off).copied().unwrap_or(0xFF)
            }
            0x8000..=0xFFFF => {
                let off = 0x18000 + (a - 0x8000);
                self.main_rom.get(off).copied().unwrap_or(0xFF)
            }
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
            0x0800 => self.ym1.chip.write_data(val),
            0x0801 => self.ym1.chip.write_address(val),
            0x0900 => self.ym2.chip.write_data(val),
            0x0901 => self.ym2.chip.write_address(val),
            0x0C00 => self.main_bank = val & 7,
            0x0D00..=0x0D1F => self.k051733.write(a - 0x0D00, val),
            0x0E00 => {} // watchdog
            0x1000..=0x10FF => self.palette.write_u8(a - 0x1000, val),
            0x1800..=0x1FFF => self.work_ram[a - 0x1800] = val,
            0x2000..=0x2FFF => self.spriteram[a - 0x2000] = val,
            0x3000..=0x37FF => self.videoram[0][a - 0x3000] = val,
            0x3800..=0x3FFF => self.videoram[1][a - 0x3800] = val,
            _ => {}
        }
    }
}

/// Konami Labyrinth Runner / Trick Trap arcade board driver.
pub struct LabyrunrDriver {
    desc: &'static RomSetDesc,
    cpu: Hd6309,
    bus: LabyrunrBus,
    gfx: GfxBank,
    prom: Vec<u8>,
    surface: KonamiSurface,
    mixer: AudioMixer,
    config: DriverConfig,
    frame_number: u64,
    cpu_frac: f64,
    audio_out: Vec<i16>,
    dsw1: u8,
    dsw2: u8,
    dsw3: u8,
}

impl LabyrunrDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let rom_04 = rom_set.require_region("maincpu_04")?;
        let rom_03 = rom_set.require_region("maincpu_03")?;
        let mut main_rom = vec![0xFFu8; 0x20000];
        let n0 = rom_04.len().min(0x8000);
        main_rom[0..n0].copy_from_slice(&rom_04[..n0]);
        let n1 = rom_03.len().min(0x10000);
        main_rom[0x08000..0x08000 + n1].copy_from_slice(&rom_03[..n1]);
        if rom_04.len() > 0x8000 {
            let n2 = (rom_04.len() - 0x8000).min(0x8000);
            main_rom[0x18000..0x18000 + n2].copy_from_slice(&rom_04[0x8000..0x8000 + n2]);
        }

        let gfx_raw = rom_set.require_region("gfx")?;
        let mut prom = rom_set.require_region("proms")?.to_vec();
        if prom.len() < 0x100 {
            prom.resize(0x100, 0);
        }

        let gfx = GfxBank::decode_packed_4bpp_8x8(gfx_raw);

        let bus = LabyrunrBus {
            main_rom,
            work_ram: vec![0; 0x800],
            videoram: [[0; 0x800]; 2],
            spriteram: [0; 0x1000],
            palette: KonamiPalette::new(128, KonamiPalFormat::Xbgr555Be),
            k007121: K007121::new(),
            k051733: K051733::new(),
            ym1: Ym2203Runner::new(YM_CLOCK_HZ, 0.80, 0.40),
            ym2: Ym2203Runner::new(YM_CLOCK_HZ, 0.80, 0.40),
            main_bank: 0,
            main_irq_clear: false,
            main_firq_clear: false,
            main_nmi_clear: false,
            port_system: 0xFF,
            port_p1: 0xFF,
            port_p2: 0xFF,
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
            dsw1: 0xFF,
            dsw2: 0x5A,
            dsw3: 0xF7,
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
        self.dsw1 = dsw1;
        self.dsw2 = 0x02 | 0x18 | diff_bits;
        self.dsw3 = 0xF7;
        self.bus.ym1.chip.set_port_a(self.dsw1);
        self.bus.ym1.chip.set_port_b(self.dsw2);
        self.bus.ym2.chip.set_port_b(self.dsw3);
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
            if pad.has(ArcadePad::START) {
                b &= !0x80;
            }
            b
        };
        self.bus.port_p1 = encode_p(p1);
        self.bus.port_p2 = encode_p(p2);

        let mut d3 = self.dsw3;
        if input.service_active || p1.has(ArcadePad::TEST) {
            d3 &= !0x04;
        } else {
            d3 |= 0x04;
        }
        self.bus.ym2.chip.set_port_b(d3);
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_layer(
        &mut self,
        layer: usize,
        clip: ClipRect,
        scrollx: i32,
        scrolly: i32,
        use_colscroll: bool,
        opaque: bool,
        cat_filter: Option<u8>,
    ) {
        let k = &self.bus.k007121;
        let ctrl_3 = k.ctrlram[3];
        let ctrl_4 = k.ctrlram[4];
        let ctrl_5 = k.ctrlram[5];
        let ctrl_6 = k.ctrlram[6];
        let flip = k.flipscreen;
        let bit0 = ctrl_5 & 3;
        let bit1 = (ctrl_5 >> 2) & 3;
        let bit2 = (ctrl_5 >> 4) & 3;
        let bit3 = (ctrl_5 >> 6) & 3;
        let mask = (ctrl_4 & 0xF0) >> 4;
        let pal_offset = (usize::from(ctrl_6 & 0x30) << 1) + 16;
        let vram = &self.bus.videoram[layer];
        let clip_c = clip.intersect(self.surface.full_clip());

        for sy in clip_c.min_y..clip_c.max_y {
            let vy = if flip { 255 - (sy + 16) } else { sy + 16 };
            for sx in clip_c.min_x..clip_c.max_x {
                let vx = if flip { 279 - sx } else { sx };
                let map_x = (vx.wrapping_add(scrollx)) & 0xFF;
                let col = (map_x >> 3) as usize;
                let col_sy = if use_colscroll {
                    let s_idx = (col.wrapping_sub(2)) & 0x1F;
                    i32::from(k.scrollram[s_idx])
                } else {
                    scrolly
                };
                let map_y = (vy.wrapping_add(col_sy)) & 0xFF;
                let row = (map_y >> 3) as usize;
                let tx = (map_x & 7) as usize;
                let ty = (map_y & 7) as usize;
                let idx = (row << 5) | col;

                let attr = vram[idx];
                let cat = if layer == 0 { (attr >> 6) & 1 } else { 0 };
                if let Some(want) = cat_filter
                    && cat != want
                {
                    continue;
                }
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
                let rgba = self.bus.palette.get(pal_offset + usize::from(pen));
                self.surface.put_tile_pixel(sx as usize, sy as usize, rgba, 0, 0xFF);
            }
        }
    }

    fn render_video(&mut self) {
        let ctrl_0 = self.bus.k007121.ctrlram[0];
        let ctrl_1 = self.bus.k007121.ctrlram[1];
        let ctrl_2 = self.bus.k007121.ctrlram[2];
        let ctrl_3 = self.bus.k007121.ctrlram[3];
        let ctrl_6 = self.bus.k007121.ctrlram[6];
        let flip = self.bus.k007121.flipscreen;

        let bg_pal = (usize::from(ctrl_6 & 0x30) << 1) + 16;
        self.surface.clear(self.bus.palette.get(bg_pal));

        let full = self.surface.full_clip();
        let (clip0, clip1, clip2, sx0, sx1, sy0, sy1, colscroll) = if (ctrl_3 & 0x10) != 0 {
            self.bus.k007121.spr_dx = 40;
            self.bus.k007121.spr_flip_dx = 16;
            let (c0, c1) = if flip {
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
            (c0, c1, c0, i32::from(ctrl_0) - 40, 0, i32::from(ctrl_2), 0, (ctrl_1 & 0x02) != 0)
        } else {
            self.bus.k007121.spr_dx = 16;
            self.bus.k007121.spr_flip_dx = -8;
            let mut c = [full; 3];
            let split = 280 - i32::from(ctrl_0) - 8;
            if (ctrl_1 & 1) != 0 {
                c[0].min_x = split;
                c[1].max_x = split;
            } else {
                c[0].max_x = split;
                c[1].min_x = split;
            }
            if (ctrl_3 & 0x40) != 0 {
                c[2].min_x += 24;
                c[2].max_x -= 16;
            } else {
                c[2].min_x += 16;
                c[2].max_x -= 8;
            }
            if flip {
                for rect in &mut c {
                    let max_x = 280 - rect.min_x;
                    let min_x = 280 - rect.max_x;
                    rect.min_x = min_x;
                    rect.max_x = max_x;
                }
            }
            c[2] = c[2].intersect(full);
            c[0] = c[0].intersect(c[2]);
            c[1] = c[1].intersect(c[2]);
            let s = i32::from(ctrl_0) - 16;
            let sy = i32::from(ctrl_2);
            (c[0], c[1], c[2], s, s, sy, sy, false)
        };

        let opaque = (ctrl_3 & 0x20) == 0;
        self.draw_layer(0, clip0, sx0, sy0, colscroll, opaque, Some(0));

        let spr_pal_offset = usize::from(ctrl_6 & 0x30) << 1;
        self.bus.k007121.draw_sprites(
            &mut self.surface,
            clip2,
            &self.gfx,
            &self.bus.palette,
            Some(&self.prom),
            spr_pal_offset,
            u32::MAX,
            |num, raw_color, _| (num, raw_color),
        );

        self.draw_layer(0, clip0, sx0, sy0, colscroll, opaque, Some(1));
        self.draw_layer(1, clip1, sx1, sy1, false, false, None);
    }
}

impl ArcadeDriver for LabyrunrDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Konami GX771: HD6309E @ 3.00 MHz, K007121, K051733, 2x YM2203".to_owned()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);

        let samples = frame_audio_samples(DEFAULT_SAMPLE_RATE, REFRESH_HZ);
        if render_audio {
            self.mixer.begin_frame(samples);
        }
        self.bus.ym1.begin_frame();
        self.bus.ym2.begin_frame();

        let main_frame_cycles = scale_cycles(
            (MAIN_CLOCK_HZ / REFRESH_HZ).round() as u64,
            self.config.cpu_speed_percent,
        ) as f64;
        let ym_frame_clocks = f64::from(YM_CLOCK_HZ) / REFRESH_HZ;

        let main_per_slice = main_frame_cycles / (SLICES_PER_FRAME as f64);
        let ym_per_slice = ym_frame_clocks / (SLICES_PER_FRAME as f64);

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

            self.bus.ym1.advance(ym_per_slice, render_audio);
            self.bus.ym2.advance(ym_per_slice, render_audio);
        }

        if render_video {
            self.render_video();
        }
        if render_audio {
            self.bus.ym1.mix_into(&mut self.mixer);
            self.bus.ym2.mix_into(&mut self.mixer);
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
        self.bus.ym1.reset();
        self.bus.ym2.reset();
        self.bus.main_bank = 0;
        self.bus.main_irq_clear = false;
        self.bus.main_firq_clear = false;
        self.bus.main_nmi_clear = false;
        self.bus.ym1.chip.set_port_a(self.dsw1);
        self.bus.ym1.chip.set_port_b(self.dsw2);
        self.bus.ym2.chip.set_port_b(self.dsw3);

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
        io.section(*b"LBYR", 1, |io, _| {
            self.cpu.state(io);
            io.bytes(&mut self.bus.work_ram);
            io.bytes(&mut self.bus.videoram[0]);
            io.bytes(&mut self.bus.videoram[1]);
            io.bytes(&mut self.bus.spriteram);
            self.bus.palette.state(io);
            self.bus.k007121.state(io);
            self.bus.k051733.state(io);
            self.bus.ym1.state(io);
            self.bus.ym2.state(io);
            self.bus.main_bank.state(io);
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

/// Constructs a Konami Labyrinth Runner / Trick Trap driver instance.
///
/// # Errors
/// Returns an error if any required ROM region is missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(LabyrunrDriver::new(rom_set, config)?))
}
