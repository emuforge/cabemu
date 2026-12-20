//! Konami Contra / Gryzor (`GX633`, 1987) arcade board driver.
//!
//! Hardware:
//! - Main CPU: Hitachi HD6309E @ 3.000 MHz (`24 MHz / 8`)
//! - Sound CPU: Motorola MC6809E @ 1.7897725 MHz (`3.579545 MHz / 2`)
//! - Video: Dual Konami `007121` tilemap/sprite controllers, 128-entry little-endian
//!   xBGR555 palette RAM + 4 x 256x4 lookup PROMs (`280x224` native, `ROT90`)
//! - Math: Konami `007452` multiplier/divider
//! - Sound: Yamaha YM2151 OPM @ 3.579545 MHz
//!
//! Derived from audited MAME `mame0289` `contra.cpp` (`BSD-3-Clause`).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{YM2151, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_hd6309::{Bus as Hd6309Bus, Cpu as Hd6309};
use forge_m6809::{Bus as M6809Bus, Cpu as M6809};
use forge_state::{StateIo, Stateful};

use crate::konami::chips::{
    ClipRect, GfxBank, K007121, K007452, KonamiPalFormat, KonamiPalette, KonamiSurface,
};
use crate::konami::kmid8::common::{
    Ym2151Runner, frame_audio_samples, read_pad_with_stick, scale_cycles,
};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Static driver family identifier for Contra / Gryzor boards.
pub const DRIVER_ID: &str = "contra";

const MAIN_CLOCK_HZ: f64 = 3_000_000.0;
const SOUND_CLOCK_HZ: f64 = 3_579_545.0 / 2.0;
const YM_CLOCK_HZ: u32 = 3_579_545;
const REFRESH_HZ: f64 = 24_000_000.0 / 4.0 / (384.0 * 264.0);
const TOTAL_SCANLINES: usize = 264;
const LINES_PER_SLICE: usize = 4;
const SLICES_PER_FRAME: usize = TOTAL_SCANLINES / LINES_PER_SLICE;

struct ContraMainState {
    main_rom: Vec<u8>,
    work_ram: Vec<u8>,
    extra_ram: Vec<u8>,
    cram: [[u8; 0x400]; 3],
    vram: [[u8; 0x400]; 3],
    spriteram: [[u8; 0x1000]; 2],
    palette: KonamiPalette,
    k007121: [K007121; 2],
    k007452: K007452,
    main_bank: u8,
    sound_latch: u8,
    sound_irq_assert: bool,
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

impl Hd6309Bus for ContraMainState {
    fn read(&mut self, addr: u16) -> u8 {
        let a = usize::from(addr);
        match addr {
            0x0008..=0x000F => self.k007452.read(a - 0x0008),
            0x0010 => self.port_system,
            0x0011 => self.port_p1,
            0x0012 => self.port_p2,
            0x0014 => self.dsw1,
            0x0015 => self.dsw2,
            0x0016 => self.dsw3,
            0x001E => 0xFF, // watchdog
            0x0020..=0x005F => self.k007121[0].scrollram[a - 0x0020],
            0x0080..=0x00BF => self.k007121[1].scrollram[a - 0x0080],
            0x0C00..=0x0CFF => self.palette.read_u8(a - 0x0C00),
            0x1000..=0x1FFF => self.work_ram[a - 0x1000],
            0x2000..=0x23FF => self.cram[0][a - 0x2000],
            0x2400..=0x27FF => self.vram[0][a - 0x2400],
            0x2800..=0x2BFF => self.cram[2][a - 0x2800],
            0x2C00..=0x2FFF => self.vram[2][a - 0x2C00],
            0x3000..=0x3FFF => self.spriteram[0][a - 0x3000],
            0x4000..=0x43FF => self.cram[1][a - 0x4000],
            0x4400..=0x47FF => self.vram[1][a - 0x4400],
            0x4800..=0x4FFF => self.extra_ram[a - 0x4800],
            0x5000..=0x5FFF => self.spriteram[1][a - 0x5000],
            0x6000..=0x7FFF => {
                let bank = usize::from(self.main_bank & 0x0F);
                let off = bank * 0x2000 + (a - 0x6000);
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
                let (clr_nmi, clr_irq, clr_firq) = self.k007121[0].ctrl_w(a, val);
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
            0x0008..=0x000F => self.k007452.write(a - 0x0008, val),
            0x0018 | 0x001E => {} // coin counters / watchdog
            0x001A => {
                self.sound_irq_assert = true;
            }
            0x001C => {
                self.sound_latch = val;
            }
            0x0020..=0x005F => self.k007121[0].scrollram[a - 0x0020] = val,
            0x0060..=0x0067 => {
                let _ = self.k007121[1].ctrl_w(a - 0x0060, val);
            }
            0x0080..=0x00BF => self.k007121[1].scrollram[a - 0x0080] = val,
            0x0C00..=0x0CFF => self.palette.write_u8(a - 0x0C00, val),
            0x1000..=0x1FFF => self.work_ram[a - 0x1000] = val,
            0x2000..=0x23FF => self.cram[0][a - 0x2000] = val,
            0x2400..=0x27FF => self.vram[0][a - 0x2400] = val,
            0x2800..=0x2BFF => self.cram[2][a - 0x2800] = val,
            0x2C00..=0x2FFF => self.vram[2][a - 0x2C00] = val,
            0x3000..=0x3FFF => self.spriteram[0][a - 0x3000] = val,
            0x4000..=0x43FF => self.cram[1][a - 0x4000] = val,
            0x4400..=0x47FF => self.vram[1][a - 0x4400] = val,
            0x4800..=0x4FFF => self.extra_ram[a - 0x4800] = val,
            0x5000..=0x5FFF => self.spriteram[1][a - 0x5000] = val,
            0x7000 => self.main_bank = val & 0x0F,
            _ => {}
        }
    }

    /// The inputs and switches, the work and extra RAM and the program ROM (MAME `contra.cpp`
    /// `main_map`); the board changes none of them while it steps this CPU.
    fn read_is_pure(&self, addr: u16) -> bool {
        matches!(addr, 0x0010..=0x0016 | 0x1000..=0x1FFF | 0x4800..=0x4FFF | 0x6000..=0xFFFF)
    }
}

struct ContraSoundState {
    audio_rom: Vec<u8>,
    sound_ram: [u8; 0x800],
    sound_latch: u8,
    irq_clear: bool,
    ym2151: Ym2151Runner,
}

impl M6809Bus for ContraSoundState {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000 => self.sound_latch,
            0x2000..=0x2001 => self.ym2151.chip.read_status(),
            0x6000..=0x67FF => self.sound_ram[usize::from(addr - 0x6000)],
            0x8000..=0xFFFF => {
                let off = usize::from(addr - 0x8000);
                self.audio_rom.get(off).copied().unwrap_or(0xFF)
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x2000 => self.ym2151.chip.write_address(val),
            0x2001 => self.ym2151.chip.write_data(val),
            0x4000 => {
                self.irq_clear = true;
            }
            0x6000..=0x67FF => self.sound_ram[usize::from(addr - 0x6000)] = val,
            _ => {}
        }
    }

    /// The sound latch, which the main CPU sets only between this CPU's slices, the sound RAM
    /// and the ROM (MAME `contra.cpp` `sound_map`).
    fn read_is_pure(&self, addr: u16) -> bool {
        matches!(addr, 0x0000 | 0x6000..=0x67FF | 0x8000..=0xFFFF)
    }
}

/// Konami Contra / Gryzor arcade board driver.
pub struct ContraDriver {
    desc: &'static RomSetDesc,
    main_cpu: Hd6309,
    sound_cpu: M6809,
    main: ContraMainState,
    sound: ContraSoundState,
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

impl ContraDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let audio_rom = rom_set.require_region("audiocpu")?.to_vec();
        let gfx1_raw = rom_set.require_region("k007121_1")?;
        let gfx2_raw = rom_set.require_region("k007121_2")?;
        let mut proms = rom_set.require_region("proms")?.to_vec();
        if proms.len() < 0x400 {
            proms.resize(0x400, 0);
        }

        let gfx =
            [GfxBank::decode_packed_4bpp_8x8(gfx1_raw), GfxBank::decode_packed_4bpp_8x8(gfx2_raw)];

        let mut k0 = K007121::new();
        k0.spr_dx = 40;
        k0.spr_flip_dx = 16;
        let mut k1 = K007121::new();
        k1.spr_dx = 40;
        k1.spr_flip_dx = 16;

        let main = ContraMainState {
            main_rom,
            work_ram: vec![0; 0x1000],
            extra_ram: vec![0; 0x800],
            cram: [[0; 0x400]; 3],
            vram: [[0; 0x400]; 3],
            spriteram: [[0; 0x1000]; 2],
            palette: KonamiPalette::new(128, KonamiPalFormat::Xbgr555Le),
            k007121: [k0, k1],
            k007452: K007452::new(),
            main_bank: 0,
            sound_latch: 0,
            sound_irq_assert: false,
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

        let sound = ContraSoundState {
            audio_rom,
            sound_ram: [0; 0x800],
            sound_latch: 0,
            irq_clear: false,
            ym2151: Ym2151Runner::new(YM_CLOCK_HZ),
        };

        let mut drv = Self {
            desc: rom_set.desc,
            main_cpu: Hd6309::new(),
            sound_cpu: M6809::new(),
            main,
            sound,
            gfx,
            proms,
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
        // DSW1: Coin A (bits 0..3: 0x0F = 1C/1C, 0x00 = Free Play), Coin B (bits 4..7: 0xF0 = 1C/1C)
        let mut dsw1 = 0xFFu8;
        if self.config.free_play {
            dsw1 &= 0xF0;
        }
        // DSW2: Lives=3 (0x02), Upright (0x00), Bonus 30k/70k (0x18), Difficulty (bits 5..6), Demo Sounds On (0x00)
        let diff_bits: u8 = match self.config.difficulty {
            Difficulty::Easiest | Difficulty::Easy => 0x60,
            Difficulty::Default | Difficulty::Normal => 0x40,
            Difficulty::Hard => 0x20,
            Difficulty::Hardest => 0x00,
        };
        let dsw2 = 0x02 | 0x18 | diff_bits;
        // DSW3: Flip Off (0x01), Unused/Single (0x02), Test Off (0x04), Stereo (0x08)
        let dsw3 = 0xFF;

        self.main.dsw1 = dsw1;
        self.main.dsw2 = dsw2;
        self.main.dsw3 = dsw3;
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
        self.main.port_system = sys;

        let encode_player = |pad: ArcadePad| -> u8 {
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
            if pad.has(ArcadePad::BTN3) {
                b &= !0x40;
            }
            b
        };
        self.main.port_p1 = encode_player(p1);
        self.main.port_p2 = encode_player(p2);

        if input.service_active || p1.has(ArcadePad::TEST) {
            self.main.dsw3 &= !0x04;
        } else {
            self.main.dsw3 |= 0x04;
        }
    }

    fn draw_contra_tilemap(
        &mut self,
        layer: usize,
        chip: usize,
        clip: ClipRect,
        scrollx: i32,
        scrolly: i32,
        opaque: bool,
    ) {
        let k = &self.main.k007121[chip];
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
        let prom_base = if chip == 0 { 0x100 } else { 0x300 };
        let prom = &self.proms[prom_base..prom_base + 0x100];
        let gfx = &self.gfx[chip];
        let cram = &self.main.cram[layer];
        let vram = &self.main.vram[layer];
        let clip_c = clip.intersect(self.surface.full_clip());
        let is_tx = layer == 2;

        for sy in clip_c.min_y..clip_c.max_y {
            let vy =
                if flip { 255 - (sy + self.surface.origin_y) } else { sy + self.surface.origin_y };
            let map_y = (vy.wrapping_add(scrolly)) & 0xFF;
            let row = (map_y >> 3) as usize;
            let ty = (map_y & 7) as usize;

            for sx in clip_c.min_x..clip_c.max_x {
                let vx = if flip {
                    279 - (sx + self.surface.origin_x)
                } else {
                    sx + self.surface.origin_x
                };
                let map_x = (vx.wrapping_add(scrollx)) & 0xFF;
                let col = (map_x >> 3) as usize;
                let tx = (map_x & 7) as usize;
                let idx = (row << 5) | col;

                let attr = cram[idx];
                let mut bank = usize::from((attr >> (bit0 + 3)) & 1)
                    | (usize::from((attr >> (bit1 + 3)) & 1) << 1)
                    | (usize::from((attr >> (bit2 + 3)) & 1) << 2)
                    | (usize::from((attr >> (bit3 + 3)) & 1) << 3);
                if !is_tx {
                    bank = (bank & !usize::from(mask)) | usize::from(ctrl_4 & mask);
                    bank = usize::from((attr & 0x80) >> 7)
                        | (bank << 1)
                        | (usize::from(ctrl_3 & 1) << 5);
                } else {
                    bank = usize::from((attr & 0x80) >> 7) | (bank << 1);
                }
                let code = usize::from(vram[idx]) + (bank << 8);
                let tile = gfx.tile(code);
                if tile.len() < 64 {
                    continue;
                }
                let pen = tile[ty * 8 + tx];
                if pen == 0 && !opaque {
                    continue;
                }
                let color_nibble = usize::from(attr & 7);
                let mapped = prom[(color_nibble << 4) | usize::from(pen)] & 0x0F;
                let rgba = self.main.palette.get(pal_offset + usize::from(mapped));
                self.surface.put_tile_pixel(sx as usize, sy as usize, rgba, 0, 0xFF);
            }
        }
    }

    fn render_video(&mut self) {
        let bg_pal_off = (usize::from(self.main.k007121[1].ctrlram[6] & 0x30) << 1) + 16;
        let bg_mapped = usize::from(self.proms[0x300] & 0x0F);
        let bg_rgba = self.main.palette.get(bg_pal_off + bg_mapped);
        self.surface.clear(bg_rgba);

        let flip = self.main.k007121[0].flipscreen;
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

        let sx0 = i32::from(self.main.k007121[0].ctrlram[0]) - 40;
        let sy0 = i32::from(self.main.k007121[0].ctrlram[2]);
        let sx1 = i32::from(self.main.k007121[1].ctrlram[0]) - 40;
        let sy1 = i32::from(self.main.k007121[1].ctrlram[2]);

        // Layer 1 (opaque BG), Layer 0 (transparent FG)
        self.draw_contra_tilemap(1, 1, clip0, sx1, sy1, true);
        self.draw_contra_tilemap(0, 0, clip0, sx0, sy0, false);

        // Sprites from K007121 #0 and #1
        for chip in 0..2 {
            let pal_offset = usize::from(self.main.k007121[chip].ctrlram[6] & 0x30) << 1;
            let prom_base = if chip == 0 { 0x000 } else { 0x200 };
            let prom = &self.proms[prom_base..prom_base + 0x100];
            self.main.k007121[chip].draw_sprites(
                &mut self.surface,
                clip0,
                &self.gfx[chip],
                &self.main.palette,
                Some(prom),
                pal_offset,
                u32::MAX,
                |num, raw_color, _| (num, raw_color),
            );
        }

        // Status bar text layer (tilemap 2)
        self.draw_contra_tilemap(2, 0, clip1, 0, 0, false);
    }
}

impl ArcadeDriver for ContraDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Konami GX633: HD6309E @ 3.00 MHz, MC6809E @ 1.79 MHz, 2x K007121, K007452, YM2151"
            .to_owned()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);

        let samples = frame_audio_samples(DEFAULT_SAMPLE_RATE, REFRESH_HZ);
        if render_audio {
            self.mixer.begin_frame(samples);
        }
        self.sound.ym2151.begin_frame();

        let main_frame_cycles = scale_cycles(
            (MAIN_CLOCK_HZ / REFRESH_HZ).round() as u64,
            self.config.cpu_speed_percent,
        ) as f64;
        let sound_frame_cycles = SOUND_CLOCK_HZ / REFRESH_HZ;
        let ym_frame_clocks = f64::from(YM_CLOCK_HZ) / REFRESH_HZ;

        let main_per_slice = main_frame_cycles / (SLICES_PER_FRAME as f64);
        let sound_per_slice = sound_frame_cycles / (SLICES_PER_FRAME as f64);
        let ym_per_slice = ym_frame_clocks / (SLICES_PER_FRAME as f64);

        for slice in 0..SLICES_PER_FRAME {
            let scanline = slice * LINES_PER_SLICE;

            // K007121 #0 scanline timer every 16 lines
            if scanline.is_multiple_of(16) {
                let c7 = self.main.k007121[0].ctrlram[7];
                let nmi_mask = 0x10usize << usize::from((c7 >> 4) & 1);
                if (c7 & 0x01) != 0 && (scanline & ((nmi_mask << 1) - 1)) == nmi_mask {
                    self.main_cpu.set_nmi(true);
                    self.main_cpu.set_nmi(false);
                }
                if scanline == 240 {
                    if (c7 & 0x04) != 0 && (self.frame_number & 1) != 0 {
                        self.main_cpu.set_firq(true);
                    }
                    if (c7 & 0x02) != 0 {
                        self.main_cpu.set_irq(true);
                    }
                    self.main.k007121[0].buffer_sprites(&self.main.spriteram[0]);
                    self.main.k007121[1].buffer_sprites(&self.main.spriteram[1]);
                }
            }

            // Step HD6309E main CPU
            self.main_frac += main_per_slice;
            // After a step that branched back, the next turn passes the wait instead of a step.
            let mut wait = false;
            while self.main_frac >= 1.0 {
                let cyc = if wait {
                    wait = false;
                    self.main_cpu.pass_wait(&mut self.main, self.main_frac as u32)
                } else {
                    let pc = self.main_cpu.pc;
                    let cyc = self.main_cpu.step(&mut self.main);
                    wait = self.main_cpu.branched_back(pc);
                    cyc
                };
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
                if self.main.sound_irq_assert {
                    self.main.sound_irq_assert = false;
                    self.sound.sound_latch = self.main.sound_latch;
                    self.sound_cpu.set_irq(true);
                }
            }
            self.sound.sound_latch = self.main.sound_latch;

            // Step MC6809E sound CPU
            self.sound_frac += sound_per_slice;
            let mut wait = false;
            while self.sound_frac >= 1.0 {
                let cyc = if wait {
                    wait = false;
                    self.sound_cpu.pass_wait(&mut self.sound, self.sound_frac as u32)
                } else {
                    let pc = self.sound_cpu.pc;
                    let cyc = self.sound_cpu.step(&mut self.sound);
                    wait = self.sound_cpu.branched_back(pc);
                    cyc
                };
                self.sound_frac -= f64::from(cyc);
                if self.sound.irq_clear {
                    self.sound.irq_clear = false;
                    self.sound_cpu.set_irq(false);
                }
            }

            // Advance YM2151
            self.sound.ym2151.advance(ym_per_slice, render_audio);
        }

        if render_video {
            self.render_video();
        }
        if render_audio {
            self.sound.ym2151.mix_into(&mut self.mixer, route(0.60, YM2151));
            self.audio_out.clear();
            self.audio_out.extend_from_slice(self.mixer.finish_frame(false));
        } else {
            self.audio_out.clear();
        }
        self.frame_number = self.frame_number.wrapping_add(1);
    }

    fn reset(&mut self) {
        self.main.work_ram.fill(0);
        self.main.extra_ram.fill(0);
        for i in 0..3 {
            self.main.cram[i].fill(0);
            self.main.vram[i].fill(0);
        }
        for i in 0..2 {
            self.main.spriteram[i].fill(0);
            self.main.k007121[i].reset();
        }
        self.main.palette.reset();
        self.main.k007452.reset();
        self.main.main_bank = 0;
        self.main.sound_latch = 0;
        self.main.sound_irq_assert = false;
        self.main.main_irq_clear = false;
        self.main.main_firq_clear = false;
        self.main.main_nmi_clear = false;

        self.sound.sound_ram.fill(0);
        self.sound.sound_latch = 0;
        self.sound.irq_clear = false;
        self.sound.ym2151.reset();

        self.main_cpu.reset(&mut self.main);
        self.sound_cpu.reset(&mut self.sound);
        self.sound_cpu.set_irq(false);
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
        150
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"CNTR", 1, |io, _| {
            self.main_cpu.state(io);
            self.sound_cpu.state(io);
            io.bytes(&mut self.main.work_ram);
            io.bytes(&mut self.main.extra_ram);
            for i in 0..3 {
                io.bytes(&mut self.main.cram[i]);
                io.bytes(&mut self.main.vram[i]);
            }
            for i in 0..2 {
                io.bytes(&mut self.main.spriteram[i]);
                self.main.k007121[i].state(io);
            }
            self.main.palette.state(io);
            self.main.k007452.state(io);
            self.main.main_bank.state(io);
            self.main.sound_latch.state(io);
            self.main.sound_irq_assert.state(io);
            self.main.main_irq_clear.state(io);
            self.main.main_firq_clear.state(io);
            self.main.main_nmi_clear.state(io);

            io.bytes(&mut self.sound.sound_ram);
            self.sound.sound_latch.state(io);
            self.sound.irq_clear.state(io);
            self.sound.ym2151.state(io);

            self.frame_number.state(io);
            self.main_frac.state(io);
            self.sound_frac.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main.work_ram)
    }
}

/// Constructs a Konami Contra / Gryzor driver instance.
///
/// # Errors
/// Returns an error if any required ROM region is missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(ContraDriver::new(rom_set, config)?))
}
