//! NMK / Face sibling arcade board drivers:
//!
//! - `cultures` (`cultures.cpp`, 1 set): Z80 + OKI6295 + 3x 8bpp tilemaps
//! - `ddealer` (`ddealer.cpp`, 1 set): 68000 + NMK-110 TMP91640 MCU + NMK_IRQ + YM2203
//! - `quizdna` (`quizdna.cpp`, 5 sets: `quizdna`, `gakupara`, `gakupara102`, `gekiretu`, `gekiretup`):
//!   Z80 + YM2203 + OKI6295 + 2 tilemaps + sprites
//! - `quizpani` (`quizpani.cpp`, 2 sets: `quizpani`, `quizpanir`):
//!   68000 + OKI6295 + NMK112 + 2x 16x16 tilemaps
//!
//! Derived from audited MAME `mame0289` (`src/mame/nmk/cultures.cpp`, `ddealer.cpp`,
//! `quizdna.cpp`, and `quizpani.cpp`, `BSD-3-Clause`).
#![forbid(unsafe_code)]

use cab_rom::{
    LoadedRomSet, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec,
};
use cab_sched::levels::{DOUBLE, MSM6295, YM2203_FM, YM2203_SSG, half, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_oki6295::Oki6295;
use forge_state::{StateIo, Stateful};
use forge_ym2203::Ym2203;
use forge_z80::{Bus as Z80Bus, Cpu as Z80};

use super::chips::{
    Nmk112, NmkIrq, NmkProtMcu, OkiBankMode, OkiBanked, ProtHost, ProtMcuKind, nmk_palette_rgba,
    pal5, tile_8x8_4bpp_msb, tile_16x16_4bpp_msb, tile_16x16_4bpp_row_msb,
};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Driver identifier for `cultures`.
pub const CULTURES_DRIVER_ID: &str = "cultures";
/// Driver identifier for `ddealer`.
pub const DDEALER_DRIVER_ID: &str = "ddealer";
/// Driver identifier for `quizdna` (`quizdna`, `gakupara`, `gekiretu`).
pub const QUIZDNA_DRIVER_ID: &str = "quizdna";
/// Driver identifier for `quizpani`.
pub const QUIZPANI_DRIVER_ID: &str = "quizpani";

/// Creates a `cultures` driver instance.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_cultures(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(CulturesDriver::new(rom_set, config)?))
}

/// Creates a `ddealer` driver instance.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_ddealer(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(DdealerDriver::new(rom_set, config)?))
}

/// Creates a `quizdna` / `gakupara` / `gekiretu` driver instance.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_quizdna(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(QuizDnaDriver::new(rom_set, config)?))
}

/// Creates a `quizpani` driver instance.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_quizpani(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(QuizPaniDriver::new(rom_set, config)?))
}

// ============================================================================
// 1. CULTURES (Jibun wo Migaku Culture School Mahjong Hen, Face 1994)
// ============================================================================

struct CulturesDriver {
    desc: &'static RomSetDesc,
    config: DriverConfig,
    cpu: Z80,
    main_rom: Vec<u8>,
    bg0_rom: Vec<u8>,
    bg1_rom: Vec<u8>,
    bg2_rom: Vec<u8>,
    ram_cd: Vec<u8>,
    ram_f: Vec<u8>,
    bg0_vram: Vec<u8>,
    pal_ram: Vec<u8>,
    palette_rgba: Vec<[u8; 4]>,
    bg_regs_x: [[u8; 4]; 3],
    bg_regs_y: [[u8; 4]; 3],
    io_misc0: [u8; 4],
    io_misc1: [u8; 4],
    prg_bank: u8,
    vram_view: u8,
    irq_enable: bool,
    irq_pending: bool,
    bg_rombank: [u8; 2],
    oki: Oki6295,
    oki_rom: OkiBanked,
    oki_phase: f64,
    oki_buf: Vec<i16>,
    coins: u8,
    start: u8,
    keys: [u8; 5],
    fb: Framebuffer,
    mixer: AudioMixer,
}

#[inline]
fn xrgb_rrrr_gggg_bbbb_bit0(raw: u16) -> [u8; 4] {
    let r = (((raw >> 7) & 0x1E) | ((raw >> 14) & 1)) as u8;
    let g = (((raw >> 3) & 0x1E) | ((raw >> 13) & 1)) as u8;
    let b = (((raw << 1) & 0x1E) | ((raw >> 12) & 1)) as u8;
    [pal5(r), pal5(g), pal5(b), 0xFF]
}

impl CulturesDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let desc = rom_set.desc;
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let bg0_rom = rom_set.region("bg0").unwrap_or(&[]).to_vec();
        let bg1_rom = rom_set.region("bg1").unwrap_or(&[]).to_vec();
        let bg2_rom = rom_set.region("bg2").unwrap_or(&[]).to_vec();
        let oki_raw = rom_set.region("oki").unwrap_or(&[]).to_vec();
        let oki = Oki6295::new(true);
        let oki_rom = OkiBanked::new(
            oki_raw,
            OkiBankMode::Upper128k { base_offset: 0, bank_mask: 0x0F },
            None,
        );
        let mut d = Self {
            desc,
            config: *config,
            cpu: crate::z80::power_on(),
            main_rom,
            bg0_rom,
            bg1_rom,
            bg2_rom,
            ram_cd: vec![0u8; 0x2000],
            ram_f: vec![0u8; 0x1000],
            bg0_vram: vec![0u8; 0x4000],
            pal_ram: vec![0u8; 0x3000],
            palette_rgba: vec![[0, 0, 0, 0xFF]; 0x1800],
            bg_regs_x: [[0; 4]; 3],
            bg_regs_y: [[0; 4]; 3],
            io_misc0: [0; 4],
            io_misc1: [0; 4],
            prg_bank: 0,
            vram_view: 1,
            irq_enable: false,
            irq_pending: false,
            bg_rombank: [0; 2],
            oki,
            oki_rom,
            oki_phase: 0.0,
            oki_buf: Vec::with_capacity(512),
            coins: 0xFF,
            start: 0xFF,
            keys: [0xFF; 5],
            fb: Framebuffer::new(desc.screen.width, desc.screen.height),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        };
        d.reset();
        Ok(d)
    }

    fn draw_layer(&mut self, which: usize, transparent: bool) {
        let w = self.desc.screen.width as usize;
        let h = self.desc.screen.height as usize;
        let flipx = (self.bg_regs_x[which][3] & 1) != 0;
        let flipy = (self.bg_regs_y[which][3] & 1) != 0;
        let sx = ((i32::from(self.bg_regs_x[which][2]) << 8) | i32::from(self.bg_regs_x[which][0]))
            .wrapping_sub(if flipx { -118 } else { 502 });
        let sy = ((i32::from(self.bg_regs_y[which][2]) << 8) | i32::from(self.bg_regs_y[which][0]))
            .wrapping_sub(if flipy { -16 } else { 255 });

        let (cols, rows, pal_base) = match which {
            0 => (64usize, 128usize, 0x0000usize),
            _ => (512usize, 512usize, 0x1000usize),
        };
        let rom = match which {
            0 => &self.bg0_rom,
            1 => &self.bg1_rom,
            _ => &self.bg2_rom,
        };
        if rom.is_empty() {
            return;
        }
        let tile_count = rom.len() / 64;
        if tile_count == 0 {
            return;
        }
        let fb = self.fb.rgba_mut();
        let pal_len = self.palette_rgba.len();
        let mw = cols * 8;
        let mh = rows * 8;

        for fy in 0..h {
            let ey = if flipy { h - 1 - fy } else { fy } as i32;
            let my = (ey.wrapping_add(sy)).rem_euclid(mh as i32) as usize;
            let trow = my >> 3;
            let py = my & 7;
            let row_off = fy * w;

            for fx in 0..w {
                let ex = if flipx { w - 1 - fx } else { fx } as i32;
                let mx = (ex.wrapping_add(sx)).rem_euclid(mw as i32) as usize;
                let tcol = mx >> 3;
                let px = mx & 7;
                let tile_idx = trow * cols + tcol;
                let raw = match which {
                    0 => {
                        let o = (tile_idx * 2) & 0x3FFE;
                        u16::from_le_bytes([self.bg0_vram[o], self.bg0_vram[o + 1]])
                    }
                    1 => {
                        let o =
                            0x20_0000 + usize::from(self.bg_rombank[0]) * 0x8_0000 + tile_idx * 2;
                        if o + 1 < self.bg1_rom.len() {
                            u16::from_le_bytes([self.bg1_rom[o], self.bg1_rom[o + 1]])
                        } else {
                            0
                        }
                    }
                    _ => {
                        let o =
                            0x20_0000 + usize::from(self.bg_rombank[1]) * 0x8_0000 + tile_idx * 2;
                        if o + 1 < self.bg2_rom.len() {
                            u16::from_le_bytes([self.bg2_rom[o], self.bg2_rom[o + 1]])
                        } else {
                            0
                        }
                    }
                };
                let code = usize::from(raw) % tile_count;
                let color = usize::from(raw >> 12);
                // cultures 8bpp x-order: byte pairs swapped (1,0,3,2,5,4,7,6).
                let byte_x = px ^ 1;
                let pen = rom[code * 64 + py * 8 + byte_x];
                if transparent && pen == 0 {
                    continue;
                }
                let p_idx = pal_base + color * 256 + usize::from(pen);
                if p_idx < pal_len {
                    let dst = (row_off + fx) * 4;
                    fb[dst..dst + 4].copy_from_slice(&self.palette_rgba[p_idx]);
                }
            }
        }
    }
}

struct CulturesBus<'a> {
    d: &'a mut CulturesDriver,
}

impl Z80Bus for CulturesBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x3FFF => self.d.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x4000..=0x7FFF => {
                let off = usize::from(self.d.prg_bank & 0x0F) * 0x4000 + usize::from(addr - 0x4000);
                self.d.main_rom.get(off).copied().unwrap_or(0xFF)
            }
            0x8000..=0xBFFF => {
                if self.d.vram_view == 0 {
                    self.d.bg0_vram[usize::from(addr - 0x8000)]
                } else if addr <= 0xAFFF {
                    self.d.pal_ram[usize::from(addr - 0x8000)]
                } else {
                    0xFF
                }
            }
            0xC000..=0xDFFF => self.d.ram_cd[usize::from(addr - 0xC000)],
            0xF000..=0xFFFF => self.d.ram_f[usize::from(addr - 0xF000)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0x8000..=0xBFFF => {
                if self.d.vram_view == 0 {
                    self.d.bg0_vram[usize::from(addr - 0x8000)] = val;
                } else if addr <= 0xAFFF {
                    let off = usize::from(addr - 0x8000);
                    self.d.pal_ram[off] = val;
                    let idx = off >> 1;
                    let raw =
                        u16::from_le_bytes([self.d.pal_ram[idx * 2], self.d.pal_ram[idx * 2 + 1]]);
                    self.d.palette_rgba[idx] = xrgb_rrrr_gggg_bbbb_bit0(raw);
                }
            }
            0xC000..=0xDFFF => self.d.ram_cd[usize::from(addr - 0xC000)] = val,
            0xF000..=0xFFFF => self.d.ram_f[usize::from(addr - 0xF000)] = val,
            _ => {}
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        match port & 0xFF {
            0x00..=0x03 => self.d.io_misc0[usize::from(port & 3)],
            0x10..=0x13 => self.d.io_misc1[usize::from(port & 3)],
            0x20..=0x23 => self.d.bg_regs_x[0][usize::from(port & 3)],
            0x30..=0x33 => self.d.bg_regs_y[0][usize::from(port & 3)],
            0x40..=0x43 => self.d.bg_regs_x[1][usize::from(port & 3)],
            0x50..=0x53 => self.d.bg_regs_y[1][usize::from(port & 3)],
            0x60..=0x63 => self.d.bg_regs_x[2][usize::from(port & 3)],
            0x70..=0x73 => self.d.bg_regs_y[2][usize::from(port & 3)],
            0xC0 => self.d.oki.read_status(),
            0xD0 => 0xF7, // SW1_A: 1C/1C, Flip off
            0xD1 => 0xFF, // SW1_B
            0xD2 => 0xFF, // SW2_A
            0xD3 => 0xFF, // SW2_B
            0xE0..=0xE4 => self.d.keys[usize::from((port & 0xFF) - 0xE0)],
            0xE5 => self.d.start,
            0xF7 => self.d.coins,
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, val: u8, _at: u64) -> u32 {
        match port & 0xFF {
            0x00..=0x03 => self.d.io_misc0[usize::from(port & 3)] = val,
            0x10..=0x13 => self.d.io_misc1[usize::from(port & 3)] = val,
            0x20..=0x23 => self.d.bg_regs_x[0][usize::from(port & 3)] = val,
            0x30..=0x33 => self.d.bg_regs_y[0][usize::from(port & 3)] = val,
            0x40..=0x43 => self.d.bg_regs_x[1][usize::from(port & 3)] = val,
            0x50..=0x53 => self.d.bg_regs_y[1][usize::from(port & 3)] = val,
            0x60..=0x63 => self.d.bg_regs_x[2][usize::from(port & 3)] = val,
            0x70..=0x73 => self.d.bg_regs_y[2][usize::from(port & 3)] = val,
            0x80 => {
                self.d.prg_bank = val & 0x0F;
                self.d.vram_view = (val >> 5) & 1;
            }
            0x90 => {
                self.d.oki_rom.set_bank(val & 0x0F, None);
                self.d.irq_enable = (val & 0x80) != 0;
            }
            0xA0 => {
                self.d.bg_rombank[0] = val & 3;
                self.d.bg_rombank[1] = (val >> 2) & 3;
            }
            0xC0 => self.d.oki.write(val, &self.d.oki_rom.view),
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.d.irq_pending
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.d.irq_pending = false;
        0xFF
    }
}

impl ArcadeDriver for CulturesDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Face Cultures: Z80 @ 8.0 MHz, OKI6295, 384x240".to_owned()
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.ram_cd.fill(0);
        self.ram_f.fill(0);
        self.bg0_vram.fill(0);
        self.pal_ram.fill(0);
        self.palette_rgba.fill([0, 0, 0, 0xFF]);
        self.bg_regs_x = [[0; 4]; 3];
        self.bg_regs_y = [[0; 4]; 3];
        self.prg_bank = 0;
        self.vram_view = 1;
        self.irq_enable = false;
        self.irq_pending = false;
        self.bg_rombank = [0; 2];
        self.oki.reset();
        self.oki.set_pin7(true);
        self.oki_rom.reset(None);
        self.oki_phase = 0.0;
        self.mixer.reset();
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let p1 = input.pads[0];
        let mut c = 0xFFu8;
        if p1.has(ArcadePad::COIN) {
            c &= !0x80;
        }
        if input.service_active || p1.has(ArcadePad::SERVICE) {
            c &= !0x20;
        }
        self.coins = c;
        self.start = if p1.has(ArcadePad::START) { 0xFE } else { 0xFF };
        self.keys = [0xFF; 5];
        if p1.has(ArcadePad::BTN1) {
            self.keys[0] &= !0x01;
        }
        if p1.has(ArcadePad::BTN2) {
            self.keys[0] &= !0x02;
        }
        if p1.has(ArcadePad::BTN3) {
            self.keys[0] &= !0x04;
        }
        if p1.has(ArcadePad::BTN4) {
            self.keys[0] &= !0x08;
        }

        self.oki_buf.clear();
        let cyc_frame = (8_000_000.0_f64 / 60.0).round() as u64;
        let mut cpu = std::mem::take(&mut self.cpu);
        let until = cpu.cycles().wrapping_add(cyc_frame);
        {
            let mut bus = CulturesBus { d: self };
            cpu.run(&mut bus, until);
        }
        self.cpu = cpu;
        if self.irq_enable {
            self.irq_pending = true;
        }

        let oki_rate = 2_000_000.0 / 132.0;
        self.oki_phase += oki_rate / 60.0;
        let n = self.oki_phase as u32;
        self.oki_phase -= f64::from(n);
        for _ in 0..n {
            let s = self.oki.step_sample(&self.oki_rom.view);
            if render_audio {
                self.oki_buf.push(s);
            }
        }
        if render_audio {
            let out_frames = (DEFAULT_SAMPLE_RATE / 60) as usize;
            self.mixer.begin_frame(out_frames);
            self.mixer.mix_resampled_mono(&self.oki_buf, route(0.30, MSM6295));
            let _ = self.mixer.finish_frame(false);
        }
        if render_video {
            self.fb.clear([0, 0, 0, 0xFF]);
            self.draw_layer(2, false);
            self.draw_layer(0, true);
            self.draw_layer(1, true);
        }
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.ram_cd.state(io);
        self.ram_f.state(io);
        self.bg0_vram.state(io);
        self.pal_ram.state(io);
        self.bg_regs_x.state(io);
        self.bg_regs_y.state(io);
        self.io_misc0.state(io);
        self.io_misc1.state(io);
        self.prg_bank.state(io);
        self.vram_view.state(io);
        self.irq_enable.state(io);
        self.irq_pending.state(io);
        self.bg_rombank.state(io);
        self.oki.state(io);
        self.oki_rom.bank.state(io);
        self.oki_phase.state(io);
        self.mixer.state(io);
        if io.loading() {
            for i in 0..self.palette_rgba.len() {
                let raw = u16::from_le_bytes([self.pal_ram[i * 2], self.pal_ram[i * 2 + 1]]);
                self.palette_rgba[i] = xrgb_rrrr_gggg_bbbb_bit0(raw);
            }
            self.oki_rom.rebuild(None);
        }
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.ram_cd)
    }
}

// ============================================================================
// 2. DOUBLE DEALER (NMK 1991: 68000 + NMK-110 TMP91640 + NMK_IRQ + YM2203)
// ============================================================================

struct DdealerDriver {
    desc: &'static RomSetDesc,
    config: DriverConfig,
    m68k: M68kCpu,
    pending_ipl: u8,
    nmk_irq: NmkIrq,
    prot_mcu: NmkProtMcu,
    m68k_rem: f64,
    main_rom: Vec<u8>,
    bg_rom: Vec<u8>,
    fg_rom: Vec<u8>,
    work_ram: Vec<u16>,
    back_vram: Vec<u16>,
    fg_vram: Vec<u16>,
    vregs: Vec<u16>,
    pal_ram: Vec<u16>,
    palette_rgba: Vec<[u8; 4]>,
    flip_screen: bool,
    ym2203: Ym2203,
    ym_phase: f64,
    ym_buf: Vec<i16>,
    in0: u16,
    in1: u16,
    dsw1: u16,
    dsw2: u16,
    fb: Framebuffer,
    mixer: AudioMixer,
}

impl DdealerDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let desc = rom_set.desc;
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let prot_rom = rom_set.region("protcpu").unwrap_or(&[]).to_vec();
        let bg_rom = rom_set.region("bgrom").unwrap_or(&[]).to_vec();
        let fg_rom = rom_set.region("fgrom").unwrap_or(&[]).to_vec();
        let vtiming = rom_set.region("nmk_irq:vtiming").unwrap_or(&[]).to_vec();
        let mut d = Self {
            desc,
            config: *config,
            m68k: M68kCpu::new(),
            pending_ipl: 0,
            nmk_irq: NmkIrq::new(vtiming),
            prot_mcu: NmkProtMcu::new(ProtMcuKind::Tmp91640 { port7_val: 0xFF }, prot_rom),
            m68k_rem: 0.0,
            main_rom,
            bg_rom,
            fg_rom,
            work_ram: vec![0u16; 0x8000],
            back_vram: vec![0u16; 0x800],
            fg_vram: vec![0u16; 0x2000],
            vregs: vec![0u16; 0x100],
            pal_ram: vec![0u16; 0x200],
            palette_rgba: vec![[0, 0, 0, 0xFF]; 0x200],
            flip_screen: false,
            ym2203: Ym2203::new(),
            ym_phase: 0.0,
            ym_buf: Vec::with_capacity(512),
            in0: 0xFFFF,
            in1: 0xFFFF,
            dsw1: 0xFFFD,
            dsw2: 0xFFFF,
            fb: Framebuffer::new(desc.screen.width, desc.screen.height),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        };
        d.reset();
        Ok(d)
    }

    fn read_word(&self, addr: u32) -> u16 {
        let addr = addr & 0xFF_FFFF;
        match addr {
            0x00_0000..=0x03_FFFF => {
                let a = addr as usize;
                if a + 1 < self.main_rom.len() {
                    u16::from_be_bytes([self.main_rom[a], self.main_rom[a + 1]])
                } else {
                    0xFFFF
                }
            }
            0x08_0000 => self.in0,
            0x08_0002 => self.in1,
            0x08_0006 => self.dsw2,
            0x08_0008 => self.dsw1,
            0x08_8000..=0x08_83FF => self.pal_ram[((addr - 0x08_8000) >> 1) as usize],
            0x08_C000..=0x08_C1FF => self.vregs[((addr - 0x08_C000) >> 1) as usize],
            0x09_0000..=0x09_3FFF => self.fg_vram[((addr - 0x09_0000) >> 1) as usize],
            0x09_C000..=0x09_CFFF => self.back_vram[((addr - 0x09_C000) >> 1) as usize],
            0x0F_0000..=0x0F_FFFF => self.work_ram[((addr - 0x0F_0000) >> 1) as usize],
            _ => 0xFFFF,
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, hi: bool, lo: bool) {
        let addr = addr & 0xFF_FFFF;
        let comb = |old: u16| -> u16 {
            let mut o = old;
            if hi {
                o = (o & 0x00FF) | (val & 0xFF00);
            }
            if lo {
                o = (o & 0xFF00) | (val & 0x00FF);
            }
            o
        };
        match addr {
            0x08_4000..=0x08_4003 if lo => {
                self.ym2203.write_port(((addr - 0x08_4000) >> 1) as u8, val as u8);
            }
            0x08_8000..=0x08_83FF => {
                let idx = ((addr - 0x08_8000) >> 1) as usize;
                let nv = comb(self.pal_ram[idx]);
                self.pal_ram[idx] = nv;
                self.palette_rgba[idx] = nmk_palette_rgba(nv);
            }
            0x08_C000..=0x08_C1FF => {
                let idx = ((addr - 0x08_C000) >> 1) as usize;
                self.vregs[idx] = comb(self.vregs[idx]);
            }
            0x09_0000..=0x09_3FFF => {
                let idx = ((addr - 0x09_0000) >> 1) as usize;
                self.fg_vram[idx] = comb(self.fg_vram[idx]);
            }
            0x09_8000 => self.flip_screen = (val & 1) != 0,
            0x09_C000..=0x09_CFFF => {
                let idx = ((addr - 0x09_C000) >> 1) as usize;
                self.back_vram[idx] = comb(self.back_vram[idx]);
            }
            0x0F_0000..=0x0F_FFFF => {
                let idx = ((addr - 0x0F_0000) >> 1) as usize;
                self.work_ram[idx] = comb(self.work_ram[idx]);
            }
            _ => {}
        }
    }

    fn read_byte(&self, addr: u32) -> u8 {
        let w = self.read_word(addr & !1);
        if (addr & 1) == 0 { (w >> 8) as u8 } else { (w & 0xFF) as u8 }
    }

    fn write_byte(&mut self, addr: u32, val: u8) {
        let even = (addr & 1) == 0;
        let w = if even { u16::from(val) << 8 } else { u16::from(val) };
        self.write_word(addr & !1, w, even, !even);
    }

    fn draw_fg(&mut self, vreg_word_base: usize, vram_word_off: usize, cols: usize) {
        let sx = (i32::from(self.vregs[vreg_word_base + 1] & 0xFF) << 8)
            | i32::from(self.vregs[vreg_word_base + 2] & 0xFF);
        let sy = (i32::from(self.vregs[vreg_word_base + 3] & 0xFF) << 8)
            | i32::from(self.vregs[vreg_word_base + 4] & 0xFF);
        let w = 384usize;
        let h = 224usize;
        let scrolldx = 28 + 64;
        let map_w_mask = cols * 16 - 1;
        let flip = self.flip_screen;
        let fb = self.fb.rgba_mut();

        for fy in 0..h {
            let screen_y = 16 + fy as i32;
            let ey = if flip { 255 - screen_y } else { screen_y };
            let map_y = (ey.wrapping_add(sy) as usize) & 0x1FF;
            let trow = map_y >> 4;
            let py = map_y & 15;
            let row_off = fy * w;

            for fx in 0..w {
                let screen_x = 28 + fx as i32;
                let ex = if flip { 439 - screen_x } else { screen_x };
                let map_x = (ex.wrapping_sub(scrolldx).wrapping_add(sx) as usize) & map_w_mask;
                let tcol = map_x >> 4;
                let px = map_x & 15;
                let idx = (trow & 0x0F) | ((tcol & 0xFF) << 4) | ((trow & 0x10) << 8);
                let vram_idx = if cols == 256 {
                    idx & 0x1FFF
                } else {
                    (vram_word_off + (idx & 0x17FF)) & 0x1FFF
                };
                let raw = self.fg_vram[vram_idx];
                let pen = tile_16x16_4bpp_msb(&self.fg_rom, usize::from(raw & 0xFFF), px, py);
                if pen == 15 {
                    continue;
                }
                let p_idx = 0x100 + usize::from(raw >> 12) * 16 + usize::from(pen);
                if p_idx < self.palette_rgba.len() {
                    let dst = (row_off + fx) * 4;
                    fb[dst..dst + 4].copy_from_slice(&self.palette_rgba[p_idx]);
                }
            }
        }
    }

    fn render_video(&mut self) {
        self.fb.clear([0, 0, 0, 0xFF]);
        let w = 384usize;
        let h = 224usize;
        let scrolldx = 28 + 64;
        let flip = self.flip_screen;
        {
            let fb = self.fb.rgba_mut();
            for fy in 0..h {
                let screen_y = 16 + fy as i32;
                let ey = if flip { 255 - screen_y } else { screen_y };
                let map_y = (ey as usize) & 0xFF;
                let trow = map_y >> 3;
                let py = map_y & 7;
                let row_off = fy * w;
                for fx in 0..w {
                    let screen_x = 28 + fx as i32;
                    let ex = if flip { 439 - screen_x } else { screen_x };
                    let map_x = (ex.wrapping_sub(scrolldx) as usize) & 0x1FF;
                    let tcol = map_x >> 3;
                    let px = map_x & 7;
                    let idx = ((tcol << 5) | trow) & 0x7FF;
                    let raw = self.back_vram[idx];
                    let pen = tile_8x8_4bpp_msb(&self.bg_rom, usize::from(raw & 0xFFF), px, py);
                    let p_idx = usize::from(raw >> 12) * 16 + usize::from(pen);
                    if p_idx < self.palette_rgba.len() {
                        let dst = (row_off + fx) * 4;
                        fb[dst..dst + 4].copy_from_slice(&self.palette_rgba[p_idx]);
                    }
                }
            }
        }
        let split = (self.vregs[0xCC / 2] & 0x80) != 0;
        if !flip {
            if split {
                self.draw_fg(0x1E0 / 2, 0x000, 128);
                self.draw_fg(0x0CC / 2, 0x800, 128);
            } else {
                self.draw_fg(0x1E0 / 2, 0x000, 256);
            }
        } else if split {
            self.draw_fg(0x0CC / 2, 0x000, 128);
            self.draw_fg(0x1E0 / 2, 0x800, 128);
        } else {
            self.draw_fg(0x1E0 / 2, 0x000, 256);
        }
    }
}

struct DdealerBus<'a> {
    d: &'a mut DdealerDriver,
}

impl M68kBus for DdealerBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        self.d.read_byte(addr)
    }
    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.d.read_word(addr)
    }
    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        self.d.write_byte(addr, val);
    }
    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.d.write_word(addr, val, true, true);
    }
    fn ipl(&mut self, _at: u64) -> u8 {
        self.d.pending_ipl
    }
    fn acknowledge_interrupt(&mut self, _level: u8, _at: u64) -> Option<u8> {
        self.d.pending_ipl = 0;
        None
    }
}

impl ProtHost for DdealerDriver {
    fn read_main(&mut self, addr: u32) -> u8 {
        self.read_byte(addr)
    }

    fn write_main(&mut self, addr: u32, val: u8) {
        self.write_byte(addr, val);
    }
}

impl ArcadeDriver for DdealerDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "NMK Double Dealer: 68000 @ 8.0 MHz, TMP91640, YM2203, 384x224".to_owned()
    }

    fn reset(&mut self) {
        self.pending_ipl = 0;
        self.nmk_irq.reset();
        self.prot_mcu.reset();
        self.m68k_rem = 0.0;
        self.work_ram.fill(0);
        self.back_vram.fill(0);
        self.fg_vram.fill(0);
        self.vregs.fill(0);
        self.pal_ram.fill(0);
        self.palette_rgba.fill([0, 0, 0, 0xFF]);
        self.flip_screen = false;
        self.ym2203.reset();
        self.ym_phase = 0.0;
        self.mixer.reset();

        let mut cpu = std::mem::take(&mut self.m68k);
        {
            let mut bus = DdealerBus { d: self };
            cpu.reset(&mut bus);
        }
        self.m68k = cpu;
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let mut i0 = 0xFFFFu16;
        if p1.has(ArcadePad::COIN) {
            i0 &= !0x01;
        }
        if p2.has(ArcadePad::COIN) {
            i0 &= !0x02;
        }
        if input.service_active || p1.has(ArcadePad::SERVICE) {
            i0 &= !0x04;
        }
        if p1.has(ArcadePad::START) {
            i0 &= !0x08;
        }
        if p2.has(ArcadePad::START) {
            i0 &= !0x10;
        }
        self.in0 = i0;

        let mut i1 = 0xFFFFu16;
        if p1.has(ArcadePad::RIGHT) {
            i1 &= !0x0001;
        }
        if p1.has(ArcadePad::LEFT) {
            i1 &= !0x0002;
        }
        if p1.has(ArcadePad::DOWN) {
            i1 &= !0x0004;
        }
        if p1.has(ArcadePad::UP) {
            i1 &= !0x0008;
        }
        if p1.has(ArcadePad::BTN1) {
            i1 &= !0x0010;
        }
        if p1.has(ArcadePad::BTN2) {
            i1 &= !0x0020;
        }
        if p2.has(ArcadePad::RIGHT) {
            i1 &= !0x0100;
        }
        if p2.has(ArcadePad::LEFT) {
            i1 &= !0x0200;
        }
        if p2.has(ArcadePad::DOWN) {
            i1 &= !0x0400;
        }
        if p2.has(ArcadePad::UP) {
            i1 &= !0x0800;
        }
        if p2.has(ArcadePad::BTN1) {
            i1 &= !0x1000;
        }
        if p2.has(ArcadePad::BTN2) {
            i1 &= !0x2000;
        }
        self.in1 = i1;
        self.dsw1 = 0xFFFD; // Demo sounds ON, English
        self.dsw2 = if self.config.free_play { 0xFF03 } else { 0xFFFF };

        self.ym_buf.clear();
        let line_secs = (1.0 / self.desc.screen.refresh_hz) / 278.0;
        for y in 0..278u32 {
            let (irq, _) = self.nmk_irq.step_scanline(y);
            if irq != 0 {
                self.pending_ipl = self.pending_ipl.max(irq);
            }
            let cyc_f = line_secs * 8_000_000.0 + self.m68k_rem;
            let cyc = cyc_f as u64;
            self.m68k_rem = cyc_f - (cyc as f64);
            if !self.prot_mcu.main_halted && cyc > 0 {
                let mut cpu = std::mem::take(&mut self.m68k);
                if self.pending_ipl != 0 {
                    cpu.invalidate_irq_cache();
                }
                let target = cpu.cycles().wrapping_add(cyc);
                {
                    let mut bus = DdealerBus { d: self };
                    cpu.run(&mut bus, target);
                }
                self.m68k = cpu;
            }
            let st_f = line_secs * 2_000_000.0 + self.prot_mcu.state_rem;
            let states = st_f as u32;
            self.prot_mcu.state_rem = st_f - f64::from(states);
            if states > 0 {
                let mut prot = std::mem::replace(
                    &mut self.prot_mcu,
                    NmkProtMcu::new(ProtMcuKind::None, Vec::new()),
                );
                prot.step(states, y, self);
                self.prot_mcu = prot;
            }
            let ym_rate = 750_000.0 / f64::from(self.ym2203.prescaler.clocks_per_sample());
            self.ym_phase += line_secs * ym_rate;
            let n = self.ym_phase as u32;
            self.ym_phase -= f64::from(n);
            if render_audio {
                for _ in 0..n {
                    self.ym_buf.push(half(
                        self.ym2203
                            .step_sample_mixed(route(0.40, YM2203_FM), route(0.40, YM2203_SSG)),
                    ));
                }
            } else if n > 0 {
                self.ym2203.step_timers_only(n);
            }
        }
        if render_audio {
            let out_frames =
                ((f64::from(DEFAULT_SAMPLE_RATE) / self.desc.screen.refresh_hz).round() as usize)
                    .max(1);
            self.mixer.begin_frame(out_frames);
            self.mixer.mix_resampled_mono(&self.ym_buf, DOUBLE);
            let _ = self.mixer.finish_frame(false);
        }
        if render_video {
            self.render_video();
        }
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        self.m68k.state(io);
        self.pending_ipl.state(io);
        self.nmk_irq.state(io);
        self.prot_mcu.state(io);
        self.m68k_rem.state(io);
        self.work_ram.state(io);
        self.back_vram.state(io);
        self.fg_vram.state(io);
        self.vregs.state(io);
        self.pal_ram.state(io);
        self.flip_screen.state(io);
        self.ym2203.state(io);
        self.ym_phase.state(io);
        self.mixer.state(io);
        if io.loading() {
            for (dst, &raw) in self.palette_rgba.iter_mut().zip(self.pal_ram.iter()) {
                *dst = nmk_palette_rgba(raw);
            }
        }
    }

    fn system_ram_words(&self) -> Option<&[u16]> {
        Some(&self.work_ram)
    }
}

// ============================================================================
// 3. QUIZDNA (Quiz DNA / Quiz Gakuen Paradise / Quiz Gekiretsu Scramble)
// ============================================================================

#[derive(Clone, Copy, PartialEq, Eq)]
enum QuizDnaVariant {
    QuizDna,
    Gakupara,
    Gekiretu,
}

struct QuizDnaDriver {
    desc: &'static RomSetDesc,
    variant: QuizDnaVariant,
    config: DriverConfig,
    cpu: Z80,
    main_rom: Vec<u8>,
    fg_rom: Vec<u8>,
    bg_rom: Vec<u8>,
    spr_rom: Vec<u8>,
    fgctrl_rom: Vec<u8>,
    oki_rom: Vec<u8>,
    fg_ram: Vec<u8>,
    bg_ram: Vec<u8>,
    work_ram: Vec<u8>,
    spriteram: Vec<u8>,
    extra_ram: Vec<u8>,
    pal_ram: Vec<u8>,
    palette_rgba: Vec<[u8; 4]>,
    main_bank: u8,
    rom_view_enabled: bool,
    bg_xscroll: [u8; 2],
    bg_yscroll: u8,
    flipscreen: bool,
    video_enable: bool,
    irq_pending: bool,
    ym2203: Ym2203,
    oki: Oki6295,
    ym_phase: f64,
    oki_phase: f64,
    ym_buf: Vec<i16>,
    oki_buf: Vec<i16>,
    p1: u8,
    p2: u8,
    system: u8,
    service: u8,
    fb: Framebuffer,
    mixer: AudioMixer,
}

#[inline]
fn quizdna_palette_rgba(raw: u16) -> [u8; 4] {
    let r = (((raw >> 7) & 0x1E) | ((raw >> 12) & 1)) as u8;
    let g = (((raw >> 3) & 0x1E) | ((raw >> 13) & 1)) as u8;
    let b = (((raw << 1) & 0x1E) | ((raw >> 14) & 1)) as u8;
    [pal5(r), pal5(g), pal5(b), 0xFF]
}

impl QuizDnaDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let desc = rom_set.desc;
        let variant = if desc.shortname.starts_with("gakupara") {
            QuizDnaVariant::Gakupara
        } else if desc.shortname.starts_with("gekiretu") {
            QuizDnaVariant::Gekiretu
        } else {
            QuizDnaVariant::QuizDna
        };
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let fg_rom = rom_set.region("fgtiles").unwrap_or(&[]).to_vec();
        let bg_rom = rom_set.region("bgtiles").unwrap_or(&[]).to_vec();
        let spr_rom = rom_set.region("sprites").unwrap_or(&[]).to_vec();
        let fgctrl_rom = rom_set.region("fgctrl").unwrap_or(&[]).to_vec();
        let oki_rom = rom_set.region("oki").unwrap_or(&[]).to_vec();
        let oki = Oki6295::new(true);
        let mut d = Self {
            desc,
            variant,
            config: *config,
            cpu: crate::z80::power_on(),
            main_rom,
            fg_rom,
            bg_rom,
            spr_rom,
            fgctrl_rom,
            oki_rom,
            fg_ram: vec![0u8; 0x1000],
            bg_ram: vec![0u8; 0x2000],
            work_ram: vec![0u8; 0x2000],
            spriteram: vec![0u8; 0x200],
            extra_ram: vec![0u8; 0xE00],
            pal_ram: vec![0u8; 0x1000],
            palette_rgba: vec![[0, 0, 0, 0xFF]; 2048],
            main_bank: 0,
            rom_view_enabled: false,
            bg_xscroll: [0; 2],
            bg_yscroll: 0,
            flipscreen: false,
            video_enable: false,
            irq_pending: false,
            ym2203: Ym2203::new(),
            oki,
            ym_phase: 0.0,
            oki_phase: 0.0,
            ym_buf: Vec::with_capacity(1024),
            oki_buf: Vec::with_capacity(512),
            p1: 0xFF,
            p2: 0xFF,
            system: 0xFF,
            service: 0xFF,
            fb: Framebuffer::new(desc.screen.width, desc.screen.height),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        };
        d.reset();
        Ok(d)
    }

    fn render_video(&mut self) {
        self.fb.clear([0, 0, 0, 0xFF]);
        if !self.video_enable {
            return;
        }
        let w = 384usize;
        let h = 224usize;
        let vis_x = 64i32;
        let vis_y = 16i32;
        let flip = self.flipscreen;
        let raw_x = !(i32::from(self.bg_xscroll[0]) + (i32::from(self.bg_xscroll[1]) << 8)) & 0x1FF;
        let bg_dx = if flip { raw_x - 64 + 10 } else { raw_x + 64 };
        let bg_dy = if flip {
            255 - i32::from(self.bg_yscroll) + 1
        } else {
            255 - i32::from(self.bg_yscroll)
        };
        let fg_dx = if flip { -64 + 16 } else { 64 };

        let fb = self.fb.rgba_mut();
        let pal_len = self.palette_rgba.len();

        // 1. BG tilemap (64x32 of 8x8x4 packed MSB)
        for fy in 0..h {
            let sy = vis_y + fy as i32;
            let ey = if flip { 255 - sy } else { sy };
            let my = (ey.wrapping_sub(bg_dy) as usize) & 0xFF;
            let trow = my >> 3;
            let py = my & 7;
            let row_off = fy * w;
            for fx in 0..w {
                let sx = vis_x + fx as i32;
                let ex = if flip { 511 - sx } else { sx };
                let mx = (ex.wrapping_sub(bg_dx) as usize) & 0x1FF;
                let tcol = mx >> 3;
                let px = mx & 7;
                let tidx = trow * 64 + tcol;
                let mut code = usize::from(self.bg_ram[tidx * 2])
                    + (usize::from(self.bg_ram[tidx * 2 + 1]) << 8);
                let col = usize::from(self.bg_ram[tidx * 2 + 0x1000] & 0x7F);
                if code > 0x7FFF {
                    code &= 0x83FF;
                }
                let pen = tile_8x8_4bpp_msb(&self.bg_rom, code, px, py);
                let p_idx = col * 16 + usize::from(pen);
                if p_idx < pal_len {
                    let dst = (row_off + fx) * 4;
                    fb[dst..dst + 4].copy_from_slice(&self.palette_rgba[p_idx]);
                }
            }
        }

        // 2. Sprites (16x16x4 row-packed MSB)
        for offs in (0..self.spriteram.len()).step_by(8) {
            let mut x = i32::from(self.spriteram[offs + 3]) * 256
                + i32::from(self.spriteram[offs + 2])
                + 64
                - 8;
            let mut y =
                i32::from(self.spriteram[offs + 1] & 1) * 256 + i32::from(self.spriteram[offs]);
            let mut code = ((usize::from(self.spriteram[offs + 5]) << 8)
                | usize::from(self.spriteram[offs + 4]))
                & 0x3FFF;
            let col_byte = self.spriteram[offs + 6];
            let fx_flip = (col_byte & 0x80) != 0;
            let fy_flip = (col_byte & 0x40) != 0;
            let ysize = usize::from((self.spriteram[offs + 1] & 0xC0) >> 6);
            let col = usize::from(col_byte & 0x1F);
            if flip {
                x -= 7;
                y += 1;
            }
            x &= 0x1FF;
            if x > 0x1F0 {
                x -= 0x200;
            }
            let dy = if fy_flip {
                y += 16 * (ysize as i32);
                -16
            } else {
                16
            };
            if code >= 0x2100 {
                code &= 0x20FF;
            }
            for i in 0..=ysize {
                y &= 0x1FF;
                let base_fx = x - vis_x;
                let base_fy = y - vis_y;
                for py_i in 0..16i32 {
                    let fy_pos = base_fy + py_i;
                    if fy_pos < 0 || fy_pos >= h as i32 {
                        continue;
                    }
                    let py = if fy_flip { 15 - py_i as usize } else { py_i as usize };
                    let row_off = (fy_pos as usize) * w;
                    for px_i in 0..16i32 {
                        let fx_pos = base_fx + px_i;
                        if fx_pos < 0 || fx_pos >= w as i32 {
                            continue;
                        }
                        let px = if fx_flip { 15 - px_i as usize } else { px_i as usize };
                        let pen = tile_16x16_4bpp_row_msb(&self.spr_rom, code ^ i, px, py);
                        if pen == 0 {
                            continue;
                        }
                        let p_idx = 0x600 + col * 16 + usize::from(pen);
                        if p_idx < pal_len {
                            let dst = (row_off + fx_pos as usize) * 4;
                            fb[dst..dst + 4].copy_from_slice(&self.palette_rgba[p_idx]);
                        }
                    }
                }
                y += dy;
            }
        }

        // 3. FG tilemap (32x32 of 16x8 1bpp characters)
        let fg_tiles = self.fg_rom.len() / 16;
        if fg_tiles > 0 && !self.fgctrl_rom.is_empty() {
            for fy in 0..h {
                let sy = vis_y + fy as i32;
                let ey = if flip { 255 - sy } else { sy };
                let my = (ey as usize) & 0xFF;
                let trow = my >> 3;
                let py = my & 7;
                let ctrl_y = usize::from(self.fgctrl_rom[trow & 0x1F] & 0x3F);
                let code_lo = ctrl_y & 1;
                let ram_row = ctrl_y >> 1;
                let row_off = fy * w;

                for fx in 0..w {
                    let sx = vis_x + fx as i32;
                    let ex = if flip { 511 - sx } else { sx };
                    let mx = (ex.wrapping_sub(fg_dx) as usize) & 0x1FF;
                    let tcol = mx >> 4;
                    let px = mx & 15;
                    let base = tcol * 2 + ram_row * 0x40;
                    if base + 1 >= self.fg_ram.len() {
                        continue;
                    }
                    let c1 = self.fg_ram[base + 1];
                    let code = (((usize::from(self.fg_ram[base]) + (usize::from(c1 & 0x1F) << 8))
                        * 2)
                        + code_lo)
                        % fg_tiles;
                    let c_hi = c1 >> 5;
                    let col = usize::from((c_hi & 3) | ((c_hi & 4) << 1));
                    let b = self.fg_rom[code * 16 + py * 2 + (px >> 3)];
                    let bit = (b >> (7 - (px & 7))) & 1;
                    if bit == 0 {
                        continue;
                    }
                    let p_idx = 0x7E0 + col * 2 + 1;
                    if p_idx < pal_len {
                        let dst = (row_off + fx) * 4;
                        fb[dst..dst + 4].copy_from_slice(&self.palette_rgba[p_idx]);
                    }
                }
            }
        }
    }
}

struct QuizDnaBus<'a> {
    d: &'a mut QuizDnaDriver,
}

impl Z80Bus for QuizDnaBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.d.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x8000..=0xBFFF => {
                if self.d.rom_view_enabled {
                    let off = usize::from(self.d.main_bank) * 0x4000 + usize::from(addr - 0x8000);
                    self.d.main_rom.get(off).copied().unwrap_or(0xFF)
                } else if addr < 0xA000 {
                    self.d.fg_ram[usize::from(addr & 0x0FFF)]
                } else {
                    self.d.bg_ram[usize::from(addr - 0xA000)]
                }
            }
            0xC000..=0xDFFF => self.d.work_ram[usize::from(addr - 0xC000)],
            0xE000..=0xFFFF => {
                if self.d.variant == QuizDnaVariant::Gekiretu {
                    if addr < 0xF000 {
                        self.d.pal_ram[usize::from(addr - 0xE000)]
                    } else if addr < 0xF200 {
                        self.d.spriteram[usize::from(addr - 0xF000)]
                    } else {
                        self.d.extra_ram[usize::from(addr - 0xF200)]
                    }
                } else if addr < 0xE200 {
                    self.d.spriteram[usize::from(addr - 0xE000)]
                } else if addr < 0xF000 {
                    self.d.extra_ram[usize::from(addr - 0xE200)]
                } else {
                    self.d.pal_ram[usize::from(addr - 0xF000)]
                }
            }
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0x8000..=0x9FFF => self.d.fg_ram[usize::from(addr & 0x0FFF)] = val,
            0xA000..=0xBFFF => self.d.bg_ram[usize::from(addr - 0xA000)] = val,
            0xC000..=0xDFFF => self.d.work_ram[usize::from(addr - 0xC000)] = val,
            0xE000..=0xFFFF => {
                let mut write_pal = |off: usize| {
                    self.d.pal_ram[off] = val;
                    let idx = off >> 1;
                    let raw =
                        u16::from_le_bytes([self.d.pal_ram[idx * 2], self.d.pal_ram[idx * 2 + 1]]);
                    self.d.palette_rgba[idx] = quizdna_palette_rgba(raw);
                };
                if self.d.variant == QuizDnaVariant::Gekiretu {
                    if addr < 0xF000 {
                        write_pal(usize::from(addr - 0xE000));
                    } else if addr < 0xF200 {
                        self.d.spriteram[usize::from(addr - 0xF000)] = val;
                    } else {
                        self.d.extra_ram[usize::from(addr - 0xF200)] = val;
                    }
                } else if addr < 0xE200 {
                    self.d.spriteram[usize::from(addr - 0xE000)] = val;
                } else if addr < 0xF000 {
                    self.d.extra_ram[usize::from(addr - 0xE200)] = val;
                } else {
                    write_pal(usize::from(addr - 0xF000));
                }
            }
            _ => {}
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        match port & 0xFF {
            0x80 => self.d.p1,
            0x81 => self.d.p2,
            0x90 => self.d.system,
            0x91 => self.d.service,
            0xE0..=0xE1 => self.d.ym2203.read_port((port & 1) as u8),
            0xF0 => self.d.oki.read_status(),
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, val: u8, _at: u64) -> u32 {
        match port & 0xFF {
            0x00..=0x01 if self.d.variant == QuizDnaVariant::Gakupara => {
                self.d.bg_xscroll[usize::from(port & 1)] = val;
            }
            0x02 if self.d.variant == QuizDnaVariant::Gakupara => self.d.bg_yscroll = val,
            0x02..=0x03 if self.d.variant != QuizDnaVariant::Gakupara => {
                self.d.bg_xscroll[usize::from((port - 2) & 1)] = val;
            }
            0x04 if self.d.variant != QuizDnaVariant::Gakupara => self.d.bg_yscroll = val,
            0xC0 => {
                let xor = if self.d.variant == QuizDnaVariant::Gekiretu { 0x0A } else { 0x00 };
                let bank = (val ^ xor) & 0x3F;
                self.d.main_bank = bank;
                self.d.rom_view_enabled = bank != 0;
            }
            0xD0 => {
                self.d.flipscreen = (val & 0x10) != 0;
                self.d.video_enable = (val & 0x20) != 0;
            }
            0xE0..=0xE1 => self.d.ym2203.write_port((port & 1) as u8, val),
            0xF0 => self.d.oki.write(val, &self.d.oki_rom),
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.d.irq_pending
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.d.irq_pending = false;
        0xFF
    }
}

impl ArcadeDriver for QuizDnaDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        format!("NMK/Face {:?}: Z80 @ 8.0 MHz, YM2203 + OKI6295, 384x224", self.desc.shortname)
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.fg_ram.fill(0);
        self.bg_ram.fill(0);
        self.work_ram.fill(0);
        self.spriteram.fill(0);
        self.extra_ram.fill(0);
        self.pal_ram.fill(0);
        self.palette_rgba.fill([0, 0, 0, 0xFF]);
        self.main_bank = 0;
        self.rom_view_enabled = false;
        self.bg_xscroll = [0; 2];
        self.bg_yscroll = 0;
        self.flipscreen = false;
        self.video_enable = false;
        self.irq_pending = false;
        self.ym2203.reset();
        self.oki.reset();
        self.oki.set_pin7(true);
        self.ym_phase = 0.0;
        self.oki_phase = 0.0;
        self.mixer.reset();
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let mut r1 = 0xFFu8;
        if p1.has(ArcadePad::BTN1) {
            r1 &= !0x80;
        }
        if p1.has(ArcadePad::BTN2) {
            r1 &= !0x40;
        }
        if p1.has(ArcadePad::BTN3) {
            r1 &= !0x20;
        }
        if p1.has(ArcadePad::BTN4) {
            r1 &= !0x10;
        }
        self.p1 = r1;

        let mut r2 = 0xFFu8;
        if p2.has(ArcadePad::BTN1) {
            r2 &= !0x80;
        }
        if p2.has(ArcadePad::BTN2) {
            r2 &= !0x40;
        }
        if p2.has(ArcadePad::BTN3) {
            r2 &= !0x20;
        }
        if p2.has(ArcadePad::BTN4) {
            r2 &= !0x10;
        }
        self.p2 = r2;

        let mut sys = 0xFFu8;
        if p1.has(ArcadePad::COIN) {
            sys &= !0x08;
        }
        if p2.has(ArcadePad::COIN) {
            sys &= !0x04;
        }
        if p1.has(ArcadePad::START) {
            sys &= !0x02;
        }
        if p2.has(ArcadePad::START) {
            sys &= !0x01;
        }
        self.system = sys;
        self.service = if input.service_active || p1.has(ArcadePad::SERVICE) { 0xF7 } else { 0xFF };

        // DSW3 on YM2203 port A, DSW2 on YM2203 port B.
        let dsw2 = if self.config.free_play { 0xF0 } else { 0xFF };
        let dsw3 = if self.variant == QuizDnaVariant::QuizDna { 0xFE } else { 0xFF };
        self.ym2203.set_port_a(dsw3);
        self.ym2203.set_port_b(dsw2);

        self.ym_buf.clear();
        self.oki_buf.clear();

        let cyc_frame = (8_000_000.0_f64 / 60.0).round() as u64;
        let mut cpu = std::mem::take(&mut self.cpu);
        let until = cpu.cycles().wrapping_add(cyc_frame);
        {
            let mut bus = QuizDnaBus { d: self };
            cpu.run(&mut bus, until);
        }
        self.cpu = cpu;
        self.irq_pending = true;

        let ym_rate = 4_000_000.0 / f64::from(self.ym2203.prescaler.clocks_per_sample());
        self.ym_phase += ym_rate / 60.0;
        let ym_n = self.ym_phase as u32;
        self.ym_phase -= f64::from(ym_n);
        if render_audio {
            for _ in 0..ym_n {
                self.ym_buf.push(half(
                    self.ym2203.step_sample_mixed(route(0.40, YM2203_FM), route(0.10, YM2203_SSG)),
                ));
            }
        } else if ym_n > 0 {
            self.ym2203.step_timers_only(ym_n);
        }

        let oki_rate = 16_000_000.0 / 1024.0;
        self.oki_phase += oki_rate / 60.0;
        let oki_n = self.oki_phase as u32;
        self.oki_phase -= f64::from(oki_n);
        for _ in 0..oki_n {
            let s = self.oki.step_sample(&self.oki_rom);
            if render_audio {
                self.oki_buf.push(s);
            }
        }

        if render_audio {
            let out_frames = (DEFAULT_SAMPLE_RATE / 60) as usize;
            self.mixer.begin_frame(out_frames);
            self.mixer.mix_resampled_mono(&self.ym_buf, DOUBLE);
            self.mixer.mix_resampled_mono(&self.oki_buf, route(0.30, MSM6295));
            let _ = self.mixer.finish_frame(false);
        }
        if render_video {
            self.render_video();
        }
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.fg_ram.state(io);
        self.bg_ram.state(io);
        self.work_ram.state(io);
        self.spriteram.state(io);
        self.extra_ram.state(io);
        self.pal_ram.state(io);
        self.main_bank.state(io);
        self.rom_view_enabled.state(io);
        self.bg_xscroll.state(io);
        self.bg_yscroll.state(io);
        self.flipscreen.state(io);
        self.video_enable.state(io);
        self.irq_pending.state(io);
        self.ym2203.state(io);
        self.oki.state(io);
        self.ym_phase.state(io);
        self.oki_phase.state(io);
        self.mixer.state(io);
        if io.loading() {
            for i in 0..self.palette_rgba.len() {
                let raw = u16::from_le_bytes([self.pal_ram[i * 2], self.pal_ram[i * 2 + 1]]);
                self.palette_rgba[i] = quizdna_palette_rgba(raw);
            }
        }
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram)
    }
}

// ============================================================================
// 4. QUIZPANI (Quiz Panicuru Fantasy, NMK 1993)
// ============================================================================

struct QuizPaniDriver {
    desc: &'static RomSetDesc,
    config: DriverConfig,
    m68k: M68kCpu,
    pending_ipl: u8,
    m68k_rem: f64,
    irq1_rem: f64,
    main_rom: Vec<u8>,
    bgtiles_rom: Vec<u8>,
    text_rom: Vec<u8>,
    work_ram: Vec<u16>,
    bg_vram: Vec<u16>,
    txt_vram: Vec<u16>,
    scrollreg: [u16; 4],
    pal_ram: Vec<u16>,
    palette_rgba: Vec<[u8; 4]>,
    bgbank: u8,
    txtbank: u8,
    flipscreen: bool,
    oki: Oki6295,
    nmk112: Nmk112,
    oki_rom: OkiBanked,
    oki_phase: f64,
    oki_buf: Vec<i16>,
    system: u16,
    p1_p2: u16,
    dsw1: u16,
    dsw2: u16,
    fb: Framebuffer,
    mixer: AudioMixer,
}

impl QuizPaniDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let desc = rom_set.desc;
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let bgtiles_rom = rom_set.region("bgtiles").unwrap_or(&[]).to_vec();
        let text_rom = rom_set.region("text").unwrap_or(&[]).to_vec();
        let oki_raw = rom_set.region("oki").unwrap_or(&[]).to_vec();
        let oki = Oki6295::new(false);
        let nmk112 = Nmk112::new(0xFF);
        let oki_rom = OkiBanked::new(oki_raw, OkiBankMode::Nmk112 { chip: 0 }, Some(&nmk112));
        let mut d = Self {
            desc,
            config: *config,
            m68k: M68kCpu::new(),
            pending_ipl: 0,
            m68k_rem: 0.0,
            irq1_rem: 0.0,
            main_rom,
            bgtiles_rom,
            text_rom,
            work_ram: vec![0u16; 0x8000],
            bg_vram: vec![0u16; 0x2000],
            txt_vram: vec![0u16; 0x2000],
            scrollreg: [0; 4],
            pal_ram: vec![0u16; 0x200],
            palette_rgba: vec![[0, 0, 0, 0xFF]; 0x200],
            bgbank: 0,
            txtbank: 0,
            flipscreen: false,
            oki,
            nmk112,
            oki_rom,
            oki_phase: 0.0,
            oki_buf: Vec::with_capacity(512),
            system: 0xFFFF,
            p1_p2: 0xFFFF,
            dsw1: 0xFFFF,
            dsw2: 0xFFFF,
            fb: Framebuffer::new(desc.screen.width, desc.screen.height),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        };
        d.reset();
        Ok(d)
    }

    fn read_word(&self, addr: u32) -> u16 {
        let addr = addr & 0xFF_FFFF;
        match addr {
            0x00_0000..=0x07_FFFF | 0x20_0000..=0x33_FFFF => {
                let a = addr as usize;
                if a + 1 < self.main_rom.len() {
                    u16::from_be_bytes([self.main_rom[a], self.main_rom[a + 1]])
                } else {
                    0xFFFF
                }
            }
            0x10_0000 => self.system,
            0x10_0002 => self.p1_p2,
            0x10_0008 => self.dsw1,
            0x10_000A => self.dsw2,
            0x10_4000 => u16::from(self.oki.read_status()),
            0x10_8000..=0x10_83FF => self.pal_ram[((addr - 0x10_8000) >> 1) as usize],
            0x10_C000..=0x10_C007 => self.scrollreg[((addr - 0x10_C000) >> 1) as usize],
            0x11_0000..=0x11_3FFF => self.bg_vram[((addr - 0x11_0000) >> 1) as usize],
            0x11_C000..=0x11_FFFF => self.txt_vram[((addr - 0x11_C000) >> 1) as usize],
            0x18_0000..=0x18_FFFF => self.work_ram[((addr - 0x18_0000) >> 1) as usize],
            _ => 0xFFFF,
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, hi: bool, lo: bool) {
        let addr = addr & 0xFF_FFFF;
        let comb = |old: u16| -> u16 {
            let mut o = old;
            if hi {
                o = (o & 0x00FF) | (val & 0xFF00);
            }
            if lo {
                o = (o & 0xFF00) | (val & 0x00FF);
            }
            o
        };
        match addr {
            0x10_0014 => self.flipscreen = (val & 1) != 0,
            0x10_0018 if lo => {
                self.txtbank = ((val & 0x30) >> 4) as u8;
                self.bgbank = (val & 3) as u8;
            }
            0x10_4000 if lo => self.oki.write(val as u8, &self.oki_rom.view),
            0x10_4020..=0x10_4027 if lo => {
                let chip = self.nmk112.write(((addr - 0x10_4020) >> 1) as usize, val as u8);
                if chip == 0 {
                    self.oki_rom.rebuild(Some(&self.nmk112));
                }
            }
            0x10_8000..=0x10_83FF => {
                let idx = ((addr - 0x10_8000) >> 1) as usize;
                let nv = comb(self.pal_ram[idx]);
                self.pal_ram[idx] = nv;
                self.palette_rgba[idx] = nmk_palette_rgba(nv);
            }
            0x10_C000..=0x10_C007 => {
                let idx = ((addr - 0x10_C000) >> 1) as usize;
                self.scrollreg[idx] = comb(self.scrollreg[idx]);
            }
            0x11_0000..=0x11_3FFF => {
                let idx = ((addr - 0x11_0000) >> 1) as usize;
                self.bg_vram[idx] = comb(self.bg_vram[idx]);
            }
            0x11_C000..=0x11_FFFF => {
                let idx = ((addr - 0x11_C000) >> 1) as usize;
                self.txt_vram[idx] = comb(self.txt_vram[idx]);
            }
            0x18_0000..=0x18_FFFF => {
                let idx = ((addr - 0x18_0000) >> 1) as usize;
                self.work_ram[idx] = comb(self.work_ram[idx]);
            }
            _ => {}
        }
    }

    fn draw_layer(&mut self, txt: bool) {
        let w = 384usize;
        let h = 224usize;
        let sx = i32::from(self.scrollreg[if txt { 2 } else { 0 }]);
        let sy = i32::from(self.scrollreg[if txt { 3 } else { 1 }]);
        let bank = usize::from(if txt { self.txtbank } else { self.bgbank }) * 0x1000;
        let color_base = if txt { 0x100usize } else { 0x000usize };
        let rom = if txt { &self.bgtiles_rom } else { &self.text_rom };
        let vram = if txt { &self.txt_vram } else { &self.bg_vram };
        let flip = self.flipscreen;
        let fb = self.fb.rgba_mut();

        for fy in 0..h {
            let screen_y = 16 + fy as i32;
            let ey = if flip { 255 - screen_y } else { screen_y };
            let my = (ey.wrapping_add(sy) as usize) & 0x1FF;
            let trow = my >> 4;
            let py = my & 15;
            let row_off = fy * w;

            for fx in 0..w {
                let screen_x = fx as i32;
                let ex = if flip { 383 - screen_x } else { screen_x };
                let mx = (ex.wrapping_sub(64).wrapping_add(sx) as usize) & 0xFFF;
                let tcol = mx >> 4;
                let px = mx & 15;
                let idx = ((trow & 0x0F) + ((tcol & 0xFF) << 4) + ((trow & 0x70) << 8)) & 0x1FFF;
                let raw = vram[idx];
                let code = (usize::from(raw & 0xFFF)) + bank;
                let pen = tile_16x16_4bpp_msb(rom, code, px, py);
                if txt && pen == 15 {
                    continue;
                }
                let p_idx = color_base + usize::from(raw >> 12) * 16 + usize::from(pen);
                if p_idx < self.palette_rgba.len() {
                    let dst = (row_off + fx) * 4;
                    fb[dst..dst + 4].copy_from_slice(&self.palette_rgba[p_idx]);
                }
            }
        }
    }
}

struct QuizPaniBus<'a> {
    d: &'a mut QuizPaniDriver,
}

impl M68kBus for QuizPaniBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let w = self.d.read_word(addr & !1);
        if (addr & 1) == 0 { (w >> 8) as u8 } else { (w & 0xFF) as u8 }
    }
    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.d.read_word(addr)
    }
    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let even = (addr & 1) == 0;
        let w = if even { u16::from(val) << 8 } else { u16::from(val) };
        self.d.write_word(addr & !1, w, even, !even);
    }
    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.d.write_word(addr, val, true, true);
    }
    fn ipl(&mut self, _at: u64) -> u8 {
        self.d.pending_ipl
    }
    fn acknowledge_interrupt(&mut self, _level: u8, _at: u64) -> Option<u8> {
        self.d.pending_ipl = 0;
        None
    }
}

impl ArcadeDriver for QuizPaniDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "NMK Quiz Panicuru Fantasy: 68000 @ 10.0 MHz, OKI6295 + NMK112, 384x224".to_owned()
    }

    fn reset(&mut self) {
        self.pending_ipl = 0;
        self.m68k_rem = 0.0;
        self.irq1_rem = 0.0;
        self.work_ram.fill(0);
        self.bg_vram.fill(0);
        self.txt_vram.fill(0);
        self.scrollreg = [0; 4];
        self.pal_ram.fill(0);
        self.palette_rgba.fill([0, 0, 0, 0xFF]);
        self.bgbank = 0;
        self.txtbank = 0;
        self.flipscreen = false;
        self.oki.reset();
        self.oki.set_pin7(false);
        self.nmk112.reset();
        self.oki_rom.reset(Some(&self.nmk112));
        self.oki_phase = 0.0;
        self.mixer.reset();
        let mut cpu = std::mem::take(&mut self.m68k);
        {
            let mut bus = QuizPaniBus { d: self };
            cpu.reset(&mut bus);
        }
        self.m68k = cpu;
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let mut sys = 0xFFFFu16;
        if p1.has(ArcadePad::COIN) {
            sys &= !0x01;
        }
        if p2.has(ArcadePad::COIN) {
            sys &= !0x02;
        }
        if input.service_active || p1.has(ArcadePad::SERVICE) {
            sys &= !0x04;
        }
        if p1.has(ArcadePad::START) {
            sys &= !0x08;
        }
        if p2.has(ArcadePad::START) {
            sys &= !0x10;
        }
        self.system = sys;

        let mut pb = 0xFFFFu16;
        if p1.has(ArcadePad::BTN1) {
            pb &= !0x0001;
        }
        if p1.has(ArcadePad::BTN2) {
            pb &= !0x0002;
        }
        if p1.has(ArcadePad::BTN3) {
            pb &= !0x0004;
        }
        if p1.has(ArcadePad::BTN4) {
            pb &= !0x0008;
        }
        if p2.has(ArcadePad::BTN1) {
            pb &= !0x0100;
        }
        if p2.has(ArcadePad::BTN2) {
            pb &= !0x0200;
        }
        if p2.has(ArcadePad::BTN3) {
            pb &= !0x0400;
        }
        if p2.has(ArcadePad::BTN4) {
            pb &= !0x0800;
        }
        self.p1_p2 = pb;
        self.dsw1 = 0xFFFF;
        self.dsw2 = if self.config.free_play { 0xFF03 } else { 0xFFFF };

        self.oki_buf.clear();
        let slice_secs = (1.0 / 60.0) / 16.0;
        for slice in 0..16u32 {
            self.irq1_rem += slice_secs * 164.0;
            if self.irq1_rem >= 1.0 {
                self.irq1_rem -= 1.0;
                self.pending_ipl = self.pending_ipl.max(1);
            }
            if slice == 15 {
                self.pending_ipl = self.pending_ipl.max(4);
            }
            let cyc_f = slice_secs * 10_000_000.0 + self.m68k_rem;
            let cyc = cyc_f as u64;
            self.m68k_rem = cyc_f - (cyc as f64);
            if cyc > 0 {
                let mut cpu = std::mem::take(&mut self.m68k);
                if self.pending_ipl != 0 {
                    cpu.invalidate_irq_cache();
                }
                let target = cpu.cycles().wrapping_add(cyc);
                {
                    let mut bus = QuizPaniBus { d: self };
                    cpu.run(&mut bus, target);
                }
                self.m68k = cpu;
            }
            self.oki_phase += slice_secs * (4_000_000.0 / 165.0);
            let n = self.oki_phase as u32;
            self.oki_phase -= f64::from(n);
            for _ in 0..n {
                let s = self.oki.step_sample(&self.oki_rom.view);
                if render_audio {
                    self.oki_buf.push(s);
                }
            }
        }
        if render_audio {
            let out_frames = (DEFAULT_SAMPLE_RATE / 60) as usize;
            self.mixer.begin_frame(out_frames);
            self.mixer.mix_resampled_mono(&self.oki_buf, route(1.0, MSM6295));
            let _ = self.mixer.finish_frame(false);
        }
        if render_video {
            self.fb.clear([0, 0, 0, 0xFF]);
            self.draw_layer(false);
            self.draw_layer(true);
        }
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        self.m68k.state(io);
        self.pending_ipl.state(io);
        self.m68k_rem.state(io);
        self.irq1_rem.state(io);
        self.work_ram.state(io);
        self.bg_vram.state(io);
        self.txt_vram.state(io);
        self.scrollreg.state(io);
        self.pal_ram.state(io);
        self.bgbank.state(io);
        self.txtbank.state(io);
        self.flipscreen.state(io);
        self.oki.state(io);
        self.nmk112.state(io);
        self.oki_phase.state(io);
        self.mixer.state(io);
        if io.loading() {
            for (dst, &raw) in self.palette_rgba.iter_mut().zip(self.pal_ram.iter()) {
                *dst = nmk_palette_rgba(raw);
            }
            self.oki_rom.rebuild(Some(&self.nmk112));
        }
    }

    fn system_ram_words(&self) -> Option<&[u16]> {
        Some(&self.work_ram)
    }
}

// ============================================================================
// Static ROM Manifests (9 sets: 6 parents + 3 clones)
// ============================================================================

static ROM_CULTURES: RomSetDesc = RomSetDesc {
    shortname: "cultures",
    parent: None,
    bios: None,
    description: "Jibun wo Migaku Culture School Mahjong Hen",
    year: "1994",
    manufacturer: "Face",
    driver_id: CULTURES_DRIVER_ID,
    screen: ScreenSpec {
        width: 384,
        height: 240,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
    },
    players: 1,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x40000,
            fill_byte: 0,
            entries: &[RomEntry {
                name: "ma01.u12",
                size: 0x40000,
                crc32: 0xF574_17B3,
                offset: 0,
                flags: RomFlags::NONE,
            }],
        },
        RomRegionDesc {
            name: "bg0",
            total_size: 0x400000,
            fill_byte: 0,
            entries: &[
                RomEntry {
                    name: "bg0c.u45",
                    size: 0x200000,
                    crc32: 0xAD2E_1263,
                    offset: 0,
                    flags: RomFlags::NONE,
                },
                RomEntry {
                    name: "bg0c2.u46",
                    size: 0x100000,
                    crc32: 0x97C7_1C09,
                    offset: 0x200000,
                    flags: RomFlags::NONE,
                },
            ],
        },
        RomRegionDesc {
            name: "bg1",
            total_size: 0x400000,
            fill_byte: 0,
            entries: &[
                RomEntry {
                    name: "bg2c.u68",
                    size: 0x200000,
                    crc32: 0xFA59_8644,
                    offset: 0,
                    flags: RomFlags::NONE,
                },
                RomEntry {
                    name: "bg1t.u67",
                    size: 0x100000,
                    crc32: 0xD2E5_94EE,
                    offset: 0x200000,
                    flags: RomFlags::NONE,
                },
            ],
        },
        RomRegionDesc {
            name: "bg2",
            total_size: 0x400000,
            fill_byte: 0,
            entries: &[
                RomEntry {
                    name: "bg1c.u80",
                    size: 0x200000,
                    crc32: 0x9AB9_9BD9,
                    offset: 0,
                    flags: RomFlags::NONE,
                },
                RomEntry {
                    name: "bg2t.u79",
                    size: 0x100000,
                    crc32: 0x0610_A79F,
                    offset: 0x200000,
                    flags: RomFlags::NONE,
                },
            ],
        },
        RomRegionDesc {
            name: "oki",
            total_size: 0x200000,
            fill_byte: 0,
            entries: &[RomEntry {
                name: "pcm.u87",
                size: 0x200000,
                crc32: 0x8420_6475,
                offset: 0,
                flags: RomFlags::NONE,
            }],
        },
    ],
};

static ROM_DDEALER: RomSetDesc = RomSetDesc {
    shortname: "ddealer",
    parent: None,
    bios: None,
    description: "Double Dealer",
    year: "1991",
    manufacturer: "NMK",
    driver_id: DDEALER_DRIVER_ID,
    screen: ScreenSpec {
        width: 384,
        height: 224,
        refresh_hz: 56.1806,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x40000,
            fill_byte: 0,
            entries: &[
                RomEntry {
                    name: "1.ic6",
                    size: 0x20000,
                    crc32: 0xCE0D_FF50,
                    offset: 1,
                    flags: RomFlags::SKIP_1,
                },
                RomEntry {
                    name: "2.ic28",
                    size: 0x20000,
                    crc32: 0xF00C_346F,
                    offset: 0,
                    flags: RomFlags::SKIP_1,
                },
            ],
        },
        RomRegionDesc {
            name: "protcpu",
            total_size: 0x4000,
            fill_byte: 0,
            entries: &[RomEntry {
                name: "nmk-110_ddealer.bin",
                size: 0x4000,
                crc32: 0x088D_B9B4,
                offset: 0,
                flags: RomFlags::NONE,
            }],
        },
        RomRegionDesc {
            name: "bgrom",
            total_size: 0x20000,
            fill_byte: 0,
            entries: &[RomEntry {
                name: "4.ic65",
                size: 0x20000,
                crc32: 0x4939_FF1B,
                offset: 0,
                flags: RomFlags::NONE,
            }],
        },
        RomRegionDesc {
            name: "fgrom",
            total_size: 0x80000,
            fill_byte: 0,
            entries: &[RomEntry {
                name: "3.ic64",
                size: 0x80000,
                crc32: 0x660E_367C,
                offset: 0,
                flags: RomFlags::NONE,
            }],
        },
        RomRegionDesc {
            name: "nmk_irq:htiming",
            total_size: 0x100,
            fill_byte: 0,
            entries: &[RomEntry {
                name: "6.ic86",
                size: 0x100,
                crc32: 0x4356_53A2,
                offset: 0,
                flags: RomFlags::NONE,
            }],
        },
        RomRegionDesc {
            name: "nmk_irq:vtiming",
            total_size: 0x100,
            fill_byte: 0,
            entries: &[RomEntry {
                name: "5.ic67",
                size: 0x100,
                crc32: 0x1D3D_7E17,
                offset: 0,
                flags: RomFlags::NONE,
            }],
        },
    ],
};

static ROM_QUIZDNA: RomSetDesc = RomSetDesc {
    shortname: "quizdna",
    parent: None,
    bios: None,
    description: "Quiz DNA no Hanran (Japan)",
    year: "1992",
    manufacturer: "Face",
    driver_id: QUIZDNA_DRIVER_ID,
    screen: ScreenSpec {
        width: 384,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x100000,
            fill_byte: 0,
            entries: &[RomEntry {
                name: "quiz2-pr.28",
                size: 0x80000,
                crc32: 0xA428_EDE4,
                offset: 0,
                flags: RomFlags::NONE,
            }],
        },
        RomRegionDesc {
            name: "fgtiles",
            total_size: 0x40000,
            fill_byte: 0,
            entries: &[RomEntry {
                name: "quiz2.102",
                size: 0x20000,
                crc32: 0x6240_2AC9,
                offset: 0,
                flags: RomFlags::NONE,
            }],
        },
        RomRegionDesc {
            name: "bgtiles",
            total_size: 0x108000,
            fill_byte: 0,
            entries: &[RomEntry {
                name: "quiz2-bg.100",
                size: 0x100000,
                crc32: 0xF1D0_CAC2,
                offset: 0,
                flags: RomFlags::NONE,
            }],
        },
        RomRegionDesc {
            name: "sprites",
            total_size: 0x108000,
            fill_byte: 0,
            entries: &[
                RomEntry {
                    name: "quiz2-ob.98",
                    size: 0x100000,
                    crc32: 0x682F_19A6,
                    offset: 0,
                    flags: RomFlags::NONE,
                },
                RomEntry {
                    name: "quiz2ob2.97",
                    size: 0x8000,
                    crc32: 0x0373_6B1A,
                    offset: 0x100000,
                    flags: RomFlags::NONE,
                },
            ],
        },
        RomRegionDesc {
            name: "oki",
            total_size: 0x80000,
            fill_byte: 0,
            entries: &[RomEntry {
                name: "quiz2-sn.32",
                size: 0x40000,
                crc32: 0x1C04_4637,
                offset: 0,
                flags: RomFlags::NONE,
            }],
        },
        RomRegionDesc {
            name: "fgctrl",
            total_size: 0x20,
            fill_byte: 0,
            entries: &[RomEntry {
                name: "quiz2.148",
                size: 0x20,
                crc32: 0x9126_7E8A,
                offset: 0,
                flags: RomFlags::NONE,
            }],
        },
    ],
};

static ROM_GAKUPARA: RomSetDesc = RomSetDesc {
    shortname: "gakupara",
    parent: None,
    bios: None,
    description: "Quiz Gakuen Paradise (Japan, rev. 1.03)",
    year: "1991",
    manufacturer: "NMK",
    driver_id: QUIZDNA_DRIVER_ID,
    screen: ScreenSpec {
        width: 384,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x100000,
            fill_byte: 0,
            entries: &[
                RomEntry {
                    name: "u28.bin",
                    size: 0x80000,
                    crc32: 0x7212_4BB8,
                    offset: 0,
                    flags: RomFlags::NONE,
                },
                RomEntry {
                    name: "u29.bin",
                    size: 0x40000,
                    crc32: 0x09F4_948E,
                    offset: 0x80000,
                    flags: RomFlags::NONE,
                },
            ],
        },
        RomRegionDesc {
            name: "fgtiles",
            total_size: 0x40000,
            fill_byte: 0,
            entries: &[
                RomEntry {
                    name: "u102.bin",
                    size: 0x20000,
                    crc32: 0x6240_2AC9,
                    offset: 0,
                    flags: RomFlags::NONE,
                },
                RomEntry {
                    name: "u103.bin",
                    size: 0x20000,
                    crc32: 0x3864_4251,
                    offset: 0x20000,
                    flags: RomFlags::NONE,
                },
            ],
        },
        RomRegionDesc {
            name: "bgtiles",
            total_size: 0x108000,
            fill_byte: 0,
            entries: &[
                RomEntry {
                    name: "u100.bin",
                    size: 0x100000,
                    crc32: 0xF9D8_86EA,
                    offset: 0,
                    flags: RomFlags::NONE,
                },
                RomEntry {
                    name: "u99.bin",
                    size: 0x8000,
                    crc32: 0xAC22_4D0A,
                    offset: 0x100000,
                    flags: RomFlags::NONE,
                },
            ],
        },
        RomRegionDesc {
            name: "sprites",
            total_size: 0x108000,
            fill_byte: 0,
            entries: &[
                RomEntry {
                    name: "u98.bin",
                    size: 0x100000,
                    crc32: 0xA6E8_CB56,
                    offset: 0,
                    flags: RomFlags::NONE,
                },
                RomEntry {
                    name: "u97.bin",
                    size: 0x8000,
                    crc32: 0x9DAC_D5C9,
                    offset: 0x100000,
                    flags: RomFlags::NONE,
                },
            ],
        },
        RomRegionDesc {
            name: "oki",
            total_size: 0x80000,
            fill_byte: 0,
            entries: &[RomEntry {
                name: "u32.bin",
                size: 0x40000,
                crc32: 0xEB03_C535,
                offset: 0,
                flags: RomFlags::NONE,
            }],
        },
        RomRegionDesc {
            name: "fgctrl",
            total_size: 0x20,
            fill_byte: 0,
            entries: &[RomEntry {
                name: "u148.bin",
                size: 0x20,
                crc32: 0x971D_F9D2,
                offset: 0,
                flags: RomFlags::NONE,
            }],
        },
    ],
};

static ROM_GAKUPARA102: RomSetDesc = RomSetDesc {
    shortname: "gakupara102",
    parent: Some("gakupara"),
    bios: None,
    description: "Quiz Gakuen Paradise (Japan, rev. 1.02)",
    year: "1991",
    manufacturer: "NMK",
    driver_id: QUIZDNA_DRIVER_ID,
    screen: ScreenSpec {
        width: 384,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x100000,
            fill_byte: 0,
            entries: &[
                RomEntry {
                    name: "u28.bin",
                    size: 0x80000,
                    crc32: 0x9256_C18A,
                    offset: 0,
                    flags: RomFlags::NONE,
                },
                RomEntry {
                    name: "u29.bin",
                    size: 0x40000,
                    crc32: 0x09F4_948E,
                    offset: 0x80000,
                    flags: RomFlags::NONE,
                },
            ],
        },
        RomRegionDesc {
            name: "fgtiles",
            total_size: 0x40000,
            fill_byte: 0,
            entries: &[
                RomEntry {
                    name: "u102.bin",
                    size: 0x20000,
                    crc32: 0x6240_2AC9,
                    offset: 0,
                    flags: RomFlags::NONE,
                },
                RomEntry {
                    name: "u103.bin",
                    size: 0x20000,
                    crc32: 0x3864_4251,
                    offset: 0x20000,
                    flags: RomFlags::NONE,
                },
            ],
        },
        RomRegionDesc {
            name: "bgtiles",
            total_size: 0x108000,
            fill_byte: 0,
            entries: &[
                RomEntry {
                    name: "u100.bin",
                    size: 0x100000,
                    crc32: 0xF9D8_86EA,
                    offset: 0,
                    flags: RomFlags::NONE,
                },
                RomEntry {
                    name: "u99.bin",
                    size: 0x8000,
                    crc32: 0xAC22_4D0A,
                    offset: 0x100000,
                    flags: RomFlags::NONE,
                },
            ],
        },
        RomRegionDesc {
            name: "sprites",
            total_size: 0x108000,
            fill_byte: 0,
            entries: &[
                RomEntry {
                    name: "u98.bin",
                    size: 0x100000,
                    crc32: 0xA6E8_CB56,
                    offset: 0,
                    flags: RomFlags::NONE,
                },
                RomEntry {
                    name: "u97.bin",
                    size: 0x8000,
                    crc32: 0x9DAC_D5C9,
                    offset: 0x100000,
                    flags: RomFlags::NONE,
                },
            ],
        },
        RomRegionDesc {
            name: "oki",
            total_size: 0x80000,
            fill_byte: 0,
            entries: &[RomEntry {
                name: "u32.bin",
                size: 0x40000,
                crc32: 0xEB03_C535,
                offset: 0,
                flags: RomFlags::NONE,
            }],
        },
        RomRegionDesc {
            name: "fgctrl",
            total_size: 0x20,
            fill_byte: 0,
            entries: &[RomEntry {
                name: "u148.bin",
                size: 0x20,
                crc32: 0x971D_F9D2,
                offset: 0,
                flags: RomFlags::NONE,
            }],
        },
    ],
};

static ROM_GEKIRETU: RomSetDesc = RomSetDesc {
    shortname: "gekiretu",
    parent: None,
    bios: None,
    description: "Quiz Gekiretsu Scramble (Japan)",
    year: "1993",
    manufacturer: "Face",
    driver_id: QUIZDNA_DRIVER_ID,
    screen: ScreenSpec {
        width: 384,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x100000,
            fill_byte: 0,
            entries: &[RomEntry {
                name: "quiz3-pr.28",
                size: 0x80000,
                crc32: 0xA761_E86F,
                offset: 0,
                flags: RomFlags::NONE,
            }],
        },
        RomRegionDesc {
            name: "fgtiles",
            total_size: 0x40000,
            fill_byte: 0,
            entries: &[RomEntry {
                name: "quiz3.102",
                size: 0x20000,
                crc32: 0x6240_2AC9,
                offset: 0,
                flags: RomFlags::NONE,
            }],
        },
        RomRegionDesc {
            name: "bgtiles",
            total_size: 0x108000,
            fill_byte: 0,
            entries: &[RomEntry {
                name: "quiz3-bg.100",
                size: 0x100000,
                crc32: 0xCB92_72FD,
                offset: 0,
                flags: RomFlags::NONE,
            }],
        },
        RomRegionDesc {
            name: "sprites",
            total_size: 0x108000,
            fill_byte: 0,
            entries: &[RomEntry {
                name: "quiz3-ob.98",
                size: 0x100000,
                crc32: 0x01BE_D020,
                offset: 0,
                flags: RomFlags::NONE,
            }],
        },
        RomRegionDesc {
            name: "oki",
            total_size: 0x80000,
            fill_byte: 0,
            entries: &[RomEntry {
                name: "quiz3-sn.32",
                size: 0x40000,
                crc32: 0x36DC_A582,
                offset: 0,
                flags: RomFlags::NONE,
            }],
        },
        RomRegionDesc {
            name: "fgctrl",
            total_size: 0x20,
            fill_byte: 0,
            entries: &[RomEntry {
                name: "quiz3.148",
                size: 0x20,
                crc32: 0x9126_7E8A,
                offset: 0,
                flags: RomFlags::NONE,
            }],
        },
    ],
};

static ROM_GEKIRETUP: RomSetDesc = RomSetDesc {
    shortname: "gekiretup",
    parent: Some("gekiretu"),
    bios: None,
    description: "Quiz Gekiretsu Scramble (Japan, prototype)",
    year: "1993",
    manufacturer: "Face",
    driver_id: QUIZDNA_DRIVER_ID,
    screen: ScreenSpec {
        width: 384,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x100000,
            fill_byte: 0,
            entries: &[RomEntry {
                name: "quiz3-pr.28",
                size: 0x80000,
                crc32: 0xA761_E86F,
                offset: 0,
                flags: RomFlags::NONE,
            }],
        },
        RomRegionDesc {
            name: "fgtiles",
            total_size: 0x40000,
            fill_byte: 0,
            entries: &[RomEntry {
                name: "quiz3.102",
                size: 0x20000,
                crc32: 0x6240_2AC9,
                offset: 0,
                flags: RomFlags::NONE,
            }],
        },
        RomRegionDesc {
            name: "bgtiles",
            total_size: 0x108000,
            fill_byte: 0,
            entries: &[RomEntry {
                name: "quiz3-bg.100",
                size: 0x100000,
                crc32: 0xCB92_72FD,
                offset: 0,
                flags: RomFlags::NONE,
            }],
        },
        RomRegionDesc {
            name: "sprites",
            total_size: 0x108000,
            fill_byte: 0,
            entries: &[RomEntry {
                name: "quiz3-ob.98",
                size: 0x100000,
                crc32: 0x01BE_D020,
                offset: 0,
                flags: RomFlags::NONE,
            }],
        },
        RomRegionDesc {
            name: "oki",
            total_size: 0x80000,
            fill_byte: 0,
            entries: &[RomEntry {
                name: "quiz3-sn.32",
                size: 0x40000,
                crc32: 0x36DC_A582,
                offset: 0,
                flags: RomFlags::NONE,
            }],
        },
        RomRegionDesc {
            name: "fgctrl",
            total_size: 0x20,
            fill_byte: 0,
            entries: &[RomEntry {
                name: "quiz3.148",
                size: 0x20,
                crc32: 0x9126_7E8A,
                offset: 0,
                flags: RomFlags::NONE,
            }],
        },
    ],
};

static ROM_QUIZPANI: RomSetDesc = RomSetDesc {
    shortname: "quizpani",
    parent: None,
    bios: None,
    description: "Quiz Panicuru Fantasy",
    year: "1993",
    manufacturer: "NMK",
    driver_id: QUIZPANI_DRIVER_ID,
    screen: ScreenSpec {
        width: 384,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x340000,
            fill_byte: 0,
            entries: &[
                RomEntry {
                    name: "93094-51.127",
                    size: 0x80000,
                    crc32: 0x2B7A_29D4,
                    offset: 0,
                    flags: RomFlags::SWAP_16,
                },
                RomEntry {
                    name: "93094-52.126",
                    size: 0x80000,
                    crc32: 0x0617_524E,
                    offset: 0x200001,
                    flags: RomFlags::SKIP_1,
                },
                RomEntry {
                    name: "93094-53.125",
                    size: 0x20000,
                    crc32: 0x7E0A_B49C,
                    offset: 0x300001,
                    flags: RomFlags::SKIP_1,
                },
            ],
        },
        RomRegionDesc {
            name: "bgtiles",
            total_size: 0x200000,
            fill_byte: 0,
            entries: &[
                RomEntry {
                    name: "93090-11.2",
                    size: 0x100000,
                    crc32: 0x4B3A_B155,
                    offset: 0,
                    flags: RomFlags::NONE,
                },
                RomEntry {
                    name: "93090-12.1",
                    size: 0x100000,
                    crc32: 0x3F2E_BFA5,
                    offset: 0x100000,
                    flags: RomFlags::NONE,
                },
            ],
        },
        RomRegionDesc {
            name: "text",
            total_size: 0x200000,
            fill_byte: 0,
            entries: &[
                RomEntry {
                    name: "93090-21.10",
                    size: 0x100000,
                    crc32: 0x6375_4242,
                    offset: 0,
                    flags: RomFlags::NONE,
                },
                RomEntry {
                    name: "93090-22.9",
                    size: 0x100000,
                    crc32: 0x9338_2CD3,
                    offset: 0x100000,
                    flags: RomFlags::NONE,
                },
            ],
        },
        RomRegionDesc {
            name: "oki",
            total_size: 0x300000,
            fill_byte: 0,
            entries: &[
                RomEntry {
                    name: "93090-31.58",
                    size: 0x100000,
                    crc32: 0x1CCE_0E13,
                    offset: 0,
                    flags: RomFlags::NONE,
                },
                RomEntry {
                    name: "93090-32.57",
                    size: 0x100000,
                    crc32: 0x5D38_F62E,
                    offset: 0x100000,
                    flags: RomFlags::NONE,
                },
                RomEntry {
                    name: "93090-4.56",
                    size: 0x100000,
                    crc32: 0xEE37_0ED6,
                    offset: 0x200000,
                    flags: RomFlags::NONE,
                },
            ],
        },
        RomRegionDesc {
            name: "proms",
            total_size: 0x300,
            fill_byte: 0,
            entries: &[
                RomEntry {
                    name: "qz6.88",
                    size: 0x100,
                    crc32: 0x19DB_BAD2,
                    offset: 0,
                    flags: RomFlags::NONE,
                },
                RomEntry {
                    name: "qz7.99",
                    size: 0x100,
                    crc32: 0x1F80_2AF1,
                    offset: 0x100,
                    flags: RomFlags::NONE,
                },
                RomEntry {
                    name: "qz8.121",
                    size: 0x100,
                    crc32: 0xB4C1_9741,
                    offset: 0x200,
                    flags: RomFlags::NONE,
                },
            ],
        },
    ],
};

static ROM_QUIZPANIR: RomSetDesc = RomSetDesc {
    shortname: "quizpanir",
    parent: Some("quizpani"),
    bios: None,
    description: "Medal Quiz Panicuru Roulette",
    year: "1994",
    manufacturer: "NMK",
    driver_id: QUIZPANI_DRIVER_ID,
    screen: ScreenSpec {
        width: 384,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
    },
    players: 1,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        RomRegionDesc {
            name: "maincpu",
            total_size: 0x340000,
            fill_byte: 0,
            entries: &[
                RomEntry {
                    name: "127",
                    size: 0x80000,
                    crc32: 0xF6B1_00A2,
                    offset: 0,
                    flags: RomFlags::SWAP_16,
                },
                RomEntry {
                    name: "qzc-52.126",
                    size: 0x80000,
                    crc32: 0x97CB_F439,
                    offset: 0x200001,
                    flags: RomFlags::SKIP_1,
                },
            ],
        },
        RomRegionDesc {
            name: "bgtiles",
            total_size: 0x200000,
            fill_byte: 0,
            entries: &[
                RomEntry {
                    name: "93090-11.2",
                    size: 0x100000,
                    crc32: 0x4B3A_B155,
                    offset: 0,
                    flags: RomFlags::NONE,
                },
                RomEntry {
                    name: "93090-12.1",
                    size: 0x100000,
                    crc32: 0x3F2E_BFA5,
                    offset: 0x100000,
                    flags: RomFlags::NONE,
                },
            ],
        },
        RomRegionDesc {
            name: "text",
            total_size: 0x200000,
            fill_byte: 0,
            entries: &[
                RomEntry {
                    name: "10",
                    size: 0x80000,
                    crc32: 0xE40E_2C53,
                    offset: 0,
                    flags: RomFlags::NONE,
                },
                RomEntry {
                    name: "93090-22.9",
                    size: 0x100000,
                    crc32: 0x9338_2CD3,
                    offset: 0x100000,
                    flags: RomFlags::NONE,
                },
            ],
        },
        RomRegionDesc {
            name: "oki",
            total_size: 0x300000,
            fill_byte: 0,
            entries: &[
                RomEntry {
                    name: "93090-31.58",
                    size: 0x100000,
                    crc32: 0x1CCE_0E13,
                    offset: 0,
                    flags: RomFlags::NONE,
                },
                RomEntry {
                    name: "93090-32.57",
                    size: 0x100000,
                    crc32: 0x5D38_F62E,
                    offset: 0x100000,
                    flags: RomFlags::NONE,
                },
                RomEntry {
                    name: "93090-4.56",
                    size: 0x100000,
                    crc32: 0xEE37_0ED6,
                    offset: 0x200000,
                    flags: RomFlags::NONE,
                },
            ],
        },
        RomRegionDesc {
            name: "proms",
            total_size: 0x300,
            fill_byte: 0,
            entries: &[
                RomEntry {
                    name: "qz6.88",
                    size: 0x100,
                    crc32: 0x19DB_BAD2,
                    offset: 0,
                    flags: RomFlags::NONE,
                },
                RomEntry {
                    name: "qz7.99",
                    size: 0x100,
                    crc32: 0x1F80_2AF1,
                    offset: 0x100,
                    flags: RomFlags::NONE,
                },
                RomEntry {
                    name: "qz8.121",
                    size: 0x100,
                    crc32: 0xB4C1_9741,
                    offset: 0x200,
                    flags: RomFlags::NONE,
                },
            ],
        },
    ],
};

/// All static ROM set descriptors for NMK / Face sibling boards (`cultures`, `ddealer`, `quizdna`,
/// `quizpani`).
pub static SIBLING_ROM_SETS: &[&RomSetDesc] = &[
    &ROM_CULTURES,
    &ROM_DDEALER,
    &ROM_QUIZDNA,
    &ROM_GAKUPARA,
    &ROM_GAKUPARA102,
    &ROM_GEKIRETU,
    &ROM_GEKIRETUP,
    &ROM_QUIZPANI,
    &ROM_QUIZPANIR,
];
