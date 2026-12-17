//! Exidy 440 (`exidy440`) arcade board family driver: Crossbow, Cheyenne, Combat / Catch-22,
//! Crackshot, Clay Pigeon, Chiller, Top Secret, Hit 'n Miss, Who Dunit, Showdown, and Yukon.
//!
//! Hardware summary (from audited MAME `mame0289`: `src/mame/exidy/exidy440.h`,
//! `src/mame/exidy/exidy440.cpp`, `src/mame/exidy/exidy440_v.cpp`,
//! `src/mame/exidy/exidy440_a.h`, `src/mame/exidy/exidy440_a.cpp`, all `BSD-3-Clause`):
//! - Main CPU: Motorola MC6809E @ `1.6224 MHz` (`12.9792 MHz / 8`), IRQ on coin insert,
//!   FIRQ on VBlank, light-gun beam detect, or sprite-to-playfield collision.
//! - Audio CPU: Motorola MC6809 @ `3.2448 MHz` (`12.9792 MHz / 4`), IRQ on VSync, FIRQ on
//!   main sound command write, driving a 4-channel MC6844 DMA controller feeding 2x MC3418
//!   (4-bit CVSD @ `50.7 kHz`) + 2x MC3417 (3-bit CVSD @ `25.35 kHz`) with stereo volume.
//! - Video: `320 x 240` @ `60.0 Hz` (`320 x 236` with hardware Y-scroll on Top Secret),
//!   4bpp playfield + 40 `16x16` 4bpp sprites, dual 256-entry 15-bit xRGB555 palette banks
//!   with bit-15 hardware collision mask.
//! - NVRAM: 8 KiB EEROM mapped into the upper half of ROM bank 15 (`0x6000..=0x7FFF`).

#![forbid(unsafe_code)]

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_hc55516::{CvsdVariant, Hc55516};
use forge_m6809::{Bus as M6809Bus, Cpu as M6809};
use forge_state::{StateIo, Stateful, state_enum};

use super::exidy440_manifest::{DRIVER_ID, FAMILY_NAME, ROM_SETS};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

pub use super::exidy440_manifest::{
    DRIVER_ID as EXIDY440_DRIVER_ID, FAMILY_NAME as EXIDY440_FAMILY_NAME,
    ROM_SETS as EXIDY440_ROM_SETS,
};

const SCREEN_W: u32 = 320;
const TOTAL_LINES: u16 = 260; // 0x104
const REFRESH_HZ: u64 = 60;

const MASTER_CLOCK_HZ: u64 = 12_979_200;
const MAIN_CPU_HZ: u64 = MASTER_CLOCK_HZ / 8; // 1,622,400 Hz
const AUDIO_CPU_HZ: u64 = MASTER_CLOCK_HZ / 4; // 3,244,800 Hz
const MAIN_CYCLES_PER_LINE: u32 = (MAIN_CPU_HZ / (REFRESH_HZ * (TOTAL_LINES as u64))) as u32; // 104
const AUDIO_CYCLES_PER_LINE: u32 = (AUDIO_CPU_HZ / (REFRESH_HZ * (TOTAL_LINES as u64))) as u32; // 208

// MC3418 FCLK = AUDIO_CPU_HZ / 64 = 50,700 Hz exact (845 stereo samples per 60 Hz frame).
const AUDIO_CYC_PER_SAMPLE: u32 = 64;
const SAMPLES_PER_FRAME: usize = (DEFAULT_SAMPLE_RATE as usize) / (REFRESH_HZ as usize); // 735

const VRAM_BYTES: usize = 256 * 512;
const EEROM_BYTES: usize = 0x2000;
const SPRITE_COUNT: usize = 40;

/// Exidy 440 game-specific hardware/protection/input wiring.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ExidyGame {
    Crossbow,
    Cheyenne,
    Combat,
    Crackshot,
    ClayPigeon,
    Chiller,
    TopSecret,
    HitNMiss,
    WhoDunit,
    Showdown,
    Yukon,
}

state_enum!(ExidyGame {
    Crossbow,
    Cheyenne,
    Combat,
    Crackshot,
    ClayPigeon,
    Chiller,
    TopSecret,
    HitNMiss,
    WhoDunit,
    Showdown,
    Yukon,
});

const SHOWDOWN_BANK0: [u8; 24] = [
    0x15, 0x40, 0xC1, 0x8D, 0x4C, 0x84, 0x0E, 0xCE, 0x52, 0xD0, 0x99, 0x48, 0x80, 0x09, 0xC9, 0x45,
    0xC4, 0x8E, 0x5A, 0x92, 0x18, 0xD8, 0x51, 0xC0,
];
const SHOWDOWN_BANK1: [u8; 24] = [
    0x11, 0x51, 0xC0, 0x89, 0x4D, 0x85, 0x0C, 0xCC, 0x46, 0xD2, 0x98, 0x59, 0x91, 0x08, 0xC8, 0x41,
    0xC5, 0x8C, 0x4E, 0x86, 0x1A, 0xDA, 0x50, 0xD1,
];
const YUKON_BANK0: [u8; 24] = [
    0x31, 0x40, 0xC1, 0x95, 0x54, 0x90, 0x16, 0xD6, 0x62, 0xE0, 0xA5, 0x44, 0x80, 0x05, 0xC5, 0x51,
    0xD0, 0x96, 0x66, 0xA2, 0x24, 0xE4, 0x61, 0xC0,
];
const YUKON_BANK1: [u8; 24] = [
    0x21, 0x61, 0xC0, 0x85, 0x55, 0x91, 0x14, 0xD4, 0x52, 0xE2, 0xA4, 0x65, 0xA1, 0x04, 0xC4, 0x41,
    0xD1, 0x94, 0x56, 0x92, 0x26, 0xE6, 0x60, 0xE1,
];

#[inline]
const fn rgb555_to_rgba(raw: u16) -> [u8; 4] {
    let r = ((raw >> 10) & 0x1F) as u8;
    let g = ((raw >> 5) & 0x1F) as u8;
    let b = (raw & 0x1F) as u8;
    [(r << 3) | (r >> 2), (g << 3) | (g >> 2), (b << 3) | (b >> 2), 0xFF]
}

// ---------------------------------------------------------------------------
// Exidy 440 Audio Board (MC6809 + MC6844 DMA + 4x CVSD)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default)]
struct M6844Channel {
    active: bool,
    address: u16,
    counter: u16,
    control: u8,
    start_address: u16,
    start_counter: u16,
    rom_addr: usize,
    bit_pos: u8,
    half_toggle: bool,
}

impl Stateful for M6844Channel {
    fn state(&mut self, io: &mut StateIo) {
        self.active.state(io);
        self.address.state(io);
        self.counter.state(io);
        self.control.state(io);
        self.start_address.state(io);
        self.start_counter.state(io);
        let mut ra = self.rom_addr as u32;
        ra.state(io);
        self.rom_addr = ra as usize;
        self.bit_pos.state(io);
        self.half_toggle.state(io);
    }
}

struct ExidyAudioHw {
    rom: Vec<u8>,
    samples: Vec<u8>,
    ram: Vec<u8>, // 0x2000 bytes (A000..BFFF)
    ch: [M6844Channel; 4],
    cvsd: [Hc55516; 4],
    priority: u8,
    interrupt: u8,
    chain: u8,
    banks: [u8; 4],
    volume: [u8; 16],
    sound_command: u8,
    sound_command_ack: bool,
    irq: bool,
    firq: bool,
}

impl ExidyAudioHw {
    fn new(rom: Vec<u8>, samples: Vec<u8>) -> Self {
        Self {
            rom,
            samples,
            ram: vec![0; 0x2000],
            ch: std::array::from_fn(|_| M6844Channel::default()),
            cvsd: [
                Hc55516::with_variant(CvsdVariant::Mc3418),
                Hc55516::with_variant(CvsdVariant::Mc3418),
                Hc55516::with_variant(CvsdVariant::Mc3417),
                Hc55516::with_variant(CvsdVariant::Mc3417),
            ],
            priority: 0,
            interrupt: 0,
            chain: 0,
            banks: [0; 4],
            volume: [0; 16],
            sound_command: 0,
            sound_command_ack: true,
            irq: false,
            firq: false,
        }
    }

    fn reset(&mut self) {
        self.ram.fill(0);
        for c in &mut self.ch {
            *c = M6844Channel::default();
        }
        for d in &mut self.cvsd {
            d.reset();
        }
        self.priority = 0;
        self.interrupt = 0;
        self.chain = 0;
        self.banks = [0; 4];
        self.volume = [0; 16];
        self.sound_command = 0;
        self.sound_command_ack = true;
        self.irq = false;
        self.firq = false;
    }

    fn finish_channel(&mut self, i: usize) {
        let c = &mut self.ch[i];
        c.active = false;
        c.counter = 0;
        c.address = c.start_address.wrapping_add(c.start_counter);
        c.control = (c.control & !0x40) | 0x80;
    }

    fn start_channel(&mut self, i: usize) {
        let bank_off = if (self.banks[i] & 1) != 0 {
            0x0_0000
        } else if (self.banks[i] & 2) != 0 {
            0x0_8000
        } else if (self.banks[i] & 4) != 0 {
            0x1_0000
        } else if (self.banks[i] & 8) != 0 {
            0x1_8000
        } else {
            0x0_0000
        };
        let c = &mut self.ch[i];
        c.active = true;
        c.control = (c.control | 0x40) & !0x80;
        c.start_address = c.address;
        c.start_counter = c.counter;
        c.rom_addr = bank_off + usize::from(c.address);
        c.bit_pos = 0;
        c.half_toggle = false;
        self.cvsd[i].reset();

        if c.counter <= 3 {
            self.finish_channel(i);
        }
    }

    /// Generates one stereo sample pair at 50.7 kHz (`FCLK`), stepping active MC6844 DMA channels.
    fn step_sample(&mut self) -> (i16, i16) {
        let mut left = 0i32;
        let mut right = 0i32;

        for i in 0..4 {
            let sample = if self.ch[i].active {
                let tick = if (i & 2) != 0 {
                    // Channels 2 & 3 run at half rate (SCLK = FCLK / 2).
                    let do_step = !self.ch[i].half_toggle;
                    self.ch[i].half_toggle = !self.ch[i].half_toggle;
                    do_step
                } else {
                    true
                };

                if tick {
                    let byte = self.samples.get(self.ch[i].rom_addr).copied().unwrap_or(0x55);
                    let bit = ((byte >> (7 - self.ch[i].bit_pos)) & 1) != 0;
                    let s = self.cvsd[i].clock_bit(bit);
                    self.ch[i].bit_pos += 1;
                    if self.ch[i].bit_pos == 8 {
                        self.ch[i].bit_pos = 0;
                        self.ch[i].rom_addr = self.ch[i].rom_addr.wrapping_add(1);
                        self.ch[i].address = self.ch[i].address.wrapping_add(1);
                        if self.ch[i].counter > 0 {
                            self.ch[i].counter -= 1;
                        }
                        if self.ch[i].counter == 0 {
                            self.finish_channel(i);
                        }
                    }
                    s
                } else {
                    self.cvsd[i].output()
                }
            } else {
                0
            };

            if sample != 0 {
                let vl = i32::from(self.volume[i * 2]);
                let vr = i32::from(self.volume[i * 2 + 1]);
                left += (i32::from(sample) * vl) >> 9;
                right += (i32::from(sample) * vr) >> 9;
            }
        }

        (left.clamp(-32768, 32767) as i16, right.clamp(-32768, 32767) as i16)
    }
}

impl M6809Bus for ExidyAudioHw {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x8000..=0x83FF => {
                let off = (addr & 0x1F) as usize;
                match off {
                    0x00 | 0x04 | 0x08 | 0x0C => (self.ch[off / 4].address >> 8) as u8,
                    0x01 | 0x05 | 0x09 | 0x0D => self.ch[off / 4].address as u8,
                    0x02 | 0x06 | 0x0A | 0x0E => (self.ch[off / 4].counter >> 8) as u8,
                    0x03 | 0x07 | 0x0B | 0x0F => self.ch[off / 4].counter as u8,
                    0x10..=0x13 => {
                        let i = off - 0x10;
                        let v = self.ch[i].control;
                        self.ch[i].control &= !0x80;
                        v
                    }
                    0x14 => self.priority,
                    0x15 => {
                        let end_any = (self.ch[0].control
                            | self.ch[1].control
                            | self.ch[2].control
                            | self.ch[3].control)
                            & 0x80;
                        self.interrupt = (self.interrupt & !0x80) | end_any;
                        self.interrupt
                    }
                    0x16 => self.chain,
                    _ => 0,
                }
            }
            0x8400..=0x87FF => self.volume[(addr & 0x0F) as usize],
            0x8800..=0x8BFF => {
                self.firq = false;
                self.sound_command_ack = true;
                self.sound_command
            }
            0xA000..=0xBFFF => self.ram[(addr - 0xA000) as usize],
            0xE000..=0xFFFF => {
                let off = (addr - 0xE000) as usize;
                self.rom.get(off).copied().unwrap_or(0xFF)
            }
            _ => 0,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x8000..=0x83FF => {
                let off = (addr & 0x1F) as usize;
                match off {
                    0x00 | 0x04 | 0x08 | 0x0C => {
                        let c = &mut self.ch[off / 4];
                        c.address = (c.address & 0x00FF) | (u16::from(val) << 8);
                    }
                    0x01 | 0x05 | 0x09 | 0x0D => {
                        let c = &mut self.ch[off / 4];
                        c.address = (c.address & 0xFF00) | u16::from(val);
                    }
                    0x02 | 0x06 | 0x0A | 0x0E => {
                        let c = &mut self.ch[off / 4];
                        c.counter = (c.counter & 0x00FF) | (u16::from(val) << 8);
                    }
                    0x03 | 0x07 | 0x0B | 0x0F => {
                        let c = &mut self.ch[off / 4];
                        c.counter = (c.counter & 0xFF00) | u16::from(val);
                    }
                    0x10..=0x13 => {
                        let c = &mut self.ch[off - 0x10];
                        c.control = (c.control & 0xC0) | (val & 0x3F);
                    }
                    0x14 => {
                        self.priority = val;
                        for i in 0..4 {
                            let en = (val & (1 << i)) != 0;
                            if !self.ch[i].active && en {
                                self.start_channel(i);
                            } else if self.ch[i].active && !en {
                                self.ch[i].active = false;
                            }
                        }
                    }
                    0x15 => {
                        self.interrupt = (self.interrupt & 0x80) | (val & 0x7F);
                    }
                    0x16 => {
                        self.chain = val;
                    }
                    _ => {}
                }
            }
            0x8400..=0x87FF => {
                self.volume[(addr & 0x0F) as usize] = !val;
            }
            0x9400..=0x97FF => {
                self.banks[(addr & 3) as usize] = val;
            }
            0x9800..=0x9BFF => {
                self.irq = false;
            }
            0xA000..=0xBFFF => {
                self.ram[(addr - 0xA000) as usize] = val;
            }
            _ => {}
        }
    }
}

// ---------------------------------------------------------------------------
// Main Board State & Bus
// ---------------------------------------------------------------------------

struct ExidyMainHw {
    game: ExidyGame,
    main_rom: Vec<u8>,
    imageram: Vec<u8>, // 0x2000
    spriteram: [u8; 0xA0],
    stackram: Vec<u8>,          // 0x960 (0x20A0..=0x29FF)
    workram: Vec<u8>,           // 0x1000 (0x3000..=0x3FFF)
    eerom: Vec<u8>,             // 0x2000 (upper 8K of bank 15)
    vram: Vec<u8>,              // 256 * 512 unpacked 4-bit pixels
    paletteram: Vec<u8>,        // 2 * 512 bytes
    palette_rgba: Vec<[u8; 4]>, // 2 * 256 entries
    scanline_reg: u8,
    bank: u8,
    firq_enable: bool,
    firq_select: bool,
    palettebank_io: u8,
    palettebank_vis: u8,
    firq_vblank: bool,
    firq_beam: bool,
    latched_x: u8,
    vpos: u16,
    topsecex_yscroll: u8,
    main_irq: bool,
    main_firq: bool,
    showdown_bank_select: i8,
    showdown_bank_offset: u8,
    sound_cmd_latch: u8,
    // Audio board owned here so sound command writes & ack reads stay instant.
    audio_hw: ExidyAudioHw,
    // Live input snapshot
    in0_base: u8,
    in1: u8,
    in2: u8,
    in3: u8,
    in4: u8,
    an0: u8,
    an1: u8,
}

impl ExidyMainHw {
    fn update_firq(&mut self) {
        self.main_firq = self.firq_vblank || (self.firq_enable && self.firq_beam);
    }

    fn rebuild_palette(&mut self) {
        for i in 0..512 {
            let raw = u16::from_be_bytes([self.paletteram[i * 2], self.paletteram[i * 2 + 1]]);
            self.palette_rgba[i] = rgb555_to_rgba(raw);
        }
    }

    fn read_in0(&self) -> u8 {
        let mut v = self.in0_base;
        match self.game {
            ExidyGame::Crossbow => {
                // Active-low FIRQ status in bits 6 & 7.
                if self.firq_beam {
                    v &= !0x40;
                } else {
                    v |= 0x40;
                }
                if self.firq_vblank {
                    v &= !0x80;
                } else {
                    v |= 0x80;
                }
            }
            ExidyGame::WhoDunit => {
                // Active-high FIRQ status; bit 0 mirrors firq_vblank.
                if self.firq_beam {
                    v |= 0x40;
                }
                if self.firq_vblank {
                    v |= 0x81;
                }
            }
            _ => {
                // Active-high FIRQ status in bits 6 & 7.
                if self.firq_beam {
                    v |= 0x40;
                }
                if self.firq_vblank {
                    v |= 0x80;
                }
            }
        }
        v
    }

    fn read_showdown_bank0(&mut self, offset: usize) -> u8 {
        let tables = match self.game {
            ExidyGame::Showdown => (&SHOWDOWN_BANK0, &SHOWDOWN_BANK1),
            ExidyGame::Yukon => (&YUKON_BANK0, &YUKON_BANK1),
            _ => return 0xFF,
        };
        let mut result = 0xFFu8;
        if self.showdown_bank_select >= 0 {
            let tbl = if self.showdown_bank_select == 0 { tables.0 } else { tables.1 };
            result = tbl[usize::from(self.showdown_bank_offset) % 24];
            self.showdown_bank_offset += 1;
            if self.showdown_bank_offset == 24 {
                self.showdown_bank_offset = 0;
            }
        }
        if offset == 0x0055 {
            self.showdown_bank_select = -1;
        } else if self.showdown_bank_select == -1 {
            self.showdown_bank_select = if offset == 0x1243 { 1 } else { 0 };
            self.showdown_bank_offset = 0;
        }
        result
    }
}

impl M6809Bus for ExidyMainHw {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x1FFF => self.imageram[usize::from(addr)],
            0x2000..=0x209F => self.spriteram[usize::from(addr - 0x2000)],
            0x20A0..=0x29FF => self.stackram[usize::from(addr - 0x20A0)],
            0x2A00..=0x2AFF => {
                let off = (usize::from(self.scanline_reg) * 256 + usize::from(addr - 0x2A00)) * 2;
                (self.vram[off] << 4) | (self.vram[off + 1] & 0x0F)
            }
            0x2B00 => self.vpos.min(255) as u8,
            0x2B01 => {
                self.firq_beam = false;
                self.update_firq();
                self.latched_x
            }
            0x2B02 => self.scanline_reg,
            0x2B03 => self.read_in0(),
            0x2C00..=0x2DFF => {
                let base = usize::from(self.palettebank_io & 1) * 512;
                self.paletteram[base + usize::from(addr - 0x2C00)]
            }
            0x2E00..=0x2E1F => self.sound_cmd_latch,
            0x2E20..=0x2E3F => {
                self.main_irq = false;
                self.in3
            }
            0x2E40..=0x2E5F => 0xFF,
            0x2E60..=0x2E7F => self.in1,
            0x2E80..=0x2E9F => self.in2,
            0x2EA0..=0x2EBF => {
                if self.audio_hw.sound_command_ack {
                    0xF7
                } else {
                    0xFF
                }
            }
            0x2EC0..=0x2EFF => match self.game {
                ExidyGame::ClayPigeon if (0x2EC0..=0x2EC3).contains(&addr) => 0x76,
                ExidyGame::TopSecret => match addr {
                    0x2EC5 => {
                        if (self.an1 & 1) != 0 {
                            0x01
                        } else {
                            0x02
                        }
                    }
                    0x2EC6 => self.an0,
                    0x2EC7 => self.in4,
                    _ => 0x00,
                },
                _ => 0x00,
            },
            0x3000..=0x3FFF => self.workram[usize::from(addr - 0x3000)],
            0x4000..=0x7FFF => {
                let off = usize::from(addr - 0x4000);
                if self.bank == 0 && matches!(self.game, ExidyGame::Showdown | ExidyGame::Yukon) {
                    self.read_showdown_bank0(off)
                } else if self.bank == 15 && off >= 0x2000 {
                    self.eerom[off - 0x2000]
                } else {
                    let rom_off = 0x1_0000 + usize::from(self.bank) * 0x4000 + off;
                    self.main_rom.get(rom_off).copied().unwrap_or(0xFF)
                }
            }
            0x8000..=0xFFFF => {
                let off = usize::from(addr);
                self.main_rom.get(off).copied().unwrap_or(0xFF)
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x1FFF => self.imageram[usize::from(addr)] = val,
            0x2000..=0x209F => self.spriteram[usize::from(addr - 0x2000)] = val,
            0x20A0..=0x29FF => self.stackram[usize::from(addr - 0x20A0)] = val,
            0x2A00..=0x2AFF => {
                let off = (usize::from(self.scanline_reg) * 256 + usize::from(addr - 0x2A00)) * 2;
                self.vram[off] = (val >> 4) & 0x0F;
                self.vram[off + 1] = val & 0x0F;
            }
            0x2B01 => {
                self.firq_vblank = false;
                self.update_firq();
            }
            0x2B02 => self.scanline_reg = val,
            0x2B03 => {
                self.bank = val >> 4;
                self.firq_enable = (val & 0x08) != 0;
                self.firq_select = (val & 0x04) != 0;
                self.palettebank_io = (val >> 1) & 1;
                self.palettebank_vis = val & 1;
                self.update_firq();
            }
            0x2C00..=0x2DFF => {
                let bank = usize::from(self.palettebank_io & 1);
                let byte_off = bank * 512 + usize::from(addr - 0x2C00);
                self.paletteram[byte_off] = val;
                let pair_off = byte_off & !1;
                let raw =
                    u16::from_be_bytes([self.paletteram[pair_off], self.paletteram[pair_off + 1]]);
                self.palette_rgba[pair_off >> 1] = rgb555_to_rgba(raw);
            }
            0x2E00..=0x2E1F => {
                self.sound_cmd_latch = val;
                self.audio_hw.sound_command = val;
                self.audio_hw.sound_command_ack = false;
                self.audio_hw.firq = true;
            }
            0x2E20..=0x2E3F => {
                self.main_irq = false;
            }
            0x2EC1 if self.game == ExidyGame::TopSecret => {
                self.topsecex_yscroll = val;
            }
            0x3000..=0x3FFF => self.workram[usize::from(addr - 0x3000)] = val,
            0x4000..=0x7FFF => {
                let off = usize::from(addr - 0x4000);
                if self.bank == 15 && off >= 0x2000 {
                    self.eerom[off - 0x2000] = val;
                }
            }
            _ => {}
        }
    }
}

/// Exidy 440 arcade board driver.
pub struct Exidy440Driver {
    rom_set: &'static RomSetDesc,
    main_cpu: M6809,
    audio_cpu: M6809,
    hw: ExidyMainHw,
    fb: Framebuffer,
    mixer: AudioMixer,
    config: DriverConfig,
    vis_h: u16,
    gun_pos: [f32; 2],
    dial_pos: f32,
    prev_coins: u8,
    main_rem: i32,
    audio_rem: i32,
    audio_sample_acc: u32,
    audio_buf: Vec<i16>,
    line_pens: [u8; 320],
}

impl Exidy440Driver {
    fn update_inputs(&mut self, input: &FrameInput) {
        let sens = (f32::from(self.config.analog_sensitivity_pct).clamp(25.0, 300.0)) / 100.0;
        let speed = 0.025 * sens;

        let pad0 = input.pads[0];
        let ax0 = input.axes[0];

        // Light-gun / dial coordinates.
        if self.hw.game == ExidyGame::TopSecret {
            if input.pointer.on_screen {
                self.dial_pos = input.pointer.x.clamp(0.0, 1.0) * 255.0;
            } else {
                let mut dx = 0.0f32;
                let lx = f32::from(ax0[0]) / 32767.0;
                if lx.abs() > 0.15 {
                    dx += lx;
                }
                if pad0.has(ArcadePad::LEFT) {
                    dx -= 1.0;
                }
                if pad0.has(ArcadePad::RIGHT) {
                    dx += 1.0;
                }
                self.dial_pos =
                    (self.dial_pos - dx.clamp(-1.0, 1.0) * 6.0 * sens).rem_euclid(256.0);
            }
            self.hw.an0 = self.dial_pos as u8;
            let fire =
                pad0.has(ArcadePad::BTN1) || input.triggers[0][1] >= 64 || input.pointer.left;
            self.hw.an1 = if fire { 0x00 } else { 0xFF };
        } else {
            if input.pointer.on_screen {
                self.gun_pos[0] = input.pointer.x.clamp(0.0, 1.0);
                self.gun_pos[1] = input.pointer.y.clamp(0.0, 1.0);
            } else {
                let mut dx = 0.0f32;
                let mut dy = 0.0f32;
                let lx = f32::from(ax0[0]) / 32767.0;
                let ly = f32::from(ax0[1]) / 32767.0;
                let rx = f32::from(ax0[2]) / 32767.0;
                let ry = f32::from(ax0[3]) / 32767.0;
                if lx.abs() > 0.15 {
                    dx += lx;
                }
                if ly.abs() > 0.15 {
                    dy -= ly;
                }
                if rx.abs() > 0.15 {
                    dx += rx;
                }
                if ry.abs() > 0.15 {
                    dy -= ry;
                }
                if pad0.has(ArcadePad::LEFT) {
                    dx -= 1.0;
                }
                if pad0.has(ArcadePad::RIGHT) {
                    dx += 1.0;
                }
                if pad0.has(ArcadePad::UP) {
                    dy -= 1.0;
                }
                if pad0.has(ArcadePad::DOWN) {
                    dy += 1.0;
                }
                self.gun_pos[0] = (self.gun_pos[0] + dx.clamp(-1.0, 1.0) * speed).clamp(0.0, 1.0);
                self.gun_pos[1] = (self.gun_pos[1] + dy.clamp(-1.0, 1.0) * speed).clamp(0.0, 1.0);
            }
            self.hw.an0 = (self.gun_pos[0] * 255.0).round().clamp(0.0, 255.0) as u8;
            self.hw.an1 = (self.gun_pos[1] * 255.0).round().clamp(0.0, 255.0) as u8;
        }

        let trigger = pad0.has(ArcadePad::BTN1) || input.triggers[0][1] >= 64 || input.pointer.left;
        let start = pad0.has(ArcadePad::START);

        // IN0 base (bits 5..0; bits 7..6 injected dynamically by read_in0).
        let diff_bits: u8 = match self.hw.game {
            ExidyGame::Crossbow => match self.config.difficulty {
                Difficulty::Easiest | Difficulty::Easy => 0x00,
                Difficulty::Default | Difficulty::Normal => 0x30,
                Difficulty::Hard => 0x20,
                Difficulty::Hardest => 0x10,
            },
            _ => match self.config.difficulty {
                Difficulty::Easiest | Difficulty::Easy => 0x30,
                Difficulty::Default | Difficulty::Normal => 0x00,
                Difficulty::Hard => 0x10,
                Difficulty::Hardest => 0x20,
            },
        };

        self.hw.in0_base = match self.hw.game {
            ExidyGame::Crossbow => {
                // Active-low: bit 0 = 1, bit 1 = !trigger, bits 3..2 = 0x0C (3 lives).
                let mut v = 0x0D | diff_bits;
                if !trigger {
                    v |= 0x02;
                }
                v
            }
            ExidyGame::HitNMiss => {
                // Both bit 0 and bit 1 equal trigger (active high).
                let mut v = diff_bits;
                if trigger {
                    v |= 0x03;
                }
                v
            }
            ExidyGame::TopSecret => diff_bits,
            _ => {
                // Active-high: bit 0 = 0, bit 1 = trigger.
                let mut v = diff_bits;
                if trigger {
                    v |= 0x02;
                }
                v
            }
        };

        // IN1 (audio board DIPs): 1C_1C = 0x0F, upper bits 0xF0; bit 7 = Free Play active-low.
        let mut in1 = 0xFFu8;
        if self.config.free_play {
            match self.hw.game {
                ExidyGame::Showdown | ExidyGame::Yukon => in1 &= !0x70,
                _ => in1 &= !0x80,
            }
        }
        self.hw.in1 = in1;

        // IN2 (start & extra buttons).
        self.hw.in2 = match self.hw.game {
            ExidyGame::Crossbow | ExidyGame::Cheyenne => {
                if start {
                    0xFE
                } else {
                    0xFF
                }
            }
            ExidyGame::TopSecret => {
                let b2 =
                    pad0.has(ArcadePad::BTN2) || input.triggers[0][0] >= 64 || input.pointer.right;
                u8::from(b2)
            }
            ExidyGame::Showdown | ExidyGame::Yukon => {
                let mut v = 0u8;
                if start {
                    v |= 0x01;
                }
                if pad0.has(ArcadePad::BTN2) {
                    v |= 0x02;
                }
                if pad0.has(ArcadePad::BTN3) {
                    v |= 0x04;
                }
                if pad0.has(ArcadePad::BTN4) {
                    v |= 0x08;
                }
                if pad0.has(ArcadePad::BTN5) {
                    v |= 0x10;
                }
                if pad0.has(ArcadePad::BTN6) {
                    v |= 0x20;
                }
                v
            }
            _ => u8::from(start),
        };

        // IN4 (Top Secret weapons + start, active-low).
        if self.hw.game == ExidyGame::TopSecret {
            let mut in4 = 0xFFu8;
            if pad0.has(ArcadePad::BTN3) {
                in4 &= !0x01;
            }
            if pad0.has(ArcadePad::BTN4) {
                in4 &= !0x02;
            }
            if pad0.has(ArcadePad::BTN5) {
                in4 &= !0x04;
            }
            if pad0.has(ArcadePad::BTN6) {
                in4 &= !0x08;
            }
            if start {
                in4 &= !0x80;
            }
            self.hw.in4 = in4;
        }

        // IN3 (coins active-low in bits 0..1; bit 2 = 0 on Crackshot/ClayPigeon/Chiller/TopSecret/HitNMiss/WhoDunit/Showdown/Yukon).
        let bit2_low = matches!(
            self.hw.game,
            ExidyGame::Crackshot
                | ExidyGame::ClayPigeon
                | ExidyGame::Chiller
                | ExidyGame::TopSecret
                | ExidyGame::HitNMiss
                | ExidyGame::WhoDunit
                | ExidyGame::Showdown
                | ExidyGame::Yukon
        );
        let mut in3 = if bit2_low { 0xFBu8 } else { 0xFFu8 };
        let mut coins = 0u8;
        if pad0.has(ArcadePad::COIN) {
            in3 &= !0x01;
            coins |= 0x01;
        }
        if input.pads[1].has(ArcadePad::COIN) {
            in3 &= !0x02;
            coins |= 0x02;
        }
        // Rising edge on coin press triggers Main CPU IRQ.
        if (coins & !self.prev_coins) != 0 {
            self.hw.main_irq = true;
        }
        self.prev_coins = coins;
        self.hw.in3 = in3;
    }

    fn render_and_check_scanline(&mut self, y: u16, render_video: bool) {
        let vis_h = i32::from(self.vis_h);
        let yi = i32::from(y);
        let scroll = if self.hw.game == ExidyGame::TopSecret {
            i32::from(self.hw.topsecex_yscroll)
        } else {
            0
        };
        let mut sy = yi + scroll;
        if sy >= vis_h {
            sy -= vis_h;
        }
        let vram_row = &self.hw.vram[(sy as usize) * 512..(sy as usize) * 512 + 320];
        self.line_pens.copy_from_slice(vram_row);

        let check_collision = self.hw.game != ExidyGame::TopSecret;
        let pal_bank = usize::from(self.hw.palettebank_vis & 1);
        let pal_bytes = &self.hw.paletteram[pal_bank * 512..pal_bank * 512 + 512];

        // Draw overlapping sprites back-to-front (39 down to 0) on this scanline.
        let mut coll_x: Option<i32> = None;
        for i in (0..SPRITE_COUNT).rev() {
            let s = &self.hw.spriteram[i * 4..i * 4 + 4];
            let yoffs = i32::from(!s[0]) + 1;
            let dy = yoffs - yi;
            if !(0..16).contains(&dy) {
                continue;
            }
            let image = usize::from(!s[3] & 0x3F);
            let mut xoffs = i32::from((!((u16::from(s[1]) << 8) | u16::from(s[2]))) & 0x1FF);
            if xoffs >= 0x1FF - 16 {
                xoffs -= 0x1FF;
            }
            let img_row = &self.hw.imageram
                [image * 128 + (dy as usize) * 8..image * 128 + (dy as usize) * 8 + 8];
            let mut currx = xoffs;
            for &ipixel in img_row {
                let left = ipixel & 0xF0;
                if left != 0 && (0..320).contains(&currx) {
                    let cx = currx as usize;
                    let pen = left | (vram_row[cx] & 0x0F);
                    self.line_pens[cx] = pen;
                    if check_collision
                        && coll_x.is_none()
                        && (pal_bytes[usize::from(pen) * 2] & 0x80) != 0
                    {
                        coll_x = Some(currx);
                    }
                }
                currx += 1;

                let right = (ipixel << 4) & 0xF0;
                if right != 0 && (0..320).contains(&currx) {
                    let cx = currx as usize;
                    let pen = right | (vram_row[cx] & 0x0F);
                    self.line_pens[cx] = pen;
                    if check_collision
                        && coll_x.is_none()
                        && (pal_bytes[usize::from(pen) * 2] & 0x80) != 0
                    {
                        coll_x = Some(currx);
                    }
                }
                currx += 1;
            }
        }

        // Handle collision FIRQ (when firq_select == false).
        if let Some(cx) = coll_x {
            if !self.hw.firq_select && self.hw.firq_enable {
                self.hw.firq_beam = true;
                self.hw.update_firq();
            }
            let rounded = ((cx + 1) / 2) as u8;
            self.hw.latched_x = rounded.wrapping_add(3) ^ 2;
        }

        // Handle light-gun beam FIRQ (12 scanlines centered on beamy).
        if check_collision {
            let beamx = ((i32::from(self.hw.an0) * 320) >> 8).clamp(0, 319);
            let beamy = ((i32::from(self.hw.an1) * vis_h) >> 8).clamp(0, vis_h - 1);
            if yi >= beamy - 6 && yi < beamy + 6 {
                if self.hw.firq_select && self.hw.firq_enable {
                    self.hw.firq_beam = true;
                    self.hw.update_firq();
                }
                let rounded = ((beamx + 1) / 2) as u8;
                self.hw.latched_x = rounded.wrapping_add(3) ^ 2;
            }
        }

        if render_video {
            let pal_rgba = &self.hw.palette_rgba[pal_bank * 256..pal_bank * 256 + 256];
            let row_off = usize::from(y) * (SCREEN_W as usize) * 4;
            let row = &mut self.fb.rgba_mut()[row_off..row_off + (SCREEN_W as usize) * 4];
            let dst = row.as_chunks_mut::<4>().0;
            for (px, &pen) in dst.iter_mut().zip(self.line_pens.iter()) {
                *px = pal_rgba[usize::from(pen)];
            }
        }
    }
}

/// Constructs an Exidy 440 driver from a loaded ROM set.
///
/// # Errors
/// Returns an error if the required `"maincpu"` region is missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let main_rom = rom_set
        .region("maincpu")
        .ok_or_else(|| "exidy440: missing maincpu region".to_string())?
        .to_vec();
    let audio_rom = rom_set.region("audiocpu").map_or_else(Vec::new, <[u8]>::to_vec);
    let samples = rom_set.region("samples").map_or_else(Vec::new, <[u8]>::to_vec);

    let game = match rom_set.desc.shortname {
        "crossbow" => ExidyGame::Crossbow,
        "cheyenne" => ExidyGame::Cheyenne,
        "combat" | "catch22" => ExidyGame::Combat,
        "cracksht" => ExidyGame::Crackshot,
        "claypign" => ExidyGame::ClayPigeon,
        "chiller" => ExidyGame::Chiller,
        "topsecex" => ExidyGame::TopSecret,
        "hitnmiss" | "hitnmiss2" => ExidyGame::HitNMiss,
        "whodunit" | "whodunit8" => ExidyGame::WhoDunit,
        "showdown" => ExidyGame::Showdown,
        "yukon" | "yukon1" => ExidyGame::Yukon,
        _ => ExidyGame::Crossbow,
    };

    let vis_h = if game == ExidyGame::TopSecret { 236 } else { 240 };

    let hw = ExidyMainHw {
        game,
        main_rom,
        imageram: vec![0; 0x2000],
        spriteram: [0; 0xA0],
        stackram: vec![0; 0x960],
        workram: vec![0; 0x1000],
        eerom: vec![0; EEROM_BYTES],
        vram: vec![0; VRAM_BYTES],
        paletteram: vec![0; 1024],
        palette_rgba: vec![[0, 0, 0, 0xFF]; 512],
        scanline_reg: 0,
        bank: 0,
        firq_enable: false,
        firq_select: false,
        palettebank_io: 0,
        palettebank_vis: 0,
        firq_vblank: false,
        firq_beam: false,
        latched_x: 0,
        vpos: 0,
        topsecex_yscroll: 0,
        main_irq: false,
        main_firq: false,
        showdown_bank_select: 0,
        showdown_bank_offset: 0,
        sound_cmd_latch: 0,
        audio_hw: ExidyAudioHw::new(audio_rom, samples),
        in0_base: 0,
        in1: 0xFF,
        in2: 0xFF,
        in3: 0xFF,
        in4: 0xFF,
        an0: 0x80,
        an1: 0x80,
    };

    let mut drv = Exidy440Driver {
        rom_set: rom_set.desc,
        main_cpu: M6809::new(),
        audio_cpu: M6809::new(),
        hw,
        fb: Framebuffer::new(SCREEN_W, u32::from(vis_h)),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        config: *config,
        vis_h,
        gun_pos: [0.5, 0.5],
        dial_pos: 0.0,
        prev_coins: 0,
        main_rem: 0,
        audio_rem: 0,
        audio_sample_acc: 0,
        audio_buf: Vec::with_capacity(2048),
        line_pens: [0; 320],
    };
    drv.reset();
    Ok(Box::new(drv))
}

impl ArcadeDriver for Exidy440Driver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.rom_set
    }

    fn hardware_summary(&self) -> String {
        format!(
            "Exidy 440: Dual MC6809 (1.62/3.24 MHz), MC6844 + 4x CVSD, 320x{} @ 60 Hz",
            self.vis_h
        )
    }

    fn reset(&mut self) {
        self.hw.imageram.fill(0);
        self.hw.spriteram = [0; 0xA0];
        self.hw.stackram.fill(0);
        self.hw.workram.fill(0);
        self.hw.vram.fill(0);
        self.hw.paletteram.fill(0);
        self.hw.palette_rgba.fill([0, 0, 0, 0xFF]);
        self.hw.scanline_reg = 0;
        self.hw.bank = 0;
        self.hw.firq_enable = false;
        self.hw.firq_select = false;
        self.hw.palettebank_io = 0;
        self.hw.palettebank_vis = 0;
        self.hw.firq_vblank = false;
        self.hw.firq_beam = false;
        self.hw.latched_x = 0;
        self.hw.vpos = 0;
        self.hw.topsecex_yscroll = 0;
        self.hw.main_irq = false;
        self.hw.main_firq = false;
        self.hw.showdown_bank_select = 0;
        self.hw.showdown_bank_offset = 0;
        self.hw.sound_cmd_latch = 0;
        self.hw.audio_hw.reset();
        self.main_cpu.reset(&mut self.hw);
        self.audio_cpu.reset(&mut self.hw.audio_hw);
        self.gun_pos = [0.5, 0.5];
        self.dial_pos = 0.0;
        self.prev_coins = 0;
        self.main_rem = 0;
        self.audio_rem = 0;
        self.audio_sample_acc = 0;
        self.audio_buf.clear();
        self.mixer.reset();
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);

        let speed_pct = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        let main_per_line = ((u64::from(MAIN_CYCLES_PER_LINE) * speed_pct) / 100) as i32;
        let audio_per_line = AUDIO_CYCLES_PER_LINE as i32;

        self.audio_buf.clear();

        for y in 0..TOTAL_LINES {
            self.hw.vpos = y;

            if y < self.vis_h {
                self.render_and_check_scanline(y, render_video);
            } else if y == self.vis_h {
                // Start of VBlank: Main FIRQ + Audio VSync IRQ.
                self.hw.firq_vblank = true;
                self.hw.update_firq();
                self.hw.audio_hw.irq = true;
            }

            // Step Main MC6809E for one scanline.
            self.main_rem += main_per_line;
            while self.main_rem > 0 {
                self.main_cpu.set_irq(self.hw.main_irq);
                self.main_cpu.set_firq(self.hw.main_firq);
                let used = self.main_cpu.step(&mut self.hw);
                self.main_rem -= used.max(1) as i32;
            }

            // Step Audio MC6809 + 4-ch CVSD for one scanline.
            self.audio_rem += audio_per_line;
            while self.audio_rem > 0 {
                self.audio_cpu.set_irq(self.hw.audio_hw.irq);
                self.audio_cpu.set_firq(self.hw.audio_hw.firq);
                let used = self.audio_cpu.step(&mut self.hw.audio_hw).max(1);
                self.audio_rem -= used as i32;
                self.audio_sample_acc += used;
                while self.audio_sample_acc >= AUDIO_CYC_PER_SAMPLE {
                    self.audio_sample_acc -= AUDIO_CYC_PER_SAMPLE;
                    let (l, r) = self.hw.audio_hw.step_sample();
                    if render_audio {
                        self.audio_buf.push(l);
                        self.audio_buf.push(r);
                    }
                }
            }
        }

        if render_audio {
            self.mixer.begin_frame(SAMPLES_PER_FRAME);
            if !self.audio_buf.is_empty() {
                self.mixer.mix_resampled_stereo(&self.audio_buf, 256);
            }
            self.mixer.finish_frame(false);
        }
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SCREEN_W, height: u32::from(self.vis_h), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn fast_boot_frames(&self) -> usize {
        120
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.hw.eerom)
    }

    fn load_nvram(&mut self, data: &[u8]) {
        let len = data.len().min(self.hw.eerom.len());
        self.hw.eerom[..len].copy_from_slice(&data[..len]);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.hw.workram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"E440", 1, |io, _v| {
            self.main_cpu.state(io);
            self.audio_cpu.state(io);
            self.hw.game.state(io);
            self.hw.imageram.state(io);
            self.hw.spriteram.state(io);
            self.hw.stackram.state(io);
            self.hw.workram.state(io);
            self.hw.eerom.state(io);
            self.hw.vram.state(io);
            self.hw.paletteram.state(io);
            self.hw.scanline_reg.state(io);
            self.hw.bank.state(io);
            self.hw.firq_enable.state(io);
            self.hw.firq_select.state(io);
            self.hw.palettebank_io.state(io);
            self.hw.palettebank_vis.state(io);
            self.hw.firq_vblank.state(io);
            self.hw.firq_beam.state(io);
            self.hw.latched_x.state(io);
            self.hw.vpos.state(io);
            self.hw.topsecex_yscroll.state(io);
            self.hw.main_irq.state(io);
            self.hw.main_firq.state(io);
            self.hw.showdown_bank_select.state(io);
            self.hw.showdown_bank_offset.state(io);
            self.hw.sound_cmd_latch.state(io);
            self.hw.audio_hw.ram.state(io);
            for c in &mut self.hw.audio_hw.ch {
                c.state(io);
            }
            for d in &mut self.hw.audio_hw.cvsd {
                d.state(io);
            }
            self.hw.audio_hw.priority.state(io);
            self.hw.audio_hw.interrupt.state(io);
            self.hw.audio_hw.chain.state(io);
            self.hw.audio_hw.banks.state(io);
            self.hw.audio_hw.volume.state(io);
            self.hw.audio_hw.sound_command.state(io);
            self.hw.audio_hw.sound_command_ack.state(io);
            self.hw.audio_hw.irq.state(io);
            self.hw.audio_hw.firq.state(io);
            self.gun_pos[0].state(io);
            self.gun_pos[1].state(io);
            self.dial_pos.state(io);
            self.prev_coins.state(io);
            self.main_rem.state(io);
            self.audio_rem.state(io);
            self.audio_sample_acc.state(io);
            self.mixer.state(io);
            if io.loading() {
                self.hw.imageram.resize(0x2000, 0);
                self.hw.stackram.resize(0x960, 0);
                self.hw.workram.resize(0x1000, 0);
                self.hw.eerom.resize(EEROM_BYTES, 0);
                self.hw.vram.resize(VRAM_BYTES, 0);
                self.hw.paletteram.resize(1024, 0);
                self.hw.palette_rgba.resize(512, [0, 0, 0, 0xFF]);
                self.hw.rebuild_palette();
                self.audio_buf.clear();
            }
        });
    }
}

/// Re-exports for `midway/mod.rs` registration.
pub const EXIDY_ID: &str = DRIVER_ID;
/// Re-exports for `midway/mod.rs` registration.
pub const EXIDY_NAME: &str = FAMILY_NAME;
/// Re-exports for `midway/mod.rs` registration.
pub const EXIDY_SETS: &[&RomSetDesc] = ROM_SETS;
