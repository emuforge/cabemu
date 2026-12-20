//! Sibling Seta 2D arcade board families:
//! - `seta_champbwl` (`champbwl.cpp`): Z80 + X1-001 + X1-010 (Champion Bowling, Doraemon).
//! - `seta_srmp2` (`srmp2.cpp`): 68k/Z80 + X1-001 + AY-3-8910 + MSM5205 + IOX HLE.
//! - `seta_st0016` (`simple_st0016.cpp`/`st0016.cpp`): Z80 ST0016 SoC (tiles/sprites + 8-ch PCM).
//! - `seta_classic` (`speedatk`, `hanaawas`, `hanadojo`, `albazc`, `albazg`, `rmhaihai`, `vsmjtria`).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{MSM5205, X1_010, route, ssg};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_m68000::{Bus as Bus68k, Cpu as Cpu68k};
use forge_msm5205::{BitWidth, Msm5205};
use forge_state::{StateIo, Stateful};
use forge_ym2149::Ym2149;
use forge_z80::{Bus as BusZ80, Cpu as CpuZ80};

use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

use super::chips::{
    ClipRect, CoinImpulse, IoxHle, TileSet, TrackballState, X1001, X1001Config, X1010Wrap,
    decode_seta_16x16_4bpp_split, decode_tiles_bitplanes, resolve_indexed_to_rgba, xbgr555_to_rgba,
    xrgb555_to_rgba,
};
use super::siblings_roms::{
    DRIVER_CHAMPBWL as DRIVER_ID_CHAMPBWL, DRIVER_CLASSIC as DRIVER_ID_CLASSIC,
    DRIVER_SRMP2 as DRIVER_ID_SRMP2, DRIVER_ST0016 as DRIVER_ID_ST0016,
};

/// Driver factory for `seta_champbwl` (`champbwl.cpp`).
pub const DRIVER_FACTORY_CHAMPBWL: DriverFactory = DriverFactory {
    driver_id: DRIVER_ID_CHAMPBWL,
    family_name: "Seta Champion Bowling / Doraemon (Z80 + X1-001 + X1-010)",
    create: create_champbwl,
};

/// Driver factory for `seta_srmp2` (`srmp2.cpp`).
pub const DRIVER_FACTORY_SRMP2: DriverFactory = DriverFactory {
    driver_id: DRIVER_ID_SRMP2,
    family_name: "Seta Super Real Mahjong P1-P3 / Yuugi (68k/Z80 + X1-001 + AY + MSM5205)",
    create: create_srmp2,
};

/// Driver factory for `seta_st0016` (`simple_st0016.cpp`).
pub const DRIVER_FACTORY_ST0016: DriverFactory = DriverFactory {
    driver_id: DRIVER_ID_ST0016,
    family_name: "Seta ST0016 SoC (Z80 + ST0016 Video + 8-ch PCM)",
    create: create_st0016,
};

/// Driver factory for `seta_classic` (early Seta Z80 boards).
pub const DRIVER_FACTORY_CLASSIC: DriverFactory = DriverFactory {
    driver_id: DRIVER_ID_CLASSIC,
    family_name: "Seta Classic Z80 Boards (Speed Attack, Hana Awase, Royal Mahjong Hai Hai, Alba)",
    create: create_classic,
};

fn create_champbwl(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(ChampbwlDriver::new(rom_set, config)))
}

fn create_srmp2(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(Srmp2Driver::new(rom_set, config)))
}

fn create_st0016(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(St0016Driver::new(rom_set, config)))
}

fn create_classic(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(ClassicDriver::new(rom_set, config)))
}

// ============================================================================
// 1. seta_champbwl (champbwl.cpp)
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ChampbwlVariant {
    Champbwl,
    Doraemon,
}

struct ChampbwlHw {
    variant: ChampbwlVariant,
    main_rom: Vec<u8>,
    nvram: [u8; 0x800],
    rom_bank: u8,
    input_select: u8,
    x1001: X1001,
    x1010: X1010Wrap,
    x1_clk: u32,
    x1_acc: u64,
    x1_buf: Vec<i16>,
    tb_x: u8,
    tb_y: u8,
    input_bits: [u8; 4],
    irq_pending: bool,
}

impl ChampbwlHw {
    fn new(rom_set: &LoadedRomSet) -> Self {
        let variant = if rom_set.desc.shortname.starts_with("doraemon") {
            ChampbwlVariant::Doraemon
        } else {
            ChampbwlVariant::Champbwl
        };
        let main_rom = rom_set.region("maincpu").unwrap_or(&[]).to_vec();
        let snd_rom = rom_set.region("x1snd").unwrap_or(&[]);
        let x1_clk = if variant == ChampbwlVariant::Champbwl { 16_000_000 } else { 14_318_181 };
        Self {
            variant,
            main_rom,
            nvram: [0; 0x800],
            rom_bank: 0,
            input_select: 0,
            x1001: X1001::new(X1001Config::default()),
            x1010: X1010Wrap::new(x1_clk, snd_rom),
            x1_clk,
            x1_acc: 0,
            x1_buf: Vec::with_capacity(2048),
            tb_x: 0,
            tb_y: 0,
            input_bits: [0xFF; 4],
            irq_pending: false,
        }
    }

    fn reset_preserve_nvram(&mut self) {
        self.rom_bank = 0;
        self.input_select = 0;
        self.x1001.reset();
        self.x1010.reset();
        self.x1_acc = 0;
        self.x1_buf.clear();
        self.tb_x = 0;
        self.tb_y = 0;
        self.irq_pending = false;
    }

    fn step_audio(&mut self, cpu_cycles: u64, cpu_hz: u64, render_audio: bool) {
        let x1_rate = u64::from(self.x1_clk) / 512;
        self.x1_acc += cpu_cycles * x1_rate;
        while self.x1_acc >= cpu_hz {
            self.x1_acc -= cpu_hz;
            let (l, r) = self.x1010.step_sample();
            if render_audio {
                self.x1_buf.push(l);
                self.x1_buf.push(r);
            }
        }
    }
}

impl Stateful for ChampbwlHw {
    fn state(&mut self, io: &mut StateIo) {
        io.bytes(&mut self.nvram);
        self.rom_bank.state(io);
        self.input_select.state(io);
        self.x1001.state(io);
        self.x1010.state(io);
        self.x1_acc.state(io);
        self.tb_x.state(io);
        self.tb_y.state(io);
        self.irq_pending.state(io);
    }
}

impl BusZ80 for ChampbwlHw {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x3FFF => *self.main_rom.get(addr as usize).unwrap_or(&0xFF),
            0x4000..=0x7FFF => {
                if self.main_rom.is_empty() {
                    0xFF
                } else {
                    let off =
                        (usize::from(self.rom_bank & 0x0F) * 0x4000) + usize::from(addr - 0x4000);
                    self.main_rom[off % self.main_rom.len()]
                }
            }
            0x8000..=0x87FF => self.nvram[(addr - 0x8000) as usize],
            0xA000..=0xAFFF => self.x1001.spritecodelow_r8((addr - 0xA000) as usize),
            0xB000..=0xBFFF => self.x1001.spritecodehigh_r8((addr - 0xB000) as usize),
            0xC000..=0xDFFF => self.x1010.byte_r((addr - 0xC000) as usize),
            0xE000..=0xE2FF => self.x1001.spriteylow_r8((addr - 0xE000) as usize),
            0xF000 => match self.variant {
                ChampbwlVariant::Champbwl => {
                    if (self.input_select & 1) == 0 {
                        self.tb_x
                    } else {
                        self.tb_y
                    }
                }
                ChampbwlVariant::Doraemon => self.input_bits[0],
            },
            0xF002 => match self.variant {
                ChampbwlVariant::Champbwl => self.input_bits[usize::from(self.input_select & 1)],
                ChampbwlVariant::Doraemon => self.input_bits[1],
            },
            0xF004 => {
                self.tb_x = 0;
                self.tb_y = 0;
                0xFF
            }
            0xF006 => self.input_bits[2],
            0xF007 => self.input_bits[3],
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0x8000..=0x87FF => self.nvram[(addr - 0x8000) as usize] = val,
            0xA000..=0xAFFF => self.x1001.spritecodelow_w8((addr - 0xA000) as usize, val),
            0xB000..=0xBFFF => self.x1001.spritecodehigh_w8((addr - 0xB000) as usize, val),
            0xC000..=0xDFFF => self.x1010.byte_w((addr - 0xC000) as usize, val),
            0xE000..=0xE2FF => self.x1001.spriteylow_w8((addr - 0xE000) as usize, val),
            0xE300..=0xE3FF => self.x1001.spritectrl_w8((addr & 3) as usize, val),
            0xE800 => self.x1001.spritebgflag_w8(val),
            0xF000 => {
                self.rom_bank = val & 0x0F;
                self.input_select = (val >> 4) & 1;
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
        self.irq_pending
    }
}

struct ChampbwlDriver {
    rom_set: &'static RomSetDesc,
    config: DriverConfig,
    cpu: CpuZ80,
    hw: ChampbwlHw,
    tiles: TileSet,
    palette: [[u8; 4]; 512],
    trackball: TrackballState,
    coins: CoinImpulse,
    mixer: AudioMixer,
    audio_frac_out: u64,
    indexed_fb: Vec<u16>,
    rgba_fb: Vec<u8>,
}

impl ChampbwlDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Self {
        let hw = ChampbwlHw::new(rom_set);
        let gfx1 = rom_set.region("gfx1").unwrap_or(&[]);
        let tiles = decode_seta_16x16_4bpp_split(gfx1, 32, 0);
        let proms = rom_set.region("proms").unwrap_or(&[]);
        let mut palette = [[0, 0, 0, 255]; 512];
        for (i, slot) in palette.iter_mut().enumerate() {
            let hi = u16::from(*proms.get(i).unwrap_or(&0));
            let lo = u16::from(*proms.get(i + 512).unwrap_or(&0));
            *slot = xrgb555_to_rgba((hi << 8) | lo);
        }
        let (w, h) = match hw.variant {
            ChampbwlVariant::Champbwl => (384usize, 240usize),
            ChampbwlVariant::Doraemon => (320, 224),
        };
        let mut drv = Self {
            rom_set: rom_set.desc,
            config: *config,
            cpu: crate::z80::power_on(),
            hw,
            tiles,
            palette,
            trackball: TrackballState::default(),
            coins: CoinImpulse::default(),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_frac_out: 0,
            indexed_fb: vec![0; 512 * 256],
            rgba_fb: vec![0; w * h * 4],
        };
        drv.reset();
        drv
    }

    fn dims(&self) -> (u32, u32) {
        match self.hw.variant {
            ChampbwlVariant::Champbwl => (384, 240),
            ChampbwlVariant::Doraemon => (320, 224),
        }
    }

    fn render_frame(&mut self) {
        let (w, h) = self.dims();
        let y_off = match self.hw.variant {
            ChampbwlVariant::Champbwl => 8i32,
            ChampbwlVariant::Doraemon => 16,
        };
        self.indexed_fb.fill(0x1F0);
        let clip = ClipRect {
            min_x: 0,
            max_x: (w as i32) - 1,
            min_y: y_off,
            max_y: y_off + (h as i32) - 1,
        };
        self.hw.x1001.draw_sprites(
            &self.tiles,
            &mut self.indexed_fb,
            512,
            256,
            clip.max_y,
            clip,
            0x1000,
            |code, _| code,
        );
        for y in 0..(h as usize) {
            let src = &self.indexed_fb
                [(y + y_off as usize) * 512..(y + y_off as usize) * 512 + w as usize];
            let dst = &mut self.rgba_fb[y * (w as usize) * 4..(y + 1) * (w as usize) * 4];
            resolve_indexed_to_rgba(src, &self.palette, dst);
        }
    }
}

impl ArcadeDriver for ChampbwlDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.rom_set
    }

    fn hardware_summary(&self) -> String {
        match self.hw.variant {
            ChampbwlVariant::Champbwl => "Z80 (4 MHz) | Seta X1-001A | Seta X1-010 (16 MHz)".into(),
            ChampbwlVariant::Doraemon => {
                "Z80 (3.58 MHz) | Seta X1-001A | Seta X1-010 (14.32 MHz)".into()
            }
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.coins.update(
            [
                input.pads[0].has(ArcadePad::COIN),
                input.pads[1].has(ArcadePad::COIN),
                input.service_active || input.pads[0].has(ArcadePad::SERVICE),
                false,
            ],
            5,
        );
        let (dx, dy) = self.trackball.sample_delta(input, 0, 12);
        self.hw.tb_x = self.hw.tb_x.wrapping_add(dx as u8);
        self.hw.tb_y = self.hw.tb_y.wrapping_add(dy as u8);

        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let mut in0 = 0xFFu8;
        if p1.has(ArcadePad::UP) {
            in0 &= !0x01;
        }
        if p1.has(ArcadePad::DOWN) {
            in0 &= !0x02;
        }
        if p1.has(ArcadePad::LEFT) {
            in0 &= !0x04;
        }
        if p1.has(ArcadePad::RIGHT) {
            in0 &= !0x08;
        }
        if p1.has(ArcadePad::BTN1) {
            in0 &= !0x10;
        }
        if p1.has(ArcadePad::BTN2) {
            in0 &= !0x20;
        }
        if p1.has(ArcadePad::START) {
            in0 &= !0x40;
        }
        if self.coins.active(0) {
            in0 &= !0x80;
        }
        let mut in1 = 0xFFu8;
        if p2.has(ArcadePad::START) {
            in1 &= !0x40;
        }
        if self.coins.active(1) {
            in1 &= !0x80;
        }
        self.hw.input_bits = [in0, in1, 0xFF, 0xFF];

        self.hw.x1_buf.clear();
        let cpu_hz: u64 = match self.hw.variant {
            ChampbwlVariant::Champbwl => 4_000_000,
            ChampbwlVariant::Doraemon => 3_579_545,
        };
        let speed = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        let frame_cycles = (cpu_hz * speed) / 6000;
        let slice = frame_cycles / 4;
        for s in 0..4 {
            if s == 3 {
                self.hw.irq_pending = true;
            }
            let target = self.cpu.cycles() + slice;
            while self.cpu.cycles() < target {
                self.cpu.step(&mut self.hw);
            }
            self.hw.step_audio(slice, cpu_hz, render_audio);
            if s == 3 {
                self.hw.irq_pending = false;
            }
        }
        self.hw.x1001.tnzs_eof();

        if render_video {
            self.render_frame();
        }
        self.audio_frac_out += u64::from(DEFAULT_SAMPLE_RATE);
        let out_frames = (self.audio_frac_out / 60) as usize;
        self.audio_frac_out %= 60;
        self.mixer.begin_frame(out_frames);
        if render_audio && !self.hw.x1_buf.is_empty() {
            self.mixer.mix_resampled_stereo(&self.hw.x1_buf, route(1.0, X1_010));
        }
        let _ = self.mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        self.hw.reset_preserve_nvram();
        self.cpu.reset();
        self.trackball = TrackballState::default();
        self.coins = CoinImpulse::default();
        self.mixer.reset();
        self.audio_frac_out = 0;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        let (width, height) = self.dims();
        VideoFrame { width, height, rgba: &self.rgba_fb }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.hw.state(io);
        self.trackball.state(io);
        self.coins.state(io);
        self.mixer.state(io);
        self.audio_frac_out.state(io);
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.hw.nvram)
    }

    fn load_nvram(&mut self, data: &[u8]) {
        let n = data.len().min(self.hw.nvram.len());
        self.hw.nvram[..n].copy_from_slice(&data[..n]);
    }
}

// ============================================================================
// 2. seta_srmp2 (srmp2.cpp)
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Srmp2Variant {
    M68k { is_srmp2: bool },
    Z80 { is_rmgoldyh: bool },
}

struct Srmp2Hw {
    variant: Srmp2Variant,
    main_rom: Vec<u8>,
    adpcm_rom: Vec<u8>,
    work_ram: Vec<u8>,
    rom_bank: u8,
    gfx_bank: u8,
    adpcm_bank: u8,
    adpcm_sptr: u32,
    adpcm_eptr: u32,
    adpcm_data: i16,
    x1001: X1001,
    palette: [[u8; 4]; 512],
    pal_ram: [u16; 512],
    ay: Ym2149,
    ay_addr: u8,
    msm: Msm5205,
    iox: IoxHle,
    system_bits: u8,
    p1_keys: [u8; 4],
    p2_keys: [u8; 4],
    irq_pending: bool,
}

impl Srmp2Hw {
    fn new(rom_set: &LoadedRomSet) -> Self {
        let name = rom_set.desc.shortname;
        let variant = match name {
            "srmp2" => Srmp2Variant::M68k { is_srmp2: true },
            "mjyuugi" | "mjyuugia" | "ponchin" | "ponchina" => {
                Srmp2Variant::M68k { is_srmp2: false }
            }
            "rmgoldyh" => Srmp2Variant::Z80 { is_rmgoldyh: true },
            _ => Srmp2Variant::Z80 { is_rmgoldyh: false },
        };
        let main_rom = rom_set.region("maincpu").unwrap_or(&[]).to_vec();
        let adpcm_rom = rom_set.region("adpcm").unwrap_or(&[]).to_vec();
        let proms = rom_set.region("proms").unwrap_or(&[]);
        let mut palette = [[0, 0, 0, 255]; 512];
        if proms.len() >= 1024 {
            let xor_mask =
                if matches!(variant, Srmp2Variant::M68k { is_srmp2: true }) { 0x0F } else { 0x00 };
            for i in 0..512 {
                let col = (u16::from(proms[i]) << 8) | u16::from(proms[i + 512]);
                palette[i ^ xor_mask] = xrgb555_to_rgba(col);
            }
        }
        let work_size = match variant {
            Srmp2Variant::M68k { .. } => 0x8000,
            Srmp2Variant::Z80 { is_rmgoldyh: true } => 0x1000,
            Srmp2Variant::Z80 { is_rmgoldyh: false } => 0x0800,
        };
        let mut msm = Msm5205::new();
        msm.set_bit_width(BitWidth::Bit4);
        msm.set_s1_s2(false, false);
        msm.set_reset(true);
        Self {
            variant,
            main_rom,
            adpcm_rom,
            work_ram: vec![0; work_size],
            rom_bank: 0,
            gfx_bank: 0,
            adpcm_bank: 0,
            adpcm_sptr: 0,
            adpcm_eptr: 0,
            adpcm_data: -1,
            x1001: X1001::new(X1001Config::default()),
            palette,
            pal_ram: [0; 512],
            ay: Ym2149::ay38910(),
            ay_addr: 0,
            msm,
            iox: IoxHle::new(),
            system_bits: 0xFF,
            p1_keys: [0xFF; 4],
            p2_keys: [0xFF; 4],
            irq_pending: false,
        }
    }

    fn trigger_adpcm(&mut self, code: u8) {
        if self.adpcm_rom.is_empty() {
            return;
        }
        let base = u32::from(self.adpcm_bank) * 0x10000;
        let idx = (base as usize) + (usize::from(code) << 2);
        let s_hi = u32::from(*self.adpcm_rom.get(idx).unwrap_or(&0));
        let e_hi = u32::from(*self.adpcm_rom.get(idx + 1).unwrap_or(&0));
        self.adpcm_sptr = base + (s_hi << 8);
        self.adpcm_eptr = base + (((e_hi << 8).wrapping_sub(1)) & 0xFFFF);
        self.adpcm_data = -1;
        self.msm.set_reset(false);
    }

    fn tick_adpcm_vck(&mut self) {
        if self.adpcm_sptr == 0 || self.adpcm_rom.is_empty() {
            return;
        }
        if self.adpcm_data < 0 {
            let b = *self.adpcm_rom.get(self.adpcm_sptr as usize).unwrap_or(&0);
            if self.adpcm_sptr >= self.adpcm_eptr {
                self.msm.set_reset(true);
                self.adpcm_data = 0;
                self.adpcm_sptr = 0;
            } else {
                self.adpcm_data = i16::from(b);
                self.msm.write_data((b >> 4) & 0x0F);
            }
        } else {
            self.msm.write_data((self.adpcm_data as u8) & 0x0F);
            self.adpcm_sptr = self.adpcm_sptr.wrapping_add(1);
            self.adpcm_data = -1;
        }
    }
}

impl Stateful for Srmp2Hw {
    fn state(&mut self, io: &mut StateIo) {
        io.bytes(&mut self.work_ram);
        self.rom_bank.state(io);
        self.gfx_bank.state(io);
        self.adpcm_bank.state(io);
        self.adpcm_sptr.state(io);
        self.adpcm_eptr.state(io);
        self.adpcm_data.state(io);
        self.x1001.state(io);
        for w in &mut self.pal_ram {
            w.state(io);
        }
        self.ay.state(io);
        self.ay_addr.state(io);
        self.msm.state(io);
        self.iox.state(io);
        self.irq_pending.state(io);
    }
}

impl Bus68k for Srmp2Hw {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let a = addr & 0xFF_FFFF;
        match a {
            0x00_0000..=0x0F_FFFF => *self.main_rom.get(a as usize).unwrap_or(&0xFF),
            0x10_0000..=0x10_7FFF => *self.work_ram.get((a - 0x10_0000) as usize).unwrap_or(&0xFF),
            0x20_0000..=0x20_3FFF => {
                let word = self.x1001.spritecode_r16(((a - 0x20_0000) >> 1) as usize);
                if (a & 1) == 0 { (word >> 8) as u8 } else { word as u8 }
            }
            0x30_0000..=0x30_05FF => self.x1001.spriteylow_r8(((a - 0x30_0000) >> 1) as usize),
            0x30_0600..=0x30_0607 => self.x1001.spritectrl_r8(((a - 0x30_0600) >> 1) as usize),
            0x60_0000..=0x60_03FF => {
                let idx = ((a - 0x60_0000) >> 1) as usize;
                let w = *self.pal_ram.get(idx).unwrap_or(&0);
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0x90_0001 => self.iox.data_r(self.p1_keys, self.p2_keys, [self.system_bits, 0xFF]),
            0x90_0003 => self.iox.status_r(),
            0xB0_0003 => u8::from(self.adpcm_sptr == 0),
            0xC0_0001 => self.ay.read(self.ay_addr),
            0xE0_0001 => self.system_bits,
            _ => 0xFF,
        }
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let a = addr & 0xFF_FFFF;
        match a {
            0x10_0000..=0x10_7FFF => {
                if let Some(slot) = self.work_ram.get_mut((a - 0x10_0000) as usize) {
                    *slot = val;
                }
            }
            0x20_0000..=0x20_3FFF => {
                let off = ((a - 0x20_0000) >> 1) as usize;
                if (a & 1) == 0 {
                    self.x1001.spritecode_w16(off, u16::from(val) << 8, 0xFF00);
                } else {
                    self.x1001.spritecode_w16(off, u16::from(val), 0x00FF);
                }
            }
            0x30_0000..=0x30_05FF => {
                self.x1001.spriteylow_w8(((a - 0x30_0000) >> 1) as usize, val);
            }
            0x30_0600..=0x30_0607 => {
                self.x1001.spritectrl_w8(((a - 0x30_0600) >> 1) as usize, val);
            }
            0x60_0000..=0x60_03FF => {
                let idx = ((a - 0x60_0000) >> 1) as usize;
                if idx < self.pal_ram.len() {
                    if (a & 1) == 0 {
                        self.pal_ram[idx] = (self.pal_ram[idx] & 0x00FF) | (u16::from(val) << 8);
                    } else {
                        self.pal_ram[idx] = (self.pal_ram[idx] & 0xFF00) | u16::from(val);
                    }
                    self.palette[idx] = xrgb555_to_rgba(self.pal_ram[idx]);
                }
            }
            0x80_0001 => {
                self.adpcm_bank = val & 0x0F;
                self.gfx_bank = (val >> 4) & 0x03;
            }
            0x90_0001 => self.iox.command_w(val),
            0x90_0003 => self.iox.data_w(val),
            0xA0_0001 => self.trigger_adpcm(val),
            0xC0_0001 => self.ay_addr = val & 0x0F,
            0xC0_0003 => self.ay.write(self.ay_addr, val),
            0xF0_0000..=0xF0_0001 => self.irq_pending = false,
            _ => {}
        }
    }

    fn read_word(&mut self, addr: u32, at: u64) -> u16 {
        let hi = self.read_byte(addr, at);
        let lo = self.read_byte(addr.wrapping_add(1), at);
        u16::from_be_bytes([hi, lo])
    }

    fn write_word(&mut self, addr: u32, val: u16, at: u64) {
        let [hi, lo] = val.to_be_bytes();
        self.write_byte(addr, hi, at);
        self.write_byte(addr.wrapping_add(1), lo, at);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if self.irq_pending { 1 } else { 0 }
    }
}

impl BusZ80 for Srmp2Hw {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x7FFF => *self.main_rom.get(addr as usize).unwrap_or(&0xFF),
            0x8000..=0x9FFF => {
                if self.main_rom.is_empty() {
                    0xFF
                } else {
                    let off =
                        0x10000 + usize::from(self.rom_bank) * 0x2000 + usize::from(addr - 0x8000);
                    self.main_rom[off % self.main_rom.len()]
                }
            }
            0xA000..=0xAFFF => *self.work_ram.get((addr - 0xA000) as usize).unwrap_or(&0xFF),
            0xB000..=0xB2FF => self.x1001.spriteylow_r8((addr - 0xB000) as usize),
            0xB300..=0xB303 => self.x1001.spritectrl_r8((addr - 0xB300) as usize),
            0xC000..=0xDFFF => self.x1001.spritecodelow_r8((addr - 0xC000) as usize),
            0xE000..=0xFFFF => self.x1001.spritecodehigh_r8((addr - 0xE000) as usize),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0xA000..=0xAFFF => {
                if let Some(slot) = self.work_ram.get_mut((addr - 0xA000) as usize) {
                    *slot = val;
                }
            }
            0xB000..=0xB2FF => self.x1001.spriteylow_w8((addr - 0xB000) as usize, val),
            0xB300..=0xB303 => self.x1001.spritectrl_w8((addr - 0xB300) as usize, val),
            0xC000..=0xDFFF => self.x1001.spritecodelow_w8((addr - 0xC000) as usize, val),
            0xE000..=0xFFFF => self.x1001.spritecodehigh_w8((addr - 0xE000) as usize, val),
            _ => {}
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        match port & 0xFF {
            0x40 => self.system_bits,
            0x80 | 0x81 => 0xFF,
            0xA1 => u8::from(self.adpcm_sptr == 0),
            0xC0 => self.iox.data_r(self.p1_keys, self.p2_keys, [self.system_bits, 0xFF]),
            0xC1 => self.iox.status_r(),
            0xE2 => self.ay.read(self.ay_addr),
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, val: u8, _at: u64) -> u32 {
        match port & 0xFF {
            0x20 => self.irq_pending = false,
            0x40 => self.gfx_bank = (val >> 4) & 0x07,
            0x60 => {
                self.rom_bank = if matches!(self.variant, Srmp2Variant::Z80 { is_rmgoldyh: true }) {
                    val & 0x3F
                } else {
                    val & 0x0F
                };
            }
            0xA0 => self.trigger_adpcm(val),
            0xC0 => self.iox.command_w(val),
            0xC1 => self.iox.data_w(val),
            0xE0 => self.ay_addr = val & 0x0F,
            0xE1 => self.ay.write(self.ay_addr, val),
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.irq_pending
    }
}

struct Srmp2Driver {
    rom_set: &'static RomSetDesc,
    config: DriverConfig,
    cpu_68k: Cpu68k,
    cpu_z80: CpuZ80,
    hw: Srmp2Hw,
    tiles: TileSet,
    coins: CoinImpulse,
    mixer: AudioMixer,
    ay_buf: Vec<i16>,
    msm_buf: Vec<i16>,
    audio_frac_out: u64,
    indexed_fb: Vec<u16>,
    rgba_fb: Vec<u8>,
}

impl Srmp2Driver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Self {
        let hw = Srmp2Hw::new(rom_set);
        let gfx1 = rom_set.region("gfx1").unwrap_or(&[]);
        let tiles = decode_seta_16x16_4bpp_split(gfx1, 32, 0);
        let (w, h) = match hw.variant {
            Srmp2Variant::M68k { is_srmp2: true } => (448usize, 224usize),
            Srmp2Variant::M68k { is_srmp2: false } => (384, 240),
            Srmp2Variant::Z80 { .. } => (384, 224),
        };
        let mut drv = Self {
            rom_set: rom_set.desc,
            config: *config,
            cpu_68k: Cpu68k::new(),
            cpu_z80: crate::z80::power_on(),
            hw,
            tiles,
            coins: CoinImpulse::default(),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            ay_buf: Vec::with_capacity(1024),
            msm_buf: Vec::with_capacity(256),
            audio_frac_out: 0,
            indexed_fb: vec![0; 512 * 256],
            rgba_fb: vec![0; w * h * 4],
        };
        drv.reset();
        drv
    }

    fn dims(&self) -> (u32, u32) {
        match self.hw.variant {
            Srmp2Variant::M68k { is_srmp2: true } => (448, 224),
            Srmp2Variant::M68k { is_srmp2: false } => (384, 240),
            Srmp2Variant::Z80 { .. } => (384, 224),
        }
    }

    fn render_frame(&mut self) {
        let (w, h) = self.dims();
        let x0 = 16i32;
        let y0 = 8i32;
        self.indexed_fb.fill(0x1F0);
        let clip = ClipRect {
            min_x: x0,
            max_x: x0 + (w as i32) - 1,
            min_y: y0,
            max_y: y0 + (h as i32) - 1,
        };
        let bank_base = usize::from(self.hw.gfx_bank) << 11;
        self.hw.x1001.draw_sprites(
            &self.tiles,
            &mut self.indexed_fb,
            512,
            256,
            clip.max_y,
            clip,
            0x1000,
            |code, _| code | bank_base,
        );
        for y in 0..(h as usize) {
            let src = &self.indexed_fb[(y + y0 as usize) * 512 + x0 as usize
                ..(y + y0 as usize) * 512 + x0 as usize + w as usize];
            let dst = &mut self.rgba_fb[y * (w as usize) * 4..(y + 1) * (w as usize) * 4];
            resolve_indexed_to_rgba(src, &self.hw.palette, dst);
        }
    }
}

impl ArcadeDriver for Srmp2Driver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.rom_set
    }

    fn hardware_summary(&self) -> String {
        match self.hw.variant {
            Srmp2Variant::M68k { .. } => {
                "M68000 (8 MHz) | Seta X1-001A | AY-3-8910 + MSM5205".into()
            }
            Srmp2Variant::Z80 { .. } => "Z80 (3.5 MHz) | Seta X1-001A | AY-3-8910 + MSM5205".into(),
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.coins.update(
            [
                input.pads[0].has(ArcadePad::COIN),
                input.pads[1].has(ArcadePad::COIN),
                input.service_active || input.pads[0].has(ArcadePad::SERVICE),
                false,
            ],
            5,
        );
        let p1 = input.pads[0];
        let mut sys = 0xFFu8;
        if self.coins.active(0) {
            sys &= !0x01;
        }
        if p1.has(ArcadePad::START) {
            sys &= !0x04;
        }
        self.hw.system_bits = sys;
        let mut r0 = 0xFFu8;
        if p1.has(ArcadePad::BTN1) {
            r0 &= !0x01;
        }
        if p1.has(ArcadePad::BTN2) {
            r0 &= !0x02;
        }
        if p1.has(ArcadePad::START) {
            r0 &= !0x04;
        }
        self.hw.p1_keys = [r0, 0xFF, 0xFF, 0xFF];

        let speed = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        match self.hw.variant {
            Srmp2Variant::M68k { .. } => {
                let frame_cycles = (8_000_000u64 * speed) / 6000;
                let slice = frame_cycles / 4;
                for s in 0..4 {
                    if s == 3 {
                        self.hw.irq_pending = true;
                    }
                    let target = self.cpu_68k.cycles() + slice;
                    while self.cpu_68k.cycles() < target {
                        self.cpu_68k.step(&mut self.hw);
                    }
                    if s == 3 {
                        self.hw.irq_pending = false;
                    }
                }
            }
            Srmp2Variant::Z80 { .. } => {
                let frame_cycles = (3_500_000u64 * speed) / 6000;
                let slice = frame_cycles / 4;
                for s in 0..4 {
                    if s == 3 {
                        self.hw.irq_pending = true;
                    }
                    let target = self.cpu_z80.cycles() + slice;
                    while self.cpu_z80.cycles() < target {
                        self.cpu_z80.step(&mut self.hw);
                    }
                    if s == 3 {
                        self.hw.irq_pending = false;
                    }
                }
            }
        }
        self.hw.x1001.setac_eof();

        self.ay_buf.clear();
        self.msm_buf.clear();
        for _ in 0..520 {
            self.hw.ay.clock_many(32);
            if render_audio {
                let s = (self.hw.ay.output() * 14_000.0).clamp(-32768.0, 32767.0) as i16;
                self.ay_buf.push(s);
            }
        }
        for _ in 0..160 {
            self.hw.msm.step_clocks(40);
            if self.hw.msm.take_vck_edge() {
                self.hw.tick_adpcm_vck();
            }
            if render_audio {
                self.msm_buf.push(self.hw.msm.output());
            }
        }

        if render_video {
            self.render_frame();
        }
        self.audio_frac_out += u64::from(DEFAULT_SAMPLE_RATE);
        let out_frames = (self.audio_frac_out / 60) as usize;
        self.audio_frac_out %= 60;
        self.mixer.begin_frame(out_frames);
        if render_audio {
            self.mixer.mix_resampled_mono(&self.ay_buf, route(0.30, ssg(14_000.0)));
            self.mixer.mix_resampled_mono(&self.msm_buf, route(0.45, MSM5205));
        }
        let _ = self.mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        self.hw.rom_bank = 0;
        self.hw.gfx_bank = 0;
        self.hw.adpcm_bank = 0;
        self.hw.adpcm_sptr = 0;
        self.hw.adpcm_eptr = 0;
        self.hw.adpcm_data = -1;
        self.hw.x1001.reset();
        self.hw.ay = Ym2149::ay38910();
        self.hw.ay_addr = 0;
        self.hw.msm.reset();
        self.hw.msm.set_reset(true);
        self.hw.iox.reset();
        self.hw.irq_pending = false;
        self.coins = CoinImpulse::default();
        self.mixer.reset();
        self.audio_frac_out = 0;
        match self.hw.variant {
            Srmp2Variant::M68k { .. } => self.cpu_68k.reset(&mut self.hw),
            Srmp2Variant::Z80 { .. } => self.cpu_z80.reset(),
        }
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        let (width, height) = self.dims();
        VideoFrame { width, height, rgba: &self.rgba_fb }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        self.cpu_68k.state(io);
        self.cpu_z80.state(io);
        self.hw.state(io);
        self.coins.state(io);
        self.mixer.state(io);
        self.audio_frac_out.state(io);
    }
}

// ============================================================================
// 3. seta_st0016 (simple_st0016.cpp / st0016.cpp / sound/st0016.cpp)
// ============================================================================

#[derive(Clone, Default)]
struct St0016Voice {
    regs: [u8; 0x20],
    start: u32,
    end: u32,
    lpstart: u32,
    lpend: u32,
    freq: u32,
    vol_l: i16,
    vol_r: i16,
    flags: u8,
    pos: u32,
    frac: u32,
    lponce: bool,
}

impl St0016Voice {
    fn reg_w(&mut self, offset: usize, data: u8) {
        let off = offset & 0x1F;
        self.regs[off] = data;
        match off {
            0x00..=0x02 => {
                self.start = u32::from(self.regs[0])
                    | (u32::from(self.regs[1]) << 8)
                    | (u32::from(self.regs[2]) << 16);
            }
            0x04..=0x06 => {
                self.lpstart = u32::from(self.regs[4])
                    | (u32::from(self.regs[5]) << 8)
                    | (u32::from(self.regs[6]) << 16);
            }
            0x08..=0x0A => {
                self.lpend = u32::from(self.regs[8])
                    | (u32::from(self.regs[9]) << 8)
                    | (u32::from(self.regs[10]) << 16);
            }
            0x0C..=0x0E => {
                self.end = u32::from(self.regs[12])
                    | (u32::from(self.regs[13]) << 8)
                    | (u32::from(self.regs[14]) << 16);
            }
            0x10 | 0x11 => {
                self.freq = u32::from(self.regs[0x10]) | (u32::from(self.regs[0x11]) << 8);
            }
            0x14 => self.vol_l = i16::from(data as i8),
            0x15 => self.vol_r = i16::from(data as i8),
            0x16 => {
                if data != self.flags && data != 0 {
                    self.pos = self.start;
                    self.frac = 0;
                    self.lponce = false;
                }
                self.flags = data;
            }
            _ => {}
        }
    }

    fn tick(&mut self, charram: &[u8]) -> (i32, i32) {
        if (self.flags & 0x06) == 0 {
            return (0, 0);
        }
        let sample = i32::from(charram[(self.pos as usize) & 0x1F_FFFF] as i8) << 8;
        self.frac += self.freq;
        self.pos = self.pos.wrapping_add(self.frac >> 16);
        self.frac &= 0xFFFF;
        if self.lponce {
            if self.pos >= self.lpend {
                self.pos = self.lpstart;
            }
        } else if self.pos >= self.end {
            if (self.flags & 1) != 0 {
                self.pos = self.lpstart;
                self.lponce = true;
            } else {
                self.flags = 0;
                self.pos = 0;
                self.frac = 0;
            }
        }
        ((sample * i32::from(self.vol_l)) >> 8, (sample * i32::from(self.vol_r)) >> 8)
    }
}

impl Stateful for St0016Voice {
    fn state(&mut self, io: &mut StateIo) {
        io.bytes(&mut self.regs);
        self.start.state(io);
        self.end.state(io);
        self.lpstart.state(io);
        self.lpend.state(io);
        self.freq.state(io);
        self.vol_l.state(io);
        self.vol_r.state(io);
        self.flags.state(io);
        self.pos.state(io);
        self.frac.state(io);
        self.lponce.state(io);
    }
}

const ST0016_UNUSED_PEN: u16 = 0x400;

struct St0016Hw {
    main_rom: Vec<u8>,
    spriteram: Vec<u8>,
    charram: Vec<u8>,
    paletteram: [u8; 0x800],
    palette: [[u8; 4]; 0x401],
    ext_ram: [u8; 0x1880],
    vregs: [u8; 0xC0],
    spr_bank: [u8; 2],
    pal_bank: u8,
    char_bank: u16,
    rom_bank: u8,
    mux_port: u8,
    is_mayjinsn: bool,
    latches: [u8; 4],
    voices: [St0016Voice; 8],
    p1_bits: u8,
    p2_bits: u8,
    sys_bits: u8,
    rng: u32,
    irq_pending: bool,
}

impl St0016Hw {
    fn new(rom_set: &LoadedRomSet) -> Self {
        let is_mayjinsn = matches!(rom_set.desc.shortname, "mayjinsn" | "mayjisn2");
        Self {
            main_rom: rom_set.region("maincpu").unwrap_or(&[]).to_vec(),
            spriteram: vec![0; 0x10000],
            charram: vec![0; 0x20_0000],
            paletteram: [0; 0x800],
            palette: [[0, 0, 0, 255]; 0x401],
            ext_ram: [0; 0x1880],
            vregs: [0; 0xC0],
            spr_bank: [0; 2],
            pal_bank: 0,
            char_bank: 0,
            rom_bank: 0,
            mux_port: 0,
            is_mayjinsn,
            latches: [0; 4],
            voices: std::array::from_fn(|_| St0016Voice::default()),
            p1_bits: 0xFF,
            p2_bits: 0xFF,
            sys_bits: 0xFF,
            rng: 0x1234_5678,
            irq_pending: false,
        }
    }

    fn write_palette(&mut self, offset: usize, data: u8) {
        let idx = usize::from(self.pal_bank & 3) * 0x200 + (offset & 0x1FF);
        self.paletteram[idx] = data;
        let color = idx >> 1;
        let val = u16::from(self.paletteram[idx & !1]) | (u16::from(self.paletteram[idx | 1]) << 8);
        let rgba = xbgr555_to_rgba(val);
        if color < 0x400 {
            self.palette[color] = rgba;
            if color == 0 {
                self.palette[ST0016_UNUSED_PEN as usize] = rgba;
            }
        }
    }

    fn run_dma(&mut self) {
        let mut src = (u32::from(self.vregs[0xA0])
            | (u32::from(self.vregs[0xA1]) << 8)
            | (u32::from(self.vregs[0xA2]) << 16))
            << 1;
        let mut dst = (u32::from(self.vregs[0xA3])
            | (u32::from(self.vregs[0xA4]) << 8)
            | (u32::from(self.vregs[0xA5]) << 16))
            << 1;
        let mut len = ((u32::from(self.vregs[0xA6])
            | (u32::from(self.vregs[0xA7]) << 8)
            | (u32::from(self.vregs[0xA8] & 0x1F) << 16))
            + 1)
            << 1;
        let srclen = self.main_rom.len().min(0x40_0000) as u32;
        while len > 0 && src < srclen && (dst as usize) < self.charram.len() {
            self.charram[dst as usize] = self.main_rom[src as usize];
            src += 1;
            dst += 1;
            len -= 1;
        }
    }

    #[inline]
    fn char_pixel(&self, tileno: usize, x: usize, y: usize) -> u8 {
        let base = (tileno & 0xFFFF) * 32 + y * 4 + (x >> 1);
        let b = self.charram[base & 0x1F_FFFF];
        if (x & 1) == 0 { b & 0x0F } else { b >> 4 }
    }
}

impl Stateful for St0016Hw {
    fn state(&mut self, io: &mut StateIo) {
        io.bytes(&mut self.spriteram);
        io.bytes(&mut self.charram);
        io.bytes(&mut self.paletteram);
        if io.loading() {
            for c in 0..0x400 {
                let val = u16::from(self.paletteram[c * 2])
                    | (u16::from(self.paletteram[c * 2 + 1]) << 8);
                self.palette[c] = xbgr555_to_rgba(val);
            }
            self.palette[ST0016_UNUSED_PEN as usize] = self.palette[0];
        }
        io.bytes(&mut self.ext_ram);
        io.bytes(&mut self.vregs);
        io.bytes(&mut self.spr_bank);
        self.pal_bank.state(io);
        self.char_bank.state(io);
        self.rom_bank.state(io);
        self.mux_port.state(io);
        io.bytes(&mut self.latches);
        self.rng.state(io);
        for v in &mut self.voices {
            v.state(io);
        }
    }
}

impl BusZ80 for St0016Hw {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x7FFF => *self.main_rom.get(addr as usize).unwrap_or(&0xFF),
            0x8000..=0xBFFF => {
                let off = (usize::from(self.rom_bank) << 14) | usize::from(addr & 0x3FFF);
                *self.main_rom.get(off).unwrap_or(&0xFF)
            }
            0xC000..=0xCFFF => {
                self.spriteram
                    [usize::from(self.spr_bank[0] & 0x0F) * 0x1000 + usize::from(addr & 0x0FFF)]
            }
            0xD000..=0xDFFF => {
                self.spriteram
                    [usize::from(self.spr_bank[1] & 0x0F) * 0x1000 + usize::from(addr & 0x0FFF)]
            }
            0xE000..=0xE87F => self.ext_ram[(addr - 0xE000) as usize],
            0xE900..=0xE9FF => {
                let off = (addr - 0xE900) as usize;
                self.voices[off >> 5].regs[off & 0x1F]
            }
            0xEA00..=0xEBFF => {
                self.paletteram[usize::from(self.pal_bank & 3) * 0x200 + usize::from(addr - 0xEA00)]
            }
            0xEC00..=0xEC1F => {
                let idx = usize::from(self.char_bank) * 0x20 + usize::from(addr - 0xEC00);
                self.charram[idx & 0x1F_FFFF]
            }
            0xF000..=0xFFFF => self.ext_ram[0x880 + usize::from(addr - 0xF000)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0xC000..=0xCFFF => {
                let off =
                    usize::from(self.spr_bank[0] & 0x0F) * 0x1000 + usize::from(addr & 0x0FFF);
                self.spriteram[off] = val;
            }
            0xD000..=0xDFFF => {
                let off =
                    usize::from(self.spr_bank[1] & 0x0F) * 0x1000 + usize::from(addr & 0x0FFF);
                self.spriteram[off] = val;
            }
            0xE000..=0xE87F => self.ext_ram[(addr - 0xE000) as usize] = val,
            0xE900..=0xE9FF => {
                let off = (addr - 0xE900) as usize;
                self.voices[off >> 5].reg_w(off & 0x1F, val);
            }
            0xEA00..=0xEBFF => self.write_palette(usize::from(addr - 0xEA00), val),
            0xEC00..=0xEC1F => {
                let idx = usize::from(self.char_bank) * 0x20 + usize::from(addr - 0xEC00);
                self.charram[idx & 0x1F_FFFF] = val;
            }
            0xF000..=0xFFFF => self.ext_ram[0x880 + usize::from(addr - 0xF000)] = val,
            _ => {}
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        let p = (port & 0xFF) as usize;
        match p {
            0x00 | 0x01 => {
                self.rng = self.rng.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                (self.rng >> 16) as u8
            }
            0x02..=0xBF => self.vregs[p],
            0xC0..=0xC3 if self.is_mayjinsn => {
                let idx = p - 0xC0;
                if idx == 0 {
                    self.latches[2] &= !1;
                }
                self.latches[idx]
            }
            0xC0 => self.p1_bits,
            0xC1 | 0xC3 => self.p2_bits,
            0xC2 => (self.sys_bits & 0x0F) | 0xF0,
            0xD0 if self.is_mayjinsn => self.p1_bits,
            0xD1 | 0xD3 if self.is_mayjinsn => self.p2_bits,
            0xD2 if self.is_mayjinsn => (self.sys_bits & 0x0F) | 0xF0,
            0xF0 => 0x00,
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, val: u8, _at: u64) -> u32 {
        let p = (port & 0xFF) as usize;
        match p {
            0x00..=0xBF => {
                self.vregs[p] = val;
                if p == 0xA8 && (val & 0x20) != 0 {
                    self.run_dma();
                }
            }
            0xC0..=0xC3 if self.is_mayjinsn => {
                let idx = p - 0xC0;
                if idx == 0 {
                    self.latches[2] |= 2;
                }
                self.latches[idx] = val;
            }
            0xC0 => self.mux_port = val,
            0xD0 if self.is_mayjinsn => self.mux_port = val,
            0xE1 => self.rom_bank = val,
            0xE2 => {
                self.spr_bank[0] = val & 0x0F;
                self.spr_bank[1] = (val >> 4) & 0x0F;
            }
            0xE3 => self.char_bank = (self.char_bank & 0xFF00) | u16::from(val),
            0xE4 => self.char_bank = (self.char_bank & 0x00FF) | (u16::from(val) << 8),
            0xE5 => self.pal_bank = val & 0x03,
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.irq_pending
    }
}

struct St0016Driver {
    rom_set: &'static RomSetDesc,
    config: DriverConfig,
    cpu: CpuZ80,
    hw: St0016Hw,
    spr_dx: i32,
    spr_dy: i32,
    vis_x0: i32,
    vis_w: u32,
    vis_h: u32,
    coins: CoinImpulse,
    mixer: AudioMixer,
    snd_buf: Vec<i16>,
    audio_frac_out: u64,
    indexed_fb: Vec<u16>,
    rgba_fb: Vec<u8>,
}

impl St0016Driver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Self {
        let (vis_x0, vis_w, vis_h, spr_dx, spr_dy) = match rom_set.desc.shortname {
            "nratechu" => (8, 320, 240, 0, 8),
            "crownpkr" | "premline" => (8, 328, 232, 4, 4),
            "dcrown" | "dcrowna" => (8, 328, 240, 4, 0),
            "mayjinsn" | "mayjisn2" => (0, 256, 224, 0, 0),
            _ => (0, 320, 240, 0, 0),
        };
        let mut drv = Self {
            rom_set: rom_set.desc,
            config: *config,
            cpu: crate::z80::power_on(),
            hw: St0016Hw::new(rom_set),
            spr_dx,
            spr_dy,
            vis_x0,
            vis_w,
            vis_h,
            coins: CoinImpulse::default(),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            snd_buf: Vec::with_capacity(2084),
            audio_frac_out: 0,
            indexed_fb: vec![ST0016_UNUSED_PEN; (vis_w * vis_h) as usize],
            rgba_fb: vec![0; (vis_w * vis_h * 4) as usize],
        };
        drv.reset();
        drv
    }

    fn draw_bgmap(&mut self, priority: bool) {
        let w = self.vis_w as i32;
        let h = self.vis_h as i32;
        let x0 = self.vis_x0;
        for j in (0..0x40).step_by(8) {
            let bank = self.hw.vregs[j + 1];
            let pri_hi = self.hw.vregs[j + 3] == 0xFF;
            if bank == 0 || pri_hi != priority {
                continue;
            }
            let merge_8bpp = self.hw.vregs[j + 7] == 0x12;
            let mut i = usize::from(bank) * 0x1000;
            for tx in 0..64 {
                for ty in 0..32 {
                    if i + 3 >= self.hw.spriteram.len() {
                        break;
                    }
                    let code = usize::from(self.hw.spriteram[i])
                        | (usize::from(self.hw.spriteram[i + 1]) << 8);
                    let color = u16::from(self.hw.spriteram[i + 2] & 0x3F);
                    let flipx = (self.hw.spriteram[i + 3] & 0x80) != 0;
                    let flipy = (self.hw.spriteram[i + 3] & 0x40) != 0;
                    i += 4;
                    let base_x = tx * 8 + self.spr_dx;
                    let base_y = ty * 8 + self.spr_dy;
                    for yl in 0..8i32 {
                        let py = if flipy { base_y + 7 - yl } else { base_y + yl };
                        if py < 0 || py >= h {
                            continue;
                        }
                        let row = (py as usize) * (w as usize);
                        for xl in 0..8i32 {
                            let mut px = if flipx { base_x + 7 - xl } else { base_x + xl };
                            if px >= x0 + w {
                                px -= 512;
                            }
                            let sx = px - x0;
                            if sx < 0 || sx >= w {
                                continue;
                            }
                            let pix = u16::from(self.hw.char_pixel(code, xl as usize, yl as usize));
                            let dst = &mut self.indexed_fb[row + sx as usize];
                            if priority {
                                if pix != 0 {
                                    *dst = pix + (color << 4);
                                }
                            } else if merge_8bpp {
                                *dst = (*dst | (pix << 4)) & 0x3FF;
                            } else if pix != 0 || *dst == ST0016_UNUSED_PEN {
                                *dst = pix + (color << 4);
                            }
                        }
                    }
                }
            }
        }
    }

    fn draw_sprites(&mut self) {
        let w = self.vis_w as i32;
        let h = self.vis_h as i32;
        let x0 = self.vis_x0;
        let mut i = 0usize;
        while i + 7 < self.hw.spriteram.len() {
            if (self.hw.spriteram[i + 3] & 0x80) != 0 {
                break;
            }
            let mut x = i32::from(self.hw.spriteram[i + 4])
                | (i32::from(self.hw.spriteram[i + 5] & 3) << 8);
            let mut y = i32::from(self.hw.spriteram[i + 6])
                | (i32::from(self.hw.spriteram[i + 7] & 3) << 8);
            let use_sizes = (self.hw.spriteram[i + 1] & 0x10) != 0;
            let globalw = (self.hw.spriteram[i + 5] >> 2) & 3;
            let globalh = (self.hw.spriteram[i + 7] >> 2) & 3;
            let sidx = (((self.hw.spriteram[i + 1] & 0x0F) >> 1) as usize) << 2;
            let mut scrollx = (i32::from(self.hw.vregs[0x40 + sidx])
                | (i32::from(self.hw.vregs[0x41 + sidx]) << 8))
                & 0x3FF;
            let mut scrolly = (i32::from(self.hw.vregs[0x42 + sidx])
                | (i32::from(self.hw.vregs[0x43 + sidx]) << 8))
                & 0x3FF;
            if (x & 0x200) != 0 {
                x -= 0x400;
            }
            if (y & 0x200) != 0 {
                y -= 0x400;
            }
            if (scrollx & 0x200) != 0 {
                scrollx -= 0x400;
            }
            if (scrolly & 0x200) != 0 {
                scrolly -= 0x400;
            }
            x += scrollx;
            y += scrolly;

            let mut offset = (usize::from(self.hw.spriteram[i + 2])
                | (usize::from(self.hw.spriteram[i + 3]) << 8))
                << 3;
            let length = usize::from(self.hw.spriteram[i])
                + 1
                + (usize::from(self.hw.spriteram[i + 1] & 1) << 8);
            i += 8;

            if offset >= self.hw.spriteram.len() {
                continue;
            }
            for _ in 0..length {
                if offset + 7 >= self.hw.spriteram.len() {
                    break;
                }
                let code = usize::from(self.hw.spriteram[offset])
                    | (usize::from(self.hw.spriteram[offset + 1]) << 8);
                let sx = x
                    + i32::from(self.hw.spriteram[offset + 4])
                    + (i32::from(self.hw.spriteram[offset + 5] & 1) << 8);
                let sy = y
                    + i32::from(self.hw.spriteram[offset + 6])
                    + (i32::from(self.hw.spriteram[offset + 7] & 1) << 8);
                let color = u16::from(self.hw.spriteram[offset + 2] & 0x3F);
                let (lx, ly) = if use_sizes {
                    (
                        (self.hw.spriteram[offset + 5] >> 2) & 3,
                        (self.hw.spriteram[offset + 7] >> 2) & 3,
                    )
                } else {
                    (globalw, globalh)
                };
                let flipx = (self.hw.spriteram[offset + 3] & 0x80) != 0;
                let flipy = (self.hw.spriteram[offset + 3] & 0x40) != 0;
                let merge_8bpp = (self.hw.spriteram[offset + 5] & 0x40) != 0;
                offset += 8;

                let nx = 1i32 << lx;
                let ny = 1i32 << ly;
                let mut i0 = 0usize;
                for xi in 0..nx {
                    let tx = if flipx { nx - 1 - xi } else { xi };
                    let xpos = sx + tx * 8 + self.spr_dx;
                    for yi in 0..ny {
                        let ty = if flipy { ny - 1 - yi } else { yi };
                        let ypos = sy + ty * 8 + self.spr_dy;
                        let tileno = (code + i0) & 0xFFFF;
                        i0 += 1;
                        for yl in 0..8i32 {
                            let py = if flipy { ypos + 7 - yl } else { ypos + yl };
                            if py < 0 || py >= h {
                                continue;
                            }
                            let row = (py as usize) * (w as usize);
                            for xl in 0..8i32 {
                                let mut px = if flipx { xpos + 7 - xl } else { xpos + xl };
                                if px >= x0 + w {
                                    px -= 512;
                                }
                                let dx = px - x0;
                                if dx < 0 || dx >= w {
                                    continue;
                                }
                                let pix =
                                    u16::from(self.hw.char_pixel(tileno, xl as usize, yl as usize));
                                let dst = &mut self.indexed_fb[row + dx as usize];
                                if merge_8bpp {
                                    *dst = (*dst | (pix << 4)) & 0x3FF;
                                } else if pix != 0 || *dst == ST0016_UNUSED_PEN {
                                    *dst = pix + (color << 4);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

impl ArcadeDriver for St0016Driver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.rom_set
    }

    fn hardware_summary(&self) -> String {
        "Seta ST0016 SoC (Z80 8 MHz | ST0016 Video | 8-ch 8-bit PCM)".into()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.coins.update(
            [
                input.pads[0].has(ArcadePad::COIN),
                input.pads[1].has(ArcadePad::COIN),
                input.service_active || input.pads[0].has(ArcadePad::SERVICE),
                false,
            ],
            5,
        );
        let encode_pad = |pad: ArcadePad| -> u8 {
            let mut b = 0xFFu8;
            if pad.has(ArcadePad::UP) {
                b &= !0x01;
            }
            if pad.has(ArcadePad::DOWN) {
                b &= !0x02;
            }
            if pad.has(ArcadePad::LEFT) {
                b &= !0x04;
            }
            if pad.has(ArcadePad::RIGHT) {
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
            if pad.has(ArcadePad::START) {
                b &= !0x80;
            }
            b
        };
        self.hw.p1_bits = encode_pad(input.pads[0]);
        self.hw.p2_bits = encode_pad(input.pads[1]);
        let mut sys = 0xFFu8;
        if self.coins.active(0) {
            sys &= !0x01;
        }
        if self.coins.active(1) {
            sys &= !0x02;
        }
        if self.coins.active(2) {
            sys &= !0x04;
        }
        self.hw.sys_bits = sys;

        let speed = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        let frame_cycles = (8_000_000u64 * speed) / 6000;
        let slice = frame_cycles / 4;
        for s in 0..4 {
            if s == 3 {
                self.hw.irq_pending = true;
            }
            let target = self.cpu.cycles() + slice;
            while self.cpu.cycles() < target {
                self.cpu.step(&mut self.hw);
            }
            if s == 3 {
                self.hw.irq_pending = false;
            }
        }

        self.snd_buf.clear();
        for _ in 0..1042 {
            let mut l = 0i32;
            let mut r = 0i32;
            for v in &mut self.hw.voices {
                let (vl, vr) = v.tick(&self.hw.charram);
                l += vl;
                r += vr;
            }
            if render_audio {
                self.snd_buf.push((l >> 3).clamp(-32768, 32767) as i16);
                self.snd_buf.push((r >> 3).clamp(-32768, 32767) as i16);
            }
        }

        if render_video {
            self.indexed_fb.fill(ST0016_UNUSED_PEN);
            self.draw_bgmap(false);
            self.draw_sprites();
            self.draw_bgmap(true);
            resolve_indexed_to_rgba(&self.indexed_fb, &self.hw.palette, &mut self.rgba_fb);
        }

        self.audio_frac_out += u64::from(DEFAULT_SAMPLE_RATE);
        let out_frames = (self.audio_frac_out / 60) as usize;
        self.audio_frac_out %= 60;
        self.mixer.begin_frame(out_frames);
        if render_audio && !self.snd_buf.is_empty() {
            self.mixer.mix_resampled_stereo(&self.snd_buf, 180);
        }
        let _ = self.mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.hw.spriteram.fill(0);
        self.hw.charram.fill(0);
        self.hw.paletteram.fill(0);
        self.hw.palette.fill([0, 0, 0, 255]);
        self.hw.ext_ram.fill(0);
        self.hw.vregs.fill(0);
        self.hw.spr_bank = [0; 2];
        self.hw.pal_bank = 0;
        self.hw.char_bank = 0;
        self.hw.rom_bank = 0;
        self.hw.mux_port = 0;
        self.hw.latches = [0; 4];
        self.hw.voices = std::array::from_fn(|_| St0016Voice::default());
        self.coins = CoinImpulse::default();
        self.mixer.reset();
        self.audio_frac_out = 0;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.vis_w, height: self.vis_h, rgba: &self.rgba_fb }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.hw.state(io);
        self.coins.state(io);
        self.mixer.state(io);
        self.audio_frac_out.state(io);
    }
}

// ============================================================================
// 4. seta_classic (speedatk, hanaawas, hanadojo, albazc, albazg, rmhaihai, vsmjtria)
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ClassicKind {
    Speedatk,
    Hanaawas,
    Hanadojo,
    Albazc,
    Albazg,
    Rmhaihai,
    Vsmjtria,
}

fn decode_classic_8x8(rom: &[u8], bpp: usize) -> TileSet {
    if rom.is_empty() {
        return TileSet::empty(8, 8, 1 << bpp, 16);
    }
    let x_off = [0, 1, 2, 3, 4, 5, 6, 7];
    let y_off = [0, 8, 16, 24, 32, 40, 48, 56];
    match bpp {
        4 => {
            let pb = rom.len() / 4;
            if pb < 8 {
                return TileSet::empty(8, 8, 16, 16);
            }
            let p_off = [0, pb * 8, pb * 16, pb * 24];
            decode_tiles_bitplanes(rom, 8, 8, &p_off, &x_off, &y_off, 64, pb / 8, 16, 16)
        }
        3 => {
            let pb = rom.len() / 3;
            if pb < 8 {
                return TileSet::empty(8, 8, 8, 16);
            }
            let p_off = [0, pb * 8, pb * 16];
            decode_tiles_bitplanes(rom, 8, 8, &p_off, &x_off, &y_off, 64, pb / 8, 8, 16)
        }
        _ => decode_tiles_bitplanes(rom, 8, 8, &[0], &x_off, &y_off, 64, rom.len() / 8, 2, 16),
    }
}

fn decode_prom_rgb332(prom: &[u8]) -> [[u8; 4]; 512] {
    let mut pal = [[0, 0, 0, 255]; 512];
    for (i, &b) in prom.iter().take(512).enumerate() {
        let r = ((u16::from(b & 0x07) * 255) / 7) as u8;
        let g = ((u16::from((b >> 3) & 0x07) * 255) / 7) as u8;
        let bl = ((u16::from((b >> 6) & 0x03) * 255) / 3) as u8;
        pal[i] = [r, g, bl, 255];
    }
    pal
}

struct ClassicHw {
    kind: ClassicKind,
    is_themj: bool,
    main_rom: Vec<u8>,
    adpcm_rom: Vec<u8>,
    work_ram: [u8; 0x2000],
    videoram: [u8; 0x800],
    colorram: [u8; 0x800],
    pal_ram: [u8; 0x100],
    palette: [[u8; 4]; 512],
    x1001: X1001,
    ay: Ym2149,
    ay_addr: u8,
    msm: Msm5205,
    iox: [IoxHle; 2],
    rom_bank: [u8; 2],
    gfx_bank: u8,
    key_mux: u8,
    p1_bits: u8,
    irq_pending: bool,
}

impl ClassicHw {
    fn new(rom_set: &LoadedRomSet) -> Self {
        let name = rom_set.desc.shortname;
        let kind = match name {
            "speedatk" | "daifugo" | "hanaren" | "harashi" | "hana6" | "hana6bl" => {
                ClassicKind::Speedatk
            }
            "hanaawas" | "hanaawasa" | "hanaawmh" => ClassicKind::Hanaawas,
            "hanadojo" | "hanadojoa" => ClassicKind::Hanadojo,
            "hanaroku" => ClassicKind::Albazc,
            "yumefuda" | "hana6pt2" => ClassicKind::Albazg,
            "vsmjtria" => ClassicKind::Vsmjtria,
            _ => ClassicKind::Rmhaihai,
        };
        let main_rom =
            rom_set.region("maincpu").or_else(|| rom_set.region("cpu0")).unwrap_or(&[]).to_vec();
        let adpcm_rom = rom_set.region("adpcm").unwrap_or(&[]).to_vec();
        let proms = rom_set.region("proms").or_else(|| rom_set.region("proms0")).unwrap_or(&[]);
        let palette = if kind == ClassicKind::Albazc && proms.len() >= 1024 {
            let mut p = [[0, 0, 0, 255]; 512];
            for i in 0..512 {
                let col = (u16::from(proms[i * 2]) << 8) | u16::from(proms[i * 2 + 1]);
                p[i] = xrgb555_to_rgba(col);
            }
            p
        } else {
            decode_prom_rgb332(proms)
        };
        let mut msm = Msm5205::new();
        msm.set_bit_width(BitWidth::Bit4);
        msm.set_reset(true);
        Self {
            kind,
            is_themj: name.starts_with("themj"),
            main_rom,
            adpcm_rom,
            work_ram: [0; 0x2000],
            videoram: [0; 0x800],
            colorram: [0; 0x800],
            pal_ram: [0; 0x100],
            palette,
            x1001: X1001::new(X1001Config::default()),
            ay: if kind == ClassicKind::Albazc { Ym2149::new() } else { Ym2149::ay38910() },
            ay_addr: 0,
            msm,
            iox: [IoxHle::new(), IoxHle::new()],
            rom_bank: [0; 2],
            gfx_bank: 0,
            key_mux: 0,
            p1_bits: 0xFF,
            irq_pending: false,
        }
    }
}

impl Stateful for ClassicHw {
    fn state(&mut self, io: &mut StateIo) {
        io.bytes(&mut self.work_ram);
        io.bytes(&mut self.videoram);
        io.bytes(&mut self.colorram);
        io.bytes(&mut self.pal_ram);
        self.x1001.state(io);
        self.ay.state(io);
        self.ay_addr.state(io);
        self.msm.state(io);
        self.iox[0].state(io);
        self.iox[1].state(io);
        io.bytes(&mut self.rom_bank);
        self.gfx_bank.state(io);
        self.key_mux.state(io);
    }
}

impl BusZ80 for ClassicHw {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match self.kind {
            ClassicKind::Speedatk => match addr {
                0x0000..=0x7FFF | 0xC000..=0xFFFF => {
                    *self.main_rom.get(addr as usize).unwrap_or(&0xFF)
                }
                0x8000 => self.p1_bits,
                0x8001 | 0x8464 | 0x8471 => 0x00,
                0x8465 => 0xB6,
                0x8469 => 0x84,
                0x8630 => 0x4D,
                0x8800..=0x97FF => self.work_ram[(addr - 0x8800) as usize],
                0xA000..=0xA3FF => self.videoram[(addr - 0xA000) as usize],
                0xB000..=0xB3FF => self.colorram[(addr - 0xB000) as usize],
                _ => 0xFF,
            },
            ClassicKind::Hanaawas => match addr {
                0x0000..=0x6FFF => *self.main_rom.get(addr as usize).unwrap_or(&0xFF),
                0x8000..=0x83FF => self.videoram[(addr - 0x8000) as usize],
                0x8400..=0x87FF => self.colorram[(addr - 0x8400) as usize],
                0x8800..=0x8BFF => self.work_ram[(addr - 0x8800) as usize],
                _ => 0xFF,
            },
            ClassicKind::Hanadojo => match addr {
                0x0000..=0x7FFF => *self.main_rom.get(addr as usize).unwrap_or(&0xFF),
                0x8800..=0x8FFF => self.work_ram[(addr - 0x8800) as usize],
                0x9000..=0x97FF => self.videoram[(addr - 0x9000) as usize],
                _ => 0xFF,
            },
            ClassicKind::Albazc => match addr {
                0x0000..=0x7FFF => *self.main_rom.get(addr as usize).unwrap_or(&0xFF),
                0x8000..=0x87FF => self.x1001.spritecodelow_r8((addr - 0x8000) as usize),
                0x9000..=0x97FF => self.x1001.spritecodehigh_r8((addr - 0x9000) as usize),
                0xA000..=0xA2FF => self.x1001.spriteylow_r8((addr - 0xA000) as usize),
                0xC000..=0xC4FF => self.work_ram[(addr - 0xC000) as usize],
                0xD000 => self.ay.read(self.ay_addr),
                0xE000..=0xE004 => self.p1_bits,
                _ => 0xFF,
            },
            ClassicKind::Albazg => match addr {
                0x0000..=0x7FFF => *self.main_rom.get(addr as usize).unwrap_or(&0xFF),
                0x8000..=0x9FFF => {
                    if self.main_rom.is_empty() {
                        0xFF
                    } else {
                        let off = 0x10000
                            + usize::from(self.rom_bank[0]) * 0x2000
                            + usize::from(addr - 0x8000);
                        self.main_rom[off % self.main_rom.len()]
                    }
                }
                0xB000..=0xB0FF => self.pal_ram[(addr - 0xB000) as usize],
                0xC000..=0xC3FF => self.videoram[(addr - 0xC000) as usize],
                0xD000..=0xD3FF => self.colorram[(addr - 0xD000) as usize],
                0xE000..=0xFFFF => self.work_ram[(addr - 0xE000) as usize],
                _ => 0xFF,
            },
            ClassicKind::Rmhaihai | ClassicKind::Vsmjtria => match addr {
                0x0000..=0x7FFF => *self.main_rom.get(addr as usize).unwrap_or(&0xFF),
                0x8000..=0x9FFF => {
                    if self.is_themj {
                        let off = 0x10000
                            + usize::from(self.rom_bank[0]) * 0x2000
                            + usize::from(addr - 0x8000);
                        *self.main_rom.get(off).unwrap_or(&0xFF)
                    } else {
                        *self.main_rom.get(addr as usize).unwrap_or(&0xFF)
                    }
                }
                0xA000..=0xA7FF => self.work_ram[(addr - 0xA000) as usize],
                0xA800..=0xAFFF => self.colorram[(addr - 0xA800) as usize],
                0xB000..=0xB7FF => self.videoram[(addr - 0xB000) as usize],
                0xC000..=0xDFFF => {
                    if self.is_themj {
                        let off = 0x10000
                            + usize::from(self.rom_bank[1]) * 0x2000
                            + usize::from(addr - 0xC000);
                        *self.main_rom.get(off).unwrap_or(&0xFF)
                    } else if self.kind == ClassicKind::Vsmjtria {
                        *self.main_rom.get((addr - 0x2000) as usize).unwrap_or(&0xFF)
                    } else {
                        *self.main_rom.get(addr as usize).unwrap_or(&0xFF)
                    }
                }
                0xE000..=0xFFFF => *self.main_rom.get(addr as usize).unwrap_or(&0xFF),
                _ => 0xFF,
            },
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match self.kind {
            ClassicKind::Speedatk => match addr {
                0x8000 => self.key_mux = val,
                0x8800..=0x97FF => self.work_ram[(addr - 0x8800) as usize] = val,
                0xA000..=0xA3FF => self.videoram[(addr - 0xA000) as usize] = val,
                0xB000..=0xB3FF => self.colorram[(addr - 0xB000) as usize] = val,
                _ => {}
            },
            ClassicKind::Hanaawas => match addr {
                0x8000..=0x83FF => self.videoram[(addr - 0x8000) as usize] = val,
                0x8400..=0x87FF => self.colorram[(addr - 0x8400) as usize] = val,
                0x8800..=0x8BFF => self.work_ram[(addr - 0x8800) as usize] = val,
                _ => {}
            },
            ClassicKind::Hanadojo => match addr {
                0x8800..=0x8FFF => self.work_ram[(addr - 0x8800) as usize] = val,
                0x9000..=0x97FF => self.videoram[(addr - 0x9000) as usize] = val,
                _ => {}
            },
            ClassicKind::Albazc => match addr {
                0x8000..=0x87FF => self.x1001.spritecodelow_w8((addr - 0x8000) as usize, val),
                0x9000..=0x97FF => self.x1001.spritecodehigh_w8((addr - 0x9000) as usize, val),
                0xA000..=0xA2FF => self.x1001.spriteylow_w8((addr - 0xA000) as usize, val),
                0xA300..=0xA303 => self.x1001.spritectrl_w8((addr - 0xA300) as usize, val),
                0xB000 => self.x1001.spritebgflag_w8(val),
                0xC000..=0xC4FF => self.work_ram[(addr - 0xC000) as usize] = val,
                0xD000 => self.ay_addr = val & 0x0F,
                0xD001 => self.ay.write(self.ay_addr, val),
                _ => {}
            },
            ClassicKind::Albazg => match addr {
                0xB000..=0xB0FF => {
                    let off = (addr - 0xB000) as usize;
                    self.pal_ram[off] = val;
                    let idx = off & 0x7F;
                    let w =
                        u16::from(self.pal_ram[idx]) | (u16::from(self.pal_ram[idx + 0x80]) << 8);
                    self.palette[idx] = xbgr555_to_rgba(w);
                }
                0xC000..=0xC3FF => self.videoram[(addr - 0xC000) as usize] = val,
                0xD000..=0xD3FF => self.colorram[(addr - 0xD000) as usize] = val,
                0xE000..=0xFFFF => self.work_ram[(addr - 0xE000) as usize] = val,
                _ => {}
            },
            ClassicKind::Rmhaihai | ClassicKind::Vsmjtria => match addr {
                0xA000..=0xA7FF => self.work_ram[(addr - 0xA000) as usize] = val,
                0xA800..=0xAFFF => self.colorram[(addr - 0xA800) as usize] = val,
                0xB000..=0xB7FF => self.videoram[(addr - 0xB000) as usize] = val,
                _ => {}
            },
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        match self.kind {
            ClassicKind::Speedatk | ClassicKind::Albazg => match port & 0xFF {
                0x40 => self.ay.read(self.ay_addr),
                0x80..=0x83 => self.p1_bits,
                _ => 0xFF,
            },
            ClassicKind::Hanaawas => match port & 0xFF {
                0x00 => self.p1_bits,
                0x01 => 0x00,
                0x10 => self.ay.read(self.ay_addr),
                _ => 0xFF,
            },
            ClassicKind::Hanadojo => match port & 0xFF {
                0x00 => self.ay.read(self.ay_addr),
                0x40 => self.iox[0].data_r(
                    [self.p1_bits, 0xFF, 0xFF, 0xFF],
                    [0xFF; 4],
                    [self.p1_bits, 0xFF],
                ),
                0x41 => self.iox[0].status_r(),
                0x60 => self.iox[1].data_r(
                    [self.p1_bits, 0xFF, 0xFF, 0xFF],
                    [0xFF; 4],
                    [self.p1_bits, 0xFF],
                ),
                0x61 => self.iox[1].status_r(),
                _ => 0xFF,
            },
            ClassicKind::Albazc => 0xFF,
            ClassicKind::Rmhaihai => match port {
                0x0000..=0x7FFF => *self.adpcm_rom.get(port as usize).unwrap_or(&0xFF),
                0x8000 | 0x8002 | 0xBC02 => self.p1_bits,
                0x8020 => self.ay.read(self.ay_addr),
                _ => 0xFF,
            },
            ClassicKind::Vsmjtria => match port & 0xFF {
                0x00..=0x03 => self.p1_bits,
                0x20 => self.ay.read(self.ay_addr),
                _ => 0xFF,
            },
        }
    }

    fn output(&mut self, port: u16, val: u8, _at: u64) -> u32 {
        match self.kind {
            ClassicKind::Speedatk | ClassicKind::Albazg => match port & 0xFF {
                0x40 => self.ay_addr = val & 0x0F,
                0x41 => self.ay.write(self.ay_addr, val),
                0x80..=0x83 => self.rom_bank[0] = val & 0x0F,
                _ => {}
            },
            ClassicKind::Hanaawas => match port & 0xFF {
                0x10 => self.ay_addr = val & 0x0F,
                0x11 => self.ay.write(self.ay_addr, val),
                _ => {}
            },
            ClassicKind::Hanadojo => match port & 0xFF {
                0x00 => self.ay_addr = val & 0x0F,
                0x01 => self.ay.write(self.ay_addr, val),
                0x40 => self.iox[0].data_w(val),
                0x41 => self.iox[0].command_w(val),
                0x60 => self.iox[1].data_w(val),
                0x61 => self.iox[1].command_w(val),
                _ => {}
            },
            ClassicKind::Albazc => {}
            ClassicKind::Rmhaihai => match port {
                0x8000 | 0x8001 => self.key_mux = val,
                0x8020 => self.ay_addr = val & 0x0F,
                0x8021 => self.ay.write(self.ay_addr, val),
                0x8040 => {
                    self.msm.set_reset((val & 0x80) != 0);
                    self.msm.write_data(val & 0x0F);
                }
                0x8060 => self.gfx_bank = (val >> 4) & 0x03,
                0x80A0 => {
                    self.rom_bank[0] = val & 0x0F;
                    self.rom_bank[1] = (val >> 4) & 0x0F;
                }
                _ => {}
            },
            ClassicKind::Vsmjtria => match port & 0xFF {
                0x20 => self.ay_addr = val & 0x0F,
                0x21 => self.ay.write(self.ay_addr, val),
                0x60 => self.gfx_bank = (val >> 4) & 0x03,
                _ => {}
            },
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.irq_pending
    }
}

struct ClassicDriver {
    rom_set: &'static RomSetDesc,
    config: DriverConfig,
    cpu: CpuZ80,
    hw: ClassicHw,
    tiles: TileSet,
    coins: CoinImpulse,
    mixer: AudioMixer,
    ay_buf: Vec<i16>,
    msm_buf: Vec<i16>,
    audio_frac_out: u64,
    indexed_fb: Vec<u16>,
    rgba_fb: Vec<u8>,
}

impl ClassicDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Self {
        let hw = ClassicHw::new(rom_set);
        let gfx_raw = rom_set.region("gfx1").or_else(|| rom_set.region("maingfx")).unwrap_or(&[]);
        let tiles = match hw.kind {
            ClassicKind::Albazc => decode_seta_16x16_4bpp_split(gfx_raw, 32, 0),
            ClassicKind::Speedatk => decode_classic_8x8(gfx_raw, 1),
            ClassicKind::Hanaawas | ClassicKind::Hanadojo => decode_classic_8x8(gfx_raw, 3),
            ClassicKind::Albazg | ClassicKind::Rmhaihai | ClassicKind::Vsmjtria => {
                decode_classic_8x8(gfx_raw, 4)
            }
        };
        let (w, h) = match hw.kind {
            ClassicKind::Speedatk | ClassicKind::Hanaawas => (256usize, 256usize),
            ClassicKind::Hanadojo | ClassicKind::Albazg => (256, 240),
            ClassicKind::Albazc => (384, 224),
            ClassicKind::Rmhaihai | ClassicKind::Vsmjtria => (448, 224),
        };
        let mut drv = Self {
            rom_set: rom_set.desc,
            config: *config,
            cpu: crate::z80::power_on(),
            hw,
            tiles,
            coins: CoinImpulse::default(),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            ay_buf: Vec::with_capacity(1024),
            msm_buf: Vec::with_capacity(256),
            audio_frac_out: 0,
            indexed_fb: vec![0; 512 * 256],
            rgba_fb: vec![0; w * h * 4],
        };
        drv.reset();
        drv
    }

    fn dims(&self) -> (u32, u32) {
        match self.hw.kind {
            ClassicKind::Speedatk | ClassicKind::Hanaawas => (256, 256),
            ClassicKind::Hanadojo | ClassicKind::Albazg => (256, 240),
            ClassicKind::Albazc => (384, 224),
            ClassicKind::Rmhaihai | ClassicKind::Vsmjtria => (448, 224),
        }
    }

    fn render_tilemap(&mut self, cols: usize, rows: usize, x_skip: usize, y_skip: usize) {
        let (w, h) = self.dims();
        let w_u = w as usize;
        let h_u = h as usize;
        self.indexed_fb[..w_u * h_u].fill(0);
        if self.tiles.count == 0 {
            return;
        }
        let bank_base = usize::from(self.hw.gfx_bank) << 8;
        for ty in 0..rows {
            if ty < y_skip || (ty - y_skip) * 8 >= h_u {
                continue;
            }
            for tx in 0..cols {
                if tx < x_skip || (tx - x_skip) * 8 >= w_u {
                    continue;
                }
                let off = (ty * cols + tx) % self.hw.videoram.len();
                let code = usize::from(self.hw.videoram[off]);
                let attr = self.hw.colorram[off];
                let tile_idx =
                    (code | (usize::from(attr & 0x0F) << 8) | bank_base) % self.tiles.count;
                let pal_base = u16::from((attr >> 4) & 0x0F) * 16;
                let tile = self.tiles.tile(tile_idx);
                let dy0 = (ty - y_skip) * 8;
                let dx0 = (tx - x_skip) * 8;
                for py in 0..8 {
                    let row = (dy0 + py) * w_u + dx0;
                    for px in 0..8 {
                        let pix = u16::from(tile[py * 8 + px]);
                        self.indexed_fb[row + px] = (pal_base + pix) & 0x1FF;
                    }
                }
            }
        }
        resolve_indexed_to_rgba(&self.indexed_fb[..w_u * h_u], &self.hw.palette, &mut self.rgba_fb);
    }
}

impl ArcadeDriver for ClassicDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.rom_set
    }

    fn hardware_summary(&self) -> String {
        match self.hw.kind {
            ClassicKind::Albazc => "Z80 (6 MHz) | Seta X1-001A | YM2149".into(),
            ClassicKind::Rmhaihai => "Z80 (5 MHz) | 64x32 Tilemap | AY-3-8910 + MSM5205".into(),
            ClassicKind::Vsmjtria => "Dual Z80 (4 MHz) | 64x32 Tilemap | Dual AY-3-8910".into(),
            _ => "Z80 | 32x32 Tilemap | AY-3-8910".into(),
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.coins.update(
            [
                input.pads[0].has(ArcadePad::COIN),
                input.pads[1].has(ArcadePad::COIN),
                input.service_active || input.pads[0].has(ArcadePad::SERVICE),
                false,
            ],
            5,
        );
        let p1 = input.pads[0];
        let mut b = 0xFFu8;
        if p1.has(ArcadePad::BTN1) {
            b &= !0x01;
        }
        if p1.has(ArcadePad::BTN2) {
            b &= !0x02;
        }
        if p1.has(ArcadePad::START) {
            b &= !0x04;
        }
        if self.coins.active(0) {
            b &= !0x80;
        }
        self.hw.p1_bits = b;

        let cpu_hz: u64 = match self.hw.kind {
            ClassicKind::Speedatk | ClassicKind::Hanaawas => 3_072_000,
            ClassicKind::Rmhaihai => 5_000_000,
            ClassicKind::Vsmjtria => 4_000_000,
            ClassicKind::Hanadojo | ClassicKind::Albazc | ClassicKind::Albazg => 6_000_000,
        };
        let speed = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        let slice = ((cpu_hz * speed) / 6000) / 4;
        for s in 0..4 {
            if s == 3 {
                self.hw.irq_pending = true;
            }
            let target = self.cpu.cycles() + slice;
            while self.cpu.cycles() < target {
                self.cpu.step(&mut self.hw);
            }
            if s == 3 {
                self.hw.irq_pending = false;
            }
        }

        self.ay_buf.clear();
        self.msm_buf.clear();
        for _ in 0..520 {
            self.hw.ay.clock_many(32);
            if render_audio {
                let s = (self.hw.ay.output() * 14_000.0).clamp(-32768.0, 32767.0) as i16;
                self.ay_buf.push(s);
            }
        }
        if self.hw.kind == ClassicKind::Rmhaihai {
            for _ in 0..160 {
                self.hw.msm.step_clocks(40);
                let _ = self.hw.msm.take_vck_edge();
                if render_audio {
                    self.msm_buf.push(self.hw.msm.output());
                }
            }
        }

        if render_video {
            let (w, h) = self.dims();
            match self.hw.kind {
                ClassicKind::Albazc => {
                    self.hw.x1001.tnzs_eof();
                    self.indexed_fb.fill(0x1F0);
                    let clip = ClipRect {
                        min_x: 0,
                        max_x: (w as i32) - 1,
                        min_y: 16,
                        max_y: 16 + (h as i32) - 1,
                    };
                    self.hw.x1001.draw_sprites(
                        &self.tiles,
                        &mut self.indexed_fb,
                        512,
                        256,
                        clip.max_y,
                        clip,
                        0x1000,
                        |code, _| code,
                    );
                    for y in 0..(h as usize) {
                        let src = &self.indexed_fb[(y + 16) * 512..(y + 16) * 512 + w as usize];
                        let dst =
                            &mut self.rgba_fb[y * (w as usize) * 4..(y + 1) * (w as usize) * 4];
                        resolve_indexed_to_rgba(src, &self.hw.palette, dst);
                    }
                }
                ClassicKind::Rmhaihai | ClassicKind::Vsmjtria => self.render_tilemap(64, 32, 4, 2),
                ClassicKind::Speedatk | ClassicKind::Hanaawas => self.render_tilemap(32, 32, 0, 0),
                ClassicKind::Hanadojo | ClassicKind::Albazg => self.render_tilemap(32, 32, 0, 1),
            }
        }

        self.audio_frac_out += u64::from(DEFAULT_SAMPLE_RATE);
        let out_frames = (self.audio_frac_out / 60) as usize;
        self.audio_frac_out %= 60;
        self.mixer.begin_frame(out_frames);
        if render_audio {
            self.mixer.mix_resampled_mono(&self.ay_buf, route(0.30, ssg(14_000.0)));
            if !self.msm_buf.is_empty() {
                self.mixer.mix_resampled_mono(&self.msm_buf, route(0.45, MSM5205));
            }
        }
        let _ = self.mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.hw.work_ram.fill(0);
        self.hw.videoram.fill(0);
        self.hw.colorram.fill(0);
        self.hw.x1001.reset();
        self.hw.ay =
            if self.hw.kind == ClassicKind::Albazc { Ym2149::new() } else { Ym2149::ay38910() };
        self.hw.ay_addr = 0;
        self.hw.msm.reset();
        self.hw.msm.set_reset(true);
        self.hw.iox[0].reset();
        self.hw.iox[1].reset();
        self.hw.rom_bank = [0; 2];
        self.hw.gfx_bank = 0;
        self.hw.key_mux = 0;
        self.coins = CoinImpulse::default();
        self.mixer.reset();
        self.audio_frac_out = 0;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        let (width, height) = self.dims();
        VideoFrame { width, height, rgba: &self.rgba_fb }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.hw.state(io);
        self.coins.state(io);
        self.mixer.state(io);
        self.audio_frac_out.state(io);
    }
}
