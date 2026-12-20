//! Capcom CPS-2 arcade board driver (16 MHz 68000 with 64-bit Feistel opcode
//! decryption, 8 MHz Z80 + clean-room QSound HLE, banked CPS-2 OBJ sprites,
//! SCROLL1/2/3 + rowscroll, raster/VBlank interrupts, and 93C46 EEPROM).
//!
//! Hardware architecture, memory maps, 64-bit Feistel opcode cipher, 2 MiB GFX
//! bank unshuffling, CPS-2 OBJ sprite priority interleaving, and ROM set
//! manifests are derived from audited MAME `mame0289`
//! (`src/mame/capcom/cps2.cpp`, `cps2crypt.cpp`, `cps1.h`, `cps1.cpp`, and
//! `cps1_v.cpp`, BSD-3-Clause).

pub mod config;
pub mod crypt;
pub mod manifests;
pub mod video;

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_oki6295::Oki6295;
use forge_qsound::{QSOUND_CLOCKS_PER_SAMPLE, QSOUND_MASTER_CLOCK_HZ, QSoundHle};
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::capcom::cps2::config::{
    Cps2GameConfig, Cps2Input, Cps2Machine, Cps2Special, DEFAULT_CPS2_CONFIG,
};
use crate::capcom::cps2::crypt::{Cps2Key, decrypt_rom};
use crate::capcom::cps2::manifests::{ROM_SETS, find_game_config, find_rom_layout};
use crate::capcom::cps2::video::{Cps2Video, cps_b, cps2_gfx_decode, gigaman2_gfx_reorder};
use crate::cps1::eeprom::Eeprom93c46;
use crate::cps1::rom_layout::unpack_region;
use crate::cps1::video::{SCREEN_HEIGHT, SCREEN_WIDTH, decode_gfx_chunky};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Driver family identifier registered in `cab-drivers`.
pub const DRIVER_ID: &str = "cps2";

/// CPS-2 master crystal frequency (16 MHz; pixel clock is 8 MHz).
const MASTER_CLOCK_HZ: u64 = 16_000_000;
/// Effective 68000 clock after DRAM waitstate scaling (`16 MHz * 0.7375 = 11.8 MHz`).
const M68K_EFFECTIVE_CLOCK_HZ: u64 = 11_800_000;
/// Total scanlines per frame (`CPS_VTOTAL`).
const SCANLINES_PER_FRAME: u32 = 262;
/// First visible scanline (`CPS_VBEND`).
const VISIBLE_START_LINE: u32 = 16;
/// VBlank start scanline (`CPS_VBSTART`).
const VBLANK_SCANLINE: u32 = 240;
/// Master cycles per scanline (`512` pixel clocks * 2).
const MASTER_CYCLES_PER_LINE: u64 = 1024;
/// Master cycles per frame (`262 * 1024 = 268,288` -> `59.6374 Hz`).
const MASTER_CYCLES_PER_FRAME: u64 = (SCANLINES_PER_FRAME as u64) * MASTER_CYCLES_PER_LINE;
/// CPS-2 QSound Z80 clock (8.0 MHz).
const Z80_CLOCK_HZ: u64 = 8_000_000;
/// CPS-2 Z80 periodic IRQ interval (`8 MHz / 250 Hz = 32,000` T-states).
const Z80_IRQ_PERIOD: u64 = 32_000;
/// `gigaman2` OKI MSM6295 clock (`32 MHz / 32 = 1.0 MHz`).
const OKI_CLOCK_HZ: u64 = 1_000_000;

/// Digital volume readout table (`0..=39`, matching `cps2_vol_states` in MAME).
const CPS2_VOL_STATES: [u16; 40] = [
    0xF010, 0xF008, 0xF004, 0xF002, 0xF001, 0xE810, 0xE808, 0xE804, 0xE802, 0xE801, 0xE410, 0xE408,
    0xE404, 0xE402, 0xE401, 0xE210, 0xE208, 0xE204, 0xE202, 0xE201, 0xE110, 0xE108, 0xE104, 0xE102,
    0xE101, 0xE090, 0xE088, 0xE084, 0xE082, 0xE081, 0xE050, 0xE048, 0xE044, 0xE042, 0xE041, 0xE030,
    0xE028, 0xE024, 0xE022, 0xE021,
];

static CPS2_DRIVERS: &[DriverFactory] = &[DriverFactory {
    driver_id: DRIVER_ID,
    family_name: "Capcom CPS-2 (QSound)",
    create: create_driver,
}];

/// Returns all board driver factories provided by the Capcom CPS-2 family.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    CPS2_DRIVERS
}

/// Returns all parent and clone ROM set manifests provided by the Capcom CPS-2 family.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    ROM_SETS.to_vec()
}

/// Registry constructor for [`Cps2Board`].
///
/// # Errors
/// Returns an error if required ROM regions cannot be unpacked.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(Cps2Board::new(rom_set, config)?))
}

/// Mutable CPS-2 board state shared by 68000 and Z80 bus views.
struct Cps2State {
    cfg: &'static Cps2GameConfig,
    is_gigaman2: bool,
    is_dead_board: bool,

    // Unpacked immutable ROMs.
    main_rom: Vec<u8>,
    main_rom_dec: Vec<u8>,
    gfx_chunky: Vec<u8>,
    audio_rom: Vec<u8>,
    qsound_rom: Vec<u8>,
    oki_rom: Vec<u8>,

    // Main RAM (64 KiB at 0xFF0000..=0xFFFFFF) and extra adapter RAM (16 KiB at 0x660000..=0x663FFF).
    main_ram: Vec<u8>,
    extra_ram: Vec<u8>,
    extra_ctrl: u16,

    // QSound shared RAM (2 x 4 KiB) and gigaman2 dummy QSound RAM.
    qsound_ram0: Vec<u8>,
    qsound_ram1: Vec<u8>,
    gigaman2_dummy_ram: Vec<u16>,
    audio_bank: u8,
    z80_in_reset: bool,
    z80_reset_pulse: bool,

    // Video subsystem.
    video: Cps2Video,

    // Sound chips.
    qsound: QSoundHle,
    oki: Oki6295,

    // 16-bit 93C46 Microwire EEPROM.
    eeprom: Eeprom93c46,

    // Interrupts and CPS-B-21 raster counters.
    irq_ipl1: bool,
    irq_ipl2: bool,
    raster_counter: [u16; 3],
    raster_reload: [u16; 3],
    current_scanline: u16,
    current_hpos_px: u16,

    // Audio catch-up cursors & per-frame sample buffers.
    master_cycle: u64,
    qsound_sample_count: u64,
    z80_next_irq: u64,
    z80_irq_pending: bool,
    oki_master_cycle: u64,
    render_audio_now: bool,
    qsound_buf: Vec<i16>,
    oki_buf: Vec<i16>,

    // Volume level (0..=39) & game-specific paddle/dial state.
    digital_vol: u8,
    read_paddle: bool,
    paddle_pos: [u16; 2],
    ecofghtr_dial_dir: [u8; 2],

    // Per-frame input snapshot and config.
    input: FrameInput,
    driver_cfg: DriverConfig,
}

impl Cps2State {
    fn reset(&mut self) {
        self.main_ram.fill(0);
        self.extra_ram.fill(0);
        self.extra_ctrl = 0;
        self.qsound_ram0.fill(0);
        self.qsound_ram1.fill(0);
        self.gigaman2_dummy_ram.fill(0);
        self.audio_bank = 0;
        self.z80_in_reset = false;
        self.z80_reset_pulse = false;
        self.video.reset();
        self.qsound.reset();
        self.oki.reset();
        self.oki.set_pin7(true);
        self.eeprom.reset_bus();
        self.irq_ipl1 = false;
        self.irq_ipl2 = false;
        self.raster_counter = [0; 3];
        self.raster_reload = [0x1FF, 0x1FF, 0];
        self.current_scanline = 0;
        self.current_hpos_px = 0;
        self.master_cycle = 0;
        self.qsound_sample_count = 0;
        self.z80_next_irq = Z80_IRQ_PERIOD;
        self.z80_irq_pending = false;
        self.oki_master_cycle = 0;
        self.qsound_buf.clear();
        self.oki_buf.clear();
        self.digital_vol = 39;
        self.read_paddle = false;
        self.paddle_pos = [0; 2];
        self.ecofghtr_dial_dir = [0; 2];
    }

    #[inline]
    fn fetch_decrypted_byte(&self, addr: u32) -> u8 {
        let a = (addr & 0x00FF_FFFF) as usize;
        self.main_rom_dec.get(a).copied().unwrap_or(0xFF)
    }

    #[inline]
    fn fetch_decrypted_word(&self, addr: u32) -> u16 {
        let a = (addr & 0x00FF_FFFF) as usize;
        if a + 1 < self.main_rom_dec.len() {
            u16::from_be_bytes([self.main_rom_dec[a], self.main_rom_dec[a + 1]])
        } else {
            0xFFFF
        }
    }

    fn catch_up_qsound(&mut self, z80_at: u64) {
        if self.is_gigaman2 {
            return;
        }
        let target = ((u128::from(z80_at) * u128::from(QSOUND_MASTER_CLOCK_HZ))
            / (u128::from(Z80_CLOCK_HZ) * u128::from(QSOUND_CLOCKS_PER_SAMPLE)))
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

    fn catch_up_oki(&mut self, target_master: u64) {
        if !self.is_gigaman2 {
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

    fn update_z80_irq(&mut self, z80_at: u64) {
        if !self.is_gigaman2 && z80_at >= self.z80_next_irq {
            while self.z80_next_irq <= z80_at {
                self.z80_next_irq += Z80_IRQ_PERIOD;
            }
            self.z80_irq_pending = true;
        }
    }

    fn read_in0_raw(&self) -> u16 {
        let mut v = 0xFFFFu16;
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];

        match self.cfg.input {
            Cps2Input::Quiz2P4B => {
                // qndream maps 4 quiz buttons onto stick bits (bit 3=BTN1..bit 0=BTN4).
                if p1.has(ArcadePad::BTN4) {
                    v &= !0x0001;
                }
                if p1.has(ArcadePad::BTN3) {
                    v &= !0x0002;
                }
                if p1.has(ArcadePad::BTN2) {
                    v &= !0x0004;
                }
                if p1.has(ArcadePad::BTN1) {
                    v &= !0x0008;
                }
                if p2.has(ArcadePad::BTN4) {
                    v &= !0x0100;
                }
                if p2.has(ArcadePad::BTN3) {
                    v &= !0x0200;
                }
                if p2.has(ArcadePad::BTN2) {
                    v &= !0x0400;
                }
                if p2.has(ArcadePad::BTN1) {
                    v &= !0x0800;
                }
            }
            _ => {
                // Player 1 stick + buttons 1..4 on bits 0..7 (active-low).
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
                if !matches!(self.cfg.input, Cps2Input::Play2P1B | Cps2Input::PzLoop2)
                    && p1.has(ArcadePad::BTN2)
                {
                    v &= !0x0020;
                }
                if !matches!(
                    self.cfg.input,
                    Cps2Input::Play2P1B
                        | Cps2Input::PzLoop2
                        | Cps2Input::Play2P2B
                        | Cps2Input::Play1P2B
                        | Cps2Input::Play4P2B
                ) && p1.has(ArcadePad::BTN3)
                {
                    v &= !0x0040;
                }
                if matches!(self.cfg.input, Cps2Input::Play4P4B) && p1.has(ArcadePad::BTN4) {
                    v &= !0x0080;
                }

                // Player 2 stick + buttons 1..4 on bits 8..15 (active-low) for >= 2P games.
                if !matches!(self.cfg.input, Cps2Input::Play1P2B | Cps2Input::Choko) {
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
                    if !matches!(self.cfg.input, Cps2Input::Play2P1B | Cps2Input::PzLoop2)
                        && p2.has(ArcadePad::BTN2)
                    {
                        v &= !0x2000;
                    }
                    if !matches!(
                        self.cfg.input,
                        Cps2Input::Play2P1B
                            | Cps2Input::PzLoop2
                            | Cps2Input::Play2P2B
                            | Cps2Input::Play4P2B
                    ) && p2.has(ArcadePad::BTN3)
                    {
                        v &= !0x4000;
                    }
                    if matches!(self.cfg.input, Cps2Input::Play4P4B) && p2.has(ArcadePad::BTN4) {
                        v &= !0x8000;
                    }
                }
            }
        }

        v
    }

    fn read_in0(&self) -> u16 {
        match self.cfg.special {
            Cps2Special::PzLoop2 => {
                if self.read_paddle {
                    self.read_in0_raw()
                } else {
                    (self.paddle_pos[0] & 0xFF) | ((self.paddle_pos[1] & 0xFF) << 8)
                }
            }
            Cps2Special::EcoFghtr => {
                // Keep joystick mode (IN1 bit 4 = 1) so standard 3-button controls work directly.
                self.read_in0_raw()
            }
            _ => self.read_in0_raw(),
        }
    }

    fn read_in1(&self) -> u16 {
        let mut v = 0xFFFFu16;
        match self.cfg.input {
            Cps2Input::Fight2P6B | Cps2Input::Fight2P6BTicket => {
                let p1 = self.input.pads[0];
                let p2 = self.input.pads[1];
                if p1.has(ArcadePad::BTN4) {
                    v &= !0x0001;
                }
                if p1.has(ArcadePad::BTN5) {
                    v &= !0x0002;
                }
                if p1.has(ArcadePad::BTN6) {
                    v &= !0x0004;
                }
                if p2.has(ArcadePad::BTN4) {
                    v &= !0x0010;
                }
                if p2.has(ArcadePad::BTN5) {
                    v &= !0x0020;
                }
                if self.cfg.input == Cps2Input::Fight2P6BTicket {
                    // Bit 13 is active-high Ticket Empty (keep 0 = not empty).
                    v &= !0x2000;
                }
            }
            Cps2Input::Cybots => {
                let p1 = self.input.pads[0];
                let p2 = self.input.pads[1];
                if p1.has(ArcadePad::BTN4) {
                    v &= !0x0001;
                }
                if p2.has(ArcadePad::BTN4) {
                    v &= !0x0010;
                }
            }
            Cps2Input::Play3P3B | Cps2Input::Play4P4B | Cps2Input::Play4P2B => {
                let p3 = self.input.pads[2];
                if p3.has(ArcadePad::RIGHT) {
                    v &= !0x0001;
                }
                if p3.has(ArcadePad::LEFT) {
                    v &= !0x0002;
                }
                if p3.has(ArcadePad::DOWN) {
                    v &= !0x0004;
                }
                if p3.has(ArcadePad::UP) {
                    v &= !0x0008;
                }
                if p3.has(ArcadePad::BTN1) {
                    v &= !0x0010;
                }
                if p3.has(ArcadePad::BTN2) {
                    v &= !0x0020;
                }
                if self.cfg.input != Cps2Input::Play4P2B && p3.has(ArcadePad::BTN3) {
                    v &= !0x0040;
                }
                if self.cfg.input == Cps2Input::Play4P4B && p3.has(ArcadePad::BTN4) {
                    v &= !0x0080;
                }

                if matches!(self.cfg.input, Cps2Input::Play4P4B | Cps2Input::Play4P2B) {
                    let p4 = self.input.pads[3];
                    if p4.has(ArcadePad::RIGHT) {
                        v &= !0x0100;
                    }
                    if p4.has(ArcadePad::LEFT) {
                        v &= !0x0200;
                    }
                    if p4.has(ArcadePad::DOWN) {
                        v &= !0x0400;
                    }
                    if p4.has(ArcadePad::UP) {
                        v &= !0x0800;
                    }
                    if p4.has(ArcadePad::BTN1) {
                        v &= !0x1000;
                    }
                    if p4.has(ArcadePad::BTN2) {
                        v &= !0x2000;
                    }
                    if self.cfg.input == Cps2Input::Play4P4B {
                        if p4.has(ArcadePad::BTN3) {
                            v &= !0x4000;
                        }
                        if p4.has(ArcadePad::BTN4) {
                            v &= !0x8000;
                        }
                    }
                }
            }
            Cps2Input::EcoFghtr => {
                // Bit 4 high selects standard joystick controls (not spinner).
                v |= 0x0010;
            }
            _ => {}
        }
        v
    }

    fn read_in2(&self) -> u16 {
        let mut v = 0xFFFEu16;
        if self.eeprom.output() {
            v |= 0x0001;
        }
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let p3 = self.input.pads[2];
        let p4 = self.input.pads[3];

        // Bit 1: Test / Service mode switch; Bit 2: Service credit switch.
        if self.input.service_active || p1.has(ArcadePad::TEST) {
            v &= !0x0002;
        }
        if p1.has(ArcadePad::SERVICE) {
            v &= !0x0004;
        }
        // Starts on bits 8..11.
        if p1.has(ArcadePad::START) {
            v &= !0x0100;
        }
        if p2.has(ArcadePad::START)
            && !matches!(self.cfg.input, Cps2Input::Play1P2B | Cps2Input::Choko)
        {
            v &= !0x0200;
        }
        if p3.has(ArcadePad::START)
            && matches!(
                self.cfg.input,
                Cps2Input::Play3P3B | Cps2Input::Play4P4B | Cps2Input::Play4P2B
            )
        {
            v &= !0x0400;
        }
        if p4.has(ArcadePad::START)
            && matches!(self.cfg.input, Cps2Input::Play4P4B | Cps2Input::Play4P2B)
        {
            v &= !0x0800;
        }

        // Coins on bits 12..15 (except bit 14 is P2 BTN6 on 6-button fighting games!).
        if p1.has(ArcadePad::COIN) {
            v &= !0x1000;
        }
        if p2.has(ArcadePad::COIN) && self.cfg.input != Cps2Input::Play1P2B {
            v &= !0x2000;
        }
        match self.cfg.input {
            Cps2Input::Fight2P6B | Cps2Input::Fight2P6BTicket => {
                if p2.has(ArcadePad::BTN6) {
                    v &= !0x4000;
                }
            }
            Cps2Input::Play3P3B | Cps2Input::Play4P4B | Cps2Input::Play4P2B => {
                if p3.has(ArcadePad::COIN) {
                    v &= !0x4000;
                }
                if p4.has(ArcadePad::COIN)
                    && matches!(self.cfg.input, Cps2Input::Play4P4B | Cps2Input::Play4P2B)
                {
                    v &= !0x8000;
                }
            }
            _ => {}
        }

        v
    }

    fn read_cps_b(&self, reg_idx: usize) -> u16 {
        match reg_idx {
            cps_b::MULT_RESULT_LO => {
                let f1 = u32::from(self.video.cps_b_regs[cps_b::MULT_FACTOR1]);
                let f2 = u32::from(self.video.cps_b_regs[cps_b::MULT_FACTOR2]);
                (f1.wrapping_mul(f2) & 0xFFFF) as u16
            }
            cps_b::MULT_RESULT_HI => {
                let f1 = u32::from(self.video.cps_b_regs[cps_b::MULT_FACTOR1]);
                let f2 = u32::from(self.video.cps_b_regs[cps_b::MULT_FACTOR2]);
                (f1.wrapping_mul(f2) >> 16) as u16
            }
            cps_b::RASTER_HPOS => {
                let half_h = self.current_hpos_px / 2;
                ((self.raster_counter[2].wrapping_sub(half_h) << 1) & 0x01FE)
                    | (self.video.cps_b_regs[cps_b::RASTER_HPOS] & 1)
            }
            cps_b::RASTER_LINE1 => self.raster_counter[0] & 0x01FF,
            cps_b::RASTER_LINE2 => self.raster_counter[1] & 0x01FF,
            _ => 0xFFFF,
        }
    }

    fn write_cps_b(&mut self, reg_idx: usize, val: u16) {
        if reg_idx >= 32 {
            return;
        }
        self.video.cps_b_regs[reg_idx] = val;
        match reg_idx {
            cps_b::RASTER_HPOS => {
                self.raster_reload[2] = (val >> 1) & 0xFF;
            }
            cps_b::RASTER_LINE1 => {
                self.raster_reload[0] = val & 0x01FF;
                if (val & 0x8000) != 0 {
                    self.raster_counter[0] = self.raster_reload[0];
                }
            }
            cps_b::RASTER_LINE2 => {
                self.raster_reload[1] = val & 0x01FF;
                if (val & 0x8000) != 0 {
                    self.raster_counter[1] = self.raster_reload[1];
                }
            }
            _ => {}
        }
    }

    fn read_m68k_word(&self, addr: u32) -> u16 {
        let a = addr & 0x00FF_FFFE;

        // 0x000000..=0x3FFFFF: Main program ROM (raw / encrypted data bus).
        if a < 0x40_0000 {
            let idx = a as usize;
            if idx + 1 < self.main_rom.len() {
                return u16::from_be_bytes([self.main_rom[idx], self.main_rom[idx + 1]]);
            }
            return 0xFFFF;
        }

        // 0x400000..=0x40000B: CPS-2 OBJ output registers.
        if (0x40_0000..=0x40_000A).contains(&a) {
            return self.video.output_regs[((a - 0x40_0000) / 2) as usize];
        }

        // 0x618000..=0x619FFF: QSound shared RAM 0 (or gigaman2 dummy RAM).
        if (0x61_8000..=0x61_9FFE).contains(&a) {
            let off = ((a - 0x61_8000) / 2) as usize;
            if self.is_gigaman2 {
                return self.gigaman2_dummy_ram[off & 0x0FFF];
            }
            return 0xFF00 | u16::from(self.qsound_ram0[off & 0x0FFF]);
        }

        // 0x620000..=0x620021: Optional Tournament Battle serial comm board (disabled/idle).
        if (0x62_0000..=0x62_0020).contains(&a)
            && matches!(self.cfg.machine, Cps2Machine::Comm | Cps2Machine::DeadComm)
        {
            return 0xFFFF;
        }

        // 0x660000..=0x663FFF: Extra adapter RAM; 0x664000..=0x664001: extra control word.
        if (0x66_0000..=0x66_3FFE).contains(&a) {
            let off = (a - 0x66_0000) as usize;
            return u16::from_be_bytes([self.extra_ram[off], self.extra_ram[off + 1]]);
        }
        if a == 0x66_4000 {
            return self.extra_ctrl;
        }

        // 0x700000..=0x701FFF: OBJ RAM bank (objram_bank ^ 0).
        if (0x70_0000..=0x70_1FFE).contains(&a) {
            return self.video.read_objram(0, ((a - 0x70_0000) / 2) as usize);
        }
        // 0x708000..=0x70FFFF: Mirrored OBJ RAM bank (objram_bank ^ 1).
        if (0x70_8000..=0x70_FFFE).contains(&a) {
            return self.video.read_objram(1, ((a - 0x70_8000) / 2) as usize);
        }

        // 0x800140..=0x80017E & 0x804140..=0x80417E: CPS-B custom registers.
        if (0x80_0140..=0x80_017E).contains(&a) {
            return self.read_cps_b(((a - 0x80_0140) / 2) as usize);
        }
        if (0x80_4140..=0x80_417E).contains(&a) {
            return self.read_cps_b(((a - 0x80_4140) / 2) as usize);
        }

        // 0x804000..=0x8040FF: CPS-2 I/O ports.
        match a {
            0x80_4000 => return self.read_in0(),
            0x80_4010 => return self.read_in1(),
            0x80_4020 => return self.read_in2(),
            0x80_4030 => {
                if self.cfg.special == Cps2Special::SingleBoard {
                    return 0xD000;
                }
                return CPS2_VOL_STATES[usize::from(self.digital_vol.min(39))];
            }
            0x80_40B0..=0x80_40B2 => return 0xFFFF,
            _ => {}
        }

        // 0x900000..=0x92FFFF: GFX RAM (192 KiB).
        if (0x90_0000..=0x92_FFFE).contains(&a) {
            return self.video.gfxram[((a - 0x90_0000) / 2) as usize];
        }

        // 0xFF0000..=0xFFFFFF: Main RAM (64 KiB; dead-board aliases output_regs at 0xFFFFF0..=0xFFFFFB).
        if a >= 0xFF_0000 {
            if self.is_dead_board && (0xFF_FFF0..=0xFF_FFFA).contains(&a) {
                return self.video.output_regs[((a - 0xFF_FFF0) / 2) as usize];
            }
            let off = (a - 0xFF_0000) as usize;
            return u16::from_be_bytes([self.main_ram[off], self.main_ram[off + 1]]);
        }

        0xFFFF
    }

    fn write_m68k_word(&mut self, addr: u32, val: u16, mask: u16) {
        let a = addr & 0x00FF_FFFE;

        // 0x400000..=0x40000B: CPS-2 OBJ output registers.
        if (0x40_0000..=0x40_000A).contains(&a) {
            let idx = ((a - 0x40_0000) / 2) as usize;
            self.video.output_regs[idx] = (self.video.output_regs[idx] & !mask) | (val & mask);
            return;
        }

        // 0x618000..=0x619FFF: QSound shared RAM 0 (or gigaman2 dummy RAM).
        if (0x61_8000..=0x61_9FFE).contains(&a) {
            let off = ((a - 0x61_8000) / 2) as usize;
            if self.is_gigaman2 {
                let idx = off & 0x0FFF;
                self.gigaman2_dummy_ram[idx] =
                    (self.gigaman2_dummy_ram[idx] & !mask) | (val & mask);
            } else if (mask & 0x00FF) != 0 {
                self.qsound_ram0[off & 0x0FFF] = val as u8;
            }
            return;
        }

        // 0x660000..=0x663FFF: Extra adapter RAM; 0x664000: control word.
        if (0x66_0000..=0x66_3FFE).contains(&a) {
            let off = (a - 0x66_0000) as usize;
            if (mask & 0xFF00) != 0 {
                self.extra_ram[off] = (val >> 8) as u8;
            }
            if (mask & 0x00FF) != 0 {
                self.extra_ram[off + 1] = val as u8;
            }
            return;
        }
        if a == 0x66_4000 {
            self.extra_ctrl = (self.extra_ctrl & !mask) | (val & mask);
            return;
        }

        // 0x700000..=0x701FFF: OBJ RAM bank (objram_bank ^ 0).
        if (0x70_0000..=0x70_1FFE).contains(&a) {
            let off = ((a - 0x70_0000) / 2) as usize;
            let cur = self.video.read_objram(0, off);
            self.video.write_objram(0, off, (cur & !mask) | (val & mask));
            return;
        }
        // 0x708000..=0x70FFFF: Mirrored OBJ RAM bank (objram_bank ^ 1).
        if (0x70_8000..=0x70_FFFE).contains(&a) {
            let off = ((a - 0x70_8000) / 2) as usize;
            let cur = self.video.read_objram(1, off);
            self.video.write_objram(1, off, (cur & !mask) | (val & mask));
            return;
        }

        // 0x800100..=0x80013E & 0x804100..=0x80413E: CPS-A custom registers.
        if (0x80_0100..=0x80_013E).contains(&a) {
            let idx = ((a - 0x80_0100) / 2) as usize;
            let merged = (self.video.cps_a_regs[idx] & !mask) | (val & mask);
            self.video.write_cps_a(idx, merged);
            return;
        }
        if (0x80_4100..=0x80_413E).contains(&a) {
            let idx = ((a - 0x80_4100) / 2) as usize;
            let merged = (self.video.cps_a_regs[idx] & !mask) | (val & mask);
            self.video.write_cps_a(idx, merged);
            return;
        }

        // 0x800140..=0x80017E & 0x804140..=0x80417E: CPS-B custom registers.
        if (0x80_0140..=0x80_017E).contains(&a) {
            let idx = ((a - 0x80_0140) / 2) as usize;
            let merged = (self.video.cps_b_regs[idx] & !mask) | (val & mask);
            self.write_cps_b(idx, merged);
            return;
        }
        if (0x80_4140..=0x80_417E).contains(&a) {
            let idx = ((a - 0x80_4140) / 2) as usize;
            let merged = (self.video.cps_b_regs[idx] & !mask) | (val & mask);
            self.write_cps_b(idx, merged);
            return;
        }

        // 0x804040: EEPROM + Z80 reset + coin counters + paddle mux.
        if a == 0x80_4040 {
            if (mask & 0xFF00) != 0 {
                let di = (val & 0x1000) != 0;
                let clk = (val & 0x2000) != 0;
                let cs = (val & 0x4000) != 0;
                self.eeprom.wire(cs, clk, di);
                if self.cfg.special == Cps2Special::EcoFghtr {
                    self.read_paddle = (val & 0x0100) != 0;
                }
            }
            if (mask & 0x00FF) != 0 {
                let hold_reset = (val & 0x0008) == 0;
                if self.z80_in_reset && !hold_reset {
                    self.z80_reset_pulse = true;
                }
                self.z80_in_reset = hold_reset;
                if self.cfg.special == Cps2Special::PzLoop2 {
                    self.read_paddle = (val & 0x0002) != 0;
                }
            }
            return;
        }

        // 0x8040E0: CPS-2 OBJ RAM bank swap (bit 0).
        if a == 0x80_40E0 {
            if (mask & 0x00FF) != 0 {
                self.video.objram_bank = (val & 1) as u8;
            }
            return;
        }

        // 0x900000..=0x92FFFF: GFX RAM (192 KiB).
        if (0x90_0000..=0x92_FFFE).contains(&a) {
            let idx = ((a - 0x90_0000) / 2) as usize;
            self.video.gfxram[idx] = (self.video.gfxram[idx] & !mask) | (val & mask);
            return;
        }

        // 0xFF0000..=0xFFFFFF: Main RAM (64 KiB; dead-board aliases output_regs at 0xFFFFF0..=0xFFFFFB).
        if a >= 0xFF_0000 {
            if self.is_dead_board && (0xFF_FFF0..=0xFF_FFFA).contains(&a) {
                let idx = ((a - 0xFF_FFF0) / 2) as usize;
                self.video.output_regs[idx] = (self.video.output_regs[idx] & !mask) | (val & mask);
                return;
            }
            let off = (a - 0xFF_0000) as usize;
            if (mask & 0xFF00) != 0 {
                self.main_ram[off] = (val >> 8) as u8;
            }
            if (mask & 0x00FF) != 0 {
                self.main_ram[off + 1] = val as u8;
            }
        }
    }
}

/// 68000 bus adapter with separate decrypted opcode fetch (`fetch_word`) vs raw data bus.
struct M68kBusView<'a>(&'a mut Cps2State);

impl M68kBus for M68kBusView<'_> {
    #[inline]
    fn fetch_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let a = addr & 0x00FF_FFFF;
        if a < 0x40_0000 {
            self.0.fetch_decrypted_byte(a)
        } else {
            let word = self.0.read_m68k_word(a & !1);
            if (a & 1) == 0 { (word >> 8) as u8 } else { word as u8 }
        }
    }

    #[inline]
    fn fetch_word(&mut self, addr: u32, _at: u64) -> u16 {
        let a = addr & 0x00FF_FFFE;
        if a < 0x40_0000 { self.0.fetch_decrypted_word(a) } else { self.0.read_m68k_word(a) }
    }

    #[inline]
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let word = self.0.read_m68k_word(addr & !1);
        if (addr & 1) == 0 { (word >> 8) as u8 } else { word as u8 }
    }

    #[inline]
    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.0.read_m68k_word(addr)
    }

    #[inline]
    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        if (addr & 1) == 0 {
            self.0.write_m68k_word(addr & !1, u16::from(val) << 8, 0xFF00);
        } else {
            self.0.write_m68k_word(addr & !1, u16::from(val), 0x00FF);
        }
    }

    #[inline]
    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.0.write_m68k_word(addr, val, 0xFFFF);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        (if self.0.irq_ipl1 { 2 } else { 0 }) | (if self.0.irq_ipl2 { 4 } else { 0 })
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.irq_ipl1 || self.0.irq_ipl2 { at } else { u64::MAX }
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
        a < 0x40_0000
            || (0x40_0000..=0x40_000B).contains(&a)
            || (0x66_0000..=0x66_4001).contains(&a)
            || (0x70_0000..=0x70_FFFF).contains(&a)
            || (0x90_0000..=0x92_FFFF).contains(&a)
            || a >= 0xFF_0000
    }
}

/// Z80 QSound audio CPU bus adapter.
struct Z80BusView<'a>(&'a mut Cps2State, u64);

impl Z80Bus for Z80BusView<'_> {
    #[inline]
    fn read(&mut self, address: u16, at: u64) -> u8 {
        match address {
            0x0000..=0x7FFF => self.0.audio_rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0x8000..=0xBFFF => {
                let bank_off = 0x10000 + usize::from(self.0.audio_bank) * 0x4000;
                let idx = bank_off + usize::from(address - 0x8000);
                self.0.audio_rom.get(idx).copied().unwrap_or(0xFF)
            }
            0xC000..=0xCFFF => self.0.qsound_ram0[usize::from(address - 0xC000)],
            0xD007 => {
                self.0.catch_up_qsound(self.1.saturating_add(at));
                self.0.qsound.read_status()
            }
            0xF000..=0xFFFF => self.0.qsound_ram1[usize::from(address - 0xF000)],
            _ => 0xFF,
        }
    }

    #[inline]
    fn write(&mut self, address: u16, val: u8, at: u64) {
        match address {
            0xC000..=0xCFFF => {
                self.0.qsound_ram0[usize::from(address - 0xC000)] = val;
            }
            0xD000..=0xD002 => {
                self.0.catch_up_qsound(self.1.saturating_add(at));
                self.0.qsound.write((address - 0xD000) as u8, val);
            }
            0xD003 => {
                let bank = val & 0x0F;
                let off = 0x10000 + usize::from(bank) * 0x4000;
                self.0.audio_bank = if off < self.0.audio_rom.len() { bank } else { 0 };
            }
            0xF000..=0xFFFF => {
                self.0.qsound_ram1[usize::from(address - 0xF000)] = val;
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

    fn int(&mut self, at: u64) -> bool {
        self.0.update_z80_irq(at);
        self.0.z80_irq_pending
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.z80_irq_pending { at } else { self.0.z80_next_irq }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.0.z80_irq_pending = false;
        0xFF
    }
}

/// Complete Capcom CPS-2 arcade board driver implementing [`ArcadeDriver`].
pub struct Cps2Board {
    rom_set: &'static RomSetDesc,
    m68k: M68kCpu,
    z80: Z80Cpu,
    state: Cps2State,
    fb: Framebuffer,
    mixer: AudioMixer,
    frame_count: u64,
    audio_sample_rem: u64,
    z80_cycle_offset: u64,
}

impl Cps2Board {
    /// Constructs a CPS-2 board from a loaded ROM set and configuration.
    ///
    /// # Errors
    /// Returns an error if required ROM regions (`maincpu`, `gfx`) cannot be unpacked.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let cfg = find_game_config(rom_set.desc.shortname).unwrap_or(&DEFAULT_CPS2_CONFIG);
        let layout = find_rom_layout(rom_set.desc.shortname);

        let empty_lookup = |_: &str| -> Option<&[u8]> { None };
        let unpack = |region_name: &str, required: bool| -> Result<Vec<u8>, String> {
            if let Some(rl) = layout.and_then(|l| l.regions.iter().find(|r| r.name == region_name))
            {
                let raw = if required {
                    rom_set.require_region(region_name)?
                } else {
                    rom_set.region(region_name).unwrap_or(&[])
                };
                Ok(unpack_region(rl, raw, empty_lookup))
            } else if required {
                Ok(rom_set.require_region(region_name)?.to_vec())
            } else {
                Ok(rom_set.region(region_name).unwrap_or(&[]).to_vec())
            }
        };

        let main_rom = unpack("maincpu", true)?;
        let mut gfx_raw = unpack("gfx", true)?;
        let audio_rom = unpack("audiocpu", false)?;
        let qsound_rom = unpack("qsound", false)?;
        let oki_rom = unpack("oki", false)?;
        let key_rom = unpack("key", false)?;

        let is_gigaman2 = cfg.machine == Cps2Machine::Gigaman2;
        if is_gigaman2 {
            gigaman2_gfx_reorder(&mut gfx_raw);
        }
        cps2_gfx_decode(&mut gfx_raw);
        let gfx_chunky = decode_gfx_chunky(&gfx_raw);

        // Build decrypted opcode ROM image.
        let main_rom_dec = if is_gigaman2 {
            // gigaman2 mirrors upper 2 MiB of maincpu as unencrypted opcodes.
            let mut dec = main_rom.clone();
            if main_rom.len() >= 0x40_0000 {
                dec[..0x20_0000].copy_from_slice(&main_rom[0x20_0000..0x40_0000]);
            }
            dec
        } else if let Some(key) = Cps2Key::from_raw(&key_rom) {
            decrypt_rom(&main_rom, &key)
        } else {
            main_rom.clone()
        };

        let is_dead_board = matches!(cfg.machine, Cps2Machine::Dead | Cps2Machine::DeadComm);

        let state = Cps2State {
            cfg,
            is_gigaman2,
            is_dead_board,
            main_rom,
            main_rom_dec,
            gfx_chunky,
            audio_rom,
            qsound_rom,
            oki_rom,
            main_ram: vec![0u8; 0x10000],
            extra_ram: vec![0u8; 0x4000],
            extra_ctrl: 0,
            qsound_ram0: vec![0u8; 0x1000],
            qsound_ram1: vec![0u8; 0x1000],
            gigaman2_dummy_ram: vec![0u16; 0x1000],
            audio_bank: 0,
            z80_in_reset: false,
            z80_reset_pulse: false,
            video: Cps2Video::new(),
            qsound: QSoundHle::new(),
            oki: Oki6295::new(true),
            eeprom: Eeprom93c46::new(true),
            irq_ipl1: false,
            irq_ipl2: false,
            raster_counter: [0; 3],
            raster_reload: [0x1FF, 0x1FF, 0],
            current_scanline: 0,
            current_hpos_px: 0,
            master_cycle: 0,
            qsound_sample_count: 0,
            z80_next_irq: Z80_IRQ_PERIOD,
            z80_irq_pending: false,
            oki_master_cycle: 0,
            render_audio_now: true,
            qsound_buf: Vec::with_capacity(1024),
            oki_buf: Vec::with_capacity(1024),
            digital_vol: 39,
            read_paddle: false,
            paddle_pos: [0; 2],
            ecofghtr_dial_dir: [0; 2],
            input: FrameInput::default(),
            driver_cfg: *config,
        };

        let mut board = Self {
            rom_set: rom_set.desc,
            m68k: M68kCpu::new(),
            z80: crate::z80::power_on(),
            state,
            fb: Framebuffer::new(SCREEN_WIDTH, SCREEN_HEIGHT),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            frame_count: 0,
            audio_sample_rem: 0,
            z80_cycle_offset: 0,
        };
        board.reset();
        Ok(board)
    }

    #[inline]
    fn target_m68k_cycles(&self, master_cycle: u64) -> u64 {
        let pct = u64::from(self.state.driver_cfg.cpu_speed_percent.clamp(25, 400));
        let eff_hz = (M68K_EFFECTIVE_CLOCK_HZ * pct) / 100;
        ((u128::from(master_cycle) * u128::from(eff_hz)) / u128::from(MASTER_CLOCK_HZ)) as u64
    }

    #[inline]
    fn target_z80_cycles(&self, master_cycle: u64) -> u64 {
        ((u128::from(master_cycle) * u128::from(Z80_CLOCK_HZ)) / u128::from(MASTER_CLOCK_HZ)) as u64
    }

    fn step_slice(&mut self, master_cycles: u64) {
        if master_cycles == 0 {
            return;
        }
        let next_master = self.state.master_cycle.wrapping_add(master_cycles);
        let m68k_until = self.target_m68k_cycles(next_master);
        if self.m68k.cycles() < m68k_until {
            let mut bus = M68kBusView(&mut self.state);
            self.m68k.run(&mut bus, m68k_until);
        }

        self.state.master_cycle = next_master;

        if !self.state.is_gigaman2 {
            let z80_total = self.target_z80_cycles(next_master);

            if self.state.z80_reset_pulse {
                self.state.z80_reset_pulse = false;
                self.z80 = crate::z80::power_on();
                self.z80.reset();
                self.z80_cycle_offset = z80_total;
                self.state.z80_irq_pending = false;
                self.state.z80_next_irq = Z80_IRQ_PERIOD;
                self.state.audio_bank = 0;
            }

            if self.state.z80_in_reset {
                self.z80_cycle_offset = z80_total.saturating_sub(self.z80.cycles());
            } else {
                let z80_until = z80_total.saturating_sub(self.z80_cycle_offset);
                if self.z80.cycles() < z80_until {
                    let mut zbus = Z80BusView(&mut self.state, self.z80_cycle_offset);
                    self.z80.run(&mut zbus, z80_until);
                }
            }
            self.state.catch_up_qsound(z80_total);
        } else {
            self.state.catch_up_oki(next_master);
        }
    }

    fn update_paddle_inputs(&mut self, input: &FrameInput) {
        if !matches!(self.state.cfg.special, Cps2Special::PzLoop2 | Cps2Special::EcoFghtr) {
            return;
        }
        for p in 0..2 {
            let mut delta = i32::from(input.axes[p][0]) / 4096;
            if input.pads[p].has(ArcadePad::RIGHT) {
                delta += 4;
            }
            if input.pads[p].has(ArcadePad::LEFT) {
                delta -= 4;
            }
            if delta > 0 {
                self.state.ecofghtr_dial_dir[p] = 1;
            } else if delta < 0 {
                self.state.ecofghtr_dial_dir[p] = 0;
            }
            self.state.paddle_pos[p] = self.state.paddle_pos[p].wrapping_add(delta as u16) & 0x0FFF;
        }
    }
}

impl ArcadeDriver for Cps2Board {
    /// Eco Fighters and Puzz Loop 2 have a joystick beside the dial.
    fn left_stick_is_pad(&self) -> bool {
        matches!(self.rom_set().canonical_parent(), "ecofghtr" | "pzloop2")
    }

    fn rom_set(&self) -> &'static RomSetDesc {
        self.rom_set
    }

    fn hardware_summary(&self) -> String {
        let sound = if self.state.is_gigaman2 {
            "OKI MSM6295 ADPCM"
        } else {
            "8 MHz Z80 + QSound HLE (16 PCM + 3 ADPCM)"
        };
        format!(
            "Capcom CPS-2: 16 MHz M68000 (Feistel encrypted) + {sound}, 384x224 @ 59.637 Hz, 93C46 EEPROM"
        )
    }

    fn reset(&mut self) {
        self.state.reset();
        self.m68k = M68kCpu::new();
        {
            let mut bus = M68kBusView(&mut self.state);
            self.m68k.reset(&mut bus);
        }
        self.m68k.set_cycles(0);
        self.z80 = crate::z80::power_on();
        self.z80.reset();
        self.fb.clear([0, 0, 0, 0xFF]);
        self.mixer.reset();
        self.frame_count = 0;
        self.audio_sample_rem = 0;
        self.z80_cycle_offset = 0;
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.state.driver_cfg = *config;
    }

    fn fast_boot_frames(&self) -> usize {
        90
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.input = *input;
        self.state.render_audio_now = render_audio;
        self.state.qsound_buf.clear();
        self.state.oki_buf.clear();
        self.update_paddle_inputs(input);

        for scanline in 0..SCANLINES_PER_FRAME {
            self.state.current_scanline = scanline as u16;
            self.state.current_hpos_px = 0;

            // Clock CPS-B-21 raster counters on each scanline.
            let mut raster_fire = false;
            for i in 0..2 {
                if scanline == 0 {
                    self.state.raster_counter[i] = self.state.raster_reload[i];
                } else {
                    self.state.raster_counter[i] =
                        self.state.raster_counter[i].wrapping_sub(1) & 0x01FF;
                }
                if self.state.raster_counter[i] == 0 {
                    raster_fire = true;
                }
            }
            self.state.raster_counter[2] = self.state.raster_reload[2];

            if scanline == VBLANK_SCANLINE {
                if render_video {
                    self.state.video.finish_frame(&mut self.fb, &self.state.gfx_chunky);
                }
                // Latch next frame's CPS-2 OBJ bank and sprite priority register at VBlank.
                self.state.video.latch_objram();
                self.state.irq_ipl1 = true;
                self.m68k.invalidate_irq_cache();
            }

            if raster_fire {
                let delay_master =
                    (u64::from(self.state.raster_counter[2]) * 4).min(MASTER_CYCLES_PER_LINE - 4);
                if delay_master > 0 {
                    self.step_slice(delay_master);
                    self.state.current_hpos_px = (delay_master / 2) as u16;
                }
                self.state.irq_ipl2 = true;
                self.m68k.invalidate_irq_cache();
                self.step_slice(MASTER_CYCLES_PER_LINE - delay_master);
            } else {
                self.step_slice(MASTER_CYCLES_PER_LINE);
            }

            if render_video && (VISIBLE_START_LINE..VBLANK_SCANLINE).contains(&scanline) {
                let vy = (scanline - VISIBLE_START_LINE) as usize;
                self.state.video.render_scanline(&mut self.fb, &self.state.gfx_chunky, vy);
            }
        }

        self.frame_count = self.frame_count.wrapping_add(1);

        self.audio_sample_rem += u64::from(DEFAULT_SAMPLE_RATE) * MASTER_CYCLES_PER_FRAME;
        let out_frames = (self.audio_sample_rem / MASTER_CLOCK_HZ) as usize;
        self.audio_sample_rem %= MASTER_CLOCK_HZ;

        if render_audio {
            self.mixer.begin_frame(out_frames);
            if self.state.is_gigaman2 {
                if !self.state.oki_buf.is_empty() {
                    self.mixer.mix_resampled_mono(&self.state.oki_buf, 180);
                }
            } else if !self.state.qsound_buf.is_empty() {
                self.mixer.mix_resampled_stereo(&self.state.qsound_buf, 256);
            }
            let _ = self.mixer.finish_frame(false);
        }
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"CPS2", 1, |io, _| {
            self.m68k.state(io);
            self.z80.state(io);
            self.state.main_ram.state(io);
            self.state.extra_ram.state(io);
            self.state.extra_ctrl.state(io);
            self.state.qsound_ram0.state(io);
            self.state.qsound_ram1.state(io);
            self.state.gigaman2_dummy_ram.state(io);
            self.state.audio_bank.state(io);
            self.state.z80_in_reset.state(io);
            self.state.z80_reset_pulse.state(io);
            self.state.video.state(io);
            self.state.qsound.state(io);
            self.state.oki.state(io);
            self.state.eeprom.state(io);
            self.state.irq_ipl1.state(io);
            self.state.irq_ipl2.state(io);
            self.state.raster_counter.state(io);
            self.state.raster_reload.state(io);
            self.state.current_scanline.state(io);
            self.state.current_hpos_px.state(io);
            self.state.master_cycle.state(io);
            self.state.qsound_sample_count.state(io);
            self.state.z80_next_irq.state(io);
            self.state.z80_irq_pending.state(io);
            self.state.oki_master_cycle.state(io);
            self.state.digital_vol.state(io);
            self.state.read_paddle.state(io);
            self.state.paddle_pos.state(io);
            self.state.ecofghtr_dial_dir.state(io);
            self.mixer.state(io);
            self.frame_count.state(io);
            self.audio_sample_rem.state(io);
            self.z80_cycle_offset.state(io);
            if io.loading() {
                self.m68k.invalidate_irq_cache();
            }
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.state.eeprom.data)
    }

    fn load_nvram(&mut self, data: &[u8]) {
        self.state.eeprom.load(data);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.state.main_ram)
    }
}

#[cfg(test)]
mod tests {
    use cab_rom::{
        EmptyRomSource, Orientation, RomEntry, RomFlags, RomRegionDesc, ScreenSpec,
        build_stored_zip, load_rom_set,
    };

    use super::*;

    static TEST_REGIONS: [RomRegionDesc; 4] = [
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
            total_size: 0x8000,
            fill_byte: 0,
            entries: &[RomEntry {
                name: "z80.bin",
                size: 0x8000,
                crc32: 0,
                offset: 0,
                flags: RomFlags::NONE,
            }],
        },
        RomRegionDesc {
            name: "qsound",
            total_size: 0x1000,
            fill_byte: 0,
            entries: &[RomEntry {
                name: "qsnd.bin",
                size: 0x1000,
                crc32: 0,
                offset: 0,
                flags: RomFlags::NONE,
            }],
        },
    ];

    static TEST_SET: RomSetDesc = RomSetDesc {
        shortname: "cps2_test",
        parent: None,
        bios: None,
        description: "Synthetic CPS-2 Test Board",
        year: "1994",
        manufacturer: "Capcom",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 384,
            height: 224,
            refresh_hz: 59.6374,
            orientation: Orientation::Horizontal,
        },
        players: 2,
        buttons: 6,
        uses_pointer: false,
        uses_analog: false,
        regions: &TEST_REGIONS,
    };

    #[test]
    fn cps2_catalog_covers_all_324_sets_with_unique_shortnames() {
        assert_eq!(ROM_SETS.len(), 324);
        let mut seen = std::collections::HashSet::new();
        let mut parents = 0usize;
        let mut clones = 0usize;
        for set in ROM_SETS {
            assert!(seen.insert(set.shortname), "duplicate CPS-2 set {}", set.shortname);
            assert!(find_rom_layout(set.shortname).is_some(), "missing layout {}", set.shortname);
            assert!(find_game_config(set.shortname).is_some(), "missing config {}", set.shortname);
            if set.parent.is_none() {
                parents += 1;
            } else {
                clones += 1;
            }
        }
        assert_eq!(parents, 40);
        assert_eq!(clones, 284);
    }

    #[test]
    fn cps2_synthetic_board_runs_and_roundtrips_savestate_deterministically() {
        // Minimal 68000 program: sets palette 0xBFF to bright blue, loops forever.
        let mut main_rom = vec![0u8; 0x1000];
        // Reset SSP = 0x00FF8000, PC = 0x00000100.
        main_rom[0..4].copy_from_slice(&0x00FF_8000u32.to_be_bytes());
        main_rom[4..8].copy_from_slice(&0x0000_0100u32.to_be_bytes());
        // Vector 26 (IRQ2 VBlank) = 0x00000120 (RTE = 0x4E73).
        main_rom[26 * 4..26 * 4 + 4].copy_from_slice(&0x0000_0120u32.to_be_bytes());
        let prog: &[u16] = &[
            0x33FC, 0x003F, 0x0080,
            0x4170, // MOVE.W #$003F, $804170 (palette_control = all 6 pages)
            0x33FC, 0xF00F, 0x0090,
            0x17FE, // MOVE.W #$F00F, $9017FE (pen 0xBFF = bright blue)
            0x33FC, 0x9000, 0x0080, 0x410A, // MOVE.W #$9000, $80410A (trigger palette copy)
            0x60FE, // BRA.S * (infinite loop)
        ];
        for (i, &w) in prog.iter().enumerate() {
            main_rom[0x100 + i * 2..0x102 + i * 2].copy_from_slice(&w.to_be_bytes());
        }
        main_rom[0x120..0x122].copy_from_slice(&0x4E73u16.to_be_bytes());

        let zip = build_stored_zip(&[
            ("main.bin", &main_rom),
            ("gfx.bin", &vec![0u8; 0x1000]),
            ("z80.bin", &vec![0x76u8; 0x8000]),
            ("qsnd.bin", &vec![0u8; 0x1000]),
        ]);
        let loaded = load_rom_set(&TEST_SET, &zip, &EmptyRomSource).expect("load synth zip");
        let mut board = Cps2Board::new(&loaded, &DriverConfig::default()).expect("board builds");
        let input = FrameInput::default();

        for _ in 0..5 {
            board.step_frame(&input, true, true);
        }
        // Background color pen 0xBFF must now be bright blue (0, 0, 255, 255).
        assert_eq!(&board.video_frame().rgba[0..4], &[0, 0, 255, 255]);

        // Verify deterministic savestate roundtrip.
        let mut save_io = StateIo::save();
        board.state(&mut save_io);
        let snap = save_io.into_bytes();

        for _ in 0..3 {
            board.step_frame(&input, true, true);
        }
        let expected_rgba = board.video_frame().rgba.to_vec();
        let expected_audio = board.audio_samples().to_vec();

        let mut load_io = StateIo::load(snap);
        board.state(&mut load_io);
        assert!(load_io.failed().is_none(), "savestate load failed: {:?}", load_io.failed());
        for _ in 0..3 {
            board.step_frame(&input, true, true);
        }
        assert_eq!(board.video_frame().rgba, expected_rgba.as_slice());
        assert_eq!(board.audio_samples(), expected_audio.as_slice());
    }
}
