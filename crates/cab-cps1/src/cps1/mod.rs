//! Capcom CPS-1 arcade board drivers (68000 + Z80 + YM2151 + OKI6295, CPS-B
//! per-game mappers, Kabuki Z80 decryption, and built-in QSound HLE).
//!
//! Hardware architecture, memory maps, CPS-A/CPS-B custom chip behavior, Kabuki
//! Z80 decryption, QSound HLE, and ROM set manifests are derived from audited
//! MAME `mame0289` (`src/mame/capcom/cps1.cpp`, `cps1.h`, `cps1_v.cpp`,
//! `kabuki.cpp`, and `src/devices/sound/qsoundhle.cpp/.h`, BSD-3-Clause).

pub mod config;
pub mod eeprom;
pub mod kabuki;
pub mod manifests;
pub mod qsound;
pub mod rom_layout;
pub mod video;

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{MSM6295, YM2151, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_oki6295::Oki6295;
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::cps1::config::{
    BoardVariant, DEFAULT_TEST_CONFIG, GameConfig, InputLayout, KabukiKey, SpecialInit,
    find_game_config,
};
use crate::cps1::eeprom::{Eeprom93c46, M48t35};
use crate::cps1::kabuki::KabukiTables;
use crate::cps1::manifests::{ROM_SETS, find_rom_layout};
use crate::cps1::qsound::{QSOUND_CLOCKS_PER_SAMPLE, QSOUND_MASTER_CLOCK_HZ, QSoundHle};
use crate::cps1::rom_layout::unpack_set_roms;
use crate::cps1::video::{Cps1Video, SCREEN_HEIGHT, SCREEN_WIDTH, decode_gfx_chunky};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Driver family identifier registered in `cab-drivers`.
pub const DRIVER_ID: &str = "cps1";

/// CPS-1 master pixel crystal frequency (16 MHz; pixel clock is 8 MHz).
const MASTER_CLOCK_HZ: u64 = 16_000_000;
/// Total scanlines per frame (`CPS_VTOTAL`).
const SCANLINES_PER_FRAME: u32 = 262;
/// VBlank start scanline (`CPS_VBSTART`).
const VBLANK_SCANLINE: u32 = 240;
/// Master cycles per scanline (`512` pixel clocks * 2).
const MASTER_CYCLES_PER_LINE: u64 = 1024;
/// Master cycles per frame (`262 * 1024 = 268,288` -> `59.6374 Hz`).
const MASTER_CYCLES_PER_FRAME: u64 = (SCANLINES_PER_FRAME as u64) * MASTER_CYCLES_PER_LINE;
/// Standard Z80 / YM2151 NTSC colorburst clock (3.579545 MHz).
const STD_Z80_CLOCK_HZ: u64 = 3_579_545;
/// QSound Z80 clock (8.0 MHz).
const QSOUND_Z80_CLOCK_HZ: u64 = 8_000_000;
/// QSound Z80 periodic IRQ interval (`8 MHz / 250 Hz = 32,000` T-states).
const QSOUND_IRQ_PERIOD: u64 = 32_000;
/// OKI MSM6295 input clock (`16 MHz / 4 / 4 = 1.0 MHz`).
const OKI_CLOCK_HZ: u64 = 1_000_000;

static CPS1_DRIVERS: &[DriverFactory] = &[DriverFactory {
    driver_id: DRIVER_ID,
    family_name: "Capcom CPS-1 / QSound (CPS-1.5)",
    create: create_driver,
}];

/// Returns all board driver factories provided by the Capcom CPS-1 family.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    CPS1_DRIVERS
}

/// Returns all parent and clone ROM set manifests provided by the Capcom CPS-1 family.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    ROM_SETS.to_vec()
}

/// Registry constructor for [`Cps1Board`].
///
/// # Errors
/// Returns an error if required ROM regions cannot be unpacked.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(Cps1Board::new(rom_set, config)?))
}

/// Mutable CPS-1 board state accessed by both 68000 and Z80 bus adapters.
struct Cps1State {
    cfg: &'static GameConfig,
    is_qsound: bool,
    has_eeprom: bool,
    has_m48t35: bool,
    has_rasters: bool,

    // Unpacked immutable ROMs.
    main_rom: Vec<u8>,
    gfx_chunky: Vec<u8>,
    stars_rom: Option<Vec<u8>>,
    audio_rom: Vec<u8>,
    audiorom_raw: Option<Vec<u8>>,
    kabuki: Option<KabukiTables>,
    oki_rom: Vec<u8>,
    qsound_rom: Vec<u8>,

    // Main RAM (64 KiB at 0xFF0000..=0xFFFFFF) and bootleg scratch RAM.
    main_ram: Vec<u8>,
    extra_ram: Vec<u8>, // 0xE00000..0xEFFFFF + 0xFEFF00..0xFEFFFF for sf2m10

    // Audio RAM (2 KiB for standard Z80; 2 x 4 KiB QSound shared RAM).
    z80_ram: Vec<u8>,
    qsound_ram0: Vec<u8>,
    qsound_ram1: Vec<u8>,
    audio_bank: u8,
    sound_latch: [u8; 2],

    // Video hardware (GFX RAM, CPS-A/B registers, buffered OBJ, palette).
    video: Cps1Video,

    // Sound chips.
    ym2151: Ym2151,
    oki: Oki6295,
    qsound: QSoundHle,

    // Persistent storage.
    eeprom: Eeprom93c46,
    m48t35: M48t35,

    // Interrupt latches and raster counters.
    irq_ipl1: bool,
    irq_ipl2: bool,
    /// The 68000 cycle each of `irq_ipl1` and `irq_ipl2` was raised at: a level is seen only by
    /// sample points after it (`crate::m68k::Irqs`).
    irq_at: [u64; 2],
    raster_counter: [u16; 3],
    raster_reload: [u16; 3],
    current_scanline: u16,

    // Audio catch-up cursors & per-frame sample scratch buffers.
    master_cycle: u64,
    ym_cycle: u64,
    oki_master_cycle: u64,
    qsound_sample_count: u64,
    qsound_next_irq: u64,
    qsound_irq_pending: bool,
    render_audio_now: bool,
    ym_buf: Vec<i16>,
    oki_buf: Vec<i16>,
    qsound_buf: Vec<i16>,

    // Per-frame input snapshot & Forgotten Worlds uPD4701 dials.
    input: FrameInput,
    driver_cfg: DriverConfig,
    dial_pos: [u16; 2],
    dial_start: [u16; 2],

    // Bootleg protection latches.
    sf2ceblp_prot: u16,
    pang3b4_prot: u16,
}

impl Cps1State {
    /// The IPL lines (IPL1 = level 2, IPL2 = level 4) as a 68000 sample point at `sample` sees
    /// them: a line raised at `A` from `A + 1` on.
    fn ipl_at(&self, sample: u64) -> u8 {
        (if self.irq_ipl1 && sample > self.irq_at[0] { 2 } else { 0 })
            | (if self.irq_ipl2 && sample > self.irq_at[1] { 4 } else { 0 })
    }

    /// Raises IPL `k` (0: IPL1, 1: IPL2) at 68000 cycle `at`; a raised line keeps its time.
    fn raise_ipl(&mut self, k: usize, at: u64) {
        let line = if k == 0 { &mut self.irq_ipl1 } else { &mut self.irq_ipl2 };
        if !*line {
            *line = true;
            self.irq_at[k] = at;
        }
    }

    fn reset(&mut self) {
        self.main_ram.fill(0);
        self.extra_ram.fill(0);
        self.z80_ram.fill(0);
        self.qsound_ram0.fill(0);
        self.qsound_ram1.fill(0);
        self.audio_bank = 0;
        self.sound_latch = [0; 2];
        self.video.reset();
        self.ym2151.reset();
        self.oki.reset();
        self.oki.set_pin7(true);
        self.qsound.reset();
        self.eeprom.reset_bus();
        self.irq_ipl1 = false;
        self.irq_ipl2 = false;
        self.irq_at = [0; 2];
        self.raster_counter = [0; 3];
        self.raster_reload = [0x1FF, 0x1FF, 0];
        self.current_scanline = 0;
        self.master_cycle = 0;
        self.ym_cycle = 0;
        self.oki_master_cycle = 0;
        self.qsound_sample_count = 0;
        self.qsound_next_irq = QSOUND_IRQ_PERIOD;
        self.qsound_irq_pending = false;
        self.ym_buf.clear();
        self.oki_buf.clear();
        self.qsound_buf.clear();
        self.dial_pos = [0; 2];
        self.dial_start = [0; 2];
        self.sf2ceblp_prot = 0;
        self.pang3b4_prot = 0;
    }

    fn catch_up_ym2151(&mut self, z80_at: u64) {
        if self.is_qsound {
            return;
        }
        if self.render_audio_now {
            while self.ym_cycle + 64 <= z80_at {
                self.ym_cycle += 64;
                let (l, r) = self.ym2151.step_sample();
                let mono = ((i32::from(l) + i32::from(r)) >> 1) as i16;
                self.ym_buf.push(mono);
            }
        } else if z80_at >= self.ym_cycle + 64 {
            let steps = (z80_at - self.ym_cycle) / 64;
            self.ym_cycle += steps * 64;
            self.ym2151.step_timers_only(steps as u32);
        }
    }

    fn catch_up_oki(&mut self, target_master: u64) {
        if self.is_qsound {
            return;
        }
        let step_master =
            (MASTER_CLOCK_HZ / OKI_CLOCK_HZ) * u64::from(self.oki.clocks_per_sample());
        while self.oki_master_cycle + step_master <= target_master {
            self.oki_master_cycle += step_master;
            let sample = self.oki.step_sample(&self.oki_rom);
            if self.render_audio_now {
                self.oki_buf.push(sample);
            }
        }
    }

    fn catch_up_qsound(&mut self, z80_at: u64) {
        if !self.is_qsound {
            return;
        }
        // Target QSound samples at Z80 cycle `z80_at`:
        // samples = floor(z80_at * (60 MHz / 2496) / 8 MHz) = floor(z80_at * 60_000_000 / (8_000_000 * 2496))
        let target = ((u128::from(z80_at) * u128::from(QSOUND_MASTER_CLOCK_HZ))
            / (u128::from(QSOUND_Z80_CLOCK_HZ) * u128::from(QSOUND_CLOCKS_PER_SAMPLE)))
            as u64;
        while self.qsound_sample_count < target {
            self.qsound_sample_count += 1;
            let (l, r) = self.qsound.step_sample(&self.qsound_rom);
            if self.render_audio_now {
                self.qsound_buf.push(l);
                self.qsound_buf.push(r);
            }
        }
    }

    fn update_qsound_irq(&mut self, z80_at: u64) {
        if self.is_qsound && z80_at >= self.qsound_next_irq {
            while self.qsound_next_irq <= z80_at {
                self.qsound_next_irq += QSOUND_IRQ_PERIOD;
            }
            self.qsound_irq_pending = true;
        }
    }

    fn read_in0(&self) -> u8 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut v = 0xFFu8;
        if p1.has(ArcadePad::COIN) {
            v &= !0x01;
        }
        if p2.has(ArcadePad::COIN) {
            v &= !0x02;
        }
        if p1.has(ArcadePad::SERVICE) || p2.has(ArcadePad::SERVICE) {
            v &= !0x04;
        }
        if p1.has(ArcadePad::START) {
            v &= !0x10;
        }
        if p2.has(ArcadePad::START) {
            v &= !0x20;
        }
        if self.input.service_active || p1.has(ArcadePad::TEST) {
            v &= !0x40;
        }
        v
    }

    fn read_in1(&self) -> u16 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let p3 = self.input.pads[2];
        let p4 = self.input.pads[3];
        let mut v = 0xFFFFu16;

        match self.cfg.input_layout {
            InputLayout::Quiz2P => {
                if p1.has(ArcadePad::BTN1) {
                    v &= !0x0010;
                }
                if p1.has(ArcadePad::BTN2) {
                    v &= !0x0020;
                }
                if p1.has(ArcadePad::BTN3) {
                    v &= !0x0040;
                }
                if p1.has(ArcadePad::BTN4) {
                    v &= !0x0080;
                }
                if p2.has(ArcadePad::BTN1) {
                    v &= !0x1000;
                }
                if p2.has(ArcadePad::BTN2) {
                    v &= !0x2000;
                }
                if p2.has(ArcadePad::BTN3) {
                    v &= !0x4000;
                }
                if p2.has(ArcadePad::BTN4) {
                    v &= !0x8000;
                }
            }
            InputLayout::Slammast4P => {
                if p1.has(ArcadePad::RIGHT) {
                    v &= !0x0001;
                }
                if p1.has(ArcadePad::LEFT) {
                    v &= !0x0002;
                }
                if p1.has(ArcadePad::DOWN) {
                    v &= !0x0004;
                }
                if p1.has(ArcadePad::UP) {
                    v &= !0x0008;
                }
                if p1.has(ArcadePad::BTN1) {
                    v &= !0x0010;
                }
                if p1.has(ArcadePad::BTN2) {
                    v &= !0x0020;
                }
                if p1.has(ArcadePad::BTN3) {
                    v &= !0x0040;
                }
                if p3.has(ArcadePad::BTN3) {
                    v &= !0x0080;
                }
                if p2.has(ArcadePad::RIGHT) {
                    v &= !0x0100;
                }
                if p2.has(ArcadePad::LEFT) {
                    v &= !0x0200;
                }
                if p2.has(ArcadePad::DOWN) {
                    v &= !0x0400;
                }
                if p2.has(ArcadePad::UP) {
                    v &= !0x0800;
                }
                if p2.has(ArcadePad::BTN1) {
                    v &= !0x1000;
                }
                if p2.has(ArcadePad::BTN2) {
                    v &= !0x2000;
                }
                if p2.has(ArcadePad::BTN3) {
                    v &= !0x4000;
                }
                if p4.has(ArcadePad::BTN3) {
                    v &= !0x8000;
                }
            }
            _ => {
                if p1.has(ArcadePad::RIGHT) {
                    v &= !0x0001;
                }
                if p1.has(ArcadePad::LEFT) {
                    v &= !0x0002;
                }
                if p1.has(ArcadePad::DOWN) {
                    v &= !0x0004;
                }
                if p1.has(ArcadePad::UP) {
                    v &= !0x0008;
                }
                if p1.has(ArcadePad::BTN1) {
                    v &= !0x0010;
                }
                if p1.has(ArcadePad::BTN2) {
                    v &= !0x0020;
                }
                if p1.has(ArcadePad::BTN3) {
                    v &= !0x0040;
                }
                if p2.has(ArcadePad::RIGHT) {
                    v &= !0x0100;
                }
                if p2.has(ArcadePad::LEFT) {
                    v &= !0x0200;
                }
                if p2.has(ArcadePad::DOWN) {
                    v &= !0x0400;
                }
                if p2.has(ArcadePad::UP) {
                    v &= !0x0800;
                }
                if p2.has(ArcadePad::BTN1) {
                    v &= !0x1000;
                }
                if p2.has(ArcadePad::BTN2) {
                    v &= !0x2000;
                }
                if p2.has(ArcadePad::BTN3) {
                    v &= !0x4000;
                }
            }
        }
        v
    }

    fn read_in2(&self) -> u16 {
        let mut v = 0xFFu8;
        match self.cfg.input_layout {
            InputLayout::Fight6B => {
                let p1 = self.input.pads[0];
                let p2 = self.input.pads[1];
                if p1.has(ArcadePad::BTN4) {
                    v &= !0x01;
                }
                if p1.has(ArcadePad::BTN5) {
                    v &= !0x02;
                }
                if p1.has(ArcadePad::BTN6) {
                    v &= !0x04;
                }
                if p2.has(ArcadePad::BTN4) {
                    v &= !0x10;
                }
                if p2.has(ArcadePad::BTN5) {
                    v &= !0x20;
                }
                if p2.has(ArcadePad::BTN6) {
                    v &= !0x40;
                }
            }
            InputLayout::Players3 | InputLayout::Players4 | InputLayout::Slammast4P => {
                let p3 = self.input.pads[2];
                if p3.has(ArcadePad::RIGHT) {
                    v &= !0x01;
                }
                if p3.has(ArcadePad::LEFT) {
                    v &= !0x02;
                }
                if p3.has(ArcadePad::DOWN) {
                    v &= !0x04;
                }
                if p3.has(ArcadePad::UP) {
                    v &= !0x08;
                }
                if p3.has(ArcadePad::BTN1) {
                    v &= !0x10;
                }
                if p3.has(ArcadePad::BTN2) {
                    v &= !0x20;
                }
                if p3.has(ArcadePad::COIN) {
                    v &= !0x40;
                }
                if p3.has(ArcadePad::START) {
                    v &= !0x80;
                }
            }
            _ => {}
        }
        (u16::from(v) << 8) | u16::from(v)
    }

    fn read_in3(&self) -> u16 {
        let mut v = 0xFFu8;
        if matches!(self.cfg.input_layout, InputLayout::Players4 | InputLayout::Slammast4P) {
            let p4 = self.input.pads[3];
            if p4.has(ArcadePad::RIGHT) {
                v &= !0x01;
            }
            if p4.has(ArcadePad::LEFT) {
                v &= !0x02;
            }
            if p4.has(ArcadePad::DOWN) {
                v &= !0x04;
            }
            if p4.has(ArcadePad::UP) {
                v &= !0x08;
            }
            if p4.has(ArcadePad::BTN1) {
                v &= !0x10;
            }
            if p4.has(ArcadePad::BTN2) {
                v &= !0x20;
            }
            if p4.has(ArcadePad::COIN) {
                v &= !0x40;
            }
            if p4.has(ArcadePad::START) {
                v &= !0x80;
            }
        }
        (u16::from(v) << 8) | u16::from(v)
    }

    fn read_dsw(&self, bank: usize) -> u8 {
        let mut v = self.cfg.default_dsw[bank];
        // Apply explicit DIP A/B override when non-zero (XOR flips switches from factory defaults).
        if bank == 0 && self.driver_cfg.dip_a != 0 {
            v ^= self.driver_cfg.dip_a;
        }
        if bank == 1 && self.driver_cfg.dip_b != 0 {
            v ^= self.driver_cfg.dip_b;
        }
        // Apply generic difficulty setting on DSWB bits 0..2 for standard DIP-switched games.
        if bank == 1 && !self.is_qsound && !self.has_eeprom {
            let diff_bits = match self.driver_cfg.difficulty {
                Difficulty::Default => None,
                Difficulty::Easiest => Some(0x07),
                Difficulty::Easy => Some(0x05),
                Difficulty::Normal => Some(0x04),
                Difficulty::Hard => Some(0x02),
                Difficulty::Hardest => Some(0x00),
            };
            if let Some(bits) = diff_bits {
                v = (v & !0x07) | bits;
            }
        }
        // Apply Free Play on DSWC bit 2 (standard CPS-1 Free Play switch on most boards).
        if bank == 2 && self.driver_cfg.free_play && !self.is_qsound && !self.has_eeprom {
            v &= !0x04;
        }
        v
    }

    fn read_cps_b(&self, word_off: usize) -> u16 {
        let cpsb = self.cfg.cpsb;
        let byte_off = (word_off * 2) as i16;
        if cpsb.cpsb_addr >= 0 && byte_off == cpsb.cpsb_addr {
            return cpsb.cpsb_value as u16;
        }
        if cpsb.mult_result_lo >= 0 && byte_off == cpsb.mult_result_lo {
            let f1 = u32::from(self.video.cps_b_regs[(cpsb.mult_factor1 as usize) / 2]);
            let f2 = u32::from(self.video.cps_b_regs[(cpsb.mult_factor2 as usize) / 2]);
            return (f1.wrapping_mul(f2) & 0xFFFF) as u16;
        }
        if cpsb.mult_result_hi >= 0 && byte_off == cpsb.mult_result_hi {
            let f1 = u32::from(self.video.cps_b_regs[(cpsb.mult_factor1 as usize) / 2]);
            let f2 = u32::from(self.video.cps_b_regs[(cpsb.mult_factor2 as usize) / 2]);
            return (f1.wrapping_mul(f2) >> 16) as u16;
        }
        if self.cfg.in2_addr != 0 && word_off == usize::from(self.cfg.in2_addr / 2) {
            return self.read_in2();
        }
        if self.cfg.in3_addr != 0 && word_off == usize::from(self.cfg.in3_addr / 2) {
            return self.read_in3();
        }
        if self.has_rasters {
            if word_off == 0x0E / 2 {
                return ((self.raster_counter[2] << 1) & 0x1FE)
                    | (self.video.cps_b_regs[0x0E / 2] & 1);
            }
            if word_off == 0x10 / 2 || word_off == 0x12 / 2 {
                return self.raster_counter[word_off & 1] & 0x1FF;
            }
        }
        0xFFFF
    }

    fn write_cps_b(&mut self, word_off: usize, val: u16) {
        if word_off >= 32 {
            return;
        }
        self.video.cps_b_regs[word_off] = val;
        if self.has_rasters {
            if word_off == 0x0E / 2 {
                self.raster_reload[2] = (val >> 1) & 0xFF;
            } else if word_off == 0x10 / 2 || word_off == 0x12 / 2 {
                self.raster_reload[word_off & 1] = val & 0x1FF;
                if (val & 0x8000) != 0 {
                    self.raster_counter[word_off & 1] = self.raster_reload[word_off & 1];
                }
            }
        }
    }

    fn write_cps_a_bootleg_aware(&mut self, word_off: usize, val: u16) {
        if self.cfg.variant == BoardVariant::VarthB2 {
            let forced = match word_off {
                0 => Some(0x9100),
                1 => Some(0x90C0),
                2 => Some(0x9040),
                3 => Some(0x9080),
                5 => Some(0x9000),
                _ => None,
            };
            if let Some(f) = forced {
                self.video.cps_a_regs[word_off] = f;
                if word_off == 5 {
                    self.video.build_palette(self.cfg);
                }
                return;
            }
        }
        self.video.write_cps_a(word_off, val, self.cfg);
    }

    fn write_eeprom_byte(&mut self, val: u8) {
        let di = (val & 0x01) != 0;
        let clk = (val & 0x40) != 0;
        let cs = (val & 0x80) != 0;
        self.eeprom.wire(cs, clk, di);
    }

    fn read_m68k_word(&mut self, addr: u32) -> u16 {
        let a = addr & 0x00FF_FFFE;

        // Special protection hooks mapped into ROM space.
        match self.cfg.special {
            SpecialInit::Sf2Rb if (0x20_0000..0x30_0000).contains(&a) => {
                return match (a - 0x20_0000) >> 1 {
                    0x00900 => 0x0002,
                    0x40900 => 0x0040,
                    _ => 0,
                };
            }
            SpecialInit::Sf2Rb2 if (0x20_0000..0x30_0000).contains(&a) => {
                return match (a - 0x20_0000) >> 1 {
                    0x40900 => 0x0040,
                    _ => 0,
                };
            }
            SpecialInit::Sf2Dongb if (0x18_0000..0x20_0000).contains(&a) => {
                return match (a - 0x18_0000) >> 1 {
                    0x00000 | 0x3B820 => 0x0210,
                    _ => 0,
                };
            }
            SpecialInit::Sf2Ceblp if a == 0x57_A2B0 => {
                return match self.sf2ceblp_prot {
                    0x00 => 0x1992,
                    0x04 => 0x0408,
                    _ => 0xFFFF,
                };
            }
            SpecialInit::Pang3B4 if a == 0x57_A2B0 => {
                if (self.pang3b4_prot & 0xFF) <= 7 {
                    return (self.pang3b4_prot & 0xFF) + 0x20;
                }
                if self.pang3b4_prot == 0x17 {
                    return 0x7321;
                }
                return 0xFFFF;
            }
            SpecialInit::Dinohunt => {
                if (0xF1_8000..=0xF1_9FFF).contains(&a) {
                    return 0x00FF;
                }
                if a == 0xFC_0000 {
                    return self.read_in2();
                }
            }
            _ => {}
        }

        // Main program ROM (0x000000..0x3FFFFF, or 0x000000..0x1FFFFF on QSound).
        let rom_end = if self.is_qsound { 0x20_0000 } else { 0x40_0000 };
        if a < rom_end {
            let idx = a as usize;
            if idx + 1 < self.main_rom.len() {
                return u16::from_be_bytes([self.main_rom[idx], self.main_rom[idx + 1]]);
            }
            return 0xFFFF;
        }

        // GFX RAM (0x900000..0x92FFFF).
        if (0x90_0000..=0x92_FFFF).contains(&a) {
            let word_idx = ((a - 0x90_0000) / 2) as usize;
            return self.video.gfxram[word_idx];
        }

        // Main work RAM (0xFF0000..0xFFFFFF; Ganbare maps M48T35 on low bytes).
        if a >= 0xFF_0000 {
            let off = (a - 0xFF_0000) as usize;
            let hi = self.main_ram[off];
            let lo =
                if self.has_m48t35 { self.m48t35.read(off >> 1) } else { self.main_ram[off + 1] };
            return u16::from_be_bytes([hi, lo]);
        }

        // SF2 M10 bootleg extra RAM & IN2.
        if self.cfg.variant == BoardVariant::Sf2M10 {
            if a == 0xF1_C000 {
                return self.read_in2();
            }
            if (0xFE_FF00..=0xFE_FFFF).contains(&a) {
                let off = (a - 0xFE_FF00) as usize;
                return u16::from_be_bytes([self.extra_ram[off], self.extra_ram[off + 1]]);
            }
        }

        // QSound memory-mapped regions (0xF00000..0xF1FFFF).
        if self.is_qsound {
            if (0xF0_0000..=0xF0_FFFF).contains(&a) {
                let off = ((a - 0xF0_0000) / 2) as usize;
                let byte =
                    self.audiorom_raw.as_deref().and_then(|r| r.get(off).copied()).unwrap_or(0);
                return 0xFF00 | u16::from(byte);
            }
            if (0xF1_8000..=0xF1_9FFF).contains(&a) {
                let off = ((a - 0xF1_8000) / 2) as usize;
                return 0xFF00 | u16::from(self.qsound_ram0[off & 0x0FFF]);
            }
            if a == 0xF1_C000 {
                return self.read_in2();
            }
            if a == 0xF1_C002 {
                return self.read_in3();
            }
            if a == 0xF1_C006 {
                return u16::from(self.eeprom.output());
            }
            if (0xF1_E000..=0xF1_FFFF).contains(&a) {
                let off = ((a - 0xF1_E000) / 2) as usize;
                return 0xFF00 | u16::from(self.qsound_ram1[off & 0x0FFF]);
            }
        }

        // I/O space (0x800000..0x8001FF).
        if (0x80_0000..=0x80_01FF).contains(&a) {
            return self.read_io_word(a);
        }

        0xFFFF
    }

    fn read_io_word(&self, a: u32) -> u16 {
        // SF2 M3 / Mstreet-6 bootleg custom I/O map.
        if matches!(self.cfg.variant, BoardVariant::Sf2M3 | BoardVariant::Sf2Cems6) {
            match a {
                0x80_0010 => return self.read_in1(),
                0x80_0028..=0x80_002E => {
                    let off = ((a - 0x80_0028) / 2) as usize;
                    let v = match off {
                        0 => self.read_in0(),
                        1..=3 => self.read_dsw(off - 1),
                        _ => 0xFF,
                    };
                    return (u16::from(v) << 8) | u16::from(v);
                }
                0x80_0186 => return self.read_in2(),
                0x80_0140..=0x80_017E => return self.read_cps_b(((a - 0x80_0140) / 2) as usize),
                _ => return 0xFFFF,
            }
        }

        // Pang! 3 EEPROM port overlaps CPS-B at 0x80017A.
        if a == 0x80_017A && matches!(self.cfg.special, SpecialInit::Pang3 | SpecialInit::Pang3B) {
            return u16::from(self.eeprom.output());
        }
        if a == 0x80_017A && self.cfg.special == SpecialInit::Pang3B4 {
            return 0xFFFF;
        }

        // SF2 rev E remaps CPS-B to 0x8001C0..0x8001FF; Thunder mirrors it there.
        if (0x80_01C0..=0x80_01FE).contains(&a)
            && matches!(self.cfg.special, SpecialInit::Sf2Ee | SpecialInit::Sf2Thndr)
        {
            return self.read_cps_b(((a - 0x80_01C0) / 2) as usize);
        }

        // Forgotten Worlds NEC uPD4701AC rotary dials.
        if self.cfg.variant == BoardVariant::Forgottn {
            match a {
                0x80_0052 => {
                    let d = self.dial_pos[0].wrapping_sub(self.dial_start[0]) & 0x0FFF;
                    return 0xFF00 | (d & 0xFF);
                }
                0x80_0054 => {
                    let d = self.dial_pos[0].wrapping_sub(self.dial_start[0]) & 0x0FFF;
                    return 0xFF00 | ((d >> 8) & 0x0F);
                }
                0x80_005A => {
                    let d = self.dial_pos[1].wrapping_sub(self.dial_start[1]) & 0x0FFF;
                    return 0xFF00 | (d & 0xFF);
                }
                0x80_005C => {
                    let d = self.dial_pos[1].wrapping_sub(self.dial_start[1]) & 0x0FFF;
                    return 0xFF00 | ((d >> 8) & 0x0F);
                }
                _ => {}
            }
        }

        match a {
            0x80_0000..=0x80_0006 => self.read_in1(),
            0x80_0018..=0x80_001E => {
                let off = ((a - 0x80_0018) / 2) as usize;
                let v = match off {
                    0 => self.read_in0(),
                    1..=3 => self.read_dsw(off - 1),
                    _ => 0xFF,
                };
                let hack_dsw =
                    matches!(self.cfg.special, SpecialInit::Sf2Hack | SpecialInit::Sf2Rk)
                        || matches!(self.cfg.variant, BoardVariant::Sf2M10 | BoardVariant::VarthB2);
                if hack_dsw {
                    (u16::from(v) << 8) | u16::from(v)
                } else {
                    (u16::from(v) << 8) | 0x00FF
                }
            }
            0x80_0140..=0x80_017E if self.cfg.special != SpecialInit::Sf2Ee => {
                self.read_cps_b(((a - 0x80_0140) / 2) as usize)
            }
            _ => 0xFFFF,
        }
    }

    fn write_m68k_word(&mut self, addr: u32, val: u16, mask: u16) {
        let a = addr & 0x00FF_FFFE;

        // Bootleg protection write ports.
        if a == 0x57_62B0 {
            match self.cfg.special {
                SpecialInit::Sf2Ceblp => {
                    self.sf2ceblp_prot = val;
                    return;
                }
                SpecialInit::Pang3B4 => {
                    self.pang3b4_prot = val;
                    return;
                }
                _ => {}
            }
        }

        // GFX RAM (0x900000..0x92FFFF).
        if (0x90_0000..=0x92_FFFF).contains(&a) {
            let word_idx = ((a - 0x90_0000) / 2) as usize;
            let cur = self.video.gfxram[word_idx];
            self.video.gfxram[word_idx] = (cur & !mask) | (val & mask);
            return;
        }

        // Main work RAM (0xFF0000..0xFFFFFF).
        if a >= 0xFF_0000 {
            let off = (a - 0xFF_0000) as usize;
            if (mask & 0xFF00) != 0 {
                self.main_ram[off] = (val >> 8) as u8;
            }
            if (mask & 0x00FF) != 0 {
                self.main_ram[off + 1] = val as u8;
                if self.has_m48t35 {
                    self.m48t35.write(off >> 1, val as u8);
                }
            }
            return;
        }

        // SF2 M10 bootleg extra stack RAM.
        if self.cfg.variant == BoardVariant::Sf2M10 && (0xFE_FF00..=0xFE_FFFF).contains(&a) {
            let off = (a - 0xFE_FF00) as usize;
            if (mask & 0xFF00) != 0 {
                self.extra_ram[off] = (val >> 8) as u8;
            }
            if (mask & 0x00FF) != 0 {
                self.extra_ram[off + 1] = val as u8;
            }
            return;
        }

        // QSound memory-mapped regions.
        if self.is_qsound {
            if (0xF1_8000..=0xF1_9FFF).contains(&a) {
                if (mask & 0x00FF) != 0 {
                    let off = ((a - 0xF1_8000) / 2) as usize;
                    self.qsound_ram0[off & 0x0FFF] = val as u8;
                }
                return;
            }
            if a == 0xF1_C006 {
                if (mask & 0x00FF) != 0 {
                    self.write_eeprom_byte(val as u8);
                }
                return;
            }
            if (0xF1_E000..=0xF1_FFFF).contains(&a) {
                if (mask & 0x00FF) != 0 {
                    let off = ((a - 0xF1_E000) / 2) as usize;
                    self.qsound_ram1[off & 0x0FFF] = val as u8;
                }
                return;
            }
        }

        // I/O space (0x800000..0x8001FF).
        if (0x80_0000..=0x80_01FF).contains(&a) {
            self.write_io_word(a, val, mask);
        }
    }

    fn write_io_word(&mut self, a: u32, val: u16, mask: u16) {
        // Forgotten Worlds dial counter reset pulses.
        if self.cfg.variant == BoardVariant::Forgottn {
            if a == 0x80_0040 && (mask & 0x00FF) != 0 {
                self.dial_start[0] = self.dial_pos[0];
                return;
            }
            if a == 0x80_0048 && (mask & 0x00FF) != 0 {
                self.dial_start[1] = self.dial_pos[1];
                return;
            }
        }

        // Pang! 3 EEPROM write at 0x80017A/0x80017B.
        if a == 0x80_017A && matches!(self.cfg.special, SpecialInit::Pang3 | SpecialInit::Pang3B) {
            if (mask & 0x00FF) != 0 {
                self.write_eeprom_byte(val as u8);
            }
            return;
        }
        if a == 0x80_017A && self.cfg.special == SpecialInit::Pang3B4 {
            return;
        }

        // SF2 M3 / Mstreet-6 bootleg alternate write map.
        if matches!(self.cfg.variant, BoardVariant::Sf2M3 | BoardVariant::Sf2Cems6) {
            match a {
                0x80_0190..=0x80_0196 => {
                    self.sound_latch[0] =
                        if (mask & 0x00FF) != 0 { val as u8 } else { (val >> 8) as u8 };
                    return;
                }
                0x80_0198..=0x80_019E => {
                    if (mask & 0x00FF) != 0 {
                        self.sound_latch[1] = val as u8;
                    }
                    return;
                }
                0x80_01A0..=0x80_01C2 => {
                    let word_off = ((a - 0x80_01A0) / 2) as usize;
                    let cur = self.video.cps_a_regs[word_off];
                    let merged = (cur & !mask) | (val & mask);
                    self.write_cps_a_bootleg_aware(word_off, merged);
                    return;
                }
                0x80_01C4 => {
                    let cur = self.video.cps_b_regs[0x0A];
                    let merged = (cur & !mask) | (val & mask);
                    self.write_cps_b(0x0A, merged);
                    return;
                }
                _ => {}
            }
        }

        // SF2 M10 mirror at 0x8001A2..0x8001B3.
        if self.cfg.variant == BoardVariant::Sf2M10 && (0x80_01A2..=0x80_01B2).contains(&a) {
            let word_off = ((a - 0x80_01A2) / 2) as usize;
            let cur = self.video.cps_a_regs[word_off];
            let merged = (cur & !mask) | (val & mask);
            self.write_cps_a_bootleg_aware(word_off, merged);
            return;
        }

        // SF2 rev E / Thunder alternate CPS-B at 0x8001C0..0x8001FE.
        if (0x80_01C0..=0x80_01FE).contains(&a)
            && matches!(self.cfg.special, SpecialInit::Sf2Ee | SpecialInit::Sf2Thndr)
        {
            let word_off = ((a - 0x80_01C0) / 2) as usize;
            let cur = self.video.cps_b_regs[word_off];
            let merged = (cur & !mask) | (val & mask);
            self.write_cps_b(word_off, merged);
            return;
        }

        match a {
            0x80_0100..=0x80_013E => {
                let word_off = ((a - 0x80_0100) / 2) as usize;
                let cur = self.video.cps_a_regs[word_off];
                let merged = (cur & !mask) | (val & mask);
                self.write_cps_a_bootleg_aware(word_off, merged);
            }
            0x80_0140..=0x80_017E if self.cfg.special != SpecialInit::Sf2Ee => {
                let word_off = ((a - 0x80_0140) / 2) as usize;
                let cur = self.video.cps_b_regs[word_off];
                let merged = (cur & !mask) | (val & mask);
                self.write_cps_b(word_off, merged);
            }
            0x80_0180..=0x80_0186 if !self.is_qsound => {
                self.sound_latch[0] =
                    if (mask & 0x00FF) != 0 { val as u8 } else { (val >> 8) as u8 };
            }
            0x80_0188..=0x80_018E if !self.is_qsound && (mask & 0x00FF) != 0 => {
                self.sound_latch[1] = val as u8;
            }
            _ => {}
        }
    }
}

/// 68000 bus adapter borrowing [`Cps1State`].
struct M68kBusView<'a>(&'a mut Cps1State);

impl M68kBus for M68kBusView<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let word = self.0.read_m68k_word(addr & !1);
        if (addr & 1) == 0 { (word >> 8) as u8 } else { word as u8 }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.0.read_m68k_word(addr)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        if (addr & 1) == 0 {
            self.0.write_m68k_word(addr & !1, u16::from(val) << 8, 0xFF00);
        } else {
            self.0.write_m68k_word(addr & !1, u16::from(val), 0x00FF);
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.0.write_m68k_word(addr, val, 0xFFFF);
    }

    fn ipl(&mut self, at: u64) -> u8 {
        self.0.ipl_at(at.saturating_sub(4))
    }

    fn ipl_sampled(&mut self, sample: u64, _at: u64) -> u8 {
        self.0.ipl_at(sample)
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        let lines = [self.0.irq_ipl1, self.0.irq_ipl2];
        (0..2)
            .filter(|&k| lines[k])
            .map(|k| (self.0.irq_at[k] + 5).max(at))
            .min()
            .unwrap_or(u64::MAX)
    }

    fn acknowledge_interrupt(&mut self, _level: u8, _at: u64) -> Option<u8> {
        self.0.irq_ipl1 = false;
        self.0.irq_ipl2 = false;
        None
    }

    #[inline(always)]
    fn write_may_affect_ipl(&self, _addr: u32) -> bool {
        false
    }

    #[inline(always)]
    fn read_is_pure(&self, addr: u32) -> bool {
        let a = addr & 0x00FF_FFFF;
        let rom_end = if self.0.is_qsound { 0x20_0000 } else { 0x40_0000 };
        a < rom_end
            || (0x90_0000..=0x92_FFFF).contains(&a)
            || (a >= 0xFF_0000 && !self.0.has_m48t35)
    }
}

/// Z80 bus adapter borrowing [`Cps1State`] for both standard CPS-1 and QSound boards.
struct Z80BusView<'a> {
    st: &'a mut Cps1State,
    slice_master_cycle: u64,
}

impl Z80Bus for Z80BusView<'_> {
    fn fetch(&mut self, address: u16, _at: u64) -> u8 {
        if address < 0x8000 {
            if let Some(ref kab) = self.st.kabuki {
                return kab.opcodes[usize::from(address)];
            }
            return self.st.audio_rom.get(usize::from(address)).copied().unwrap_or(0xFF);
        }
        self.read(address, _at)
    }

    fn read(&mut self, address: u16, at: u64) -> u8 {
        if self.st.is_qsound {
            match address {
                0x0000..=0x7FFF => {
                    if let Some(ref kab) = self.st.kabuki {
                        kab.data[usize::from(address)]
                    } else {
                        self.st.audio_rom.get(usize::from(address)).copied().unwrap_or(0xFF)
                    }
                }
                0x8000..=0xBFFF => {
                    let bank_off = 0x10000 + usize::from(self.st.audio_bank) * 0x4000;
                    let idx = bank_off + usize::from(address - 0x8000);
                    self.st.audio_rom.get(idx).copied().unwrap_or(0xFF)
                }
                0xC000..=0xCFFF => self.st.qsound_ram0[usize::from(address - 0xC000)],
                0xD007 => {
                    self.st.catch_up_qsound(at);
                    self.st.qsound.read_status()
                }
                0xF000..=0xFFFF => self.st.qsound_ram1[usize::from(address - 0xF000)],
                _ => 0xFF,
            }
        } else {
            match address {
                0x0000..=0x7FFF => {
                    self.st.audio_rom.get(usize::from(address)).copied().unwrap_or(0xFF)
                }
                0x8000..=0xBFFF => {
                    let bank_off = 0x10000 + usize::from(self.st.audio_bank & 1) * 0x4000;
                    let idx = bank_off + usize::from(address - 0x8000);
                    self.st.audio_rom.get(idx).copied().unwrap_or(0xFF)
                }
                0xD000..=0xD7FF => self.st.z80_ram[usize::from(address - 0xD000)],
                0xF000..=0xF001 => {
                    self.st.catch_up_ym2151(at);
                    self.st.ym2151.read_port((address & 1) as u8)
                }
                0xF002 => {
                    self.st.catch_up_oki(self.slice_master_cycle);
                    self.st.oki.read_status()
                }
                0xF008 => self.st.sound_latch[0],
                0xF00A => self.st.sound_latch[1],
                _ => 0xFF,
            }
        }
    }

    fn write(&mut self, address: u16, value: u8, at: u64) {
        if self.st.is_qsound {
            match address {
                0xC000..=0xCFFF => self.st.qsound_ram0[usize::from(address - 0xC000)] = value,
                0xD000..=0xD002 => {
                    if address == 0xD002 {
                        self.st.catch_up_qsound(at);
                    }
                    self.st.qsound.write((address - 0xD000) as u8, value);
                }
                0xD003 => {
                    let mut bank = value & 0x0F;
                    if 0x10000 + usize::from(bank) * 0x4000 >= self.st.audio_rom.len() {
                        bank = 0;
                    }
                    self.st.audio_bank = bank;
                }
                0xF000..=0xFFFF => self.st.qsound_ram1[usize::from(address - 0xF000)] = value,
                _ => {}
            }
        } else {
            match address {
                0xD000..=0xD7FF => self.st.z80_ram[usize::from(address - 0xD000)] = value,
                0xF000..=0xF001 => {
                    self.st.catch_up_ym2151(at);
                    self.st.ym2151.write_port((address & 1) as u8, value);
                }
                0xF002 => {
                    self.st.catch_up_oki(self.slice_master_cycle);
                    self.st.oki.write(value, &self.st.oki_rom);
                }
                0xF004 => {
                    self.st.audio_bank = value & 1;
                }
                0xF006 => {
                    self.st.catch_up_oki(self.slice_master_cycle);
                    self.st.oki.set_pin7((value & 1) != 0);
                }
                _ => {}
            }
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, at: u64) -> bool {
        if self.st.is_qsound {
            self.st.update_qsound_irq(at);
            self.st.qsound_irq_pending
        } else {
            self.st.catch_up_ym2151(at);
            self.st.ym2151.irq()
        }
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.st.is_qsound {
            if self.st.qsound_irq_pending { at } else { self.st.qsound_next_irq }
        } else if self.st.ym2151.irq() {
            at
        } else {
            // Re-check YM2151 timers every 64 T-states (one FM sample).
            (at / 64 + 1) * 64
        }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        if self.st.is_qsound {
            self.st.qsound_irq_pending = false;
        }
        0xFF
    }
}

/// Complete Capcom CPS-1 / CPS-1.5 (QSound) arcade board driver.
pub struct Cps1Board {
    desc: &'static RomSetDesc,
    m68k: M68kCpu,
    z80: Z80Cpu,
    state: Cps1State,
    fb: Framebuffer,
    mixer: AudioMixer,
    frame_count: u64,
    m68k_clock_hz: u64,
    z80_clock_hz: u64,
    cpu_speed_percent: u32,
    audio_sample_rem: u64,
}

impl Cps1Board {
    /// Constructs a CPS-1 board driver from a validated [`LoadedRomSet`].
    ///
    /// # Errors
    /// Returns an error if required ROM regions (`maincpu`, `gfx`) are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let cfg = find_game_config(rom_set.desc.shortname).unwrap_or(&DEFAULT_TEST_CONFIG);

        let mut unpacked = if let Some(layout) = find_rom_layout(rom_set.desc.shortname) {
            unpack_set_roms(rom_set, layout)?
        } else {
            rom_layout::UnpackedCps1Roms {
                maincpu: rom_set.require_region("maincpu")?.to_vec(),
                gfx: rom_set.require_region("gfx")?.to_vec(),
                stars: rom_set.region("stars").map(<[u8]>::to_vec),
                audiocpu: rom_set.region("audiocpu").unwrap_or(&[]).to_vec(),
                audiorom_raw: None,
                oki: rom_set.region("oki").unwrap_or(&[]).to_vec(),
                qsound: rom_set.region("qsound").unwrap_or(&[]).to_vec(),
                user2: None,
            }
        };

        // Apply per-game ROM decryption/unscrambling transforms from audited MAME cps1.cpp.
        match cfg.special {
            SpecialInit::Pang3 => decrypt_pang3_maincpu(&mut unpacked.maincpu),
            SpecialInit::Sf2Rk => descramble_sf2rk_gfx(&mut unpacked.gfx),
            SpecialInit::Sf2M8 => {
                if let Some(ref u2) = unpacked.user2 {
                    unscramble_sf2m8_gfx(&mut unpacked.gfx, u2);
                }
            }
            _ => {}
        }

        let is_qsound = cfg.variant == BoardVariant::QSound;
        let has_eeprom = matches!(
            cfg.variant,
            BoardVariant::QSound | BoardVariant::Pang3 | BoardVariant::Wofhfh
        ) && cfg.special != SpecialInit::Pang3B4;
        let eeprom_16bit = cfg.variant == BoardVariant::Pang3;
        let has_m48t35 = cfg.variant == BoardVariant::Ganbare;
        let has_rasters = cfg.variant == BoardVariant::Ganbare;

        let kabuki = if is_qsound && cfg.kabuki != KabukiKey::None {
            kabuki::decode_cps1(&unpacked.audiocpu, cfg.kabuki)
        } else {
            None
        };

        let m68k_clock_hz = match cfg.variant {
            BoardVariant::Std10MHz
            | BoardVariant::Forgottn
            | BoardVariant::Ganbare
            | BoardVariant::Sf2Cems6 => 10_000_000,
            BoardVariant::Std12MHz
            | BoardVariant::QSound
            | BoardVariant::Pang3
            | BoardVariant::Wofhfh
            | BoardVariant::Sf2M3
            | BoardVariant::Sf2M10
            | BoardVariant::VarthB2 => 12_000_000,
        };
        let z80_clock_hz = if is_qsound { QSOUND_Z80_CLOCK_HZ } else { STD_Z80_CLOCK_HZ };

        let gfx_chunky = decode_gfx_chunky(&unpacked.gfx);
        let extra_ram =
            if cfg.variant == BoardVariant::Sf2M10 { vec![0u8; 0x100] } else { Vec::new() };

        let state = Cps1State {
            cfg,
            is_qsound,
            has_eeprom,
            has_m48t35,
            has_rasters,
            main_rom: unpacked.maincpu,
            gfx_chunky,
            stars_rom: unpacked.stars,
            audio_rom: unpacked.audiocpu,
            audiorom_raw: unpacked.audiorom_raw,
            kabuki,
            oki_rom: unpacked.oki,
            qsound_rom: unpacked.qsound,
            main_ram: vec![0u8; 0x10000],
            extra_ram,
            z80_ram: vec![0u8; 0x0800],
            qsound_ram0: vec![0u8; 0x1000],
            qsound_ram1: vec![0u8; 0x1000],
            audio_bank: 0,
            sound_latch: [0; 2],
            video: Cps1Video::new(),
            ym2151: Ym2151::new(),
            oki: Oki6295::new(true),
            qsound: QSoundHle::new(),
            eeprom: Eeprom93c46::new(eeprom_16bit),
            m48t35: M48t35::new(),
            irq_ipl1: false,
            irq_ipl2: false,
            irq_at: [0; 2],
            raster_counter: [0; 3],
            raster_reload: [0x1FF, 0x1FF, 0],
            current_scanline: 0,
            master_cycle: 0,
            ym_cycle: 0,
            oki_master_cycle: 0,
            qsound_sample_count: 0,
            qsound_next_irq: QSOUND_IRQ_PERIOD,
            qsound_irq_pending: false,
            render_audio_now: true,
            ym_buf: Vec::with_capacity(1024),
            oki_buf: Vec::with_capacity(256),
            qsound_buf: Vec::with_capacity(1024),
            input: FrameInput::default(),
            driver_cfg: *config,
            dial_pos: [0; 2],
            dial_start: [0; 2],
            sf2ceblp_prot: 0,
            pang3b4_prot: 0,
        };

        let mut board = Self {
            desc: rom_set.desc,
            m68k: M68kCpu::new(),
            z80: crate::z80::power_on(),
            state,
            fb: Framebuffer::new(SCREEN_WIDTH, SCREEN_HEIGHT),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            frame_count: 0,
            m68k_clock_hz,
            z80_clock_hz,
            cpu_speed_percent: config.cpu_speed_percent.clamp(50, 400),
            audio_sample_rem: 0,
        };
        board.reset();
        Ok(board)
    }

    fn update_dials(&mut self, input: &FrameInput) {
        if self.state.cfg.variant != BoardVariant::Forgottn {
            return;
        }
        // P1 dial: analog X axis, pointer delta, or BTN2 (CCW) / BTN3 (CW).
        let mut d0 = (i32::from(input.axes[0][0]) / 2048) + (input.pointer.dx * 128.0) as i32;
        if input.pads[0].has(ArcadePad::BTN2) {
            d0 -= 12;
        }
        if input.pads[0].has(ArcadePad::BTN3) {
            d0 += 12;
        }
        self.state.dial_pos[0] = self.state.dial_pos[0].wrapping_add(d0 as u16) & 0x0FFF;

        // P2 dial: analog X axis or BTN2 (CCW) / BTN3 (CW).
        let mut d1 = i32::from(input.axes[1][0]) / 2048;
        if input.pads[1].has(ArcadePad::BTN2) {
            d1 -= 12;
        }
        if input.pads[1].has(ArcadePad::BTN3) {
            d1 += 12;
        }
        self.state.dial_pos[1] = self.state.dial_pos[1].wrapping_add(d1 as u16) & 0x0FFF;
    }

    #[inline]
    fn target_m68k_cycles(&self, master_cycle: u64) -> u64 {
        let base = (u128::from(master_cycle) * u128::from(self.m68k_clock_hz))
            / u128::from(MASTER_CLOCK_HZ);
        if self.cpu_speed_percent == 100 {
            base as u64
        } else {
            ((base * u128::from(self.cpu_speed_percent)) / 100) as u64
        }
    }

    #[inline]
    fn target_z80_cycles(&self, master_cycle: u64) -> u64 {
        ((u128::from(master_cycle) * u128::from(self.z80_clock_hz)) / u128::from(MASTER_CLOCK_HZ))
            as u64
    }
}

/// Decrypts Pang! 3 main CPU ROM (`0x80000..0x100000` low byte Mach215 PLD cipher, MAME `cps1.cpp`).
fn decrypt_pang3_maincpu(rom: &mut [u8]) {
    let end = rom.len().min(0x10_0000);
    let mut addr = 0x8_0000usize;
    while addr + 1 < end {
        let src = rom[addr + 1];
        let mut dst = 0u8;
        if (src & 0x01) != 0 {
            dst ^= 0x04;
        }
        if (src & 0x02) != 0 {
            dst ^= 0x21;
        }
        if (src & 0x04) != 0 {
            dst ^= 0x01;
        }
        if (src & 0x08) == 0 {
            dst ^= 0x50;
        }
        if (src & 0x10) != 0 {
            dst ^= 0x40;
        }
        if (src & 0x20) != 0 {
            dst ^= 0x06;
        }
        if (src & 0x40) != 0 {
            dst ^= 0x08;
        }
        if (src & 0x80) == 0 {
            dst ^= 0x88;
        }
        rom[addr + 1] = dst;
        addr += 2;
    }
}

/// Descrambles `sf2rk` GFX ROM bytes (`bitswap(x, 0,6,5,4,3,2,1,7)`, MAME `cps1.cpp`).
fn descramble_sf2rk_gfx(gfx: &mut [u8]) {
    let swap = |x: u8| -> u8 { ((x & 0x01) << 7) | (x & 0x7E) | ((x & 0x80) >> 7) };
    let end1 = gfx.len().min(0x40_0000);
    for b in &mut gfx[..end1] {
        *b = swap(*b);
    }
    if gfx.len() > 0x48_0000 {
        let end2 = gfx.len().min(0x60_0000);
        for b in &mut gfx[0x48_0000..end2] {
            *b = swap(*b);
        }
    }
}

/// Unscrambles `sf2m8` extra GFX ROM region from `user2` (MAME `cps1.cpp`).
fn unscramble_sf2m8_gfx(gfx: &mut [u8], user2: &[u8]) {
    if gfx.len() < 0x60_0000 || user2.len() < 0x20_0000 {
        return;
    }
    let mut dst = 0x48_0000usize;
    let mut j = 0x2_0000usize;
    while j < 0x8_0000 && dst + 8 <= gfx.len() {
        gfx[dst] = user2[j];
        gfx[dst + 1] = user2[j | 0x10_0000];
        gfx[dst + 2] = user2[j | 0x00_0001];
        gfx[dst + 3] = user2[j | 0x10_0001];
        gfx[dst + 4] = user2[j | 0x08_0000];
        gfx[dst + 5] = user2[j | 0x18_0000];
        gfx[dst + 6] = user2[j | 0x08_0001];
        gfx[dst + 7] = user2[j | 0x18_0001];
        dst += 8;
        j += 2;
    }
}

impl ArcadeDriver for Cps1Board {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        let mhz = self.m68k_clock_hz / 1_000_000;
        if self.state.is_qsound {
            format!("Capcom CPS-1.5 QSound (68000 {mhz} MHz + Kabuki Z80 8 MHz + QSound HLE)")
        } else {
            format!("Capcom CPS-1 (68000 {mhz} MHz + Z80 3.58 MHz + YM2151 + OKI6295)")
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.input = *input;
        self.state.render_audio_now = render_audio;
        self.state.ym_buf.clear();
        self.state.oki_buf.clear();
        self.state.qsound_buf.clear();
        self.update_dials(input);

        if self.state.has_m48t35 {
            self.state.m48t35.tick_frame();
        }

        let has_audio_cpu = !self.state.audio_rom.is_empty();

        // The frame starts at VBLANK (scanline 240); see `crate::frame`.
        if self.state.master_cycle > 0 {
            self.state.video.latch_objram(self.state.cfg);
            let at = self.target_m68k_cycles(self.state.master_cycle) - 1;
            self.state.raise_ipl(0, at);
            self.m68k.invalidate_irq_cache();
        }
        for step in 0..SCANLINES_PER_FRAME {
            let line = (VBLANK_SCANLINE + step) % SCANLINES_PER_FRAME;
            self.state.current_scanline = line as u16;

            // Raster counter update for CPS-B-21 boards with raster IRQ enabled (ganbare).
            if self.state.has_rasters {
                let mut raster_fire = false;
                for i in 0..2 {
                    if line == 0 {
                        self.state.raster_counter[i] = self.state.raster_reload[i];
                    } else {
                        self.state.raster_counter[i] =
                            self.state.raster_counter[i].wrapping_sub(1) & 0x1FF;
                    }
                    if self.state.raster_counter[i] == 0 {
                        raster_fire = true;
                    }
                }
                self.state.raster_counter[2] = self.state.raster_reload[2];
                if raster_fire {
                    let at = self.target_m68k_cycles(self.state.master_cycle).saturating_sub(1);
                    self.state.raise_ipl(1, at);
                    self.m68k.invalidate_irq_cache();
                }
            }

            let next_master = self.state.master_cycle + MASTER_CYCLES_PER_LINE;
            // The next line's events fall just below its first cycle (`crate::frame`).
            let m68k_until = self.target_m68k_cycles(next_master) - 1;
            if self.m68k.cycles() < m68k_until {
                let mut bus = M68kBusView(&mut self.state);
                crate::trace::run_m68k(&mut self.m68k, &mut bus, m68k_until, |_| true);
            }

            if has_audio_cpu {
                let z80_until = self.target_z80_cycles(next_master);
                if self.z80.cycles() < z80_until {
                    let mut zbus =
                        Z80BusView { st: &mut self.state, slice_master_cycle: next_master };
                    self.z80.run(&mut zbus, z80_until);
                }
            }

            self.state.master_cycle = next_master;
        }
        if render_video {
            self.state.video.render_frame(
                &mut self.fb,
                &self.state.gfx_chunky,
                self.state.stars_rom.as_deref(),
                self.state.cfg,
                self.frame_count,
            );
        }

        // Flush sound chips cleanly to the exact frame boundary.
        let end_z80 = self.target_z80_cycles(self.state.master_cycle);
        if self.state.is_qsound {
            self.state.catch_up_qsound(end_z80);
        } else {
            self.state.catch_up_ym2151(end_z80);
            self.state.catch_up_oki(self.state.master_cycle);
        }

        // Resample and mix into 44.1 kHz stereo output.
        self.audio_sample_rem += u64::from(DEFAULT_SAMPLE_RATE) * MASTER_CYCLES_PER_FRAME;
        let out_frames = (self.audio_sample_rem / MASTER_CLOCK_HZ) as usize;
        self.audio_sample_rem %= MASTER_CLOCK_HZ;

        if render_audio {
            self.mixer.begin_frame(out_frames);
            if self.state.is_qsound {
                self.mixer.mix_resampled_stereo(&self.state.qsound_buf, 256);
            } else {
                // MAME's routes: 0.35 for each side of the YM2151 (here their mean) and 0.30.
                self.mixer.mix_resampled_mono(&self.state.ym_buf, route(0.35 * 2.0, YM2151));
                self.mixer.mix_resampled_mono(&self.state.oki_buf, route(0.30, MSM6295));
            }
            let _ = self.mixer.finish_frame(false);
        }

        self.frame_count = self.frame_count.wrapping_add(1);
    }

    fn reset(&mut self) {
        self.state.reset();
        self.m68k = M68kCpu::new();
        {
            let mut bus = M68kBusView(&mut self.state);
            crate::m68k::reset(&mut self.m68k, &mut bus);
        }
        self.z80 = crate::z80::power_on();
        self.z80.reset();
        self.mixer.reset();
        self.frame_count = 0;
        self.audio_sample_rem = 0;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.state.driver_cfg = *config;
        self.cpu_speed_percent = config.cpu_speed_percent.clamp(50, 400);
    }

    fn fast_boot_frames(&self) -> usize {
        120
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"CPS1", 2, |io, v| {
            self.m68k.state(io);
            self.z80.state(io);
            self.state.video.state(io);
            self.state.ym2151.state(io);
            self.state.oki.state(io);
            self.state.qsound.state(io);
            self.state.eeprom.state(io);
            if self.state.has_m48t35 {
                self.state.m48t35.state(io);
            }
            self.mixer.state(io);

            self.frame_count.state(io);
            self.audio_sample_rem.state(io);
            io.bytes(&mut self.state.main_ram);
            if !self.state.extra_ram.is_empty() {
                io.bytes(&mut self.state.extra_ram);
            }
            io.bytes(&mut self.state.z80_ram);
            io.bytes(&mut self.state.qsound_ram0);
            io.bytes(&mut self.state.qsound_ram1);
            self.state.audio_bank.state(io);
            self.state.sound_latch.state(io);
            self.state.irq_ipl1.state(io);
            self.state.irq_ipl2.state(io);
            if v >= 2 {
                self.state.irq_at.state(io);
            } else {
                self.state.irq_at = [0; 2];
            }
            self.state.raster_counter.state(io);
            self.state.raster_reload.state(io);
            self.state.current_scanline.state(io);
            self.state.master_cycle.state(io);
            self.state.ym_cycle.state(io);
            self.state.oki_master_cycle.state(io);
            self.state.qsound_sample_count.state(io);
            self.state.qsound_next_irq.state(io);
            self.state.qsound_irq_pending.state(io);
            self.state.dial_pos.state(io);
            self.state.dial_start.state(io);
            self.state.sf2ceblp_prot.state(io);
            self.state.pang3b4_prot.state(io);
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        if self.state.has_eeprom {
            Some(&self.state.eeprom.data)
        } else if self.state.has_m48t35 {
            Some(&self.state.m48t35.ram)
        } else {
            None
        }
    }

    fn load_nvram(&mut self, data: &[u8]) {
        if self.state.has_eeprom {
            self.state.eeprom.load(data);
        } else if self.state.has_m48t35 {
            self.state.m48t35.load(data);
        }
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.state.main_ram)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cab_rom::{
        EmptyRomSource, Orientation, RomEntry, RomFlags, RomRegionDesc, ScreenSpec,
        build_stored_zip, load_rom_set,
    };

    #[test]
    fn cps1_catalog_registers_all_36_wave1_parents_and_clones_with_valid_configs() {
        let sets = rom_sets();
        let parents: Vec<&str> =
            sets.iter().filter(|d| !d.is_clone()).map(|d| d.shortname).collect();
        let clones: Vec<&str> = sets.iter().filter(|d| d.is_clone()).map(|d| d.shortname).collect();

        assert_eq!(parents.len(), 36, "expected all 36 playable CPS-1 parents");
        assert!(clones.len() >= 175, "expected 175+ playable clones, got {}", clones.len());

        for &flagship in &[
            "sf2", "sf2ce", "sf2hf", "ffight", "ghouls", "strider", "1941", "captcomm", "dino",
            "punisher", "3wonders", "wof", "slammast", "mbombrd", "knights", "kod", "forgottn",
            "pang3", "megaman", "varth", "mercs", "cawing", "msword", "mtwins", "unsquad",
        ] {
            assert!(parents.contains(&flagship), "missing flagship CPS-1 parent '{flagship}'");
        }

        for desc in &sets {
            assert_eq!(desc.driver_id, DRIVER_ID);
            assert!(
                find_game_config(desc.shortname).is_some(),
                "missing CPS-1 GameConfig for '{}'",
                desc.shortname
            );
            assert!(
                find_rom_layout(desc.shortname).is_some(),
                "missing CPS-1 SetRomLayout for '{}'",
                desc.shortname
            );
            if let Some(parent) = desc.parent {
                assert!(
                    parents.contains(&parent),
                    "clone '{}' references unknown parent '{}'",
                    desc.shortname,
                    parent
                );
            }
        }
    }

    #[test]
    fn synthetic_cps1_board_executes_68000_renders_tiles_and_roundtrips_savestate() {
        // Minimal 68000 program:
        // - Sets palette page 1 color 0x201 = bright red (0xFF00) at gfxram 0x908000
        // - Sets CPS-B palette_control (0x800170) = 0x003F, layer_control (0x800166) = 0x12C2 (enable SCROLL1)
        // - Writes CPS-A PALETTE_BASE (0x80010A) = 0x9080, SCROLL1_BASE (0x800102) = 0x9000
        // - Writes tile 0 attr 0 to SCROLL1 RAM (0x900000) and loops.
        let mut main_rom = vec![0u8; 0x1000];
        // SSP = 0x00FF8000, PC = 0x00000100
        main_rom[0..4].copy_from_slice(&0x00FF_8000u32.to_be_bytes());
        main_rom[4..8].copy_from_slice(&0x0000_0100u32.to_be_bytes());
        // Autovector 2 (VBlank at 0x68): point to RTE at 0x00000200
        main_rom[0x68..0x6C].copy_from_slice(&0x0000_0200u32.to_be_bytes());
        main_rom[0x200..0x202].copy_from_slice(&0x4E73u16.to_be_bytes()); // RTE

        let prog: &[u16] = &[
            0x33FC, 0xFF00, 0x0090, 0x8402, // MOVE.W #$FF00, $908402 (page 1 pen 1 = red)
            0x33FC, 0x003F, 0x0080, 0x0170, // MOVE.W #$003F, $800170 (CPS-B palette_control)
            0x33FC, 0x9080, 0x0080, 0x010A, // MOVE.W #$9080, $80010A (CPS-A PALETTE_BASE)
            0x33FC, 0x9000, 0x0080, 0x0102, // MOVE.W #$9000, $800102 (CPS-A SCROLL1_BASE)
            0x33FC, 0x12C2, 0x0080,
            0x0166, // MOVE.W #$12C2, $800166 (CPS-B layer_control: enable S1)
            0x33FC, 0x0000, 0x0090, 0x0000, // MOVE.W #$0000, $900000 (tile code 0)
            0x33FC, 0x0000, 0x0090, 0x0002, // MOVE.W #$0000, $900002 (attr 0)
            0x46FC, 0x2000, // MOVE #$2000, SR (enable interrupts)
            0x5279, 0x00FF, 0x0000, // ADDQ.W #1, $FF0000
            0x60F8, // BRA -8 (loop)
        ];
        for (i, &w) in prog.iter().enumerate() {
            let off = 0x100 + i * 2;
            main_rom[off..off + 2].copy_from_slice(&w.to_be_bytes());
        }

        // Synthetic GFX tile 0: fill plane 0 (b0 = 0xFF, others 0 -> pen 1 across all 8x8 pixels).
        let mut gfx_rom = vec![0u8; 0x1000];
        for row in 0..8 {
            gfx_rom[row * 8] = 0xFF;
            gfx_rom[row * 8 + 4] = 0xFF;
        }
        // Minimal Z80 program: HALT loop.
        let z80_rom = vec![0x76u8; 0x18000];

        static TEST_REGIONS: [RomRegionDesc; 3] = [
            RomRegionDesc {
                name: "maincpu",
                total_size: 0x1000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "main.bin",
                    size: 0x1000,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc {
                name: "gfx",
                total_size: 0x1000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "gfx.bin",
                    size: 0x1000,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc {
                name: "audiocpu",
                total_size: 0x18000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "z80.bin",
                    size: 0x18000,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
        ];
        static SYNTH_DESC: RomSetDesc = RomSetDesc {
            shortname: "cps1_synth",
            parent: None,
            bios: None,
            description: "Synthetic CPS-1 Unit Test",
            year: "1990",
            manufacturer: "emuforge",
            driver_id: DRIVER_ID,
            screen: ScreenSpec {
                width: SCREEN_WIDTH,
                height: SCREEN_HEIGHT,
                refresh_hz: 59.6374,
                orientation: Orientation::Horizontal,
            },
            players: 2,
            buttons: 3,
            uses_pointer: false,
            uses_analog: false,
            regions: &TEST_REGIONS,
        };

        let zip = build_stored_zip(&[
            ("main.bin", &main_rom),
            ("gfx.bin", &gfx_rom),
            ("z80.bin", &z80_rom),
        ]);
        let loaded = load_rom_set(&SYNTH_DESC, &zip, &EmptyRomSource).unwrap();
        let cfg = DriverConfig::default();

        let mut a = Cps1Board::new(&loaded, &cfg).unwrap();
        let input = FrameInput::default();
        for _ in 0..4 {
            a.step_frame(&input, true, true);
        }
        // Verify 68000 executed loop counter in work RAM and rendered bright red SCROLL1 pixels.
        let counter = u16::from_be_bytes([a.state.main_ram[0], a.state.main_ram[1]]);
        assert!(counter > 0, "68000 should have incremented work RAM counter");
        let red_pixels = a
            .video_frame()
            .rgba
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|px| px[0] > 200 && px[1] < 10 && px[2] < 10)
            .count();
        assert!(red_pixels > 0, "expected rendered red SCROLL1 pixels");

        // Savestate roundtrip determinism check.
        let mut save = StateIo::save();
        a.state(&mut save);
        let bytes = save.into_bytes();

        let mut b = Cps1Board::new(&loaded, &cfg).unwrap();
        let mut load = StateIo::load(bytes);
        b.state(&mut load);
        assert_eq!(load.failed(), None);

        for _ in 0..4 {
            a.step_frame(&input, true, true);
            b.step_frame(&input, true, true);
        }
        assert_eq!(a.video_frame().rgba, b.video_frame().rgba);
        assert_eq!(a.audio_samples(), b.audio_samples());
        assert_eq!(a.state.main_ram, b.state.main_ram);
    }
}
