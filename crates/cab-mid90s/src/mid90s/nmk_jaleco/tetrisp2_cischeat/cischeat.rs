//! Jaleco Cisco Heat / Big Run / F1 Grand Prix Star / Wild Pilot multi-68000 arcade board driver.
//!
//! Covers all 8 ROM sets (5 parents + 3 clones) from audited MAME `mame0289`
//! (`src/mame/jaleco/cischeat.cpp`, `jaleco_road.cpp`, `jaleco_zoomspr.cpp`,
//! `ms1_tmap.cpp`, `ms1_gatearray.cpp`, `BSD-3-Clause`):
//! - `bigrun`, `bigrunu` (4x 68000, D65006 gate array, Big Run sprites, dual roads)
//! - `cischeat` (4x 68000, GS88000 gate array, 5-bit tilemap color, dual roads)
//! - `f1gpstar`, `f1gpstar3`, `f1gpstar2` (4x 68000 @ 12 MHz, zoomable dual roads)
//! - `f1gpstr2` (5x 68000 with I/O CPU, zoomable dual roads)
//! - `wildplt` (5x 68000 with I/O CPU, sprite DMA, dual analog/pointer targeting)
//!
//! Racing titles support full modern gamepad controls: R2 (`triggers[0][1]`) gas,
//! L2 (`triggers[0][0]`) brake (with `BTN1`/`BTN2` digital fallback), Left Stick
//! (`axes[0][0]`) and D-pad (`LEFT`/`RIGHT`) steering, and `BTN3`/`BTN5`/`BTN6`/
//! `UP`/`DOWN` (plus `BTN4` on F1 GP Star) gear shifting.
#![forbid(unsafe_code)]

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_oki6295::Oki6295;
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;

use crate::mid90s::nmk_jaleco::tetrisp2_cischeat::cischeat_roms::{
    CisCheatVariant, cischeat_variant_for,
};
use crate::mid90s::nmk_jaleco::tetrisp2_cischeat::cischeat_video::{
    GateArrayKind, JalecoRoad, JalecoZoomSpr, Ms1GateArray, Ms1Tilemap, rrrrggggbbbbrgbx_to_rgba,
    untangle_sprites_16x16x4,
};
use crate::mid90s::nmk_jaleco::tetrisp2_cischeat::tetrisp2::state_u16_slice;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, Region, VideoFrame};

const SCANLINES_PER_FRAME: u32 = 256;
const VBLANK_SCANLINE: u32 = 240;
const SOUND_CPU_HZ: u64 = 6_000_000;
const IO_CPU_HZ: u64 = 10_000_000;
const YM2151_CLOCK_HZ: f64 = 7_000_000.0 / 2.0;
const YM2151_SAMPLE_RATE: f64 = YM2151_CLOCK_HZ / 64.0;
const OKI_SAMPLE_RATE: f64 = 4_000_000.0 / 132.0;

/// Shared board state accessed by the 4 or 5 Motorola 68000 CPUs.
struct CisCheatState {
    variant: CisCheatVariant,

    // Program ROMs
    main_rom: Vec<u8>,
    user1_rom: Vec<u8>,
    road1_rom: Vec<u8>,
    road2_rom: Vec<u8>,
    sound_rom: Vec<u8>,
    io_rom: Vec<u8>,

    // Shared & private RAM
    main_ram: Vec<u16>, // 0x0F0000..=0x0FFFFF (0x8000 words); sprites live at 0x4000..0x4800
    wildplt_spriteram: Vec<u16>, // DMA snapshot buffer (0x800 words) for Wild Pilot
    sprite_dma_reg: u16,
    link_ram: Vec<u16>,
    road1_shareram: Vec<u16>,
    road2_shareram: Vec<u16>,
    road1_ram: Vec<u16>,
    road2_ram: Vec<u16>,
    road1_work: Vec<u16>,
    road2_work: Vec<u16>,
    sound_ram: Vec<u16>,
    io_shareram: Vec<u16>,
    io_work: Vec<u16>,
    io_ready: u16,

    // Video chips & palette
    paletteram: Vec<u16>,
    palette_rgba: Vec<[u8; 4]>,
    tmaps: [Ms1Tilemap; 3],
    active_layers: u16,

    // Audio chips & latches
    gatearray: Ms1GateArray,
    ym2151: Ym2151,
    ym_prev_irq: bool,
    oki: [Oki6295; 2],
    oki_rom: [Vec<u8>; 2],
    oki_bank: [u8; 2],
    soundlatch_m2s: u16,
    soundlatch_s2m: u16,

    // CPU IRQ & reset control
    main_irq: u8,
    road1_irq: u8,
    road2_irq: u8,
    sound_irq: u8,
    io_irq: u8,
    road1_reset: bool,
    road2_reset: bool,
    sound_reset: bool,
    pending_reset_road1: bool,
    pending_reset_road2: bool,
    pending_reset_sound: bool,

    // I/O registers
    ip_select: u16,
    motor_value: u8,
    io_value: u8,
    wildplt_mux: u16,

    // Modern gamepad state (racing steering + gear toggle)
    input: FrameInput,
    config: DriverConfig,
    steer_pos: i32,
    gear_high: bool,
    prev_shift_toggle: bool,
}

impl CisCheatState {
    fn reset_state(&mut self) {
        self.main_ram.fill(0);
        self.wildplt_spriteram.fill(0);
        self.sprite_dma_reg = 0;
        self.link_ram.fill(0);
        self.road1_shareram.fill(0);
        self.road2_shareram.fill(0);
        self.road1_ram.fill(0);
        self.road2_ram.fill(0);
        self.road1_work.fill(0);
        self.road2_work.fill(0);
        self.sound_ram.fill(0);
        self.io_shareram.fill(0);
        self.io_work.fill(0);
        self.io_ready = 0;

        self.paletteram.fill(0);
        self.palette_rgba.fill([0, 0, 0, 0xFF]);
        for tm in &mut self.tmaps {
            tm.reset();
        }
        self.active_layers = 0;

        self.gatearray.reset();
        self.ym2151.reset();
        self.ym_prev_irq = false;
        for oki in &mut self.oki {
            oki.reset();
            oki.set_pin7(true);
        }
        self.oki_bank = [0, 0];
        self.soundlatch_m2s = 0;
        self.soundlatch_s2m = 0;

        self.main_irq = 0;
        self.road1_irq = 0;
        self.road2_irq = 0;
        self.sound_irq = 0;
        self.io_irq = 0;
        self.road1_reset = false;
        self.road2_reset = false;
        self.sound_reset = false;
        self.pending_reset_road1 = false;
        self.pending_reset_road2 = false;
        self.pending_reset_sound = false;

        self.ip_select = 0;
        self.motor_value = 0;
        self.io_value = 0;
        self.wildplt_mux = 0;
        self.steer_pos = 0x80;
        self.gear_high = false;
        self.prev_shift_toggle = false;
    }

    #[inline]
    fn write_palette_word(&mut self, idx: usize, val: u16, mask: u16) {
        if idx < self.paletteram.len() {
            let next = (self.paletteram[idx] & !mask) | (val & mask);
            self.paletteram[idx] = next;
            self.palette_rgba[idx] = rrrrggggbbbbrgbx_to_rgba(next);
        }
    }

    fn rebuild_palette(&mut self) {
        for (i, &w) in self.paletteram.iter().enumerate() {
            self.palette_rgba[i] = rrrrggggbbbbrgbx_to_rgba(w);
        }
    }

    fn update_racing_controls(&mut self) {
        let p1 = self.input.pads[0];
        let axis_x = self.input.axes[0][0];
        if axis_x.abs() > 1024 {
            self.steer_pos = (0x80 + ((i32::from(axis_x) * 127) / 32767)).clamp(0, 255);
        } else if p1.has(ArcadePad::LEFT) && !p1.has(ArcadePad::RIGHT) {
            self.steer_pos = (self.steer_pos - 12).max(0x18);
        } else if p1.has(ArcadePad::RIGHT) && !p1.has(ArcadePad::LEFT) {
            self.steer_pos = (self.steer_pos + 12).min(0xE8);
        } else if self.steer_pos < 0x80 {
            self.steer_pos = (self.steer_pos + 14).min(0x80);
        } else if self.steer_pos > 0x80 {
            self.steer_pos = (self.steer_pos - 14).max(0x80);
        }

        // Gear shift: BTN3 (and BTN4 on F1 GP Star) toggle; UP/BTN5 = High; DOWN/BTN6 = Low.
        let toggle_held = p1.has(ArcadePad::BTN3)
            || (matches!(self.variant, CisCheatVariant::F1GpStar | CisCheatVariant::F1GpStr2)
                && p1.has(ArcadePad::BTN4));
        if toggle_held && !self.prev_shift_toggle {
            self.gear_high = !self.gear_high;
        }
        self.prev_shift_toggle = toggle_held;

        if p1.has(ArcadePad::UP) || p1.has(ArcadePad::BTN5) {
            self.gear_high = true;
        } else if p1.has(ArcadePad::DOWN) || p1.has(ArcadePad::BTN6) {
            self.gear_high = false;
        }
    }

    #[inline]
    fn gas_amount(&self) -> u8 {
        let p1 = self.input.pads[0];
        let trig_r2 = self.input.triggers[0][1];
        if p1.has(ArcadePad::BTN1) { 0xFF } else { trig_r2 }
    }

    #[inline]
    fn brake_held(&self) -> bool {
        let p1 = self.input.pads[0];
        self.input.triggers[0][0] > 32 || p1.has(ArcadePad::BTN2)
    }

    #[inline]
    fn wheel_byte(&self) -> u8 {
        self.steer_pos.clamp(0, 255) as u8
    }

    fn bigrun_dsw_in4(&self) -> u16 {
        // Default: SW302/SW301 all normal (0xFFFF), English if region=USA/World/Europe.
        let mut d = 0xFFFFu16;
        if self.config.free_play {
            d &= !0xE000;
        }
        match self.config.difficulty {
            Difficulty::Easiest | Difficulty::Easy => d &= !0x0060,
            Difficulty::Hard => d = (d & !0x0060) | 0x0020,
            Difficulty::Hardest => d = (d & !0x0060) | 0x0040,
            Difficulty::Default | Difficulty::Normal => {}
        }
        match self.config.region {
            Region::Usa | Region::World | Region::Europe => d &= !0x0008,
            Region::Japan => d |= 0x0008,
            Region::Auto => {}
        }
        d
    }

    fn cischeat_dsw_in4(&self) -> u16 {
        let mut d = 0xFFFFu16;
        if self.config.free_play {
            d &= !0x0007;
        }
        match self.config.difficulty {
            Difficulty::Easiest | Difficulty::Easy => d &= !0x0C00,
            Difficulty::Hard => d = (d & !0x0C00) | 0x0800,
            Difficulty::Hardest => d = (d & !0x0C00) | 0x0400,
            Difficulty::Default | Difficulty::Normal => {}
        }
        match self.config.region {
            Region::Usa | Region::World | Region::Europe => d &= !0x4000,
            Region::Japan => d |= 0x4000,
            Region::Auto => {}
        }
        d
    }

    fn f1gpstar_dsw_in1(&self) -> u16 {
        // Default from MAME: Europe (0x0100), Normal (0x0C00), Demo Sounds ON (0x2000), etc.
        let mut d = 0xFDFFu16;
        match self.config.region {
            Region::Japan => d = (d & !0x0300) | 0x0300,
            Region::Usa => d = (d & !0x0300) | 0x0200,
            Region::Europe | Region::World | Region::Auto => d = (d & !0x0300) | 0x0100,
        }
        if self.config.free_play {
            if (d & 0x0300) > 0x0100 {
                d &= !0x0007;
            } else {
                d &= !0x0040;
            }
        }
        match self.config.difficulty {
            Difficulty::Easiest | Difficulty::Easy => d &= !0x0C00,
            Difficulty::Hard => d = (d & !0x0C00) | 0x0800,
            Difficulty::Hardest => d = (d & !0x0C00) | 0x0400,
            Difficulty::Default | Difficulty::Normal => {}
        }
        d
    }

    fn wildplt_dsw_in0(&self) -> u16 {
        let mut d = 0xFFFFu16;
        if self.config.free_play {
            d &= !0x0007;
        }
        match self.config.region {
            Region::Europe => d = (d & !0xC000) | 0x4000,
            Region::Usa | Region::World => d = (d & !0xC000) | 0x8000,
            Region::Japan | Region::Auto => {}
        }
        d
    }

    fn read_in1_coins(&self) -> u16 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut v = 0xFFFFu16;
        if p1.has(ArcadePad::COIN) {
            v &= !0x0001;
        }
        if p2.has(ArcadePad::COIN) {
            v &= !0x0002;
        }
        if p1.has(ArcadePad::SERVICE) || p2.has(ArcadePad::SERVICE) {
            v &= !0x0004;
        }
        if self.input.service_active || p1.has(ArcadePad::TEST) {
            v &= !0x0008;
        }
        if p1.has(ArcadePad::START) {
            v &= !0x0010;
        }
        if p2.has(ArcadePad::START) {
            v &= !0x0020;
        }
        v
    }

    fn read_bigrun_in2(&self) -> u16 {
        let p1 = self.input.pads[0];
        let mut v = 0xFFFFu16;
        if self.brake_held() {
            v &= !0x0001;
        }
        if self.gear_high {
            v &= !0x0002;
        }
        if p1.has(ArcadePad::BTN4) {
            v &= !0x0080;
        }
        v
    }

    fn read_cischeat_in2(&self) -> u16 {
        let p1 = self.input.pads[0];
        let mut v = 0xFFFFu16;
        if self.brake_held() {
            v &= !0x0001;
        }
        if self.gear_high {
            v &= !0x0002;
        }
        if self.gas_amount() > 32 {
            v &= !0x0010;
        }
        if p1.has(ArcadePad::BTN4) {
            v &= !0x0080;
        }
        v
    }

    fn read_f1gpstar_in2(&self) -> u16 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut v = 0xFFFFu16;
        if p1.has(ArcadePad::COIN) {
            v &= !0x0001;
        }
        if p2.has(ArcadePad::COIN) {
            v &= !0x0002;
        }
        if p1.has(ArcadePad::SERVICE) || p2.has(ArcadePad::SERVICE) {
            v &= !0x0004;
        }
        if self.input.service_active || p1.has(ArcadePad::TEST) {
            v &= !0x0008;
        }
        if p1.has(ArcadePad::START) {
            v &= !0x0010;
        }
        if self.gear_high {
            v &= !0x0020;
        }
        if self.brake_held() {
            v &= !0x0040;
        }
        if p2.has(ArcadePad::START) {
            v &= !0x0080;
        }
        v
    }

    fn read_wildplt_mux(&self) -> u16 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut common = 0xFFFFu16;
        if p1.has(ArcadePad::COIN) || p2.has(ArcadePad::COIN) {
            common &= !0x0001;
        }
        let split = match self.wildplt_mux & 0x0C {
            4 => {
                let mut v = 0xFFFFu16;
                if p1.has(ArcadePad::SERVICE) || p2.has(ArcadePad::SERVICE) {
                    v &= !0x0004;
                }
                if self.input.service_active || p1.has(ArcadePad::TEST) {
                    v &= !0x0008;
                }
                v
            }
            8 => {
                let mut v = 0xFFFFu16;
                if p1.has(ArcadePad::BTN3) {
                    v &= !0x0002;
                }
                if p1.has(ArcadePad::START) {
                    v &= !0x0004;
                }
                if p2.has(ArcadePad::START) {
                    v &= !0x0008;
                }
                if p2.has(ArcadePad::BTN1) {
                    v &= !0x0010;
                }
                if p2.has(ArcadePad::BTN2) {
                    v &= !0x0020;
                }
                if p1.has(ArcadePad::BTN1) || self.input.pointer.left {
                    v &= !0x0040;
                }
                if p1.has(ArcadePad::BTN2) || self.input.pointer.right {
                    v &= !0x0080;
                }
                if p2.has(ArcadePad::BTN3) {
                    v &= !0x0100;
                }
                v
            }
            _ => 0xFFFF,
        };
        split & common
    }

    fn read_wildplt_xy(&self) -> u16 {
        let axis_byte = |player: usize, axis: usize, invert: bool| -> u8 {
            if player == 0 && self.input.pointer.on_screen {
                let norm = if axis == 0 { self.input.pointer.x } else { self.input.pointer.y };
                let b = (norm.clamp(0.0, 1.0) * 255.0).round() as u8;
                return if invert { 255 - b } else { b };
            }
            let raw = i32::from(self.input.axes[player][axis]);
            let val = if raw.abs() > 1024 {
                (0x80 + (raw * 127) / 32767).clamp(0, 255) as u8
            } else {
                let pad = self.input.pads[player];
                if axis == 0 {
                    if pad.has(ArcadePad::LEFT) {
                        0x20
                    } else if pad.has(ArcadePad::RIGHT) {
                        0xE0
                    } else {
                        0x80
                    }
                } else if pad.has(ArcadePad::UP) {
                    0xE0
                } else if pad.has(ArcadePad::DOWN) {
                    0x20
                } else {
                    0x80
                }
            };
            if invert { 255 - val } else { val }
        };
        match self.ip_select {
            1 => u16::from(axis_byte(1, 1, true)) | (u16::from(axis_byte(1, 0, false)) << 8),
            2 => u16::from(axis_byte(0, 1, true)) | (u16::from(axis_byte(0, 0, false)) << 8),
            _ => 0xFFFF,
        }
    }

    fn write_cischeat_comms(&mut self, data: u16) {
        let r1 = (data & 0x02) != 0;
        let r2 = (data & 0x02) != 0;
        let snd = (data & 0x01) != 0;
        if self.road1_reset && !r1 {
            self.pending_reset_road1 = true;
        }
        if self.road2_reset && !r2 {
            self.pending_reset_road2 = true;
        }
        if self.sound_reset && !snd {
            self.pending_reset_sound = true;
        }
        self.road1_reset = r1;
        self.road2_reset = r2;
        self.sound_reset = snd;
    }

    fn write_f1gpstar_comms(&mut self, data: u16) {
        let r1 = (data & 0x01) != 0;
        let r2 = (data & 0x02) != 0;
        let snd = (data & 0x04) != 0;
        if self.road1_reset && !r1 {
            self.pending_reset_road1 = true;
        }
        if self.road2_reset && !r2 {
            self.pending_reset_road2 = true;
        }
        if self.sound_reset && !snd {
            self.pending_reset_sound = true;
        }
        self.road1_reset = r1;
        self.road2_reset = r2;
        self.sound_reset = snd;
    }

    fn write_f1gpstr2_io(&mut self, data: u16, mask: u16) {
        if (mask & 0x00FF) != 0 {
            let b = data as u8;
            if (self.io_value & 4) != 0 && (b & 4) == 0 {
                self.io_irq |= 1 << 4;
            }
            if (self.io_value & 2) != 0 && (b & 2) == 0 {
                self.io_irq |= 1 << 2;
            }
            self.io_value = b;
        }
    }
}

/// Main 68000 bus for `cischeat` family.
struct CisMainBus<'a> {
    st: &'a mut CisCheatState,
}

impl CisMainBus<'_> {
    fn read_u16_aligned(&mut self, addr: u32) -> u16 {
        let a = addr & 0x00FF_FFFE;
        match self.st.variant {
            CisCheatVariant::BigRun => match a {
                0x000000..=0x07FFFE => read_be_u16(&self.st.main_rom, a as usize),
                0x080000 => self.st.read_in1_coins(),
                0x080002 => self.st.read_bigrun_in2(),
                0x080004 => 0xFFFF,
                0x080006 => self.st.bigrun_dsw_in4(),
                0x080008 => self.st.soundlatch_s2m,
                0x080010 => match self.st.ip_select & 3 {
                    0 => u16::from(self.st.wheel_byte()) | 0xFF00,
                    3 => u16::from(self.st.gas_amount()) | 0xFF00,
                    _ => 0xFFFF,
                },
                0x082000..=0x082004 => self.st.tmaps[0].read_reg(((a - 0x082000) >> 1) as usize),
                0x082008..=0x08200C => self.st.tmaps[1].read_reg(((a - 0x082008) >> 1) as usize),
                0x082100..=0x082104 => self.st.tmaps[2].read_reg(((a - 0x082100) >> 1) as usize),
                0x082200 => 0xFFF0, // Master Unit, Unit ID 1 (Blue-White), SW1:4 ON
                0x084000..=0x0847FE => self.st.link_ram[((a - 0x084000) >> 1) as usize],
                0x088000..=0x08BFFE => self.st.road2_shareram[((a - 0x088000) >> 1) as usize],
                0x08C000..=0x08FFFE => self.st.road1_shareram[((a - 0x08C000) >> 1) as usize],
                0x090000..=0x093FFE => self.st.tmaps[0].scrollram[((a - 0x090000) >> 1) as usize],
                0x094000..=0x097FFE => self.st.tmaps[1].scrollram[((a - 0x094000) >> 1) as usize],
                0x098000..=0x09BFFE => self.st.tmaps[2].scrollram[((a - 0x098000) >> 1) as usize],
                0x09C000..=0x09FFFE => self.st.paletteram[((a - 0x09C000) >> 1) as usize],
                0x0F0000..=0x0FFFFE => self.st.main_ram[((a - 0x0F0000) >> 1) as usize],
                0x100000..=0x13FFFE => read_be_u16(&self.st.user1_rom, (a - 0x100000) as usize),
                _ => 0xFFFF,
            },
            CisCheatVariant::CisCheat => match a {
                0x000000..=0x07FFFE => read_be_u16(&self.st.main_rom, a as usize),
                0x080000 => self.st.read_in1_coins(),
                0x080002 => self.st.read_cischeat_in2(),
                0x080004 => 0xFFFF,
                0x080006 => self.st.cischeat_dsw_in4(),
                0x080010 => match self.st.ip_select & 3 {
                    0 => u16::from(self.st.wheel_byte()) | 0xFF00,
                    _ => 0xFFFF,
                },
                0x082000..=0x082004 => self.st.tmaps[0].read_reg(((a - 0x082000) >> 1) as usize),
                0x082008..=0x08200C => self.st.tmaps[1].read_reg(((a - 0x082008) >> 1) as usize),
                0x082100..=0x082104 => self.st.tmaps[2].read_reg(((a - 0x082100) >> 1) as usize),
                0x082200 => 0xFFFF,
                0x082300 => self.st.soundlatch_s2m,
                0x088000..=0x0887FE => self.st.link_ram[((a - 0x088000) >> 1) as usize],
                0x090000..=0x097FFE => self.st.road2_shareram[((a - 0x090000) >> 1) as usize],
                0x098000..=0x09FFFE => self.st.road1_shareram[((a - 0x098000) >> 1) as usize],
                0x0A0000..=0x0A7FFE => self.st.tmaps[0].scrollram[((a - 0x0A0000) >> 1) as usize],
                0x0A8000..=0x0AFFFE => self.st.tmaps[1].scrollram[((a - 0x0A8000) >> 1) as usize],
                0x0B0000..=0x0B7FFE => self.st.tmaps[2].scrollram[((a - 0x0B0000) >> 1) as usize],
                0x0B8000..=0x0BFFFE => self.st.paletteram[((a - 0x0B8000) >> 1) as usize],
                0x0F0000..=0x0FFFFE => self.st.main_ram[((a - 0x0F0000) >> 1) as usize],
                0x100000..=0x17FFFE => read_be_u16(&self.st.user1_rom, (a - 0x100000) as usize),
                _ => 0xFFFF,
            },
            CisCheatVariant::F1GpStar | CisCheatVariant::F1GpStr2 | CisCheatVariant::WildPlt => {
                match a {
                    0x000000..=0x07FFFE => read_be_u16(&self.st.main_rom, a as usize),
                    0x080000 => {
                        if self.st.variant == CisCheatVariant::WildPlt {
                            self.st.wildplt_dsw_in0()
                        } else {
                            self.st.f1gpstar_dsw_in1()
                        }
                    }
                    0x080004 => {
                        if self.st.variant == CisCheatVariant::WildPlt {
                            self.st.read_wildplt_mux()
                        } else {
                            self.st.read_f1gpstar_in2()
                        }
                    }
                    0x080006 => 0xFFFF,
                    0x080008 => self.st.soundlatch_s2m,
                    0x08000C => {
                        if self.st.variant == CisCheatVariant::F1GpStr2 {
                            0xFFF1
                        } else {
                            0xFFFF
                        }
                    }
                    0x080010 => {
                        if self.st.variant == CisCheatVariant::WildPlt {
                            self.st.read_wildplt_xy()
                        } else {
                            // Pedal is PORT_REVERSE: 0xFF when released, decreases when pressed.
                            let pedal = 0xFFu8.saturating_sub(self.st.gas_amount());
                            u16::from(pedal) | (u16::from(self.st.wheel_byte()) << 8)
                        }
                    }
                    0x080018
                        if matches!(
                            self.st.variant,
                            CisCheatVariant::F1GpStr2 | CisCheatVariant::WildPlt
                        ) =>
                    {
                        if (self.st.io_ready & 1) != 0 {
                            0x00FF
                        } else {
                            0x00F0
                        }
                    }
                    0x081000..=0x081FFE
                        if matches!(
                            self.st.variant,
                            CisCheatVariant::F1GpStr2 | CisCheatVariant::WildPlt
                        ) =>
                    {
                        self.st.io_shareram[((a - 0x081000) >> 1) as usize]
                    }
                    0x082000..=0x082004 => {
                        self.st.tmaps[0].read_reg(((a - 0x082000) >> 1) as usize)
                    }
                    0x082008..=0x08200C => {
                        self.st.tmaps[1].read_reg(((a - 0x082008) >> 1) as usize)
                    }
                    0x082100..=0x082104 => {
                        self.st.tmaps[2].read_reg(((a - 0x082100) >> 1) as usize)
                    }
                    0x088000..=0x0887FE => {
                        let idx = ((a - 0x088000) >> 1) as usize;
                        self.st.link_ram.get(idx).copied().unwrap_or(0xFFFF)
                    }
                    0x090000..=0x097FFE => self.st.road2_shareram[((a - 0x090000) >> 1) as usize],
                    0x098000..=0x09FFFE => self.st.road1_shareram[((a - 0x098000) >> 1) as usize],
                    0x0A0000..=0x0A7FFE => {
                        self.st.tmaps[0].scrollram[((a - 0x0A0000) >> 1) as usize]
                    }
                    0x0A8000..=0x0AFFFE => {
                        self.st.tmaps[1].scrollram[((a - 0x0A8000) >> 1) as usize]
                    }
                    0x0B0000..=0x0B7FFE => {
                        self.st.tmaps[2].scrollram[((a - 0x0B0000) >> 1) as usize]
                    }
                    0x0B8000..=0x0BFFFE => self.st.paletteram[((a - 0x0B8000) >> 1) as usize],
                    0x0F0000..=0x0FFFFE => self.st.main_ram[((a - 0x0F0000) >> 1) as usize],
                    0x100000..=0x17FFFE => read_be_u16(&self.st.user1_rom, (a - 0x100000) as usize),
                    _ => 0xFFFF,
                }
            }
        }
    }

    fn write_u16_aligned(&mut self, addr: u32, val: u16, mask: u16) {
        let a = addr & 0x00FF_FFFE;
        match self.st.variant {
            CisCheatVariant::BigRun => match a {
                0x080004 => {
                    if (mask & 0x00FF) != 0 {
                        self.st.motor_value = val as u8;
                    }
                }
                0x08000A => self.st.soundlatch_m2s = val,
                0x080010 => self.st.ip_select = val,
                0x080012 => self.st.ip_select = val.wrapping_add(1),
                0x082000..=0x082004 => {
                    self.st.tmaps[0].write_reg(((a - 0x082000) >> 1) as usize, val, mask);
                }
                0x082008..=0x08200C => {
                    self.st.tmaps[1].write_reg(((a - 0x082008) >> 1) as usize, val, mask);
                }
                0x082100..=0x082104 => {
                    self.st.tmaps[2].write_reg(((a - 0x082100) >> 1) as usize, val, mask);
                }
                0x082308 => self.st.write_cischeat_comms(val),
                0x082400 => combine_u16(&mut self.st.active_layers, val, mask),
                0x084000..=0x0847FE => {
                    combine_u16(&mut self.st.link_ram[((a - 0x084000) >> 1) as usize], val, mask);
                }
                0x088000..=0x08BFFE => {
                    combine_u16(
                        &mut self.st.road2_shareram[((a - 0x088000) >> 1) as usize],
                        val,
                        mask,
                    );
                }
                0x08C000..=0x08FFFE => {
                    combine_u16(
                        &mut self.st.road1_shareram[((a - 0x08C000) >> 1) as usize],
                        val,
                        mask,
                    );
                }
                0x090000..=0x093FFE => {
                    combine_u16(
                        &mut self.st.tmaps[0].scrollram[((a - 0x090000) >> 1) as usize],
                        val,
                        mask,
                    );
                }
                0x094000..=0x097FFE => {
                    combine_u16(
                        &mut self.st.tmaps[1].scrollram[((a - 0x094000) >> 1) as usize],
                        val,
                        mask,
                    );
                }
                0x098000..=0x09BFFE => {
                    combine_u16(
                        &mut self.st.tmaps[2].scrollram[((a - 0x098000) >> 1) as usize],
                        val,
                        mask,
                    );
                }
                0x09C000..=0x09FFFE => {
                    self.st.write_palette_word(((a - 0x09C000) >> 1) as usize, val, mask);
                }
                0x0F0000..=0x0FFFFE => {
                    combine_u16(&mut self.st.main_ram[((a - 0x0F0000) >> 1) as usize], val, mask);
                }
                _ => {}
            },
            CisCheatVariant::CisCheat => match a {
                0x080004 => {
                    if (mask & 0x00FF) != 0 {
                        self.st.motor_value = val as u8;
                    }
                }
                0x08000A => self.st.soundlatch_m2s = val,
                0x080010 => self.st.ip_select = val,
                0x082000..=0x082004 => {
                    self.st.tmaps[0].write_reg(((a - 0x082000) >> 1) as usize, val, mask);
                }
                0x082008..=0x08200C => {
                    self.st.tmaps[1].write_reg(((a - 0x082008) >> 1) as usize, val, mask);
                }
                0x082100..=0x082104 => {
                    self.st.tmaps[2].write_reg(((a - 0x082100) >> 1) as usize, val, mask);
                }
                0x082300 => {
                    self.st.soundlatch_m2s = val;
                    self.st.sound_irq |= 1 << 4;
                }
                0x082308 => self.st.write_cischeat_comms(val),
                0x082400 => combine_u16(&mut self.st.active_layers, val, mask),
                0x088000..=0x0887FE => {
                    combine_u16(&mut self.st.link_ram[((a - 0x088000) >> 1) as usize], val, mask);
                }
                0x090000..=0x097FFE => {
                    combine_u16(
                        &mut self.st.road2_shareram[((a - 0x090000) >> 1) as usize],
                        val,
                        mask,
                    );
                }
                0x098000..=0x09FFFE => {
                    combine_u16(
                        &mut self.st.road1_shareram[((a - 0x098000) >> 1) as usize],
                        val,
                        mask,
                    );
                }
                0x0A0000..=0x0A7FFE => {
                    combine_u16(
                        &mut self.st.tmaps[0].scrollram[((a - 0x0A0000) >> 1) as usize],
                        val,
                        mask,
                    );
                }
                0x0A8000..=0x0AFFFE => {
                    combine_u16(
                        &mut self.st.tmaps[1].scrollram[((a - 0x0A8000) >> 1) as usize],
                        val,
                        mask,
                    );
                }
                0x0B0000..=0x0B7FFE => {
                    combine_u16(
                        &mut self.st.tmaps[2].scrollram[((a - 0x0B0000) >> 1) as usize],
                        val,
                        mask,
                    );
                }
                0x0B8000..=0x0BFFFE => {
                    self.st.write_palette_word(((a - 0x0B8000) >> 1) as usize, val, mask);
                }
                0x0F0000..=0x0FFFFE => {
                    combine_u16(&mut self.st.main_ram[((a - 0x0F0000) >> 1) as usize], val, mask);
                }
                _ => {}
            },
            CisCheatVariant::F1GpStar | CisCheatVariant::F1GpStr2 | CisCheatVariant::WildPlt => {
                match a {
                    0x080000
                        if matches!(
                            self.st.variant,
                            CisCheatVariant::F1GpStr2 | CisCheatVariant::WildPlt
                        ) =>
                    {
                        self.st.write_f1gpstr2_io(val, mask);
                    }
                    0x080004 if self.st.variant == CisCheatVariant::WildPlt => {
                        self.st.wildplt_mux = val & 0x0C;
                    }
                    0x080008 => self.st.soundlatch_m2s = val,
                    0x08000C if self.st.variant == CisCheatVariant::WildPlt => {
                        if (val & 0x2000) != 0 && (self.st.sprite_dma_reg & 0x2000) == 0 {
                            self.st
                                .wildplt_spriteram
                                .copy_from_slice(&self.st.main_ram[0x4000..0x4800]);
                        }
                        combine_u16(&mut self.st.sprite_dma_reg, val, mask);
                    }
                    0x080010 if self.st.variant == CisCheatVariant::WildPlt => {
                        self.st.ip_select = val;
                    }
                    0x080018 => {
                        self.st.sound_irq |= 1 << 4;
                    }
                    0x081000..=0x081FFE
                        if matches!(
                            self.st.variant,
                            CisCheatVariant::F1GpStr2 | CisCheatVariant::WildPlt
                        ) =>
                    {
                        combine_u16(
                            &mut self.st.io_shareram[((a - 0x081000) >> 1) as usize],
                            val,
                            mask,
                        );
                    }
                    0x082000..=0x082004 => {
                        self.st.tmaps[0].write_reg(((a - 0x082000) >> 1) as usize, val, mask);
                    }
                    0x082008..=0x08200C => {
                        self.st.tmaps[1].write_reg(((a - 0x082008) >> 1) as usize, val, mask);
                    }
                    0x082100..=0x082104 => {
                        self.st.tmaps[2].write_reg(((a - 0x082100) >> 1) as usize, val, mask);
                    }
                    0x082308 => self.st.write_f1gpstar_comms(val),
                    0x082400 => combine_u16(&mut self.st.active_layers, val, mask),
                    0x088000..=0x0887FE => {
                        let idx = ((a - 0x088000) >> 1) as usize;
                        if idx < self.st.link_ram.len() {
                            combine_u16(&mut self.st.link_ram[idx], val, mask);
                        }
                    }
                    0x090000..=0x097FFE => {
                        combine_u16(
                            &mut self.st.road2_shareram[((a - 0x090000) >> 1) as usize],
                            val,
                            mask,
                        );
                    }
                    0x098000..=0x09FFFE => {
                        combine_u16(
                            &mut self.st.road1_shareram[((a - 0x098000) >> 1) as usize],
                            val,
                            mask,
                        );
                    }
                    0x0A0000..=0x0A7FFE => {
                        combine_u16(
                            &mut self.st.tmaps[0].scrollram[((a - 0x0A0000) >> 1) as usize],
                            val,
                            mask,
                        );
                    }
                    0x0A8000..=0x0AFFFE => {
                        combine_u16(
                            &mut self.st.tmaps[1].scrollram[((a - 0x0A8000) >> 1) as usize],
                            val,
                            mask,
                        );
                    }
                    0x0B0000..=0x0B7FFE => {
                        combine_u16(
                            &mut self.st.tmaps[2].scrollram[((a - 0x0B0000) >> 1) as usize],
                            val,
                            mask,
                        );
                    }
                    0x0B8000..=0x0BFFFE => {
                        self.st.write_palette_word(((a - 0x0B8000) >> 1) as usize, val, mask);
                    }
                    0x0F0000..=0x0FFFFE => {
                        combine_u16(
                            &mut self.st.main_ram[((a - 0x0F0000) >> 1) as usize],
                            val,
                            mask,
                        );
                    }
                    _ => {}
                }
            }
        }
    }
}

impl M68kBus for CisMainBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let w = self.read_u16_aligned(addr);
        if (addr & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.read_u16_aligned(addr)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        if (addr & 1) == 0 {
            self.write_u16_aligned(addr, u16::from(val) << 8, 0xFF00);
        } else {
            self.write_u16_aligned(addr, u16::from(val), 0x00FF);
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.write_u16_aligned(addr, val, 0xFFFF);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        highest_irq(self.st.main_irq)
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level < 8 {
            self.st.main_irq &= !(1 << level);
        }
        None
    }

    fn write_may_affect_ipl(&self, _addr: u32) -> bool {
        false
    }
}

/// Road sub-CPU bus (`which = 0` for road1cpu, `which = 1` for road2cpu).
struct RoadBus<'a> {
    st: &'a mut CisCheatState,
    which: usize,
}

impl RoadBus<'_> {
    fn read_u16_aligned(&mut self, addr: u32) -> u16 {
        let a = addr & 0x00FF_FFFE;
        let rom = if self.which == 0 { &self.st.road1_rom } else { &self.st.road2_rom };
        let share = if self.which == 0 { &self.st.road1_shareram } else { &self.st.road2_shareram };
        let rram = if self.which == 0 { &self.st.road1_ram } else { &self.st.road2_ram };
        let work = if self.which == 0 { &self.st.road1_work } else { &self.st.road2_work };

        match self.st.variant {
            CisCheatVariant::BigRun => match a {
                0x000000..=0x03FFFE => read_be_u16(rom, a as usize),
                0x040000..=0x043FFE => share[((a - 0x040000) >> 1) as usize],
                0x080000..=0x0807FE => rram[((a - 0x080000) >> 1) as usize],
                0x0C0000..=0x0C3FFE => work[((a - 0x0C0000) >> 1) as usize],
                _ => 0xFFFF,
            },
            CisCheatVariant::CisCheat => match a {
                0x000000..=0x03FFFE => read_be_u16(rom, a as usize),
                0x040000..=0x047FFE => share[((a - 0x040000) >> 1) as usize],
                0x080000..=0x0807FE => rram[((a - 0x080000) >> 1) as usize],
                0x0C0000..=0x0C3FFE => work[((a - 0x0C0000) >> 1) as usize],
                0x200000..=0x23FFFE => read_be_u16(rom, 0x40000 + (a - 0x200000) as usize),
                _ => 0xFFFF,
            },
            CisCheatVariant::F1GpStar | CisCheatVariant::F1GpStr2 | CisCheatVariant::WildPlt => {
                match a {
                    0x000000..=0x03FFFE => read_be_u16(rom, a as usize),
                    0x080000..=0x087FFE => share[((a - 0x080000) >> 1) as usize],
                    0x100000..=0x1007FE => rram[((a - 0x100000) >> 1) as usize],
                    0x180000..=0x183FFE => work[((a - 0x180000) >> 1) as usize],
                    _ => 0xFFFF,
                }
            }
        }
    }

    fn write_u16_aligned(&mut self, addr: u32, val: u16, mask: u16) {
        let a = addr & 0x00FF_FFFE;
        let share =
            if self.which == 0 { &mut self.st.road1_shareram } else { &mut self.st.road2_shareram };
        let rram = if self.which == 0 { &mut self.st.road1_ram } else { &mut self.st.road2_ram };
        let work = if self.which == 0 { &mut self.st.road1_work } else { &mut self.st.road2_work };

        match self.st.variant {
            CisCheatVariant::BigRun => match a {
                0x040000..=0x043FFE => {
                    combine_u16(&mut share[((a - 0x040000) >> 1) as usize], val, mask)
                }
                0x080000..=0x0807FE => {
                    combine_u16(&mut rram[((a - 0x080000) >> 1) as usize], val, mask)
                }
                0x0C0000..=0x0C3FFE => {
                    combine_u16(&mut work[((a - 0x0C0000) >> 1) as usize], val, mask)
                }
                _ => {}
            },
            CisCheatVariant::CisCheat => match a {
                0x040000..=0x047FFE => {
                    combine_u16(&mut share[((a - 0x040000) >> 1) as usize], val, mask)
                }
                0x080000..=0x0807FE => {
                    combine_u16(&mut rram[((a - 0x080000) >> 1) as usize], val, mask)
                }
                0x0C0000..=0x0C3FFE => {
                    combine_u16(&mut work[((a - 0x0C0000) >> 1) as usize], val, mask)
                }
                _ => {}
            },
            CisCheatVariant::F1GpStar | CisCheatVariant::F1GpStr2 | CisCheatVariant::WildPlt => {
                match a {
                    0x080000..=0x087FFE => {
                        combine_u16(&mut share[((a - 0x080000) >> 1) as usize], val, mask);
                    }
                    0x100000..=0x1007FE => {
                        combine_u16(&mut rram[((a - 0x100000) >> 1) as usize], val, mask);
                    }
                    0x180000..=0x183FFE => {
                        combine_u16(&mut work[((a - 0x180000) >> 1) as usize], val, mask);
                    }
                    _ => {}
                }
            }
        }
    }
}

impl M68kBus for RoadBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let w = self.read_u16_aligned(addr);
        if (addr & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.read_u16_aligned(addr)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        if (addr & 1) == 0 {
            self.write_u16_aligned(addr, u16::from(val) << 8, 0xFF00);
        } else {
            self.write_u16_aligned(addr, u16::from(val), 0x00FF);
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.write_u16_aligned(addr, val, 0xFFFF);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        let irq = if self.which == 0 { self.st.road1_irq } else { self.st.road2_irq };
        highest_irq(irq)
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level < 8 {
            if self.which == 0 {
                self.st.road1_irq &= !(1 << level);
            } else {
                self.st.road2_irq &= !(1 << level);
            }
        }
        None
    }

    fn write_may_affect_ipl(&self, _addr: u32) -> bool {
        false
    }
}

/// Sound 68000 bus for YM2151 + dual OKI6295 + gate array overlay.
struct SoundBus<'a> {
    st: &'a mut CisCheatState,
}

impl SoundBus<'_> {
    fn read_u16_aligned(&mut self, addr: u32) -> u16 {
        let a = addr & 0x00FF_FFFE;
        match a {
            0x000000..=0x03FFFE => self.st.gatearray.read_rom_word(&self.st.sound_rom, a),
            0x040000 if self.st.variant == CisCheatVariant::BigRun => self.st.soundlatch_m2s,
            0x060000 if self.st.variant == CisCheatVariant::F1GpStar => self.st.soundlatch_m2s,
            0x060004
                if matches!(
                    self.st.variant,
                    CisCheatVariant::CisCheat
                        | CisCheatVariant::F1GpStr2
                        | CisCheatVariant::WildPlt
                ) =>
            {
                self.st.soundlatch_m2s
            }
            0x080000..=0x080002 => {
                let port = ((a >> 1) & 1) as u8;
                u16::from(self.st.ym2151.read_port(port))
            }
            0x0A0000..=0x0A0002 => u16::from(self.st.oki[0].read_status()),
            0x0C0000..=0x0C0002 => u16::from(self.st.oki[1].read_status()),
            0x0E0000..=0x0FFFFE => {
                let off = ((a - 0x0E0000) >> 1) as usize;
                self.st.sound_ram[off]
            }
            _ => 0xFFFF,
        }
    }

    fn write_u16_aligned(&mut self, addr: u32, val: u16, mask: u16) {
        let a = addr & 0x00FF_FFFE;
        match a {
            0x020000..=0x02FFFE => {
                self.st.gatearray.write_overlay(((a - 0x020000) >> 1) as usize, val, mask);
            }
            0x040000 if self.st.variant == CisCheatVariant::BigRun => {
                if (mask & 0x00FF) != 0 {
                    self.st.oki_bank[0] = (val as u8) & 1;
                    self.st.oki_bank[1] = ((val >> 4) as u8) & 1;
                }
            }
            0x040002 if self.st.variant == CisCheatVariant::CisCheat => {
                if (mask & 0x00FF) != 0 {
                    self.st.oki_bank[0] = (val as u8) & 1;
                }
            }
            0x040004 => {
                if (mask & 0x00FF) != 0 {
                    if self.st.variant == CisCheatVariant::CisCheat {
                        self.st.oki_bank[1] = (val as u8) & 1;
                    } else if matches!(
                        self.st.variant,
                        CisCheatVariant::F1GpStar
                            | CisCheatVariant::F1GpStr2
                            | CisCheatVariant::WildPlt
                    ) {
                        self.st.oki_bank[0] = (val as u8) & 1;
                    }
                }
            }
            0x040008
                if matches!(
                    self.st.variant,
                    CisCheatVariant::F1GpStar
                        | CisCheatVariant::F1GpStr2
                        | CisCheatVariant::WildPlt
                ) =>
            {
                if (mask & 0x00FF) != 0 {
                    self.st.oki_bank[1] = (val as u8) & 1;
                }
            }
            0x060000
                if matches!(
                    self.st.variant,
                    CisCheatVariant::BigRun | CisCheatVariant::F1GpStar
                ) =>
            {
                self.st.soundlatch_s2m = val;
            }
            0x060002
                if matches!(
                    self.st.variant,
                    CisCheatVariant::CisCheat
                        | CisCheatVariant::F1GpStr2
                        | CisCheatVariant::WildPlt
                ) =>
            {
                self.st.soundlatch_s2m = val;
            }
            0x080000..=0x080002 => {
                if (mask & 0x00FF) != 0 {
                    let port = ((a >> 1) & 1) as u8;
                    self.st.ym2151.write_port(port, val as u8);
                }
            }
            0x0A0000..=0x0A0002 => {
                if (mask & 0x00FF) != 0 {
                    let bank = usize::from(self.st.oki_bank[0] & 1);
                    let rom = &self.st.oki_rom[0];
                    if !rom.is_empty() {
                        let base = (bank * 0x40000) % rom.len();
                        let end = (base + 0x40000).min(rom.len());
                        self.st.oki[0].write(val as u8, &rom[base..end]);
                    }
                }
            }
            0x0C0000..=0x0C0002 => {
                if (mask & 0x00FF) != 0 {
                    let bank = usize::from(self.st.oki_bank[1] & 1);
                    let rom = &self.st.oki_rom[1];
                    if !rom.is_empty() {
                        let base = (bank * 0x40000) % rom.len();
                        let end = (base + 0x40000).min(rom.len());
                        self.st.oki[1].write(val as u8, &rom[base..end]);
                    }
                }
            }
            0x0E0000..=0x0FFFFE => {
                let off = ((a - 0x0E0000) >> 1) as usize;
                combine_u16(&mut self.st.sound_ram[off], val, mask);
            }
            _ => {}
        }
    }
}

impl M68kBus for SoundBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let w = self.read_u16_aligned(addr);
        if (addr & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.read_u16_aligned(addr)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        if (addr & 1) == 0 {
            self.write_u16_aligned(addr, u16::from(val) << 8, 0xFF00);
        } else {
            self.write_u16_aligned(addr, u16::from(val), 0x00FF);
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.write_u16_aligned(addr, val, 0xFFFF);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        highest_irq(self.st.sound_irq)
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level < 8 {
            self.st.sound_irq &= !(1 << level);
        }
        None
    }

    fn write_may_affect_ipl(&self, _addr: u32) -> bool {
        false
    }
}

/// 5th 68000 I/O CPU bus (`f1gpstr2` and `wildplt`).
struct IoBus<'a> {
    st: &'a mut CisCheatState,
}

impl IoBus<'_> {
    fn read_u16_aligned(&mut self, addr: u32) -> u16 {
        let a = addr & 0x00FF_FFFE;
        match a {
            0x000000..=0x07FFFE => read_be_u16(&self.st.io_rom, a as usize),
            0x080000..=0x080FFE => self.st.io_shareram[((a - 0x080000) >> 1) as usize],
            0x180000..=0x183FFE => self.st.io_work[((a - 0x180000) >> 1) as usize],
            _ => 0xFFFF,
        }
    }

    fn write_u16_aligned(&mut self, addr: u32, val: u16, mask: u16) {
        let a = addr & 0x00FF_FFFE;
        match a {
            0x080000..=0x080FFE => {
                combine_u16(&mut self.st.io_shareram[((a - 0x080000) >> 1) as usize], val, mask);
            }
            0x100000 => combine_u16(&mut self.st.io_ready, val, mask),
            0x180000..=0x183FFE => {
                combine_u16(&mut self.st.io_work[((a - 0x180000) >> 1) as usize], val, mask);
            }
            _ => {}
        }
    }
}

impl M68kBus for IoBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let w = self.read_u16_aligned(addr);
        if (addr & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.read_u16_aligned(addr)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        if (addr & 1) == 0 {
            self.write_u16_aligned(addr, u16::from(val) << 8, 0xFF00);
        } else {
            self.write_u16_aligned(addr, u16::from(val), 0x00FF);
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.write_u16_aligned(addr, val, 0xFFFF);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        highest_irq(self.st.io_irq)
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level < 8 {
            self.st.io_irq &= !(1 << level);
        }
        None
    }

    fn write_may_affect_ipl(&self, _addr: u32) -> bool {
        false
    }
}

/// Complete Jaleco `cischeat` multi-68000 arcade board driver.
pub struct CisCheatDriver {
    desc: &'static RomSetDesc,
    main_cpu: M68kCpu,
    road1_cpu: M68kCpu,
    road2_cpu: M68kCpu,
    sound_cpu: M68kCpu,
    io_cpu: Option<M68kCpu>,
    st: CisCheatState,

    // Decoded graphics ROMs (read-only after init)
    scroll_rom: [Vec<u8>; 3],
    sprite_rom: Vec<u8>,
    road_rom: [Vec<u8>; 2],
    roads: [JalecoRoad; 2],
    spritegen: JalecoZoomSpr,

    // Frame timing & audio buffers
    frame_number: u64,
    ym_phase: f64,
    out_audio_phase: f64,
    fb: Framebuffer,
    mixer: AudioMixer,
    ym_buf: Vec<i16>,
    oki_buf: [Vec<i16>; 2],
}

impl CisCheatDriver {
    /// Constructs a new Jaleco `cischeat` board instance from a loaded ROM set.
    ///
    /// # Errors
    /// Returns an error if required ROM regions are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let variant = cischeat_variant_for(rom_set.desc.shortname);
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let user1_rom = rom_set.region("user1").map(ToOwned::to_owned).unwrap_or_default();
        let road1_rom = rom_set.require_region("road1cpu")?.to_vec();
        let road2_rom = rom_set.require_region("road2cpu")?.to_vec();
        let mut sound_rom = rom_set.require_region("soundcpu")?.to_vec();
        let io_rom = rom_set.region("iocpu").map(ToOwned::to_owned).unwrap_or_default();

        let scroll0 = rom_set.require_region("scroll0")?.to_vec();
        let scroll1 = rom_set.require_region("scroll1")?.to_vec();
        let scroll2 = rom_set.require_region("scroll2")?.to_vec();
        let sprite_rom = untangle_sprites_16x16x4(rom_set.require_region("sprites")?);
        let road0_rom = rom_set.require_region("road0")?.to_vec();
        let road1_gfx = rom_set.require_region("road1")?.to_vec();

        let mut oki1_rom = rom_set.require_region("oki1")?.to_vec();
        let mut oki2_rom = rom_set.require_region("oki2")?.to_vec();
        if variant == CisCheatVariant::BigRun {
            // Match MAME Big Run ROM_CONTINUE interleaving: swap 0x20000..0x40000 and 0x40000..0x60000.
            swap_oki_middle_halves(&mut oki1_rom);
            swap_oki_middle_halves(&mut oki2_rom);
        }

        let ga_kind = match variant {
            CisCheatVariant::BigRun => GateArrayKind::D65006,
            CisCheatVariant::CisCheat => GateArrayKind::Gs88000,
            _ => GateArrayKind::None,
        };
        let gatearray = Ms1GateArray::new(ga_kind);
        gatearray.decode_rom(&mut sound_rom);

        let (pal_entries, tmaps, roads, spritegen) = match variant {
            CisCheatVariant::BigRun => (
                0x2000usize,
                [
                    Ms1Tilemap::new(0x2000, 0x0E00 / 2, 4),
                    Ms1Tilemap::new(0x2000, 0x1600 / 2, 4),
                    Ms1Tilemap::new(0x2000, 0x3600 / 2, 4),
                ],
                [JalecoRoad::new(0x2000 / 2, false), JalecoRoad::new(0x1800 / 2, false)],
                JalecoZoomSpr::new(0x2800 / 2, true),
            ),
            CisCheatVariant::CisCheat => (
                0x4000usize,
                [
                    Ms1Tilemap::new(0x4000, 0x1C00 / 2, 5),
                    Ms1Tilemap::new(0x4000, 0x2C00 / 2, 5),
                    Ms1Tilemap::new(0x4000, 0x6C00 / 2, 5),
                ],
                [JalecoRoad::new(0x3800 / 2, false), JalecoRoad::new(0x4800 / 2, false)],
                JalecoZoomSpr::new(0x5000 / 2, false),
            ),
            CisCheatVariant::F1GpStar | CisCheatVariant::F1GpStr2 | CisCheatVariant::WildPlt => (
                0x4000usize,
                [
                    Ms1Tilemap::new(0x4000, 0x1E00 / 2, 4),
                    Ms1Tilemap::new(0x4000, 0x2E00 / 2, 4),
                    Ms1Tilemap::new(0x4000, 0x6E00 / 2, 4),
                ],
                [JalecoRoad::new(0x3800 / 2, true), JalecoRoad::new(0x4800 / 2, true)],
                JalecoZoomSpr::new(0x5000 / 2, false),
            ),
        };

        let oki0 = Oki6295::new(true);
        let oki1 = Oki6295::new(true);

        let st = CisCheatState {
            variant,
            main_rom,
            user1_rom,
            road1_rom,
            road2_rom,
            sound_rom,
            io_rom,
            main_ram: vec![0; 0x8000],
            wildplt_spriteram: vec![0; 0x800],
            sprite_dma_reg: 0,
            link_ram: vec![0; 0x400],
            road1_shareram: vec![0; 0x4000],
            road2_shareram: vec![0; 0x4000],
            road1_ram: vec![0; 0x400],
            road2_ram: vec![0; 0x400],
            road1_work: vec![0; 0x2000],
            road2_work: vec![0; 0x2000],
            sound_ram: vec![0; 0x10000],
            io_shareram: vec![0; 0x800],
            io_work: vec![0; 0x2000],
            io_ready: 0,
            paletteram: vec![0; pal_entries],
            palette_rgba: vec![[0, 0, 0, 0xFF]; pal_entries],
            tmaps,
            active_layers: 0,
            gatearray,
            ym2151: Ym2151::new(),
            ym_prev_irq: false,
            oki: [oki0, oki1],
            oki_rom: [oki1_rom, oki2_rom],
            oki_bank: [0, 0],
            soundlatch_m2s: 0,
            soundlatch_s2m: 0,
            main_irq: 0,
            road1_irq: 0,
            road2_irq: 0,
            sound_irq: 0,
            io_irq: 0,
            road1_reset: false,
            road2_reset: false,
            sound_reset: false,
            pending_reset_road1: false,
            pending_reset_road2: false,
            pending_reset_sound: false,
            ip_select: 0,
            motor_value: 0,
            io_value: 0,
            wildplt_mux: 0,
            input: FrameInput::default(),
            config: *config,
            steer_pos: 0x80,
            gear_high: false,
            prev_shift_toggle: false,
        };

        let has_io = matches!(variant, CisCheatVariant::F1GpStr2 | CisCheatVariant::WildPlt);
        let w = rom_set.desc.screen.width as usize;
        let h = rom_set.desc.screen.height as usize;

        let mut drv = Self {
            desc: rom_set.desc,
            main_cpu: M68kCpu::new(),
            road1_cpu: M68kCpu::new(),
            road2_cpu: M68kCpu::new(),
            sound_cpu: M68kCpu::new(),
            io_cpu: if has_io { Some(M68kCpu::new()) } else { None },
            st,
            scroll_rom: [scroll0, scroll1, scroll2],
            sprite_rom,
            road_rom: [road0_rom, road1_gfx],
            roads,
            spritegen,
            frame_number: 0,
            ym_phase: 0.0,
            out_audio_phase: 0.0,
            fb: Framebuffer::new(w as u32, h as u32),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            ym_buf: Vec::with_capacity(2048),
            oki_buf: [Vec::with_capacity(1024), Vec::with_capacity(1024)],
        };
        drv.reset();
        Ok(drv)
    }

    fn main_clock_hz(&self) -> u64 {
        match self.st.variant {
            CisCheatVariant::BigRun | CisCheatVariant::CisCheat => 10_000_000,
            CisCheatVariant::F1GpStar | CisCheatVariant::F1GpStr2 | CisCheatVariant::WildPlt => {
                12_000_000
            }
        }
    }

    fn apply_pending_resets(&mut self) {
        if self.st.pending_reset_road1 {
            self.st.pending_reset_road1 = false;
            let mut bus = RoadBus { st: &mut self.st, which: 0 };
            self.road1_cpu.reset(&mut bus);
        }
        if self.st.pending_reset_road2 {
            self.st.pending_reset_road2 = false;
            let mut bus = RoadBus { st: &mut self.st, which: 1 };
            self.road2_cpu.reset(&mut bus);
        }
        if self.st.pending_reset_sound {
            self.st.pending_reset_sound = false;
            let mut bus = SoundBus { st: &mut self.st };
            self.sound_cpu.reset(&mut bus);
        }
    }

    fn render_video(&mut self) {
        let w = self.fb.width() as usize;
        let h = self.fb.height() as usize;
        let vis_y0 = 16usize;
        let vis_y1 = vis_y0 + h;
        let rgba = self.fb.rgba_mut();
        let pal = &self.st.palette_rgba;
        let spriteram: &[u16] = if self.st.variant == CisCheatVariant::WildPlt {
            &self.st.wildplt_spriteram
        } else {
            &self.st.main_ram[0x4000..0x4800]
        };

        match self.st.variant {
            CisCheatVariant::BigRun => {
                let bg = pal[0x1000 & (pal.len() - 1)];
                fill_fb(rgba, bg);
                for i in (4..=7u8).rev() {
                    self.roads[0].draw(
                        &self.st.road1_ram,
                        &self.road_rom[0],
                        pal,
                        rgba,
                        w,
                        vis_y0,
                        vis_y1,
                        i,
                        i,
                        i != 7,
                    );
                    self.roads[1].draw(
                        &self.st.road2_ram,
                        &self.road_rom[1],
                        pal,
                        rgba,
                        w,
                        vis_y0,
                        vis_y1,
                        i,
                        i,
                        true,
                    );
                    self.spritegen.draw(
                        spriteram,
                        &self.sprite_rom,
                        pal,
                        rgba,
                        w,
                        vis_y0,
                        vis_y1,
                        i32::from(i) + 1,
                        i32::from(i),
                    );
                }
                self.st.tmaps[0].draw(&self.scroll_rom[0], pal, rgba, w, vis_y0, vis_y1);
                self.st.tmaps[1].draw(&self.scroll_rom[1], pal, rgba, w, vis_y0, vis_y1);
                for i in (0..=3u8).rev() {
                    self.roads[0].draw(
                        &self.st.road1_ram,
                        &self.road_rom[0],
                        pal,
                        rgba,
                        w,
                        vis_y0,
                        vis_y1,
                        i,
                        i,
                        true,
                    );
                    self.roads[1].draw(
                        &self.st.road2_ram,
                        &self.road_rom[1],
                        pal,
                        rgba,
                        w,
                        vis_y0,
                        vis_y1,
                        i,
                        i,
                        true,
                    );
                    self.spritegen.draw(
                        spriteram,
                        &self.sprite_rom,
                        pal,
                        rgba,
                        w,
                        vis_y0,
                        vis_y1,
                        i32::from(i) + 1,
                        i32::from(i),
                    );
                }
                self.st.tmaps[2].draw(&self.scroll_rom[2], pal, rgba, w, vis_y0, vis_y1);
            }
            CisCheatVariant::CisCheat => {
                fill_fb(rgba, pal[0]);
                self.roads[0].draw(
                    &self.st.road1_ram,
                    &self.road_rom[0],
                    pal,
                    rgba,
                    w,
                    vis_y0,
                    vis_y1,
                    7,
                    5,
                    false,
                );
                self.roads[1].draw(
                    &self.st.road2_ram,
                    &self.road_rom[1],
                    pal,
                    rgba,
                    w,
                    vis_y0,
                    vis_y1,
                    7,
                    5,
                    true,
                );
                self.st.tmaps[0].draw(&self.scroll_rom[0], pal, rgba, w, vis_y0, vis_y1);
                self.st.tmaps[1].draw(&self.scroll_rom[1], pal, rgba, w, vis_y0, vis_y1);
                self.spritegen.draw(
                    spriteram,
                    &self.sprite_rom,
                    pal,
                    rgba,
                    w,
                    vis_y0,
                    vis_y1,
                    15,
                    3,
                );
                self.roads[0].draw(
                    &self.st.road1_ram,
                    &self.road_rom[0],
                    pal,
                    rgba,
                    w,
                    vis_y0,
                    vis_y1,
                    4,
                    1,
                    true,
                );
                self.roads[1].draw(
                    &self.st.road2_ram,
                    &self.road_rom[1],
                    pal,
                    rgba,
                    w,
                    vis_y0,
                    vis_y1,
                    4,
                    1,
                    true,
                );
                self.spritegen.draw(
                    spriteram,
                    &self.sprite_rom,
                    pal,
                    rgba,
                    w,
                    vis_y0,
                    vis_y1,
                    2,
                    2,
                );
                self.roads[0].draw(
                    &self.st.road1_ram,
                    &self.road_rom[0],
                    pal,
                    rgba,
                    w,
                    vis_y0,
                    vis_y1,
                    0,
                    0,
                    true,
                );
                self.roads[1].draw(
                    &self.st.road2_ram,
                    &self.road_rom[1],
                    pal,
                    rgba,
                    w,
                    vis_y0,
                    vis_y1,
                    0,
                    0,
                    true,
                );
                self.spritegen.draw(
                    spriteram,
                    &self.sprite_rom,
                    pal,
                    rgba,
                    w,
                    vis_y0,
                    vis_y1,
                    1,
                    0,
                );
                self.st.tmaps[2].draw(&self.scroll_rom[2], pal, rgba, w, vis_y0, vis_y1);
                self.spritegen.draw(
                    spriteram,
                    &self.sprite_rom,
                    pal,
                    rgba,
                    w,
                    vis_y0,
                    vis_y1,
                    16,
                    16,
                );
            }
            CisCheatVariant::F1GpStar | CisCheatVariant::F1GpStr2 | CisCheatVariant::WildPlt => {
                fill_fb(rgba, pal[0]);
                self.roads[1].draw(
                    &self.st.road2_ram,
                    &self.road_rom[1],
                    pal,
                    rgba,
                    w,
                    vis_y0,
                    vis_y1,
                    6,
                    7,
                    false,
                );
                self.roads[0].draw(
                    &self.st.road1_ram,
                    &self.road_rom[0],
                    pal,
                    rgba,
                    w,
                    vis_y0,
                    vis_y1,
                    6,
                    7,
                    true,
                );
                self.st.tmaps[0].draw(&self.scroll_rom[0], pal, rgba, w, vis_y0, vis_y1);
                self.st.tmaps[1].draw(&self.scroll_rom[1], pal, rgba, w, vis_y0, vis_y1);
                self.roads[1].draw(
                    &self.st.road2_ram,
                    &self.road_rom[1],
                    pal,
                    rgba,
                    w,
                    vis_y0,
                    vis_y1,
                    1,
                    5,
                    true,
                );
                self.roads[0].draw(
                    &self.st.road1_ram,
                    &self.road_rom[0],
                    pal,
                    rgba,
                    w,
                    vis_y0,
                    vis_y1,
                    1,
                    5,
                    true,
                );
                self.spritegen.draw(
                    spriteram,
                    &self.sprite_rom,
                    pal,
                    rgba,
                    w,
                    vis_y0,
                    vis_y1,
                    15,
                    2,
                );
                self.roads[1].draw(
                    &self.st.road2_ram,
                    &self.road_rom[1],
                    pal,
                    rgba,
                    w,
                    vis_y0,
                    vis_y1,
                    0,
                    0,
                    true,
                );
                self.roads[0].draw(
                    &self.st.road1_ram,
                    &self.road_rom[0],
                    pal,
                    rgba,
                    w,
                    vis_y0,
                    vis_y1,
                    0,
                    0,
                    true,
                );
                self.spritegen.draw(
                    spriteram,
                    &self.sprite_rom,
                    pal,
                    rgba,
                    w,
                    vis_y0,
                    vis_y1,
                    1,
                    1,
                );
                self.st.tmaps[2].draw(&self.scroll_rom[2], pal, rgba, w, vis_y0, vis_y1);
                self.spritegen.draw(
                    spriteram,
                    &self.sprite_rom,
                    pal,
                    rgba,
                    w,
                    vis_y0,
                    vis_y1,
                    0,
                    0,
                );
            }
        }
    }

    fn finish_audio(&mut self) {
        let out_rate = f64::from(self.mixer.sample_rate());
        let exact = out_rate / self.desc.screen.refresh_hz + self.out_audio_phase;
        let out_frames = exact.floor() as usize;
        self.out_audio_phase = exact - out_frames as f64;
        self.mixer.begin_frame(out_frames);

        // Generate OKI6295 samples for this frame.
        let oki_frames = ((OKI_SAMPLE_RATE / self.desc.screen.refresh_hz).round() as usize).max(1);
        for ch in 0..2 {
            self.oki_buf[ch].clear();
            let bank = usize::from(self.st.oki_bank[ch] & 1);
            let rom = &self.st.oki_rom[ch];
            if !rom.is_empty() {
                let base = (bank * 0x40000) % rom.len();
                let end = (base + 0x40000).min(rom.len());
                let slice = &rom[base..end];
                for _ in 0..oki_frames {
                    self.oki_buf[ch].push(self.st.oki[ch].step_sample(slice));
                }
            }
        }

        // Mix YM2151 (stereo, ~54.7 kHz) + 2x OKI6295 (mono, ~30.3 kHz) into 44.1 kHz stereo.
        self.mixer.mix_resampled_stereo(&self.ym_buf, 160);
        self.mixer.mix_resampled_mono(&self.oki_buf[0], 96);
        self.mixer.mix_resampled_mono(&self.oki_buf[1], 96);
        let _ = self.mixer.finish_frame(false);
    }
}

impl ArcadeDriver for CisCheatDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        match self.st.variant {
            CisCheatVariant::BigRun => {
                "Jaleco Big Run | 4x 68000 | YM2151 + 2x OKI6295 | Dual Roads | 256x224".into()
            }
            CisCheatVariant::CisCheat => {
                "Jaleco Cisco Heat | 4x 68000 | YM2151 + 2x OKI6295 | Dual Roads | 256x216".into()
            }
            CisCheatVariant::F1GpStar => {
                "Jaleco Grand Prix Star | 4x 68000 | YM2151 + 2x OKI6295 | Zoom Roads | 256x224"
                    .into()
            }
            CisCheatVariant::F1GpStr2 => {
                "Jaleco F-1 Grand Prix Star II | 5x 68000 | YM2151 + 2x OKI6295 | Zoom Roads | 256x224".into()
            }
            CisCheatVariant::WildPlt => {
                "Jaleco Wild Pilot | 5x 68000 | YM2151 + 2x OKI6295 | Zoom Roads | 256x224".into()
            }
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.st.input = *input;
        self.st.update_racing_controls();

        let speed_pct = u64::from(self.st.config.cpu_speed_percent.clamp(25, 400));
        let main_hz = self.main_clock_hz();
        let main_per_frame =
            ((main_hz as f64 / self.desc.screen.refresh_hz).round() as u64) * speed_pct / 100;
        let main_per_line = (main_per_frame / u64::from(SCANLINES_PER_FRAME)).max(1);
        let snd_per_line =
            ((SOUND_CPU_HZ as f64 / self.desc.screen.refresh_hz / f64::from(SCANLINES_PER_FRAME))
                .round() as u64)
                .max(1);
        let io_per_line =
            ((IO_CPU_HZ as f64 / self.desc.screen.refresh_hz / f64::from(SCANLINES_PER_FRAME))
                .round() as u64)
                .max(1);
        let ym_per_line =
            YM2151_SAMPLE_RATE / self.desc.screen.refresh_hz / f64::from(SCANLINES_PER_FRAME);

        self.ym_buf.clear();
        let odd_frame = (self.frame_number & 1) != 0;

        for line in 0..SCANLINES_PER_FRAME {
            // Main CPU scanline interrupts (bigrun_scanline).
            if odd_frame {
                if line == VBLANK_SCANLINE {
                    self.st.main_irq |= 1 << 1;
                    self.main_cpu.invalidate_irq_cache();
                }
            } else {
                if line == 0 {
                    self.st.main_irq |= 1 << 2;
                    self.main_cpu.invalidate_irq_cache();
                } else if line == VBLANK_SCANLINE {
                    self.st.main_irq |= 1 << 4;
                    self.main_cpu.invalidate_irq_cache();
                }
            }

            // Road CPUs receive VBLANK IRQ4 every frame.
            if line == VBLANK_SCANLINE {
                self.st.road1_irq |= 1 << 4;
                self.st.road2_irq |= 1 << 4;
                self.road1_cpu.invalidate_irq_cache();
                self.road2_cpu.invalidate_irq_cache();
            }

            // Run Main 68000.
            let m_target = self.main_cpu.cycles().wrapping_add(main_per_line);
            {
                let mut bus = CisMainBus { st: &mut self.st };
                self.main_cpu.run(&mut bus, m_target);
            }
            self.apply_pending_resets();

            // Run Road 1 & Road 2 68000s.
            if !self.st.road1_reset {
                let r1_target = self.road1_cpu.cycles().wrapping_add(main_per_line);
                let mut bus = RoadBus { st: &mut self.st, which: 0 };
                self.road1_cpu.run(&mut bus, r1_target);
            }
            if !self.st.road2_reset {
                let r2_target = self.road2_cpu.cycles().wrapping_add(main_per_line);
                let mut bus = RoadBus { st: &mut self.st, which: 1 };
                self.road2_cpu.run(&mut bus, r2_target);
            }

            // Run 5th I/O 68000 if present.
            if let Some(io_cpu) = self.io_cpu.as_mut() {
                if self.st.io_irq != 0 {
                    io_cpu.invalidate_irq_cache();
                }
                let io_target = io_cpu.cycles().wrapping_add(io_per_line);
                let mut bus = IoBus { st: &mut self.st };
                io_cpu.run(&mut bus, io_target);
            }

            // Step YM2151 timers (and collect stereo samples when audio is rendered).
            self.ym_phase += ym_per_line;
            let ym_steps = self.ym_phase.floor() as u32;
            self.ym_phase -= f64::from(ym_steps);
            if render_audio {
                for _ in 0..ym_steps {
                    let (l, r) = self.st.ym2151.step_sample();
                    self.ym_buf.push(l);
                    self.ym_buf.push(r);
                }
            } else if ym_steps > 0 {
                self.st.ym2151.step_timers_only(ym_steps);
            }
            let cur_ym_irq = self.st.ym2151.irq();
            if cur_ym_irq && !self.st.ym_prev_irq {
                self.st.sound_irq |= 1 << 4;
                self.sound_cpu.invalidate_irq_cache();
            }
            self.st.ym_prev_irq = cur_ym_irq;

            // Run Sound 68000.
            if !self.st.sound_reset {
                if self.st.sound_irq != 0 {
                    self.sound_cpu.invalidate_irq_cache();
                }
                let s_target = self.sound_cpu.cycles().wrapping_add(snd_per_line);
                let mut bus = SoundBus { st: &mut self.st };
                self.sound_cpu.run(&mut bus, s_target);
            }
        }

        self.frame_number = self.frame_number.wrapping_add(1);

        if render_video {
            self.render_video();
        }
        if render_audio {
            self.finish_audio();
        }
    }

    fn reset(&mut self) {
        self.st.reset_state();
        self.frame_number = 0;
        self.ym_phase = 0.0;
        self.out_audio_phase = 0.0;
        self.mixer.reset();

        {
            let mut bus = CisMainBus { st: &mut self.st };
            self.main_cpu.reset(&mut bus);
        }
        {
            let mut bus = RoadBus { st: &mut self.st, which: 0 };
            self.road1_cpu.reset(&mut bus);
        }
        {
            let mut bus = RoadBus { st: &mut self.st, which: 1 };
            self.road2_cpu.reset(&mut bus);
        }
        {
            let mut bus = SoundBus { st: &mut self.st };
            self.sound_cpu.reset(&mut bus);
        }
        if let Some(io_cpu) = self.io_cpu.as_mut() {
            let mut bus = IoBus { st: &mut self.st };
            io_cpu.reset(&mut bus);
        }
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.st.config = *config;
    }

    fn fast_boot_frames(&self) -> usize {
        90
    }

    fn state(&mut self, io: &mut StateIo) {
        self.main_cpu.state(io);
        self.road1_cpu.state(io);
        self.road2_cpu.state(io);
        self.sound_cpu.state(io);
        if let Some(io_cpu) = self.io_cpu.as_mut() {
            io_cpu.state(io);
        }
        state_u16_slice(&mut self.st.main_ram, io);
        state_u16_slice(&mut self.st.wildplt_spriteram, io);
        self.st.sprite_dma_reg.state(io);
        state_u16_slice(&mut self.st.link_ram, io);
        state_u16_slice(&mut self.st.road1_shareram, io);
        state_u16_slice(&mut self.st.road2_shareram, io);
        state_u16_slice(&mut self.st.road1_ram, io);
        state_u16_slice(&mut self.st.road2_ram, io);
        state_u16_slice(&mut self.st.road1_work, io);
        state_u16_slice(&mut self.st.road2_work, io);
        state_u16_slice(&mut self.st.sound_ram, io);
        state_u16_slice(&mut self.st.io_shareram, io);
        state_u16_slice(&mut self.st.io_work, io);
        self.st.io_ready.state(io);
        state_u16_slice(&mut self.st.paletteram, io);
        for tm in &mut self.st.tmaps {
            tm.state(io);
        }
        self.st.active_layers.state(io);
        self.st.gatearray.state(io);
        self.st.ym2151.state(io);
        self.st.ym_prev_irq.state(io);
        self.st.oki[0].state(io);
        self.st.oki[1].state(io);
        io.bytes(&mut self.st.oki_bank);
        self.st.soundlatch_m2s.state(io);
        self.st.soundlatch_s2m.state(io);
        self.st.main_irq.state(io);
        self.st.road1_irq.state(io);
        self.st.road2_irq.state(io);
        self.st.sound_irq.state(io);
        self.st.io_irq.state(io);
        self.st.road1_reset.state(io);
        self.st.road2_reset.state(io);
        self.st.sound_reset.state(io);
        self.st.pending_reset_road1.state(io);
        self.st.pending_reset_road2.state(io);
        self.st.pending_reset_sound.state(io);
        self.st.ip_select.state(io);
        self.st.motor_value.state(io);
        self.st.io_value.state(io);
        self.st.wildplt_mux.state(io);
        self.st.steer_pos.state(io);
        self.st.gear_high.state(io);
        self.st.prev_shift_toggle.state(io);
        self.frame_number.state(io);
        self.ym_phase.state(io);
        self.out_audio_phase.state(io);
        self.mixer.state(io);
        if io.loading() {
            self.st.rebuild_palette();
        }
    }

    fn system_ram_words(&self) -> Option<&[u16]> {
        Some(&self.st.main_ram)
    }
}

/// Constructs a Jaleco `cischeat` board driver instance.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(CisCheatDriver::new(rom_set, config)?))
}

fn swap_oki_middle_halves(rom: &mut [u8]) {
    if rom.len() < 0x60000 {
        return;
    }
    let (left, right) = rom.split_at_mut(0x40000);
    left[0x20000..0x40000].swap_with_slice(&mut right[0x00000..0x20000]);
}

#[inline]
fn fill_fb(rgba: &mut [u8], color: [u8; 4]) {
    for px in rgba.as_chunks_mut::<4>().0 {
        *px = color;
    }
}

#[inline]
fn highest_irq(mask: u8) -> u8 {
    for lvl in (1..=7u8).rev() {
        if (mask & (1 << lvl)) != 0 {
            return lvl;
        }
    }
    0
}

#[inline]
fn read_be_u16(slice: &[u8], off: usize) -> u16 {
    if off + 1 < slice.len() { u16::from_be_bytes([slice[off], slice[off + 1]]) } else { 0xFFFF }
}

#[inline]
fn combine_u16(dst: &mut u16, val: u16, mask: u16) {
    *dst = (*dst & !mask) | (val & mask);
}
