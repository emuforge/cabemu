//! Nichibutsu Tube Panic / Roller Jammer arcade board driver.
//!
//! Hardware implementation derived from audited MAME `mame0289` sources:
//! - `nichibutsu/tubep.cpp`, `nichibutsu/tubep.h`, `nichibutsu/tubep_v.cpp` (`GPL-2.0+`, Jarek Burczynski)
//! - `emu/video/resnet.cpp` (`BSD-3-Clause`, Couriersud)
#![forbid(unsafe_code)]

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{MSM5205, SSG};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer, Palette};
use forge_m6800::Bus as M6800Bus;
use forge_msm5205::{BitWidth, Msm5205};
use forge_state::{StateIo, Stateful};
use forge_ym2149::Ym2149;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{
    DcBlocker, Ls259, Nsc8105Mcu, SoundLatch8, combine_weights, compute_resistor_weights, set_px,
};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

const MAIN_CLOCK_HZ: f64 = 16_000_000.0 / 4.0; // 4.0 MHz
const SLAVE_CLOCK_HZ: f64 = 16_000_000.0 / 4.0; // 4.0 MHz
const SOUND_CLOCK_HZ: f64 = 19_968_000.0 / 8.0; // 2.496 MHz
const MCU_ECLOCK_HZ: f64 = 6_000_000.0 / 4.0; // 1.5 MHz
const AY_CLOCK_HZ: f64 = 19_968_000.0 / 16.0; // 1.248 MHz
const MSM_CLOCK_HZ: f64 = 384_000.0;
const REFRESH_HZ: f64 = 19_968_000.0 / 4.0 / (320.0 * 264.0); // 59.090909... Hz

const TOTAL_SCANLINES: usize = 264;
const SCREEN_W: u32 = 256;
const SCREEN_H: u32 = 224;

struct TubepShared {
    is_rjammer: bool,
    is_tubepb: bool,
    main_rom: Vec<u8>,
    slave_rom: Vec<u8>,
    sound_rom: Vec<u8>,
    mcu_rom: Vec<u8>,
    bg_rom: Vec<u8>,
    sprite_rom: Vec<u8>,
    text_rom: Vec<u8>,
    prom2: [u8; 32],

    // RAMs
    main_ram: Vec<u8>,    // 2 KiB
    slave_ram: Vec<u8>,   // 2 KiB (rjammer)
    sound_ram: Vec<u8>,   // 2 KiB
    share1: Vec<u8>,      // 2 KiB (main <-> slave)
    share2: Vec<u8>,      // 2 KiB (slave <-> mcu)
    textram: Vec<u8>,     // 2 KiB
    bgram: Vec<u8>,       // 1 KiB (tubep) / 2 KiB (rjammer)
    sprite_cram: Vec<u8>, // 1 KiB
    spritemap: Vec<u8>,   // 256 * 256 * 2 double-buffered sprite bitmap

    // Latches & interrupts
    main_latch: Ls259,
    sound_latch: SoundLatch8,
    main_irq: bool,
    slave_irq: bool,
    sound_irq: bool,
    sound_nmi_pending: bool,
    mcu_irq_clear_req: bool,
    sprite_irq_countdown: i32,

    // Video registers
    rom_d_addr: u32,
    rom_ef_addr: u32,
    e16_add_b: u32,
    hinv: u32,
    vinv: u32,
    xsize: u32,
    ysize: u32,
    mark_1: u32,
    mark_2: u32,
    colorram_addr_hi: u32,
    ls273_g6: u32,
    ls273_j6: u32,
    rom_hi_addr_mid: u32,
    rom_hi_addr_msb: u32,
    disp: u8,
    bg_romsel: u8,
    color_a4: u8,
    ls175_b7: u8,
    ls175_e8: u8,
    ls377_data: u8,
    page: u32,

    // Sound chips
    ay: [Ym2149; 3],
    ay_addr: [u8; 3],
    msm: Msm5205,
    msm_data_byte: u8,
    msm_toggle: bool,
    msm_intensity: u8,

    // Inputs
    p1: u8,
    p2: u8,
    system: u8,
    dsw1: u8,
    dsw2: u8,
    dsw3: u8,
    free_play: bool,
}

impl TubepShared {
    fn reset(&mut self) {
        self.main_ram.fill(0);
        self.slave_ram.fill(0);
        self.sound_ram.fill(0);
        self.share1.fill(0);
        self.share2.fill(0);
        self.textram.fill(0);
        self.bgram.fill(0);
        self.sprite_cram.fill(0);
        self.spritemap.fill(0);

        self.main_latch.reset();
        self.sound_latch.reset();
        self.main_irq = false;
        self.slave_irq = false;
        self.sound_irq = false;
        self.sound_nmi_pending = false;
        self.mcu_irq_clear_req = false;
        self.sprite_irq_countdown = 0;

        self.rom_d_addr = 0;
        self.rom_ef_addr = 0;
        self.e16_add_b = 0;
        self.hinv = 0;
        self.vinv = 0;
        self.xsize = 0;
        self.ysize = 0;
        self.mark_1 = 0;
        self.mark_2 = 0;
        self.colorram_addr_hi = 0;
        self.ls273_g6 = 0;
        self.ls273_j6 = 0;
        self.rom_hi_addr_mid = 0;
        self.rom_hi_addr_msb = 0;
        self.disp = 0;
        self.bg_romsel = 0;
        self.color_a4 = 0;
        self.ls175_b7 = 0xFF;
        self.ls175_e8 = 0x0F;
        self.ls377_data = 0;
        self.page = 0;

        self.ay = [Ym2149::ay38910(), Ym2149::ay38910(), Ym2149::ay38910()];
        self.ay_addr = [0; 3];
        self.msm = Msm5205::new();
        self.msm.set_bit_width(BitWidth::Bit4);
        self.msm.set_reset(true);
        self.msm.set_s1_s2(false, false);
        self.msm_data_byte = 0;
        self.msm_toggle = false;
        self.msm_intensity = 0x0F;
    }

    fn vblank_end(&mut self) {
        self.disp ^= 1;
        let off = usize::from(self.disp) * 256 * 256;
        self.spritemap[off..off + 256 * 256].fill(0x0F);
    }

    fn draw_sprite(&mut self) {
        let rom_cxx = &self.sprite_rom[0..0x10000];
        let rom_d10 = &self.sprite_rom[0x10000..0x12000];
        let rom_ef13 = &self.sprite_rom[0x12000..0x14000];
        let rom_hi2 = &self.sprite_rom[0x14000..0x18000];
        let map_base = usize::from(self.disp) * 256 * 256;

        let mut ydot = 0u32;
        while (ydot ^ self.ysize) != 0 {
            let ls273_e12 = u32::from(rom_d10[(self.rom_d_addr | ydot) as usize] & 0x7F);
            let rom_ef_addr_now = (self.rom_ef_addr | ls273_e12) as usize;
            let e16_add_a = u32::from(rom_ef13[rom_ef_addr_now])
                | (u32::from(rom_ef13[0x1000 + rom_ef_addr_now] & 0x0F) << 8);
            let f16_add_b = e16_add_a.wrapping_add(self.e16_add_b);

            let rom_hi_addr_y =
                (ydot | self.rom_hi_addr_mid | ((self.rom_hi_addr_msb + 0x800) & 0x1800)) as usize;
            let ls273_g4 = u32::from(rom_hi2[rom_hi_addr_y]);
            let ls273_j4 = u32::from(rom_hi2[0x2000 + rom_hi_addr_y]);
            let ls86_gh5 = ls273_g4 ^ self.vinv;
            let ls86_ij5 = ls273_j4 ^ self.vinv;

            let ls157_gh7 = self.ls273_g6 | self.mark_2;
            let ls157_ij7 = self.ls273_j6 | self.mark_1;
            let ls273_g9 = (self.vinv & 1) + ls86_gh5 + ((ls86_gh5 & 0x80) << 1) + ls157_gh7;
            let ls273_j9 = (self.vinv & 1) + ls86_ij5 + ((ls86_ij5 & 0x80) << 1) + ls157_ij7;

            let mut xdot = 0u32;
            while (xdot ^ self.xsize) != 0 {
                let rom_d10_out = u32::from(rom_d10[(self.rom_d_addr | xdot) as usize]);
                let f16_add_a = (rom_d10_out & 0x7E) >> 1;
                let rom_cxx_addr = (f16_add_a.wrapping_add(f16_add_b) & 0xFFFF) as usize;
                let rom_cxx_out = rom_cxx[rom_cxx_addr];

                let colorram_addr_lo = if (rom_d10_out & 1) != 0 {
                    (rom_cxx_out >> 4) & 0x0F
                } else {
                    rom_cxx_out & 0x0F
                };
                let sp_data = self.sprite_cram
                    [(self.colorram_addr_hi | u32::from(colorram_addr_lo)) as usize]
                    & 0x0F;

                let rom_hi_addr_x = (xdot | self.rom_hi_addr_mid | self.rom_hi_addr_msb) as usize;
                let g4 = u32::from(rom_hi2[rom_hi_addr_x]);
                let j4 = u32::from(rom_hi2[0x2000 + rom_hi_addr_x]);
                let gh5 = g4 ^ self.hinv;
                let ij5 = j4 ^ self.hinv;
                let gh8 = (self.hinv & 1) + gh5 + ((gh5 & 0x80) << 1) + ls273_g9;
                let ij8 = (self.hinv & 1) + ij5 + ((ij5 & 0x80) << 1) + ls273_j9;

                if ((gh8 & 0x100) | (ij8 & 0x100)) == 0 {
                    let dst_idx = map_base + (gh8 & 0xFF) as usize + ((ij8 & 0xFF) as usize) * 256;
                    if self.spritemap[dst_idx] == 0x0F {
                        self.spritemap[dst_idx] = sp_data;
                    }
                }
                xdot = xdot.wrapping_add(1);
                if xdot >= 128 {
                    break;
                }
            }

            ydot = ydot.wrapping_add(1);
            if ydot >= 128 {
                break;
            }
        }
    }

    fn sprite_control_w(&mut self, offset: u16, data: u8) {
        let d = u32::from(data);
        match offset {
            0 => {
                self.rom_ef_addr = (0x010 | (d & 0x0F)) << 7;
                self.hinv = if (data & 0x10) != 0 { 0xFF } else { 0x00 };
                self.vinv = if (data & 0x20) != 0 { 0xFF } else { 0x00 };
            }
            1 => {
                self.xsize = d & 0x7F;
                self.mark_2 = (d & 0x80) << 1;
            }
            2 => {
                self.ysize = d & 0x7F;
                self.mark_1 = (d & 0x80) << 1;
            }
            3 => self.ls273_g6 = d,
            4 => self.ls273_j6 = d,
            5 => {
                self.rom_hi_addr_mid = (d & 0x0F) << 7;
                self.rom_hi_addr_msb = (d & 0x30) << 7;
            }
            6 => self.rom_d_addr = (d & 0x3F) << 7,
            7 => self.e16_add_b = (self.e16_add_b & 0xFF00) | d,
            8 => self.e16_add_b = (self.e16_add_b & 0x00FF) | (d << 8),
            9 => {
                self.colorram_addr_hi = (d & 0x3F) << 4;
                self.mcu_irq_clear_req = true;
                // /SINT reasserts after (XSize+1)*(YSize+1) cycles at 19.968MHz/8 = 2.496MHz.
                let rh0_cycles = (self.xsize + 1) * (self.ysize + 1);
                let e_cycles = ((u64::from(rh0_cycles) * 1_500_000) / 2_496_000).max(1) as i32;
                self.sprite_irq_countdown = e_cycles;
                self.draw_sprite();
            }
            _ => {}
        }
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];

        if self.is_rjammer {
            let mut p1b = 0xFFu8;
            if p1.has(ArcadePad::BTN2) {
                p1b &= !0x01;
            }
            if p1.has(ArcadePad::BTN1) {
                p1b &= !0x02;
            }
            if p1.has(ArcadePad::UP) {
                p1b &= !0x04;
            }
            if p1.has(ArcadePad::DOWN) {
                p1b &= !0x08;
            }
            if p1.has(ArcadePad::LEFT) {
                p1b &= !0x10;
            }
            if p1.has(ArcadePad::RIGHT) {
                p1b &= !0x20;
            }
            if p1.has(ArcadePad::START) {
                p1b &= !0x40;
            }
            if p1.has(ArcadePad::BTN3) {
                p1b &= !0x80;
            }
            self.p1 = p1b;

            let mut p2b = 0xFFu8;
            if p2.has(ArcadePad::BTN2) {
                p2b &= !0x01;
            }
            if p2.has(ArcadePad::BTN1) {
                p2b &= !0x02;
            }
            if p2.has(ArcadePad::UP) {
                p2b &= !0x04;
            }
            if p2.has(ArcadePad::DOWN) {
                p2b &= !0x08;
            }
            if p2.has(ArcadePad::LEFT) {
                p2b &= !0x10;
            }
            if p2.has(ArcadePad::RIGHT) {
                p2b &= !0x20;
            }
            if p2.has(ArcadePad::START) {
                p2b &= !0x40;
            }
            if p2.has(ArcadePad::BTN3) {
                p2b &= !0x80;
            }
            self.p2 = p2b;

            let mut sys = 0xFFu8;
            if p1.has(ArcadePad::COIN) {
                sys &= !0x01;
            }
            if p2.has(ArcadePad::COIN) {
                sys &= !0x02;
            }
            if p1.has(ArcadePad::SERVICE) {
                sys &= !0x04;
            }
            if input.service_active || p1.has(ArcadePad::TEST) {
                sys &= !0x08;
            }
            self.system = sys;

            // DSW1: Upright (0x00), Unused (0x02), Coin B 1C_3C (0x0C), Coin A 1C_1C (0x30) / Free Play (0x00), unused 0xC0.
            let coin_a = if self.free_play { 0x00 } else { 0x30 };
            self.dsw1 = 0x02 | 0x0C | coin_a | 0xC0;
            // DSW2: Demo Sounds On (0x00), Bonus Time 100 (0x02), Clear Men 20 (0x0C), Easy (0x10), Time 40 (0x20), unused 0xC0.
            self.dsw2 = 0x02 | 0x0C | 0x10 | 0x20 | 0xC0;
            self.dsw3 = 0xFF;
        } else {
            let mut p1b = 0xFFu8;
            if p1.has(ArcadePad::UP) {
                p1b &= !0x01;
            }
            if p1.has(ArcadePad::DOWN) {
                p1b &= !0x02;
            }
            if p1.has(ArcadePad::LEFT) {
                p1b &= !0x04;
            }
            if p1.has(ArcadePad::RIGHT) {
                p1b &= !0x08;
            }
            if p1.has(ArcadePad::BTN1) {
                p1b &= !0x10;
            }
            self.p1 = p1b;

            let mut p2b = 0xFFu8;
            if p2.has(ArcadePad::UP) {
                p2b &= !0x01;
            }
            if p2.has(ArcadePad::DOWN) {
                p2b &= !0x02;
            }
            if p2.has(ArcadePad::LEFT) {
                p2b &= !0x04;
            }
            if p2.has(ArcadePad::RIGHT) {
                p2b &= !0x08;
            }
            if p2.has(ArcadePad::BTN1) {
                p2b &= !0x10;
            }
            self.p2 = p2b;

            let mut sys = 0xFFu8;
            if p1.has(ArcadePad::COIN) {
                sys &= !0x01;
            }
            if p2.has(ArcadePad::COIN) {
                sys &= !0x02;
            }
            if p1.has(ArcadePad::START) {
                sys &= !0x04;
            }
            if p2.has(ArcadePad::START) {
                sys &= !0x08;
            }
            if p1.has(ArcadePad::SERVICE) {
                sys &= !0x20;
            }
            self.system = sys;

            // DSW1: 1C_1C Coin A (0x07), 1C_1C Coin B (0x38), unused 0xC0.
            self.dsw1 = 0xFF;
            // DSW2: 3 lives (0x02), Bonus 40000 (0x0C), Upright (0x00; tubepb unused 0x10), Service Off (0x20), unused 0xC0.
            let mut dsw2 = 0x02 | 0x0C | (if self.is_tubepb { 0x10 } else { 0x00 }) | 0x20 | 0xC0;
            if input.service_active || p1.has(ArcadePad::TEST) {
                dsw2 &= !0x20;
            }
            self.dsw2 = dsw2;
            // DSW3: Demo Sounds On (0x00), Unknowns Off (0x1E), bit 5 = soundlatch pending (active low), unused 0xC0.
            self.dsw3 = 0xDE;
        }
    }
}

struct TubepMainBus<'a>(&'a mut TubepShared);

impl Z80Bus for TubepMainBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        let s = &*self.0;
        if s.is_rjammer {
            match addr {
                0x0000..=0x9FFF => s.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
                0xA000..=0xA7FF => s.main_ram[usize::from(addr - 0xA000)],
                0xE000..=0xE7FF => s.share1[usize::from(addr - 0xE000)],
                _ => 0xFF,
            }
        } else {
            match addr {
                0x0000..=0x7FFF => s.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
                0xA000..=0xA7FF => s.main_ram[usize::from(addr - 0xA000)],
                _ => 0xFF,
            }
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        let s = &mut *self.0;
        match addr {
            0xA000..=0xA7FF => s.main_ram[usize::from(addr - 0xA000)] = val,
            0xC000..=0xC7FF => s.textram[usize::from(addr - 0xC000)] = val,
            0xE000..=0xE7FF => s.share1[usize::from(addr - 0xE000)] = val,
            0xE800..=0xEBFF if !s.is_rjammer => s.bgram[usize::from(addr - 0xE800)] = val,
            _ => {}
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        let s = &*self.0;
        if s.is_rjammer {
            match port as u8 {
                0x00 | 0x80 => s.dsw2,
                0x90 => s.dsw1,
                0xA0 => s.system,
                0xB0 => s.p1,
                0xC0 => s.p2,
                _ => 0xFF,
            }
        } else {
            match port as u8 {
                0x80 => s.dsw1,
                0x90 => s.dsw2,
                0xA0 => {
                    // Bit 5 is active-low soundlatch pending flag.
                    if s.sound_latch.pending { s.dsw3 & !0x20 } else { s.dsw3 | 0x20 }
                }
                0xB0 => s.system,
                0xC0 => s.p2,
                0xD0 => s.p1,
                _ => 0xFF,
            }
        }
    }

    fn output(&mut self, port: u16, val: u8, _at: u64) -> u32 {
        let s = &mut *self.0;
        if s.is_rjammer {
            match port as u8 {
                0xD0..=0xD7 => {
                    s.main_latch.write_bit((port as u8) - 0xD0, (val & 1) != 0);
                }
                0xE0 => s.main_irq = false,
                0xF0 => {
                    s.sound_latch.write(val);
                    s.sound_nmi_pending = true;
                }
                _ => {}
            }
        } else {
            match port as u8 {
                0x80 => s.main_irq = false,
                0xB0..=0xB7 => {
                    let bit = (port as u8) - 0xB0;
                    let on = (val & 1) != 0;
                    s.main_latch.write_bit(bit, on);
                    match bit {
                        6 => s.bg_romsel = u8::from(on),
                        7 => s.color_a4 = u8::from(on) << 4,
                        _ => {}
                    }
                }
                0xD0 => s.sound_latch.write(val),
                _ => {}
            }
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.0.main_irq
    }
}

struct TubepSlaveBus<'a>(&'a mut TubepShared);

impl Z80Bus for TubepSlaveBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        let s = &*self.0;
        match addr {
            0x0000..=0x7FFF => s.slave_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0xA000..=0xA7FF if s.is_rjammer => s.slave_ram[usize::from(addr - 0xA000)],
            0xE000..=0xE7FF => s.share1[usize::from(addr - 0xE000)],
            0xE800..=0xEFFF if s.is_rjammer => s.bgram[usize::from(addr - 0xE800)],
            0xF800..=0xFFFF => s.share2[usize::from(addr - 0xF800)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        let s = &mut *self.0;
        match addr {
            0xA000 if !s.is_rjammer => s.ls175_b7 = ((val & 0x0F) ^ 0x0F) | 0xF0,
            0xC000 if !s.is_rjammer => s.ls175_e8 = (val & 0x0F) ^ 0x0F,
            0xA000..=0xA7FF if s.is_rjammer => s.slave_ram[usize::from(addr - 0xA000)] = val,
            0xE000..=0xE7FF => s.share1[usize::from(addr - 0xE000)] = val,
            0xE800..=0xEBFF if !s.is_rjammer => s.bgram[usize::from(addr - 0xE800)] = val,
            0xE800..=0xEFFF if s.is_rjammer => s.bgram[usize::from(addr - 0xE800)] = val,
            0xF000..=0xF3FF if !s.is_rjammer => s.sprite_cram[usize::from(addr - 0xF000)] = val,
            0xF800..=0xFFFF => s.share2[usize::from(addr - 0xF800)] = val,
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, port: u16, val: u8, _at: u64) -> u32 {
        let s = &mut *self.0;
        if s.is_rjammer {
            match port as u8 {
                0xB0 => s.page = u32::from(val & 1) * 0x200,
                0xD0 => s.ls377_data = val,
                _ => {}
            }
        } else if (port as u8) == 0x7F {
            s.slave_irq = false;
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.0.slave_irq
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        if self.0.is_rjammer {
            // Roller Jammer uses HOLD_LINE for slave IRQ.
            self.0.slave_irq = false;
        }
        0xFF
    }
}

struct TubepSoundBus<'a>(&'a mut TubepShared);

impl Z80Bus for TubepSoundBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        let s = &mut *self.0;
        if s.is_rjammer {
            match addr {
                0x0000..=0x7FFF => s.sound_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
                0xE000..=0xE7FF => s.sound_ram[usize::from(addr - 0xE000)],
                _ => 0xFF,
            }
        } else {
            match addr {
                0x0000..=0x3FFF => s.sound_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
                0xD000 => {
                    s.sound_irq = false;
                    0
                }
                0xE000..=0xE7FF => s.sound_ram[usize::from(addr - 0xE000)],
                _ => 0xFF,
            }
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        if (0xE000..=0xE7FF).contains(&addr) {
            self.0.sound_ram[usize::from(addr - 0xE000)] = val;
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        let s = &*self.0;
        if s.is_rjammer {
            match port as u8 {
                0x00 => s.sound_latch.read(),
                _ => 0xFF,
            }
        } else {
            match port as u8 {
                0x06 => (u8::from(s.sound_latch.pending) << 7) | (s.sound_latch.read() & 0x7F),
                _ => 0xFF,
            }
        }
    }

    fn output(&mut self, port: u16, val: u8, _at: u64) -> u32 {
        let s = &mut *self.0;
        if s.is_rjammer {
            match port as u8 {
                0x10 => s.msm.set_reset((val & 1) == 0),
                0x18 => s.msm.set_s1_s2((val & 1) != 0, false),
                0x80 => {
                    s.msm_data_byte = val;
                    let nib = if s.msm_toggle { (val >> 4) & 0x0F } else { val & 0x0F };
                    s.msm.write_data(nib);
                }
                0x90 => s.ay_addr[0] = val & 0x0F,
                0x91 => s.ay[0].write(s.ay_addr[0], val),
                0x92 => s.ay_addr[1] = val & 0x0F,
                0x93 => s.ay[1].write(s.ay_addr[1], val),
                0x94 => s.ay_addr[2] = val & 0x0F,
                0x95 => s.ay[2].write(s.ay_addr[2], val),
                0x96 => s.msm_intensity = val & 0x0F,
                _ => {}
            }
        } else {
            match port as u8 {
                0x00 => s.ay_addr[0] = val & 0x0F,
                0x01 => s.ay[0].write(s.ay_addr[0], val),
                0x02 => s.ay_addr[1] = val & 0x0F,
                0x03 => s.ay[1].write(s.ay_addr[1], val),
                0x04 => s.ay_addr[2] = val & 0x0F,
                0x05 => s.ay[2].write(s.ay_addr[2], val),
                0x07 => s.sound_latch.acknowledge(),
                _ => {}
            }
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.0.sound_irq
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        if self.0.is_rjammer {
            self.0.sound_irq = false;
        }
        0xFF
    }
}

struct TubepMcuBus<'a>(&'a mut TubepShared);

impl M6800Bus for TubepMcuBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        let s = &*self.0;
        match addr {
            0x0000..=0x03FF => s.sprite_cram[usize::from(addr)],
            0x0800..=0x0FFF => s.share2[usize::from(addr - 0x0800)],
            0xC000..=0xFFFF => s.mcu_rom[usize::from(addr)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        let s = &mut *self.0;
        match addr {
            0x0000..=0x03FF => s.sprite_cram[usize::from(addr)] = val,
            0x0800..=0x0FFF => s.share2[usize::from(addr - 0x0800)] = val,
            0x2000..=0x2009 => s.sprite_control_w(addr - 0x2000, val),
            _ => {}
        }
    }
}

fn build_tubep_palette(proms: &[u8]) -> (Palette, [u8; 32]) {
    let mut palette = Palette::new(32 + 256 * 64);

    // First 32 entries: text palette via resistor weights.
    let txt_nets =
        compute_resistor_weights(0.0, 255.0, &[(&[1000, 470, 220], 470, 0), (&[470, 220], 470, 0)]);
    let w_rg = &txt_nets[0];
    let w_b = &txt_nets[1];
    for i in 0..32usize {
        let p = proms.get(i).copied().unwrap_or(0);
        let r = combine_weights(w_rg, &[p & 1, (p >> 1) & 1, (p >> 2) & 1]);
        let g = combine_weights(w_rg, &[(p >> 3) & 1, (p >> 4) & 1, (p >> 5) & 1]);
        let b = combine_weights(w_b, &[(p >> 6) & 1, (p >> 7) & 1]);
        palette.set_rgb(i, r, g, b);
    }

    let mut prom2 = [0u8; 32];
    for (i, slot) in prom2.iter_mut().enumerate() {
        *slot = proms.get(32 + i).copied().unwrap_or(0);
    }

    // Background/sprite shaded palette: 8x 74LS368 resistor ladder.
    const RES0: [i32; 6] = [33000, 15000, 8200, 4700, 2200, 1000];
    const RES1: [i32; 6] = [15000, 8200, 4700, 2200, 1000, 470];
    const RES2: [i32; 6] = [8200, 4700, 2200, 1000, 470, 220];

    let mut active_r = [0i32; 18];
    let mut active_g = [0i32; 18];
    let mut active_b = [0i32; 12];
    active_r[..6].copy_from_slice(&RES0);
    active_r[6..12].copy_from_slice(&RES1);
    active_r[12..18].copy_from_slice(&RES2);
    active_g[..6].copy_from_slice(&RES0);
    active_g[6..12].copy_from_slice(&RES1);
    active_g[12..18].copy_from_slice(&RES2);
    active_b[..6].copy_from_slice(&RES1);
    active_b[6..12].copy_from_slice(&RES2);

    let bg_nets = compute_resistor_weights(
        0.0,
        255.0,
        &[(&active_r, 470, 0), (&active_g, 470, 0), (&active_b, 470, 0)],
    );
    let wr = &bg_nets[0];
    let wg = &bg_nets[1];
    let wb = &bg_nets[2];

    for i in 0..256usize {
        for sh in 0..64usize {
            let shade = sh ^ 0x3F;
            let mut r_sum = 0.0_f64;
            let mut g_sum = 0.0_f64;
            let mut b_sum = 0.0_f64;
            for c in 0..6 {
                if ((shade >> c) & 1) != 0 {
                    if (i & 0x01) == 0 {
                        r_sum += wr[c];
                    }
                    if (i & 0x02) == 0 {
                        r_sum += wr[6 + c];
                    }
                    if (i & 0x04) == 0 {
                        r_sum += wr[12 + c];
                    }
                    if (i & 0x08) == 0 {
                        g_sum += wg[c];
                    }
                    if (i & 0x10) == 0 {
                        g_sum += wg[6 + c];
                    }
                    if (i & 0x20) == 0 {
                        g_sum += wg[12 + c];
                    }
                    if (i & 0x40) == 0 {
                        b_sum += wb[c];
                    }
                    if (i & 0x80) == 0 {
                        b_sum += wb[6 + c];
                    }
                }
            }
            let r = (r_sum + 0.5).clamp(0.0, 255.0) as u8;
            let g = (g_sum + 0.5).clamp(0.0, 255.0) as u8;
            let b = (b_sum + 0.5).clamp(0.0, 255.0) as u8;
            palette.set_rgb(32 + i * 64 + sh, r, g, b);
        }
    }

    (palette, prom2)
}

fn build_rjammer_palette(proms: &[u8]) -> Palette {
    let mut palette = Palette::new(64);
    let nets =
        compute_resistor_weights(0.0, 255.0, &[(&[1000, 470, 220], 470, 0), (&[470, 220], 470, 0)]);
    let w_rg = &nets[0];
    let w_b = &nets[1];
    for i in 0..64usize {
        let p = proms.get(i).copied().unwrap_or(0);
        let r = combine_weights(w_rg, &[p & 1, (p >> 1) & 1, (p >> 2) & 1]);
        let g = combine_weights(w_rg, &[(p >> 3) & 1, (p >> 4) & 1, (p >> 5) & 1]);
        let b = combine_weights(w_b, &[(p >> 6) & 1, (p >> 7) & 1]);
        palette.set_rgb(i, r, g, b);
    }
    palette
}

/// Tube Panic / Roller Jammer arcade board driver.
pub struct TubepBoard {
    desc: &'static RomSetDesc,
    main_cpu: Z80Cpu,
    slave_cpu: Z80Cpu,
    sound_cpu: Z80Cpu,
    mcu: Nsc8105Mcu,
    shared: TubepShared,
    palette: Palette,
    fb: Framebuffer,
    mixer: AudioMixer,
    audio_buf: Vec<i16>,
    sample_frac: f64,
    main_frac: f64,
    slave_frac: f64,
    sound_frac: f64,
    mcu_frac: f64,
    ay_frac: f64,
    msm_frac: f64,
    dc_blocker: DcBlocker,
    cpu_speed_percent: u32,
}

impl TubepBoard {
    /// Constructs a new [`TubepBoard`] from a validated ROM set.
    ///
    /// # Errors
    /// Returns an error if required ROM regions are missing.
    pub fn create(
        rom_set: &LoadedRomSet,
        config: &DriverConfig,
    ) -> Result<Box<dyn ArcadeDriver>, String> {
        let is_rjammer = rom_set.desc.shortname == "rjammer";
        let is_tubepb = rom_set.desc.shortname == "tubepb";

        let mut main_rom = rom_set.require_region("maincpu")?.to_vec();
        if is_rjammer && main_rom.len() >= 0xA000 {
            // Re-order `tp-p.4`: first 0x2000 -> 0x8000, second 0x2000 -> 0x6000.
            let (lo, hi) = main_rom[0x6000..0xA000].split_at_mut(0x2000);
            lo.swap_with_slice(hi);
        }

        let slave_rom = rom_set.require_region("slave")?.to_vec();
        let sound_rom = rom_set.require_region("soundcpu")?.to_vec();
        let mcu_rom = rom_set.require_region("mcu")?.to_vec();
        let bg_rom = rom_set.require_region("background")?.to_vec();

        let mut sprite_rom = rom_set.require_region("sprites")?.to_vec();
        if sprite_rom.len() >= 0x12000 {
            // ROM_RELOAD(0x11000, 0x1000) of 0x10000..0x11000.
            sprite_rom.copy_within(0x10000..0x11000, 0x11000);
        }

        let text_rom = rom_set.require_region("text")?.to_vec();
        let proms = rom_set.require_region("proms")?;

        let (palette, prom2) = if is_rjammer {
            (build_rjammer_palette(proms), [0u8; 32])
        } else {
            build_tubep_palette(proms)
        };

        let shared = TubepShared {
            is_rjammer,
            is_tubepb,
            main_rom,
            slave_rom,
            sound_rom,
            mcu_rom,
            bg_rom,
            sprite_rom,
            text_rom,
            prom2,
            main_ram: vec![0u8; 0x0800],
            slave_ram: vec![0u8; 0x0800],
            sound_ram: vec![0u8; 0x0800],
            share1: vec![0u8; 0x0800],
            share2: vec![0u8; 0x0800],
            textram: vec![0u8; 0x0800],
            bgram: vec![0u8; if is_rjammer { 0x0800 } else { 0x0400 }],
            sprite_cram: vec![0u8; 0x0400],
            spritemap: vec![0u8; 256 * 256 * 2],
            main_latch: Ls259::default(),
            sound_latch: SoundLatch8::default(),
            main_irq: false,
            slave_irq: false,
            sound_irq: false,
            sound_nmi_pending: false,
            mcu_irq_clear_req: false,
            sprite_irq_countdown: 0,
            rom_d_addr: 0,
            rom_ef_addr: 0,
            e16_add_b: 0,
            hinv: 0,
            vinv: 0,
            xsize: 0,
            ysize: 0,
            mark_1: 0,
            mark_2: 0,
            colorram_addr_hi: 0,
            ls273_g6: 0,
            ls273_j6: 0,
            rom_hi_addr_mid: 0,
            rom_hi_addr_msb: 0,
            disp: 0,
            bg_romsel: 0,
            color_a4: 0,
            ls175_b7: 0xFF,
            ls175_e8: 0x0F,
            ls377_data: 0,
            page: 0,
            ay: [Ym2149::ay38910(), Ym2149::ay38910(), Ym2149::ay38910()],
            ay_addr: [0; 3],
            msm: Msm5205::new(),
            msm_data_byte: 0,
            msm_toggle: false,
            msm_intensity: 0x0F,
            p1: 0xFF,
            p2: 0xFF,
            system: 0xFF,
            dsw1: 0xFF,
            dsw2: 0xFF,
            dsw3: 0xFF,
            free_play: config.free_play,
        };

        let mut board = Self {
            desc: rom_set.desc,
            main_cpu: crate::z80::power_on(),
            slave_cpu: crate::z80::power_on(),
            sound_cpu: crate::z80::power_on(),
            mcu: Nsc8105Mcu::new(!is_tubepb, false),
            shared,
            palette,
            fb: Framebuffer::new(SCREEN_W, SCREEN_H),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_buf: Vec::with_capacity(1024),
            sample_frac: 0.0,
            main_frac: 0.0,
            slave_frac: 0.0,
            sound_frac: 0.0,
            mcu_frac: 0.0,
            ay_frac: 0.0,
            msm_frac: 0.0,
            dc_blocker: DcBlocker::default(),
            cpu_speed_percent: config.cpu_speed_percent.clamp(25, 400),
        };
        board.reset();
        Ok(Box::new(board))
    }

    fn render_scanline_tubep(&mut self, v: usize) {
        let vis_y = (v - 16) as u32;
        let disp_read = usize::from(self.shared.disp ^ 1) * 256 * 256;
        let rom_b_base = usize::from(self.shared.bg_romsel) * 0x2000;
        let mut sp_data0 = 0u8;
        let mut sp_data1 = 0u8;
        let mut prev_text_or_sprite = true;

        for h in 0..256usize {
            let mut draw_text_or_sprite = false;
            let sp_data2 = sp_data1;
            sp_data1 = sp_data0;
            sp_data0 = self.shared.spritemap[disp_read + v * 256 + h];

            let text_offs = ((v >> 3) << 6) | ((h >> 3) << 1);
            let text_code = usize::from(self.shared.textram[text_offs]);
            let text_gfx = self.shared.text_rom[(text_code << 3) | (v & 7)];

            let pen = if (text_gfx & (0x80 >> (h & 7))) != 0 {
                draw_text_or_sprite = true;
                usize::from((self.shared.textram[text_offs + 1] & 0x0F) | self.shared.color_a4)
            } else {
                let h_flip = if (h & 0x80) != 0 { 0x00 } else { 0x3F };
                let v_flip = if (v & 0x80) != 0 { 0x00 } else { 0x7F };
                let rom_b_addr = (((h >> 1) & 0x3F) ^ h_flip) | (((v & 0x7F) ^ v_flip) << 6);
                let rom_select = (h & 1) ^ (((h & 0x80) >> 7) ^ 1);

                let rom_b_data_h =
                    self.shared.bg_rom[rom_b_base + 0x4000 + 0x4000 * rom_select + rom_b_addr];
                let mut vr_addr =
                    usize::from(rom_b_data_h.wrapping_add(self.shared.ls175_b7) & 0xFE) << 2;

                let xor_logic = (((h ^ v) & 0x80) >> 7)
                    ^ (usize::from(self.shared.bg_romsel) & (((v & 0x80) >> 7) ^ 1));
                let rom_b_data_l = self.shared.bg_rom[rom_b_base + rom_b_addr]
                    ^ if xor_logic != 0 { 0xFF } else { 0x00 };
                let ls157_b11 = (rom_b_data_l >> if rom_select == 0 { 4 } else { 0 }) & 0x0F;
                let ls283_b12 = ls157_b11.wrapping_add(self.shared.ls175_e8) & 0x0F;
                vr_addr |= usize::from(ls283_b12 >> 1);

                let mut bg_data = usize::from(self.shared.bgram[vr_addr & 0x3FF]);
                let shade = usize::from(rom_b_data_h >> 2);

                let sp_data = if sp_data0 != 0x0F && sp_data1 == 0x0F && sp_data2 != 0x0F {
                    sp_data2
                } else {
                    sp_data1
                };
                if sp_data != 0x0F && h >= 4 {
                    bg_data =
                        usize::from(self.shared.prom2[usize::from(sp_data | self.shared.color_a4)]);
                    draw_text_or_sprite = true;
                }
                32 + bg_data * 64 + shade
            };

            set_px(&mut self.fb, h as u32, vis_y, self.palette.get(pen));
            if draw_text_or_sprite && !prev_text_or_sprite && h > 0 {
                set_px(&mut self.fb, (h - 1) as u32, vis_y, self.palette.get(0));
            }
            prev_text_or_sprite = draw_text_or_sprite;
        }
    }

    fn render_scanline_rjammer(&mut self, v: usize) {
        let vis_y = (v - 16) as u32;
        let disp_read = usize::from(self.shared.disp ^ 1) * 256 * 256;
        let rom_13d = &self.shared.bg_rom[0..0x1000];
        let rom_11bd = &self.shared.bg_rom[0x1000..0x5000];
        let rom_19c = &self.shared.bg_rom[0x5000..0x7000];

        let mut sp_data0 = 0u8;
        let mut sp_data1 = 0u8;

        let addr_ram = ((v * 2) | (self.shared.page as usize)) & 0x7FE;
        let ram_data = u32::from(self.shared.bgram[addr_ram])
            + 256 * u32::from(self.shared.bgram[addr_ram + 1] & 0x2F);
        let addr_19c_v = (v >> 3) | (usize::from(self.shared.ls377_data & 0x1F) << 5);
        let pin13 = (rom_19c[addr_19c_v & 0x1FFF] >> ((v & 7) ^ 7)) & 1;
        let pin19 = ((ram_data >> 13) & 1) as u8;

        for h in 0..256usize {
            let sp_data2 = sp_data1;
            sp_data1 = sp_data0;
            sp_data0 = self.shared.spritemap[disp_read + v * 256 + h];

            let text_offs = ((v >> 3) << 6) | ((h >> 3) << 1);
            let text_code = usize::from(self.shared.textram[text_offs]);
            let text_gfx = self.shared.text_rom[(text_code << 3) | (v & 7)];

            let pen = if (text_gfx & (0x80 >> (h & 7))) != 0 {
                0x10 | usize::from(self.shared.textram[text_offs + 1] & 0x0F)
            } else {
                let sp_data = if sp_data0 != 0x0F && sp_data1 == 0x0F && sp_data2 != 0x0F {
                    sp_data2
                } else {
                    sp_data1
                };
                if sp_data != 0x0F {
                    usize::from(sp_data)
                } else {
                    let ls283 = (ram_data & 0xFFF) + (h as u32);
                    let rom13d_addr =
                        (((ls283 >> 4) & 0x00F) | ((v as u32) & 0x0F0) | (ls283 & 0xF00)) as usize;
                    let rom13d_data = usize::from(rom_13d[rom13d_addr & 0xFFF] & 0x7F);
                    let rom11bd_addr =
                        (rom13d_data << 7) | ((v & 0x0F) << 3) | (((ls283 >> 1) & 0x07) as usize);
                    let rom11_data = rom_11bd[rom11bd_addr & 0x3FFF];
                    let bg_data =
                        if (ls283 & 1) == 0 { rom11_data & 0x0F } else { (rom11_data >> 4) & 0x0F };

                    let addr_19c_h = (h >> 3) | (usize::from(self.shared.ls377_data) << 5);
                    let pin18 = (rom_19c[addr_19c_h & 0x1FFF] >> ((h & 7) ^ 7)) & 1;

                    let b3 = (bg_data >> 3) & 1;
                    let b2 = (bg_data >> 2) & 1;
                    let b1 = (bg_data >> 1) & 1;
                    let b0 = bg_data & 1;
                    let color_bank = (pin13 & b3 & b2 & (b1 ^ 1) & b0)
                        | (pin18 & b3 & b2 & b1 & (b0 ^ 1))
                        | pin19;
                    0x20 + usize::from(color_bank) * 0x10 + usize::from(bg_data)
                }
            };

            set_px(&mut self.fb, h as u32, vis_y, self.palette.get(pen));
        }
    }

    fn step_slice(&mut self, main_ticks: u64, slave_ticks: u64, sound_ticks: u64, mcu_ticks: u64) {
        if main_ticks > 0 {
            let target = self.main_cpu.cycles().saturating_add(main_ticks);
            let mut bus = TubepMainBus(&mut self.shared);
            self.main_cpu.run(&mut bus, target);
        }
        if slave_ticks > 0 {
            let target = self.slave_cpu.cycles().saturating_add(slave_ticks);
            let mut bus = TubepSlaveBus(&mut self.shared);
            self.slave_cpu.run(&mut bus, target);
        }
        if sound_ticks > 0 {
            let target = self.sound_cpu.cycles().saturating_add(sound_ticks);
            let mut bus = TubepSoundBus(&mut self.shared);
            self.sound_cpu.run(&mut bus, target);
        }
        // Deliver any sound NMI written by main_cpu on the *next* slice so sound_cpu
        // finishes its reset stack setup before the first latch NMI arrives (matching MAME's
        // synchronized soundlatch delivery).
        if self.shared.sound_nmi_pending {
            self.shared.sound_nmi_pending = false;
            self.sound_cpu.nmi();
        }
        if mcu_ticks > 0 {
            let target = self.mcu.cpu.cycles.saturating_add(mcu_ticks);
            while self.mcu.cpu.cycles < target {
                let cyc = {
                    let mut bus = TubepMcuBus(&mut self.shared);
                    self.mcu.step(&mut bus)
                };
                if self.shared.mcu_irq_clear_req {
                    self.shared.mcu_irq_clear_req = false;
                    self.mcu.set_irq(false);
                }
                if self.shared.sprite_irq_countdown > 0 {
                    self.shared.sprite_irq_countdown -= cyc as i32;
                    if self.shared.sprite_irq_countdown <= 0 {
                        self.shared.sprite_irq_countdown = 0;
                        self.mcu.set_irq(true);
                    }
                }
            }
        }
    }
}

impl ArcadeDriver for TubepBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        let mcu_name = if self.mcu.is_nsc8105 { "NSC8105/MS2010-A" } else { "MC6802" };
        if self.shared.is_rjammer {
            format!("3x Z80 + {mcu_name} Sprite MCU + 3x AY-3-8910 + MSM5205 ADPCM")
        } else {
            format!("3x Z80 + {mcu_name} Sprite MCU + 3x AY-3-8910")
        }
    }

    fn reset(&mut self) {
        self.main_cpu = crate::z80::power_on();
        self.slave_cpu = crate::z80::power_on();
        self.sound_cpu = crate::z80::power_on();
        self.shared.reset();
        let mut mcu_bus = TubepMcuBus(&mut self.shared);
        self.mcu.reset(&mut mcu_bus);
        self.mixer.reset();
        self.sample_frac = 0.0;
        self.main_frac = 0.0;
        self.slave_frac = 0.0;
        self.sound_frac = 0.0;
        self.mcu_frac = 0.0;
        self.ay_frac = 0.0;
        self.msm_frac = 0.0;
        self.dc_blocker.reset();
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.shared.free_play = config.free_play;
        self.cpu_speed_percent = config.cpu_speed_percent.clamp(25, 400);
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.shared.update_inputs(input);

        let exact_samples = f64::from(DEFAULT_SAMPLE_RATE) / REFRESH_HZ + self.sample_frac;
        let samples_this_frame = exact_samples.floor() as usize;
        self.sample_frac = exact_samples - samples_this_frame as f64;

        let speed = f64::from(self.cpu_speed_percent) / 100.0;
        let scan_hz = REFRESH_HZ * TOTAL_SCANLINES as f64;
        let main_per_line = (MAIN_CLOCK_HZ * speed) / scan_hz;
        let slave_per_line = SLAVE_CLOCK_HZ / scan_hz;
        let sound_per_line = SOUND_CLOCK_HZ / scan_hz;
        let mcu_per_line = MCU_ECLOCK_HZ / scan_hz;
        let ay_per_sample = AY_CLOCK_HZ / f64::from(DEFAULT_SAMPLE_RATE);
        let msm_per_sample = MSM_CLOCK_HZ / f64::from(DEFAULT_SAMPLE_RATE);

        self.audio_buf.clear();
        if render_audio {
            self.audio_buf.reserve(samples_this_frame);
        }

        let mut samples_done = 0usize;

        for scanline in 0..TOTAL_SCANLINES {
            // Exact hardware scanline interrupt triggers.
            if scanline == 16 {
                self.shared.slave_irq = true;
                self.shared.vblank_end();
                self.mcu.set_nmi(true);
            } else if scanline == 240 {
                self.shared.main_irq = true;
                self.mcu.set_nmi(false);
            }
            if !self.shared.is_rjammer && (scanline == 64 || scanline == 192) {
                self.shared.sound_irq = true;
            }

            // Compute audio samples belonging to this scanline (~2-3 samples/line).
            let target_samples = ((scanline + 1) * samples_this_frame) / TOTAL_SCANLINES;
            let line_samples = target_samples.saturating_sub(samples_done).max(1);
            let sub_main = main_per_line / line_samples as f64;
            let sub_slave = slave_per_line / line_samples as f64;
            let sub_sound = sound_per_line / line_samples as f64;
            let sub_mcu = mcu_per_line / line_samples as f64;

            for _ in 0..line_samples {
                self.main_frac += sub_main;
                let mt = self.main_frac.floor() as u64;
                self.main_frac -= mt as f64;

                self.slave_frac += sub_slave;
                let st = self.slave_frac.floor() as u64;
                self.slave_frac -= st as f64;

                self.sound_frac += sub_sound;
                let snd_t = self.sound_frac.floor() as u64;
                self.sound_frac -= snd_t as f64;

                self.mcu_frac += sub_mcu;
                let mcu_t = self.mcu_frac.floor() as u64;
                self.mcu_frac -= mcu_t as f64;

                self.step_slice(mt, st, snd_t, mcu_t);

                if samples_done < target_samples {
                    // Clock 3x AY-3-8910.
                    self.ay_frac += ay_per_sample;
                    let ay_ticks = self.ay_frac.floor() as u32;
                    self.ay_frac -= f64::from(ay_ticks);
                    if ay_ticks > 0 {
                        for ay in &mut self.shared.ay {
                            ay.clock_many(ay_ticks);
                        }
                    }

                    // Clock MSM5205 on Roller Jammer. Note: on hardware (and MAME), VCK continues
                    // pulsing even when RESET is asserted, driving the sound CPU's music timer IRQ.
                    if self.shared.is_rjammer {
                        let div = f64::from(self.shared.msm.clocks_per_sample().unwrap_or(96));
                        self.msm_frac += msm_per_sample;
                        while self.msm_frac >= div {
                            self.msm_frac -= div;
                            self.shared.msm.step_vck();
                            self.shared.msm_toggle = !self.shared.msm_toggle;
                            let nib = if self.shared.msm_toggle {
                                (self.shared.msm_data_byte >> 4) & 0x0F
                            } else {
                                self.shared.msm_data_byte & 0x0F
                            };
                            self.shared.msm.write_data(nib);
                            if self.shared.msm_toggle {
                                self.shared.sound_irq = true;
                            }
                        }
                    }

                    if render_audio {
                        let ay_sum = self.shared.ay[0].output()
                            + self.shared.ay[1].output()
                            + self.shared.ay[2].output();
                        let ay_route = if self.shared.is_rjammer { 0.075 } else { 0.10 };
                        let mut raw = ay_sum * (SSG * ay_route) as f32;
                        if self.shared.is_rjammer {
                            raw += f32::from(self.shared.msm.output()) * (MSM5205 * 0.325) as f32;
                        }
                        let mixed = self
                            .dc_blocker
                            .process(raw)
                            .clamp(f32::from(i16::MIN), f32::from(i16::MAX))
                            as i16;
                        self.audio_buf.push(mixed);
                    }
                    samples_done += 1;
                }
            }

            // Render visible scanlines `16..240` incrementally.
            if render_video && (16..240).contains(&scanline) {
                if self.shared.is_rjammer {
                    self.render_scanline_rjammer(scanline);
                } else {
                    self.render_scanline_tubep(scanline);
                }
            }
        }

        self.mixer.begin_frame(samples_this_frame);
        if render_audio {
            self.mixer.mix_mono(&self.audio_buf, 256);
        }
        self.mixer.finish_frame(false);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.shared.main_ram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TUBP", 1, |io, _| {
            self.main_cpu.state(io);
            self.slave_cpu.state(io);
            self.sound_cpu.state(io);
            self.mcu.state(io);
            self.shared.main_ram.state(io);
            self.shared.slave_ram.state(io);
            self.shared.sound_ram.state(io);
            self.shared.share1.state(io);
            self.shared.share2.state(io);
            self.shared.textram.state(io);
            self.shared.bgram.state(io);
            self.shared.sprite_cram.state(io);
            self.shared.spritemap.state(io);
            self.shared.main_latch.state(io);
            self.shared.sound_latch.state(io);
            self.shared.main_irq.state(io);
            self.shared.slave_irq.state(io);
            self.shared.sound_irq.state(io);
            self.shared.sound_nmi_pending.state(io);
            self.shared.mcu_irq_clear_req.state(io);
            self.shared.sprite_irq_countdown.state(io);
            self.shared.rom_d_addr.state(io);
            self.shared.rom_ef_addr.state(io);
            self.shared.e16_add_b.state(io);
            self.shared.hinv.state(io);
            self.shared.vinv.state(io);
            self.shared.xsize.state(io);
            self.shared.ysize.state(io);
            self.shared.mark_1.state(io);
            self.shared.mark_2.state(io);
            self.shared.colorram_addr_hi.state(io);
            self.shared.ls273_g6.state(io);
            self.shared.ls273_j6.state(io);
            self.shared.rom_hi_addr_mid.state(io);
            self.shared.rom_hi_addr_msb.state(io);
            self.shared.disp.state(io);
            self.shared.bg_romsel.state(io);
            self.shared.color_a4.state(io);
            self.shared.ls175_b7.state(io);
            self.shared.ls175_e8.state(io);
            self.shared.ls377_data.state(io);
            self.shared.page.state(io);
            for ay in &mut self.shared.ay {
                ay.state(io);
            }
            self.shared.ay_addr.state(io);
            self.shared.msm.state(io);
            self.shared.msm_data_byte.state(io);
            self.shared.msm_toggle.state(io);
            self.shared.msm_intensity.state(io);
            self.sample_frac.state(io);
            self.main_frac.state(io);
            self.slave_frac.state(io);
            self.sound_frac.state(io);
            self.mcu_frac.state(io);
            self.ay_frac.state(io);
            self.msm_frac.state(io);
            self.dc_blocker.state(io);
            self.mixer.state(io);
        });
    }
}
