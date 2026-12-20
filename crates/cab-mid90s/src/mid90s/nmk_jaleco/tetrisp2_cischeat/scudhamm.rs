//! Jaleco Scud Hammer / Arm Champs II / Captain Flag single-68000 arcade board driver.
//!
//! Covers all 7 ROM sets (4 parents + 3 clones) from audited MAME `mame0289`
//! (`src/mame/jaleco/scudhamm.cpp`, `jaleco_zoomspr.cpp`, `ms1_tmap.cpp`, `BSD-3-Clause`):
//! - `scudhamm`, `scudhamma`
//! - `armchmp2`, `armchmp2o2`, `armchmp2o`
//! - `captflag`, `vscaptfl`
#![forbid(unsafe_code)]

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{MSM6295, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_oki6295::Oki6295;
use forge_state::{StateIo, Stateful};

use crate::mid90s::nmk_jaleco::tetrisp2_cischeat::cischeat_roms::{
    ScudHammVariant, scudhamm_variant_for,
};
use crate::mid90s::nmk_jaleco::tetrisp2_cischeat::cischeat_video::{
    JalecoZoomSpr, Ms1Tilemap, rrrrggggbbbbrgbx_to_rgba, untangle_sprites_16x16x4,
};
use crate::mid90s::nmk_jaleco::tetrisp2_cischeat::tetrisp2::state_u16_slice;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, Region, VideoFrame};

const M68K_CLOCK_HZ: u64 = 12_000_000;
const SCANLINES_PER_FRAME: u32 = 256;
const OKI_SAMPLE_RATE: f64 = 2_000_000.0 / 132.0;

struct ScudHammState {
    variant: ScudHammVariant,
    main_rom: Vec<u8>,
    main_ram: Vec<u16>,
    paletteram: Vec<u16>,
    palette_rgba: Vec<[u8; 4]>,
    tmaps: [Ms1Tilemap; 2],

    // Dual OKI6295
    oki: [Oki6295; 2],
    oki_rom: [Vec<u8>; 2],
    oki_window: [Vec<u8>; 2],
    oki_bank: [u8; 2],

    // Board-specific I/O & motors
    adc_latch: u8,
    motor_cmd: u16,
    arm_motor_cmd: u16,
    arm_pos: i32,
    arm_prev: i32,
    hammer_prev: i32,
    captflag_leds: u16,
    captflag_motor_cmd: [u16; 2],
    captflag_motor_pos: [u16; 2],
    nvram: Vec<u16>,

    irq_pending: u8,
    input: FrameInput,
    config: DriverConfig,
}

impl ScudHammState {
    fn reset_state(&mut self) {
        self.main_ram.fill(0);
        self.paletteram.fill(0);
        self.palette_rgba.fill([0, 0, 0, 0xFF]);
        for tm in &mut self.tmaps {
            tm.reset();
        }
        for oki in &mut self.oki {
            oki.reset();
            oki.set_pin7(true);
        }
        self.oki_bank = match self.variant {
            ScudHammVariant::CaptFlag | ScudHammVariant::VsCaptFl => [1, 1],
            _ => [0, 0],
        };
        self.refresh_oki_window(0);
        self.refresh_oki_window(1);

        self.adc_latch = 0;
        self.motor_cmd = 0;
        self.arm_motor_cmd = 0;
        self.arm_pos = 0x80;
        self.arm_prev = 0x80;
        self.hammer_prev = 0;
        self.captflag_leds = 0;
        self.captflag_motor_cmd = [0, 0];
        self.captflag_motor_pos = [0, 0];
        self.irq_pending = 0;
    }

    fn refresh_oki_window(&mut self, which: usize) {
        let rom = &self.oki_rom[which];
        let win = &mut self.oki_window[which];
        if rom.is_empty() {
            win.fill(0);
            return;
        }
        match self.variant {
            ScudHammVariant::CaptFlag | ScudHammVariant::VsCaptFl => {
                // 0x00000..=0x1FFFF fixed ROM, 0x20000..=0x3FFFF banked (128 KiB stride).
                let hi_base = (usize::from(self.oki_bank[which] & 7) * 0x20000) % rom.len();
                for i in 0..0x20000usize {
                    win[i] = rom[i % rom.len()];
                    win[0x20000 + i] = rom[(hi_base + i) % rom.len()];
                }
            }
            ScudHammVariant::ScudHamm | ScudHammVariant::ArmChmp2 => {
                // Full 256 KiB bank selection (4 banks).
                let base = (usize::from(self.oki_bank[which] & 3) * 0x40000) % rom.len();
                for i in 0..0x40000usize {
                    win[i] = rom[(base + i) % rom.len()];
                }
            }
        }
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

    fn sample_analog(&mut self) -> u8 {
        let p1 = self.input.pads[0];
        match self.variant {
            ScudHammVariant::ScudHamm => {
                // Hammer hit accelerometer: BTN1/UP or trigger produces a clean hard hit pulse.
                let hit = if p1.has(ArcadePad::BTN1)
                    || p1.has(ArcadePad::UP)
                    || self.input.triggers[0][1] > 64
                {
                    0x80
                } else {
                    0
                };
                let delta = (hit - self.hammer_prev).clamp(0, 255);
                self.hammer_prev = hit;
                delta as u8
            }
            ScudHammVariant::ArmChmp2 => {
                let axis_x = self.input.axes[0][0];
                let pos = if axis_x.abs() > 1024 {
                    (0x80 + (i32::from(axis_x) * 127) / 32767).clamp(0, 255)
                } else if p1.has(ArcadePad::LEFT) {
                    (self.arm_pos - 8).max(0x10)
                } else if p1.has(ArcadePad::RIGHT) {
                    (self.arm_pos + 8).min(0xF0)
                } else {
                    0x80
                };
                self.arm_pos = pos;
                let delta = pos - self.arm_prev;
                self.arm_prev = pos;
                (!(i32::from(self.arm_motor_cmd) + delta) & 0xFF) as u8
            }
            _ => 0,
        }
    }

    fn read_scudhamm_in0(&self) -> u16 {
        let p1 = self.input.pads[0];
        // Low byte ACTIVE_LOW; high byte bits 8..10 (Gu/Choki/Pa) & 14 (Tilt) ACTIVE_HIGH.
        let mut v = 0xB8FFu16;
        if p1.has(ArcadePad::COIN) {
            v &= !0x0001;
        }
        if p1.has(ArcadePad::SERVICE) {
            v &= !0x0004;
        }
        if self.input.service_active || p1.has(ArcadePad::TEST) {
            v &= !0x0008;
        }
        if p1.has(ArcadePad::START) {
            v &= !0x0010;
        }
        if p1.has(ArcadePad::BTN4) {
            v &= !0x0020;
        }
        if p1.has(ArcadePad::BTN1) {
            v |= 0x0100;
        }
        if p1.has(ArcadePad::BTN2) {
            v |= 0x0200;
        }
        if p1.has(ArcadePad::BTN3) {
            v |= 0x0400;
        }
        v
    }

    fn read_scudhamm_dsw(&self) -> u16 {
        let mut d = 0xFFFFu16;
        if self.config.free_play {
            d &= !0x0700;
        }
        match self.config.difficulty {
            Difficulty::Easiest | Difficulty::Easy => d &= !0x0003,
            Difficulty::Hard => d = (d & !0x0003) | 0x0002,
            Difficulty::Hardest => d = (d & !0x0003) | 0x0001,
            Difficulty::Default | Difficulty::Normal => {}
        }
        d
    }

    fn read_armchmp2_in0(&self) -> u16 {
        let p1 = self.input.pads[0];
        let mut v = 0xFFFFu16;
        if self.arm_pos < 0x40 {
            v &= !0x0001;
        }
        if self.arm_pos > 0xC0 {
            v &= !0x0002;
        }
        if self.arm_pos > 0x60 && self.arm_pos < 0xA0 {
            v &= !0x0004;
        }
        if p1.has(ArcadePad::SERVICE) {
            v &= !0x0008;
        }
        if self.input.service_active || p1.has(ArcadePad::TEST) {
            v &= !0x0010;
        }
        if p1.has(ArcadePad::COIN) {
            v &= !0x0020;
        }
        if self.input.pads[1].has(ArcadePad::COIN) {
            v &= !0x0040;
        }
        if p1.has(ArcadePad::START) {
            v &= !0x0100;
        }
        if p1.has(ArcadePad::BTN1) {
            v &= !0x0200;
        }
        if p1.has(ArcadePad::BTN2) {
            v &= !0x0400;
        }
        if p1.has(ArcadePad::BTN3) {
            v &= !0x0800;
        }
        v
    }

    fn read_armchmp2_in2(&self) -> u16 {
        let mut d = 0xFF3Fu16; // World region default (0x0000 in bits 7..6)
        match self.config.region {
            Region::Japan => d |= 0x00C0,
            Region::Usa => d |= 0x0080,
            Region::Europe => d |= 0x0040,
            Region::World | Region::Auto => {}
        }
        match self.config.difficulty {
            Difficulty::Easiest | Difficulty::Easy => d &= !0x0003,
            Difficulty::Hard => d = (d & !0x0003) | 0x0002,
            Difficulty::Hardest => d = (d & !0x0003) | 0x0001,
            Difficulty::Default | Difficulty::Normal => {}
        }
        d
    }

    fn read_armchmp2_dsw(&self) -> u16 {
        let mut d = 0xFFFFu16;
        if self.config.free_play {
            d &= !0x0007;
        }
        d
    }

    fn captflag_motor_move(&mut self, side: usize, data: u16) {
        if (data & 0x0010) != 0 {
            let down = (data & 0x0020) != 0;
            let hi = (data >> 8) as u8;
            let mut inc: i32 = match hi {
                0xF5 => 2,
                0xF8 => 1,
                0xFE => -1,
                0x01 => -2,
                _ => {
                    if u16::from(hi) + 5 >= 0x100 {
                        -1
                    } else {
                        1
                    }
                }
            };
            if (data & 1) != 0 {
                inc = 1;
            }
            if down {
                inc = -inc;
            }
            let pos = i32::from(self.captflag_motor_pos[side]);
            self.captflag_motor_pos[side] = (pos + inc).clamp(0, 3) as u16;
        }
    }

    fn captflag_motor_pos_bits(&self) -> u16 {
        const POS_MAP: [u16; 4] = [1, 0, 2, 3];
        let left = POS_MAP[(self.captflag_motor_pos[1] & 3) as usize];
        let right = POS_MAP[(self.captflag_motor_pos[0] & 3) as usize];
        // Active-low custom port bits: bits 0..1 = left, bits 2..3 = right.
        (left & 3) | ((right & 3) << 2)
    }

    fn read_captflag_buttons(&self) -> u16 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        // Bit 14 = hopper output (ACTIVE_HIGH, 0 when idle).
        let mut v = 0xBFFFu16;
        if p1.has(ArcadePad::UP) || p1.has(ArcadePad::LEFT) {
            v &= !0x0001;
        }
        if p1.has(ArcadePad::DOWN) {
            v &= !0x0002;
        }
        if p1.has(ArcadePad::RIGHT) || p1.has(ArcadePad::BTN3) {
            v &= !0x0004;
        }
        if p1.has(ArcadePad::BTN4) {
            v &= !0x0008;
        }
        if p2.has(ArcadePad::COIN) {
            v &= !0x0100;
        }
        if p1.has(ArcadePad::BTN2) {
            v &= !0x0200;
        }
        if p1.has(ArcadePad::COIN) {
            v &= !0x0400;
        }
        if p1.has(ArcadePad::SERVICE) {
            v &= !0x0800;
        }
        if self.input.service_active || p1.has(ArcadePad::TEST) {
            v &= !0x1000;
        }
        if p1.has(ArcadePad::BTN1) || p1.has(ArcadePad::START) {
            v &= !0x2000;
        }
        v
    }

    fn read_captflag_sw1_2(&self) -> u16 {
        let mut d = 0xFFFFu16;
        if self.variant == ScudHammVariant::CaptFlag && self.config.free_play {
            d &= !0x0007;
        }
        d
    }

    fn read_captflag_sw01(&self) -> u16 {
        if self.variant == ScudHammVariant::VsCaptFl {
            let mut d = 0xFFFFu16;
            if self.config.free_play {
                d &= !0x0700;
            }
            match self.config.difficulty {
                Difficulty::Easiest | Difficulty::Easy => d &= !0x0003,
                Difficulty::Hard => d = (d & !0x0003) | 0x0002,
                Difficulty::Hardest => d = (d & !0x0003) | 0x0001,
                Difficulty::Default | Difficulty::Normal => {}
            }
            d
        } else {
            let mut d = 0xFF30u16 | self.captflag_motor_pos_bits();
            match self.config.difficulty {
                Difficulty::Easiest | Difficulty::Easy => d &= !0x0300,
                Difficulty::Hard => d = (d & !0x0300) | 0x0200,
                Difficulty::Hardest => d = (d & !0x0300) | 0x0100,
                Difficulty::Default | Difficulty::Normal => {}
            }
            d
        }
    }

    fn read_vscaptfl_buttons2(&self) -> u16 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut v = 0xFF30u16 | self.captflag_motor_pos_bits();
        if p2.has(ArcadePad::UP) || p2.has(ArcadePad::LEFT) {
            v &= !0x0100;
        }
        if p2.has(ArcadePad::DOWN) {
            v &= !0x0200;
        }
        if p2.has(ArcadePad::RIGHT) || p2.has(ArcadePad::BTN3) {
            v &= !0x0400;
        }
        if p2.has(ArcadePad::BTN4) {
            v &= !0x0800;
        }
        if p1.has(ArcadePad::START) {
            v &= !0x1000;
        }
        if p2.has(ArcadePad::START) {
            v &= !0x2000;
        }
        v
    }
}

struct ScudBus<'a> {
    st: &'a mut ScudHammState,
}

impl ScudBus<'_> {
    fn read_u16_aligned(&mut self, addr: u32) -> u16 {
        let a = addr & 0x00FF_FFFE;
        match a {
            0x000000..=0x07FFFE => read_be_u16(&self.st.main_rom, a as usize),
            0x082208 => 0xFFFF, // Watchdog
            0x0A0000..=0x0A7FFE => {
                let idx = ((a - 0x0A0000) >> 1) as usize;
                self.st.tmaps[0].scrollram.get(idx).copied().unwrap_or(0xFFFF)
            }
            0x0B0000..=0x0B7FFE => {
                let idx = ((a - 0x0B0000) >> 1) as usize;
                self.st.tmaps[1].scrollram.get(idx).copied().unwrap_or(0xFFFF)
            }
            0x0B8000..=0x0BFFFE => self.st.paletteram[((a - 0x0B8000) >> 1) as usize],
            0x0F0000..=0x0FFFFE => self.st.main_ram[((a - 0x0F0000) >> 1) as usize],
            0x100000..=0x10007E => match self.st.variant {
                ScudHammVariant::ScudHamm => match a {
                    0x100008 => self.st.read_scudhamm_in0(),
                    0x100014 => u16::from(self.st.oki[0].read_status()),
                    0x100018 => u16::from(self.st.oki[1].read_status()),
                    0x100040 => u16::from(self.st.adc_latch),
                    0x100044 => 0x0000,
                    0x100050 => self.st.motor_cmd,
                    0x10005C => self.st.read_scudhamm_dsw(),
                    _ => 0xFFFF,
                },
                ScudHammVariant::ArmChmp2 => match a {
                    0x100000 => self.st.read_armchmp2_in2(),
                    0x100004 => self.st.read_armchmp2_dsw(),
                    0x100008 => self.st.read_armchmp2_in0(),
                    0x10000C => u16::from(self.st.adc_latch),
                    0x100010 => 0x0011,
                    0x100014..=0x100016 => u16::from(self.st.oki[0].read_status()),
                    0x100018..=0x10001A => u16::from(self.st.oki[1].read_status()),
                    _ => 0xFFFF,
                },
                ScudHammVariant::CaptFlag | ScudHammVariant::VsCaptFl => match a {
                    0x100000 => self.st.read_captflag_sw1_2(),
                    0x100008 => self.st.read_captflag_buttons(),
                    0x100014 => u16::from(self.st.oki[0].read_status()),
                    0x100018 => u16::from(self.st.oki[1].read_status()),
                    0x100040 => self.st.read_captflag_sw01(),
                    0x100044 if self.st.variant == ScudHammVariant::VsCaptFl => {
                        self.st.read_vscaptfl_buttons2()
                    }
                    0x100060..=0x10007E => self.st.nvram[((a - 0x100060) >> 1) as usize],
                    _ => 0xFFFF,
                },
            },
            _ => 0xFFFF,
        }
    }

    fn write_u16_aligned(&mut self, addr: u32, val: u16, mask: u16) {
        let a = addr & 0x00FF_FFFE;
        match a {
            0x082000..=0x082004 => {
                self.st.tmaps[0].write_reg(((a - 0x082000) >> 1) as usize, val, mask);
            }
            0x082100..=0x082104 => {
                self.st.tmaps[1].write_reg(((a - 0x082100) >> 1) as usize, val, mask);
            }
            0x0A0000..=0x0A7FFE => {
                let idx = ((a - 0x0A0000) >> 1) as usize;
                if idx < self.st.tmaps[0].scrollram.len() {
                    combine_u16(&mut self.st.tmaps[0].scrollram[idx], val, mask);
                }
            }
            0x0B0000..=0x0B7FFE => {
                let idx = ((a - 0x0B0000) >> 1) as usize;
                if idx < self.st.tmaps[1].scrollram.len() {
                    combine_u16(&mut self.st.tmaps[1].scrollram[idx], val, mask);
                }
            }
            0x0B8000..=0x0BFFFE => {
                self.st.write_palette_word(((a - 0x0B8000) >> 1) as usize, val, mask);
            }
            0x0F0000..=0x0FFFFE => {
                combine_u16(&mut self.st.main_ram[((a - 0x0F0000) >> 1) as usize], val, mask);
            }
            0x100000..=0x10007E => match self.st.variant {
                ScudHammVariant::ScudHamm => match a {
                    0x100000 => {
                        if (mask & 0x00FF) != 0 {
                            self.st.oki_bank[0] = (val as u8) & 3;
                            self.st.oki_bank[1] = ((val >> 4) as u8) & 3;
                            self.st.refresh_oki_window(0);
                            self.st.refresh_oki_window(1);
                        }
                    }
                    0x100014 => {
                        if (mask & 0x00FF) != 0 {
                            self.st.oki[0].write(val as u8, &self.st.oki_window[0]);
                        }
                    }
                    0x100018 => {
                        if (mask & 0x00FF) != 0 {
                            self.st.oki[1].write(val as u8, &self.st.oki_window[1]);
                        }
                    }
                    0x100040 => {
                        if (mask & 0x00FF) != 0 {
                            self.st.adc_latch = self.st.sample_analog();
                        }
                    }
                    0x100050 => combine_u16(&mut self.st.motor_cmd, val, mask),
                    _ => {}
                },
                ScudHammVariant::ArmChmp2 => match a {
                    0x100000 => {
                        if (mask & 0x00FF) != 0 {
                            self.st.oki_bank[0] = (val as u8) & 3;
                            self.st.oki_bank[1] = ((val >> 4) as u8) & 3;
                            self.st.refresh_oki_window(0);
                            self.st.refresh_oki_window(1);
                        }
                    }
                    0x10000C => {
                        if (mask & 0x00FF) != 0 {
                            self.st.adc_latch = self.st.sample_analog();
                        }
                    }
                    0x100010 => combine_u16(&mut self.st.arm_motor_cmd, val, mask),
                    0x100014..=0x100016 if (mask & 0x00FF) != 0 => {
                        self.st.oki[0].write(val as u8, &self.st.oki_window[0]);
                    }
                    0x100018..=0x10001A if (mask & 0x00FF) != 0 => {
                        self.st.oki[1].write(val as u8, &self.st.oki_window[1]);
                    }
                    _ => {}
                },
                ScudHammVariant::CaptFlag | ScudHammVariant::VsCaptFl => match a {
                    0x100000 => {
                        if (mask & 0x00FF) != 0 {
                            self.st.oki_bank[0] = ((val as u8).wrapping_add(1)) & 7;
                            self.st.oki_bank[1] = (((val >> 4) as u8).wrapping_add(1)) & 7;
                            self.st.refresh_oki_window(0);
                            self.st.refresh_oki_window(1);
                        }
                    }
                    0x100008 => combine_u16(&mut self.st.captflag_leds, val, mask),
                    0x100014 => {
                        if (mask & 0x00FF) != 0 {
                            self.st.oki[0].write(val as u8, &self.st.oki_window[0]);
                        }
                    }
                    0x100018 => {
                        if (mask & 0x00FF) != 0 {
                            self.st.oki[1].write(val as u8, &self.st.oki_window[1]);
                        }
                    }
                    0x100044 if self.st.variant == ScudHammVariant::CaptFlag => {
                        combine_u16(&mut self.st.captflag_motor_cmd[1], val, mask);
                        let cmd = self.st.captflag_motor_cmd[1];
                        self.st.captflag_motor_move(1, cmd);
                    }
                    0x100048 if self.st.variant == ScudHammVariant::CaptFlag => {
                        combine_u16(&mut self.st.captflag_motor_cmd[0], val, mask);
                        let cmd = self.st.captflag_motor_cmd[0];
                        self.st.captflag_motor_move(0, cmd);
                    }
                    0x10004C if self.st.variant == ScudHammVariant::VsCaptFl => {
                        combine_u16(&mut self.st.captflag_motor_cmd[1], val, mask);
                        let cmd = self.st.captflag_motor_cmd[1];
                        self.st.captflag_motor_move(1, cmd);
                    }
                    0x100050 if self.st.variant == ScudHammVariant::VsCaptFl => {
                        combine_u16(&mut self.st.captflag_motor_cmd[0], val, mask);
                        let cmd = self.st.captflag_motor_cmd[0];
                        self.st.captflag_motor_move(0, cmd);
                    }
                    0x100060..=0x10007E => {
                        combine_u16(&mut self.st.nvram[((a - 0x100060) >> 1) as usize], val, mask);
                    }
                    _ => {}
                },
            },
            _ => {}
        }
    }
}

impl M68kBus for ScudBus<'_> {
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
        for lvl in (1..=7u8).rev() {
            if (self.st.irq_pending & (1 << lvl)) != 0 {
                return lvl;
            }
        }
        0
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level < 8 {
            self.st.irq_pending &= !(1 << level);
        }
        None
    }

    fn write_may_affect_ipl(&self, _addr: u32) -> bool {
        false
    }
}

/// Complete Jaleco Scud Hammer / Arm Champs II / Captain Flag board driver.
pub struct ScudHammDriver {
    desc: &'static RomSetDesc,
    cpu: M68kCpu,
    st: ScudHammState,
    scroll_rom: [Vec<u8>; 2],
    sprite_rom: Vec<u8>,
    spritegen: JalecoZoomSpr,
    frame_number: u64,
    audio_phase: f64,
    fb: Framebuffer,
    mixer: AudioMixer,
    oki_buf: [Vec<i16>; 2],
    nvram_bytes: Vec<u8>,
}

impl ScudHammDriver {
    /// Constructs a new Jaleco `scudhamm` family board driver.
    ///
    /// # Errors
    /// Returns an error if required ROM regions are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let variant = scudhamm_variant_for(rom_set.desc.shortname);
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let scroll0 = rom_set.require_region("scroll0")?.to_vec();
        let scroll1 = rom_set.require_region("scroll1")?.to_vec();
        let sprite_rom = untangle_sprites_16x16x4(rom_set.require_region("sprites")?);
        let oki1 = rom_set.require_region("oki1")?.to_vec();
        let oki2 = rom_set.require_region("oki2")?.to_vec();

        let oki0_dev = Oki6295::new(true);
        let oki1_dev = Oki6295::new(true);

        let st = ScudHammState {
            variant,
            main_rom,
            main_ram: vec![0; 0x8000],
            paletteram: vec![0; 0x4000],
            palette_rgba: vec![[0, 0, 0, 0xFF]; 0x4000],
            tmaps: [Ms1Tilemap::new(0x4000, 0x1E00 / 2, 4), Ms1Tilemap::new(0x4000, 0x4E00 / 2, 4)],
            oki: [oki0_dev, oki1_dev],
            oki_rom: [oki1, oki2],
            oki_window: [vec![0; 0x40000], vec![0; 0x40000]],
            oki_bank: [0, 0],
            adc_latch: 0,
            motor_cmd: 0,
            arm_motor_cmd: 0,
            arm_pos: 0x80,
            arm_prev: 0x80,
            hammer_prev: 0,
            captflag_leds: 0,
            captflag_motor_cmd: [0, 0],
            captflag_motor_pos: [0, 0],
            nvram: vec![0; 16],
            irq_pending: 0,
            input: FrameInput::default(),
            config: *config,
        };

        let w = rom_set.desc.screen.width as usize;
        let h = rom_set.desc.screen.height as usize;

        let mut drv = Self {
            desc: rom_set.desc,
            cpu: M68kCpu::new(),
            st,
            scroll_rom: [scroll0, scroll1],
            sprite_rom,
            spritegen: JalecoZoomSpr::new(0x3000 / 2, false),
            frame_number: 0,
            audio_phase: 0.0,
            fb: Framebuffer::new(w as u32, h as u32),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            oki_buf: [Vec::with_capacity(512), Vec::with_capacity(512)],
            nvram_bytes: vec![0; 32],
        };
        drv.reset();
        Ok(drv)
    }

    fn sync_nvram_bytes(&mut self) {
        for (i, &w) in self.st.nvram.iter().enumerate() {
            self.nvram_bytes[i * 2] = (w >> 8) as u8;
            self.nvram_bytes[i * 2 + 1] = w as u8;
        }
    }

    fn render_video(&mut self) {
        let w = self.fb.width() as usize;
        let h = self.fb.height() as usize;
        let vis_y0 = 16usize;
        let vis_y1 = vis_y0 + h;
        let rgba = self.fb.rgba_mut();
        let pal = &self.st.palette_rgba;
        for px in rgba.as_chunks_mut::<4>().0 {
            *px = pal[0];
        }
        self.st.tmaps[0].draw(&self.scroll_rom[0], pal, rgba, w, vis_y0, vis_y1);
        self.spritegen.draw(
            &self.st.main_ram[0x4000..0x4800],
            &self.sprite_rom,
            pal,
            rgba,
            w,
            vis_y0,
            vis_y1,
            0,
            15,
        );
        self.st.tmaps[1].draw(&self.scroll_rom[1], pal, rgba, w, vis_y0, vis_y1);
    }

    fn render_audio(&mut self) {
        let out_rate = f64::from(self.mixer.sample_rate());
        let exact = out_rate / self.desc.screen.refresh_hz + self.audio_phase;
        let out_frames = exact.floor() as usize;
        self.audio_phase = exact - out_frames as f64;
        self.mixer.begin_frame(out_frames);

        let oki_frames = ((OKI_SAMPLE_RATE / self.desc.screen.refresh_hz).round() as usize).max(1);
        for ch in 0..2 {
            self.oki_buf[ch].clear();
            let win = &self.st.oki_window[ch];
            for _ in 0..oki_frames {
                self.oki_buf[ch].push(self.st.oki[ch].step_sample(win));
            }
            self.mixer.mix_resampled_mono(&self.oki_buf[ch], route(0.50, MSM6295));
        }
        let _ = self.mixer.finish_frame(false);
    }
}

impl ArcadeDriver for ScudHammDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        match self.st.variant {
            ScudHammVariant::ScudHamm => {
                "Jaleco Scud Hammer | 12 MHz 68000 | 2x OKI6295 | 256x224 ROT270".into()
            }
            ScudHammVariant::ArmChmp2 => {
                "Jaleco Arm Champs II | 12 MHz 68000 | 2x OKI6295 | 256x224 ROT270".into()
            }
            ScudHammVariant::CaptFlag | ScudHammVariant::VsCaptFl => {
                "Jaleco Captain Flag | 12 MHz 68000 | 2x OKI6295 | 256x224 ROT270".into()
            }
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.st.input = *input;
        let speed_pct = u64::from(self.st.config.cpu_speed_percent.clamp(25, 400));
        let cycles_per_frame =
            ((M68K_CLOCK_HZ as f64 / self.desc.screen.refresh_hz).round() as u64) * speed_pct / 100;
        let cycles_per_line = (cycles_per_frame / u64::from(SCANLINES_PER_FRAME)).max(1);

        let even_frame = (self.frame_number & 1) == 0;
        for line in 0..SCANLINES_PER_FRAME {
            if even_frame {
                match self.st.variant {
                    ScudHammVariant::ScudHamm | ScudHammVariant::ArmChmp2 => {
                        if line == 16 {
                            self.st.irq_pending |= 1 << 2;
                            self.cpu.invalidate_irq_cache();
                        } else if line == 240 {
                            self.st.irq_pending |= 1 << 4;
                            self.cpu.invalidate_irq_cache();
                        }
                    }
                    ScudHammVariant::CaptFlag | ScudHammVariant::VsCaptFl => {
                        if line == 50 {
                            self.st.irq_pending |= 1 << 3;
                            self.cpu.invalidate_irq_cache();
                        } else if line == 240 {
                            self.st.irq_pending |= 1 << 2;
                            self.cpu.invalidate_irq_cache();
                        }
                    }
                }
            }
            let target = self.cpu.cycles().wrapping_add(cycles_per_line);
            let mut bus = ScudBus { st: &mut self.st };
            self.cpu.run(&mut bus, target);
        }

        self.frame_number = self.frame_number.wrapping_add(1);
        if render_video {
            self.render_video();
        }
        if render_audio {
            self.render_audio();
        }
        self.sync_nvram_bytes();
    }

    fn reset(&mut self) {
        self.st.reset_state();
        self.frame_number = 0;
        self.audio_phase = 0.0;
        self.mixer.reset();
        let mut bus = ScudBus { st: &mut self.st };
        self.cpu.reset(&mut bus);
        self.sync_nvram_bytes();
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
        60
    }

    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        state_u16_slice(&mut self.st.main_ram, io);
        state_u16_slice(&mut self.st.paletteram, io);
        for tm in &mut self.st.tmaps {
            tm.state(io);
        }
        self.st.oki[0].state(io);
        self.st.oki[1].state(io);
        io.bytes(&mut self.st.oki_bank);
        self.st.adc_latch.state(io);
        self.st.motor_cmd.state(io);
        self.st.arm_motor_cmd.state(io);
        self.st.arm_pos.state(io);
        self.st.arm_prev.state(io);
        self.st.hammer_prev.state(io);
        self.st.captflag_leds.state(io);
        state_u16_slice(&mut self.st.captflag_motor_cmd, io);
        state_u16_slice(&mut self.st.captflag_motor_pos, io);
        state_u16_slice(&mut self.st.nvram, io);
        self.st.irq_pending.state(io);
        self.frame_number.state(io);
        self.audio_phase.state(io);
        self.mixer.state(io);
        if io.loading() {
            self.st.rebuild_palette();
            self.st.refresh_oki_window(0);
            self.st.refresh_oki_window(1);
            self.sync_nvram_bytes();
        }
    }

    fn nvram(&self) -> Option<&[u8]> {
        matches!(self.st.variant, ScudHammVariant::CaptFlag | ScudHammVariant::VsCaptFl)
            .then_some(self.nvram_bytes.as_slice())
    }

    fn load_nvram(&mut self, data: &[u8]) {
        let count = (data.len() / 2).min(self.st.nvram.len());
        for i in 0..count {
            self.st.nvram[i] = u16::from_be_bytes([data[i * 2], data[i * 2 + 1]]);
        }
        self.sync_nvram_bytes();
    }

    fn system_ram_words(&self) -> Option<&[u16]> {
        Some(&self.st.main_ram)
    }
}

/// Constructs a Jaleco `scudhamm` family board driver instance.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(ScudHammDriver::new(rom_set, config)?))
}

#[inline]
fn read_be_u16(slice: &[u8], off: usize) -> u16 {
    if off + 1 < slice.len() { u16::from_be_bytes([slice[off], slice[off + 1]]) } else { 0xFFFF }
}

#[inline]
fn combine_u16(dst: &mut u16, val: u16, mask: u16) {
    *dst = (*dst & !mask) | (val & mask);
}
