//! Konami Haunted Castle / Akumajou Dracula (`GX768`, 1988) arcade board driver.
//!
//! Hardware:
//! - Main CPU: Konami `052001` custom 6809-derived CPU @ 3.000 MHz E-clock (`24 MHz / 8`)
//! - Sound CPU: Zilog Z80 @ 3.579545 MHz
//! - Video: Dual Konami `007121` tilemap/sprite controllers, 64x32 tilemaps,
//!   128-entry big-endian xBGR555 palette RAM + 4 x 256x4 lookup PROMs (`256x224`, `ROT0`)
//! - Sound: Yamaha YM3812 OPL2 + Konami `007232` PCM + Konami `051649` SCC @ 3.579545 MHz
//!
//! Derived from audited MAME `mame0289` `hcastle.cpp` (`BSD-3-Clause`).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{K007232, K051649, OPL, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_hd6309::{Bus as Hd6309Bus, Cpu as Hd6309, Variant};
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as Z80Bus, Cpu as Z80};

use crate::konami::chips::{GfxBank, K007121, KonamiPalFormat, KonamiPalette, KonamiSurface};
use crate::konami::kmid8::common::{
    K007232Runner, K051649Runner, OplRunner, frame_audio_samples, read_pad_with_stick, scale_cycles,
};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Static driver family identifier for Haunted Castle boards.
pub const DRIVER_ID: &str = "hcastle";

const MAIN_CLOCK_HZ: f64 = 3_000_000.0;
const SOUND_CLOCK_HZ: f64 = 3_579_545.0;
const AUDIO_CHIP_CLOCK_HZ: u32 = 3_579_545;
const REFRESH_HZ: f64 = 24_000_000.0 / 4.0 / (384.0 * 264.0);
const TOTAL_SCANLINES: usize = 264;
const LINES_PER_SLICE: usize = 4;
const SLICES_PER_FRAME: usize = TOTAL_SCANLINES / LINES_PER_SLICE;

struct HcastleMainState {
    main_rom: Vec<u8>,
    banked_ram: [u8; 0x1000],
    work_ram: Vec<u8>,
    pf_vram: [[u8; 0x1000]; 2],
    spriteram: [[u8; 0x1000]; 2],
    palette: KonamiPalette,
    k007121: [K007121; 2],
    main_bank: u8,
    ram_bank: u8,
    gfx_bank: u8,
    sound_latch: u8,
    sound_irq_pulse: bool,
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

impl Hd6309Bus for HcastleMainState {
    fn read(&mut self, addr: u16) -> u8 {
        let a = usize::from(addr);
        match addr {
            0x0020..=0x005F => self.k007121[0].scrollram[a - 0x0020],
            0x0220..=0x025F => self.k007121[1].scrollram[a - 0x0220],
            0x0410 => self.port_system,
            0x0411 => self.port_p1,
            0x0412 => self.port_p2,
            0x0413 => self.dsw3,
            0x0414 => self.dsw1,
            0x0415 => self.dsw2,
            0x0418 => self.gfx_bank,
            0x0600..=0x06FF => self.palette.read_u8(a - 0x0600),
            0x0800..=0x0FFF => {
                let base = usize::from(self.ram_bank & 1) * 0x800;
                self.banked_ram[base + (a - 0x0800)]
            }
            0x1000..=0x1FFF => self.work_ram[a - 0x1000],
            0x2000..=0x2FFF => self.pf_vram[0][a - 0x2000],
            0x3000..=0x3FFF => self.spriteram[0][a - 0x3000],
            0x4000..=0x4FFF => self.pf_vram[1][a - 0x4000],
            0x5000..=0x5FFF => self.spriteram[1][a - 0x5000],
            0x6000..=0x7FFF => {
                let bank = usize::from(self.main_bank & 0x0F);
                let off = 0x10000 + bank * 0x2000 + (a - 0x6000);
                self.main_rom.get(off).copied().unwrap_or(0xFF)
            }
            0x8000..=0xFFFF => {
                let off = a;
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
            0x0020..=0x005F => self.k007121[0].scrollram[a - 0x0020] = val,
            0x0200..=0x0207 => {
                let _ = self.k007121[1].ctrl_w(a - 0x0200, val);
            }
            0x0220..=0x025F => self.k007121[1].scrollram[a - 0x0220] = val,
            0x0400 => {
                self.main_bank = val & 0x1F;
                self.ram_bank = (val >> 5) & 1;
            }
            0x0404 => {
                self.sound_latch = val;
            }
            0x0408 => {
                self.sound_irq_pulse = true;
            }
            0x040C => {} // watchdog
            0x0418 => self.gfx_bank = val,
            0x0600..=0x06FF => self.palette.write_u8(a - 0x0600, val),
            0x0800..=0x0FFF => {
                let base = usize::from(self.ram_bank & 1) * 0x800;
                self.banked_ram[base + (a - 0x0800)] = val;
            }
            0x1000..=0x1FFF => self.work_ram[a - 0x1000] = val,
            0x2000..=0x2FFF => self.pf_vram[0][a - 0x2000] = val,
            0x3000..=0x3FFF => self.spriteram[0][a - 0x3000] = val,
            0x4000..=0x4FFF => self.pf_vram[1][a - 0x4000] = val,
            0x5000..=0x5FFF => self.spriteram[1][a - 0x5000] = val,
            _ => {}
        }
    }

    /// The inputs and switches, the banked and work RAM and the program ROM (MAME `hcastle.cpp`
    /// `main_map`); the board changes none of them while it steps this CPU.
    fn read_is_pure(&self, addr: u16) -> bool {
        matches!(addr, 0x0410..=0x0415 | 0x0800..=0x1FFF | 0x6000..=0xFFFF)
    }
}

struct HcastleSoundState {
    audio_rom: Vec<u8>,
    k007232_rom: Vec<u8>,
    sound_ram: [u8; 0x800],
    sound_latch: u8,
    irq_pending: bool,
    nmi_pending: bool,
    prev_opl_irq: bool,
    ym3812: OplRunner,
    k007232: K007232Runner,
    k051649: K051649Runner,
}

impl Z80Bus for HcastleSoundState {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x7FFF => self.audio_rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0x8000..=0x87FF => self.sound_ram[usize::from(address - 0x8000)],
            0x9800..=0x98FF => self.k051649.chip.read((address & 0xFF) as u8),
            0xA000..=0xA001 => self.ym3812.chip.read_port((address & 1) as u8),
            0xB000..=0xB00D => {
                self.k007232.chip.read((address - 0xB000) as u8, Some(&self.k007232_rom))
            }
            0xD000 => self.sound_latch,
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0x8000..=0x87FF => self.sound_ram[usize::from(address - 0x8000)] = value,
            0x9800..=0x98FF => self.k051649.chip.write((address & 0xFF) as u8, value),
            0xA000..=0xA001 => self.ym3812.chip.write_port((address & 1) as u8, value),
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
            0xC000 => {
                let bank_a = u32::from(value & 0x03) * 0x20000;
                let bank_b = u32::from((value >> 2) & 0x03) * 0x20000;
                self.k007232.chip.set_bank(bank_a, bank_b);
            }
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

    fn nmi(&mut self, _at: u64) -> bool {
        if self.nmi_pending {
            self.nmi_pending = false;
            true
        } else {
            false
        }
    }
}

/// Konami Haunted Castle / Akumajou Dracula arcade board driver.
pub struct HcastleDriver {
    desc: &'static RomSetDesc,
    main_cpu: Hd6309,
    sound_cpu: Z80,
    main: HcastleMainState,
    sound: HcastleSoundState,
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

impl HcastleDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let audio_rom = rom_set.require_region("audiocpu")?.to_vec();
        let gfx1_raw = rom_set.require_region("k007121_1")?;
        let gfx2_raw = rom_set.require_region("k007121_2")?;
        let k007232_rom = rom_set.require_region("k007232")?.to_vec();
        let mut proms = rom_set.require_region("proms")?.to_vec();
        if proms.len() < 0x400 {
            proms.resize(0x400, 0);
        }

        let gfx =
            [GfxBank::decode_packed_4bpp_8x8(gfx1_raw), GfxBank::decode_packed_4bpp_8x8(gfx2_raw)];

        let main = HcastleMainState {
            main_rom,
            banked_ram: [0; 0x1000],
            work_ram: vec![0; 0x1000],
            pf_vram: [[0; 0x1000]; 2],
            spriteram: [[0; 0x1000]; 2],
            palette: KonamiPalette::new(128, KonamiPalFormat::Xbgr555Be),
            k007121: [K007121::new(), K007121::new()],
            main_bank: 0,
            ram_bank: 0,
            gfx_bank: 0,
            sound_latch: 0,
            sound_irq_pulse: false,
            main_irq_clear: false,
            main_firq_clear: false,
            main_nmi_clear: false,
            port_system: 0xFF,
            port_p1: 0xFF,
            port_p2: 0xFF,
            dsw1: 0xFF,
            dsw2: 0x53,
            dsw3: 0xFF,
        };

        let sound = HcastleSoundState {
            audio_rom,
            k007232_rom,
            sound_ram: [0; 0x800],
            sound_latch: 0,
            irq_pending: false,
            nmi_pending: false,
            prev_opl_irq: false,
            ym3812: OplRunner::ym3812(AUDIO_CHIP_CLOCK_HZ),
            k007232: K007232Runner::new(AUDIO_CHIP_CLOCK_HZ),
            k051649: K051649Runner::new(AUDIO_CHIP_CLOCK_HZ),
        };

        let mut drv = Self {
            desc: rom_set.desc,
            main_cpu: Hd6309::with_variant(Variant::Konami052001),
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
            Difficulty::Easiest | Difficulty::Easy => 0x18 | 0x60,
            Difficulty::Default | Difficulty::Normal => 0x10 | 0x40,
            Difficulty::Hard => 0x08 | 0x20,
            Difficulty::Hardest => 0x00,
        };
        // DSW2: bits 0..1 unused (0x03), bit 2 upright (0x00), bits 3..6 diff, bit 7 demo sounds on (0x00)
        self.main.dsw1 = dsw1;
        self.main.dsw2 = 0x03 | diff_bits;
        self.main.dsw3 = 0xFF;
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

    fn draw_pf(&mut self, which: usize, opaque: bool) {
        let k = &self.main.k007121[which];
        let ctrl_0 = k.ctrlram[0];
        let ctrl_1 = k.ctrlram[1];
        let ctrl_2 = k.ctrlram[2];
        let ctrl_3 = k.ctrlram[3];
        let ctrl_5 = k.ctrlram[5];
        let ctrl_6 = k.ctrlram[6];
        let flip = k.flipscreen;

        let mut pf_bankbase =
            if which == 1 { 0x4000usize * usize::from((self.main.gfx_bank >> 1) & 1) } else { 0 };
        if (ctrl_3 & 1) != 0 {
            pf_bankbase += 0x2000;
        }

        let scrollx = i32::from(ctrl_0) | (i32::from(ctrl_1 & 1) << 8);
        let scrolly = i32::from(ctrl_2);

        let bit0 = ctrl_5 & 3;
        let bit1 = (ctrl_5 >> 2) & 3;
        let bit2 = (ctrl_5 >> 4) & 3;
        let bit3 = (ctrl_5 >> 6) & 3;
        let pal_offset = (usize::from(ctrl_6 & 0x30) << 1) + 16;
        let prom_base = if which == 0 { 0x100 } else { 0x300 };
        let prom = &self.proms[prom_base..prom_base + 0x100];
        let gfx = &self.gfx[which];
        let vram = &self.main.pf_vram[which];

        for sy in 0..224i32 {
            let vy = if flip { 255 - (sy + 16) } else { sy + 16 };
            let map_y = (vy.wrapping_add(scrolly)) & 0xFF;
            let row = (map_y >> 3) as usize;
            let ty = (map_y & 7) as usize;

            for sx in 0..256i32 {
                let vx = if flip { 255 - sx } else { sx };
                let map_x = (vx.wrapping_add(scrollx)) & 0x1FF;
                let col = (map_x >> 3) as usize;
                let tx = (map_x & 7) as usize;
                let tile_idx = (col & 0x1F) + ((row & 0x1F) << 5) + ((col & 0x20) << 6);

                let attr = vram[tile_idx];
                let code_lo = vram[tile_idx + 0x400];
                let mut bank = usize::from((attr >> (bit0 + 3)) & 1)
                    | (usize::from((attr >> (bit1 + 3)) & 1) << 1)
                    | (usize::from((attr >> (bit2 + 3)) & 1) << 2)
                    | (usize::from((attr >> (bit3 + 3)) & 1) << 3);
                bank = usize::from((attr & 0x80) >> 7) | (bank << 1);
                let code = usize::from(code_lo) + (bank << 8) + pf_bankbase;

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

    fn draw_sprites(&mut self) {
        let clip = self.surface.full_clip();
        let spr0_bank = 0x4000usize * usize::from(self.main.gfx_bank & 1);
        for chip in 0..2 {
            let pal_offset = usize::from(self.main.k007121[chip].ctrlram[6] & 0x30) << 1;
            let prom_base = if chip == 0 { 0x000 } else { 0x200 };
            let prom = &self.proms[prom_base..prom_base + 0x100];
            let extra = if chip == 0 { spr0_bank } else { 0 };
            self.main.k007121[chip].draw_sprites(
                &mut self.surface,
                clip,
                &self.gfx[chip],
                &self.main.palette,
                Some(prom),
                pal_offset,
                u32::MAX,
                |num, raw_color, _| (num + extra, raw_color),
            );
        }
    }

    fn render_video(&mut self) {
        self.surface.clear([0, 0, 0, 0xFF]);
        self.draw_pf(1, true);
        if (self.main.gfx_bank & 0x04) == 0 {
            self.draw_sprites();
            self.draw_pf(0, false);
        } else {
            self.draw_pf(0, false);
            self.draw_sprites();
        }
    }
}

impl ArcadeDriver for HcastleDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Konami GX768: Konami 052001 @ 3.00 MHz, Z80 @ 3.58 MHz, 2x K007121, YM3812, K007232, K051649"
            .to_owned()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);

        let samples = frame_audio_samples(DEFAULT_SAMPLE_RATE, REFRESH_HZ);
        if render_audio {
            self.mixer.begin_frame(samples);
        }
        self.sound.ym3812.begin_frame();
        self.sound.k007232.begin_frame();
        self.sound.k051649.begin_frame();

        let main_frame_cycles = scale_cycles(
            (MAIN_CLOCK_HZ / REFRESH_HZ).round() as u64,
            self.config.cpu_speed_percent,
        ) as f64;
        let sound_frame_cycles = SOUND_CLOCK_HZ / REFRESH_HZ;
        let chip_frame_clocks = f64::from(AUDIO_CHIP_CLOCK_HZ) / REFRESH_HZ;

        let main_per_slice = main_frame_cycles / (SLICES_PER_FRAME as f64);
        let sound_per_slice = sound_frame_cycles / (SLICES_PER_FRAME as f64);
        let chip_per_slice = chip_frame_clocks / (SLICES_PER_FRAME as f64);

        for slice in 0..SLICES_PER_FRAME {
            let scanline = slice * LINES_PER_SLICE;

            if scanline == 240 {
                let c7 = self.main.k007121[0].ctrlram[7];
                if (c7 & 0x02) != 0 {
                    self.main_cpu.set_irq(true);
                }
                self.main.k007121[0].buffer_sprites(&self.main.spriteram[0]);
                self.main.k007121[1].buffer_sprites(&self.main.spriteram[1]);
            }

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

            self.sound.ym3812.advance(chip_per_slice, render_audio);
            let opl_irq = self.sound.ym3812.chip.irq();
            if opl_irq && !self.sound.prev_opl_irq {
                self.sound.nmi_pending = true;
            }
            self.sound.prev_opl_irq = opl_irq;

            self.sound.k007232.advance(chip_per_slice, &self.sound.k007232_rom, render_audio);
            self.sound.k051649.advance(chip_per_slice, render_audio);
        }

        if render_video {
            self.render_video();
        }
        if render_audio {
            self.sound.ym3812.mix_into(&mut self.mixer, route(0.70, OPL));
            self.sound.k007232.mix_sum_into(&mut self.mixer, route(0.47, K007232));
            self.sound.k051649.mix_into(&mut self.mixer, route(0.45, K051649));
            self.audio_out.clear();
            self.audio_out.extend_from_slice(self.mixer.finish_frame(false));
        } else {
            self.audio_out.clear();
        }
        self.frame_number = self.frame_number.wrapping_add(1);
    }

    fn reset(&mut self) {
        self.main.banked_ram.fill(0);
        self.main.work_ram.fill(0);
        for i in 0..2 {
            self.main.pf_vram[i].fill(0);
            self.main.spriteram[i].fill(0);
            self.main.k007121[i].reset();
        }
        self.main.palette.reset();
        self.main.main_bank = 0;
        self.main.ram_bank = 0;
        self.main.gfx_bank = 0;
        self.main.sound_latch = 0;
        self.main.sound_irq_pulse = false;
        self.main.main_irq_clear = false;
        self.main.main_firq_clear = false;
        self.main.main_nmi_clear = false;

        self.sound.sound_ram.fill(0);
        self.sound.sound_latch = 0;
        self.sound.irq_pending = false;
        self.sound.nmi_pending = false;
        self.sound.prev_opl_irq = false;
        self.sound.ym3812.reset();
        self.sound.k007232.reset();
        self.sound.k051649.reset();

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
        150
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"HCST", 1, |io, _| {
            self.main_cpu.state(io);
            self.sound_cpu.state(io);
            io.bytes(&mut self.main.banked_ram);
            io.bytes(&mut self.main.work_ram);
            for i in 0..2 {
                io.bytes(&mut self.main.pf_vram[i]);
                io.bytes(&mut self.main.spriteram[i]);
                self.main.k007121[i].state(io);
            }
            self.main.palette.state(io);
            self.main.main_bank.state(io);
            self.main.ram_bank.state(io);
            self.main.gfx_bank.state(io);
            self.main.sound_latch.state(io);
            self.main.sound_irq_pulse.state(io);
            self.main.main_irq_clear.state(io);
            self.main.main_firq_clear.state(io);
            self.main.main_nmi_clear.state(io);

            io.bytes(&mut self.sound.sound_ram);
            self.sound.sound_latch.state(io);
            self.sound.irq_pending.state(io);
            self.sound.nmi_pending.state(io);
            self.sound.prev_opl_irq.state(io);
            self.sound.ym3812.state(io);
            self.sound.k007232.state(io);
            self.sound.k051649.state(io);

            self.frame_number.state(io);
            self.main_frac.state(io);
            self.sound_frac.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main.work_ram)
    }
}

/// Constructs a Konami Haunted Castle driver instance.
///
/// # Errors
/// Returns an error if any required ROM region is missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(HcastleDriver::new(rom_set, config)?))
}
