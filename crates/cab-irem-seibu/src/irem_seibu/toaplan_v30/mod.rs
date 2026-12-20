//! Toaplan 2 GP9001 / NEC V25 / HD647180X arcade board drivers (`dogyuun`,
//! `fixeight`, `vfive`, `batsugun`, `kbash`, `ghox`, `tekipaki`).
//!
//! Reuses the shared GP9001 VDP and Toaplan text tilemap from
//! `crate::shmup16::toaplan::raizing` and pairs them with NEC V25, Hitachi
//! HD647180X (Z180), or Z80 audio CPUs, YM2151 / YM3812 / OKI6295 sound
//! synthesis, 93C46 x16 Microwire EEPROM (`fixeight`), and modern gamepad
//! paddle/spinner adaptation (`ghox`).
//!
//! Derived from audited MAME `mame0289` (`src/mame/toaplan/{dogyuun,fixeight,
//! vfive,batsugun,kbash,ghox,tekipaki}.cpp`, `toaplan_v25_tables.h`,
//! `toaplipt.h`, BSD-3-Clause).

pub mod eeprom93c46;
pub mod hd647180;
pub mod manifests;
pub mod v25_tables;

use std::sync::OnceLock;

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{MSM6295, OPL, YM2151, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_oki6295::Oki6295;
use forge_opl::Opl;
use forge_state::{StateIo, Stateful};
use forge_v30::{Bus as V30Bus, Model as V30Model, V30};
use forge_ym2151::Ym2151;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::irem_seibu::toaplan_v30::eeprom93c46::Eeprom93c46x16;
use crate::irem_seibu::toaplan_v30::hd647180::Hd647180Peripherals;
use crate::irem_seibu::toaplan_v30::manifests::{
    BoardVariant, DRIVER_BATSUGUN, DRIVER_DOGYUUN, DRIVER_FIXEIGHT, DRIVER_GHOX, DRIVER_KBASH,
    DRIVER_TEKIPAKI, DRIVER_VFIVE, ROM_SETS, ToaplanProfile, profile_for,
};
use crate::irem_seibu::toaplan_v30::v25_tables::{
    NITRO_DECRYPTION_TABLE, TS001TURBO_DECRYPTION_TABLE,
};
use crate::registry::DriverFactory;
use crate::shmup16::toaplan::raizing::gp9001::{
    Gp9001, Gp9001Gfx, SCREEN_HEIGHT, SCREEN_WIDTH, TOTAL_HTOTAL, TOTAL_VTOTAL, VBLANK_LINE,
    VINT_LINE,
};
use crate::shmup16::toaplan::raizing::txtilemap::{ToaplanTxTilemap, TxGfxMode};
use crate::shmup16::toaplan::{pal5bit, state_u16_slice};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, Region, VideoFrame};

/// Video master crystal frequency (27 MHz; pixel clock = `27 MHz / 4 = 6.75 MHz`).
const MASTER_CLOCK_HZ: u64 = 27_000_000;
/// Master clock cycles per scanline (`432 * 4 = 1728`).
const MASTER_CYCLES_PER_LINE: u64 = (TOTAL_HTOTAL as u64) * 4;
/// Master clock cycles per frame (`262 * 1728 = 452,736` -> `59.6374 Hz`).
const MASTER_CYCLES_PER_FRAME: u64 = (TOTAL_VTOTAL as u64) * MASTER_CYCLES_PER_LINE;

static DRIVERS: OnceLock<Vec<DriverFactory>> = OnceLock::new();

/// Returns all registered Toaplan V25 / HD647180X GP9001 driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    DRIVERS
        .get_or_init(|| {
            vec![
                DriverFactory {
                    driver_id: DRIVER_DOGYUUN,
                    family_name: "Toaplan 2 GP9001 Dual-VDP / V25 (Dogyuun)",
                    create: create_driver,
                },
                DriverFactory {
                    driver_id: DRIVER_FIXEIGHT,
                    family_name: "Toaplan 2 GP9001 / V25 (FixEight)",
                    create: create_driver,
                },
                DriverFactory {
                    driver_id: DRIVER_VFIVE,
                    family_name: "Toaplan 2 GP9001 / V25 (Grind Stormer / V-Five)",
                    create: create_driver,
                },
                DriverFactory {
                    driver_id: DRIVER_BATSUGUN,
                    family_name: "Toaplan 2 GP9001 Dual-VDP / V25 (Batsugun)",
                    create: create_driver,
                },
                DriverFactory {
                    driver_id: DRIVER_KBASH,
                    family_name: "Toaplan 2 GP9001 / V25 (Knuckle Bash)",
                    create: create_driver,
                },
                DriverFactory {
                    driver_id: DRIVER_GHOX,
                    family_name: "Toaplan 2 GP9001 / HD647180X (Ghox)",
                    create: create_driver,
                },
                DriverFactory {
                    driver_id: DRIVER_TEKIPAKI,
                    family_name: "Toaplan 2 GP9001 / HD647180X (Teki Paki / Whoopee)",
                    create: create_driver,
                },
            ]
        })
        .as_slice()
}

/// Returns all static ROM set descriptors for Toaplan V25 / HD647180X GP9001 boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    ROM_SETS.to_vec()
}

/// Registry constructor for [`ToaplanV30Board`].
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(ToaplanV30Board::new(rom_set, config)?))
}

/// Mutable hardware state shared across the 68000, V25, and HD647180X/Z80 buses.
struct ToaplanState {
    profile: ToaplanProfile,
    shortname: &'static str,

    // Immutable ROMs.
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    gp0_gfx: Gp9001Gfx,
    gp1_gfx: Option<Gp9001Gfx>,
    text_rom: Vec<u8>,
    oki1_rom: Vec<u8>,
    oki2_rom: Vec<u8>,
    eeprom_default: Vec<u8>,

    // Mutable RAM.
    main_ram: Vec<u8>,
    shared_ram: Vec<u8>,

    // Video hardware.
    vdp0: Gp9001,
    vdp1: Option<Gp9001>,
    tx: Option<ToaplanTxTilemap>,
    palette_ram: Vec<u16>,
    pen_buf0: Vec<u16>,
    pen_buf1: Vec<u16>,
    pri_buf: Vec<u8>,

    // Audio CPU control & latches.
    audio_in_reset: bool,
    soundlatch: u8,
    soundlatch_pending: bool,
    hd180: Hd647180Peripherals,
    v25_p0_out: u8,

    // Sound chips & bootleg OKI bank windows.
    ym2151: Ym2151,
    ym3812: Opl,
    oki1: Oki6295,
    oki2: Oki6295,
    oki1_bank: u8,
    oki1_window: Vec<u8>,

    // 93C46 x16 EEPROM (FixEight).
    eeprom: Eeprom93c46x16,

    // Timing & lazy audio catch-up cursors (anchored on 27 MHz master clock).
    master_cycle: u64,
    line_start_master: u64,
    line_start_m68k_cycle: u64,
    current_scanline: u32,
    /// The 68000 cycle the VINT was raised at: it latches it from the sample after (`crate::m68k::Irqs`).
    /// Not saved.
    vint_at: u64,
    ym_master_cycle: u64,
    ym_sample_rem: u64,
    opl_master_cycle: u64,
    opl_sample_rem: u64,
    oki1_master_cycle: u64,
    oki1_sample_rem: u64,
    oki2_master_cycle: u64,
    oki2_sample_rem: u64,
    render_audio_now: bool,
    ym_buf: Vec<i16>,
    opl_buf: Vec<i16>,
    oki1_buf: Vec<i16>,
    oki2_buf: Vec<i16>,

    // Input & config snapshot.
    input: FrameInput,
    driver_cfg: DriverConfig,
    paddle_accum: [f32; 2],
    paddle_pos: [i8; 2],
    old_paddle: [i8; 2],
}

impl ToaplanState {
    #[inline]
    fn variant(&self) -> BoardVariant {
        self.profile.variant
    }

    fn has_v25(&self) -> bool {
        matches!(
            self.variant(),
            BoardVariant::Dogyuun
                | BoardVariant::Fixeight
                | BoardVariant::Vfive
                | BoardVariant::Batsugun
                | BoardVariant::Kbash
        )
    }

    fn has_hd180(&self) -> bool {
        matches!(self.variant(), BoardVariant::Ghox | BoardVariant::Tekipaki)
    }

    fn has_z80(&self) -> bool {
        self.variant() == BoardVariant::DogyuunZ80
    }

    fn has_ym2151(&self) -> bool {
        matches!(
            self.variant(),
            BoardVariant::Dogyuun
                | BoardVariant::DogyuunZ80
                | BoardVariant::Fixeight
                | BoardVariant::Vfive
                | BoardVariant::Batsugun
                | BoardVariant::Kbash
                | BoardVariant::Ghox
        )
    }

    fn has_ym3812(&self) -> bool {
        self.variant() == BoardVariant::Tekipaki
    }

    fn has_oki1(&self) -> bool {
        matches!(
            self.variant(),
            BoardVariant::Dogyuun
                | BoardVariant::DogyuunZ80
                | BoardVariant::Fixeight
                | BoardVariant::FixeightBl
                | BoardVariant::Batsugun
                | BoardVariant::BatsugunBl
                | BoardVariant::Kbash
                | BoardVariant::Kbash2
        )
    }

    fn has_oki2(&self) -> bool {
        self.variant() == BoardVariant::Kbash2
    }

    fn m68k_clock_hz(&self) -> u64 {
        let base = match self.variant() {
            BoardVariant::Dogyuun => 12_500_000,
            BoardVariant::DogyuunZ80 => 12_000_000,
            BoardVariant::Fixeight
            | BoardVariant::Batsugun
            | BoardVariant::BatsugunBl
            | BoardVariant::Kbash
            | BoardVariant::Kbash2 => 16_000_000,
            BoardVariant::FixeightBl
            | BoardVariant::Vfive
            | BoardVariant::Ghox
            | BoardVariant::Tekipaki => 10_000_000,
        };
        let pct = u64::from(self.driver_cfg.cpu_speed_percent.clamp(25, 400));
        (base * pct) / 100
    }

    fn audio_cpu_clock_hz(&self) -> u64 {
        match self.variant() {
            // NEC V25 internal clock is XTAL / 2 (PRC bits 1..0 = 00).
            BoardVariant::Dogyuun => 12_500_000 / 2,
            BoardVariant::DogyuunZ80 => 27_000_000 / 8,
            BoardVariant::Fixeight | BoardVariant::Batsugun | BoardVariant::Kbash => 16_000_000 / 2,
            // Vfive V25 and Ghox/Tekipaki HD647180X (PHI = XTAL / 2) all run at 5 MHz internal.
            BoardVariant::Vfive | BoardVariant::Ghox | BoardVariant::Tekipaki => 10_000_000 / 2,
            _ => 0,
        }
    }

    fn v25_decrypt_table(&self) -> Option<&'static [u8; 256]> {
        match self.variant() {
            BoardVariant::Dogyuun | BoardVariant::Vfive | BoardVariant::Kbash => {
                Some(&NITRO_DECRYPTION_TABLE)
            }
            BoardVariant::Fixeight => Some(&TS001TURBO_DECRYPTION_TABLE),
            _ => None,
        }
    }

    fn vint_ipl(&self) -> u8 {
        match self.variant() {
            BoardVariant::FixeightBl | BoardVariant::BatsugunBl => 2,
            _ => 4,
        }
    }

    /// Native YM2151 sample rate numerator/denominator in Hz (`27 MHz / 8 / 64 = 52,734.375 Hz`).
    fn ym_rate(&self) -> (u64, u64) {
        (27_000_000, 512)
    }

    /// Native YM3812 sample rate numerator/denominator in Hz (`27 MHz / 8 / 72 = 46,875 Hz`).
    fn opl_rate(&self) -> (u64, u64) {
        (27_000_000, 576)
    }

    /// Native OKI1 sample rate numerator/denominator in Hz.
    fn oki1_rate(&self) -> (u64, u64) {
        match self.variant() {
            BoardVariant::Dogyuun => (25_000_000, 24 * 132),
            BoardVariant::DogyuunZ80 => (1_056_000, 132),
            BoardVariant::Fixeight | BoardVariant::Kbash | BoardVariant::Kbash2 => (1_000_000, 132),
            BoardVariant::FixeightBl => (14_000_000, 16 * 165),
            BoardVariant::Batsugun | BoardVariant::BatsugunBl => (4_000_000, 165),
            _ => (0, 1),
        }
    }

    /// Native OKI2 sample rate numerator/denominator in Hz (`kbash2`).
    fn oki2_rate(&self) -> (u64, u64) {
        (1_000_000, 132)
    }

    fn rebuild_oki1_window(&mut self) {
        if !matches!(self.variant(), BoardVariant::FixeightBl | BoardVariant::BatsugunBl) {
            return;
        }
        self.oki1_window.fill(0);
        let fixed_len = self.oki1_rom.len().min(0x30000);
        self.oki1_window[..fixed_len].copy_from_slice(&self.oki1_rom[..fixed_len]);
        let bank = usize::from(self.oki1_bank.min(4));
        let src_off = 0x30000 + bank * 0x10000;
        if src_off < self.oki1_rom.len() {
            let copy_len = (self.oki1_rom.len() - src_off).min(0x10000);
            self.oki1_window[0x30000..0x30000 + copy_len]
                .copy_from_slice(&self.oki1_rom[src_off..src_off + copy_len]);
        }
    }

    fn oki1_slice(&self) -> &[u8] {
        match self.variant() {
            BoardVariant::FixeightBl | BoardVariant::BatsugunBl => &self.oki1_window,
            BoardVariant::Kbash2 => {
                let base = usize::from(self.oki1_bank & 1) * 0x40000;
                if base + 0x40000 <= self.oki1_rom.len() {
                    &self.oki1_rom[base..base + 0x40000]
                } else {
                    &self.oki1_rom
                }
            }
            _ => &self.oki1_rom,
        }
    }

    fn reset(&mut self) {
        self.main_ram.fill(0);
        self.shared_ram.fill(0);
        self.vdp0.reset();
        if let Some(ref mut v1) = self.vdp1 {
            v1.reset();
        }
        if let Some(ref mut tx) = self.tx {
            tx.reset();
        }
        self.palette_ram.fill(0);
        self.pen_buf0.fill(0);
        self.pen_buf1.fill(0);
        self.pri_buf.fill(0);

        // V25 RAM-uploaded boards start with the V25 held in reset until 68k releases it.
        // ROM-based V25 (`kbash`) and HD647180X (`ghox`, `tekipaki`) run immediately on reset.
        self.audio_in_reset = matches!(
            self.variant(),
            BoardVariant::Dogyuun
                | BoardVariant::DogyuunZ80
                | BoardVariant::Fixeight
                | BoardVariant::Vfive
                | BoardVariant::Batsugun
        );
        self.soundlatch = 0;
        self.soundlatch_pending = false;
        self.hd180.reset();
        self.v25_p0_out = 0;

        self.ym2151.reset();
        self.ym3812.reset();
        self.oki1.reset();
        self.oki2.reset();
        self.oki1_bank = 0;
        self.rebuild_oki1_window();

        self.master_cycle = 0;
        self.line_start_master = 0;
        self.line_start_m68k_cycle = 0;
        self.current_scanline = 0;
        self.ym_master_cycle = 0;
        self.ym_sample_rem = 0;
        self.opl_master_cycle = 0;
        self.opl_sample_rem = 0;
        self.oki1_master_cycle = 0;
        self.oki1_sample_rem = 0;
        self.oki2_master_cycle = 0;
        self.oki2_sample_rem = 0;
        self.ym_buf.clear();
        self.opl_buf.clear();
        self.oki1_buf.clear();
        self.oki2_buf.clear();
        self.paddle_accum = [0.0; 2];
        self.paddle_pos = [0; 2];
        self.old_paddle = [0; 2];
    }

    // ------------------------------------------------------------------------
    // Input & DIP helpers (active-high per toaplipt.h)
    // ------------------------------------------------------------------------

    fn pad_byte(&self, player: usize) -> u8 {
        let pad = self.input.pads[player];
        let mut out = 0u8;
        if pad.has(ArcadePad::UP) {
            out |= 0x01;
        }
        if pad.has(ArcadePad::DOWN) {
            out |= 0x02;
        }
        if pad.has(ArcadePad::LEFT) {
            out |= 0x04;
        }
        if pad.has(ArcadePad::RIGHT) {
            out |= 0x08;
        }
        if pad.has(ArcadePad::BTN1) {
            out |= 0x10;
        }
        if pad.has(ArcadePad::BTN2) {
            out |= 0x20;
        }
        if matches!(
            self.variant(),
            BoardVariant::Dogyuun
                | BoardVariant::DogyuunZ80
                | BoardVariant::Batsugun
                | BoardVariant::BatsugunBl
                | BoardVariant::Kbash
                | BoardVariant::Kbash2
        ) && pad.has(ArcadePad::BTN3)
        {
            out |= 0x40;
        }
        if player == 2
            && matches!(self.variant(), BoardVariant::Fixeight | BoardVariant::FixeightBl)
            && pad.has(ArcadePad::START)
        {
            out |= 0x40;
        }
        // On Ghox spinner set, also map pointer left/right click to fire buttons.
        if self.profile.uses_paddle && player == 0 {
            if self.input.pointer.left {
                out |= 0x10;
            }
            if self.input.pointer.right {
                out |= 0x20;
            }
        }
        out
    }

    fn sys_byte(&self) -> u8 {
        let p0 = self.input.pads[0];
        let p1 = self.input.pads[1];
        let p2 = self.input.pads[2];
        let mut out = 0u8;
        if matches!(self.variant(), BoardVariant::Fixeight | BoardVariant::FixeightBl) {
            if p2.has(ArcadePad::COIN) {
                out |= 0x01;
            }
        } else if p0.has(ArcadePad::SERVICE) {
            out |= 0x01;
        }
        if p0.has(ArcadePad::TEST) || self.input.service_active {
            out |= 0x04;
        }
        if p0.has(ArcadePad::COIN) {
            out |= 0x08;
        }
        if p1.has(ArcadePad::COIN) {
            out |= 0x10;
        }
        if p0.has(ArcadePad::START) {
            out |= 0x20;
        }
        if p1.has(ArcadePad::START) {
            out |= 0x40;
        }
        out
    }

    fn dswa_byte(&self) -> u8 {
        let mut v = self.profile.default_dswa | self.driver_cfg.dip_a | self.input.dip_a;
        if self.driver_cfg.free_play
            && matches!(self.variant(), BoardVariant::Dogyuun | BoardVariant::DogyuunZ80)
        {
            v |= 0x01;
        }
        if self.input.service_active {
            v |= 0x04;
        }
        v
    }

    fn dswb_byte(&self) -> u8 {
        let mut v = self.profile.default_dswb | self.driver_cfg.dip_b | self.input.dip_b;
        let diff_bits = match self.driver_cfg.difficulty {
            Difficulty::Default => return v,
            Difficulty::Easiest | Difficulty::Easy => 0x01,
            Difficulty::Normal => 0x00,
            Difficulty::Hard => 0x02,
            Difficulty::Hardest => 0x03,
        };
        v = (v & !0x03) | diff_bits;
        v
    }

    fn jmpr_byte(&self) -> u8 {
        let mut j = self.profile.default_jmpr;
        if self.driver_cfg.region != Region::Auto {
            match self.variant() {
                BoardVariant::Dogyuun | BoardVariant::DogyuunZ80 => {
                    j = match self.driver_cfg.region {
                        Region::Japan => 0x00,
                        Region::Usa => 0x10,
                        Region::Europe | Region::World => 0x30,
                        Region::Auto => j,
                    };
                }
                BoardVariant::Batsugun => {
                    j = match self.driver_cfg.region {
                        Region::Japan => 0xF0,
                        Region::Usa => 0xB0,
                        Region::Europe | Region::World => 0x90,
                        Region::Auto => j,
                    };
                }
                BoardVariant::Kbash => {
                    j = match self.driver_cfg.region {
                        Region::Japan => 0x00,
                        Region::Usa => 0x90,
                        Region::Europe | Region::World => 0x20,
                        Region::Auto => j,
                    };
                }
                BoardVariant::Ghox => {
                    j = match self.driver_cfg.region {
                        Region::Japan => 0x00,
                        Region::Usa => 0x01,
                        Region::Europe | Region::World => 0x02,
                        Region::Auto => j,
                    };
                }
                BoardVariant::Tekipaki if self.shortname != "whoopee" => {
                    j = match self.driver_cfg.region {
                        Region::Japan => 0x00,
                        Region::Usa => 0x01,
                        Region::Europe | Region::World => 0x02,
                        Region::Auto => j,
                    };
                }
                _ => {}
            }
        }
        if self.variant() == BoardVariant::Tekipaki {
            // Bit 4 high signifies HD647180X sound CPU is ready (latch empty).
            if !self.soundlatch_pending {
                j |= 0x10;
            } else {
                j &= !0x10;
            }
        }
        j
    }

    /// Updates Ghox horizontal paddle accumulators from pointer, sticks, and D-pad.
    fn update_ghox_paddles(&mut self) {
        if self.variant() != BoardVariant::Ghox {
            return;
        }
        let sens = f32::from(self.driver_cfg.analog_sensitivity_pct.clamp(25, 300)) / 100.0;
        for p in 0..2usize {
            let mut delta = 0.0f32;
            if p == 0 {
                delta += self.input.pointer.dx * 32.0 * sens;
            }
            let lx = f32::from(self.input.axes[p][0]) / 32767.0;
            let rx = f32::from(self.input.axes[p][2]) / 32767.0;
            let stick_x = if rx.abs() > lx.abs() { rx } else { lx };
            if stick_x.abs() > 0.10 {
                delta += stick_x * 6.0 * sens;
            }
            let pad = self.input.pads[p];
            if pad.has(ArcadePad::LEFT) || pad.has(ArcadePad::BTN5) {
                delta -= 5.0 * sens;
            }
            if pad.has(ArcadePad::RIGHT) || pad.has(ArcadePad::BTN6) {
                delta += 5.0 * sens;
            }
            self.paddle_accum[p] += delta;
            let whole = self.paddle_accum[p].trunc() as i32;
            self.paddle_accum[p] -= whole as f32;
            self.paddle_pos[p] = self.paddle_pos[p].wrapping_add(whole as i8);
        }
    }

    fn read_ghox_paddle_delta(&mut self, player: usize) -> u16 {
        let new_val = self.paddle_pos[player];
        let diff = new_val.wrapping_sub(self.old_paddle[player]);
        self.old_paddle[player] = new_val;
        u16::from(diff as u8)
    }

    // ------------------------------------------------------------------------
    // Lazy audio catch-up
    // ------------------------------------------------------------------------

    fn catch_up_ym(&mut self) {
        if !self.has_ym2151() {
            self.ym_master_cycle = self.master_cycle;
            return;
        }
        let delta = self.master_cycle.saturating_sub(self.ym_master_cycle);
        if delta == 0 {
            return;
        }
        self.ym_master_cycle = self.master_cycle;
        let (num, den) = self.ym_rate();
        let total = u128::from(self.ym_sample_rem) + u128::from(delta) * u128::from(num);
        let denom = u128::from(MASTER_CLOCK_HZ) * u128::from(den);
        let ticks = (total / denom) as usize;
        self.ym_sample_rem = (total % denom) as u64;

        if self.render_audio_now {
            for _ in 0..ticks {
                let (l, r) = self.ym2151.step_sample();
                self.ym_buf.push(l);
                self.ym_buf.push(r);
            }
        } else {
            self.ym2151.step_timers_only(ticks as u32);
        }
    }

    fn catch_up_opl(&mut self) {
        if !self.has_ym3812() {
            self.opl_master_cycle = self.master_cycle;
            return;
        }
        let delta = self.master_cycle.saturating_sub(self.opl_master_cycle);
        if delta == 0 {
            return;
        }
        self.opl_master_cycle = self.master_cycle;
        let (num, den) = self.opl_rate();
        let total = u128::from(self.opl_sample_rem) + u128::from(delta) * u128::from(num);
        let denom = u128::from(MASTER_CLOCK_HZ) * u128::from(den);
        let ticks = (total / denom) as usize;
        self.opl_sample_rem = (total % denom) as u64;

        if self.render_audio_now {
            for _ in 0..ticks {
                let s = self.ym3812.step_sample();
                self.opl_buf.push(s);
            }
        } else {
            self.ym3812.step_timers_only(ticks as u32);
        }
        self.hd180.ext_int0 = self.ym3812.irq();
    }

    fn catch_up_oki1(&mut self) {
        if !self.has_oki1() {
            self.oki1_master_cycle = self.master_cycle;
            return;
        }
        let delta = self.master_cycle.saturating_sub(self.oki1_master_cycle);
        if delta == 0 {
            return;
        }
        self.oki1_master_cycle = self.master_cycle;
        let (num, den) = self.oki1_rate();
        if num == 0 {
            return;
        }
        let total = u128::from(self.oki1_sample_rem) + u128::from(delta) * u128::from(num);
        let denom = u128::from(MASTER_CLOCK_HZ) * u128::from(den);
        let ticks = (total / denom) as usize;
        self.oki1_sample_rem = (total % denom) as u64;

        if self.render_audio_now {
            let rom = self.oki1_slice().to_vec();
            for _ in 0..ticks {
                self.oki1_buf.push(self.oki1.step_sample(&rom));
            }
        } else {
            let rom = self.oki1_slice().to_vec();
            for _ in 0..ticks {
                let _ = self.oki1.step_sample(&rom);
            }
        }
    }

    fn catch_up_oki2(&mut self) {
        if !self.has_oki2() {
            self.oki2_master_cycle = self.master_cycle;
            return;
        }
        let delta = self.master_cycle.saturating_sub(self.oki2_master_cycle);
        if delta == 0 {
            return;
        }
        self.oki2_master_cycle = self.master_cycle;
        let (num, den) = self.oki2_rate();
        let total = u128::from(self.oki2_sample_rem) + u128::from(delta) * u128::from(num);
        let denom = u128::from(MASTER_CLOCK_HZ) * u128::from(den);
        let ticks = (total / denom) as usize;
        self.oki2_sample_rem = (total % denom) as u64;

        if self.render_audio_now {
            for _ in 0..ticks {
                self.oki2_buf.push(self.oki2.step_sample(&self.oki2_rom));
            }
        } else {
            for _ in 0..ticks {
                let _ = self.oki2.step_sample(&self.oki2_rom);
            }
        }
    }

    // ------------------------------------------------------------------------
    // M68000 bus helpers
    // ------------------------------------------------------------------------

    fn current_hpos(&self, m68k_at: u64) -> u32 {
        let elapsed_m68k = m68k_at.saturating_sub(self.line_start_m68k_cycle);
        let m68k_hz = self.m68k_clock_hz().max(1);
        let px = (elapsed_m68k * (MASTER_CLOCK_HZ / 4)) / m68k_hz;
        (px as u32).min(TOTAL_HTOTAL - 1)
    }

    fn m68k_read_word(&mut self, addr: u32, m68k_at: u64) -> u16 {
        let a = addr & 0x00FF_FFFE;
        match self.variant() {
            BoardVariant::Dogyuun => match a {
                0x000000..=0x07FFFF => read_be16(&self.main_rom, a as usize),
                0x100000..=0x103FFF => read_be16(&self.main_ram, (a - 0x100000) as usize),
                0x200010 => u16::from(self.pad_byte(0)),
                0x200014 => u16::from(self.pad_byte(1)),
                0x200018 => u16::from(self.sys_byte()),
                0x210000..=0x21FFFF => {
                    let idx = ((a - 0x210000) >> 1) as usize;
                    u16::from(self.shared_ram[idx & 0x7FFF])
                }
                0x300000..=0x30000D => self.vdp0.read(a - 0x300000, self.current_scanline),
                0x400000..=0x400FFF => self.palette_ram[((a - 0x400000) >> 1) as usize],
                0x500000..=0x50000D => self
                    .vdp1
                    .as_mut()
                    .map_or(0xFFFF, |v| v.read(a - 0x500000, self.current_scanline)),
                0x700000 => Gp9001::vdpcount_r(self.current_scanline, self.current_hpos(m68k_at)),
                _ => 0xFFFF,
            },
            BoardVariant::DogyuunZ80 => match a {
                0x000000..=0x07FFFF => read_be16(&self.main_rom, a as usize),
                0x100000..=0x103FFF => read_be16(&self.main_ram, (a - 0x100000) as usize),
                0x218000..=0x218FFF => {
                    let idx = ((a - 0x218000) >> 1) as usize;
                    u16::from(self.shared_ram[idx & 0x7FF])
                }
                0x21C020 => u16::from(self.pad_byte(0)),
                0x21C024 => u16::from(self.pad_byte(1)),
                0x21C028 => u16::from(self.sys_byte()),
                0x21C02C => u16::from(self.dswa_byte()),
                0x21C030 => u16::from(self.dswb_byte()),
                0x300000..=0x30000D => self.vdp0.read(a - 0x300000, self.current_scanline),
                0x400000..=0x400FFF => self.palette_ram[((a - 0x400000) >> 1) as usize],
                0x500000..=0x50000D => self
                    .vdp1
                    .as_mut()
                    .map_or(0xFFFF, |v| v.read(a - 0x500000, self.current_scanline)),
                0x700000 => Gp9001::vdpcount_r(self.current_scanline, self.current_hpos(m68k_at)),
                _ => 0xFFFF,
            },
            BoardVariant::Fixeight => match a {
                0x000000..=0x07FFFF => read_be16(&self.main_rom, a as usize),
                0x100000..=0x103FFF => read_be16(&self.main_ram, (a - 0x100000) as usize),
                0x200000 => u16::from(self.pad_byte(0)),
                0x200004 => u16::from(self.pad_byte(1)),
                0x200008 => u16::from(self.pad_byte(2)),
                0x200010 => u16::from(self.sys_byte()),
                0x280000..=0x28FFFF => {
                    let idx = ((a - 0x280000) >> 1) as usize;
                    u16::from(self.shared_ram[idx & 0x7FFF])
                }
                0x300000..=0x30000D => self.vdp0.read(a - 0x300000, self.current_scanline),
                0x400000..=0x400FFF => self.palette_ram[((a - 0x400000) >> 1) as usize],
                0x500000..=0x501FFF => {
                    self.tx.as_ref().map_or(0, |t| t.read_videoram(((a - 0x500000) >> 1) as usize))
                }
                0x502000..=0x5021FF => self
                    .tx
                    .as_ref()
                    .map_or(0, |t| t.read_lineselect(((a - 0x502000) >> 1) as usize)),
                0x503000..=0x5031FF => self
                    .tx
                    .as_ref()
                    .map_or(0, |t| t.read_linescroll(((a - 0x503000) >> 1) as usize)),
                0x600000..=0x60FFFF => {
                    self.tx.as_ref().map_or(0, |t| t.read_gfxram(((a - 0x600000) >> 1) as usize))
                }
                0x800000 => Gp9001::vdpcount_r(self.current_scanline, self.current_hpos(m68k_at)),
                _ => 0xFFFF,
            },
            BoardVariant::FixeightBl => match a {
                0x000000..=0x0FFFFF => read_be16(&self.main_rom, a as usize),
                0x100000..=0x10FFFF => read_be16(&self.main_ram, (a - 0x100000) as usize),
                0x200000 => u16::from(self.pad_byte(0)),
                0x200004 => u16::from(self.pad_byte(1)),
                0x200008 => u16::from(self.pad_byte(2)),
                0x20000C => u16::from(self.dswb_byte()),
                0x200010 => u16::from(self.sys_byte()),
                0x200018 => {
                    self.catch_up_oki1();
                    u16::from(self.oki1.read_status())
                }
                0x20001C => u16::from(self.dswa_byte()),
                0x300000..=0x30000D => self.vdp0.read(a - 0x300000, self.current_scanline),
                0x400000..=0x400FFF => self.palette_ram[((a - 0x400000) >> 1) as usize],
                0x500000..=0x501FFF => {
                    self.tx.as_ref().map_or(0, |t| t.read_videoram(((a - 0x500000) >> 1) as usize))
                }
                0x700000 => Gp9001::vdpcount_r(self.current_scanline, self.current_hpos(m68k_at)),
                0x800000..=0x87FFFF => {
                    read_be16(&self.main_rom, (0x80000 + (a - 0x800000)) as usize)
                }
                _ => 0xFFFF,
            },
            BoardVariant::Vfive => match a {
                0x000000..=0x07FFFF => read_be16(&self.main_rom, a as usize),
                0x100000..=0x103FFF => read_be16(&self.main_ram, (a - 0x100000) as usize),
                0x200010 => u16::from(self.pad_byte(0)),
                0x200014 => u16::from(self.pad_byte(1)),
                0x200018 => u16::from(self.sys_byte()),
                0x210000..=0x21FFFF => {
                    let idx = ((a - 0x210000) >> 1) as usize;
                    u16::from(self.shared_ram[idx & 0x7FFF])
                }
                0x300000..=0x30000D => self.vdp0.read(a - 0x300000, self.current_scanline),
                0x400000..=0x400FFF => self.palette_ram[((a - 0x400000) >> 1) as usize],
                0x700000 => Gp9001::vdpcount_r(self.current_scanline, self.current_hpos(m68k_at)),
                _ => 0xFFFF,
            },
            BoardVariant::Batsugun => match a {
                0x000000..=0x07FFFF => read_be16(&self.main_rom, a as usize),
                0x100000..=0x10FFFF => read_be16(&self.main_ram, (a - 0x100000) as usize),
                0x200010 => u16::from(self.pad_byte(0)),
                0x200014 => u16::from(self.pad_byte(1)),
                0x200018 => u16::from(self.sys_byte()),
                0x210000..=0x21FFFF => {
                    let idx = ((a - 0x210000) >> 1) as usize;
                    u16::from(self.shared_ram[idx & 0x7FFF])
                }
                0x300000..=0x30000D => self.vdp0.read(a - 0x300000, self.current_scanline),
                0x400000..=0x400FFF => self.palette_ram[((a - 0x400000) >> 1) as usize],
                0x500000..=0x50000D => self
                    .vdp1
                    .as_mut()
                    .map_or(0xFFFF, |v| v.read(a - 0x500000, self.current_scanline)),
                0x700000 => Gp9001::vdpcount_r(self.current_scanline, self.current_hpos(m68k_at)),
                _ => 0xFFFF,
            },
            BoardVariant::BatsugunBl => match a {
                0x000000..=0x07FFFF => read_be16(&self.main_rom, a as usize),
                0x100000..=0x10FFFF => read_be16(&self.main_ram, (a - 0x100000) as usize),
                0x200008 => {
                    self.catch_up_oki1();
                    u16::from(self.oki1.read_status())
                }
                0x200010 => u16::from(self.pad_byte(0)),
                0x200014 => u16::from(self.pad_byte(1)),
                0x200018 => u16::from(self.sys_byte()),
                0x21F004 => u16::from(self.dswa_byte()),
                0x21F006 => u16::from(self.dswb_byte()),
                0x21F008 => u16::from(self.jmpr_byte()),
                0x300000..=0x30000D => self.vdp0.read(a - 0x300000, self.current_scanline),
                0x400000..=0x400FFF => self.palette_ram[((a - 0x400000) >> 1) as usize],
                0x500000..=0x50000D => self
                    .vdp1
                    .as_mut()
                    .map_or(0xFFFF, |v| v.read(a - 0x500000, self.current_scanline)),
                0x700000 => Gp9001::vdpcount_r(self.current_scanline, self.current_hpos(m68k_at)),
                _ => 0xFFFF,
            },
            BoardVariant::Kbash => match a {
                0x000000..=0x07FFFF => read_be16(&self.main_rom, a as usize),
                0x100000..=0x103FFF => read_be16(&self.main_ram, (a - 0x100000) as usize),
                0x200000..=0x200FFF => {
                    let idx = ((a - 0x200000) >> 1) as usize;
                    u16::from(self.shared_ram[idx & 0x7FF])
                }
                0x208010 => u16::from(self.pad_byte(0)),
                0x208014 => u16::from(self.pad_byte(1)),
                0x208018 => u16::from(self.sys_byte()),
                0x300000..=0x30000D => self.vdp0.read(a - 0x300000, self.current_scanline),
                0x400000..=0x400FFF => self.palette_ram[((a - 0x400000) >> 1) as usize],
                0x700000 => Gp9001::vdpcount_r(self.current_scanline, self.current_hpos(m68k_at)),
                _ => 0xFFFF,
            },
            BoardVariant::Kbash2 => match a {
                0x000000..=0x07FFFF => read_be16(&self.main_rom, a as usize),
                0x100000..=0x10401F => read_be16(&self.main_ram, (a - 0x100000) as usize),
                0x200004 => u16::from(self.dswa_byte()),
                0x200008 => u16::from(self.dswb_byte()),
                0x20000C => u16::from(self.jmpr_byte()),
                0x200010 => u16::from(self.pad_byte(0)),
                0x200014 => u16::from(self.pad_byte(1)),
                0x200018 => u16::from(self.sys_byte()),
                0x200020 => {
                    self.catch_up_oki2();
                    u16::from(self.oki2.read_status())
                }
                0x200024 => {
                    self.catch_up_oki1();
                    u16::from(self.oki1.read_status())
                }
                0x20002C => Gp9001::vdpcount_r(self.current_scanline, self.current_hpos(m68k_at)),
                0x300000..=0x30000D => self.vdp0.read(a - 0x300000, self.current_scanline),
                0x400000..=0x400FFF => self.palette_ram[((a - 0x400000) >> 1) as usize],
                _ => 0xFFFF,
            },
            BoardVariant::Ghox => match a {
                0x000000..=0x03FFFF => read_be16(&self.main_rom, a as usize),
                0x040000 => self.read_ghox_paddle_delta(1),
                0x080000..=0x083FFF => read_be16(&self.main_ram, (a - 0x080000) as usize),
                0x0C0000..=0x0C0FFF => self.palette_ram[((a - 0x0C0000) >> 1) as usize],
                0x100000 => self.read_ghox_paddle_delta(0),
                0x140000..=0x14000D => self.vdp0.read(a - 0x140000, self.current_scanline),
                0x180000..=0x180FFF => {
                    let idx = ((a - 0x180000) >> 1) as usize;
                    u16::from(self.shared_ram[idx & 0x7FF])
                }
                0x18100C => u16::from(self.jmpr_byte()),
                _ => 0xFFFF,
            },
            BoardVariant::Tekipaki => match a {
                0x000000..=0x03FFFF => read_be16(&self.main_rom, a as usize),
                0x080000..=0x082FFF => read_be16(&self.main_ram, (a - 0x080000) as usize),
                0x0C0000..=0x0C0FFF => self.palette_ram[((a - 0x0C0000) >> 1) as usize],
                0x140000..=0x14000D => self.vdp0.read(a - 0x140000, self.current_scanline),
                0x180000 => u16::from(self.dswa_byte()),
                0x180010 => u16::from(self.dswb_byte()),
                0x180020 => u16::from(self.sys_byte()),
                0x180030 => u16::from(self.jmpr_byte()),
                0x180050 => u16::from(self.pad_byte(0)),
                0x180060 => u16::from(self.pad_byte(1)),
                _ => 0xFFFF,
            },
        }
    }

    fn m68k_write_word(&mut self, addr: u32, val: u16, mask: u16) {
        let a = addr & 0x00FF_FFFE;
        match self.variant() {
            BoardVariant::Dogyuun => match a {
                0x100000..=0x103FFF => {
                    write_be16(&mut self.main_ram, (a - 0x100000) as usize, val, mask)
                }
                0x20001C if (mask & 0x00FF) != 0 => {
                    self.audio_in_reset = (val & 0x0020) == 0;
                }
                0x210000..=0x21FFFF if (mask & 0x00FF) != 0 => {
                    let idx = ((a - 0x210000) >> 1) as usize;
                    self.shared_ram[idx & 0x7FFF] = val as u8;
                }
                0x300000..=0x30000D => self.vdp0.write(a - 0x300000, val, mask),
                0x400000..=0x400FFF => {
                    let idx = ((a - 0x400000) >> 1) as usize;
                    self.palette_ram[idx] = (self.palette_ram[idx] & !mask) | (val & mask);
                }
                0x500000..=0x50000D => {
                    if let Some(ref mut v1) = self.vdp1 {
                        v1.write(a - 0x500000, val, mask);
                    }
                }
                _ => {}
            },
            BoardVariant::DogyuunZ80 => match a {
                0x100000..=0x103FFF => {
                    write_be16(&mut self.main_ram, (a - 0x100000) as usize, val, mask)
                }
                0x218000..=0x218FFF if (mask & 0x00FF) != 0 => {
                    let idx = ((a - 0x218000) >> 1) as usize;
                    self.shared_ram[idx & 0x7FF] = val as u8;
                }
                0x21C01C if (mask & 0x00FF) != 0 => {
                    self.audio_in_reset = (val & 0x0010) == 0;
                }
                0x300000..=0x30000D => self.vdp0.write(a - 0x300000, val, mask),
                0x400000..=0x400FFF => {
                    let idx = ((a - 0x400000) >> 1) as usize;
                    self.palette_ram[idx] = (self.palette_ram[idx] & !mask) | (val & mask);
                }
                0x500000..=0x50000D => {
                    if let Some(ref mut v1) = self.vdp1 {
                        v1.write(a - 0x500000, val, mask);
                    }
                }
                _ => {}
            },
            BoardVariant::Fixeight => match a {
                0x100000..=0x103FFF => {
                    write_be16(&mut self.main_ram, (a - 0x100000) as usize, val, mask)
                }
                0x280000..=0x28FFFF if (mask & 0x00FF) != 0 => {
                    let idx = ((a - 0x280000) >> 1) as usize;
                    self.shared_ram[idx & 0x7FFF] = val as u8;
                }
                0x300000..=0x30000D => self.vdp0.write(a - 0x300000, val, mask),
                0x400000..=0x400FFF => {
                    let idx = ((a - 0x400000) >> 1) as usize;
                    self.palette_ram[idx] = (self.palette_ram[idx] & !mask) | (val & mask);
                }
                0x500000..=0x501FFF => {
                    if let Some(ref mut tx) = self.tx {
                        tx.write_videoram(((a - 0x500000) >> 1) as usize, val, mask);
                    }
                }
                0x502000..=0x5021FF => {
                    if let Some(ref mut tx) = self.tx {
                        tx.write_lineselect(((a - 0x502000) >> 1) as usize, val, mask);
                    }
                }
                0x503000..=0x5031FF => {
                    if let Some(ref mut tx) = self.tx {
                        tx.write_linescroll(((a - 0x503000) >> 1) as usize, val, mask);
                    }
                }
                0x600000..=0x60FFFF => {
                    if let Some(ref mut tx) = self.tx {
                        tx.write_gfxram(((a - 0x600000) >> 1) as usize, val, mask);
                    }
                }
                0x700000 if (mask & 0x00FF) != 0 => {
                    self.audio_in_reset = (val & 0x0008) == 0;
                }
                _ => {}
            },
            BoardVariant::FixeightBl => match a {
                0x100000..=0x10FFFF => {
                    write_be16(&mut self.main_ram, (a - 0x100000) as usize, val, mask)
                }
                0x200014 if (mask & 0x00FF) != 0 => {
                    let bank = (val as u8) & 7;
                    if bank <= 4 {
                        self.catch_up_oki1();
                        self.oki1_bank = bank;
                        self.rebuild_oki1_window();
                    }
                }
                0x200018 if (mask & 0x00FF) != 0 => {
                    self.catch_up_oki1();
                    let rom = self.oki1_slice().to_vec();
                    self.oki1.write(val as u8, &rom);
                }
                0x300000..=0x30000D => self.vdp0.write(a - 0x300000, val, mask),
                0x400000..=0x400FFF => {
                    let idx = ((a - 0x400000) >> 1) as usize;
                    self.palette_ram[idx] = (self.palette_ram[idx] & !mask) | (val & mask);
                }
                0x500000..=0x501FFF => {
                    if let Some(ref mut tx) = self.tx {
                        tx.write_videoram(((a - 0x500000) >> 1) as usize, val, mask);
                    }
                }
                _ => {}
            },
            BoardVariant::Vfive => match a {
                0x100000..=0x103FFF => {
                    write_be16(&mut self.main_ram, (a - 0x100000) as usize, val, mask)
                }
                0x20001C if (mask & 0x00FF) != 0 => {
                    self.audio_in_reset = (val & 0x0010) == 0;
                }
                0x210000..=0x21FFFF if (mask & 0x00FF) != 0 => {
                    let idx = ((a - 0x210000) >> 1) as usize;
                    self.shared_ram[idx & 0x7FFF] = val as u8;
                }
                0x300000..=0x30000D => self.vdp0.write(a - 0x300000, val, mask),
                0x400000..=0x400FFF => {
                    let idx = ((a - 0x400000) >> 1) as usize;
                    self.palette_ram[idx] = (self.palette_ram[idx] & !mask) | (val & mask);
                }
                _ => {}
            },
            BoardVariant::Batsugun => match a {
                0x100000..=0x10FFFF => {
                    write_be16(&mut self.main_ram, (a - 0x100000) as usize, val, mask)
                }
                0x20001C if (mask & 0x00FF) != 0 => {
                    self.audio_in_reset = (val & 0x0020) == 0;
                }
                0x210000..=0x21FFFF if (mask & 0x00FF) != 0 => {
                    let idx = ((a - 0x210000) >> 1) as usize;
                    self.shared_ram[idx & 0x7FFF] = val as u8;
                }
                0x300000..=0x30000D => self.vdp0.write(a - 0x300000, val, mask),
                0x400000..=0x400FFF => {
                    let idx = ((a - 0x400000) >> 1) as usize;
                    self.palette_ram[idx] = (self.palette_ram[idx] & !mask) | (val & mask);
                }
                0x500000..=0x50000D => {
                    if let Some(ref mut v1) = self.vdp1 {
                        v1.write(a - 0x500000, val, mask);
                    }
                }
                _ => {}
            },
            BoardVariant::BatsugunBl => match a {
                0x100000..=0x10FFFF => {
                    write_be16(&mut self.main_ram, (a - 0x100000) as usize, val, mask)
                }
                0x200004 if (mask & 0x00FF) != 0 => {
                    let bank = (val as u8) & 7;
                    if bank <= 4 {
                        self.catch_up_oki1();
                        self.oki1_bank = bank;
                        self.rebuild_oki1_window();
                    }
                }
                0x200008 if (mask & 0x00FF) != 0 => {
                    self.catch_up_oki1();
                    let rom = self.oki1_slice().to_vec();
                    self.oki1.write(val as u8, &rom);
                }
                0x300000..=0x30000D => self.vdp0.write(a - 0x300000, val, mask),
                0x400000..=0x400FFF => {
                    let idx = ((a - 0x400000) >> 1) as usize;
                    self.palette_ram[idx] = (self.palette_ram[idx] & !mask) | (val & mask);
                }
                0x500000..=0x50000D => {
                    if let Some(ref mut v1) = self.vdp1 {
                        v1.write(a - 0x500000, val, mask);
                    }
                }
                _ => {}
            },
            BoardVariant::Kbash => match a {
                0x100000..=0x103FFF => {
                    write_be16(&mut self.main_ram, (a - 0x100000) as usize, val, mask)
                }
                0x200000..=0x200FFF if (mask & 0x00FF) != 0 => {
                    let idx = ((a - 0x200000) >> 1) as usize;
                    self.shared_ram[idx & 0x7FF] = val as u8;
                }
                0x300000..=0x30000D => self.vdp0.write(a - 0x300000, val, mask),
                0x400000..=0x400FFF => {
                    let idx = ((a - 0x400000) >> 1) as usize;
                    self.palette_ram[idx] = (self.palette_ram[idx] & !mask) | (val & mask);
                }
                _ => {}
            },
            BoardVariant::Kbash2 => match a {
                0x100000..=0x10401F => {
                    write_be16(&mut self.main_ram, (a - 0x100000) as usize, val, mask)
                }
                0x200020 if (mask & 0x00FF) != 0 => {
                    self.catch_up_oki2();
                    self.oki2.write(val as u8, &self.oki2_rom);
                }
                0x200024 if (mask & 0x00FF) != 0 => {
                    self.catch_up_oki1();
                    let rom = self.oki1_slice().to_vec();
                    self.oki1.write(val as u8, &rom);
                }
                0x200028 if (mask & 0x00FF) != 0 => {
                    self.catch_up_oki1();
                    self.oki1_bank = (val as u8) & 1;
                }
                0x300000..=0x30000D => self.vdp0.write(a - 0x300000, val, mask),
                0x400000..=0x400FFF => {
                    let idx = ((a - 0x400000) >> 1) as usize;
                    self.palette_ram[idx] = (self.palette_ram[idx] & !mask) | (val & mask);
                }
                _ => {}
            },
            BoardVariant::Ghox => match a {
                0x080000..=0x083FFF => {
                    write_be16(&mut self.main_ram, (a - 0x080000) as usize, val, mask)
                }
                0x0C0000..=0x0C0FFF => {
                    let idx = ((a - 0x0C0000) >> 1) as usize;
                    self.palette_ram[idx] = (self.palette_ram[idx] & !mask) | (val & mask);
                }
                0x140000..=0x14000D => self.vdp0.write(a - 0x140000, val, mask),
                0x180000..=0x180FFF if (mask & 0x00FF) != 0 => {
                    let idx = ((a - 0x180000) >> 1) as usize;
                    self.shared_ram[idx & 0x7FF] = val as u8;
                }
                _ => {}
            },
            BoardVariant::Tekipaki => match a {
                0x080000..=0x082FFF => {
                    write_be16(&mut self.main_ram, (a - 0x080000) as usize, val, mask)
                }
                0x0C0000..=0x0C0FFF => {
                    let idx = ((a - 0x0C0000) >> 1) as usize;
                    self.palette_ram[idx] = (self.palette_ram[idx] & !mask) | (val & mask);
                }
                0x140000..=0x14000D => self.vdp0.write(a - 0x140000, val, mask),
                0x180070 if (mask & 0x00FF) != 0 => {
                    self.soundlatch = val as u8;
                    self.soundlatch_pending = true;
                }
                _ => {}
            },
        }
    }

    // ------------------------------------------------------------------------
    // V25 bus helpers
    // ------------------------------------------------------------------------

    #[inline]
    fn v25_read_mem(&mut self, addr: u32) -> u8 {
        let a = addr & 0xF_FFFF;
        if (a & 0x80000) != 0 {
            let idx = (a & 0x7FFF) as usize;
            return match self.variant() {
                BoardVariant::Dogyuun
                | BoardVariant::Batsugun
                | BoardVariant::Vfive
                | BoardVariant::Fixeight => self.shared_ram[idx],
                BoardVariant::Kbash => self.audio_rom.get(idx).copied().unwrap_or(0xFF),
                _ => 0xFF,
            };
        }
        match self.variant() {
            BoardVariant::Dogyuun | BoardVariant::Batsugun => match a {
                0x00000 | 0x00001 => {
                    self.catch_up_ym();
                    self.ym2151.read_port((a & 1) as u8)
                }
                0x00004 => {
                    self.catch_up_oki1();
                    self.oki1.read_status()
                }
                _ => 0xFF,
            },
            BoardVariant::Vfive => match a {
                0x00000 | 0x00001 => {
                    self.catch_up_ym();
                    self.ym2151.read_port((a & 1) as u8)
                }
                _ => 0xFF,
            },
            BoardVariant::Fixeight => match a {
                0x00000 => self.pad_byte(0),
                0x00002 => self.pad_byte(1),
                0x00004 => self.pad_byte(2),
                0x0000A | 0x0000B => {
                    self.catch_up_ym();
                    self.ym2151.read_port((a & 1) as u8)
                }
                0x0000C => {
                    self.catch_up_oki1();
                    self.oki1.read_status()
                }
                _ => 0xFF,
            },
            BoardVariant::Kbash => match a {
                0x00000..=0x007FF => self.shared_ram[(a & 0x7FF) as usize],
                0x04000 | 0x04001 => {
                    self.catch_up_ym();
                    self.ym2151.read_port((a & 1) as u8)
                }
                0x04002 => {
                    self.catch_up_oki1();
                    self.oki1.read_status()
                }
                _ => 0xFF,
            },
            _ => 0xFF,
        }
    }

    #[inline]
    fn v25_write_mem(&mut self, addr: u32, val: u8) {
        let a = addr & 0xF_FFFF;
        if (a & 0x80000) != 0 {
            if matches!(
                self.variant(),
                BoardVariant::Dogyuun
                    | BoardVariant::Batsugun
                    | BoardVariant::Vfive
                    | BoardVariant::Fixeight
            ) {
                self.shared_ram[(a & 0x7FFF) as usize] = val;
            }
            return;
        }
        match self.variant() {
            BoardVariant::Dogyuun | BoardVariant::Batsugun => match a {
                0x00000..=0x00001 => {
                    self.catch_up_ym();
                    self.ym2151.write_port((a & 1) as u8, val);
                }
                0x00004 => {
                    self.catch_up_oki1();
                    let rom = self.oki1_slice().to_vec();
                    self.oki1.write(val, &rom);
                }
                _ => {}
            },
            BoardVariant::Vfive => {
                if a <= 0x00001 {
                    self.catch_up_ym();
                    self.ym2151.write_port((a & 1) as u8, val);
                }
            }
            BoardVariant::Fixeight => match a {
                0x0000A..=0x0000B => {
                    self.catch_up_ym();
                    self.ym2151.write_port((a & 1) as u8, val);
                }
                0x0000C => {
                    self.catch_up_oki1();
                    let rom = self.oki1_slice().to_vec();
                    self.oki1.write(val, &rom);
                }
                _ => {}
            },
            BoardVariant::Kbash => match a {
                0x00000..=0x007FF => self.shared_ram[(a & 0x7FF) as usize] = val,
                0x04000..=0x04001 => {
                    self.catch_up_ym();
                    self.ym2151.write_port((a & 1) as u8, val);
                }
                0x04002 => {
                    self.catch_up_oki1();
                    let rom = self.oki1_slice().to_vec();
                    self.oki1.write(val, &rom);
                }
                _ => {}
            },
            _ => {}
        }
    }

    fn v25_read_port(&self, port: u8) -> u8 {
        match self.variant() {
            BoardVariant::Dogyuun => match port {
                0 => self.dswa_byte() ^ 0xFF,
                1 => self.jmpr_byte() ^ 0xFF,
                3 => self.dswb_byte() ^ 0xFF,
                _ => 0xFF,
            },
            BoardVariant::Vfive | BoardVariant::Batsugun | BoardVariant::Kbash => match port {
                0 => self.dswb_byte() ^ 0xFF,
                1 => self.jmpr_byte() ^ 0xFF,
                3 => self.dswa_byte() ^ 0xFF,
                _ => 0xFF,
            },
            BoardVariant::Fixeight => match port {
                0 => {
                    let mut v = self.v25_p0_out & 0x7F;
                    if self.eeprom.output() {
                        v |= 0x80;
                    }
                    v
                }
                _ => 0xFF,
            },
            _ => 0xFF,
        }
    }

    fn v25_write_port(&mut self, port: u8, val: u8) {
        if self.variant() == BoardVariant::Fixeight && port == 0 {
            self.v25_p0_out = val;
            let cs = (val & 0x10) != 0;
            let clk = (val & 0x20) != 0;
            let di = (val & 0x40) != 0;
            self.eeprom.wire(cs, clk, di);
        }
    }

    // ------------------------------------------------------------------------
    // Video rendering
    // ------------------------------------------------------------------------

    fn render_frame(&mut self, fb: &mut Framebuffer) {
        match self.variant() {
            BoardVariant::Dogyuun | BoardVariant::DogyuunZ80 => {
                // Dogyuun: VDP 1 renders underneath, VDP 0 opaque pixels render on top.
                if let (Some(v1), Some(g1)) = (&self.vdp1, &self.gp1_gfx) {
                    v1.render(g1, &mut self.pen_buf1, &mut self.pri_buf);
                } else {
                    self.pen_buf1.fill(0);
                }
                self.vdp0.render(&self.gp0_gfx, &mut self.pen_buf0, &mut self.pri_buf);
                for i in 0..self.pen_buf0.len() {
                    if (self.pen_buf0[i] & 0x000F) == 0 {
                        self.pen_buf0[i] = self.pen_buf1[i];
                    }
                }
            }
            BoardVariant::Batsugun | BoardVariant::BatsugunBl => {
                // Batsugun GAL16V8B dual-GP9001 priority mixer (`batsugun.cpp`).
                self.vdp0.render(&self.gp0_gfx, &mut self.pen_buf0, &mut self.pri_buf);
                if let (Some(v1), Some(g1)) = (&self.vdp1, &self.gp1_gfx) {
                    v1.render(g1, &mut self.pen_buf1, &mut self.pri_buf);
                } else {
                    self.pen_buf1.fill(0);
                }
                for i in 0..self.pen_buf0.len() {
                    let g0 = self.pen_buf0[i];
                    let g1 = self.pen_buf1[i];
                    if (g1 & 0x000F) == 0 {
                        self.pen_buf0[i] = g0;
                    } else if (g0 & 0x000F) == 0 || (g0 & 0x0780) > (g1 & 0x0780) {
                        self.pen_buf0[i] = g1;
                    } else {
                        self.pen_buf0[i] = g0;
                    }
                }
            }
            _ => {
                self.vdp0.render(&self.gp0_gfx, &mut self.pen_buf0, &mut self.pri_buf);
                if let Some(ref tx) = self.tx {
                    tx.draw(&self.text_rom, &mut self.pen_buf0);
                }
            }
        }

        // Convert 15-bit xBGR_555 palette indices to RGBA8888.
        let mut pal_rgba = [[0u8; 4]; 2048];
        for (dst, &entry) in pal_rgba.iter_mut().zip(self.palette_ram.iter()) {
            let r = pal5bit((entry & 0x1F) as u8);
            let g = pal5bit(((entry >> 5) & 0x1F) as u8);
            let b = pal5bit(((entry >> 10) & 0x1F) as u8);
            *dst = [r, g, b, 0xFF];
        }
        let rgba = fb.rgba_mut();
        for (i, &pen) in self.pen_buf0.iter().enumerate() {
            let c = pal_rgba[usize::from(pen & 0x07FF)];
            let off = i * 4;
            rgba[off] = c[0];
            rgba[off + 1] = c[1];
            rgba[off + 2] = c[2];
            rgba[off + 3] = c[3];
        }
    }
}

#[inline]
fn read_be16(buf: &[u8], off: usize) -> u16 {
    if off + 1 < buf.len() { u16::from_be_bytes([buf[off], buf[off + 1]]) } else { 0xFFFF }
}

#[inline]
fn write_be16(buf: &mut [u8], off: usize, val: u16, mask: u16) {
    if off + 1 < buf.len() {
        let cur = u16::from_be_bytes([buf[off], buf[off + 1]]);
        let next = (cur & !mask) | (val & mask);
        let [hi, lo] = next.to_be_bytes();
        buf[off] = hi;
        buf[off + 1] = lo;
    }
}

// ============================================================================
// CPU Bus Adapters
// ============================================================================

struct Main68kBus<'a>(&'a mut ToaplanState);

impl M68kBus for Main68kBus<'_> {
    fn read_byte(&mut self, address: u32, at: u64) -> u8 {
        let word = self.0.m68k_read_word(address & !1, at);
        if (address & 1) == 0 { (word >> 8) as u8 } else { word as u8 }
    }

    fn read_word(&mut self, address: u32, at: u64) -> u16 {
        self.0.m68k_read_word(address, at)
    }

    fn write_byte(&mut self, address: u32, value: u8, _at: u64) {
        if (address & 1) == 0 {
            self.0.m68k_write_word(address & !1, u16::from(value) << 8, 0xFF00);
        } else {
            self.0.m68k_write_word(address & !1, u16::from(value), 0x00FF);
        }
    }

    fn write_word(&mut self, address: u32, value: u16, _at: u64) {
        self.0.m68k_write_word(address, value, 0xFFFF);
    }

    fn ipl(&mut self, at: u64) -> u8 {
        self.ipl_sampled(at.saturating_sub(4), at)
    }

    fn ipl_sampled(&mut self, sample: u64, _at: u64) -> u8 {
        if self.0.vdp0.vint_irq && sample > self.0.vint_at { self.0.vint_ipl() } else { 0 }
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.vdp0.vint_irq { (self.0.vint_at + 5).max(at) } else { u64::MAX }
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if matches!(self.0.variant(), BoardVariant::FixeightBl | BoardVariant::BatsugunBl)
            && level == 2
        {
            self.0.vdp0.vint_irq = false;
        }
        None
    }

    fn reset_peripherals(&mut self, _at: u64) {
        if matches!(
            self.0.variant(),
            BoardVariant::Dogyuun
                | BoardVariant::DogyuunZ80
                | BoardVariant::Fixeight
                | BoardVariant::Vfive
                | BoardVariant::Batsugun
        ) {
            self.0.audio_in_reset = true;
        }
    }

    #[inline(always)]
    fn write_may_affect_ipl(&self, addr: u32) -> bool {
        (addr & 0x00FF_FFFF) >= 0x14_0000
    }

    #[inline(always)]
    fn read_is_pure(&self, addr: u32) -> bool {
        let a = addr & 0x00FF_FFFF;
        a < 0x04_0000
    }
}

struct SoundV25Bus<'a>(&'a mut ToaplanState);

impl V30Bus for SoundV25Bus<'_> {
    #[inline(always)]
    fn read_u8(&mut self, addr: u32) -> u8 {
        self.0.v25_read_mem(addr)
    }

    #[inline(always)]
    fn read_u16(&mut self, addr: u32) -> u16 {
        let a = addr & 0xF_FFFF;
        if (a & 0x80000) != 0 {
            let idx = (a & 0x7FFF) as usize;
            if idx < 0x7FFF {
                match self.0.variant() {
                    BoardVariant::Dogyuun
                    | BoardVariant::Batsugun
                    | BoardVariant::Vfive
                    | BoardVariant::Fixeight => {
                        return u16::from_le_bytes([
                            self.0.shared_ram[idx],
                            self.0.shared_ram[idx + 1],
                        ]);
                    }
                    BoardVariant::Kbash if idx + 1 < self.0.audio_rom.len() => {
                        return u16::from_le_bytes([
                            self.0.audio_rom[idx],
                            self.0.audio_rom[idx + 1],
                        ]);
                    }
                    _ => {}
                }
            }
        }
        let lo = self.0.v25_read_mem(a);
        let hi = self.0.v25_read_mem((a + 1) & 0xF_FFFF);
        u16::from_le_bytes([lo, hi])
    }

    #[inline(always)]
    fn write_u8(&mut self, addr: u32, val: u8) {
        self.0.v25_write_mem(addr, val);
    }

    #[inline(always)]
    fn write_u16(&mut self, addr: u32, val: u16) {
        let a = addr & 0xF_FFFF;
        let [lo, hi] = val.to_le_bytes();
        if (a & 0x80000) != 0 {
            let idx = (a & 0x7FFF) as usize;
            if idx < 0x7FFF
                && matches!(
                    self.0.variant(),
                    BoardVariant::Dogyuun
                        | BoardVariant::Batsugun
                        | BoardVariant::Vfive
                        | BoardVariant::Fixeight
                )
            {
                self.0.shared_ram[idx] = lo;
                self.0.shared_ram[idx + 1] = hi;
                return;
            }
        }
        self.0.v25_write_mem(a, lo);
        self.0.v25_write_mem((a + 1) & 0xF_FFFF, hi);
    }

    #[inline(always)]
    fn fetch_u16(&mut self, addr: u32) -> u16 {
        self.read_u16(addr)
    }

    #[inline(always)]
    fn fetch_op_u8(&mut self, addr: u32) -> u8 {
        let raw = self.0.v25_read_mem(addr);
        if let Some(table) = self.0.v25_decrypt_table() { table[usize::from(raw)] } else { raw }
    }

    fn read_port(&mut self, port: u8) -> u8 {
        self.0.v25_read_port(port)
    }

    fn write_port(&mut self, port: u8, val: u8) {
        self.0.v25_write_port(port, val);
    }

    /// The upper half: the shared RAM, which the 68000 writes only between this CPU's runs, the
    /// sound ROM, or nothing. The V25 has no external interrupt input here.
    fn read_is_pure(&self, addr: u32) -> bool {
        addr & 0x80000 != 0
    }
}

struct SoundZ80Bus<'a>(&'a mut ToaplanState);

impl Z80Bus for SoundZ80Bus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        if self.0.has_hd180() {
            let phys = self.0.hd180.translate(addr);
            if let Some(idx) = self.0.hd180.iram_index(phys) {
                return self.0.hd180.iram[idx];
            }
            match self.0.variant() {
                BoardVariant::Ghox => match phys {
                    0x00000..=0x0FFFF => {
                        self.0.audio_rom.get(phys as usize).copied().unwrap_or(0xFF)
                    }
                    0x40000..=0x407FF => self.0.shared_ram[(phys - 0x40000) as usize],
                    0x80002 => self.0.dswa_byte(),
                    0x80004 => self.0.dswb_byte(),
                    0x80006 => 0x00,
                    0x80008 => self.0.pad_byte(0),
                    0x8000A => self.0.pad_byte(1),
                    0x8000C | 0x8000D => self.0.sys_byte(),
                    0x8000E..=0x8000F => {
                        self.0.catch_up_ym();
                        self.0.ym2151.read_port((phys & 1) as u8)
                    }
                    _ => 0xFF,
                },
                BoardVariant::Tekipaki => match phys {
                    0x00000..=0x07FFF => {
                        self.0.audio_rom.get(phys as usize).copied().unwrap_or(0xFF)
                    }
                    _ => 0xFF,
                },
                _ => 0xFF,
            }
        } else {
            // DogyuunZ80 (`dogyuunto`) Z80 sound map
            match addr {
                0x0000..=0x7FFF => self.0.audio_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
                0xC000..=0xC7FF => self.0.shared_ram[usize::from(addr - 0xC000)],
                0xE000..=0xE001 => {
                    self.0.catch_up_ym();
                    self.0.ym2151.read_port((addr & 1) as u8)
                }
                0xE004 => {
                    self.0.catch_up_oki1();
                    self.0.oki1.read_status()
                }
                _ => 0xFF,
            }
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        if self.0.has_hd180() {
            let phys = self.0.hd180.translate(addr);
            if let Some(idx) = self.0.hd180.iram_index(phys) {
                self.0.hd180.iram[idx] = val;
                return;
            }
            if self.0.variant() == BoardVariant::Ghox {
                match phys {
                    0x40000..=0x407FF => self.0.shared_ram[(phys - 0x40000) as usize] = val,
                    0x8000E..=0x8000F => {
                        self.0.catch_up_ym();
                        self.0.ym2151.write_port((phys & 1) as u8, val);
                    }
                    _ => {}
                }
            }
        } else {
            match addr {
                0xC000..=0xC7FF => self.0.shared_ram[usize::from(addr - 0xC000)] = val,
                0xE000..=0xE001 => {
                    self.0.catch_up_ym();
                    self.0.ym2151.write_port((addr & 1) as u8, val);
                }
                0xE004 => {
                    self.0.catch_up_oki1();
                    let rom = self.0.oki1_slice().to_vec();
                    self.0.oki1.write(val, &rom);
                }
                _ => {}
            }
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        if !self.0.has_hd180() {
            return 0xFF;
        }
        if self.0.hd180.is_hd647180_ext_io(port) {
            let pa = if self.0.soundlatch_pending { 0xFF } else { 0x00 };
            return self.0.hd180.read_ext_io((port & 0xFF) as u8, pa);
        }
        if self.0.hd180.is_internal_z180_io(port) {
            return self.0.hd180.read_z180_reg((port & 0x3F) as u8);
        }
        if self.0.variant() == BoardVariant::Tekipaki {
            match port & 0xFF {
                0x60 => {
                    if self.0.soundlatch_pending {
                        0xFF
                    } else {
                        0x00
                    }
                }
                0x82 => {
                    self.0.catch_up_opl();
                    self.0.ym3812.read_status()
                }
                0x84 => {
                    self.0.soundlatch_pending = false;
                    self.0.soundlatch
                }
                _ => 0xFF,
            }
        } else {
            0xFF
        }
    }

    fn output(&mut self, port: u16, val: u8, _at: u64) -> u32 {
        if !self.0.has_hd180() {
            return 0;
        }
        if self.0.hd180.is_hd647180_ext_io(port) {
            self.0.hd180.write_ext_io((port & 0xFF) as u8, val);
            return 0;
        }
        if self.0.hd180.is_internal_z180_io(port) {
            self.0.hd180.write_z180_reg((port & 0x3F) as u8, val);
            return 0;
        }
        if self.0.variant() == BoardVariant::Tekipaki {
            match port & 0xFF {
                0x82 => {
                    self.0.catch_up_opl();
                    self.0.ym3812.write_port(0, val);
                    self.0.hd180.ext_int0 = self.0.ym3812.irq();
                }
                0x83 => {
                    self.0.catch_up_opl();
                    self.0.ym3812.write_port(1, val);
                    self.0.hd180.ext_int0 = self.0.ym3812.irq();
                }
                _ => {}
            }
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        if self.0.has_hd180() { self.0.hd180.irq_pending() } else { false }
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.has_hd180() && self.0.hd180.irq_pending() { at } else { u64::MAX }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        if self.0.has_hd180() { self.0.hd180.irq_vector() } else { 0xFF }
    }
}

// ============================================================================
// ArcadeDriver implementation
// ============================================================================

/// Toaplan 2 GP9001 / NEC V25 / HD647180X arcade board driver.
pub struct ToaplanV30Board {
    desc: &'static RomSetDesc,
    m68k: M68kCpu,
    v25: V30,
    z80: Z80Cpu,
    prev_audio_in_reset: bool,
    state: ToaplanState,
    fb: Framebuffer,
    mixer: AudioMixer,
    audio_sample_rem: u64,
    frame_count: u64,
    m68k_cycle_rem: u64,
    audio_cycle_rem: u64,
}

impl ToaplanV30Board {
    /// Instantiates a Toaplan GP9001 / V25 / HD647180X board from a loaded ROM set.
    ///
    /// # Errors
    /// Returns an error if required ROM regions (`maincpu`, `gp9001` or `gp9001_0`) are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let profile = profile_for(rom_set.desc.shortname);
        let main_rom = rom_set
            .region("maincpu")
            .ok_or_else(|| {
                format!("missing 'maincpu' ROM region for '{}'", rom_set.desc.shortname)
            })?
            .to_vec();
        let audio_rom = rom_set.region("audiocpu").map(<[u8]>::to_vec).unwrap_or_default();

        let (gp0_rom, gp1_rom) = if let Some(g0) = rom_set.region("gp9001_0") {
            (g0, rom_set.region("gp9001_1"))
        } else if let Some(g) = rom_set.region("gp9001") {
            (g, None)
        } else {
            return Err(format!("missing 'gp9001' ROM region for '{}'", rom_set.desc.shortname));
        };

        let gp0_gfx = Gp9001Gfx::decode(gp0_rom);
        let gp1_gfx = gp1_rom.map(Gp9001Gfx::decode);
        let text_rom = rom_set.region("text").map(<[u8]>::to_vec).unwrap_or_default();
        let oki1_rom = rom_set.region("oki").map(<[u8]>::to_vec).unwrap_or_default();
        let oki2_rom = rom_set.region("musicoki").map(<[u8]>::to_vec).unwrap_or_default();
        let eeprom_default = rom_set.region("eeprom").map(<[u8]>::to_vec).unwrap_or_default();

        let main_ram_size = match profile.variant {
            BoardVariant::FixeightBl | BoardVariant::Batsugun | BoardVariant::BatsugunBl => 0x10000,
            BoardVariant::Kbash2 => 0x4020,
            BoardVariant::Tekipaki => 0x3000,
            _ => 0x4000,
        };
        let shared_ram_size = match profile.variant {
            BoardVariant::Dogyuun
            | BoardVariant::Fixeight
            | BoardVariant::Vfive
            | BoardVariant::Batsugun => 0x8000,
            BoardVariant::DogyuunZ80 | BoardVariant::Kbash | BoardVariant::Ghox => 0x800,
            _ => 0x800,
        };

        let tx = match profile.variant {
            BoardVariant::Fixeight => {
                Some(ToaplanTxTilemap::new(TxGfxMode::Truxton2Ram, 0x1D5, 0, 0x16A, 0, false))
            }
            BoardVariant::FixeightBl => {
                Some(ToaplanTxTilemap::new(TxGfxMode::StaticRom, 0, 0, 0, 0, true))
            }
            _ => None,
        };

        let mut eeprom = Eeprom93c46x16::new();
        if !eeprom_default.is_empty() {
            eeprom.load(&eeprom_default);
        }

        let vdp1 = if gp1_gfx.is_some() { Some(Gp9001::new(true, false)) } else { None };
        let oki1_window =
            if matches!(profile.variant, BoardVariant::FixeightBl | BoardVariant::BatsugunBl) {
                vec![0u8; 0x40000]
            } else {
                Vec::new()
            };

        let oki1_pin7_high = !matches!(
            profile.variant,
            BoardVariant::FixeightBl | BoardVariant::Batsugun | BoardVariant::BatsugunBl
        );
        let state = ToaplanState {
            profile,
            shortname: rom_set.desc.shortname,
            main_rom,
            audio_rom,
            gp0_gfx,
            gp1_gfx,
            text_rom,
            oki1_rom,
            oki2_rom,
            eeprom_default,
            main_ram: vec![0u8; main_ram_size],
            shared_ram: vec![0u8; shared_ram_size],
            vdp0: Gp9001::new(true, false),
            vdp1,
            tx,
            palette_ram: vec![0u16; 2048],
            pen_buf0: vec![0u16; SCREEN_WIDTH * SCREEN_HEIGHT],
            pen_buf1: vec![0u16; SCREEN_WIDTH * SCREEN_HEIGHT],
            pri_buf: vec![0u8; SCREEN_WIDTH * SCREEN_HEIGHT],
            audio_in_reset: false,
            soundlatch: 0,
            soundlatch_pending: false,
            hd180: Hd647180Peripherals::new(),
            v25_p0_out: 0,
            ym2151: Ym2151::new(),
            ym3812: Opl::ym3812(),
            oki1: Oki6295::new(oki1_pin7_high),
            oki2: Oki6295::new(true),
            oki1_bank: 0,
            oki1_window,
            eeprom,
            master_cycle: 0,
            line_start_master: 0,
            line_start_m68k_cycle: 0,
            current_scanline: 0,
            vint_at: 0,
            ym_master_cycle: 0,
            ym_sample_rem: 0,
            opl_master_cycle: 0,
            opl_sample_rem: 0,
            oki1_master_cycle: 0,
            oki1_sample_rem: 0,
            oki2_master_cycle: 0,
            oki2_sample_rem: 0,
            render_audio_now: false,
            ym_buf: Vec::with_capacity(2048),
            opl_buf: Vec::with_capacity(1024),
            oki1_buf: Vec::with_capacity(512),
            oki2_buf: Vec::with_capacity(512),
            input: FrameInput::default(),
            driver_cfg: *config,
            paddle_accum: [0.0; 2],
            paddle_pos: [0; 2],
            old_paddle: [0; 2],
        };

        let z80 = if matches!(profile.variant, BoardVariant::Ghox | BoardVariant::Tekipaki) {
            Z80Cpu::new_z180()
        } else {
            crate::z80::power_on()
        };

        let mut board = Self {
            desc: rom_set.desc,
            m68k: M68kCpu::new(),
            v25: V30::with_model(V30Model::V25),
            z80,
            prev_audio_in_reset: false,
            state,
            fb: Framebuffer::new(SCREEN_WIDTH as u32, SCREEN_HEIGHT as u32),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_sample_rem: 0,
            frame_count: 0,
            m68k_cycle_rem: 0,
            audio_cycle_rem: 0,
        };
        board.reset();
        Ok(board)
    }

    /// Runs `line`, the 68000 from cycle `m68k.0` to `m68k.1`; `first` is the frame after power
    /// on, whose VBLANK has raised nothing.
    fn step_scanline(&mut self, line: u32, first: bool, m68k: (i64, i64)) {
        self.state.current_scanline = line;
        self.state.line_start_master = self.state.master_cycle;
        self.state.line_start_m68k_cycle = self.m68k.cycles();

        // Each VBLANK but the one at power on shifts the sprite buffer and sets the VINT for line
        // 0xE6 (MAME `gp9001.cpp` `screen_eof`).
        if line == VBLANK_LINE && !first {
            self.state.vdp0.screen_eof();
            if let Some(ref mut v1) = self.state.vdp1 {
                v1.screen_eof();
            }
        }
        if line == VINT_LINE && !first {
            self.state.vdp0.raise_vint();
            self.state.vint_at = m68k.0.max(0) as u64;
            self.m68k.invalidate_irq_cache();
        }

        let audio_hz = self.state.audio_cpu_clock_hz();
        let audio_budget = if audio_hz > 0 {
            let a_num = self.audio_cycle_rem + MASTER_CYCLES_PER_LINE * audio_hz;
            let b = (a_num / MASTER_CLOCK_HZ) as u32;
            self.audio_cycle_rem = a_num % MASTER_CLOCK_HZ;
            b
        } else {
            0
        };

        // Run in 2 sub-slices per scanline for tight 68k <-> audio CPU synchronization.
        let slices = 2u32;
        let audio_slice = audio_budget / slices;
        let master_slice = MASTER_CYCLES_PER_LINE / u64::from(slices);

        for s in 0..slices {
            let a_cyc = if s + 1 == slices { audio_budget - audio_slice * s } else { audio_slice };

            {
                let target =
                    (m68k.0 + (m68k.1 - m68k.0) * i64::from(s + 1) / i64::from(slices)) as u64;
                let mut bus = Main68kBus(&mut self.state);
                crate::trace::run_m68k(&mut self.m68k, &mut bus, target, |_| true);
            }

            // Detect reset transitions on the audio CPU.
            let in_reset = self.state.audio_in_reset;
            if in_reset && !self.prev_audio_in_reset {
                if self.state.has_v25() {
                    self.v25.reset();
                } else if self.state.has_z80() || self.state.has_hd180() {
                    self.z80.reset();
                    self.state.hd180.reset();
                }
            }
            self.prev_audio_in_reset = in_reset;

            if !in_reset && a_cyc > 0 {
                if self.state.has_v25() {
                    let mut bus = SoundV25Bus(&mut self.state);
                    let _ = self.v25.run(&mut bus, a_cyc);
                } else if self.state.has_hd180() {
                    let start = self.z80.cycles();
                    let target = start + u64::from(a_cyc);
                    let mut bus = SoundZ80Bus(&mut self.state);
                    self.z80.run(&mut bus, target);
                    let ran = self.z80.cycles().saturating_sub(start) as u32;
                    self.state.hd180.step_timers(ran);
                } else if self.state.has_z80() {
                    let target = self.z80.cycles() + u64::from(a_cyc);
                    let mut bus = SoundZ80Bus(&mut self.state);
                    self.z80.run(&mut bus, target);
                }
            }

            self.state.master_cycle += master_slice;
            if self.state.has_ym3812() {
                self.state.catch_up_opl();
            }
        }
    }
}

impl ArcadeDriver for ToaplanV30Board {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        match self.state.variant() {
            BoardVariant::Dogyuun => {
                "M68000 12.5MHz + NEC V25 + 2x GP9001 + YM2151 + OKI6295".to_owned()
            }
            BoardVariant::DogyuunZ80 => {
                "M68000 12MHz + Z80 + 2x GP9001 + YM2151 + OKI6295".to_owned()
            }
            BoardVariant::Fixeight => {
                "M68000 16MHz + NEC V25 + GP9001 + TxRAM + YM2151 + OKI6295 + 93C46".to_owned()
            }
            BoardVariant::FixeightBl => "M68000 10MHz + GP9001 + TxROM + OKI6295".to_owned(),
            BoardVariant::Vfive => "M68000 10MHz + NEC V25 + GP9001 + YM2151".to_owned(),
            BoardVariant::Batsugun => {
                "M68000 16MHz + NEC V25 + 2x GP9001 + YM2151 + OKI6295".to_owned()
            }
            BoardVariant::BatsugunBl => "M68000 16MHz + 2x GP9001 + OKI6295".to_owned(),
            BoardVariant::Kbash => "M68000 16MHz + NEC V25 + GP9001 + YM2151 + OKI6295".to_owned(),
            BoardVariant::Kbash2 => "M68000 16MHz + GP9001 + 2x OKI6295".to_owned(),
            BoardVariant::Ghox => "M68000 10MHz + HD647180X + GP9001 + YM2151".to_owned(),
            BoardVariant::Tekipaki => "M68000 10MHz + HD647180X + GP9001 + YM3812".to_owned(),
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.input = *input;
        self.state.render_audio_now = render_audio;
        self.state.update_ghox_paddles();

        self.state.ym_buf.clear();
        self.state.opl_buf.clear();
        self.state.oki1_buf.clear();
        self.state.oki2_buf.clear();

        // 432x262 pixels at 27 MHz / 4: frames start at VBLANK (line 240), the 68000 on its clock.
        let m68k_hz = self.state.m68k_clock_hz();
        let (start, end) = crate::frame::bounds_rate(
            self.m68k.cycles(),
            m68k_hz,
            MASTER_CLOCK_HZ,
            MASTER_CYCLES_PER_FRAME,
        );
        let span = end as i64 - start;
        let lines = i64::from(TOTAL_VTOTAL);
        let first = start < 0;
        for i in 0..TOTAL_VTOTAL {
            let line = (VBLANK_LINE + i) % TOTAL_VTOTAL;
            let l = i64::from(i);
            self.step_scanline(
                line,
                first,
                (start + span * l / lines, start + span * (l + 1) / lines),
            );
        }
        if render_video {
            self.state.render_frame(&mut self.fb);
        }

        // Flush sound chips to exact end-of-frame master cycle.
        self.state.catch_up_ym();
        self.state.catch_up_opl();
        self.state.catch_up_oki1();
        self.state.catch_up_oki2();

        let num = self.audio_sample_rem + MASTER_CYCLES_PER_FRAME * u64::from(DEFAULT_SAMPLE_RATE);
        let out_frames = (num / MASTER_CLOCK_HZ) as usize;
        self.audio_sample_rem = num % MASTER_CLOCK_HZ;

        self.mixer.begin_frame(out_frames);
        if render_audio {
            if !self.state.ym_buf.is_empty() {
                self.mixer.mix_resampled_sum(&self.state.ym_buf, route(0.50, YM2151));
            }
            if !self.state.opl_buf.is_empty() {
                self.mixer.mix_resampled_mono(&self.state.opl_buf, route(1.0, OPL));
            }
            if !self.state.oki1_buf.is_empty() {
                self.mixer.mix_resampled_mono(&self.state.oki1_buf, route(0.50, MSM6295));
            }
            if !self.state.oki2_buf.is_empty() {
                self.mixer.mix_resampled_mono(&self.state.oki2_buf, route(0.50, MSM6295));
            }
        }
        let _ = self.mixer.finish_frame(false);
        self.frame_count = self.frame_count.wrapping_add(1);
    }

    fn reset(&mut self) {
        self.state.reset();
        {
            let mut bus = Main68kBus(&mut self.state);
            crate::m68k::reset(&mut self.m68k, &mut bus);
        }
        self.v25.reset();
        self.z80.reset();
        self.prev_audio_in_reset = self.state.audio_in_reset;
        self.mixer.reset();
        self.audio_sample_rem = 0;
        self.frame_count = 0;
        self.m68k_cycle_rem = 0;
        self.audio_cycle_rem = 0;
        self.fb.clear([0, 0, 0, 0xFF]);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame {
            width: SCREEN_WIDTH as u32,
            height: SCREEN_HEIGHT as u32,
            rgba: self.fb.rgba(),
        }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.state.driver_cfg = *config;
    }

    fn fast_boot_frames(&self) -> usize {
        180
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TPV2", 1, |io, _| {
            self.m68k.state(io);
            self.v25.state(io);
            self.z80.state(io);
            self.prev_audio_in_reset.state(io);
            io.bytes(&mut self.state.main_ram);
            io.bytes(&mut self.state.shared_ram);
            self.state.vdp0.state(io);
            if let Some(ref mut v1) = self.state.vdp1 {
                v1.state(io);
            }
            if let Some(ref mut tx) = self.state.tx {
                tx.state(io);
            }
            state_u16_slice(io, &mut self.state.palette_ram);
            self.state.audio_in_reset.state(io);
            self.state.soundlatch.state(io);
            self.state.soundlatch_pending.state(io);
            self.state.hd180.state(io);
            self.state.v25_p0_out.state(io);
            self.state.ym2151.state(io);
            self.state.ym3812.state(io);
            self.state.oki1.state(io);
            self.state.oki2.state(io);
            self.state.oki1_bank.state(io);
            if io.loading() {
                self.state.rebuild_oki1_window();
            }
            self.state.eeprom.state(io);
            self.state.master_cycle.state(io);
            self.state.line_start_master.state(io);
            self.state.line_start_m68k_cycle.state(io);
            self.state.current_scanline.state(io);
            self.state.ym_master_cycle.state(io);
            self.state.ym_sample_rem.state(io);
            self.state.opl_master_cycle.state(io);
            self.state.opl_sample_rem.state(io);
            self.state.oki1_master_cycle.state(io);
            self.state.oki1_sample_rem.state(io);
            self.state.oki2_master_cycle.state(io);
            self.state.oki2_sample_rem.state(io);
            self.state.paddle_pos.state(io);
            self.state.old_paddle.state(io);
            self.mixer.state(io);
            self.audio_sample_rem.state(io);
            self.frame_count.state(io);
            self.m68k_cycle_rem.state(io);
            self.audio_cycle_rem.state(io);
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        if self.state.variant() == BoardVariant::Fixeight {
            Some(self.state.eeprom.data())
        } else {
            None
        }
    }

    fn load_nvram(&mut self, data: &[u8]) {
        if self.state.variant() == BoardVariant::Fixeight {
            if data.is_empty() {
                self.state.eeprom.load(&self.state.eeprom_default);
            } else {
                self.state.eeprom.load(data);
            }
        }
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.state.main_ram)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn toaplan_v30_manifests_have_unique_shortnames_and_valid_drivers() {
        let drvs = drivers();
        assert_eq!(drvs.len(), 7);
        let drv_ids: HashSet<&str> = drvs.iter().map(|d| d.driver_id).collect();
        assert_eq!(drv_ids.len(), 7);

        let sets = rom_sets();
        assert_eq!(sets.len(), 40);
        let mut seen = HashSet::new();
        let mut parents = 0usize;
        let mut clones = 0usize;
        for s in &sets {
            assert!(seen.insert(s.shortname), "duplicate shortname '{}'", s.shortname);
            assert!(
                drv_ids.contains(s.driver_id),
                "ROM set '{}' references unknown driver '{}'",
                s.shortname,
                s.driver_id
            );
            if s.parent.is_some() {
                clones += 1;
            } else {
                parents += 1;
            }
        }
        assert_eq!(parents, 8);
        assert_eq!(clones, 32);
    }

    #[test]
    fn eeprom93c46_read_write_and_state_roundtrip() {
        let mut ee = Eeprom93c46x16::new();
        let mut init = [0u8; 128];
        init[0] = 0xAB;
        init[1] = 0xCD;
        init[2] = 0x12;
        init[3] = 0x34;
        ee.load(&init);

        // Clock READ addr 0: start=1, op=10, addr=000000
        let send = |ee: &mut Eeprom93c46x16, bits: &[bool]| {
            for &b in bits {
                ee.wire(true, false, b);
                ee.wire(true, true, b);
            }
        };
        send(&mut ee, &[true, true, false, false, false, false, false, false, false]);
        assert!(!ee.output(), "dummy 0 bit expected after READ address");
        let mut word = 0u16;
        for _ in 0..16 {
            ee.wire(true, false, false);
            ee.wire(true, true, false);
            word = (word << 1) | u16::from(ee.output());
        }
        assert_eq!(word, 0xABCD);
        ee.wire(false, false, false);

        let mut save = StateIo::save();
        ee.state(&mut save);
        let bytes = save.into_bytes();
        let mut restored = Eeprom93c46x16::new();
        let mut load = StateIo::load(bytes);
        restored.state(&mut load);
        assert_eq!(restored.data(), ee.data());
    }
}
