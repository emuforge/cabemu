//! Seibu Kaihatsu / TAD Corporation *Toki* / *JuJu Densetsu* arcade board driver.
//!
//! Hardware: Motorola 68000 (`10 MHz`) + Seibu Sound System (Z80 @ `3.579545 MHz`
//! with `SEI80BU` decryption + YM3812 + OKI MSM6295 @ `1 MHz`), 3 tilemap layers
//! (`BG1`, `BG2`, `TEXT`) with per-scanline scroll and 256 hardware sprites.
//! Also supports the Datsu/Playmark bootlegs (`tokib`, `jujub`) with unencrypted
//! Z80 + YM3812 + MSM5205 sound and alternate video registers.
//!
//! Hardware architecture derived from audited MAME `mame0289`
//! (`src/mame/seibu/toki.cpp` [BSD-3-Clause]).

use cab_rom::{
    LoadedRomSet, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec,
};
use cab_sched::levels::{MSM5205, OPL, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_msm5205::Msm5205;
use forge_opl::Opl;
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{
    blit_tile, decode_gfx_layout, read_be_u16, state_u16_slice, write_be_u16, xbgr444_to_rgba,
};
use super::seibu_sound::{SeibuFm, SeibuSample, SeibuSound};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for *Toki* / *JuJu Densetsu*.
pub const DRIVER_ID: &str = "seibu_toki";

/// Driver factory entry for *Toki* hardware.
pub const DRIVER_FACTORY: DriverFactory =
    DriverFactory { driver_id: DRIVER_ID, family_name: "Seibu / TAD Toki", create: create_driver };

const SCREEN_W: u32 = 256;
const SCREEN_H: u32 = 224;
const TOTAL_SCANLINES: usize = 258;
const VIS_Y_START: usize = 16;
const VIS_Y_END: usize = 240;
const REFRESH_HZ: f64 = 6_000_000.0 / (390.0 * 258.0);
const M68K_CLOCK_HZ: u32 = 10_000_000;
const Z80_CLOCK_HZ: u32 = 3_579_545;
const OKI_CLOCK_HZ: u32 = 1_000_000;
const BOOTLEG_Z80_CLOCK_HZ: u32 = 4_000_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TokiVariant {
    Original,
    Bootleg,
}

/// Datsu/Playmark `tokib` bootleg sound subsystem (Z80 + YM3812 + MSM5205).
#[derive(Clone)]
struct TokibSound {
    cpu: Z80Cpu,
    rom: Vec<u8>,
    ram: [u8; 0x800],
    bank: u8,
    latch: u8,
    irq_pending: bool,
    nmi_pending: bool,
    msm_next: u8,
    msm_toggle: u8,
    opl: Opl,
    msm: Msm5205,
    opl_accum: f64,
    msm_accum: f64,
    opl_buf: Vec<i16>,
    msm_buf: Vec<i16>,
}

impl TokibSound {
    fn new(rom: Vec<u8>) -> Self {
        let mut msm = Msm5205::new();
        msm.set_prescaler_code(0); // /96 -> 4 kHz at 384 kHz
        msm.set_reset(true);
        Self {
            cpu: crate::z80::power_on(),
            rom,
            ram: [0; 0x800],
            bank: 0,
            latch: 0,
            irq_pending: false,
            nmi_pending: false,
            msm_next: 0,
            msm_toggle: 0,
            opl: Opl::ym3812(),
            msm,
            opl_accum: 0.0,
            msm_accum: 0.0,
            opl_buf: Vec::with_capacity(1024),
            msm_buf: Vec::with_capacity(256),
        }
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.ram.fill(0);
        self.bank = 0;
        self.latch = 0;
        self.irq_pending = false;
        self.nmi_pending = false;
        self.msm_next = 0;
        self.msm_toggle = 0;
        self.opl.reset();
        self.msm.reset();
        self.msm.set_prescaler_code(0);
        self.msm.set_reset(true);
        self.opl_accum = 0.0;
        self.msm_accum = 0.0;
        self.opl_buf.clear();
        self.msm_buf.clear();
    }

    fn write_latch(&mut self, data: u8) {
        self.latch = data;
        self.irq_pending = true;
    }

    fn begin_frame(&mut self) {
        self.opl_buf.clear();
        self.msm_buf.clear();
    }

    fn step_cycles(&mut self, z80_cycles: u32, render_audio: bool) {
        if z80_cycles == 0 {
            return;
        }
        let target = self.cpu.cycles().saturating_add(u64::from(z80_cycles));
        let mut cpu = std::mem::take(&mut self.cpu);
        cpu.run(self, target);
        self.cpu = cpu;

        let dt = f64::from(z80_cycles) / f64::from(BOOTLEG_Z80_CLOCK_HZ);
        let opl_rate = f64::from(Z80_CLOCK_HZ) / f64::from(self.opl.clocks_per_sample());
        self.opl_accum += dt * opl_rate;
        let opl_steps = self.opl_accum as u32;
        self.opl_accum -= f64::from(opl_steps);
        if opl_steps > 0 {
            if render_audio {
                for _ in 0..opl_steps {
                    self.opl_buf.push(self.opl.step_sample());
                }
            } else {
                self.opl.step_timers_only(opl_steps);
            }
        }

        // MSM5205 at 384 kHz / 96 = 4000 Hz
        self.msm_accum += dt * 4000.0;
        let msm_steps = self.msm_accum as u32;
        self.msm_accum -= f64::from(msm_steps);
        for _ in 0..msm_steps {
            self.msm.write_data(self.msm_next & 0x0F);
            self.msm_next >>= 4;
            let sample = self.msm.step_vck();
            if render_audio {
                self.msm_buf.push(sample);
            }
            self.msm_toggle ^= 1;
            if self.msm_toggle != 0 && !self.msm.reset_pin {
                self.nmi_pending = true;
            }
        }
    }

    fn mix_into(&self, mixer: &mut AudioMixer) {
        if !self.opl_buf.is_empty() {
            mixer.mix_resampled_mono(&self.opl_buf, route(1.0, OPL));
        }
        if !self.msm_buf.is_empty() {
            mixer.mix_resampled_mono(&self.msm_buf, route(0.60, MSM5205));
        }
    }
}

impl Z80Bus for TokibSound {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x7FFF => self.rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0x8000..=0xBFFF => {
                let off =
                    0x8000 + usize::from(self.bank & 1) * 0x4000 + usize::from(address & 0x3FFF);
                self.rom.get(off).copied().unwrap_or(0xFF)
            }
            0xEC00..=0xEC0F => self.opl.read_port((address & 1) as u8),
            0xF000..=0xF7FF => self.ram[usize::from(address & 0x07FF)],
            0xF800 => {
                self.irq_pending = false;
                self.latch
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0xE000 => {
                self.bank = value & 1;
                self.msm.set_reset((value & 0x08) != 0);
            }
            0xE400 => {
                self.msm_next = value;
            }
            0xEC00..=0xEC0F => self.opl.write_port((address & 1) as u8, value),
            0xF000..=0xF7FF => self.ram[usize::from(address & 0x07FF)] = value,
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

    fn nmi(&mut self, _at: u64) -> bool {
        if self.nmi_pending {
            self.nmi_pending = false;
            true
        } else {
            false
        }
    }
}

impl Stateful for TokibSound {
    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.ram.state(io);
        self.bank.state(io);
        self.latch.state(io);
        self.irq_pending.state(io);
        self.nmi_pending.state(io);
        self.msm_next.state(io);
        self.msm_toggle.state(io);
        self.opl.state(io);
        self.msm.state(io);
        self.opl_accum.state(io);
        self.msm_accum.state(io);
    }
}

/// Complete *Toki* / *JuJu Densetsu* arcade board driver.
pub struct TokiDriver {
    desc: &'static RomSetDesc,
    variant: TokiVariant,
    cpu: M68kCpu,
    rom: Vec<u8>,
    work_ram: Vec<u8>,
    spriteram: [u16; 0x400],
    buffered_spriteram: [u16; 0x400],
    pal_ram: [u16; 0x400],
    palette: [[u8; 4]; 0x400],
    bg1_vram: [u16; 0x400],
    bg2_vram: [u16; 0x400],
    tx_vram: [u16; 0x400],
    scrollram: [u16; 0x30],
    scanline_scroll: Vec<[u16; 0x30]>,
    chars: Vec<u8>,
    sprites: Vec<u8>,
    bgtiles: Vec<u8>,
    fgtiles: Vec<u8>,
    vbl_irq: bool,
    seibu_sound: Option<SeibuSound>,
    bootleg_sound: Option<TokibSound>,
    dsw: u16,
    in_inputs: u16,
    in_system: u16,
    config: DriverConfig,
    fb: Framebuffer,
    mixer: AudioMixer,
    audio_out: Vec<i16>,
    audio_frac: f64,
}

impl TokiDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let variant = match rom_set.desc.shortname {
            "tokib" | "jujub" => TokiVariant::Bootleg,
            _ => TokiVariant::Original,
        };
        let rom = rom_set.region("maincpu").ok_or("missing maincpu region")?.to_vec();
        let chars_raw = rom_set.region("chars").ok_or("missing chars region")?;
        let sprites_raw = rom_set.region("sprites").ok_or("missing sprites region")?;
        let bgtiles_raw = rom_set.region("bgtiles").ok_or("missing bgtiles region")?;
        let fgtiles_raw = rom_set.region("fgtiles").ok_or("missing fgtiles region")?;

        let (chars, sprites, bgtiles, fgtiles) = match variant {
            TokiVariant::Original => {
                let c_half = (chars_raw.len() / 2) * 8;
                let chars = decode_gfx_layout(
                    chars_raw,
                    8,
                    8,
                    chars_raw.len() / 32,
                    &[c_half, c_half + 4, 0, 4],
                    &[3, 2, 1, 0, 11, 10, 9, 8],
                    &[0, 16, 32, 48, 64, 80, 96, 112],
                    128,
                );
                let spr_x = [3, 2, 1, 0, 19, 18, 17, 16, 515, 514, 513, 512, 531, 530, 529, 528];
                let spr_y =
                    [0, 32, 64, 96, 128, 160, 192, 224, 256, 288, 320, 352, 384, 416, 448, 480];
                let sprites = decode_gfx_layout(
                    sprites_raw,
                    16,
                    16,
                    sprites_raw.len() / 128,
                    &[8, 12, 0, 4],
                    &spr_x,
                    &spr_y,
                    1024,
                );
                let bgtiles = decode_gfx_layout(
                    bgtiles_raw,
                    16,
                    16,
                    bgtiles_raw.len() / 128,
                    &[8, 12, 0, 4],
                    &spr_x,
                    &spr_y,
                    1024,
                );
                let fgtiles = decode_gfx_layout(
                    fgtiles_raw,
                    16,
                    16,
                    fgtiles_raw.len() / 128,
                    &[8, 12, 0, 4],
                    &spr_x,
                    &spr_y,
                    1024,
                );
                (chars, sprites, bgtiles, fgtiles)
            }
            TokiVariant::Bootleg => {
                // chars: gfx_8x8x4_planar
                let c_q = (chars_raw.len() / 4) * 8;
                let chars = decode_gfx_layout(
                    chars_raw,
                    8,
                    8,
                    chars_raw.len() / 32,
                    &[c_q * 3, c_q * 2, c_q, 0],
                    &[0, 1, 2, 3, 4, 5, 6, 7],
                    &[0, 8, 16, 24, 32, 40, 48, 56],
                    64,
                );
                // sprites: ROMREGION_INVERT
                let inv_spr: Vec<u8> = sprites_raw.iter().map(|&b| !b).collect();
                let s_q = (inv_spr.len() / 4) * 8;
                let sprites = decode_gfx_layout(
                    &inv_spr,
                    16,
                    16,
                    inv_spr.len() / 128,
                    &[s_q * 3, s_q * 2, s_q, 0],
                    &[0, 1, 2, 3, 4, 5, 6, 7, 128, 129, 130, 131, 132, 133, 134, 135],
                    &[0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120],
                    256,
                );
                let bg_merged = merge_tokib_tiles(bgtiles_raw);
                let fg_merged = merge_tokib_tiles(fgtiles_raw);
                let tile_p = 4096 * 16 * 16;
                let tx_off = [
                    0,
                    1,
                    2,
                    3,
                    4,
                    5,
                    6,
                    7,
                    0x8000 * 8,
                    0x8000 * 8 + 1,
                    0x8000 * 8 + 2,
                    0x8000 * 8 + 3,
                    0x8000 * 8 + 4,
                    0x8000 * 8 + 5,
                    0x8000 * 8 + 6,
                    0x8000 * 8 + 7,
                ];
                let ty_off = [
                    0,
                    8,
                    16,
                    24,
                    32,
                    40,
                    48,
                    56,
                    0x10000 * 8,
                    0x10000 * 8 + 8,
                    0x10000 * 8 + 16,
                    0x10000 * 8 + 24,
                    0x10000 * 8 + 32,
                    0x10000 * 8 + 40,
                    0x10000 * 8 + 48,
                    0x10000 * 8 + 56,
                ];
                let bgtiles = decode_gfx_layout(
                    &bg_merged,
                    16,
                    16,
                    4096,
                    &[tile_p * 3, tile_p * 2, tile_p, 0],
                    &tx_off,
                    &ty_off,
                    64,
                );
                let fgtiles = decode_gfx_layout(
                    &fg_merged,
                    16,
                    16,
                    4096,
                    &[tile_p * 3, tile_p * 2, tile_p, 0],
                    &tx_off,
                    &ty_off,
                    64,
                );
                (chars, sprites, bgtiles, fgtiles)
            }
        };

        let audio_rom = rom_set.region("audiocpu").ok_or("missing audiocpu region")?.to_vec();
        let (seibu_sound, bootleg_sound) = match variant {
            TokiVariant::Original => {
                let mut oki_rom = rom_set.region("oki").unwrap_or(&[]).to_vec();
                // init_toki: bitswap address bits 13 and 15 on first 0x20000 bytes
                if oki_rom.len() >= 0x20000 {
                    let orig = oki_rom[..0x20000].to_vec();
                    for (i, dst) in oki_rom[..0x20000].iter_mut().enumerate() {
                        let b13 = (i >> 13) & 1;
                        let b15 = (i >> 15) & 1;
                        let src_i = (i & !((1 << 13) | (1 << 15))) | (b13 << 15) | (b15 << 13);
                        *dst = orig[src_i];
                    }
                }
                let ss = SeibuSound::new(
                    Z80_CLOCK_HZ,
                    audio_rom,
                    true,
                    false,
                    SeibuFm::ym3812(Z80_CLOCK_HZ),
                    SeibuSample::oki6295(oki_rom, OKI_CLOCK_HZ, true),
                );
                (Some(ss), None)
            }
            TokiVariant::Bootleg => (None, Some(TokibSound::new(audio_rom))),
        };

        let mut drv = Self {
            desc: rom_set.desc,
            variant,
            cpu: M68kCpu::new(),
            rom,
            work_ram: vec![0; 0xE000],
            spriteram: [0; 0x400],
            buffered_spriteram: [0; 0x400],
            pal_ram: [0; 0x400],
            palette: [[0, 0, 0, 0xFF]; 0x400],
            bg1_vram: [0; 0x400],
            bg2_vram: [0; 0x400],
            tx_vram: [0; 0x400],
            scrollram: [0; 0x30],
            scanline_scroll: vec![[0; 0x30]; SCREEN_H as usize],
            chars,
            sprites,
            bgtiles,
            fgtiles,
            vbl_irq: false,
            seibu_sound,
            bootleg_sound,
            dsw: 0xFFDF,
            in_inputs: 0xFFFF,
            in_system: 0x00FF,
            config: *config,
            fb: Framebuffer::new(SCREEN_W, SCREEN_H),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_out: Vec::new(),
            audio_frac: 0.0,
        };
        drv.apply_config(config);
        drv.reset();
        Ok(drv)
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let mut inp = 0xFFFFu16;
        if p1.has(ArcadePad::UP) {
            inp &= !0x0001;
        }
        if p1.has(ArcadePad::DOWN) {
            inp &= !0x0002;
        }
        if p1.has(ArcadePad::LEFT) {
            inp &= !0x0004;
        }
        if p1.has(ArcadePad::RIGHT) {
            inp &= !0x0008;
        }
        if p1.has(ArcadePad::BTN1) {
            inp &= !0x0010;
        }
        if p1.has(ArcadePad::BTN2) {
            inp &= !0x0020;
        }
        if p2.has(ArcadePad::UP) {
            inp &= !0x0100;
        }
        if p2.has(ArcadePad::DOWN) {
            inp &= !0x0200;
        }
        if p2.has(ArcadePad::LEFT) {
            inp &= !0x0400;
        }
        if p2.has(ArcadePad::RIGHT) {
            inp &= !0x0800;
        }
        if p2.has(ArcadePad::BTN1) {
            inp &= !0x1000;
        }
        if p2.has(ArcadePad::BTN2) {
            inp &= !0x2000;
        }
        if self.variant == TokiVariant::Bootleg {
            // Bits 6,7,14,15 are active-high unknown in tokib
            inp &= !0xC0C0;
        }
        self.in_inputs = inp;

        let mut sys = if self.variant == TokiVariant::Bootleg { 0x001F } else { 0x00FF };
        if self.variant == TokiVariant::Bootleg {
            if p1.has(ArcadePad::COIN) {
                sys &= !0x0001;
            }
            if p2.has(ArcadePad::COIN) {
                sys &= !0x0002;
            }
        }
        if p1.has(ArcadePad::SERVICE) || input.service_active {
            sys &= !0x0004;
        }
        if p1.has(ArcadePad::START) {
            sys &= !0x0008;
        }
        if p2.has(ArcadePad::START) {
            sys &= !0x0010;
        }
        self.in_system = sys;

        if let Some(ref mut ss) = self.seibu_sound {
            ss.set_coins(p1.has(ArcadePad::COIN), p2.has(ArcadePad::COIN));
        }
    }

    fn render_frame(&mut self) {
        self.fb.clear([0, 0, 0, 0xFF]);

        match self.variant {
            TokiVariant::Original => self.render_original(),
            TokiVariant::Bootleg => self.render_bootleg(),
        }
    }

    fn render_original(&mut self) {
        // Render BG1 and BG2 per scanline so rowscroll raster effects work accurately
        let stride = self.fb.width() as usize;
        let flip_screen = (self.scrollram[0x28] & 0x8000) == 0;
        let bg_num = (self.bgtiles.len() / 256).max(1);
        let fg_num = (self.fgtiles.len() / 256).max(1);

        {
            let rgba = self.fb.rgba_mut();
            for sy in 0..(SCREEN_H as usize) {
                let sc = &self.scanline_scroll[sy];
                let bg_sx = (((sc[0x06] & 0x7F) << 1)
                    | ((sc[0x06] & 0x80) >> 7)
                    | ((sc[0x05] & 0x10) << 4)) as i32;
                let bg_sy = (((sc[0x0D] & 0x10) << 4)
                    + ((sc[0x0E] & 0x7F) << 1)
                    + ((sc[0x0E] & 0x80) >> 7)) as i32;
                let fg_sx = (((sc[0x16] & 0x7F) << 1)
                    | ((sc[0x16] & 0x80) >> 7)
                    | ((sc[0x15] & 0x10) << 4)) as i32;
                let fg_sy = (((sc[0x1D] & 0x10) << 4)
                    + ((sc[0x1E] & 0x7F) << 1)
                    + ((sc[0x1E] & 0x80) >> 7)) as i32;
                let bg_first = (sc[0x28] & 0x100) != 0;
                let screen_y = if flip_screen {
                    (255 - (sy + VIS_Y_START)) as i32
                } else {
                    (sy + VIS_Y_START) as i32
                };

                let bg_my = (screen_y + bg_sy) & 0x1FF;
                let bg_ty = (bg_my >> 4) as usize;
                let bg_py = (bg_my & 15) as usize;

                let fg_my = (screen_y + fg_sy) & 0x1FF;
                let fg_ty = (fg_my >> 4) as usize;
                let fg_py = (fg_my & 15) as usize;

                let row_off = sy * stride;
                for sx in 0..(SCREEN_W as usize) {
                    let screen_x = if flip_screen { (255 - sx) as i32 } else { sx as i32 };
                    let bg_mx = (screen_x + bg_sx) & 0x1FF;
                    let bg_word = self.bg1_vram[(bg_ty << 5) | ((bg_mx >> 4) as usize)];
                    let bg_code = usize::from(bg_word & 0xFFF) % bg_num;
                    let bg_col = usize::from(bg_word >> 12);
                    let bg_pen = self.bgtiles[bg_code * 256 + bg_py * 16 + (bg_mx & 15) as usize];

                    let fg_mx = (screen_x + fg_sx) & 0x1FF;
                    let fg_word = self.bg2_vram[(fg_ty << 5) | ((fg_mx >> 4) as usize)];
                    let fg_code = usize::from(fg_word & 0xFFF) % fg_num;
                    let fg_col = usize::from(fg_word >> 12);
                    let fg_pen = self.fgtiles[fg_code * 256 + fg_py * 16 + (fg_mx & 15) as usize];

                    let pal_idx = if bg_first {
                        if fg_pen != 15 {
                            48 * 16 + fg_col * 16 + usize::from(fg_pen)
                        } else {
                            32 * 16 + bg_col * 16 + usize::from(bg_pen)
                        }
                    } else if bg_pen != 15 {
                        32 * 16 + bg_col * 16 + usize::from(bg_pen)
                    } else {
                        48 * 16 + fg_col * 16 + usize::from(fg_pen)
                    };
                    let off = (row_off + sx) * 4;
                    rgba[off..off + 4].copy_from_slice(&self.palette[pal_idx & 0x3FF]);
                }
            }
        }

        // Sprites (reverse order: last to first)
        for offs in (0..0x400).step_by(4).rev() {
            let w0 = self.buffered_spriteram[offs];
            let w1 = self.buffered_spriteram[offs + 1];
            let w2 = self.buffered_spriteram[offs + 2];
            let w3 = self.buffered_spriteram[offs + 3];
            if w2 == 0xF000 || w0 == 0xFFFF {
                continue;
            }
            let xoffs = i32::from(w0 & 0x00F0);
            let mut x = (i32::from(w2) + xoffs) & 0x1FF;
            if x > 256 {
                x -= 512;
            }
            let yoffs = i32::from(w0 & 0x000F) << 4;
            let mut y = (i32::from(w3) + yoffs) & 0x1FF;
            if y > 256 {
                y -= 512;
            }
            let color = usize::from(w1 >> 12);
            let mut flipx = (w0 & 0x0100) != 0;
            let mut flipy = false;
            let tile = usize::from(w1 & 0x0FFF) + usize::from((w2 & 0x8000) >> 3);
            if flip_screen {
                x = 240 - x;
                y = 240 - y;
                flipx = !flipx;
                flipy = true;
            }
            blit_tile(
                &mut self.fb,
                &self.sprites,
                16,
                16,
                tile,
                x,
                y - VIS_Y_START as i32,
                flipx,
                flipy,
                color * 16,
                &self.palette,
                15,
            );
        }

        // Text layer (32x32 of 8x8 tiles, palette base 16*16)
        for ty in 0..32usize {
            for tx in 0..32usize {
                let word = self.tx_vram[ty * 32 + tx];
                let tile = usize::from(word & 0xFFF);
                let color = usize::from(word >> 12);
                let (sx, sy) = if flip_screen {
                    (248 - (tx as i32) * 8, 248 - (ty as i32) * 8 - VIS_Y_START as i32)
                } else {
                    ((tx as i32) * 8, (ty as i32) * 8 - VIS_Y_START as i32)
                };
                blit_tile(
                    &mut self.fb,
                    &self.chars,
                    8,
                    8,
                    tile,
                    sx,
                    sy,
                    flip_screen,
                    flip_screen,
                    16 * 16 + color * 16,
                    &self.palette,
                    15,
                );
            }
        }
    }

    fn render_bootleg(&mut self) {
        let bg_sy = i32::from(self.scrollram[0]) + 1;
        let bg_sx = i32::from(self.scrollram[1]) - 0x103;
        let fg_sy = i32::from(self.scrollram[2]) + 1;
        let fg_sx = i32::from(self.scrollram[3]) - 0x101;
        let bg_first = (self.scrollram[3] & 0x2000) != 0;
        let stride = self.fb.width() as usize;
        let bg_num = (self.bgtiles.len() / 256).max(1);
        let fg_num = (self.fgtiles.len() / 256).max(1);

        {
            let rgba = self.fb.rgba_mut();
            for sy in 0..(SCREEN_H as usize) {
                let screen_y = (sy + VIS_Y_START) as i32;
                let bg_my = (screen_y + bg_sy) & 0x1FF;
                let bg_ty = (bg_my >> 4) as usize;
                let bg_py = (bg_my & 15) as usize;
                let fg_my = (screen_y + fg_sy) & 0x1FF;
                let fg_ty = (fg_my >> 4) as usize;
                let fg_py = (fg_my & 15) as usize;
                let row_off = sy * stride;
                for sx in 0..(SCREEN_W as usize) {
                    let bg_mx = (sx as i32 + bg_sx) & 0x1FF;
                    let bg_word = self.bg1_vram[(bg_ty << 5) | ((bg_mx >> 4) as usize)];
                    let bg_code = usize::from(bg_word & 0xFFF) % bg_num;
                    let bg_col = usize::from(bg_word >> 12);
                    let bg_pen = self.bgtiles[bg_code * 256 + bg_py * 16 + (bg_mx & 15) as usize];

                    let fg_mx = (sx as i32 + fg_sx) & 0x1FF;
                    let fg_word = self.bg2_vram[(fg_ty << 5) | ((fg_mx >> 4) as usize)];
                    let fg_code = usize::from(fg_word & 0xFFF) % fg_num;
                    let fg_col = usize::from(fg_word >> 12);
                    let fg_pen = self.fgtiles[fg_code * 256 + fg_py * 16 + (fg_mx & 15) as usize];

                    let pal_idx = if bg_first {
                        if fg_pen != 15 {
                            48 * 16 + fg_col * 16 + usize::from(fg_pen)
                        } else {
                            32 * 16 + bg_col * 16 + usize::from(bg_pen)
                        }
                    } else if bg_pen != 15 {
                        32 * 16 + bg_col * 16 + usize::from(bg_pen)
                    } else {
                        48 * 16 + fg_col * 16 + usize::from(fg_pen)
                    };
                    let off = (row_off + sx) * 4;
                    rgba[off..off + 4].copy_from_slice(&self.palette[pal_idx & 0x3FF]);
                }
            }
        }

        // Bootleg sprites
        for offs in (0..0x31C).step_by(4) {
            let w0 = self.buffered_spriteram[offs];
            let w1 = self.buffered_spriteram[offs + 1];
            let w2 = self.buffered_spriteram[offs + 2];
            let w3 = self.buffered_spriteram[offs + 3];
            if w0 == 0xF100 {
                break;
            }
            if w2 != 0 {
                let mut x = i32::from(w3 & 0x1FF);
                if x > 256 {
                    x -= 512;
                }
                let raw_y = i32::from(w0 & 0x1FF);
                let y = if raw_y > 256 { (512 - raw_y) + 240 } else { 240 - raw_y };
                let flipx = (w1 & 0x4000) != 0;
                let tile = usize::from(w1 & 0x1FFF);
                let color = usize::from(w2 >> 12);
                blit_tile(
                    &mut self.fb,
                    &self.sprites,
                    16,
                    16,
                    tile,
                    x,
                    y - 1 - VIS_Y_START as i32,
                    flipx,
                    false,
                    color * 16,
                    &self.palette,
                    15,
                );
            }
        }

        for ty in 0..32usize {
            for tx in 0..32usize {
                let word = self.tx_vram[ty * 32 + tx];
                let tile = usize::from(word & 0xFFF);
                let color = usize::from(word >> 12);
                blit_tile(
                    &mut self.fb,
                    &self.chars,
                    8,
                    8,
                    tile,
                    (tx as i32) * 8,
                    (ty as i32) * 8 - VIS_Y_START as i32,
                    false,
                    false,
                    16 * 16 + color * 16,
                    &self.palette,
                    15,
                );
            }
        }
    }

    fn rebuild_palette(&mut self) {
        for (dst, &raw) in self.palette.iter_mut().zip(self.pal_ram.iter()) {
            *dst = xbgr444_to_rgba(raw);
        }
    }
}

fn merge_tokib_tiles(src: &[u8]) -> Vec<u8> {
    let mut out = src.to_vec();
    let mut temp = vec![0u8; 0x20000];
    let mut offs = 0;
    while offs + 0x20000 <= out.len() {
        temp.copy_from_slice(&out[offs..offs + 0x20000]);
        for i in 0..16 {
            out[offs + i * 0x800..offs + (i + 1) * 0x800]
                .copy_from_slice(&temp[i * 0x2000..i * 0x2000 + 0x800]);
            out[offs + 0x10000 + i * 0x800..offs + 0x10000 + (i + 1) * 0x800]
                .copy_from_slice(&temp[0x0800 + i * 0x2000..0x0800 + i * 0x2000 + 0x800]);
            out[offs + 0x08000 + i * 0x800..offs + 0x08000 + (i + 1) * 0x800]
                .copy_from_slice(&temp[0x1000 + i * 0x2000..0x1000 + i * 0x2000 + 0x800]);
            out[offs + 0x18000 + i * 0x800..offs + 0x18000 + (i + 1) * 0x800]
                .copy_from_slice(&temp[0x1800 + i * 0x2000..0x1800 + i * 0x2000 + 0x800]);
        }
        offs += 0x20000;
    }
    out
}

impl M68kBus for TokiDriver {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let a = addr & 0x00FF_FFFF;
        match a {
            0x000000..=0x05FFFF => self.rom.get(a as usize).copied().unwrap_or(0xFF),
            0x060000..=0x06D7FF => self.work_ram[(a - 0x060000) as usize],
            0x06D800..=0x06DFFF => {
                if self.variant == TokiVariant::Original {
                    let w = self.spriteram[((a - 0x06D800) >> 1) as usize];
                    if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
                } else {
                    self.work_ram[(a - 0x060000) as usize]
                }
            }
            0x06E000..=0x06E7FF => {
                let w = self.pal_ram[((a - 0x06E000) >> 1) as usize];
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0x06E800..=0x06EFFF => {
                let w = self.bg1_vram[((a - 0x06E800) >> 1) as usize];
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0x06F000..=0x06F7FF => {
                let w = self.bg2_vram[((a - 0x06F000) >> 1) as usize];
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0x06F800..=0x06FFFF => {
                let w = self.tx_vram[((a - 0x06F800) >> 1) as usize];
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0x080000..=0x08000F if self.variant == TokiVariant::Original => {
                if (a & 1) == 1 {
                    self.seibu_sound.as_ref().map_or(0xFF, |s| s.main_r(((a >> 1) & 7) as u8))
                } else {
                    0xFF
                }
            }
            0x0C0000..=0x0C000F => {
                let w = self.read_word(a & !1, _at);
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            _ => 0xFF,
        }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        let a = addr & 0x00FF_FFFE;
        match a {
            0x000000..=0x05FFFE => read_be_u16(&self.rom, a as usize),
            0x060000..=0x06D7FE => read_be_u16(&self.work_ram, (a - 0x060000) as usize),
            0x06D800..=0x06DFFE => {
                if self.variant == TokiVariant::Original {
                    self.spriteram[((a - 0x06D800) >> 1) as usize]
                } else {
                    read_be_u16(&self.work_ram, (a - 0x060000) as usize)
                }
            }
            0x06E000..=0x06E7FE => self.pal_ram[((a - 0x06E000) >> 1) as usize],
            0x06E800..=0x06EFFE => self.bg1_vram[((a - 0x06E800) >> 1) as usize],
            0x06F000..=0x06F7FE => self.bg2_vram[((a - 0x06F000) >> 1) as usize],
            0x06F800..=0x06FFFE => self.tx_vram[((a - 0x06F800) >> 1) as usize],
            0x080000..=0x08000E if self.variant == TokiVariant::Original => {
                let lo = self.seibu_sound.as_ref().map_or(0xFF, |s| s.main_r(((a >> 1) & 7) as u8));
                0xFF00 | u16::from(lo)
            }
            0x0C0000 => self.dsw,
            0x0C0002 => self.in_inputs,
            0x0C0004 => self.in_system,
            0x0C000E if self.variant == TokiVariant::Bootleg => 0xFFFF,
            _ => 0xFFFF,
        }
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let a = addr & 0x00FF_FFFF;
        match a {
            0x060000..=0x06D7FF => self.work_ram[(a - 0x060000) as usize] = val,
            0x06D800..=0x06DFFF => {
                if self.variant == TokiVariant::Original {
                    let idx = ((a - 0x06D800) >> 1) as usize;
                    if (a & 1) == 0 {
                        self.spriteram[idx] =
                            (self.spriteram[idx] & 0x00FF) | (u16::from(val) << 8);
                    } else {
                        self.spriteram[idx] = (self.spriteram[idx] & 0xFF00) | u16::from(val);
                    }
                } else {
                    self.work_ram[(a - 0x060000) as usize] = val;
                }
            }
            0x06E000..=0x06E7FF => {
                let idx = ((a - 0x06E000) >> 1) as usize;
                if (a & 1) == 0 {
                    self.pal_ram[idx] = (self.pal_ram[idx] & 0x00FF) | (u16::from(val) << 8);
                } else {
                    self.pal_ram[idx] = (self.pal_ram[idx] & 0xFF00) | u16::from(val);
                }
                self.palette[idx] = xbgr444_to_rgba(self.pal_ram[idx]);
            }
            0x06E800..=0x06EFFF => {
                let idx = ((a - 0x06E800) >> 1) as usize;
                if (a & 1) == 0 {
                    self.bg1_vram[idx] = (self.bg1_vram[idx] & 0x00FF) | (u16::from(val) << 8);
                } else {
                    self.bg1_vram[idx] = (self.bg1_vram[idx] & 0xFF00) | u16::from(val);
                }
            }
            0x06F000..=0x06F7FF => {
                let idx = ((a - 0x06F000) >> 1) as usize;
                if (a & 1) == 0 {
                    self.bg2_vram[idx] = (self.bg2_vram[idx] & 0x00FF) | (u16::from(val) << 8);
                } else {
                    self.bg2_vram[idx] = (self.bg2_vram[idx] & 0xFF00) | u16::from(val);
                }
            }
            0x06F800..=0x06FFFF => {
                let idx = ((a - 0x06F800) >> 1) as usize;
                if (a & 1) == 0 {
                    self.tx_vram[idx] = (self.tx_vram[idx] & 0x00FF) | (u16::from(val) << 8);
                } else {
                    self.tx_vram[idx] = (self.tx_vram[idx] & 0xFF00) | u16::from(val);
                }
            }
            0x07180E..=0x071E45 if self.variant == TokiVariant::Bootleg => {
                let idx = ((a - 0x07180E) >> 1) as usize;
                if idx < self.spriteram.len() {
                    if (a & 1) == 0 {
                        self.spriteram[idx] =
                            (self.spriteram[idx] & 0x00FF) | (u16::from(val) << 8);
                    } else {
                        self.spriteram[idx] = (self.spriteram[idx] & 0xFF00) | u16::from(val);
                    }
                }
            }
            0x075001 if self.variant == TokiVariant::Bootleg => {
                if let Some(ref mut bs) = self.bootleg_sound {
                    bs.write_latch(val);
                }
            }
            0x075004..=0x07500B if self.variant == TokiVariant::Bootleg => {
                let idx = ((a - 0x075004) >> 1) as usize;
                if (a & 1) == 0 {
                    self.scrollram[idx] = (self.scrollram[idx] & 0x00FF) | (u16::from(val) << 8);
                } else {
                    self.scrollram[idx] = (self.scrollram[idx] & 0xFF00) | u16::from(val);
                }
            }
            0x080000..=0x08000F if self.variant == TokiVariant::Original => {
                if (a & 1) == 1
                    && let Some(ref mut ss) = self.seibu_sound
                {
                    ss.main_w(((a >> 1) & 7) as u8, val);
                }
            }
            0x0A0000..=0x0A005F if self.variant == TokiVariant::Original => {
                let idx = ((a - 0x0A0000) >> 1) as usize;
                if (a & 1) == 0 {
                    self.scrollram[idx] = (self.scrollram[idx] & 0x00FF) | (u16::from(val) << 8);
                } else {
                    self.scrollram[idx] = (self.scrollram[idx] & 0xFF00) | u16::from(val);
                }
            }
            _ => {}
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        let a = addr & 0x00FF_FFFE;
        match a {
            0x060000..=0x06D7FE => write_be_u16(&mut self.work_ram, (a - 0x060000) as usize, val),
            0x06D800..=0x06DFFE => {
                if self.variant == TokiVariant::Original {
                    self.spriteram[((a - 0x06D800) >> 1) as usize] = val;
                } else {
                    write_be_u16(&mut self.work_ram, (a - 0x060000) as usize, val);
                }
            }
            0x06E000..=0x06E7FE => {
                let idx = ((a - 0x06E000) >> 1) as usize;
                self.pal_ram[idx] = val;
                self.palette[idx] = xbgr444_to_rgba(val);
            }
            0x06E800..=0x06EFFE => self.bg1_vram[((a - 0x06E800) >> 1) as usize] = val,
            0x06F000..=0x06F7FE => self.bg2_vram[((a - 0x06F000) >> 1) as usize] = val,
            0x06F800..=0x06FFFE => self.tx_vram[((a - 0x06F800) >> 1) as usize] = val,
            0x07180E..=0x071E44 if self.variant == TokiVariant::Bootleg => {
                let idx = ((a - 0x07180E) >> 1) as usize;
                if idx < self.spriteram.len() {
                    self.spriteram[idx] = val;
                }
            }
            0x075000 if self.variant == TokiVariant::Bootleg => {
                if let Some(ref mut bs) = self.bootleg_sound {
                    bs.write_latch(val as u8);
                }
            }
            0x075004..=0x07500A if self.variant == TokiVariant::Bootleg => {
                self.scrollram[((a - 0x075004) >> 1) as usize] = val;
            }
            0x080000..=0x08000E if self.variant == TokiVariant::Original => {
                if let Some(ref mut ss) = self.seibu_sound {
                    ss.main_w(((a >> 1) & 7) as u8, val as u8);
                }
            }
            0x0A0000..=0x0A005E if self.variant == TokiVariant::Original => {
                self.scrollram[((a - 0x0A0000) >> 1) as usize] = val;
            }
            _ => {}
        }
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if self.vbl_irq {
            match self.variant {
                TokiVariant::Original => 1,
                TokiVariant::Bootleg => 6,
            }
        } else {
            0
        }
    }

    fn acknowledge_interrupt(&mut self, _level: u8, _at: u64) -> Option<u8> {
        self.vbl_irq = false;
        None
    }
}

impl ArcadeDriver for TokiDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        match self.variant {
            TokiVariant::Original => {
                "M68000 @ 10 MHz | Z80 (SEI80BU) + YM3812 + OKI6295 | 256x224".to_owned()
            }
            TokiVariant::Bootleg => {
                "M68000 @ 10 MHz | Z80 + YM3812 + MSM5205 (Bootleg) | 256x224".to_owned()
            }
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        if let Some(ref mut ss) = self.seibu_sound {
            ss.begin_frame();
        }
        if let Some(ref mut bs) = self.bootleg_sound {
            bs.begin_frame();
        }

        let speed_pct = self.config.cpu_speed_percent.clamp(50, 200);
        // 390x258 pixels at 6 MHz (`toki.cpp` `set_raw`): frames start at VBLANK (line 240), whose
        // rising edge latches the sprites and raises the held IRQ1; neither at power on. The
        // picture is drawn at the frame's end.
        let (m68k_start, m68k_end) = crate::frame::bounds_rate(
            self.cpu.cycles(),
            u64::from(M68K_CLOCK_HZ) * u64::from(speed_pct) / 100,
            6_000_000,
            390 * TOTAL_SCANLINES as u64,
        );
        let m68k_span = m68k_end as i64 - m68k_start;
        if m68k_start >= 0 {
            self.buffered_spriteram.copy_from_slice(&self.spriteram);
            self.vbl_irq = true;
            self.cpu.invalidate_irq_cache();
        }
        let z80_clock = match self.variant {
            TokiVariant::Original => Z80_CLOCK_HZ,
            TokiVariant::Bootleg => BOOTLEG_Z80_CLOCK_HZ,
        };
        let z80_per_frame = (f64::from(z80_clock) / REFRESH_HZ) as u64;

        let mut z80_done = 0u64;

        for l in 0..TOTAL_SCANLINES {
            let line = (VIS_Y_END + l) % TOTAL_SCANLINES;
            let until = (m68k_start + m68k_span * (l as i64 + 1) / TOTAL_SCANLINES as i64) as u64;
            let mut cpu = std::mem::take(&mut self.cpu);
            cpu.run(self, until);
            self.cpu = cpu;

            if (VIS_Y_START..VIS_Y_END).contains(&line) {
                self.scanline_scroll[line - VIS_Y_START] = self.scrollram;
            }
            let z80_target = (z80_per_frame * (l as u64 + 1)) / (TOTAL_SCANLINES as u64);
            let z80_step = z80_target.saturating_sub(z80_done) as u32;
            z80_done = z80_target;
            if let Some(ref mut ss) = self.seibu_sound {
                ss.step_cycles(z80_step, render_audio);
            }
            if let Some(ref mut bs) = self.bootleg_sound {
                bs.step_cycles(z80_step, render_audio);
            }
        }
        if render_video {
            self.render_frame();
        }

        self.audio_frac += f64::from(DEFAULT_SAMPLE_RATE) / REFRESH_HZ;
        let out_frames = self.audio_frac as usize;
        self.audio_frac -= out_frames as f64;

        self.audio_out.clear();
        if render_audio && out_frames > 0 {
            self.mixer.begin_frame(out_frames);
            if let Some(ref ss) = self.seibu_sound {
                ss.mix_into(&mut self.mixer, 1.0, 1.0);
            }
            if let Some(ref bs) = self.bootleg_sound {
                bs.mix_into(&mut self.mixer);
            }
            self.audio_out.extend_from_slice(self.mixer.finish_frame(false));
        }
    }

    fn reset(&mut self) {
        self.work_ram.fill(0);
        self.spriteram.fill(0);
        self.buffered_spriteram.fill(0);
        self.pal_ram.fill(0);
        self.palette.fill([0, 0, 0, 0xFF]);
        self.bg1_vram.fill(0);
        self.bg2_vram.fill(0);
        self.tx_vram.fill(0);
        self.scrollram.fill(0);
        for sc in &mut self.scanline_scroll {
            sc.fill(0);
        }
        self.vbl_irq = false;
        let mut cpu = std::mem::take(&mut self.cpu);
        cpu.reset(self);
        self.cpu = cpu;
        if let Some(ref mut ss) = self.seibu_sound {
            ss.reset();
        }
        if let Some(ref mut bs) = self.bootleg_sound {
            bs.reset();
        }
        self.mixer.reset();
        self.audio_out.clear();
        self.audio_frac = 0.0;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        &self.audio_out
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
        let mut dsw: u16 = 0xFFDF;
        if config.free_play {
            dsw = (dsw & !0x001F) | 0x0001;
        }
        match config.difficulty {
            Difficulty::Default => {}
            Difficulty::Easiest | Difficulty::Easy => dsw = (dsw & !0x3000) | 0x2000,
            Difficulty::Normal => dsw = (dsw & !0x3000) | 0x3000,
            Difficulty::Hard => dsw = (dsw & !0x3000) | 0x1000,
            Difficulty::Hardest => dsw &= !0x3000,
        }
        self.dsw = dsw;
    }

    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.work_ram.state(io);
        state_u16_slice(&mut self.spriteram, io);
        state_u16_slice(&mut self.buffered_spriteram, io);
        state_u16_slice(&mut self.pal_ram, io);
        state_u16_slice(&mut self.bg1_vram, io);
        state_u16_slice(&mut self.bg2_vram, io);
        state_u16_slice(&mut self.tx_vram, io);
        state_u16_slice(&mut self.scrollram, io);
        self.vbl_irq.state(io);
        if let Some(ref mut ss) = self.seibu_sound {
            ss.state(io);
        }
        if let Some(ref mut bs) = self.bootleg_sound {
            bs.state(io);
        }
        self.mixer.state(io);
        self.audio_frac.state(io);
        if io.loading() {
            self.rebuild_palette();
        }
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram)
    }
}

fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(TokiDriver::new(rom_set, config)?))
}

// ---------------------------------------------------------------------------
// ROM manifests (from MAME mame0289 src/mame/seibu/toki.cpp)
// ---------------------------------------------------------------------------

const TOKI_SCREEN: ScreenSpec = ScreenSpec {
    width: SCREEN_W,
    height: SCREEN_H,
    refresh_hz: REFRESH_HZ,
    orientation: Orientation::Horizontal,
};

const TOKI_AUDIO_REGION: RomRegionDesc = RomRegionDesc {
    name: "audiocpu",
    total_size: 0x20000,
    fill_byte: 0xFF,
    entries: &[
        RomEntry {
            name: "8.m3",
            size: 0x02000,
            crc32: 0x6C87_C4C5,
            offset: 0x00000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "7.m7",
            size: 0x10000,
            crc32: 0xA679_69C4,
            offset: 0x10000,
            flags: RomFlags::NONE,
        },
    ],
};

const TOKI_CHARS_REGION: RomRegionDesc = RomRegionDesc {
    name: "chars",
    total_size: 0x20000,
    fill_byte: 0x00,
    entries: &[
        RomEntry {
            name: "1.c5",
            size: 0x10000,
            crc32: 0x8AA9_64A2,
            offset: 0x00000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "2.c3",
            size: 0x10000,
            crc32: 0x86E8_7E48,
            offset: 0x10000,
            flags: RomFlags::NONE,
        },
    ],
};

const TOKI_SPRITES_REGION: RomRegionDesc = RomRegionDesc {
    name: "sprites",
    total_size: 0x100000,
    fill_byte: 0x00,
    entries: &[
        RomEntry {
            name: "toki_obj1.c20",
            size: 0x80000,
            crc32: 0xA27A_80BA,
            offset: 0x00000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "toki_obj2.c22",
            size: 0x80000,
            crc32: 0xFA68_7718,
            offset: 0x80000,
            flags: RomFlags::NONE,
        },
    ],
};

const TOKI_BG_REGION: RomRegionDesc = RomRegionDesc {
    name: "bgtiles",
    total_size: 0x80000,
    fill_byte: 0x00,
    entries: &[RomEntry {
        name: "toki_bk1.cd8",
        size: 0x80000,
        crc32: 0xFDAA_5F4B,
        offset: 0x00000,
        flags: RomFlags::NONE,
    }],
};

const TOKI_FG_REGION: RomRegionDesc = RomRegionDesc {
    name: "fgtiles",
    total_size: 0x80000,
    fill_byte: 0x00,
    entries: &[RomEntry {
        name: "toki_bk2.ef8",
        size: 0x80000,
        crc32: 0xD86A_C664,
        offset: 0x00000,
        flags: RomFlags::NONE,
    }],
};

const TOKI_OKI_REGION: RomRegionDesc = RomRegionDesc {
    name: "oki",
    total_size: 0x40000,
    fill_byte: 0x00,
    entries: &[RomEntry {
        name: "9.m1",
        size: 0x20000,
        crc32: 0xAE7A_6B8B,
        offset: 0x00000,
        flags: RomFlags::NONE,
    }],
};

static TOKI_REGIONS: [RomRegionDesc; 7] = [
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x60000,
        fill_byte: 0xFF,
        entries: &[
            RomEntry {
                name: "6e.m10",
                size: 0x20000,
                crc32: 0x9401_5D91,
                offset: 0x00000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "4e.k10",
                size: 0x20000,
                crc32: 0x531B_D3EF,
                offset: 0x00001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "5.m12",
                size: 0x10000,
                crc32: 0xD6A8_2808,
                offset: 0x40000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "3.k12",
                size: 0x10000,
                crc32: 0xA01A_5B10,
                offset: 0x40001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    TOKI_AUDIO_REGION,
    TOKI_CHARS_REGION,
    TOKI_SPRITES_REGION,
    TOKI_BG_REGION,
    TOKI_FG_REGION,
    TOKI_OKI_REGION,
];

static TOKIA_REGIONS: [RomRegionDesc; 7] = [
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x60000,
        fill_byte: 0xFF,
        entries: &[
            RomEntry {
                name: "6.m10",
                size: 0x20000,
                crc32: 0x03D7_26B1,
                offset: 0x00000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "4c.k10",
                size: 0x20000,
                crc32: 0xB2C3_45C5,
                offset: 0x00001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "5.m12",
                size: 0x10000,
                crc32: 0xD6A8_2808,
                offset: 0x40000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "3.k12",
                size: 0x10000,
                crc32: 0xA01A_5B10,
                offset: 0x40001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    TOKI_AUDIO_REGION,
    TOKI_CHARS_REGION,
    TOKI_SPRITES_REGION,
    TOKI_BG_REGION,
    TOKI_FG_REGION,
    TOKI_OKI_REGION,
];

static TOKIU_REGIONS: [RomRegionDesc; 7] = [
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x60000,
        fill_byte: 0xFF,
        entries: &[
            RomEntry {
                name: "6b.10m",
                size: 0x20000,
                crc32: 0x3674_D9FE,
                offset: 0x00000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "14.10k",
                size: 0x20000,
                crc32: 0xBFDD_48AF,
                offset: 0x00001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "5.m12",
                size: 0x10000,
                crc32: 0xD6A8_2808,
                offset: 0x40000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "3.k12",
                size: 0x10000,
                crc32: 0xA01A_5B10,
                offset: 0x40001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    TOKI_AUDIO_REGION,
    TOKI_CHARS_REGION,
    TOKI_SPRITES_REGION,
    TOKI_BG_REGION,
    TOKI_FG_REGION,
    TOKI_OKI_REGION,
];

static TOKIUA_REGIONS: [RomRegionDesc; 7] = [
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x60000,
        fill_byte: 0xFF,
        entries: &[
            RomEntry {
                name: "6.m10",
                size: 0x20000,
                crc32: 0x03D7_26B1,
                offset: 0x00000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "4u.k10",
                size: 0x20000,
                crc32: 0xCA2F_50D9,
                offset: 0x00001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "5.m12",
                size: 0x10000,
                crc32: 0xD6A8_2808,
                offset: 0x40000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "3.k12",
                size: 0x10000,
                crc32: 0xA01A_5B10,
                offset: 0x40001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    TOKI_AUDIO_REGION,
    TOKI_CHARS_REGION,
    TOKI_SPRITES_REGION,
    TOKI_BG_REGION,
    TOKI_FG_REGION,
    TOKI_OKI_REGION,
];

static TOKIP_REGIONS: [RomRegionDesc; 7] = [
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x60000,
        fill_byte: 0xFF,
        entries: &[
            RomEntry {
                name: "6 10-m",
                size: 0x20000,
                crc32: 0x91B5_54A3,
                offset: 0x00000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "4 10-k",
                size: 0x20000,
                crc32: 0x4042_20F7,
                offset: 0x00001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "5 12-m",
                size: 0x10000,
                crc32: 0xD6A8_2808,
                offset: 0x40000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "3 12-k",
                size: 0x10000,
                crc32: 0xA01A_5B10,
                offset: 0x40001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    TOKI_AUDIO_REGION,
    RomRegionDesc {
        name: "chars",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "1 5-c",
                size: 0x10000,
                crc32: 0xFD0F_F303,
                offset: 0x00000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "2 3-c",
                size: 0x10000,
                crc32: 0x86E8_7E48,
                offset: 0x10000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "sprites",
        total_size: 0x100000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "obj 1-0.rom10",
                size: 0x20000,
                crc32: 0xA027_BD8E,
                offset: 0x00000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "obj 1-1.rom9",
                size: 0x20000,
                crc32: 0x43A7_67EA,
                offset: 0x00001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "obj 1-2.rom12",
                size: 0x20000,
                crc32: 0x1AEC_C9D8,
                offset: 0x40000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "obj 1-3.rom11",
                size: 0x20000,
                crc32: 0xD65C_0C6D,
                offset: 0x40001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "obj 2-0.rom14",
                size: 0x20000,
                crc32: 0xCEDA_CCAF,
                offset: 0x80000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "obj 2-1.rom13",
                size: 0x20000,
                crc32: 0x013F_539B,
                offset: 0x80001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "obj 2-2.rom16",
                size: 0x20000,
                crc32: 0x6A8E_6E22,
                offset: 0xC0000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "obj 2-3.rom15",
                size: 0x20000,
                crc32: 0x25D9_A16C,
                offset: 0xC0001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "bgtiles",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "back 1-0.rom5",
                size: 0x20000,
                crc32: 0xFAC7_E32F,
                offset: 0x00000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "back 1-1.rom6",
                size: 0x20000,
                crc32: 0xEE11_35D6,
                offset: 0x00001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "back 1-2.rom7",
                size: 0x20000,
                crc32: 0x78DB_8D57,
                offset: 0x40000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "back 1-3.rom8",
                size: 0x20000,
                crc32: 0xD719_DE71,
                offset: 0x40001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "fgtiles",
        total_size: 0x80000,
        fill_byte: 0x00,
        entries: &[
            RomEntry {
                name: "back 2-0.rom1",
                size: 0x20000,
                crc32: 0x949D_8025,
                offset: 0x00000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "back 2-1.rom2",
                size: 0x20000,
                crc32: 0x4B28_B4B4,
                offset: 0x00001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "back 2-2.rom3",
                size: 0x20000,
                crc32: 0x1AA9_A5CF,
                offset: 0x40000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "back 2-3.rom4",
                size: 0x20000,
                crc32: 0x6759_571F,
                offset: 0x40001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    TOKI_OKI_REGION,
];

static JUJU_REGIONS: [RomRegionDesc; 7] = [
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x60000,
        fill_byte: 0xFF,
        entries: &[
            RomEntry {
                name: "6.m10",
                size: 0x20000,
                crc32: 0x03D7_26B1,
                offset: 0x00000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "4.k10",
                size: 0x20000,
                crc32: 0x54A4_5E12,
                offset: 0x00001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "5.m12",
                size: 0x10000,
                crc32: 0xD6A8_2808,
                offset: 0x40000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "3.k12",
                size: 0x10000,
                crc32: 0xA01A_5B10,
                offset: 0x40001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    TOKI_AUDIO_REGION,
    TOKI_CHARS_REGION,
    TOKI_SPRITES_REGION,
    TOKI_BG_REGION,
    TOKI_FG_REGION,
    TOKI_OKI_REGION,
];

const TOKIB_AUDIO_REGION: RomRegionDesc = RomRegionDesc {
    name: "audiocpu",
    total_size: 0x10000,
    fill_byte: 0xFF,
    entries: &[RomEntry {
        name: "toki.e1",
        size: 0x10000,
        crc32: 0x2832_EF75,
        offset: 0x00000,
        flags: RomFlags::NONE,
    }],
};

const TOKIB_CHARS_REGION: RomRegionDesc = RomRegionDesc {
    name: "chars",
    total_size: 0x20000,
    fill_byte: 0x00,
    entries: &[
        RomEntry {
            name: "toki.e21",
            size: 0x08000,
            crc32: 0xBB8C_ACBD,
            offset: 0x00000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "toki.e13",
            size: 0x08000,
            crc32: 0x052A_D275,
            offset: 0x08000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "toki.e22",
            size: 0x08000,
            crc32: 0x04DC_DC21,
            offset: 0x10000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "toki.e7",
            size: 0x08000,
            crc32: 0x7072_9106,
            offset: 0x18000,
            flags: RomFlags::NONE,
        },
    ],
};

const TOKIB_SPRITES_REGION: RomRegionDesc = RomRegionDesc {
    name: "sprites",
    total_size: 0x100000,
    fill_byte: 0x00,
    entries: &[
        RomEntry {
            name: "toki.e26",
            size: 0x20000,
            crc32: 0xA8BA_71FC,
            offset: 0x00000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "toki.e28",
            size: 0x20000,
            crc32: 0x2978_4948,
            offset: 0x20000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "toki.e34",
            size: 0x20000,
            crc32: 0xE5F6_E19B,
            offset: 0x40000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "toki.e36",
            size: 0x20000,
            crc32: 0x96E8_DB8B,
            offset: 0x60000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "toki.e30",
            size: 0x20000,
            crc32: 0x770D_2B1B,
            offset: 0x80000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "toki.e32",
            size: 0x20000,
            crc32: 0xC289_D246,
            offset: 0xA0000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "toki.e38",
            size: 0x20000,
            crc32: 0x87F4_E7FB,
            offset: 0xC0000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "toki.e40",
            size: 0x20000,
            crc32: 0x96E8_7350,
            offset: 0xE0000,
            flags: RomFlags::NONE,
        },
    ],
};

const TOKIB_BG_REGION: RomRegionDesc = RomRegionDesc {
    name: "bgtiles",
    total_size: 0x80000,
    fill_byte: 0x00,
    entries: &[
        RomEntry {
            name: "toki.e23",
            size: 0x10000,
            crc32: 0xFEB1_3D35,
            offset: 0x00000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "toki.e24",
            size: 0x10000,
            crc32: 0x5B36_5637,
            offset: 0x10000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "toki.e15",
            size: 0x10000,
            crc32: 0x617C_32E6,
            offset: 0x20000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "toki.e16",
            size: 0x10000,
            crc32: 0x2A11_C0F0,
            offset: 0x30000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "toki.e17",
            size: 0x10000,
            crc32: 0xFBC3_D456,
            offset: 0x40000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "toki.e18",
            size: 0x10000,
            crc32: 0x4C2A_72E1,
            offset: 0x50000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "toki.e8",
            size: 0x10000,
            crc32: 0x46A1_B821,
            offset: 0x60000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "toki.e9",
            size: 0x10000,
            crc32: 0x82CE_27F6,
            offset: 0x70000,
            flags: RomFlags::NONE,
        },
    ],
};

const TOKIB_FG_REGION: RomRegionDesc = RomRegionDesc {
    name: "fgtiles",
    total_size: 0x80000,
    fill_byte: 0x00,
    entries: &[
        RomEntry {
            name: "toki.e25",
            size: 0x10000,
            crc32: 0x6302_6CAD,
            offset: 0x00000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "toki.e20",
            size: 0x10000,
            crc32: 0xA7F2_CE26,
            offset: 0x10000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "toki.e11",
            size: 0x10000,
            crc32: 0x4898_9AA0,
            offset: 0x20000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "toki.e12",
            size: 0x10000,
            crc32: 0xC2AD_9342,
            offset: 0x30000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "toki.e19",
            size: 0x10000,
            crc32: 0x6CD2_2B18,
            offset: 0x40000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "toki.e14",
            size: 0x10000,
            crc32: 0x859E_313A,
            offset: 0x50000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "toki.e10",
            size: 0x10000,
            crc32: 0xE15C_1D0F,
            offset: 0x60000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "toki.e6",
            size: 0x10000,
            crc32: 0x6F4B_878A,
            offset: 0x70000,
            flags: RomFlags::NONE,
        },
    ],
};

static TOKIB_REGIONS: [RomRegionDesc; 6] = [
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x60000,
        fill_byte: 0xFF,
        entries: &[
            RomEntry {
                name: "toki.e3",
                size: 0x20000,
                crc32: 0xAE9B_3DA4,
                offset: 0x00000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "toki.e5",
                size: 0x20000,
                crc32: 0x66A5_A1D6,
                offset: 0x00001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "tokijp.005",
                size: 0x10000,
                crc32: 0xD6A8_2808,
                offset: 0x40000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "tokijp.003",
                size: 0x10000,
                crc32: 0xA01A_5B10,
                offset: 0x40001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    TOKIB_AUDIO_REGION,
    TOKIB_CHARS_REGION,
    TOKIB_SPRITES_REGION,
    TOKIB_BG_REGION,
    TOKIB_FG_REGION,
];

static JUJUB_REGIONS: [RomRegionDesc; 6] = [
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x60000,
        fill_byte: 0xFF,
        entries: &[
            RomEntry {
                name: "jujub_playmark.e3",
                size: 0x20000,
                crc32: 0xB50C_73EC,
                offset: 0x00000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "jujub_playmark.e5",
                size: 0x20000,
                crc32: 0xB281_2942,
                offset: 0x00001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "tokijp.005",
                size: 0x10000,
                crc32: 0xD6A8_2808,
                offset: 0x40000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "tokijp.003",
                size: 0x10000,
                crc32: 0xA01A_5B10,
                offset: 0x40001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    TOKIB_AUDIO_REGION,
    TOKIB_CHARS_REGION,
    TOKIB_SPRITES_REGION,
    TOKIB_BG_REGION,
    TOKIB_FG_REGION,
];

static ROM_TOKI: RomSetDesc = RomSetDesc {
    shortname: "toki",
    parent: None,
    bios: None,
    description: "Toki (World, set 1)",
    year: "1989",
    manufacturer: "TAD Corporation",
    driver_id: DRIVER_ID,
    screen: TOKI_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &TOKI_REGIONS,
};

static ROM_TOKIA: RomSetDesc = RomSetDesc {
    shortname: "tokia",
    parent: Some("toki"),
    bios: None,
    description: "Toki (World, set 2)",
    year: "1989",
    manufacturer: "TAD Corporation",
    driver_id: DRIVER_ID,
    screen: TOKI_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &TOKIA_REGIONS,
};

static ROM_TOKIU: RomSetDesc = RomSetDesc {
    shortname: "tokiu",
    parent: Some("toki"),
    bios: None,
    description: "Toki (US, set 1)",
    year: "1989",
    manufacturer: "TAD Corporation (Fabtek license)",
    driver_id: DRIVER_ID,
    screen: TOKI_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &TOKIU_REGIONS,
};

static ROM_TOKIUA: RomSetDesc = RomSetDesc {
    shortname: "tokiua",
    parent: Some("toki"),
    bios: None,
    description: "Toki (US, set 2)",
    year: "1989",
    manufacturer: "TAD Corporation (Fabtek license)",
    driver_id: DRIVER_ID,
    screen: TOKI_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &TOKIUA_REGIONS,
};

static ROM_TOKIP: RomSetDesc = RomSetDesc {
    shortname: "tokip",
    parent: Some("toki"),
    bios: None,
    description: "Toki (US, prototype?)",
    year: "1989",
    manufacturer: "TAD Corporation (Fabtek license)",
    driver_id: DRIVER_ID,
    screen: TOKI_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &TOKIP_REGIONS,
};

static ROM_JUJU: RomSetDesc = RomSetDesc {
    shortname: "juju",
    parent: Some("toki"),
    bios: None,
    description: "JuJu Densetsu (Japan)",
    year: "1989",
    manufacturer: "TAD Corporation",
    driver_id: DRIVER_ID,
    screen: TOKI_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &JUJU_REGIONS,
};

static ROM_TOKIB: RomSetDesc = RomSetDesc {
    shortname: "tokib",
    parent: Some("toki"),
    bios: None,
    description: "Toki (Datsu bootleg)",
    year: "1990",
    manufacturer: "bootleg (Datsu)",
    driver_id: DRIVER_ID,
    screen: TOKI_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &TOKIB_REGIONS,
};

static ROM_JUJUB: RomSetDesc = RomSetDesc {
    shortname: "jujub",
    parent: Some("toki"),
    bios: None,
    description: "JuJu Densetsu (Playmark bootleg)",
    year: "1990",
    manufacturer: "bootleg (Playmark)",
    driver_id: DRIVER_ID,
    screen: TOKI_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &JUJUB_REGIONS,
};

/// All static ROM set descriptors for *Toki* / *JuJu Densetsu*.
pub const ROM_SETS: &[&RomSetDesc] = &[
    &ROM_TOKI,
    &ROM_TOKIA,
    &ROM_TOKIU,
    &ROM_TOKIUA,
    &ROM_TOKIP,
    &ROM_JUJU,
    &ROM_TOKIB,
    &ROM_JUJUB,
];
