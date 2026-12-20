//! Data East DEC0 / DEC1 arcade board driver (`dec0`, `dec1`).
//!
//! Covers all 32 DEC0/DEC1 sets in the arcade library:
//! - Heavy Barrel (`hbarrel`, `hbarrelu`, `hbarrelua`) with 12-way rotary sticks and I8751 MCU
//! - Bad Dudes vs. Dragonninja (`baddudes`, `drgninja`, `drgninjab`, `drgninjab2`)
//! - Birdie Try (`birdtry`, `birdtrya`, `birdtryb`) with dual uPD4701A trackballs and I8751 MCU
//! - RoboCop (`robocop`, `robocopw`, `robocopj`, `robocopu`, `robocopu0`, `robocopb`) with
//!   HuC6280 sub CPU and MB8421 dual-port mailbox RAM
//! - Hippodrome / Fighting Fantasy (`hippodrm`, `ffantasy`, `ffantasyj`, `ffantasya`, `ffantasyb`)
//!   with encrypted HuC6280 sub CPU controlling playfield 3
//! - Secret Agent / Sly Spy (`secretag`, `secretagj`, `slyspy`, `slyspy3`, `slyspy2`) and
//!   Boulder Dash (`bouldash`, `bouldashj`) with 4-state address-map protection and HuC6280 audio
//! - Midnight Resistance (`midres`, `midres2`, `midresu`, `midresj`) with rotary sticks and
//!   HuC6280 audio
//!
//! Hardware and memory maps derived from audited MAME `mame0289` (`BSD-3-Clause`):
//! `src/mame/dataeast/dec0.cpp`, `dec0_m.cpp`, `dec0_v.cpp`, `dec0.h`,
//! `src/devices/machine/mb8421.h`, `src/devices/machine/upd4701.cpp`.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{DOUBLE, MSM6295, OPL, YM2203_FM, YM2203_SSG, half, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Palette};
use forge_6502::{Bus as Bus6502, Cpu as Cpu6502, Variant as Variant6502};
use forge_huc6280::{Bus as HucBus, Huc6280, irq as huc_irq};
use forge_m68000::{Bus as Bus68k, Cpu as Cpu68k};
use forge_mcs51::{Bus as Bus51, Cpu as Cpu51, Model as Model51};
use forge_oki6295::Oki6295;
use forge_opl::Opl;
use forge_state::{StateIo, Stateful};
use forge_ym2203::Ym2203;

use crate::dataeast::shared::{
    DecoBac06, DecoMxc06, DecoScreen, DecodedGfx, DrawFlags, TrackballState, deco_xbgr888_rgba,
    oki_bank_slice,
};
use crate::registry::DriverFactory;
use crate::rotary::{Facing, Rotary};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Driver family identifier for Data East DEC0 / DEC1 boards.
pub const DRIVER_ID: &str = "deco_dec0";

/// Static factory entry for Data East DEC0 / DEC1 boards.
pub const FACTORY: DriverFactory = DriverFactory {
    driver_id: DRIVER_ID,
    family_name: "Data East DEC0 / DEC1",
    create: create_driver,
};

/// Returns all 32 static ROM set descriptors for Data East DEC0 / DEC1 boards.
#[must_use]
pub fn rom_sets() -> &'static [&'static RomSetDesc] {
    super::dec0_roms::ROM_SETS
}

const SCREEN_W: u32 = 256;
const SCREEN_H: u32 = 240;
const TOTAL_SCANLINES: u32 = 272;
const VBLANK_START_LINE: u32 = 248;
const Y_CLIP_TOP: i32 = 8;
const REFRESH_HZ: f64 = 6_000_000.0 / (384.0 * 272.0);
const MAIN_CLOCK_HZ: f64 = 10_000_000.0;
const AUDIO_65C02_HZ: f64 = 1_500_000.0;
const AUDIO_SLYSPY_HUC_HZ: f64 = 3_000_000.0;
const AUDIO_MIDRES_HUC_HZ: f64 = 2_000_000.0;
const SUB_HUC_HZ: f64 = 21_477_272.0 / 16.0;
const MCU_8751_MACHINE_HZ: f64 = 8_000_000.0 / 12.0;
const YM2203_CLOCK_HZ: f64 = 1_500_000.0;
const YM3812_CLOCK_HZ: f64 = 3_000_000.0;
const OKI_CLOCK_DEC0_HZ: f64 = 1_000_000.0;
const OKI_CLOCK_MIDRES_HZ: f64 = 1_056_000.0;

/// Specific DEC0 / DEC1 hardware variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Dec0Variant {
    Hbarrel,
    Baddudes,
    Drgninjab,
    Birdtry,
    Robocop,
    Robocopb,
    Hippodrm,
    Slyspy,
    Bouldash,
    Midres,
    Midres2,
}

/// The buttons that turn a rotary joystick by a notch: L1 or X, and R1 or Y.
const TURN_BUTTONS: [u16; 2] =
    [ArcadePad::BTN5 | ArcadePad::BTN3, ArcadePad::BTN6 | ArcadePad::BTN4];

/// Where a game with rotary joysticks keeps the way each player faces, as indices into the work RAM.
/// `midres2` is not here: it turns the player with a third button and not with the joystick.
fn facing_of(shortname: &str) -> Option<Facing> {
    match shortname {
        "hbarrel" | "hbarrelu" | "hbarrelua" => Some(Facing::new([0x66, 0xAA], 2)),
        "midres" | "midresu" => Some(Facing::new([0x21BC, 0x2238], 2)),
        "midresj" => Some(Facing::new([0x21BE, 0x223A], 2)),
        _ => None,
    }
}

impl Dec0Variant {
    fn from_shortname(name: &str) -> Self {
        match name {
            "hbarrel" | "hbarrelu" | "hbarrelua" => Self::Hbarrel,
            "baddudes" | "drgninja" => Self::Baddudes,
            "drgninjab" | "drgninjab2" => Self::Drgninjab,
            "birdtry" | "birdtrya" | "birdtryb" => Self::Birdtry,
            "robocop" | "robocopw" | "robocopj" | "robocopu" | "robocopu0" => Self::Robocop,
            "robocopb" => Self::Robocopb,
            "hippodrm" | "ffantasy" | "ffantasyj" | "ffantasya" | "ffantasyb" => Self::Hippodrm,
            "secretag" | "secretagj" | "slyspy" | "slyspy3" | "slyspy2" => Self::Slyspy,
            "bouldash" | "bouldashj" => Self::Bouldash,
            "midres2" => Self::Midres2,
            "midres" | "midresu" | "midresj" => Self::Midres,
            _ => Self::Robocopb,
        }
    }

    const fn is_dec1(self) -> bool {
        matches!(self, Self::Slyspy | Self::Bouldash | Self::Midres | Self::Midres2)
    }

    const fn is_slyspy_hw(self) -> bool {
        matches!(self, Self::Slyspy | Self::Bouldash)
    }

    const fn is_midres_hw(self) -> bool {
        matches!(self, Self::Midres | Self::Midres2)
    }

    const fn has_real_mcu(self) -> bool {
        matches!(self, Self::Hbarrel | Self::Baddudes | Self::Birdtry)
    }

    const fn has_sim_mcu(self) -> bool {
        matches!(self, Self::Drgninjab)
    }

    const fn has_sub_cpu(self) -> bool {
        matches!(self, Self::Robocop | Self::Hippodrm)
    }

    const fn uses_sprite_dma(self) -> bool {
        !self.is_dec1()
    }

    const fn has_rotary(self) -> bool {
        matches!(self, Self::Hbarrel | Self::Midres | Self::Midres2)
    }

    const fn has_trackball(self) -> bool {
        matches!(self, Self::Birdtry)
    }
}

/// Fujitsu MB8421 2 KiB dual-port SRAM with mailbox interrupts (`robocop`).
#[derive(Clone, Debug)]
struct Mb8421 {
    ram: Vec<u8>,
    int_left: bool,
    int_right: bool,
}

impl Mb8421 {
    fn new() -> Self {
        Self { ram: vec![0u8; 0x800], int_left: false, int_right: false }
    }

    fn reset(&mut self) {
        self.ram.fill(0);
        self.int_left = false;
        self.int_right = false;
    }

    fn left_r(&mut self, offset: usize) -> u8 {
        let off = offset & 0x7FF;
        if off == 0x7FE {
            self.int_left = false;
        }
        self.ram[off]
    }

    fn left_w(&mut self, offset: usize, data: u8) {
        let off = offset & 0x7FF;
        self.ram[off] = data;
        if off == 0x7FF {
            self.int_right = true;
        }
    }

    fn right_r(&mut self, offset: usize) -> u8 {
        let off = offset & 0x7FF;
        if off == 0x7FF {
            self.int_right = false;
        }
        self.ram[off]
    }

    fn right_w(&mut self, offset: usize, data: u8) {
        let off = offset & 0x7FF;
        self.ram[off] = data;
        if off == 0x7FE {
            self.int_left = true;
        }
    }
}

impl Stateful for Mb8421 {
    fn state(&mut self, io: &mut StateIo) {
        self.ram.state(io);
        self.int_left.state(io);
        self.int_right.state(io);
    }
}

/// NEC uPD4701A 2-axis incremental encoder counter (`birdtry`).
#[derive(Clone, Debug, Default)]
struct Upd4701 {
    x: i16,
    y: i16,
    start_x: i16,
    start_y: i16,
    prev_tb_x: u8,
    prev_tb_y: u8,
}

impl Upd4701 {
    fn reset(&mut self) {
        *self = Self::default();
    }

    fn update_from_trackball(&mut self, tb: &TrackballState) {
        // Birdie Try trackball X is reversed in MAME (PORT_REVERSE).
        let dx = tb.x.wrapping_sub(self.prev_tb_x) as i8;
        let dy = tb.y.wrapping_sub(self.prev_tb_y) as i8;
        self.prev_tb_x = tb.x;
        self.prev_tb_y = tb.y;
        self.x = self.x.wrapping_sub(i16::from(dx));
        self.y = self.y.wrapping_add(i16::from(dy));
    }

    fn reset_x(&mut self) {
        self.start_x = self.x;
    }

    fn reset_y(&mut self) {
        self.start_y = self.y;
    }

    fn read_xy(&self, offset: usize) -> u8 {
        let val = if (offset & 2) != 0 {
            self.y.wrapping_sub(self.start_y) as u16 & 0x0FFF
        } else {
            self.x.wrapping_sub(self.start_x) as u16 & 0x0FFF
        };
        if (offset & 1) != 0 { (val >> 8) as u8 } else { (val & 0xFF) as u8 }
    }
}

impl Stateful for Upd4701 {
    fn state(&mut self, io: &mut StateIo) {
        self.x.state(io);
        self.y.state(io);
        self.start_x.state(io);
        self.start_y.state(io);
        self.prev_tb_x.state(io);
        self.prev_tb_y.state(io);
    }
}

/// Sound subsystem state shared between `dec0` (R65C02) and `dec1` (HuC6280) boards.
#[derive(Clone, Debug)]
struct Dec0AudioState {
    is_huc: bool,
    is_slyspy: bool,
    rom: Vec<u8>,
    ram: Vec<u8>,
    oki_rom: Vec<u8>,
    ym2203: Ym2203,
    ym3812: Opl,
    oki: Oki6295,
    soundlatch: u8,
    soundlatch_pending: bool,
    sound_prot_state: u8,
    ym2203_frac: u64,
    ym3812_frac: u64,
    oki_frac: u64,
    ym2203_buf: Vec<i16>,
    ym3812_buf: Vec<i16>,
    oki_buf: Vec<i16>,
}

impl Dec0AudioState {
    fn new(variant: Dec0Variant, mut rom: Vec<u8>, oki_rom: Vec<u8>) -> Self {
        let is_huc = variant.is_dec1();
        let is_slyspy = variant.is_slyspy_hw();
        if is_slyspy {
            h6280_decrypt(&mut rom);
        }
        let ram_len = if is_huc { 0x2000 } else { 0x0800 };
        Self {
            is_huc,
            is_slyspy,
            rom,
            ram: vec![0u8; ram_len],
            oki_rom,
            ym2203: Ym2203::new(),
            ym3812: Opl::ym3812(),
            oki: Oki6295::new(true),
            soundlatch: 0,
            soundlatch_pending: false,
            sound_prot_state: 0,
            ym2203_frac: 0,
            ym3812_frac: 0,
            oki_frac: 0,
            ym2203_buf: Vec::with_capacity(2048),
            ym3812_buf: Vec::with_capacity(2048),
            oki_buf: Vec::with_capacity(1024),
        }
    }

    fn reset(&mut self) {
        self.ram.fill(0);
        self.ym2203.reset();
        self.ym3812.reset();
        self.oki.reset();
        self.soundlatch = 0;
        self.soundlatch_pending = false;
        self.sound_prot_state = 0;
        self.ym2203_frac = 0;
        self.ym3812_frac = 0;
        self.oki_frac = 0;
        self.ym2203_buf.clear();
        self.ym3812_buf.clear();
        self.oki_buf.clear();
    }

    fn begin_frame(&mut self) {
        self.ym2203_buf.clear();
        self.ym3812_buf.clear();
        self.oki_buf.clear();
    }

    fn step_chips_scanline(&mut self, oki_clock_hz: f64, render_audio: bool) {
        let lines_per_sec = REFRESH_HZ * f64::from(TOTAL_SCANLINES);

        let opn_rate = YM2203_CLOCK_HZ / f64::from(self.ym2203.clocks_per_sample().max(1));
        let opn_q16 = ((opn_rate / lines_per_sec) * 65536.0) as u64;
        self.ym2203_frac += opn_q16;
        let n_opn = (self.ym2203_frac >> 16) as u32;
        self.ym2203_frac &= 0xFFFF;
        if render_audio {
            let (fm, ssg) = if self.is_slyspy { (0.35, 0.90) } else { (0.32, 0.81) };
            let (fm, ssg) = (route(fm, YM2203_FM), route(ssg, YM2203_SSG));
            for _ in 0..n_opn {
                self.ym2203_buf.push(half(self.ym2203.step_sample_mixed(fm, ssg)));
            }
        } else {
            self.ym2203.step_timers_only(n_opn);
        }

        let opl_rate = YM3812_CLOCK_HZ / f64::from(self.ym3812.clocks_per_sample().max(1));
        let opl_q16 = ((opl_rate / lines_per_sec) * 65536.0) as u64;
        self.ym3812_frac += opl_q16;
        let n_opl = (self.ym3812_frac >> 16) as u32;
        self.ym3812_frac &= 0xFFFF;
        if render_audio {
            for _ in 0..n_opl {
                self.ym3812_buf.push(self.ym3812.step_sample());
            }
        } else {
            self.ym3812.step_timers_only(n_opl);
        }

        let oki_rate = oki_clock_hz / f64::from(self.oki.clocks_per_sample().max(1));
        let oki_q16 = ((oki_rate / lines_per_sec) * 65536.0) as u64;
        self.oki_frac += oki_q16;
        let n_oki = (self.oki_frac >> 16) as u32;
        self.oki_frac &= 0xFFFF;
        let slice = oki_bank_slice(&self.oki_rom, 0);
        for _ in 0..n_oki {
            let s = self.oki.step_sample(slice);
            if render_audio {
                self.oki_buf.push(s);
            }
        }
    }
}

impl Dec0AudioState {
    /// What a read of the sound CPU gives when it is plain memory: its RAM and ROM (MAME
    /// `dec0.cpp` `dec0_s_map`), which nothing else writes while it runs.
    fn peek(&self, addr: u16) -> Option<u8> {
        match addr {
            0x0000..=0x07FF => Some(self.ram[usize::from(addr)]),
            0x8000..=0xFFFF if !self.rom.is_empty() => {
                Some(self.rom[usize::from(addr) % self.rom.len()])
            }
            _ => None,
        }
    }
}

impl Bus6502 for Dec0AudioState {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x07FF => self.ram[usize::from(addr)],
            0x0800..=0x0801 => self.ym2203.read_port((addr & 1) as u8),
            0x1000..=0x1001 => self.ym3812.read_port((addr & 1) as u8),
            0x3000 => {
                self.soundlatch_pending = false;
                self.soundlatch
            }
            0x3800 => self.oki.read_status(),
            0x8000..=0xFFFF => {
                let idx = usize::from(addr);
                if idx < self.rom.len() {
                    self.rom[idx]
                } else if !self.rom.is_empty() {
                    self.rom[idx % self.rom.len()]
                } else {
                    0xFF
                }
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x07FF => self.ram[usize::from(addr)] = val,
            0x0800..=0x0801 => self.ym2203.write_port((addr & 1) as u8, val),
            0x1000..=0x1001 => self.ym3812.write_port((addr & 1) as u8, val),
            0x3800 => {
                let slice = oki_bank_slice(&self.oki_rom, 0);
                self.oki.write(val, slice);
            }
            _ => {}
        }
    }

    fn nmi(&mut self) -> bool {
        self.soundlatch_pending
    }

    fn irq(&mut self) -> bool {
        self.ym2203.irq() || self.ym3812.irq()
    }
}

impl HucBus for Dec0AudioState {
    fn read(&mut self, phys: u32) -> u8 {
        if phys < 0x01_0000 {
            return if !self.rom.is_empty() {
                self.rom[(phys as usize) % self.rom.len()]
            } else {
                0xFF
            };
        }
        if (0x1F_0000..0x1F_2000).contains(&phys) {
            return self.ram[(phys - 0x1F_0000) as usize];
        }
        if self.is_slyspy {
            match phys {
                0x0A_0000..=0x0A_0001 => {
                    self.sound_prot_state = (self.sound_prot_state + 1) & 3;
                    return 0xFF;
                }
                0x0D_0000..=0x0D_0001 => {
                    self.sound_prot_state = 0;
                    return 0xFF;
                }
                _ => {}
            }
            let page = phys & 0x1F_FFFE;
            match (self.sound_prot_state, page) {
                (0, 0x0E_0000) | (1, 0x09_0000) | (2, 0x0B_0000) | (3, 0x0F_0000) => {
                    return self.oki.read_status();
                }
                (0, 0x0F_0000) | (1, 0x0C_0000) | (2, 0x09_0000) | (3, 0x0E_0000) => {
                    self.soundlatch_pending = false;
                    return self.soundlatch;
                }
                _ => return 0xFF,
            }
        }
        // Midnight Resistance audio map
        match phys {
            0x13_0000..=0x13_0001 => self.oki.read_status(),
            0x13_8000..=0x13_8001 => {
                self.soundlatch_pending = false;
                self.soundlatch
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, phys: u32, val: u8) {
        if (0x1F_0000..0x1F_2000).contains(&phys) {
            self.ram[(phys - 0x1F_0000) as usize] = val;
            return;
        }
        if self.is_slyspy {
            let page = phys & 0x1F_FFFE;
            let port = (phys & 1) as u8;
            match (self.sound_prot_state, page) {
                (0, 0x09_0000) | (1, 0x0F_0000) | (2, 0x0F_0000) | (3, 0x09_0000) => {
                    self.ym3812.write_port(port, val);
                }
                (0, 0x0B_0000) | (1, 0x0E_0000) | (2, 0x0C_0000) | (3, 0x0C_0000) => {
                    self.ym2203.write_port(port, val);
                }
                (0, 0x0E_0000) | (1, 0x09_0000) | (2, 0x0B_0000) | (3, 0x0F_0000) => {
                    let slice = oki_bank_slice(&self.oki_rom, 0);
                    self.oki.write(val, slice);
                }
                _ => {}
            }
            return;
        }
        match phys {
            0x10_8000..=0x10_8001 => self.ym3812.write_port((phys & 1) as u8, val),
            0x11_8000..=0x11_8001 => self.ym2203.write_port((phys & 1) as u8, val),
            0x13_0000..=0x13_0001 => {
                let slice = oki_bank_slice(&self.oki_rom, 0);
                self.oki.write(val, slice);
            }
            _ => {}
        }
    }

    fn irq_lines(&self) -> u8 {
        if self.ym3812.irq() { huc_irq::IRQ2 } else { 0 }
    }
}

impl Stateful for Dec0AudioState {
    fn state(&mut self, io: &mut StateIo) {
        self.ram.state(io);
        self.ym2203.state(io);
        self.ym3812.state(io);
        self.oki.state(io);
        self.soundlatch.state(io);
        self.soundlatch_pending.state(io);
        self.sound_prot_state.state(io);
        self.ym2203_frac.state(io);
        self.ym3812_frac.state(io);
        self.oki_frac.state(io);
    }
}

/// Core mutable board state accessed by the M68000, sub HuC6280, and I8751 MCU buses.
#[derive(Clone, Debug)]
struct Dec0Core {
    variant: Dec0Variant,
    main_rom: Vec<u8>,
    sub_rom: Vec<u8>,
    mcu_rom: Vec<u8>,
    ram: Vec<u16>,
    extra_ram: Vec<u16>, // 0x242800..0x243fff (Robocop)
    spriteram: Vec<u16>,
    buffered_spriteram: Vec<u16>,
    pal_lo: Vec<u16>,
    pal_hi: Vec<u16>,
    palette: Palette,
    tilegen: [DecoBac06; 3],
    spritegen: DecoMxc06,
    pri: u16,
    prot_state: u8, // Sly Spy 4-state pfview
    // Interrupt lines
    m68k_irq6: bool,
    m68k_irq5: bool,
    // I8751 MCU state
    i8751_command: u16,
    i8751_return: u16,
    i8751_ports: [u8; 4],
    mcu_int1: bool,
    // Robocop / Hippodrome sub CPU state
    sub_ram: Vec<u8>,
    dem01: Mb8421,
    hippo_shared: [u8; 0x20],
    hippo_prot_msb: u8,
    hippo_prot_lsb: u8,
    sub_vblank_irq: bool,
    // Audio state + latch trigger
    audio: Dec0AudioState,
    audio_huc_nmi_pending: bool,
    // Controls / DIPs
    in_vblank: bool,
    input_word: u16,
    system_word: u16,
    dsw_word: u16,
    rotary: [Rotary; 2],
    /// Where the game keeps the way each player faces.
    facing: Option<Facing>,
    trackball: [TrackballState; 2],
    upd4701: [Upd4701; 2],
    frame_number: u64,
}

impl Dec0Core {
    fn reset(&mut self) {
        self.ram.fill(0);
        self.extra_ram.fill(0);
        self.spriteram.fill(0);
        self.buffered_spriteram.fill(0);
        self.pal_lo.fill(0);
        self.pal_hi.fill(0);
        for i in 0..self.palette.len() {
            self.palette.set_rgb(i, 0, 0, 0);
        }
        for tg in &mut self.tilegen {
            tg.reset();
        }
        self.spritegen.reset();
        self.pri = 0;
        self.prot_state = 0;
        self.m68k_irq6 = false;
        self.m68k_irq5 = false;
        self.i8751_command = 0;
        self.i8751_return = 0;
        self.i8751_ports = [0xFF; 4];
        self.mcu_int1 = false;
        self.sub_ram.fill(0);
        self.dem01.reset();
        self.hippo_shared.fill(0);
        self.hippo_prot_msb = 0;
        self.hippo_prot_lsb = 0;
        self.sub_vblank_irq = false;
        self.audio.reset();
        self.audio_huc_nmi_pending = false;
        self.in_vblank = false;
        self.rotary = [Rotary::default(); 2];
        for tb in &mut self.trackball {
            tb.reset();
        }
        for u in &mut self.upd4701 {
            u.reset();
        }
        self.frame_number = 0;
    }

    fn update_palette_entry(&mut self, idx: usize) {
        if idx >= 1024 {
            return;
        }
        if self.variant.is_dec1() {
            let v = self.pal_lo[idx];
            let r = ((v & 0xF) as u8) * 17;
            let g = (((v >> 4) & 0xF) as u8) * 17;
            let b = (((v >> 8) & 0xF) as u8) * 17;
            self.palette.set_rgb(idx, r, g, b);
        } else {
            let rgba = deco_xbgr888_rgba(self.pal_lo[idx], self.pal_hi[idx]);
            self.palette.set_rgb(idx, rgba[0], rgba[1], rgba[2]);
        }
    }

    fn write_soundlatch(&mut self, val: u8) {
        self.audio.soundlatch = val;
        self.audio.soundlatch_pending = true;
        if self.audio.is_huc {
            self.audio_huc_nmi_pending = true;
        }
    }

    fn dec0_controls_r(&self, offset: usize) -> u16 {
        match offset << 1 {
            0x0 => self.input_word,
            0x2 => {
                let mut sys = self.system_word;
                if self.in_vblank {
                    sys |= 0x0080;
                } else {
                    sys &= !0x0080;
                }
                sys
            }
            0x4 => self.dsw_word,
            0x8 => {
                if self.variant.has_real_mcu() || self.variant.has_sim_mcu() {
                    self.i8751_return
                } else {
                    0
                }
            }
            _ => 0xFFFF,
        }
    }

    fn midres_controls_r(&self, offset: usize) -> u16 {
        match offset << 1 {
            0x0 => self.input_word,
            0x2 => self.dsw_word,
            0x4 => self.rotary_word(0),
            0x6 => self.rotary_word(1),
            0x8 => {
                let mut sys = self.system_word;
                if self.in_vblank {
                    sys |= 0x0008;
                } else {
                    sys &= !0x0008;
                }
                sys
            }
            0xA | 0xC => 0,
            _ => 0xFFFF,
        }
    }

    fn slyspy_controls_r(&self, offset: usize) -> u16 {
        match offset << 1 {
            0x0 => self.dsw_word,
            0x2 => self.input_word,
            0x4 => {
                let mut sys = self.system_word;
                if self.in_vblank {
                    sys |= 0x0008;
                } else {
                    sys &= !0x0008;
                }
                sys
            }
            _ => 0xFFFF,
        }
    }

    fn rotary_word(&self, player: usize) -> u16 {
        if !self.variant.has_rotary() {
            return 0xFFFF;
        }
        // MAME rotary_table with PORT_REVERSE: position 0..12 maps to active-low bit 0..11,
        // upper 4 bits 0xF000 high.
        0xFFFF ^ (1u16 << self.rotary[player].anticlockwise())
    }

    fn dec0_control_w(&mut self, offset: usize, data: u16, mem_mask: u16) {
        match offset << 1 {
            0x0 => {
                self.pri = (self.pri & !mem_mask) | (data & mem_mask);
            }
            0x2 => {
                self.buffered_spriteram.copy_from_slice(&self.spriteram);
            }
            0x4 => {
                if (mem_mask & 0x00FF) != 0 {
                    self.write_soundlatch((data & 0xFF) as u8);
                }
            }
            0x6 => {
                if self.variant.has_real_mcu() {
                    self.i8751_command = data;
                    if (self.i8751_ports[2] & 0x08) != 0 {
                        self.mcu_int1 = true;
                    }
                } else if self.variant.has_sim_mcu() {
                    self.i8751_return = match data {
                        0x0714 => 0x0700,
                        0x073B => 0x0701,
                        0x072C => 0x0702,
                        0x073F => 0x0703,
                        0x0755 => 0x0704,
                        0x0722 => 0x0705,
                        0x072B => 0x0706,
                        0x0724 => 0x0707,
                        0x0728 => 0x0708,
                        0x0735 => 0x0709,
                        0x071D => 0x070A,
                        0x0721 => 0x070B,
                        0x073E => 0x070C,
                        0x0761 => 0x070D,
                        0x0753 => 0x070E,
                        0x075B => 0x070F,
                        _ => 0,
                    };
                    self.m68k_irq5 = true;
                }
            }
            0x8 => {
                self.m68k_irq6 = false;
            }
            0xE if self.variant.has_real_mcu() || self.variant.has_sim_mcu() => {
                self.i8751_command = 0;
                self.i8751_return = 0;
            }
            _ => {}
        }
    }

    fn read_word_68k(&mut self, addr: u32) -> u16 {
        let a = addr & 0x00FF_FFFE;
        if self.variant.is_slyspy_hw() {
            return self.read_word_slyspy(a);
        }
        if self.variant.is_midres_hw() {
            return self.read_word_midres(a);
        }
        self.read_word_dec0(a)
    }

    fn write_word_68k(&mut self, addr: u32, val: u16, mask: u16) {
        let a = addr & 0x00FF_FFFE;
        if self.variant.is_slyspy_hw() {
            self.write_word_slyspy(a, val, mask);
            return;
        }
        if self.variant.is_midres_hw() {
            self.write_word_midres(a, val, mask);
            return;
        }
        self.write_word_dec0(a, val, mask);
    }

    fn read_word_dec0(&mut self, a: u32) -> u16 {
        match a {
            0x00_0000..=0x05_FFFE => {
                let idx = a as usize;
                if idx + 1 < self.main_rom.len() {
                    u16::from_be_bytes([self.main_rom[idx], self.main_rom[idx + 1]])
                } else {
                    0xFFFF
                }
            }
            0x18_0000..=0x18_0FFE if self.variant == Dec0Variant::Robocop => {
                let off = ((a - 0x18_0000) >> 1) as usize;
                u16::from(self.dem01.left_r(off))
            }
            0x18_0000..=0x18_003E if self.variant == Dec0Variant::Hippodrm => {
                let off = ((a - 0x18_0000) >> 1) as usize;
                u16::from(self.hippo_shared[off & 0x1F])
            }
            0x24_2000..=0x24_207E => self.tilegen[0].colscroll_r(((a - 0x24_2000) >> 1) as usize),
            0x24_2400..=0x24_27FE => self.tilegen[0].rowscroll_r(((a - 0x24_2400) >> 1) as usize),
            0x24_2800..=0x24_3FFE => self.extra_ram[((a - 0x24_2800) >> 1) as usize],
            0x24_4000..=0x24_5FFE => self.tilegen[0].vram_r(((a - 0x24_4000) >> 1) as usize),
            0x24_8000..=0x24_807E => self.tilegen[1].colscroll_r(((a - 0x24_8000) >> 1) as usize),
            0x24_8400..=0x24_87FE => self.tilegen[1].rowscroll_r(((a - 0x24_8400) >> 1) as usize),
            0x24_A000..=0x24_A7FE => self.tilegen[1].vram_r(((a - 0x24_A000) >> 1) as usize),
            0x24_C800..=0x24_C87E => self.tilegen[2].colscroll_r(((a - 0x24_C800) >> 1) as usize),
            0x24_CC00..=0x24_CFFE => self.tilegen[2].rowscroll_r(((a - 0x24_CC00) >> 1) as usize),
            0x24_D000..=0x24_D7FE => self.tilegen[2].vram_r(((a - 0x24_D000) >> 1) as usize),
            0x30_0000 => self.rotary_word(0),
            0x30_0008 => self.rotary_word(1),
            0x30_0010..=0x30_0016 if self.variant.has_trackball() => {
                let off = ((a - 0x30_0010) >> 1) as usize;
                0xFF00 | u16::from(self.upd4701[0].read_xy(off))
            }
            0x30_0018..=0x30_001E if self.variant.has_trackball() => {
                let off = ((a - 0x30_0018) >> 1) as usize;
                0xFF00 | u16::from(self.upd4701[1].read_xy(off))
            }
            0x30_C000..=0x30_C00A => self.dec0_controls_r(((a - 0x30_C000) >> 1) as usize),
            0x30_C012 | 0x30_C018 => 0,
            0x31_0000..=0x31_07FE => self.pal_lo[((a - 0x31_0000) >> 1) as usize],
            0x31_4000..=0x31_47FE => self.pal_hi[((a - 0x31_4000) >> 1) as usize],
            0x31_8000..=0x31_BFFE => self.ram[((a - 0x31_8000) >> 1) as usize],
            0x31_C000..=0x31_C7FE => self.spriteram[((a - 0x31_C000) >> 1) as usize],
            0xFF_8000..=0xFF_BFFE => self.ram[((a - 0xFF_8000) >> 1) as usize],
            0xFF_C000..=0xFF_C7FE => self.spriteram[((a - 0xFF_C000) >> 1) as usize],
            _ => 0xFFFF,
        }
    }

    fn write_word_dec0(&mut self, a: u32, val: u16, mask: u16) {
        match a {
            0x18_0000..=0x18_0FFE if self.variant == Dec0Variant::Robocop => {
                if (mask & 0x00FF) != 0 {
                    let off = ((a - 0x18_0000) >> 1) as usize;
                    self.dem01.left_w(off, (val & 0xFF) as u8);
                }
            }
            0x18_0000..=0x18_003E if self.variant == Dec0Variant::Hippodrm => {
                let off = ((a - 0x18_0000) >> 1) as usize;
                self.hippo_shared[off & 0x1F] = (val & 0xFF) as u8;
            }
            0x24_0000..=0x24_0006 => {
                self.tilegen[0].ctrlreg_w(((a - 0x24_0000) >> 1) as usize, val, mask);
            }
            0x24_0010..=0x24_0016 => {
                self.tilegen[0].scrollreg_w(((a - 0x24_0010) >> 1) as usize, val, mask);
            }
            0x24_2000..=0x24_207E => {
                self.tilegen[0].colscroll_w(((a - 0x24_2000) >> 1) as usize, val, mask);
            }
            0x24_2400..=0x24_27FE => {
                self.tilegen[0].rowscroll_w(((a - 0x24_2400) >> 1) as usize, val, mask);
            }
            0x24_2800..=0x24_3FFE => {
                let idx = ((a - 0x24_2800) >> 1) as usize;
                self.extra_ram[idx] = (self.extra_ram[idx] & !mask) | (val & mask);
            }
            0x24_4000..=0x24_5FFE => {
                self.tilegen[0].vram_w(((a - 0x24_4000) >> 1) as usize, val, mask);
            }
            0x24_6000..=0x24_6006 => {
                self.tilegen[1].ctrlreg_w(((a - 0x24_6000) >> 1) as usize, val, mask);
            }
            0x24_6010..=0x24_6016 => {
                self.tilegen[1].scrollreg_w(((a - 0x24_6010) >> 1) as usize, val, mask);
            }
            0x24_8000..=0x24_807E => {
                self.tilegen[1].colscroll_w(((a - 0x24_8000) >> 1) as usize, val, mask);
            }
            0x24_8400..=0x24_87FE => {
                self.tilegen[1].rowscroll_w(((a - 0x24_8400) >> 1) as usize, val, mask);
            }
            0x24_A000..=0x24_A7FE => {
                self.tilegen[1].vram_w(((a - 0x24_A000) >> 1) as usize, val, mask);
            }
            0x24_C000..=0x24_C006 => {
                self.tilegen[2].ctrlreg_w(((a - 0x24_C000) >> 1) as usize, val, mask);
            }
            0x24_C010..=0x24_C016 => {
                self.tilegen[2].scrollreg_w(((a - 0x24_C010) >> 1) as usize, val, mask);
            }
            0x24_C800..=0x24_C87E => {
                self.tilegen[2].colscroll_w(((a - 0x24_C800) >> 1) as usize, val, mask);
            }
            0x24_CC00..=0x24_CFFE => {
                self.tilegen[2].rowscroll_w(((a - 0x24_CC00) >> 1) as usize, val, mask);
            }
            0x24_D000..=0x24_D7FE => {
                self.tilegen[2].vram_w(((a - 0x24_D000) >> 1) as usize, val, mask);
            }
            0x30_0000 if self.variant.has_trackball() && (mask & 0x00FF) != 0 => {
                self.upd4701[0].reset_x();
            }
            0x30_0008 if self.variant.has_trackball() && (mask & 0x00FF) != 0 => {
                self.upd4701[0].reset_y();
            }
            0x30_0010 if self.variant.has_trackball() && (mask & 0x00FF) != 0 => {
                self.upd4701[1].reset_x();
            }
            0x30_0018 if self.variant.has_trackball() && (mask & 0x00FF) != 0 => {
                self.upd4701[1].reset_y();
            }
            0x30_C010..=0x30_C01E => {
                self.dec0_control_w(((a - 0x30_C010) >> 1) as usize, val, mask);
            }
            0x31_0000..=0x31_07FE => {
                let idx = ((a - 0x31_0000) >> 1) as usize;
                self.pal_lo[idx] = (self.pal_lo[idx] & !mask) | (val & mask);
                self.update_palette_entry(idx);
            }
            0x31_4000..=0x31_47FE => {
                let idx = ((a - 0x31_4000) >> 1) as usize;
                self.pal_hi[idx] = (self.pal_hi[idx] & !mask) | (val & mask);
                self.update_palette_entry(idx);
            }
            0x31_8000..=0x31_BFFE => {
                let idx = ((a - 0x31_8000) >> 1) as usize;
                self.ram[idx] = (self.ram[idx] & !mask) | (val & mask);
            }
            0x31_C000..=0x31_C7FE => {
                let idx = ((a - 0x31_C000) >> 1) as usize;
                self.spriteram[idx] = (self.spriteram[idx] & !mask) | (val & mask);
            }
            0xFF_8000..=0xFF_BFFE => {
                let idx = ((a - 0xFF_8000) >> 1) as usize;
                self.ram[idx] = (self.ram[idx] & !mask) | (val & mask);
            }
            0xFF_C000..=0xFF_C7FE => {
                let idx = ((a - 0xFF_C000) >> 1) as usize;
                self.spriteram[idx] = (self.spriteram[idx] & !mask) | (val & mask);
            }
            0xFF_C800..=0xFF_CFFE if self.variant == Dec0Variant::Hippodrm => {
                let idx = ((a - 0xFF_C800) >> 1) as usize;
                self.spriteram[idx] = (self.spriteram[idx] & !mask) | (val & mask);
            }
            _ => {}
        }
    }

    fn read_word_slyspy(&mut self, a: u32) -> u16 {
        match a {
            0x00_0000..=0x05_FFFE => {
                let idx = a as usize;
                if idx + 1 < self.main_rom.len() {
                    u16::from_be_bytes([self.main_rom[idx], self.main_rom[idx + 1]])
                } else {
                    0xFFFF
                }
            }
            0x24_4000 => {
                self.prot_state = (self.prot_state + 1) & 3;
                0
            }
            0x30_0800..=0x30_087E => self.tilegen[2].colscroll_r(((a - 0x30_0800) >> 1) as usize),
            0x30_0C00..=0x30_0FFE => self.tilegen[2].rowscroll_r(((a - 0x30_0C00) >> 1) as usize),
            0x30_1000..=0x30_17FE => self.tilegen[2].vram_r(((a - 0x30_1000) >> 1) as usize),
            0x30_4000..=0x30_7FFE => self.ram[((a - 0x30_4000) >> 1) as usize],
            0x30_8000..=0x30_87FE => self.spriteram[((a - 0x30_8000) >> 1) as usize],
            0x31_0000..=0x31_07FE => self.pal_lo[((a - 0x31_0000) >> 1) as usize],
            0x31_4008..=0x31_400E => self.slyspy_controls_r(((a - 0x31_4008) >> 1) as usize),
            0x31_C000..=0x31_C00E => match a - 0x31_C000 {
                0x0 => 0,
                0x2 => 0x13,
                0x4 => 0,
                0x6 => 0x2,
                0xC => self.ram[0x2028 / 2] >> 8,
                _ => 0,
            },
            _ => 0xFFFF,
        }
    }

    fn write_word_slyspy(&mut self, a: u32, val: u16, mask: u16) {
        if a == 0x24_A000 {
            self.prot_state = 0;
            return;
        }
        if (0x24_0000..=0x24_FFFE).contains(&a) {
            match self.prot_state {
                0 => match a {
                    0x24_0000..=0x24_0006 => {
                        self.tilegen[1].ctrlreg_w(((a - 0x24_0000) >> 1) as usize, val, mask);
                    }
                    0x24_0010..=0x24_0016 => {
                        self.tilegen[1].scrollreg_w(((a - 0x24_0010) >> 1) as usize, val, mask);
                    }
                    0x24_2000..=0x24_207E => {
                        self.tilegen[1].colscroll_w(((a - 0x24_2000) >> 1) as usize, val, mask);
                    }
                    0x24_2400..=0x24_27FE => {
                        self.tilegen[1].rowscroll_w(((a - 0x24_2400) >> 1) as usize, val, mask);
                    }
                    0x24_6000..=0x24_7FFE => {
                        self.tilegen[1].vram_w(((a - 0x24_6000) >> 1) as usize, val, mask);
                    }
                    0x24_8000..=0x24_8006 => {
                        self.tilegen[0].ctrlreg_w(((a - 0x24_8000) >> 1) as usize, val, mask);
                    }
                    0x24_8010..=0x24_8016 => {
                        self.tilegen[0].scrollreg_w(((a - 0x24_8010) >> 1) as usize, val, mask);
                    }
                    0x24_C000..=0x24_C07E => {
                        self.tilegen[0].colscroll_w(((a - 0x24_C000) >> 1) as usize, val, mask);
                    }
                    0x24_C400..=0x24_C7FE => {
                        self.tilegen[0].rowscroll_w(((a - 0x24_C400) >> 1) as usize, val, mask);
                    }
                    0x24_E000..=0x24_FFFE => {
                        self.tilegen[0].vram_w(((a - 0x24_E000) >> 1) as usize, val, mask);
                    }
                    _ => {}
                },
                1 => match a {
                    0x24_8000..=0x24_9FFE => {
                        self.tilegen[0].vram_w(((a - 0x24_8000) >> 1) as usize, val, mask);
                    }
                    0x24_C000..=0x24_DFFE => {
                        self.tilegen[1].vram_w(((a - 0x24_C000) >> 1) as usize, val, mask);
                    }
                    _ => {}
                },
                2 => match a {
                    0x24_0000..=0x24_1FFE => {
                        self.tilegen[1].vram_w(((a - 0x24_0000) >> 1) as usize, val, mask);
                    }
                    0x24_2000..=0x24_3FFE => {
                        self.tilegen[0].vram_w(((a - 0x24_2000) >> 1) as usize, val, mask);
                    }
                    0x24_E000..=0x24_FFFE => {
                        self.tilegen[0].vram_w(((a - 0x24_E000) >> 1) as usize, val, mask);
                    }
                    _ => {}
                },
                _ => match a {
                    0x24_0000..=0x24_1FFE => {
                        self.tilegen[0].vram_w(((a - 0x24_0000) >> 1) as usize, val, mask);
                    }
                    0x24_8000..=0x24_9FFE => {
                        self.tilegen[1].vram_w(((a - 0x24_8000) >> 1) as usize, val, mask);
                    }
                    _ => {}
                },
            }
            return;
        }
        match a {
            0x30_0000..=0x30_0006 => {
                self.tilegen[2].ctrlreg_w(((a - 0x30_0000) >> 1) as usize, val, mask);
            }
            0x30_0010..=0x30_0016 => {
                self.tilegen[2].scrollreg_w(((a - 0x30_0010) >> 1) as usize, val, mask);
            }
            0x30_0800..=0x30_087E => {
                self.tilegen[2].colscroll_w(((a - 0x30_0800) >> 1) as usize, val, mask);
            }
            0x30_0C00..=0x30_0FFE => {
                self.tilegen[2].rowscroll_w(((a - 0x30_0C00) >> 1) as usize, val, mask);
            }
            0x30_1000..=0x30_17FE => {
                self.tilegen[2].vram_w(((a - 0x30_1000) >> 1) as usize, val, mask);
            }
            0x30_4000..=0x30_7FFE => {
                let idx = ((a - 0x30_4000) >> 1) as usize;
                self.ram[idx] = (self.ram[idx] & !mask) | (val & mask);
            }
            0x30_8000..=0x30_87FE => {
                let idx = ((a - 0x30_8000) >> 1) as usize;
                self.spriteram[idx] = (self.spriteram[idx] & !mask) | (val & mask);
            }
            0x31_0000..=0x31_07FE => {
                let idx = ((a - 0x31_0000) >> 1) as usize;
                self.pal_lo[idx] = (self.pal_lo[idx] & !mask) | (val & mask);
                self.update_palette_entry(idx);
            }
            0x31_4000 if (mask & 0x00FF) != 0 => {
                self.write_soundlatch((val & 0xFF) as u8);
            }
            0x31_4002 => {
                self.pri = (self.pri & !mask) | (val & mask);
            }
            _ => {}
        }
    }

    fn read_word_midres(&mut self, a: u32) -> u16 {
        match a {
            0x00_0000..=0x07_FFFE => {
                let idx = a as usize;
                if idx + 1 < self.main_rom.len() {
                    u16::from_be_bytes([self.main_rom[idx], self.main_rom[idx + 1]])
                } else {
                    0xFFFF
                }
            }
            0x10_0000..=0x10_3FFE => self.ram[((a - 0x10_0000) >> 1) as usize],
            0x12_0000..=0x12_07FE => self.spriteram[((a - 0x12_0000) >> 1) as usize],
            0x14_0000..=0x14_07FE => self.pal_lo[((a - 0x14_0000) >> 1) as usize],
            0x18_0000..=0x18_000E => self.midres_controls_r(((a - 0x18_0000) >> 1) as usize),
            0x22_0000..=0x22_07FE => self.tilegen[1].vram_r(((a - 0x22_0000) >> 1) as usize),
            0x22_0800..=0x22_0FFE => self.tilegen[1].vram_r(((a - 0x22_0800) >> 1) as usize),
            0x24_0000..=0x24_007E => self.tilegen[1].colscroll_r(((a - 0x24_0000) >> 1) as usize),
            0x24_0400..=0x24_07FE => self.tilegen[1].rowscroll_r(((a - 0x24_0400) >> 1) as usize),
            0x2A_0000..=0x2A_07FE => self.tilegen[2].vram_r(((a - 0x2A_0000) >> 1) as usize),
            0x2C_0000..=0x2C_007E => self.tilegen[2].colscroll_r(((a - 0x2C_0000) >> 1) as usize),
            0x2C_0400..=0x2C_07FE => self.tilegen[2].rowscroll_r(((a - 0x2C_0400) >> 1) as usize),
            0x32_0000..=0x32_1FFE => self.tilegen[0].vram_r(((a - 0x32_0000) >> 1) as usize),
            0x34_0000..=0x34_007E => self.tilegen[0].colscroll_r(((a - 0x34_0000) >> 1) as usize),
            0x34_0400..=0x34_07FE => self.tilegen[0].rowscroll_r(((a - 0x34_0400) >> 1) as usize),
            _ => 0xFFFF,
        }
    }

    fn write_word_midres(&mut self, a: u32, val: u16, mask: u16) {
        match a {
            0x10_0000..=0x10_3FFE => {
                let idx = ((a - 0x10_0000) >> 1) as usize;
                self.ram[idx] = (self.ram[idx] & !mask) | (val & mask);
            }
            0x12_0000..=0x12_07FE => {
                let idx = ((a - 0x12_0000) >> 1) as usize;
                self.spriteram[idx] = (self.spriteram[idx] & !mask) | (val & mask);
            }
            0x14_0000..=0x14_07FE => {
                let idx = ((a - 0x14_0000) >> 1) as usize;
                self.pal_lo[idx] = (self.pal_lo[idx] & !mask) | (val & mask);
                self.update_palette_entry(idx);
            }
            0x16_0000 => {
                self.pri = (self.pri & !mask) | (val & mask);
            }
            0x1A_0000 if (mask & 0x00FF) != 0 => {
                self.write_soundlatch((val & 0xFF) as u8);
            }
            0x20_0000..=0x20_0006 => {
                self.tilegen[1].ctrlreg_w(((a - 0x20_0000) >> 1) as usize, val, mask);
            }
            0x20_0010..=0x20_0016 => {
                self.tilegen[1].scrollreg_w(((a - 0x20_0010) >> 1) as usize, val, mask);
            }
            0x22_0000..=0x22_07FE => {
                self.tilegen[1].vram_w(((a - 0x22_0000) >> 1) as usize, val, mask);
            }
            0x22_0800..=0x22_0FFE => {
                self.tilegen[1].vram_w(((a - 0x22_0800) >> 1) as usize, val, mask);
            }
            0x24_0000..=0x24_007E => {
                self.tilegen[1].colscroll_w(((a - 0x24_0000) >> 1) as usize, val, mask);
            }
            0x24_0400..=0x24_07FE => {
                self.tilegen[1].rowscroll_w(((a - 0x24_0400) >> 1) as usize, val, mask);
            }
            0x28_0000..=0x28_0006 => {
                self.tilegen[2].ctrlreg_w(((a - 0x28_0000) >> 1) as usize, val, mask);
            }
            0x28_0010..=0x28_0016 => {
                self.tilegen[2].scrollreg_w(((a - 0x28_0010) >> 1) as usize, val, mask);
            }
            0x2A_0000..=0x2A_07FE => {
                self.tilegen[2].vram_w(((a - 0x2A_0000) >> 1) as usize, val, mask);
            }
            0x2C_0000..=0x2C_007E => {
                self.tilegen[2].colscroll_w(((a - 0x2C_0000) >> 1) as usize, val, mask);
            }
            0x2C_0400..=0x2C_07FE => {
                self.tilegen[2].rowscroll_w(((a - 0x2C_0400) >> 1) as usize, val, mask);
            }
            0x30_0000..=0x30_0006 => {
                self.tilegen[0].ctrlreg_w(((a - 0x30_0000) >> 1) as usize, val, mask);
            }
            0x30_0010..=0x30_0016 => {
                self.tilegen[0].scrollreg_w(((a - 0x30_0010) >> 1) as usize, val, mask);
            }
            0x32_0000..=0x32_1FFE => {
                self.tilegen[0].vram_w(((a - 0x32_0000) >> 1) as usize, val, mask);
            }
            0x34_0000..=0x34_007E => {
                self.tilegen[0].colscroll_w(((a - 0x34_0000) >> 1) as usize, val, mask);
            }
            0x34_0400..=0x34_07FE => {
                self.tilegen[0].rowscroll_w(((a - 0x34_0400) >> 1) as usize, val, mask);
            }
            _ => {}
        }
    }
}

impl Bus68k for Dec0Core {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let w = self.read_word_68k(addr);
        if (addr & 1) == 0 { (w >> 8) as u8 } else { (w & 0xFF) as u8 }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.read_word_68k(addr)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let word = (u16::from(val) << 8) | u16::from(val);
        if (addr & 1) == 0 {
            self.write_word_68k(addr, word, 0xFF00);
        } else {
            self.write_word_68k(addr, word, 0x00FF);
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.write_word_68k(addr, val, 0xFFFF);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if self.m68k_irq6 {
            6
        } else if self.m68k_irq5 {
            5
        } else if self.variant == Dec0Variant::Robocop && self.dem01.int_left {
            4
        } else {
            0
        }
    }

    fn next_interrupt(&mut self, _at: u64) -> u64 {
        u64::MAX
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level == 6 && self.variant.is_dec1() {
            self.m68k_irq6 = false;
        }
        if level == 5 {
            self.m68k_irq5 = false;
        }
        None
    }
}

/// Bus adapter exposing `Dec0Core` to the Robocop / Hippodrome HuC6280 sub CPU.
struct SubHucBus<'a>(&'a mut Dec0Core);

impl HucBus for SubHucBus<'_> {
    fn read(&mut self, phys: u32) -> u8 {
        if phys < 0x01_0000 {
            return if !self.0.sub_rom.is_empty() {
                self.0.sub_rom[(phys as usize) % self.0.sub_rom.len()]
            } else {
                0xFF
            };
        }
        if (0x1F_0000..0x1F_2000).contains(&phys) {
            return self.0.sub_ram[(phys - 0x1F_0000) as usize];
        }
        if self.0.variant == Dec0Variant::Robocop {
            if (0x1F_2000..0x1F_2800).contains(&phys) {
                return self.0.dem01.right_r((phys - 0x1F_2000) as usize);
            }
            return 0xFF;
        }
        // Hippodrome / Fighting Fantasy sub CPU map
        match phys {
            0x18_0000..=0x18_001F => self.0.hippo_shared[(phys - 0x18_0000) as usize],
            0x1A_1000..=0x1A_17FF => {
                let off = (phys - 0x1A_1000) as usize;
                let shift = (off & 1) << 3;
                ((self.0.tilegen[2].vram_r(off >> 1) >> shift) & 0xFF) as u8
            }
            0x1D_0000..=0x1D_00FF => match self.0.hippo_prot_lsb {
                0x45 => 0x4E,
                0x92 => 0x15,
                _ => 0,
            },
            _ => 0xFF,
        }
    }

    fn write(&mut self, phys: u32, val: u8) {
        if (0x1F_0000..0x1F_2000).contains(&phys) {
            self.0.sub_ram[(phys - 0x1F_0000) as usize] = val;
            return;
        }
        if self.0.variant == Dec0Variant::Robocop {
            if (0x1F_2000..0x1F_2800).contains(&phys) {
                self.0.dem01.right_w((phys - 0x1F_2000) as usize, val);
            }
            return;
        }
        // Hippodrome / Fighting Fantasy sub CPU map
        match phys {
            0x18_0000..=0x18_001F => {
                self.0.hippo_shared[(phys - 0x18_0000) as usize] = val;
            }
            0x1A_0000..=0x1A_0007 => {
                let off = (phys - 0x1A_0000) as usize;
                let shift = (off & 1) << 3;
                self.0.tilegen[2].ctrlreg_w(off >> 1, u16::from(val) << shift, 0xFF << shift);
            }
            0x1A_0010..=0x1A_001F => {
                let off = (phys - 0x1A_0010) as usize;
                let shift = if off < 4 { (off & 1) << 3 } else { 0 };
                self.0.tilegen[2].scrollreg_w(off >> 1, u16::from(val) << shift, 0xFF << shift);
            }
            0x1A_1000..=0x1A_17FF => {
                let off = (phys - 0x1A_1000) as usize;
                let shift = (off & 1) << 3;
                self.0.tilegen[2].vram_w(off >> 1, u16::from(val) << shift, 0xFF << shift);
            }
            0x1D_0000..=0x1D_00FF => match phys & 0xFF {
                4 => self.0.hippo_prot_msb = val,
                5 => self.0.hippo_prot_lsb = val,
                _ => {}
            },
            _ => {}
        }
    }

    fn irq_lines(&self) -> u8 {
        if self.0.variant == Dec0Variant::Robocop {
            if self.0.dem01.int_right { huc_irq::IRQ1 } else { 0 }
        } else if self.0.sub_vblank_irq {
            huc_irq::IRQ2
        } else {
            0
        }
    }
}

/// Bus adapter exposing `Dec0Core` to the Intel I8751 MCU (`hbarrel`, `baddudes`, `birdtry`).
struct Mcu8751Bus<'a>(&'a mut Dec0Core);

impl Bus51 for Mcu8751Bus<'_> {
    fn program(&mut self, address: u16, _at: u64) -> u8 {
        if self.0.mcu_rom.is_empty() {
            0x00
        } else {
            self.0.mcu_rom[usize::from(address) % self.0.mcu_rom.len()]
        }
    }

    fn read_port(&mut self, port: u8, latch: u8, _at: u64) -> u8 {
        if port == 0 {
            let mut result = 0xFFu8;
            if (self.0.i8751_ports[2] & 0x10) == 0 {
                result &= (self.0.i8751_command >> 8) as u8;
            }
            if (self.0.i8751_ports[2] & 0x20) == 0 {
                result &= (self.0.i8751_command & 0xFF) as u8;
            }
            result & latch
        } else {
            latch
        }
    }

    fn write_port(&mut self, port: u8, data: u8, _at: u64) {
        let p = usize::from(port & 3);
        let prev = self.0.i8751_ports[p];
        if port == 2 {
            if (data & 0x04) == 0 && (prev & 0x04) != 0 {
                self.0.m68k_irq5 = true;
            }
            if (data & 0x08) == 0 {
                self.0.mcu_int1 = false;
            }
            if (data & 0x40) != 0 && (prev & 0x40) == 0 {
                self.0.i8751_return =
                    (self.0.i8751_return & 0xFF00) | u16::from(self.0.i8751_ports[0]);
            }
            if (data & 0x80) != 0 && (prev & 0x80) == 0 {
                self.0.i8751_return =
                    (self.0.i8751_return & 0x00FF) | (u16::from(self.0.i8751_ports[0]) << 8);
            }
        }
        self.0.i8751_ports[p] = data;
    }

    fn int1(&mut self, _at: u64) -> bool {
        self.0.mcu_int1
    }
}

impl Stateful for Dec0Core {
    fn state(&mut self, io: &mut StateIo) {
        self.ram.state(io);
        self.extra_ram.state(io);
        self.spriteram.state(io);
        self.buffered_spriteram.state(io);
        self.pal_lo.state(io);
        self.pal_hi.state(io);
        if io.loading() {
            for i in 0..1024 {
                self.update_palette_entry(i);
            }
        }
        for tg in &mut self.tilegen {
            tg.state(io);
        }
        self.spritegen.state(io);
        self.pri.state(io);
        self.prot_state.state(io);
        self.m68k_irq6.state(io);
        self.m68k_irq5.state(io);
        self.i8751_command.state(io);
        self.i8751_return.state(io);
        self.i8751_ports.state(io);
        self.mcu_int1.state(io);
        self.sub_ram.state(io);
        self.dem01.state(io);
        self.hippo_shared.state(io);
        self.hippo_prot_msb.state(io);
        self.hippo_prot_lsb.state(io);
        self.sub_vblank_irq.state(io);
        self.audio.state(io);
        self.audio_huc_nmi_pending.state(io);
        self.in_vblank.state(io);
        for r in &mut self.rotary {
            r.grip_state(io);
        }
        for tb in &mut self.trackball {
            tb.state(io);
        }
        for u in &mut self.upd4701 {
            u.state(io);
        }
        self.frame_number.state(io);
    }
}

/// Complete Data East DEC0 / DEC1 arcade board driver.
pub struct Dec0Driver {
    desc: &'static RomSetDesc,
    config: DriverConfig,
    core: Dec0Core,
    maincpu: Cpu68k,
    subcpu: Huc6280,
    mcu: Cpu51,
    audio_6502: Cpu6502,
    audio_huc: Huc6280,
    gfx_char: DecodedGfx,
    gfx_tiles1: DecodedGfx,
    gfx_tiles2: DecodedGfx,
    gfx_sprites: DecodedGfx,
    screen: DecoScreen,
    mixer: AudioMixer,
    audio_frame_rem: u64,
    main_cyc_rem: f64,
    audio_cyc_rem: f64,
    sub_cyc_rem: f64,
    mcu_cyc_rem: f64,
}

/// Constructs a new DEC0 / DEC1 driver instance.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let variant = Dec0Variant::from_shortname(rom_set.desc.shortname);
    let main_rom = rom_set
        .region("maincpu")
        .ok_or_else(|| format!("{}: missing 'maincpu' region", rom_set.desc.shortname))?
        .to_vec();
    let audio_rom = rom_set.region("audiocpu").map(<[u8]>::to_vec).unwrap_or_default();
    let oki_rom = rom_set.region("oki").map(<[u8]>::to_vec).unwrap_or_default();
    let mut sub_rom = rom_set.region("sub").map(<[u8]>::to_vec).unwrap_or_default();
    if variant == Dec0Variant::Hippodrm && sub_rom.len() >= 0x220 {
        h6280_decrypt(&mut sub_rom);
        // MAME hippodrm_state::init_hippodrm RTS protection patches.
        sub_rom[0x189] = 0x60;
        sub_rom[0x1AF] = 0x60;
        sub_rom[0x1DB] = 0x60;
        sub_rom[0x21A] = 0x60;
    }
    let mcu_rom = rom_set.region("mcu").map(<[u8]>::to_vec).unwrap_or_default();

    let mut char_rom = rom_set.region("char").map(<[u8]>::to_vec).unwrap_or_default();
    let tiles1_rom = rom_set.region("tiles1").map(<[u8]>::to_vec).unwrap_or_default();
    let mut tiles2_rom = rom_set.region("tiles2").map(<[u8]>::to_vec).unwrap_or_default();
    let sprites_rom = rom_set.region("sprites").map(<[u8]>::to_vec).unwrap_or_default();

    // Apply MAME ROM_CONTINUE two-halves swap on sets whose char or tiles2 ROMs are half-swapped.
    if variant.is_dec1() {
        swap_two_rom_halves(&mut char_rom);
    }
    if matches!(rom_set.desc.shortname, "baddudes" | "drgninja" | "drgninjab") {
        swap_two_rom_halves(&mut tiles2_rom);
    }

    let gfx_char = decode_dec0_char(&char_rom);
    let gfx_tiles1 = decode_dec0_tile(&tiles1_rom);
    let gfx_tiles2 = decode_dec0_tile(&tiles2_rom);
    let gfx_sprites = decode_dec0_tile(&sprites_rom);

    let core = Dec0Core {
        variant,
        main_rom,
        sub_rom,
        mcu_rom,
        ram: vec![0u16; 0x2000],
        extra_ram: vec![0u16; 0x0C00],
        spriteram: vec![0u16; 0x0400],
        buffered_spriteram: vec![0u16; 0x0400],
        pal_lo: vec![0u16; 1024],
        pal_hi: vec![0u16; 1024],
        palette: Palette::new(1024),
        tilegen: [DecoBac06::new(), DecoBac06::new(), DecoBac06::new()],
        spritegen: DecoMxc06::new(),
        pri: 0,
        prot_state: 0,
        m68k_irq6: false,
        m68k_irq5: false,
        i8751_command: 0,
        i8751_return: 0,
        i8751_ports: [0xFF; 4],
        mcu_int1: false,
        sub_ram: vec![0u8; 0x2000],
        dem01: Mb8421::new(),
        hippo_shared: [0u8; 0x20],
        hippo_prot_msb: 0,
        hippo_prot_lsb: 0,
        sub_vblank_irq: false,
        audio: Dec0AudioState::new(variant, audio_rom, oki_rom),
        audio_huc_nmi_pending: false,
        in_vblank: false,
        input_word: 0xFFFF,
        system_word: 0xFFFF,
        dsw_word: default_dsw(variant, config),
        rotary: [Rotary::default(); 2],
        facing: facing_of(rom_set.desc.shortname),
        trackball: [TrackballState::default(), TrackballState::default()],
        upd4701: [Upd4701::default(), Upd4701::default()],
        frame_number: 0,
    };

    let mut subcpu = Huc6280::new();
    subcpu.internal_io = true;
    let mut audio_huc = Huc6280::new();
    audio_huc.internal_io = true;

    let mut driver = Dec0Driver {
        desc: rom_set.desc,
        config: *config,
        core,
        maincpu: Cpu68k::new(),
        subcpu,
        mcu: Cpu51::new(Model51::I8051),
        audio_6502: Cpu6502::new(Variant6502::Cmos65sc02),
        audio_huc,
        gfx_char,
        gfx_tiles1,
        gfx_tiles2,
        gfx_sprites,
        screen: DecoScreen::new(SCREEN_W, SCREEN_H),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        audio_frame_rem: 0,
        main_cyc_rem: 0.0,
        audio_cyc_rem: 0.0,
        sub_cyc_rem: 0.0,
        mcu_cyc_rem: 0.0,
    };
    driver.reset();
    Ok(Box::new(driver))
}

impl Dec0Driver {
    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let v = self.core.variant;

        if v.has_rotary() {
            for p in 0..2 {
                let facing = self.core.facing.and_then(|f| f.in_words(&self.core.ram, p));
                self.core.rotary[p].turn(input, p, TURN_BUTTONS, 8, facing);
            }
        }
        if v.has_trackball() {
            self.core.trackball[0].update(input, 0, false);
            self.core.trackball[1].update(input, 1, false);
            self.core.upd4701[0].update_from_trackball(&self.core.trackball[0]);
            self.core.upd4701[1].update_from_trackball(&self.core.trackball[1]);
        }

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
        if p1.has(ArcadePad::BTN1) || (v.has_trackball() && input.pointer.left) {
            inp &= !0x0010;
        }
        if p1.has(ArcadePad::BTN2) || (v.has_trackball() && input.pointer.right) {
            inp &= !0x0020;
        }
        if v == Dec0Variant::Midres2 && p1.has(ArcadePad::BTN3) {
            inp &= !0x0040;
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
        if v == Dec0Variant::Midres2 && p2.has(ArcadePad::BTN3) {
            inp &= !0x4000;
        }

        let mut sys = 0xFFFFu16;
        if v.is_dec1() {
            // dec1 input layout (slyspy / bouldash / midres)
            if p1.has(ArcadePad::START) {
                inp &= !0x0080;
            }
            if p2.has(ArcadePad::START) {
                inp &= !0x8000;
            }
            if p1.has(ArcadePad::COIN) {
                sys &= !0x0001;
            }
            if p2.has(ArcadePad::COIN) {
                sys &= !0x0002;
            }
            if p1.has(ArcadePad::SERVICE) || input.service_active {
                sys &= !0x0004;
            }
            sys &= !0x0008; // VBlank bit filled dynamically
        } else {
            // dec0 input layout
            if p1.has(ArcadePad::START) {
                sys &= !0x0004;
            }
            if p2.has(ArcadePad::START) {
                sys &= !0x0008;
            }
            if p1.has(ArcadePad::COIN) {
                sys &= !0x0010;
            }
            if p2.has(ArcadePad::COIN) {
                sys &= !0x0020;
            }
            if p1.has(ArcadePad::SERVICE) || input.service_active {
                sys &= !0x0040;
            }
            sys &= !0x0080; // VBlank bit filled dynamically
        }

        self.core.input_word = inp;
        self.core.system_word = sys;
        self.core.dsw_word = default_dsw(v, &self.config);
        if input.dip_a != 0 {
            self.core.dsw_word = (self.core.dsw_word & 0xFF00) | u16::from(input.dip_a);
        }
        if input.dip_b != 0 {
            self.core.dsw_word = (self.core.dsw_word & 0x00FF) | (u16::from(input.dip_b) << 8);
        }
        if p1.has(ArcadePad::TEST)
            && !matches!(
                v,
                Dec0Variant::Robocop
                    | Dec0Variant::Robocopb
                    | Dec0Variant::Hippodrm
                    | Dec0Variant::Midres
                    | Dec0Variant::Midres2
                    | Dec0Variant::Bouldash
            )
        {
            self.core.dsw_word &= !0x0010;
        }
    }

    fn render_video(&mut self) {
        let v = self.core.variant;
        let flip = (self.core.tilegen[0].ctrlreg[0] & 0x80) != 0;
        for tg in &mut self.core.tilegen {
            tg.flip_screen = flip;
        }
        self.core.spritegen.flip_screen = flip;

        let spr =
            if v.uses_sprite_dma() { &self.core.buffered_spriteram } else { &self.core.spriteram };

        let (char_base, spr_base) = if v.is_midres_hw() { (256usize, 0usize) } else { (0, 256) };
        let pf1_base = 512usize;
        let pf2_base = 768usize;
        let pri = self.core.pri;

        self.screen.clear([0, 0, 0, 0xFF]);

        match v {
            Dec0Variant::Hbarrel => {
                self.core.tilegen[2].draw(
                    &mut self.screen,
                    &self.core.palette,
                    &self.gfx_char,
                    &self.gfx_tiles2,
                    pf2_base,
                    Y_CLIP_TOP,
                    DrawFlags::OPAQUE,
                    1,
                    0xFF,
                    |_, _, _| {},
                );
                self.core.tilegen[1].draw(
                    &mut self.screen,
                    &self.core.palette,
                    &self.gfx_char,
                    &self.gfx_tiles1,
                    pf1_base,
                    Y_CLIP_TOP,
                    DrawFlags::TRANSPARENT,
                    2,
                    0xFF,
                    |_, _, _| {},
                );
                self.core.tilegen[0].draw(
                    &mut self.screen,
                    &self.core.palette,
                    &self.gfx_char,
                    &self.gfx_tiles1,
                    char_base,
                    Y_CLIP_TOP,
                    DrawFlags::TRANSPARENT,
                    4,
                    0xFF,
                    |_, _, _| {},
                );
                self.core.spritegen.draw_sprites(
                    &mut self.screen,
                    &self.core.palette,
                    &self.gfx_sprites,
                    spr,
                    self.core.frame_number,
                    spr_base,
                    Y_CLIP_TOP,
                    Some(|colour: &mut u32, pri_mask: &mut u8| {
                        *pri_mask = 4;
                        if (*colour & 8) != 0 {
                            *pri_mask |= 2;
                        }
                    }),
                );
            }
            Dec0Variant::Baddudes | Dec0Variant::Drgninjab => {
                let (fg, bg) = if (pri & 1) != 0 { (1usize, 2usize) } else { (2usize, 1usize) };
                let (fg_gfx, fg_base) = if fg == 1 {
                    (&self.gfx_tiles1, pf1_base)
                } else {
                    (&self.gfx_tiles2, pf2_base)
                };
                let (bg_gfx, bg_base) = if bg == 1 {
                    (&self.gfx_tiles1, pf1_base)
                } else {
                    (&self.gfx_tiles2, pf2_base)
                };

                self.core.tilegen[bg].draw(
                    &mut self.screen,
                    &self.core.palette,
                    &self.gfx_char,
                    bg_gfx,
                    bg_base,
                    Y_CLIP_TOP,
                    DrawFlags::OPAQUE,
                    0,
                    0xFF,
                    |_, _, _| {},
                );
                self.core.tilegen[fg].draw(
                    &mut self.screen,
                    &self.core.palette,
                    &self.gfx_char,
                    fg_gfx,
                    fg_base,
                    Y_CLIP_TOP,
                    DrawFlags::TRANSPARENT,
                    0,
                    0xFF,
                    |_, _, _| {},
                );
                if (pri & 2) != 0 {
                    draw_bac06_upper_pens(
                        &self.core.tilegen[bg],
                        &mut self.screen,
                        &self.core.palette,
                        &self.gfx_char,
                        bg_gfx,
                        bg_base,
                        Y_CLIP_TOP,
                    );
                }
                self.core.spritegen.draw_sprites::<fn(&mut u32, &mut u8)>(
                    &mut self.screen,
                    &self.core.palette,
                    &self.gfx_sprites,
                    spr,
                    self.core.frame_number,
                    spr_base,
                    Y_CLIP_TOP,
                    None,
                );
                if (pri & 4) != 0 {
                    draw_bac06_upper_pens(
                        &self.core.tilegen[fg],
                        &mut self.screen,
                        &self.core.palette,
                        &self.gfx_char,
                        fg_gfx,
                        fg_base,
                        Y_CLIP_TOP,
                    );
                }
                self.core.tilegen[0].draw(
                    &mut self.screen,
                    &self.core.palette,
                    &self.gfx_char,
                    &self.gfx_tiles1,
                    char_base,
                    Y_CLIP_TOP,
                    DrawFlags::TRANSPARENT,
                    0,
                    0xFF,
                    |_, _, _| {},
                );
            }
            Dec0Variant::Birdtry => {
                self.screen.clear(self.core.palette.get(768));
                self.core.tilegen[1].draw(
                    &mut self.screen,
                    &self.core.palette,
                    &self.gfx_char,
                    &self.gfx_tiles1,
                    pf1_base,
                    Y_CLIP_TOP,
                    DrawFlags::TRANSPARENT,
                    0,
                    0xFF,
                    |_, _, _| {},
                );
                self.core.spritegen.draw_sprites::<fn(&mut u32, &mut u8)>(
                    &mut self.screen,
                    &self.core.palette,
                    &self.gfx_sprites,
                    spr,
                    self.core.frame_number,
                    spr_base,
                    Y_CLIP_TOP,
                    None,
                );
                self.core.tilegen[0].draw(
                    &mut self.screen,
                    &self.core.palette,
                    &self.gfx_char,
                    &self.gfx_tiles1,
                    char_base,
                    Y_CLIP_TOP,
                    DrawFlags::TRANSPARENT,
                    0,
                    0xFF,
                    |_, _, _| {},
                );
            }
            Dec0Variant::Slyspy | Dec0Variant::Bouldash => {
                self.core.tilegen[2].draw(
                    &mut self.screen,
                    &self.core.palette,
                    &self.gfx_char,
                    &self.gfx_tiles2,
                    pf2_base,
                    Y_CLIP_TOP,
                    DrawFlags::OPAQUE,
                    0,
                    0xFF,
                    |_, _, _| {},
                );
                self.core.tilegen[1].draw(
                    &mut self.screen,
                    &self.core.palette,
                    &self.gfx_char,
                    &self.gfx_tiles1,
                    pf1_base,
                    Y_CLIP_TOP,
                    DrawFlags::TRANSPARENT,
                    0,
                    0xFF,
                    |_, _, _| {},
                );
                self.core.spritegen.draw_sprites::<fn(&mut u32, &mut u8)>(
                    &mut self.screen,
                    &self.core.palette,
                    &self.gfx_sprites,
                    spr,
                    self.core.frame_number,
                    spr_base,
                    Y_CLIP_TOP,
                    None,
                );
                if (pri & 0x80) != 0 {
                    draw_bac06_upper_pens(
                        &self.core.tilegen[1],
                        &mut self.screen,
                        &self.core.palette,
                        &self.gfx_char,
                        &self.gfx_tiles1,
                        pf1_base,
                        Y_CLIP_TOP,
                    );
                }
                self.core.tilegen[0].draw(
                    &mut self.screen,
                    &self.core.palette,
                    &self.gfx_char,
                    &self.gfx_tiles1,
                    char_base,
                    Y_CLIP_TOP,
                    DrawFlags::TRANSPARENT,
                    0,
                    0xFF,
                    |_, _, _| {},
                );
            }
            Dec0Variant::Robocop
            | Dec0Variant::Robocopb
            | Dec0Variant::Hippodrm
            | Dec0Variant::Midres
            | Dec0Variant::Midres2 => {
                let (fg, bg) = if (pri & 1) != 0 { (2usize, 1usize) } else { (1usize, 2usize) };
                let (fg_gfx, fg_base) = if fg == 1 {
                    (&self.gfx_tiles1, pf1_base)
                } else {
                    (&self.gfx_tiles2, pf2_base)
                };
                let (bg_gfx, bg_base) = if bg == 1 {
                    (&self.gfx_tiles1, pf1_base)
                } else {
                    (&self.gfx_tiles2, pf2_base)
                };

                self.core.tilegen[bg].draw(
                    &mut self.screen,
                    &self.core.palette,
                    &self.gfx_char,
                    bg_gfx,
                    bg_base,
                    Y_CLIP_TOP,
                    DrawFlags::OPAQUE,
                    1,
                    0xFF,
                    |_, _, _| {},
                );
                self.core.tilegen[fg].draw(
                    &mut self.screen,
                    &self.core.palette,
                    &self.gfx_char,
                    fg_gfx,
                    fg_base,
                    Y_CLIP_TOP,
                    DrawFlags::TRANSPARENT,
                    2,
                    0xFF,
                    |_, _, _| {},
                );

                if v == Dec0Variant::Hippodrm {
                    self.core.spritegen.draw_sprites::<fn(&mut u32, &mut u8)>(
                        &mut self.screen,
                        &self.core.palette,
                        &self.gfx_sprites,
                        spr,
                        self.core.frame_number,
                        spr_base,
                        Y_CLIP_TOP,
                        None,
                    );
                } else if v.is_midres_hw() {
                    self.core.spritegen.draw_sprites(
                        &mut self.screen,
                        &self.core.palette,
                        &self.gfx_sprites,
                        spr,
                        self.core.frame_number,
                        spr_base,
                        Y_CLIP_TOP,
                        Some(|colour: &mut u32, pri_mask: &mut u8| {
                            *pri_mask = 0;
                            if (pri & 2) != 0 {
                                let trans = if (pri & 4) != 0 { 0x00 } else { 0x08 };
                                if (*colour & 0x08) == trans {
                                    *pri_mask |= 2;
                                }
                            }
                        }),
                    );
                } else {
                    // Robocop / Robocopb
                    self.core.spritegen.draw_sprites(
                        &mut self.screen,
                        &self.core.palette,
                        &self.gfx_sprites,
                        spr,
                        self.core.frame_number,
                        spr_base,
                        Y_CLIP_TOP,
                        Some(|colour: &mut u32, pri_mask: &mut u8| {
                            *pri_mask = 0;
                            if (pri & 2) != 0 {
                                let trans = if (pri & 4) != 0 { 0x08 } else { 0x00 };
                                if (*colour & 0x08) == trans {
                                    *pri_mask |= 2;
                                }
                            }
                        }),
                    );
                }

                self.core.tilegen[0].draw(
                    &mut self.screen,
                    &self.core.palette,
                    &self.gfx_char,
                    &self.gfx_tiles1,
                    char_base,
                    Y_CLIP_TOP,
                    DrawFlags::TRANSPARENT,
                    0,
                    0xFF,
                    |_, _, _| {},
                );
            }
        }
    }
}

impl ArcadeDriver for Dec0Driver {
    /// Every game here has a joystick.
    fn left_stick_is_pad(&self) -> bool {
        true
    }

    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        match self.core.variant {
            Dec0Variant::Hbarrel | Dec0Variant::Baddudes | Dec0Variant::Birdtry => {
                "M68000 + R65C02 + I8751 + 3x BAC06 + MXC06 + YM2203 + YM3812 + OKI6295".to_string()
            }
            Dec0Variant::Drgninjab => {
                "M68000 + R65C02 + 3x BAC06 + MXC06 + YM2203 + YM3812 + OKI6295".to_string()
            }
            Dec0Variant::Robocop | Dec0Variant::Hippodrm => {
                "M68000 + HuC6280 Sub + R65C02 + 3x BAC06 + MXC06 + YM2203 + YM3812 + OKI6295"
                    .to_string()
            }
            Dec0Variant::Robocopb => {
                "M68000 + R65C02 + 3x BAC06 + MXC06 + YM2203 + YM3812 + OKI6295".to_string()
            }
            Dec0Variant::Slyspy
            | Dec0Variant::Bouldash
            | Dec0Variant::Midres
            | Dec0Variant::Midres2 => {
                "M68000 + HuC6280 Audio + 3x BAC06 + MXC06 + YM2203 + YM3812 + OKI6295".to_string()
            }
        }
    }

    fn reset(&mut self) {
        self.core.reset();
        self.core.dsw_word = default_dsw(self.core.variant, &self.config);
        self.maincpu.reset(&mut self.core);
        if self.core.variant.has_sub_cpu() {
            let mut bus = SubHucBus(&mut self.core);
            self.subcpu.reset(&mut bus);
        }
        if self.core.variant.has_real_mcu() {
            self.mcu.reset();
        }
        if self.core.audio.is_huc {
            self.audio_huc.reset(&mut self.core.audio);
        } else {
            self.audio_6502.reset();
            // Step through the 6502 reset sequence.
            self.audio_6502.step(&mut self.core.audio);
        }
        self.screen.clear([0, 0, 0, 0xFF]);
        self.mixer.reset();
        self.audio_frame_rem = 0;
        self.main_cyc_rem = 0.0;
        self.audio_cyc_rem = 0.0;
        self.sub_cyc_rem = 0.0;
        self.mcu_cyc_rem = 0.0;
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
        self.core.dsw_word = default_dsw(self.core.variant, config);
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        self.core.audio.begin_frame();

        let lines_per_sec = REFRESH_HZ * f64::from(TOTAL_SCANLINES);
        let audio_per_line = if self.core.variant.is_slyspy_hw() {
            (AUDIO_SLYSPY_HUC_HZ * 3.0) / lines_per_sec
        } else if self.core.variant.is_midres_hw() {
            (AUDIO_MIDRES_HUC_HZ * 3.0) / lines_per_sec
        } else {
            AUDIO_65C02_HZ / lines_per_sec
        };
        let sub_per_line = (SUB_HUC_HZ * 3.0) / lines_per_sec;
        let mcu_per_line = MCU_8751_MACHINE_HZ / lines_per_sec;
        let oki_clock =
            if self.core.variant.is_midres_hw() { OKI_CLOCK_MIDRES_HZ } else { OKI_CLOCK_DEC0_HZ };

        let has_sub = self.core.variant.has_sub_cpu();
        let has_mcu = self.core.variant.has_real_mcu();
        let is_hippo = self.core.variant == Dec0Variant::Hippodrm;
        let is_huc_audio = self.core.audio.is_huc;

        // Sub-slices per scanline: fine interleave for all MCU and sub-CPU boards.
        let sub_slices: u32 = if has_mcu || has_sub { 4 } else { 1 };
        let sub_step = sub_per_line / f64::from(sub_slices);
        let mcu_step = mcu_per_line / f64::from(sub_slices);

        // 384x272 pixels at 6 MHz (`dec0.cpp` `set_raw`): 174,080 68000 clocks a frame. Frames start
        // at VBLANK (line 248) with the VBL interrupt, none at power on; the 68000 runs on the grid.
        let main_frame = MAIN_CLOCK_HZ as u64 * 384 / 6_000_000
            * u64::from(TOTAL_SCANLINES)
            * u64::from(self.config.cpu_speed_percent.clamp(25, 400))
            / 100;
        let (main_start, _) = crate::frame::bounds(self.maincpu.cycles(), main_frame);
        let slices = i64::from(TOTAL_SCANLINES * sub_slices);
        let mut slice = 0i64;

        for l in 0..TOTAL_SCANLINES {
            let line = (VBLANK_START_LINE + l) % TOTAL_SCANLINES;
            let vblank = !(8..VBLANK_START_LINE).contains(&line);
            self.core.in_vblank = vblank;
            if is_hippo && (main_start >= 0 || !vblank) {
                self.core.sub_vblank_irq = vblank;
            }
            if l == 0 && main_start >= 0 {
                self.core.m68k_irq6 = true;
                self.maincpu.invalidate_irq_cache();
            }

            for _ in 0..sub_slices {
                slice += 1;
                let target = (main_start + main_frame as i64 * slice / slices) as u64;
                if target > self.maincpu.cycles() {
                    self.maincpu.run(&mut self.core, target);
                }

                if has_sub {
                    self.sub_cyc_rem += sub_step;
                    let sc = self.sub_cyc_rem as u32;
                    if sc > 0 {
                        self.sub_cyc_rem -= f64::from(sc);
                        let prev_intl = self.core.dem01.int_left;
                        let mut bus = SubHucBus(&mut self.core);
                        self.subcpu.run_budget(&mut bus, sc);
                        if !prev_intl && self.core.dem01.int_left {
                            self.maincpu.invalidate_irq_cache();
                        }
                    }
                }

                if has_mcu {
                    self.mcu_cyc_rem += mcu_step;
                    let uc = self.mcu_cyc_rem as u64;
                    if uc > 0 {
                        self.mcu_cyc_rem -= uc as f64;
                        let prev_irq5 = self.core.m68k_irq5;
                        let target = self.mcu.cycles().saturating_add(uc);
                        let mut bus = Mcu8751Bus(&mut self.core);
                        self.mcu.run(&mut bus, target);
                        if !prev_irq5 && self.core.m68k_irq5 {
                            self.maincpu.invalidate_irq_cache();
                        }
                    }
                }
            }

            // Audio CPU + chips once per scanline
            if is_huc_audio {
                if self.core.audio_huc_nmi_pending {
                    self.core.audio_huc_nmi_pending = false;
                    self.audio_huc.trigger_nmi();
                }
                self.audio_cyc_rem += audio_per_line;
                let ac = self.audio_cyc_rem as u32;
                if ac > 0 {
                    self.audio_cyc_rem -= f64::from(ac);
                    self.audio_huc.run_budget(&mut self.core.audio, ac);
                }
            } else {
                self.audio_cyc_rem += audio_per_line;
                let ac = self.audio_cyc_rem as u64;
                if ac > 0 {
                    self.audio_cyc_rem -= ac as f64;
                    let target = self.audio_6502.cycles().saturating_add(ac);
                    while self.audio_6502.cycles() < target && !self.audio_6502.halted() {
                        let from = self.audio_6502.pc;
                        self.audio_6502.step(&mut self.core.audio);
                        let left = target.saturating_sub(self.audio_6502.cycles());
                        if left > 0 && self.audio_6502.branched_back(from) {
                            let audio = &self.core.audio;
                            self.audio_6502.pass_wait(left, |a| audio.peek(a));
                        }
                    }
                }
            }

            self.core.audio.step_chips_scanline(oki_clock, render_audio);
        }

        self.core.frame_number = self.core.frame_number.wrapping_add(1);

        if render_video {
            self.render_video();
        }

        // Exact frame-accurate 44.1 kHz output sample count via integer milli-Hz remainder.
        let refresh_milli = (REFRESH_HZ * 1_000.0).round() as u64;
        let num = u64::from(DEFAULT_SAMPLE_RATE) * 1_000 + self.audio_frame_rem;
        let stereo_frames = (num / refresh_milli.max(1)) as usize;
        self.audio_frame_rem = num % refresh_milli.max(1);

        if render_audio {
            self.mixer.begin_frame(stereo_frames);
            let (opl, oki) = if self.core.audio.is_slyspy { (0.35, 0.80) } else { (0.32, 0.66) };
            self.mixer.mix_resampled_mono(&self.core.audio.ym2203_buf, DOUBLE);
            self.mixer.mix_resampled_mono(&self.core.audio.ym3812_buf, route(opl, OPL));
            self.mixer.mix_resampled_mono(&self.core.audio.oki_buf, route(oki, MSM6295));
            let _ = self.mixer.finish_frame(false);
        } else {
            self.mixer.begin_frame(0);
            let _ = self.mixer.finish_frame(false);
        }
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        self.screen.video_frame()
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"DEC0", 2, |io, v| {
            self.core.state(io);
            self.maincpu.state(io);
            self.subcpu.state(io);
            self.mcu.state(io);
            self.audio_6502.state(io);
            self.audio_huc.state(io);
            self.mixer.state(io);
            self.audio_frame_rem.state(io);
            self.main_cyc_rem.state(io);
            self.audio_cyc_rem.state(io);
            self.sub_cyc_rem.state(io);
            self.mcu_cyc_rem.state(io);
            for r in &mut self.core.rotary {
                if v < 2 {
                    *r = Rotary::at(r.clockwise());
                } else {
                    r.answer_state(io);
                }
            }
        });
    }

    fn system_ram_words(&self) -> Option<&[u16]> {
        Some(&self.core.ram)
    }
}

/// Decodes DEC0 8x8 4bpp characters (`charlayout` in MAME `dec0.cpp`: planes `[0, 2, 1, 3]`).
fn decode_dec0_char(rom: &[u8]) -> DecodedGfx {
    if rom.len() < 4 {
        return DecodedGfx::default();
    }
    let q = (rom.len() * 8) / 4;
    let planes = [0, 2 * q, q, 3 * q];
    let xoff = [0, 1, 2, 3, 4, 5, 6, 7];
    let yoff = [0, 8, 16, 24, 32, 40, 48, 56];
    DecodedGfx::decode_layout(rom, 8, 8, &planes, &xoff, &yoff, 8 * 8)
}

/// Decodes DEC0 16x16 4bpp tiles and sprites (`tilelayout` in MAME `dec0.cpp`: planes `[1, 3, 0, 2]`).
fn decode_dec0_tile(rom: &[u8]) -> DecodedGfx {
    if rom.len() < 4 {
        return DecodedGfx::default();
    }
    let q = (rom.len() * 8) / 4;
    let planes = [q, 3 * q, 0, 2 * q];
    let xoff = [
        16 * 8,
        16 * 8 + 1,
        16 * 8 + 2,
        16 * 8 + 3,
        16 * 8 + 4,
        16 * 8 + 5,
        16 * 8 + 6,
        16 * 8 + 7,
        0,
        1,
        2,
        3,
        4,
        5,
        6,
        7,
    ];
    let yoff = [0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120];
    DecodedGfx::decode_layout(rom, 16, 16, &planes, &xoff, &yoff, 32 * 8)
}

/// Swaps the two halves of each of the two equal ROMs packed into `rom` (matches MAME
/// `ROM_LOAD(..., half, half)` + `ROM_CONTINUE(0, half)`).
fn swap_two_rom_halves(rom: &mut [u8]) {
    let q = rom.len() / 4;
    if q == 0 || rom.len() != q * 4 {
        return;
    }
    for i in 0..q {
        rom.swap(i, q + i);
        rom.swap(2 * q + i, 3 * q + i);
    }
}

/// Data East HuC6280 ROM bit-0 / bit-7 swap decryption (`dec0_state::h6280_decrypt`).
fn h6280_decrypt(rom: &mut [u8]) {
    for b in rom.iter_mut() {
        *b = (*b & 0x7E) | ((*b & 0x01) << 7) | ((*b & 0x80) >> 7);
    }
}

/// Computes the 16-bit DIP switch word for `variant` and `config`.
fn default_dsw(variant: Dec0Variant, config: &DriverConfig) -> u16 {
    let mut dsw: u16 = match variant {
        Dec0Variant::Hbarrel => 0xBF7F, // Demo sounds on, 3 lives, normal, allow continue
        Dec0Variant::Birdtry => 0x3FFF, // Upright panel (bits 14..15 = 0), demo sounds on
        Dec0Variant::Robocop | Dec0Variant::Robocopb => 0xFF7F, // Upright (bit 7 = 0), demo sounds on
        Dec0Variant::Slyspy => 0xFF7F, // Upright (bit 7 = 0), demo sounds on
        Dec0Variant::Bouldash => 0x7F7F, // Upright (bit 7 = 0), demo sounds on (bit 15 = 0)
        Dec0Variant::Midres | Dec0Variant::Midres2 => 0xBFFF, // Allow continue (bit 14 = 0)
        Dec0Variant::Baddudes | Dec0Variant::Drgninjab | Dec0Variant::Hippodrm => 0xFFFF,
    };

    // Apply Difficulty override on standard SW2:3,4 bits (0x0C00)
    let diff_bits = match config.difficulty {
        Difficulty::Default => None,
        Difficulty::Easiest | Difficulty::Easy => Some(0x0800),
        Difficulty::Normal => Some(0x0C00),
        Difficulty::Hard => Some(0x0400),
        Difficulty::Hardest => Some(0x0000),
    };
    if let Some(bits) = diff_bits {
        dsw = (dsw & !0x0C00) | bits;
    }

    dsw
}

/// Draws only the upper 8 pens (`pen >= 8`) of priority-marked tiles (`(colour & 8) != 0`)
/// from a BAC06 playfield over sprites (exact `TILEMAP_DRAW_LAYER0` pass for `baddudes` and
/// `slyspy`).
fn draw_bac06_upper_pens(
    tg: &DecoBac06,
    fb: &mut DecoScreen,
    palette: &Palette,
    gfx_8x8: &DecodedGfx,
    gfx_16x16: &DecodedGfx,
    col_base: usize,
    y_clip_top: i32,
) {
    let is_8x8 = tg.is_8x8();
    let gfx = if is_8x8 { gfx_8x8 } else { gfx_16x16 };
    if gfx.count == 0 {
        return;
    }
    let mut shape = (tg.ctrlreg[3] & 3) as usize;
    if shape == 3 {
        shape = 1;
    }
    let wide = tg.wide.min(2) as usize;
    let (num_cols, num_rows) = if is_8x8 {
        match shape {
            0 => (128usize, 32usize),
            1 => (64, 64),
            _ => (32, 128),
        }
    } else {
        match shape {
            0 => (64usize << wide, 16usize),
            1 => (32usize << wide, 32usize),
            _ => (16usize << wide, 64usize),
        }
    };
    let tile_px = if is_8x8 { 8usize } else { 16usize };
    let tile_shift = if is_8x8 { 3usize } else { 4usize };
    let tile_mask = tile_px - 1;
    let map_w = num_cols * tile_px;
    let map_h = num_rows * tile_px;
    let w_mask = map_w - 1;
    let h_mask = map_h - 1;

    let row_major = (tg.ctrlreg[0] & 2) != 0;
    let scrollx: i32 =
        if !row_major { -i32::from(tg.scrollreg[0]) - 0x100 } else { i32::from(tg.scrollreg[0]) };
    let scrolly: i32 = i32::from(tg.scrollreg[1]);
    let row_en = tg.supports_rc_scroll && (tg.ctrlreg[0] & 4) != 0;
    let col_en = tg.supports_rc_scroll && (tg.ctrlreg[0] & 8) != 0;
    let col_shift = usize::from(tg.scrollreg[2] & 0x0F);
    let row_shift = usize::from(tg.scrollreg[3] & 0x0F);

    let screen_w = fb.width() as usize;
    let screen_h = fb.height() as usize;
    let bank_off = if (tg.rambank & 1) != 0 { 0x1000usize } else { 0 };
    let base_sy = if tg.flip_screen {
        (map_h as i32 - 256) - scrolly + y_clip_top
    } else {
        scrolly + y_clip_top
    };

    for sy in 0..screen_h {
        let src_y_raw = base_sy + sy as i32;
        let row_off = if row_en {
            let r_idx = ((src_y_raw as usize) >> row_shift) & (0x1FF >> row_shift);
            i32::from(tg.rowscroll[r_idx & 0x0FFF])
        } else {
            0
        };
        let mut src_x_raw = scrollx + row_off;
        if tg.flip_screen {
            src_x_raw = (map_w as i32 - 256) - src_x_raw;
        }
        for sx in 0..screen_w {
            let cur_x = src_x_raw + sx as i32;
            let col_off = if col_en {
                let c_idx = (((cur_x as usize) >> 3) >> col_shift) & (0x3F >> col_shift);
                i32::from(tg.colscroll[c_idx & 0x0FFF])
            } else {
                0
            };
            let eff_y = (src_y_raw + col_off) as usize & h_mask;
            let eff_x = cur_x as usize & w_mask;
            let map_y = if tg.flip_screen { h_mask - eff_y } else { eff_y };
            let map_x = if tg.flip_screen { w_mask - eff_x } else { eff_x };

            let col = map_x >> tile_shift;
            let row = map_y >> tile_shift;
            let tile_idx = if is_8x8 {
                match shape {
                    0 => (col & 0x1F) + ((row & 0x1F) << 5) + ((col & 0x60) << 5),
                    1 => {
                        (col & 0x1F)
                            + ((row & 0x1F) << 5)
                            + ((row & 0x20) << 5)
                            + ((col & 0x20) << 6)
                    }
                    _ => (col & 0x1F) + ((row & 0x7F) << 5),
                }
            } else {
                match shape {
                    0 => {
                        if !row_major {
                            let col_mask = num_cols - 1;
                            (row & 0x0F) + ((col_mask - (col & col_mask)) << 4)
                        } else {
                            (col & 0x0F) + ((row & 0x0F) << 4) + ((col & 0x1F0) << 4)
                        }
                    }
                    1 => (col & 0x0F) + ((row & 0x1F) << 4) + ((col & 0xF0) << 5),
                    _ => (col & 0x0F) + ((row & 0x3F) << 4) + ((col & 0x70) << 6),
                }
            };

            let raw = tg.vram[((tile_idx & 0x0FFF) + bank_off) & 0x1FFF];
            let colour = usize::from(raw >> 12);
            if (colour & 8) == 0 {
                continue;
            }
            let tile = usize::from(raw & 0x0FFF);
            let fx = !row_major;
            let mut px = map_x & tile_mask;
            let py = map_y & tile_mask;
            if fx {
                px = tile_mask - px;
            }
            let pen = gfx.tile(tile)[py * tile_px + px];
            if pen >= 8 {
                let pal_idx = col_base + (colour << 4) + usize::from(pen);
                fb.set_pixel(sx as u32, sy as u32, palette.get(pal_idx));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dec0_rom_sets_match_expected_count_and_unique_names() {
        let sets = rom_sets();
        assert_eq!(sets.len(), 32);
        let mut names = std::collections::HashSet::new();
        for s in sets {
            assert_eq!(s.driver_id, DRIVER_ID);
            assert!(names.insert(s.shortname), "duplicate dec0 set: {}", s.shortname);
        }
    }

    #[test]
    fn h6280_decrypt_is_involution() {
        let mut buf: Vec<u8> = (0u8..=255).collect();
        let orig = buf.clone();
        h6280_decrypt(&mut buf);
        assert_ne!(buf, orig);
        h6280_decrypt(&mut buf);
        assert_eq!(buf, orig);
    }

    #[test]
    fn swap_two_rom_halves_swaps_quarters() {
        let mut buf = vec![1, 2, 3, 4, 5, 6, 7, 8];
        swap_two_rom_halves(&mut buf);
        assert_eq!(buf, vec![3, 4, 1, 2, 7, 8, 5, 6]);
    }
}
