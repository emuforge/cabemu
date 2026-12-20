//! Konami Combat School / Boot Camp (`GX611`, 1988) arcade board driver.
//!
//! Hardware:
//! - Main CPU: Hitachi HD6309E @ 3.000 MHz (`24 MHz / 8`)
//! - Sound CPU: Zilog Z80 @ 1.500 MHz (`24 MHz / 16`)
//! - Video: Dual Konami `007121` tilemap/sprite controllers, 128-entry little-endian
//!   xBGR555 palette RAM + 4 x 256x4 lookup PROMs (`256x224`, `ROT0`)
//! - Math: Konami `007452` multiplier/divider
//! - Sound: Yamaha YM2203 OPN @ 3.000 MHz + NEC uPD7759 ADPCM @ 640 kHz
//!
//! Derived from audited MAME `mame0289` `combatsc.cpp`, `combatsc.h`, and
//! `combatsc_v.cpp` (`BSD-3-Clause`).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{UPD7759, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_hd6309::{Bus as Hd6309Bus, Cpu as Hd6309};
use forge_state::{StateIo, Stateful};
use forge_upd7759::Mode as Upd7759Mode;
use forge_z80::{Bus as Z80Bus, Cpu as Z80};

use crate::konami::chips::{
    ClipRect, GfxBank, K007121, K007452, KonamiPalFormat, KonamiPalette, KonamiSurface,
};
use crate::konami::kmid8::common::{
    Upd7759Runner, Ym2203Runner, frame_audio_samples, read_pad_with_stick, scale_cycles,
};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Static driver family identifier for Combat School boards.
pub const DRIVER_ID: &str = "combatsc";

const MAIN_CLOCK_HZ: f64 = 3_000_000.0;
const SOUND_CLOCK_HZ: f64 = 1_500_000.0;
const YM_CLOCK_HZ: u32 = 3_000_000;
const UPD_CLOCK_HZ: u32 = 640_000;
const REFRESH_HZ: f64 = 24_000_000.0 / 4.0 / (384.0 * 264.0);
const TOTAL_SCANLINES: usize = 264;
const LINES_PER_SLICE: usize = 4;
const SLICES_PER_FRAME: usize = TOTAL_SCANLINES / LINES_PER_SLICE;

struct CombatscMainState {
    main_rom: Vec<u8>,
    work_ram: Vec<u8>,
    videoram: [[u8; 0x2000]; 2],
    palette: KonamiPalette,
    k007121: [K007121; 2],
    k007452: K007452,
    main_bank: u8,
    video_view: u8,
    priority: u8,
    vreg: u8,
    sound_latch: u8,
    sound_irq_pulse: bool,
    main_irq_clear: bool,
    main_firq_clear: bool,
    main_nmi_clear: bool,
    port_in0: u8,
    port_in1: u8,
    dsw1: u8,
    dsw2: u8,
    dsw3: u8,
}

impl Hd6309Bus for CombatscMainState {
    fn read(&mut self, addr: u16) -> u8 {
        let a = usize::from(addr);
        let v = usize::from(self.video_view & 1);
        let m_low = addr & 0xFE7F;
        if m_low == 0x001F {
            return 0xFF;
        }
        if (0x0020..=0x005F).contains(&m_low) {
            return self.k007121[v].scrollram[usize::from(m_low - 0x0020)];
        }
        if (0x0600..=0x07FF).contains(&addr) {
            return self.palette.read_u8(usize::from(addr & 0x00FF));
        }
        match addr {
            0x0200..=0x0207 => self.k007452.read(a - 0x0200),
            0x0400 => self.port_in0,
            0x0401 => self.dsw3,
            0x0402 => self.dsw1,
            0x0403 => self.dsw2,
            0x0404 => self.port_in1,
            0x0405..=0x0407 => 0xFF,
            0x0410 => 0xFF,
            0x0800..=0x1FFF => self.work_ram[a - 0x0800],
            0x2000..=0x3FFF => self.videoram[v][a - 0x2000],
            0x4000..=0x7FFF => {
                let bank = usize::from(self.main_bank);
                let off = bank * 0x4000 + (a - 0x4000);
                self.main_rom.get(off).copied().unwrap_or(0xFF)
            }
            0x8000..=0xFFFF => {
                let off = 0x28000 + (a - 0x8000);
                self.main_rom.get(off).copied().unwrap_or(0xFF)
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        let a = usize::from(addr);
        let v = usize::from(self.video_view & 1);
        let m_low = addr & 0xFE7F;
        if m_low <= 0x0007 {
            let (clr_nmi, clr_irq, clr_firq) = self.k007121[v].ctrl_w(usize::from(m_low), val);
            if v == 0 {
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
            return;
        }
        if (0x0020..=0x005F).contains(&m_low) {
            self.k007121[v].scrollram[usize::from(m_low - 0x0020)] = val;
            return;
        }
        if (0x0600..=0x07FF).contains(&addr) {
            self.palette.write_u8(usize::from(addr & 0x00FF), val);
            return;
        }
        match addr {
            0x0200..=0x0207 => self.k007452.write(a - 0x0200, val),
            0x0408 | 0x041C => {} // coin counters / watchdog
            0x040C => self.vreg = val,
            0x0410 => {
                self.priority = (val >> 5) & 1;
                self.video_view = (val >> 6) & 1;
                self.main_bank = if (val & 0x10) != 0 { (val & 0x0E) >> 1 } else { 8 + (val & 1) };
            }
            0x0414 => self.sound_latch = val,
            0x0418 => self.sound_irq_pulse = true,
            0x0800..=0x1FFF => self.work_ram[a - 0x0800] = val,
            0x2000..=0x3FFF => self.videoram[v][a - 0x2000] = val,
            _ => {}
        }
    }
}

struct CombatscSoundState {
    audio_rom: Vec<u8>,
    upd_rom: Vec<u8>,
    sound_ram: [u8; 0x800],
    sound_latch: u8,
    irq_pending: bool,
    ym2203: Ym2203Runner,
    upd: Upd7759Runner,
}

impl Z80Bus for CombatscSoundState {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x7FFF => self.audio_rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0x8000..=0x87FF => self.sound_ram[usize::from(address - 0x8000)],
            0xB000 => u8::from(!self.upd.chip.busy()),
            0xD000 => self.sound_latch,
            0xE000..=0xE001 => self.ym2203.chip.read_port((address & 1) as u8),
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0x8000..=0x87FF => self.sound_ram[usize::from(address - 0x8000)] = value,
            0x9000 => self.upd.chip.set_start((value & 0x02) != 0, &self.upd_rom),
            0xA000 => self.upd.chip.write_port(value),
            0xC000 => self.upd.chip.set_reset((value & 0x01) == 0),
            0xE000..=0xE001 => self.ym2203.chip.write_port((address & 1) as u8, value),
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

/// Konami Combat School arcade board driver.
pub struct CombatscDriver {
    desc: &'static RomSetDesc,
    main_cpu: Hd6309,
    sound_cpu: Z80,
    main: CombatscMainState,
    sound: CombatscSoundState,
    gfx: [GfxBank; 2],
    proms: Vec<u8>,
    surface: KonamiSurface,
    mixer: AudioMixer,
    config: DriverConfig,
    frame_number: u64,
    main_frac: f64,
    sound_frac: f64,
    audio_out: Vec<i16>,
}

impl CombatscDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let audio_rom = rom_set.require_region("audiocpu")?.to_vec();
        let gfx1_raw = rom_set.require_region("gfx1")?;
        let gfx2_raw = rom_set.require_region("gfx2")?;
        let upd_rom = rom_set.require_region("upd")?.to_vec();
        let mut proms = rom_set.require_region("proms")?.to_vec();
        if proms.len() < 0x400 {
            proms.resize(0x400, 0);
        }

        let gfx =
            [GfxBank::decode_packed_4bpp_8x8(gfx1_raw), GfxBank::decode_packed_4bpp_8x8(gfx2_raw)];

        let main = CombatscMainState {
            main_rom,
            work_ram: vec![0; 0x1800],
            videoram: [[0; 0x2000]; 2],
            palette: KonamiPalette::new(128, KonamiPalFormat::Xbgr555Le),
            k007121: [K007121::new(), K007121::new()],
            k007452: K007452::new(),
            main_bank: 8,
            video_view: 0,
            priority: 0,
            vreg: 0xFF,
            sound_latch: 0,
            sound_irq_pulse: false,
            main_irq_clear: false,
            main_firq_clear: false,
            main_nmi_clear: false,
            port_in0: 0xFF,
            port_in1: 0xFF,
            dsw1: 0xFF,
            dsw2: 0x7B,
            dsw3: 0x5F,
        };

        let sound = CombatscSoundState {
            audio_rom,
            upd_rom,
            sound_ram: [0; 0x800],
            sound_latch: 0,
            irq_pending: false,
            ym2203: Ym2203Runner::new(YM_CLOCK_HZ, 0.20, 0.20),
            upd: Upd7759Runner::new(Upd7759Mode::Standalone, UPD_CLOCK_HZ),
        };

        let mut drv = Self {
            desc: rom_set.desc,
            main_cpu: Hd6309::new(),
            sound_cpu: crate::z80::power_on(),
            main,
            sound,
            gfx,
            proms,
            surface: KonamiSurface::new(256, 224, 0, 16),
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
        self.main.dsw2 = 0x1B | diff_bits;
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = read_pad_with_stick(input, 0);
        let p2 = read_pad_with_stick(input, 1);

        let mut in0 = 0xFFu8;
        if p1.has(ArcadePad::BTN1) {
            in0 &= !0x01;
        }
        if p1.has(ArcadePad::BTN2) {
            in0 &= !0x02;
        }
        if p1.has(ArcadePad::START) {
            in0 &= !0x04;
        }
        if p1.has(ArcadePad::COIN) {
            in0 &= !0x08;
        }
        if p2.has(ArcadePad::COIN) {
            in0 &= !0x10;
        }
        if p1.has(ArcadePad::SERVICE) || input.service_active {
            in0 &= !0x20;
        }
        self.main.port_in0 = in0;

        let mut dsw3 = 0x5Fu8; // Flip Off (0x10), Test Off (0x40), bits 0..3 high
        if p2.has(ArcadePad::BTN1) {
            dsw3 &= !0x01;
        }
        if p2.has(ArcadePad::BTN2) {
            dsw3 &= !0x02;
        }
        if p2.has(ArcadePad::START) {
            dsw3 &= !0x04;
        }
        if input.service_active || p1.has(ArcadePad::TEST) {
            dsw3 &= !0x40;
        }
        self.main.dsw3 = dsw3;

        let mut in1 = 0xFFu8;
        if p2.has(ArcadePad::RIGHT) {
            in1 &= !0x01;
        }
        if p2.has(ArcadePad::LEFT) {
            in1 &= !0x02;
        }
        if p2.has(ArcadePad::DOWN) {
            in1 &= !0x04;
        }
        if p2.has(ArcadePad::UP) {
            in1 &= !0x08;
        }
        if p1.has(ArcadePad::RIGHT) {
            in1 &= !0x10;
        }
        if p1.has(ArcadePad::LEFT) {
            in1 &= !0x20;
        }
        if p1.has(ArcadePad::DOWN) {
            in1 &= !0x40;
        }
        if p1.has(ArcadePad::UP) {
            in1 &= !0x80;
        }
        self.main.port_in1 = in1;
    }

    fn clut_for_pal(pal: usize) -> usize {
        match pal {
            0..=3 => 1,
            4 | 6 => 2,
            5 | 7 => 3,
            _ => 1,
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_bg_layer(&mut self, which: usize, opaque: bool, cat_filter: u8, prio_val: u8) {
        let k = &self.main.k007121[which];
        let flip = k.flipscreen;
        let rowscroll = (k.ctrlram[1] & 0x02) != 0;
        let base_sx = i32::from(k.ctrlram[0]) | (i32::from(k.ctrlram[1] & 1) << 8);
        let scrolly = i32::from(k.ctrlram[2]);
        let pal_base_color = if which == 0 {
            (usize::from(k.ctrlram[6] & 0x10) << 1) + 16
        } else {
            (usize::from(k.ctrlram[6] & 0x10) << 1) + 16 + 64
        };
        let vreg_nibble = if which == 0 {
            i32::from(self.main.vreg & 0x0F)
        } else {
            i32::from(self.main.vreg >> 4)
        };
        let gfx = &self.gfx[which];
        let vram = &self.main.videoram[which];

        for sy in 0..224i32 {
            let vy = if flip { 255 - (sy + 16) } else { sy + 16 };
            let map_y = (vy.wrapping_add(scrolly)) & 0xFF;
            let row = (map_y >> 3) as usize;
            let ty = (map_y & 7) as usize;
            let sx_scroll = if rowscroll {
                i32::from(k.scrollram[row]) | (i32::from(k.scrollram[row | 0x20] & 1) << 8)
            } else {
                base_sx
            };

            for sx in 0..256i32 {
                let vx = if flip { 255 - sx } else { sx };
                let map_x = (vx.wrapping_add(sx_scroll)) & 0xFF;
                let col = (map_x >> 3) as usize;
                let tx = (map_x & 7) as usize;
                let idx = (row << 5) | col;

                let attr = vram[idx];
                if ((attr >> 6) & 1) != cat_filter {
                    continue;
                }
                let mut bank = (4 * (vreg_nibble - 1)).max(0) as usize;
                if (attr & 0xB0) == 0 {
                    bank = 0;
                }
                if (attr & 0x80) != 0 {
                    bank += 1;
                }
                if (attr & 0x10) != 0 {
                    bank += 2;
                }
                if (attr & 0x20) != 0 {
                    bank += 4;
                }
                let code = usize::from(vram[idx + 0x400]) + (bank << 8);
                let tile = gfx.tile(code);
                if tile.len() < 64 {
                    continue;
                }
                let pen = tile[ty * 8 + tx];
                if pen == 0 && !opaque {
                    continue;
                }
                let color = pal_base_color + usize::from(attr & 0x0F);
                let pal = (color >> 4) & 7;
                let clut = Self::clut_for_pal(pal);
                let i = ((color & 0x0F) << 4) | usize::from(pen);
                let mapped = usize::from(self.proms[(clut << 8) | i] & 0x0F);
                let rgba = self.main.palette.get((pal << 4) | mapped);
                self.surface.put_tile_pixel(sx as usize, sy as usize, rgba, prio_val, 0xFF);
            }
        }
    }

    fn draw_circuit_sprites(&mut self, circuit: usize, pri_mask: u32) {
        let clip = self.surface.full_clip();
        let colbank = (usize::from(self.main.k007121[circuit].ctrlram[6] & 0x30) << 1) & 0x20;
        let base_color = (circuit << 6) + colbank;
        let pal = (base_color >> 4) & 7;
        let clut = Self::clut_for_pal(pal);
        let prom = &self.proms[(clut << 8)..(clut << 8) + 0x100];
        let pal_offset = pal << 4;

        self.main.k007121[circuit].draw_sprites(
            &mut self.surface,
            clip,
            &self.gfx[circuit],
            &self.main.palette,
            Some(prom),
            pal_offset,
            pri_mask,
            |num, raw_color, _| (num, raw_color),
        );
    }

    fn draw_text_layer(&mut self) {
        let k0 = &self.main.k007121[0];
        let flip = k0.flipscreen;
        let opaque = (k0.ctrlram[1] & 0x08) != 0;
        let vram = &self.main.videoram[0];
        let gfx = &self.gfx[0];
        let clut = Self::clut_for_pal(1);

        for tile_row in 0..32i32 {
            let base_scroll =
                if flip { (0x3F - tile_row) as usize } else { (0x20 + tile_row) as usize };
            if (k0.scrollram[base_scroll] & 1) == 0 {
                continue;
            }
            let min_y = tile_row * 8 - 16;
            let max_y = min_y + 8;
            for sy in min_y.max(0)..max_y.min(224) {
                let vy = if flip { 255 - (sy + 16) } else { sy + 16 };
                let row = ((vy & 0xFF) >> 3) as usize;
                let ty = (vy & 7) as usize;
                for sx in 0..256i32 {
                    let vx = if flip { 255 - sx } else { sx };
                    let col = ((vx & 0xFF) >> 3) as usize;
                    let tx = (vx & 7) as usize;
                    let idx = (row << 5) | col;
                    let attr = vram[idx + 0x800];
                    let code = usize::from(vram[idx + 0xC00]);
                    let tile = gfx.tile(code);
                    if tile.len() < 64 {
                        continue;
                    }
                    let pen = tile[ty * 8 + tx];
                    if pen == 0 && !opaque {
                        continue;
                    }
                    let i = (usize::from(attr & 0x0F) << 4) | usize::from(pen);
                    let mapped = usize::from(self.proms[(clut << 8) | i] & 0x0F);
                    let rgba = self.main.palette.get(0x10 | mapped);
                    self.surface.put_tile_pixel(sx as usize, sy as usize, rgba, 0, 0xFF);
                }
            }
        }
    }

    fn render_video(&mut self) {
        self.surface.clear([0, 0, 0, 0xFF]);

        if self.main.priority == 0 {
            self.draw_bg_layer(1, true, 0, 4);
            self.draw_bg_layer(1, true, 1, 8);
            self.draw_bg_layer(0, false, 0, 1);
            self.draw_bg_layer(0, false, 1, 2);
            self.draw_circuit_sprites(1, 0x0F00);
            self.draw_circuit_sprites(0, 0x4444);
        } else {
            self.draw_bg_layer(0, true, 0, 1);
            self.draw_bg_layer(0, true, 1, 2);
            self.draw_circuit_sprites(1, 0x0F00);
            self.draw_circuit_sprites(0, 0x4444);
            self.draw_bg_layer(1, false, 1, 4);
            self.draw_bg_layer(1, false, 0, 8);
        }

        self.draw_text_layer();

        if (self.main.k007121[0].ctrlram[3] & 0x40) != 0 {
            let black = [0, 0, 0, 0xFF];
            let clip_l = ClipRect { min_x: 0, min_y: 0, max_x: 8, max_y: 224 };
            let clip_r = ClipRect { min_x: 248, min_y: 0, max_x: 256, max_y: 224 };
            for clip in [clip_l, clip_r] {
                for y in clip.min_y..clip.max_y {
                    for x in clip.min_x..clip.max_x {
                        self.surface.put_tile_pixel(x as usize, y as usize, black, 0, 0xFF);
                    }
                }
            }
        }
    }
}

impl ArcadeDriver for CombatscDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Konami GX611: HD6309E @ 3.00 MHz, Z80 @ 1.50 MHz, 2x K007121, K007452, YM2203, uPD7759"
            .to_owned()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);

        let samples = frame_audio_samples(DEFAULT_SAMPLE_RATE, REFRESH_HZ);
        if render_audio {
            self.mixer.begin_frame(samples);
        }
        self.sound.ym2203.begin_frame();
        self.sound.upd.begin_frame();

        let main_frame_cycles = scale_cycles(
            (MAIN_CLOCK_HZ / REFRESH_HZ).round() as u64,
            self.config.cpu_speed_percent,
        ) as f64;
        let sound_frame_cycles = SOUND_CLOCK_HZ / REFRESH_HZ;
        let ym_frame_clocks = f64::from(YM_CLOCK_HZ) / REFRESH_HZ;
        let slice_seconds = 1.0 / (REFRESH_HZ * (SLICES_PER_FRAME as f64));

        let main_per_slice = main_frame_cycles / (SLICES_PER_FRAME as f64);
        let sound_per_slice = sound_frame_cycles / (SLICES_PER_FRAME as f64);
        let ym_per_slice = ym_frame_clocks / (SLICES_PER_FRAME as f64);

        for slice in 0..SLICES_PER_FRAME {
            let scanline = slice * LINES_PER_SLICE;
            if scanline.is_multiple_of(16) {
                let c7 = self.main.k007121[0].ctrlram[7];
                if scanline == 240 {
                    if (c7 & 0x02) != 0 {
                        self.main_cpu.set_irq(true);
                    }
                    self.main.k007121[0].buffer_sprites(&self.main.videoram[0][0x1000..0x2000]);
                    self.main.k007121[1].buffer_sprites(&self.main.videoram[1][0x1000..0x2000]);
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

            self.sound.ym2203.advance(ym_per_slice, render_audio);
            self.sound.upd.advance_seconds(slice_seconds, &self.sound.upd_rom, render_audio);
        }

        if render_video {
            self.render_video();
        }
        if render_audio {
            self.sound.ym2203.mix_into(&mut self.mixer);
            self.sound.upd.mix_into(&mut self.mixer, route(0.70, UPD7759));
            self.audio_out.clear();
            self.audio_out.extend_from_slice(self.mixer.finish_frame(false));
        } else {
            self.audio_out.clear();
        }
        self.frame_number = self.frame_number.wrapping_add(1);
    }

    fn reset(&mut self) {
        self.main.work_ram.fill(0);
        for i in 0..2 {
            self.main.videoram[i].fill(0);
            self.main.k007121[i].reset();
        }
        self.main.palette.reset();
        self.main.k007452.reset();
        self.main.main_bank = 8;
        self.main.video_view = 0;
        self.main.priority = 0;
        self.main.vreg = 0xFF;
        self.main.sound_latch = 0;
        self.main.sound_irq_pulse = false;
        self.main.main_irq_clear = false;
        self.main.main_firq_clear = false;
        self.main.main_nmi_clear = false;

        self.sound.sound_ram.fill(0);
        self.sound.sound_latch = 0;
        self.sound.irq_pending = false;
        self.sound.ym2203.reset();
        self.sound.upd.reset();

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
        io.section(*b"CMBT", 1, |io, _| {
            self.main_cpu.state(io);
            self.sound_cpu.state(io);
            io.bytes(&mut self.main.work_ram);
            for i in 0..2 {
                io.bytes(&mut self.main.videoram[i]);
                self.main.k007121[i].state(io);
            }
            self.main.palette.state(io);
            self.main.k007452.state(io);
            self.main.main_bank.state(io);
            self.main.video_view.state(io);
            self.main.priority.state(io);
            self.main.vreg.state(io);
            self.main.sound_latch.state(io);
            self.main.sound_irq_pulse.state(io);
            self.main.main_irq_clear.state(io);
            self.main.main_firq_clear.state(io);
            self.main.main_nmi_clear.state(io);

            io.bytes(&mut self.sound.sound_ram);
            self.sound.sound_latch.state(io);
            self.sound.irq_pending.state(io);
            self.sound.ym2203.state(io);
            self.sound.upd.state(io);

            self.frame_number.state(io);
            self.main_frac.state(io);
            self.sound_frac.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main.work_ram)
    }
}

/// Constructs a Konami Combat School driver instance.
///
/// # Errors
/// Returns an error if any required ROM region is missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(CombatscDriver::new(rom_set, config)?))
}
