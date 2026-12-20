//! Sega System 32 and Sega System Multi 32 arcade board driver (`sega_s32`).
//!
//! Hardware summary (from audited MAME `mame0289`: `sega/segas32.cpp`, `sega/segas32_v.cpp`,
//! `sega/segas32_m.cpp`, `sega/segas32.h`, `sega/315_5296.cpp`, `sega/s32comm.cpp`, all
//! `BSD-3-Clause`):
//! - **System 32**:
//!   - Main CPU: NEC V60 (`Model::V60`) @ 16.108 MHz (`32.2159 MHz / 2`), 24-bit address bus.
//!   - Sound CPU: Zilog Z80 @ 8.054 MHz (`32.2159 MHz / 4`), 8 KiB shared RAM (`0xE000..=0xFFFF`),
//!     8 KiB banked sound ROM window (`0xA000..=0xBFFF`), 3-vector sound IRQ controller.
//!   - Audio: Dual Yamaha YM3438 (`forge-ym2612` CMOS variant) @ 8.054 MHz + Ricoh RF5C68 /
//!     Sega 315-5476A 8-channel 8-bit sign-magnitude stereo PCM @ 12.5 MHz (`50 MHz / 4`) with
//!     64 KiB wave RAM (initialized to `0xFF`).
//!   - I/O: Sega 315-5296 I/O chip (`0xC00000`), 93C46 16-bit serial EEPROM, optional MSM6253
//!     4-channel ADC (837-7536), optional i8255 PPI (837-7968), optional triple uPD4701A
//!     trackball counters (837-8685).
//! - **System Multi 32**:
//!   - Main CPU: NEC V70 (`Model::V70`) @ 20.000 MHz (`40 MHz / 2`), 24-bit address mask.
//!   - Sound CPU: Zilog Z80 @ 8.000 MHz (`32 MHz / 4`).
//!   - Audio: Single Yamaha YM3438 @ 8.000 MHz + Sega MultiPCM (YMW258-F / `forge-multipcm`)
//!     @ 10.000 MHz with dual 512 KiB ROM bank windows (`multipcm_bank_w` / `scross_bank_w`).
//!   - I/O: Dual Sega 315-5296 I/O chips (`0xC00000`, `0xC80000`), 93C46 16-bit EEPROM on chip 1,
//!     banked MSM6253 ADC (`orunners`, `scross`), or 6-player i8255 PPI (`harddunk`).
//! - **Video**: System 32 VDP (`segas32_video.rs`), `320x224` / `416x224` @ 60.0 Hz.
#![forbid(unsafe_code)]

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{DOUBLE, MULTI_PCM, RF5C68, YM3438, half, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_multipcm::{MultiPcm, NATIVE_SAMPLE_RATE as MULTIPCM_RATE};
use forge_state::{StateIo, Stateful};
use forge_v30::{Bus as V30Bus, V30};
use forge_v60::{Bus as V60Bus, Model as V60Model, V60};
use forge_ym2612::{CLOCKS_PER_SAMPLE as YM_CLOCKS_PER_SAMPLE, Ym2612};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::drive::{Drive, LowHigh, Shifter};
use crate::{ArcadeDriver, ArcadePad, ControlHint, DriverConfig, FrameInput, VideoFrame, z80};

use super::segas32_roms::{
    MainRomMirror, S32ControlScheme, S32GameConfig, S32Link, S32Protection, SoundRomMirror,
    SpriteRomLayout, game_config, link_program,
};
use super::segas32_video::{S32Video, SCREEN_HEIGHT};

const STATE_TAG: [u8; 4] = *b"S320";
const STATE_VERSION: u32 = 3;

const S32_MAIN_CLOCK_HZ: u64 = 16_107_950; // 32.2159 MHz / 2
const S32_Z80_CLOCK_HZ: u64 = 8_053_975; // 32.2159 MHz / 4
const S32_V25_CLOCK_HZ: u64 = 10_000_000; // V25 protection MCU (ga2, arabfgt)
const M32_MAIN_CLOCK_HZ: u64 = 20_000_000; // 40 MHz / 2
const M32_Z80_CLOCK_HZ: u64 = 8_000_000; // 32 MHz / 4
const RF5C68_CLOCK_HZ: f64 = 12_500_000.0; // 50 MHz / 4
const RF5C68_NATIVE_RATE: f64 = RF5C68_CLOCK_HZ / 384.0;
const SAMPLES_PER_FRAME: usize = 735; // 44,100 / 60 Hz
const TOTAL_LINES: u32 = 262;
const VBLANK_START_LINE: u32 = 224;

// VBLANKs a link board master waits before it finds its ring (`s32comm.cpp`: 58 fps * 4 s).
const LINK_MASTER_WAIT: u16 = 0xE8;
const MAIN_IRQ_VBSTART: u8 = 0;
const MAIN_IRQ_VBSTOP: u8 = 1;
const MAIN_IRQ_SOUND: u8 = 2;
const MAIN_IRQ_TIMER0: u8 = 3;
const MAIN_IRQ_TIMER1: u8 = 4;

const SOUND_IRQ_YM3438: u8 = 0;
const SOUND_IRQ_V60: u8 = 1;

// ============================================================================
// Compact 93C46 (64 x 16-bit) Microwire serial EEPROM
// ============================================================================

#[derive(Clone)]
struct Eeprom93c46 {
    words: [u16; 64],
    /// The words as bytes, high byte first, for `ArcadeDriver::nvram` (not saved: kept from `words`).
    bytes: [u8; 128],
    cs: bool,
    clk: bool,
    writable: bool,
    phase: u8,
    bits: u16,
    bit_count: u8,
    opcode: u8,
    addr: u8,
    shift_out: u16,
    out_bits: u8,
    do_pin: bool,
}

impl Eeprom93c46 {
    fn sync_bytes(&mut self) {
        for (b, w) in self.bytes.as_chunks_mut::<2>().0.iter_mut().zip(self.words) {
            *b = w.to_be_bytes();
        }
    }

    fn new(default_bytes: Option<&[u8]>) -> Self {
        let mut words = [0xFFFFu16; 64];
        if let Some(src) = default_bytes {
            for (i, chunk) in src.as_chunks::<2>().0.iter().take(64).enumerate() {
                words[i] = u16::from_be_bytes([chunk[0], chunk[1]]);
            }
        }
        let mut e = Self {
            words,
            bytes: [0; 128],
            cs: false,
            clk: false,
            writable: false,
            phase: 0,
            bits: 0,
            bit_count: 0,
            opcode: 0,
            addr: 0,
            shift_out: 0,
            out_bits: 0,
            do_pin: true,
        };
        e.sync_bytes();
        e
    }

    fn write_pins(&mut self, cs: bool, clk: bool, di: bool) {
        let rise = clk && !self.clk;
        self.clk = clk;
        if !cs {
            self.cs = false;
            self.phase = 0;
            self.bit_count = 0;
            self.bits = 0;
            self.out_bits = 0;
            self.do_pin = true;
            return;
        }
        self.cs = true;
        if !rise {
            return;
        }
        match self.phase {
            0 => {
                if di {
                    self.phase = 1;
                    self.bits = 0;
                    self.bit_count = 0;
                }
            }
            1 => {
                self.bits = (self.bits << 1) | u16::from(di);
                self.bit_count += 1;
                if self.bit_count == 8 {
                    self.opcode = ((self.bits >> 6) & 3) as u8;
                    self.addr = (self.bits & 0x3F) as u8;
                    match self.opcode {
                        2 => {
                            self.shift_out = self.words[usize::from(self.addr)];
                            self.out_bits = 16;
                            self.do_pin = false;
                            self.phase = 3;
                        }
                        1 => {
                            self.bits = 0;
                            self.bit_count = 0;
                            self.phase = 2;
                        }
                        3 => {
                            if self.writable {
                                self.words[usize::from(self.addr)] = 0xFFFF;
                                self.sync_bytes();
                            }
                            self.do_pin = true;
                            self.phase = 0;
                        }
                        0 => {
                            match (self.addr >> 4) & 3 {
                                0 => self.writable = false,
                                3 => self.writable = true,
                                2 => {
                                    if self.writable {
                                        self.words.fill(0xFFFF);
                                        self.sync_bytes();
                                    }
                                }
                                1 => {
                                    self.bits = 0;
                                    self.bit_count = 0;
                                    self.phase = 4;
                                }
                                _ => {}
                            }
                            if self.phase != 4 {
                                self.do_pin = true;
                                self.phase = 0;
                            }
                        }
                        _ => {}
                    }
                }
            }
            2 | 4 => {
                self.bits = (self.bits << 1) | u16::from(di);
                self.bit_count += 1;
                if self.bit_count == 16 {
                    if self.writable {
                        if self.phase == 2 {
                            self.words[usize::from(self.addr)] = self.bits;
                            self.sync_bytes();
                        } else {
                            self.words.fill(self.bits);
                            self.sync_bytes();
                        }
                    }
                    self.do_pin = true;
                    self.phase = 0;
                }
            }
            3 => {
                if self.out_bits > 0 {
                    self.do_pin = (self.shift_out & 0x8000) != 0;
                    self.shift_out <<= 1;
                    self.out_bits -= 1;
                } else {
                    self.do_pin = true;
                    self.phase = 0;
                }
            }
            _ => self.phase = 0,
        }
    }

    fn load_bytes(&mut self, data: &[u8]) {
        for (i, chunk) in data.as_chunks::<2>().0.iter().take(64).enumerate() {
            self.words[i] = u16::from_be_bytes([chunk[0], chunk[1]]);
        }
        self.sync_bytes();
    }
}

impl Stateful for Eeprom93c46 {
    fn state(&mut self, io: &mut StateIo) {
        self.words.state(io);
        if io.loading() {
            self.sync_bytes();
        }
        self.cs.state(io);
        self.clk.state(io);
        self.writable.state(io);
        self.phase.state(io);
        self.bits.state(io);
        self.bit_count.state(io);
        self.opcode.state(io);
        self.addr.state(io);
        self.shift_out.state(io);
        self.out_bits.state(io);
        self.do_pin.state(io);
    }
}

// ============================================================================
// Sega 315-5296 I/O controller (audited MAME src/mame/sega/315_5296.cpp)
// ============================================================================

#[derive(Clone, Default)]
struct Sega315_5296 {
    port_out: [u8; 8],
    cnt: u8,
    dir: u8,
}

impl Sega315_5296 {
    fn reset(&mut self) {
        self.port_out = [0xFF; 8];
        self.cnt = 0xFF;
        self.dir = 0x00;
    }

    #[inline]
    fn read(&self, offset: usize, inputs: [u8; 8]) -> u8 {
        let off = offset & 0x0F;
        match off {
            0..=7 => {
                if (self.dir & (1 << off)) != 0 {
                    self.port_out[off]
                } else {
                    inputs[off]
                }
            }
            0x8 => b'S',
            0x9 => b'E',
            0xA => b'G',
            0xB => b'A',
            0xC | 0xE => self.cnt,
            0xD | 0xF => self.dir,
            _ => 0xFF,
        }
    }
}

impl Stateful for Sega315_5296 {
    fn state(&mut self, io: &mut StateIo) {
        self.port_out.state(io);
        self.cnt.state(io);
        self.dir.state(io);
    }
}

// ============================================================================
// Ricoh RF5C68 / Sega 315-5476A 8-channel stereo PCM (System 32)
// ============================================================================

#[derive(Clone, Copy, Default)]
struct Rf5c68Channel {
    enable: bool,
    env: u8,
    pan: u8,
    step: u16,
    loop_st: u16,
    start: u8,
    addr: u32,
}

impl Stateful for Rf5c68Channel {
    fn state(&mut self, io: &mut StateIo) {
        self.enable.state(io);
        self.env.state(io);
        self.pan.state(io);
        self.step.state(io);
        self.loop_st.state(io);
        self.start.state(io);
        self.addr.state(io);
    }
}

#[derive(Clone)]
struct Rf5c68 {
    wave_ram: Vec<u8>,
    channels: [Rf5c68Channel; 8],
    cbank: u8,
    wbank: u8,
    enable: bool,
}

impl Rf5c68 {
    fn new() -> Self {
        Self {
            // MT04531: System 32 sound RAM must power on filled with 0xFF.
            wave_ram: vec![0xFFu8; 0x1_0000],
            channels: [Rf5c68Channel::default(); 8],
            cbank: 0,
            wbank: 0,
            enable: false,
        }
    }

    fn reset(&mut self) {
        self.wave_ram.fill(0xFF);
        self.channels = [Rf5c68Channel::default(); 8];
        self.cbank = 0;
        self.wbank = 0;
        self.enable = false;
    }

    fn read(&self, offset: u16) -> u8 {
        if offset >= 0x1000 {
            let addr = (usize::from(self.wbank) << 12) | usize::from(offset & 0x0FFF);
            return self.wave_ram[addr];
        }
        if (0x0010..=0x001F).contains(&offset) {
            let ch = usize::from((offset - 0x0010) >> 1);
            let cur = (self.channels[ch].addr >> 11) as u16;
            if (offset & 1) == 0 { (cur & 0xFF) as u8 } else { (cur >> 8) as u8 }
        } else {
            0xFF
        }
    }

    fn write(&mut self, offset: u16, data: u8) {
        if offset >= 0x1000 {
            let addr = (usize::from(self.wbank) << 12) | usize::from(offset & 0x0FFF);
            self.wave_ram[addr] = data;
            return;
        }
        let ch = &mut self.channels[usize::from(self.cbank & 7)];
        match offset {
            0x0000 => ch.env = data,
            0x0001 => ch.pan = data,
            0x0002 => ch.step = (ch.step & 0xFF00) | u16::from(data),
            0x0003 => ch.step = (ch.step & 0x00FF) | (u16::from(data) << 8),
            0x0004 => ch.loop_st = (ch.loop_st & 0xFF00) | u16::from(data),
            0x0005 => ch.loop_st = (ch.loop_st & 0x00FF) | (u16::from(data) << 8),
            0x0006 => ch.start = data,
            0x0007 => {
                self.enable = (data & 0x80) != 0;
                if (data & 0x40) != 0 {
                    self.cbank = data & 0x07;
                } else {
                    self.wbank = data & 0x0F;
                }
            }
            0x0008 => {
                for (i, c) in self.channels.iter_mut().enumerate() {
                    let on = (data & (1 << i)) == 0;
                    if on && !c.enable {
                        c.addr = u32::from(c.start) << 19;
                    }
                    c.enable = on;
                }
            }
            _ => {}
        }
    }

    #[inline]
    fn step_sample(&mut self) -> (i16, i16) {
        if !self.enable {
            return (0, 0);
        }
        let mut left = 0i32;
        let mut right = 0i32;
        for ch in &mut self.channels {
            if !ch.enable {
                continue;
            }
            let mut idx = ((ch.addr >> 11) as usize) & 0xFFFF;
            let mut data = self.wave_ram[idx];
            if data == 0xFF {
                ch.addr = u32::from(ch.loop_st) << 11;
                idx = ((ch.addr >> 11) as usize) & 0xFFFF;
                data = self.wave_ram[idx];
                if data == 0xFF {
                    continue;
                }
            }
            let mag = i32::from(data & 0x7F);
            let sample = if (data & 0x80) != 0 { mag } else { -mag };
            let env = i32::from(ch.env);
            let lv = (env * i32::from(ch.pan & 0x0F)) >> 5;
            let rv = (env * i32::from(ch.pan >> 4)) >> 5;
            left += (sample * lv) >> 2;
            right += (sample * rv) >> 2;
            ch.addr = ch.addr.wrapping_add(u32::from(ch.step)) & 0x07FF_FFFF;
        }
        (left.clamp(-32768, 32767) as i16, right.clamp(-32768, 32767) as i16)
    }
}

impl Stateful for Rf5c68 {
    fn state(&mut self, io: &mut StateIo) {
        self.wave_ram.state(io);
        for ch in &mut self.channels {
            ch.state(io);
        }
        self.cbank.state(io);
        self.wbank.state(io);
        self.enable.state(io);
    }
}

// ============================================================================
// ROM assembly helpers (mirroring + 64-bit sprite lane interleaving)
// ============================================================================

fn mirror_main_rom(rom: &mut [u8], mirror: MainRomMirror) {
    if rom.len() < 0x20_0000 {
        return;
    }
    let tile_span = |buf: &mut [u8], base: usize, unit: usize, reps: usize| {
        for r in 1..reps {
            let dst = base + r * unit;
            if dst + unit <= buf.len() {
                buf.copy_within(base..base + unit, dst);
            }
        }
    };
    match mirror {
        MainRomMirror::Lo128x8 => tile_span(rom, 0x00_0000, 0x2_0000, 8),
        MainRomMirror::Lo128x4Pair => {
            tile_span(rom, 0x00_0000, 0x2_0000, 4);
            tile_span(rom, 0x08_0000, 0x2_0000, 4);
        }
        MainRomMirror::Lo128x4PairHi512x2 => {
            tile_span(rom, 0x00_0000, 0x2_0000, 4);
            tile_span(rom, 0x08_0000, 0x2_0000, 4);
            tile_span(rom, 0x10_0000, 0x8_0000, 2);
        }
        MainRomMirror::Lo128x4PairHi256x4 => {
            tile_span(rom, 0x00_0000, 0x2_0000, 4);
            tile_span(rom, 0x08_0000, 0x2_0000, 4);
            tile_span(rom, 0x10_0000, 0x4_0000, 4);
        }
        MainRomMirror::Lo128x8Hi512x2 => {
            tile_span(rom, 0x00_0000, 0x2_0000, 8);
            tile_span(rom, 0x10_0000, 0x8_0000, 2);
        }
        MainRomMirror::Lo256x2Pair => {
            tile_span(rom, 0x00_0000, 0x4_0000, 2);
            tile_span(rom, 0x08_0000, 0x4_0000, 2);
        }
        MainRomMirror::Lo512x2 => tile_span(rom, 0x00_0000, 0x8_0000, 2),
        MainRomMirror::Lo256x4 => tile_span(rom, 0x00_0000, 0x4_0000, 4),
        MainRomMirror::Full512x4 => tile_span(rom, 0x00_0000, 0x8_0000, 4),
        MainRomMirror::Flat => {}
    }
}

fn mirror_sound_rom(rom: &mut [u8], mirror: SoundRomMirror) {
    let tile_span = |buf: &mut [u8], base: usize, unit: usize, reps: usize| {
        for r in 1..reps {
            let dst = base + r * unit;
            if dst + unit <= buf.len() {
                buf.copy_within(base..base + unit, dst);
            }
        }
    };
    match mirror {
        SoundRomMirror::System32 { base_size, banks_512k_x2 } => {
            if base_size > 0 && base_size < 0x10_0000 && rom.len() >= 0x10_0000 {
                tile_span(rom, 0, base_size, 0x10_0000 / base_size);
            }
            if banks_512k_x2 && rom.len() >= 0x40_0000 {
                for bank in 1..4 {
                    tile_span(rom, bank * 0x10_0000, 0x8_0000, 2);
                }
            }
        }
        SoundRomMirror::Multi32 { base_size } => {
            if base_size > 0 && base_size < 0x8_0000 && rom.len() >= 0x8_0000 {
                tile_span(rom, 0, base_size, 0x8_0000 / base_size);
            }
        }
    }
}

fn assemble_sprite_rom(raw: &[u8], layout: SpriteRomLayout) -> Vec<u32> {
    match layout {
        SpriteRomLayout::Empty => Vec::new(),
        SpriteRomLayout::Load64Byte { chip_size } => {
            let total_bytes = chip_size * 8;
            if raw.len() < total_bytes {
                return vec![0xFFFF_FFFF; total_bytes / 4];
            }
            let mut out = vec![0u32; total_bytes / 4];
            for k in 0..chip_size {
                let w0 = u32::from_be_bytes([
                    raw[k],
                    raw[chip_size + k],
                    raw[chip_size * 2 + k],
                    raw[chip_size * 3 + k],
                ]);
                let w1 = u32::from_be_bytes([
                    raw[chip_size * 4 + k],
                    raw[chip_size * 5 + k],
                    raw[chip_size * 6 + k],
                    raw[chip_size * 7 + k],
                ]);
                out[k * 2] = w0;
                out[k * 2 + 1] = w1;
            }
            out
        }
        SpriteRomLayout::Load64Word { lo_size, hi_size } => {
            let total_bytes = if hi_size > 0 { 0x100_0000 } else { lo_size * 4 };
            let mut out = vec![0xFFFF_FFFFu32; total_bytes / 4];
            let assemble_half =
                |src_base: usize, chip_sz: usize, dst_word_base: usize, out: &mut [u32]| {
                    if src_base + chip_sz * 4 > raw.len() {
                        return;
                    }
                    let word_count = chip_sz / 2;
                    for k in 0..word_count {
                        let o0 = src_base + k * 2;
                        let o1 = src_base + chip_sz + k * 2;
                        let o2 = src_base + chip_sz * 2 + k * 2;
                        let o3 = src_base + chip_sz * 3 + k * 2;
                        out[dst_word_base + k * 2] =
                            u32::from_be_bytes([raw[o0], raw[o0 + 1], raw[o1], raw[o1 + 1]]);
                        out[dst_word_base + k * 2 + 1] =
                            u32::from_be_bytes([raw[o2], raw[o2 + 1], raw[o3], raw[o3 + 1]]);
                    }
                };
            assemble_half(0, lo_size, 0, &mut out);
            if hi_size > 0 {
                assemble_half(0x80_0000, hi_size, 0x20_0000, &mut out);
            }
            out
        }
    }
}

// ============================================================================
// Board state split from CPUs for zero-overhead V60 / Z80 Bus borrowing
// ============================================================================

struct S32Board {
    cfg: S32GameConfig,
    main_rom: Vec<u8>,
    sound_rom: Vec<u8>,
    pcm_rom: Vec<u8>,
    work_ram: Vec<u16>,
    z80_shared_ram: [u8; 0x2000],
    video: S32Video,

    // V60 IRQ controller (`0xD00000..=0xD0000F`)
    v60_irq_control: [u8; 16],
    v60_timer0_rem: i64,
    v60_timer1_rem: i64,

    // Sound IRQ controller & banking
    sound_irq_control: [u8; 4],
    sound_irq_input: u8,
    sound_bank: u16,
    sound_dummy: u8,
    sound_reset: bool,

    // Audio chips
    ym1: Ym2612,
    ym2: Ym2612,
    rf5c68: Rf5c68,
    multipcm: MultiPcm,
    ym_prev_irq: bool,

    // I/O chips, EEPROM, ADC, PPI, trackball, comms
    io_chip: [Sega315_5296; 2],
    eeprom: Eeprom93c46,
    /// MSM6253 shift register: loaded from a channel's latch when the game writes to that
    /// channel's address, read out one bit at a time on D7, MSB first (MAME `msm6253.cpp`).
    adc_shift: u8,
    analog_bank: u8,
    ppi_ctrl: u8,
    trackball_xy: [[i16; 2]; 3],
    trackball_latch: [[u16; 2]; 3],
    trackball_sel: [u8; 3],
    s32comm_ram: [u8; 0x1000],
    s32comm_cn: u8,
    s32comm_fg: u8,
    link: S32Link,
    link_timer: u16,
    // Shared RAM of a twin cabinet's two PCBs; the PCB that runs holds the box.
    dual_pcb_comms: Box<[u16; 0x800]>,
    // This board is the second PCB of a twin cabinet (reads 1 at `0x818000`).
    sub_pcb: bool,

    // Per-game protection state
    mcu_rom: Vec<u8>,
    mcu_op_rom: Vec<u8>,
    protram: [u16; 0x800],
    dpram: [u8; 0x800],
    arescue_dsp_io: [u16; 4],
    rng_state: u32,

    // Latched frame input values
    io_in: [[u8; 8]; 2],
    extra_in: [u8; 3],
    analog_in: [u8; 8],
    /// The Low/High gear lever of `radr` and `slipstrm`.
    gear: LowHigh,
    gun_x: [f32; 2],
    gun_y: [f32; 2],
}

impl S32Board {
    fn new(rom_set: &LoadedRomSet, cfg: S32GameConfig) -> Self {
        let mut main_rom = rom_set.region("maincpu").unwrap_or(&[]).to_vec();
        if main_rom.len() < 0x20_0000 {
            main_rom.resize(0x20_0000, 0);
        }
        mirror_main_rom(&mut main_rom, cfg.main_mirror);

        // Jurassic Park drive-board bypass ROM patch (`segas32.cpp:init_jpark`).
        if cfg.protection == S32Protection::JPark && main_rom.len() > 0xC15AC {
            main_rom[0xC15A8] = 0x70;
            main_rom[0xC15A9] = 0xCD;
            main_rom[0xC15AA] = 0xCD;
            main_rom[0xC15AB] = 0xD8;
        }

        let is_multi = cfg.board.is_multi32();
        let snd_min = if is_multi { 0x8_0000 } else { 0x40_0000 };
        let mut sound_rom = rom_set.region("soundcpu").unwrap_or(&[]).to_vec();
        if sound_rom.len() < snd_min {
            sound_rom.resize(snd_min, 0);
        }
        mirror_sound_rom(&mut sound_rom, cfg.sound_mirror);

        let pcm_rom = rom_set.region("sega").unwrap_or(&[]).to_vec();
        let tile_rom = rom_set.region("tiles").unwrap_or(&[]);
        let sprite_rom =
            assemble_sprite_rom(rom_set.region("sprites").unwrap_or(&[]), cfg.sprite_layout);

        let work_words = if is_multi { 0x1_0000 } else { 0x8000 };
        let eeprom = Eeprom93c46::new(rom_set.region("eeprom"));
        let mcu_rom = match cfg.protection {
            S32Protection::Ga2 | S32Protection::ArabFgt => rom_set
                .region("mcu")
                .filter(|r| r.len() >= 0x1_0000 && r.iter().any(|&b| b != 0 && b != 0xFF))
                .map(decrypt_v25_protrom)
                .unwrap_or_default(),
            _ => Vec::new(),
        };
        let mcu_op_rom = if mcu_rom.is_empty() {
            Vec::new()
        } else {
            let table = match cfg.protection {
                S32Protection::ArabFgt => &ARF_V25_OPCODE_TABLE,
                _ => &GA2_V25_OPCODE_TABLE,
            };
            mcu_rom.iter().map(|&b| table[usize::from(b)]).collect()
        };

        let mut b = Self {
            cfg,
            main_rom,
            sound_rom,
            pcm_rom,
            work_ram: vec![0u16; work_words],
            z80_shared_ram: [0u8; 0x2000],
            video: S32Video::new(is_multi, cfg.flip_y, tile_rom, sprite_rom),
            v60_irq_control: [0xFF; 16],
            v60_timer0_rem: 0,
            v60_timer1_rem: 0,
            sound_irq_control: [0; 4],
            sound_irq_input: 0,
            sound_bank: 0,
            sound_dummy: 0,
            sound_reset: false,
            ym1: Ym2612::new_ym3438(),
            ym2: Ym2612::new_ym3438(),
            rf5c68: Rf5c68::new(),
            multipcm: MultiPcm::new(),
            ym_prev_irq: false,
            io_chip: [Sega315_5296::default(), Sega315_5296::default()],
            eeprom,
            adc_shift: 0,
            analog_bank: 0,
            ppi_ctrl: 0x9B,
            trackball_xy: [[0; 2]; 3],
            trackball_latch: [[0; 2]; 3],
            trackball_sel: [0; 3],
            s32comm_ram: [0; 0x1000],
            s32comm_cn: 0,
            s32comm_fg: 0,
            link: S32Link::None,
            link_timer: 0,
            dual_pcb_comms: Box::new([0xFFFF; 0x800]),
            sub_pcb: false,
            mcu_rom,
            mcu_op_rom,
            protram: [0; 0x800],
            dpram: [0; 0x800],
            arescue_dsp_io: [0; 4],
            rng_state: 0x5E6A_3201,
            io_in: [[0xFF; 8]; 2],
            extra_in: [0xFF; 3],
            analog_in: [0x80, 0x00, 0x00, 0x80, 0x80, 0x00, 0x00, 0x00],
            gear: LowHigh::default(),
            gun_x: [0.5, 0.5],
            gun_y: [0.5, 0.5],
        };
        b.reset();
        b
    }

    fn reset(&mut self) {
        self.work_ram.fill(0);
        self.z80_shared_ram.fill(0);
        self.video.reset();
        self.v60_irq_control.fill(0xFF);
        self.v60_timer0_rem = 0;
        self.v60_timer1_rem = 0;
        self.sound_irq_control = [0; 4];
        self.sound_irq_input = 0;
        self.sound_bank = 0;
        self.sound_dummy = 0;
        self.sound_reset = false;
        self.ym1.reset();
        self.ym2.reset();
        self.rf5c68.reset();
        self.multipcm.reset();
        self.ym_prev_irq = false;
        self.io_chip[0].reset();
        self.io_chip[1].reset();
        self.adc_shift = 0;
        self.analog_bank = 0;
        self.ppi_ctrl = 0x9B;
        self.trackball_xy = [[0; 2]; 3];
        self.trackball_latch = [[0; 2]; 3];
        self.trackball_sel = [0; 3];
        self.s32comm_ram.fill(0);
        self.s32comm_cn = 0;
        self.s32comm_fg = 0;
        self.link_timer = 0;
        self.dual_pcb_comms.fill(if self.cfg.protection == S32Protection::F1En {
            0xFFFF
        } else {
            0
        });
        self.protram.fill(0);
        self.dpram.fill(0);
        self.seed_v25_dpram();
        self.arescue_dsp_io = [0; 4];
        self.rng_state = 0x5E6A_3201;
        self.gear.reset();
        self.gun_x = [0.5, 0.5];
        self.gun_y = [0.5, 0.5];
    }

    fn seed_v25_dpram(&mut self) {
        if !self.mcu_rom.is_empty() {
            return;
        }
        match self.cfg.protection {
            S32Protection::Ga2 => {
                let msg = b"wake up! GOLDEN AXE The Revenge of Death-Adder! ";
                // V25 MCU places the wakeup string at 0xA00100 (dpram byte offset 0x80)
                // and sprite protection table at 0xA00000 / 0xA00800.
                self.dpram[0x80..0x80 + msg.len()].copy_from_slice(msg);
                self.dpram[..msg.len()].copy_from_slice(msg);
                // Sprite protection reply table used by Golden Axe II (`segas32_m.cpp`).
                let spr_prot: [u8; 16] =
                    [0x0A, 0, 0xC5, 0, 0x11, 0, 0x11, 0, 0x18, 0, 0x18, 0, 0x1F, 0, 0xC6, 0];
                self.dpram[0x400..0x410].copy_from_slice(&spr_prot);
            }
            S32Protection::ArabFgt => {
                let msg = b"wake up! ARF!                                   ";
                self.dpram[..msg.len()].copy_from_slice(msg);
            }
            _ => {}
        }
    }

    #[inline]
    fn v60_pending_vector(&self) -> Option<u8> {
        let eff = self.v60_irq_control[7] & !self.v60_irq_control[6] & 0x1F;
        if eff == 0 {
            return None;
        }
        for (vec_idx, &vec) in self.v60_irq_control.iter().enumerate().take(5) {
            if (eff & (1 << vec_idx)) != 0 {
                // External maskable interrupt vectors map into SBT entries 0x40..=0xFF.
                return Some(if vec < 0x40 { vec + 0x40 } else { vec });
            }
        }
        None
    }

    #[inline]
    fn signal_v60_irq(&mut self, which: u8) {
        if which < 5 {
            self.v60_irq_control[7] |= 1 << which;
        }
    }

    #[inline]
    fn signal_sound_irq(&mut self, which: u8) {
        for i in 0..3 {
            if self.sound_irq_control[i] == which {
                self.sound_irq_input |= 1 << i;
            }
        }
    }

    #[inline]
    fn clear_sound_irq(&mut self, which: u8) {
        for i in 0..3 {
            if self.sound_irq_control[i] == which {
                self.sound_irq_input &= !(1 << i);
            }
        }
    }

    /// Routes a change of YM3438 #1's timer flag to the sound CPU's interrupt controller.
    #[inline]
    fn update_ym_irq(&mut self) {
        let irq_now = self.ym1.timer_flag();
        if irq_now != self.ym_prev_irq {
            self.ym_prev_irq = irq_now;
            if irq_now {
                self.signal_sound_irq(SOUND_IRQ_YM3438);
            } else {
                self.clear_sound_irq(SOUND_IRQ_YM3438);
            }
        }
    }

    #[inline]
    fn z80_pending_irq(&self) -> Option<u8> {
        let eff = self.sound_irq_input & !self.sound_irq_control[3] & 0x07;
        for v in 0..3u8 {
            if (eff & (1 << v)) != 0 {
                return Some(2 * v);
            }
        }
        None
    }

    /// Cycles until a V60 timer can expire (`u64::MAX`: none running).
    fn v60_timer_left(&self) -> u64 {
        [self.v60_timer0_rem, self.v60_timer1_rem]
            .into_iter()
            .filter(|&r| r > 0)
            .map(|r| r as u64)
            .min()
            .unwrap_or(u64::MAX)
    }

    /// Steps the V60 for `budget` cycles, ticking its timers after each instruction, and passes
    /// its wait loops short of the next timer event ([`V60::pass_wait`]). Returns the cycles run.
    fn run_v60(&mut self, cpu: &mut V60, budget: i64) -> u64 {
        let mut left = budget;
        while left > 0 {
            let pc = cpu.pc;
            let cyc = i64::from(cpu.step(self).max(1));
            left -= cyc;
            self.advance_v60_timers(cyc);
            if left > 0 && cpu.branched_back(pc) {
                let room = (left as u64).min(self.v60_timer_left()) as u32;
                let ran = i64::from(cpu.pass_wait(self, room));
                left -= ran;
                self.advance_v60_timers(ran);
            }
        }
        (budget - left.min(budget)) as u64
    }

    fn advance_v60_timers(&mut self, main_cycles: i64) {
        if self.v60_timer0_rem > 0 {
            self.v60_timer0_rem -= main_cycles;
            if self.v60_timer0_rem <= 0 {
                self.v60_timer0_rem = 0;
                self.signal_v60_irq(MAIN_IRQ_TIMER0);
            }
        }
        if self.v60_timer1_rem > 0 {
            self.v60_timer1_rem -= main_cycles;
            if self.v60_timer1_rem <= 0 {
                self.v60_timer1_rem = 0;
                self.signal_v60_irq(MAIN_IRQ_TIMER1);
            }
        }
    }

    /// One VBLANK of the link board with its ring closed on itself (one cabinet, its optical
    /// out cabled to its in): a master waits about four seconds of frames, then finds itself
    /// the only node (id 1 of 1) and copies its own ready frame into the ring buffer. A slave
    /// never hears a master and stays offline. Layout and timing from `s32comm.cpp`
    /// `comm_tick_14084`.
    fn link_vblank(&mut self) {
        if self.s32comm_cn == 0 || self.link == S32Link::None {
            return;
        }
        // Shared byte k sits at byte address 2k: count 0, id 1, mode 2, ready 3, status 4.
        let master = self.s32comm_ram[2 * 2] == 1;
        if self.s32comm_ram[2 * 4] != 1 {
            self.s32comm_ram[2 * 4] = 0;
            if !master {
                return;
            }
            if self.link_timer > 0 {
                self.link_timer -= 1;
                return;
            }
            self.s32comm_ram[2 * 4] = 1;
            self.s32comm_ram[2] = 1;
            self.s32comm_ram[0] = 1;
        }
        if self.s32comm_ram[2 * 3] != 0 {
            // Frame 0x480..0x500 of node 1 lands at 0x080..0x100.
            self.s32comm_ram.copy_within(2 * 0x480..2 * 0x500, 2 * 0x80);
        }
        self.s32comm_ram[2 * 3] = 0;
    }

    fn prot_vblank(&mut self) {
        match self.cfg.protection {
            S32Protection::DarkEdge => {
                self.work_ram[0xF072 / 2] = 0;
                self.work_ram[0xF082 / 2] = 0;
                let idx = 0xA12C / 2;
                let lo = (self.work_ram[idx] & 0xFF) as u8;
                if lo != 0 {
                    let next = lo - 1;
                    self.work_ram[idx] = (self.work_ram[idx] & 0xFF00) | u16::from(next);
                    if next == 0 {
                        let idx2 = 0xA12E / 2;
                        self.work_ram[idx2] = (self.work_ram[idx2] & 0xFF00) | 1;
                    }
                }
            }
            S32Protection::F1Lap => {
                self.work_ram[0xF7C6 / 2] &= 0xFF00;
                let idx = 0xEE80 / 2;
                if (self.work_ram[idx] >> 8) == 0xFF {
                    self.work_ram[idx] &= 0x00FF;
                }
            }
            _ => {}
        }
    }

    #[inline]
    fn next_rand(&mut self) -> u16 {
        let mut x = self.rng_state;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng_state = x;
        (x >> 16) as u16
    }

    fn write_io_chip(&mut self, which: usize, offset: usize, data: u8) {
        let off = offset & 0x0F;
        match off {
            0..=7 => {
                self.io_chip[which].port_out[off] = data;
                if which == 0 {
                    match off {
                        3 if !self.cfg.board.is_multi32() => {
                            // System 32 Port D drives 93C46 EEPROM (DI=7, CLK=6, CS=5).
                            self.eeprom.write_pins(
                                (data & 0x20) != 0,
                                (data & 0x40) != 0,
                                (data & 0x80) != 0,
                            );
                        }
                        7 => {
                            self.video.tilebank_external = data;
                        }
                        _ => {}
                    }
                } else if off == 7 && self.cfg.board.is_multi32() {
                    // Multi 32 io_chip_1 Port H drives 93C46 EEPROM (DI=7, CLK=6, CS=5).
                    self.eeprom.write_pins(
                        (data & 0x20) != 0,
                        (data & 0x40) != 0,
                        (data & 0x80) != 0,
                    );
                }
            }
            0xC | 0xE => {
                self.io_chip[which].cnt = data;
                // CNT1 (bit 4 of CNT in 315-5296: out_cnt1 = BIT(data, 4) or active low?
                // In MAME 315_5296.cpp: cnt1 = BIT(data, 4), cnt2 = BIT(data, 5), cnt0 = BIT(data, 6)?
                // Wait: in MAME 315_5296.cpp: m_out_cnt0(BIT(data, 0)), m_out_cnt1(BIT(data, 1)), m_out_cnt2(BIT(data, 2))!
                self.video.display_enable[which] = (data & 0x02) != 0;
                if which == 0 {
                    // out_cnt2 inverted drives Z80 RESET (active when bit 2 == 0).
                    self.sound_reset = (data & 0x04) == 0;
                }
            }
            0xD | 0xF => {
                self.io_chip[which].dir = data;
            }
            _ => {}
        }
    }

    /// The MSM6253 latch of channel `ch` (Multi-32 banks channels 2 and 3).
    fn adc_latch(&self, ch: usize) -> u8 {
        if self.cfg.board.is_multi32() && ch >= 2 {
            self.analog_in[usize::from(self.analog_bank & 1) * 4 + ch]
        } else {
            self.analog_in[ch]
        }
    }

    /// MSM6253 `D7` read: the shift register's top bit on D7, then a shift left with zero in.
    fn read_adc(&mut self) -> u8 {
        let msb = self.adc_shift & 0x80;
        self.adc_shift <<= 1;
        msb | 0x7F
    }

    fn read_ppi(&self, offset: usize) -> u8 {
        match offset & 3 {
            0 => self.extra_in[0],
            1 => self.extra_in[1],
            2 => self.extra_in[2],
            _ => self.ppi_ctrl,
        }
    }

    fn read_trackball(&mut self, which: usize, offset: usize) -> u8 {
        let w = which.min(2);
        match offset & 3 {
            0 => {
                self.trackball_latch[w][0] = self.trackball_xy[w][0] as u16;
                self.trackball_sel[w] = 0;
                (self.trackball_latch[w][0] & 0xFF) as u8
            }
            1 => ((self.trackball_latch[w][0] >> 8) & 0x0F) as u8,
            2 => {
                self.trackball_latch[w][1] = self.trackball_xy[w][1] as u16;
                (self.trackball_latch[w][1] & 0xFF) as u8
            }
            _ => ((self.trackball_latch[w][1] >> 8) & 0x0F) as u8,
        }
    }

    fn write_trackball(&mut self, which: usize, data: u8) {
        let w = which.min(2);
        if (data & 0x01) != 0 {
            self.trackball_xy[w][0] = 0;
        }
        if (data & 0x02) != 0 {
            self.trackball_xy[w][1] = 0;
        }
    }

    fn write_int_control(&mut self, offset: usize, data: u8) {
        let off = offset & 0x0F;
        match off {
            0..=5 => self.v60_irq_control[off] = data,
            6 => self.v60_irq_control[6] = data,
            7 => self.v60_irq_control[7] &= data,
            8 | 9 => {
                self.v60_irq_control[off] = data;
                let dur = u64::from(self.v60_irq_control[8])
                    | (u64::from(self.v60_irq_control[9] & 0x0F) << 8);
                if dur > 0 {
                    // System 32: `0x800 * dur` ticks at `xtal / 2` (which equals V60 clock on S32,
                    // and `16 MHz` vs `20 MHz` V70 on Multi 32).
                    let cyc = if self.cfg.board.is_multi32() {
                        (dur * 0x800 * 5) / 4
                    } else {
                        dur * 0x800
                    };
                    self.v60_timer0_rem = cyc as i64;
                }
            }
            10 | 11 => {
                self.v60_irq_control[off] = data;
                let dur = u64::from(self.v60_irq_control[10])
                    | (u64::from(self.v60_irq_control[11] & 0x0F) << 8);
                if dur > 0 {
                    // `0x100 * dur` ticks at `50 MHz / 16` = 3.125 MHz -> scaled to main CPU clock.
                    let main_clk = if self.cfg.board.is_multi32() {
                        M32_MAIN_CLOCK_HZ
                    } else {
                        S32_MAIN_CLOCK_HZ
                    };
                    let cyc = (u128::from(dur) * 0x100 * u128::from(main_clk)) / 3_125_000;
                    self.v60_timer1_rem = cyc.max(1) as i64;
                }
            }
            12..=15 => self.signal_sound_irq(SOUND_IRQ_V60),
            _ => {}
        }
    }

    fn latch_inputs(&mut self, input: &FrameInput, config: &DriverConfig) {
        let eeprom_do: u8 = if self.eeprom.do_pin { 0x80 } else { 0x00 };
        let mut dip_sw = 0x0Fu8; // SW1:1..4 active-low (1 = Off)
        if self.cfg.dip_cd_off {
            dip_sw &= !0x08; // SW1:4 = 0 (CD & Printer Off)
        }
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let p3 = input.pads[2];
        let p4 = input.pads[3];

        let pack_stick_btn = |pad: ArcadePad, num_btns: u8| -> u8 {
            let mut v = 0xFFu8;
            if num_btns >= 1 && pad.has(ArcadePad::BTN1) {
                v &= !0x01;
            }
            if num_btns >= 2 && pad.has(ArcadePad::BTN2) {
                v &= !0x02;
            }
            if num_btns >= 3 && pad.has(ArcadePad::BTN3) {
                v &= !0x04;
            }
            if num_btns >= 4 && pad.has(ArcadePad::BTN4) {
                v &= !0x08;
            }
            if pad.has(ArcadePad::DOWN) {
                v &= !0x10;
            }
            if pad.has(ArcadePad::UP) {
                v &= !0x20;
            }
            if pad.has(ArcadePad::RIGHT) {
                v &= !0x40;
            }
            if pad.has(ArcadePad::LEFT) {
                v &= !0x80;
            }
            v
        };

        let mut svc_a = 0xFFu8;
        if p1.has(ArcadePad::SERVICE) || input.service_active {
            svc_a &= !0x01;
        }
        if p1.has(ArcadePad::TEST) {
            svc_a &= !0x02;
        }
        if p1.has(ArcadePad::COIN) {
            svc_a &= !0x04;
        }
        if p2.has(ArcadePad::COIN) {
            svc_a &= !0x08;
        }
        if p1.has(ArcadePad::START) {
            svc_a &= !0x10;
        }
        if p2.has(ArcadePad::START) {
            svc_a &= !0x20;
        }

        let mut svc_b = 0xFFu8;
        if p2.has(ArcadePad::SERVICE) {
            svc_b &= !0x01;
        }
        if p2.has(ArcadePad::COIN) {
            svc_b &= !0x04;
        }
        if p2.has(ArcadePad::START) {
            svc_b &= !0x10;
        }

        let svc34_a = (0x70 | dip_sw) | eeprom_do;
        let svc34_b = 0x7F | eeprom_do;

        self.io_in = [[0xFF; 8]; 2];
        self.extra_in = [0xFF; 3];
        self.io_in[0][4] = svc_a;
        self.io_in[0][5] = svc34_a;
        self.io_in[1][4] = svc_b;
        self.io_in[1][5] = svc34_b;

        let sens = f32::from(config.analog_sensitivity_pct.clamp(25, 300)) / 100.0;

        match self.cfg.controls {
            S32ControlScheme::Standard2p => {
                self.io_in[0][0] = pack_stick_btn(p1, 3);
                self.io_in[0][1] = pack_stick_btn(p2, 3);
            }
            S32ControlScheme::BeatEmUp4p { us_coin_order } => {
                self.io_in[0][0] = pack_stick_btn(p1, 3);
                self.io_in[0][1] = pack_stick_btn(p2, 3);
                self.extra_in[0] = pack_stick_btn(p3, 3);
                self.extra_in[1] = pack_stick_btn(p4, 3);
                let mut e3 = 0xFFu8;
                if p3.has(ArcadePad::START) {
                    e3 &= !0x01;
                }
                if p4.has(ArcadePad::START) {
                    e3 &= !0x02;
                }
                if us_coin_order {
                    // US 4P cabinets swap Coin 1/2 to EXTRA3 bits 3/2 and Coin 3/4 to SERVICE12_A bits 3/2.
                    let mut sa = svc_a | 0x0C;
                    if p4.has(ArcadePad::COIN) {
                        sa &= !0x04;
                    }
                    if p3.has(ArcadePad::COIN) {
                        sa &= !0x08;
                    }
                    self.io_in[0][4] = sa;
                    if p2.has(ArcadePad::COIN) {
                        e3 &= !0x04;
                    }
                    if p1.has(ArcadePad::COIN) {
                        e3 &= !0x08;
                    }
                }
                self.extra_in[2] = e3;
            }
            S32ControlScheme::Fighter6Btn => {
                self.io_in[0][0] = pack_stick_btn(p1, 3);
                self.io_in[0][1] = pack_stick_btn(p2, 3);
                let mut e2 = 0xFFu8;
                if p2.has(ArcadePad::BTN4) {
                    e2 &= !0x01;
                }
                if p2.has(ArcadePad::BTN5) {
                    e2 &= !0x02;
                }
                if p2.has(ArcadePad::BTN6) {
                    e2 &= !0x04;
                }
                if p1.has(ArcadePad::BTN5) {
                    e2 &= !0x10;
                }
                if p1.has(ArcadePad::BTN4) {
                    e2 &= !0x20;
                }
                if p1.has(ArcadePad::BTN6) {
                    e2 &= !0x80;
                }
                self.extra_in[1] = e2;
            }
            S32ControlScheme::DarkEdge5Btn => {
                let pack_de = |pad: ArcadePad| -> u8 {
                    let mut v = pack_stick_btn(pad, 0);
                    if pad.has(ArcadePad::BTN1) {
                        v &= !0x02;
                    }
                    if pad.has(ArcadePad::BTN2) {
                        v &= !0x04;
                    }
                    v
                };
                self.io_in[0][0] = pack_de(p1);
                self.io_in[0][1] = pack_de(p2);
                let mut e2 = 0xFFu8;
                if p2.has(ArcadePad::BTN3) {
                    e2 &= !0x01;
                }
                if p2.has(ArcadePad::BTN4) {
                    e2 &= !0x02;
                }
                if p2.has(ArcadePad::BTN5) {
                    e2 &= !0x04;
                }
                if p1.has(ArcadePad::BTN4) {
                    e2 &= !0x10;
                }
                if p1.has(ArcadePad::BTN3) {
                    e2 &= !0x20;
                }
                if p1.has(ArcadePad::BTN5) {
                    e2 &= !0x80;
                }
                self.extra_in[1] = e2;
            }
            S32ControlScheme::Sports6p => {
                self.io_in[0][0] = pack_stick_btn(p1, 4);
                self.io_in[0][1] = pack_stick_btn(p2, 4);
                self.extra_in[0] = pack_stick_btn(p3, 4);
                self.io_in[1][0] = pack_stick_btn(p4, 4);
                let mut e3 = 0xFFu8;
                if p3.has(ArcadePad::START) {
                    e3 &= !0x01;
                }
                self.extra_in[2] = e3;
                let mut sb = svc_b | 0x30;
                if p4.has(ArcadePad::START) {
                    sb &= !0x10;
                }
                self.io_in[1][4] = sb;
            }
            S32ControlScheme::DrivingS32 { radm_buttons, toggle_gear } => {
                // The driving layout (`cab_board::drive`): wheel, gas, brake on ADC 0..2.
                let d = Drive::read(input, 0);
                self.analog_in[0] = d.steer_in(1, 255);
                self.analog_in[1] = d.gas;
                self.analog_in[2] = d.brake;
                let mut pa = 0xFFu8;
                if radm_buttons {
                    // Light and Wiper (`segas32.cpp` radm).
                    pa &= !(u8::from(d.extra[0]) << 1 | u8::from(d.extra[1]) << 2);
                } else if toggle_gear {
                    // A two-position Gear Change lever (`PORT_TOGGLE`).
                    self.gear.step(d);
                    pa &= !u8::from(self.gear.high());
                } else {
                    // Gear Up, Gear Down and (f1lap) Overtake.
                    pa &= !(u8::from(d.gear_up)
                        | u8::from(d.gear_down) << 1
                        | u8::from(d.extra[0]) << 2);
                }
                self.io_in[0][0] = pa;
            }
            S32ControlScheme::DrivingOutRunners => {
                // P1 on analog 0..2, P2 on analog 3 (steer) and banked 6..7 (gas/brake).
                let [d1, d2] = [Drive::read(input, 0), Drive::read(input, 1)];
                for (d, [steer, gas, brake]) in [(d1, [0, 1, 2]), (d2, [3, 6, 7])] {
                    self.analog_in[steer] = d.steer_in(1, 255);
                    self.analog_in[gas] = d.gas;
                    self.analog_in[brake] = d.brake;
                }
                // Shift up, shift down; DJ/music and ">>" (the "<<" button is not mapped).
                let shift = |d: Drive| !(u8::from(d.gear_up) | u8::from(d.gear_down) << 1);
                let music = |d: Drive| !(u8::from(d.extra[0]) | u8::from(d.extra[1]) << 2);
                self.io_in[0][0] = shift(d1);
                self.io_in[0][1] = music(d1);
                self.io_in[1][0] = shift(d2);
                self.io_in[1][1] = music(d2);
            }
            S32ControlScheme::DrivingStadiumCross => {
                // Reversed handlebar (`PORT_REVERSE`) and throttle; Brake is a switch.
                let [d1, d2] = [Drive::read(input, 0), Drive::read(input, 1)];
                self.analog_in[0] = d1.steer_in(255, 1);
                self.analog_in[1] = d1.gas;
                self.analog_in[2] = d2.steer_in(255, 1);
                self.analog_in[3] = d2.gas;
                // Attack (active low), Wheelie (active high), Brake (active low).
                let pack = |d: Drive| {
                    0xFD & !(u8::from(d.extra[0]) | u8::from(d.brake_on()) << 2)
                        | u8::from(d.extra[1]) << 1
                };
                self.io_in[0][0] = pack(d1);
                self.io_in[1][0] = pack(d2);
            }
            S32ControlScheme::LightGun2p { is_alien3 } => {
                // Both guns from the shared aim: X 0..=255, Y 1..=255 down the picture.
                let guns = [input.guns[0], input.guns[1]];
                for (p, g) in guns.iter().enumerate() {
                    self.gun_x[p] = g.norm_x();
                    self.gun_y[p] = g.norm_y();
                    self.analog_in[p * 2] = g.scale_x(0, 255) as u8;
                    self.analog_in[p * 2 + 1] = g.scale_y(1, 255) as u8;
                }

                let mut pa = 0xFFu8;
                if guns[0].fire {
                    pa &= !0x01;
                }
                if is_alien3 && guns[0].second {
                    pa &= !0x02;
                }
                let mut pb = 0xFFu8;
                if guns[1].fire {
                    pb &= !0x01;
                }
                if is_alien3 && guns[1].second {
                    pb &= !0x02;
                }
                self.io_in[0][0] = pa;
                self.io_in[0][1] = pb;
                if is_alien3 {
                    // Alien 3 swaps Coin 1 (bit 3) and Coin 2 (bit 2).
                    let mut sa = svc_a | 0x0C;
                    if p2.has(ArcadePad::COIN) {
                        sa &= !0x04;
                    }
                    if p1.has(ArcadePad::COIN) {
                        sa &= !0x08;
                    }
                    self.io_in[0][4] = sa;
                }
            }
            S32ControlScheme::Trackball3p => {
                // Pointer deltas + Left Stick / D-pad drive 3x uPD4701A trackballs (`TRACKX` reversed).
                let step_tb =
                    |xy: &mut [i16; 2], pad: ArcadePad, ax: [i16; 4], pdx: f32, pdy: f32| {
                        let mut dx = -pdx * 2.0;
                        let mut dy = pdy * 2.0;
                        if ax[0].abs() > 2500 {
                            dx -= (f32::from(ax[0]) / 32767.0) * 24.0 * sens;
                        } else if pad.has(ArcadePad::LEFT) {
                            dx += 16.0 * sens;
                        } else if pad.has(ArcadePad::RIGHT) {
                            dx -= 16.0 * sens;
                        }
                        if ax[1].abs() > 2500 {
                            dy -= (f32::from(ax[1]) / 32767.0) * 24.0 * sens;
                        } else if pad.has(ArcadePad::UP) {
                            dy -= 16.0 * sens;
                        } else if pad.has(ArcadePad::DOWN) {
                            dy += 16.0 * sens;
                        }
                        xy[0] = xy[0].wrapping_add(dx.round() as i16);
                        xy[1] = xy[1].wrapping_add(dy.round() as i16);
                    };
                step_tb(
                    &mut self.trackball_xy[0],
                    p1,
                    input.axes[0],
                    input.pointer.dx,
                    input.pointer.dy,
                );
                step_tb(&mut self.trackball_xy[1], p2, input.axes[1], 0.0, 0.0);
                step_tb(&mut self.trackball_xy[2], p3, input.axes[2], 0.0, 0.0);

                let mut pa = 0xFFu8;
                if p1.has(ArcadePad::BTN1) || input.pointer.left {
                    pa &= !0x01;
                }
                if p3.has(ArcadePad::BTN1) {
                    pa &= !0x04;
                }
                let mut pb = 0xFFu8;
                if p2.has(ArcadePad::BTN1) {
                    pb &= !0x01;
                }
                self.io_in[0][0] = pa;
                self.io_in[0][1] = pb;
                let mut sa = svc_a;
                if p3.has(ArcadePad::COIN) {
                    sa &= !0x40;
                }
                if p3.has(ArcadePad::START) {
                    sa &= !0x80;
                }
                self.io_in[0][4] = sa;
            }
            S32ControlScheme::DualStickTitleFight => {
                // Left stick = P1_A bits 4..7, Right stick / face buttons = P2_A bits 4..7.
                let pack_right = |pad: ArcadePad, ax: [i16; 4]| -> u8 {
                    let mut v = 0xFFu8;
                    if pad.has(ArcadePad::BTN2) || ax[3] < -12_000 {
                        v &= !0x10; // Right-stick Down
                    }
                    if pad.has(ArcadePad::BTN1) || ax[3] > 12_000 {
                        v &= !0x20; // Right-stick Up
                    }
                    if pad.has(ArcadePad::BTN4) || ax[2] > 12_000 {
                        v &= !0x40; // Right-stick Right
                    }
                    if pad.has(ArcadePad::BTN3) || ax[2] < -12_000 {
                        v &= !0x80; // Right-stick Left
                    }
                    v
                };
                self.io_in[0][0] = pack_stick_btn(p1, 0);
                self.io_in[0][1] = pack_right(p1, input.axes[0]);
                self.io_in[1][0] = pack_stick_btn(p2, 0);
                self.io_in[1][1] = pack_right(p2, input.axes[1]);
            }
            S32ControlScheme::FlightAirRescue => {
                self.analog_in[0] = Self::drive_steer(p1, input.axes[0][0], true); // X reversed
                self.analog_in[1] = Self::axis_y(p1, input.axes[0][1]);
                self.analog_in[2] = if input.triggers[0][1] > 8 {
                    input.triggers[0][1]
                } else if p1.has(ArcadePad::BTN3) {
                    0xFF
                } else if p1.has(ArcadePad::BTN4) {
                    0x00
                } else {
                    0x80
                };
                let mut pa = 0xFFu8;
                if p1.has(ArcadePad::BTN1) {
                    pa &= !0x01;
                }
                if p1.has(ArcadePad::BTN2) {
                    pa &= !0x02;
                }
                self.io_in[0][0] = pa;
            }
            S32ControlScheme::Quiz4p => {
                let pack_q = |pad: ArcadePad| -> u8 {
                    let mut v = 0x0Fu8;
                    if pad.has(ArcadePad::BTN1) {
                        v &= !0x01;
                    }
                    if pad.has(ArcadePad::BTN2) {
                        v &= !0x02;
                    }
                    if pad.has(ArcadePad::BTN3) {
                        v &= !0x04;
                    }
                    if pad.has(ArcadePad::BTN4) {
                        v &= !0x08;
                    }
                    v
                };
                self.io_in[0][0] = pack_q(p1) | (pack_q(p2) << 4);
                self.io_in[0][1] = pack_q(p3) | (pack_q(p4) << 4);
                let mut sa = svc_a;
                if p3.has(ArcadePad::START) {
                    sa &= !0x40;
                }
                if p4.has(ArcadePad::START) {
                    sa &= !0x80;
                }
                self.io_in[0][4] = sa;
            }
        }
    }

    #[inline]
    fn drive_steer(pad: ArcadePad, axis_x: i16, reverse: bool) -> u8 {
        let mut norm = if axis_x.abs() > 2500 {
            f32::from(axis_x) / 32767.0
        } else if pad.has(ArcadePad::LEFT) {
            -1.0
        } else if pad.has(ArcadePad::RIGHT) {
            1.0
        } else {
            0.0
        };
        if reverse {
            norm = -norm;
        }
        ((norm * 127.0) + 128.0).round().clamp(0.0, 255.0) as u8
    }

    #[inline]
    fn axis_y(pad: ArcadePad, axis_y: i16) -> u8 {
        let norm = if axis_y.abs() > 2500 {
            -f32::from(axis_y) / 32767.0
        } else if pad.has(ArcadePad::UP) {
            -1.0
        } else if pad.has(ArcadePad::DOWN) {
            1.0
        } else {
            0.0
        };
        ((norm * 127.0) + 128.0).round().clamp(0.0, 255.0) as u8
    }

    // ========================================================================
    // V60 / V70 memory accessors
    // ========================================================================

    #[inline]
    fn read_word_aligned(&mut self, addr: u32) -> u16 {
        let a = addr & 0x00FF_FFFE;
        match a >> 20 {
            0x0 | 0x1 => {
                let off = (a as usize) & 0x1F_FFFE;
                u16::from_le_bytes([self.main_rom[off], self.main_rom[off + 1]])
            }
            0xF => {
                let off = (a as usize) & 0x0F_FFFE;
                u16::from_le_bytes([self.main_rom[off], self.main_rom[off + 1]])
            }
            0x2 => {
                if self.cfg.protection == S32Protection::Brival
                    && (0x20BA00..=0x20BA06).contains(&a)
                {
                    let off = ((a - 0x20BA00) >> 1) as usize;
                    if matches!(off, 0 | 2 | 3) {
                        return 0;
                    }
                }
                let mask = self.work_ram.len() - 1;
                self.work_ram[((a >> 1) as usize) & mask]
            }
            0x3 => self.video.videoram[((a >> 1) as usize) & 0xFFFF],
            0x4 => self.video.spriteram[((a >> 1) as usize) & 0xFFFF],
            0x5 => 0xFF00 | u16::from(self.video.read_sprite_control(((a >> 1) as usize) & 7)),
            0x6 => {
                let is_m32 = self.cfg.board.is_multi32();
                let which = if is_m32 && (a & 0x08_0000) != 0 { 1 } else { 0 };
                if (a & 0x01_0000) == 0 {
                    self.video.read_palette_word(which, ((a >> 1) as usize) & 0x7FFF)
                } else {
                    self.video.mixer_control[which][((a >> 1) as usize) & 0x3F]
                }
            }
            0x7 => {
                let off = (a as usize) & 0x1FFE;
                u16::from_le_bytes([self.z80_shared_ram[off], self.z80_shared_ram[off + 1]])
            }
            0x8 => self.read_comm_word(a),
            0xA => self.read_prot_word(a),
            0xC => self.read_io_word(a),
            0xD if a >= 0xD8_0000 => self.next_rand(),
            _ => 0xFFFF,
        }
    }

    fn read_comm_word(&self, a: u32) -> u16 {
        if matches!(self.cfg.protection, S32Protection::AirRescue | S32Protection::F1En) {
            if (0x81_0000..=0x81_0FFE).contains(&a) {
                return self.dual_pcb_comms[((a - 0x81_0000) >> 1) as usize];
            }
            if (0x81_8000..=0x81_8002).contains(&a) {
                return u16::from(self.sub_pcb);
            }
        }
        if a <= 0x80_0FFE {
            let off = (a as usize) & 0x0FFE;
            0xFF00 | u16::from(self.s32comm_ram[off])
        } else if a == 0x80_1000 {
            0xFFFE | u16::from(self.s32comm_cn)
        } else if a == 0x80_1002 {
            // Bit 7 is the link board's own Z80 flag inverted; with no link partner that Z80
            // never raises it (`s32comm.cpp` `fg_r`).
            0xFFFE | u16::from(self.s32comm_fg)
        } else {
            0xFFFF
        }
    }

    fn read_prot_word(&mut self, a: u32) -> u16 {
        match self.cfg.protection {
            S32Protection::AirRescue if a <= 0xA0_0006 && !self.sub_pcb => {
                let off = ((a - 0xA0_0000) >> 1) as usize;
                if off == 2 {
                    match self.arescue_dsp_io[0] {
                        0..=2 => {}
                        3 => {
                            self.arescue_dsp_io[0] = 0x8000;
                            self.arescue_dsp_io[1] = 0x0001;
                        }
                        6 => {
                            self.arescue_dsp_io[0] = self.arescue_dsp_io[1].wrapping_mul(4);
                        }
                        _ => {}
                    }
                }
                self.arescue_dsp_io[off]
            }
            S32Protection::Ga2 | S32Protection::ArabFgt if a <= 0xA0_0FFE => {
                let off = ((a - 0xA0_0000) >> 1) as usize;
                0xFF00 | u16::from(self.dpram[off])
            }
            S32Protection::Brival if a <= 0xA0_0FFE => {
                self.protram[((a - 0xA0_0000) >> 1) as usize]
            }
            _ => 0xFFFF,
        }
    }

    fn read_io_word(&mut self, a: u32) -> u16 {
        let is_m32 = self.cfg.board.is_multi32();
        let which = if is_m32 && (a & 0x08_0000) != 0 { 1 } else { 0 };
        let sub = (a & 0x7F) as usize;
        let lo = if sub < 0x20 {
            let mut inputs = self.io_in[which];
            // 93C46 DO is wired live to port F bit 7 of the chip that drives the EEPROM
            // (chip 0 on System 32, chip 1 on Multi 32; `segas32.cpp` SERVICE34 ports).
            if which == usize::from(is_m32) {
                inputs[5] = (inputs[5] & 0x7F) | if self.eeprom.do_pin { 0x80 } else { 0 };
            }
            self.io_chip[which].read(sub >> 1, inputs)
        } else if which == 0
            && (0x40..0x48).contains(&sub)
            && self.cfg.board == super::segas32_roms::S32BoardKind::System32Trackball
        {
            self.read_trackball(0, (sub - 0x40) >> 1)
        } else if which == 0
            && (0x48..0x50).contains(&sub)
            && self.cfg.board == super::segas32_roms::S32BoardKind::System32Trackball
        {
            self.read_trackball(1, (sub - 0x48) >> 1)
        } else if which == 0 && (0x50..0x58).contains(&sub) {
            if self.cfg.board == super::segas32_roms::S32BoardKind::System32Trackball {
                self.read_trackball(2, (sub - 0x50) >> 1)
            } else if self.cfg.board.has_adc() {
                self.read_adc()
            } else {
                0xFF
            }
        } else if which == 0 && (0x60..0x68).contains(&sub) && self.cfg.board.has_ppi() {
            self.read_ppi((sub - 0x60) >> 1)
        } else {
            0xFF
        };
        0xFF00 | u16::from(lo)
    }

    #[inline]
    fn write_word_aligned(&mut self, addr: u32, val: u16, mask: u16) {
        let a = addr & 0x00FF_FFFE;
        match a >> 20 {
            0x2 => {
                let ram_mask = self.work_ram.len() - 1;
                let idx = ((a >> 1) as usize) & ram_mask;
                self.work_ram[idx] = (self.work_ram[idx] & !mask) | (val & mask);

                if self.cfg.protection == S32Protection::Sonic && a == 0x20_E5C4 {
                    let cleared = self.work_ram[0xE5C4 / 2];
                    let level = if cleared == 0 {
                        0x0007
                    } else {
                        let base = 0x263Ausize.wrapping_add(usize::from(cleared) * 2);
                        let lo = self.main_rom.get(base.wrapping_sub(1)).copied().unwrap_or(0);
                        let hi = self.main_rom.get(base.wrapping_sub(2)).copied().unwrap_or(0);
                        u16::from(lo) | (u16::from(hi) << 8)
                    };
                    self.work_ram[0xF06E / 2] = level;
                    self.work_ram[0xF0BC / 2] = 0;
                    self.work_ram[0xF0BE / 2] = 0;
                } else if self.cfg.protection == S32Protection::JLeague
                    && (0x20_F700..=0x20_F704).contains(&a)
                {
                    let off = ((a - 0x20_F700) >> 1) as usize;
                    if off == 0 {
                        let tbl_off = 0x7BBC0usize + usize::from(val) * 2;
                        let team = if tbl_off + 1 < self.main_rom.len() {
                            self.main_rom[tbl_off]
                        } else {
                            0
                        };
                        self.work_ram[0xF708 / 2] =
                            (self.work_ram[0xF708 / 2] & 0xFF00) | u16::from(team);
                    } else if off == 2 {
                        self.work_ram[0x0016 / 2] =
                            (self.work_ram[0x0016 / 2] & 0xFF00) | (val & 0x00FF);
                    }
                }
            }
            0x3 => {
                let idx = ((a >> 1) as usize) & 0xFFFF;
                self.video.videoram[idx] = (self.video.videoram[idx] & !mask) | (val & mask);
            }
            0x4 => self.video.write_spriteram_word((a >> 1) as usize, val, mask),
            0x5 => {
                if (mask & 0x00FF) != 0 {
                    self.video.write_sprite_control(((a >> 1) as usize) & 7, (val & 0xFF) as u8);
                }
            }
            0x6 => {
                let is_m32 = self.cfg.board.is_multi32();
                let which = if is_m32 && (a & 0x08_0000) != 0 { 1 } else { 0 };
                if (a & 0x01_0000) == 0 {
                    self.video.write_palette_word(which, ((a >> 1) as usize) & 0x7FFF, val, mask);
                } else {
                    let idx = ((a >> 1) as usize) & 0x3F;
                    self.video.mixer_control[which][idx] =
                        (self.video.mixer_control[which][idx] & !mask) | (val & mask);
                }
            }
            0x7 => {
                let off = (a as usize) & 0x1FFE;
                if (mask & 0x00FF) != 0 {
                    self.z80_shared_ram[off] = (val & 0xFF) as u8;
                }
                if (mask & 0xFF00) != 0 {
                    self.z80_shared_ram[off + 1] = (val >> 8) as u8;
                }
            }
            0x8 => self.write_comm_word(a, val, mask),
            0xA => self.write_prot_word(a, val, mask),
            0xC => {
                if (mask & 0x00FF) != 0 {
                    self.write_io_byte(a, (val & 0xFF) as u8);
                }
            }
            0xD if a < 0xD8_0000 => {
                let off = (a as usize) & 0x0E;
                if (mask & 0x00FF) != 0 {
                    self.write_int_control(off, (val & 0xFF) as u8);
                }
                if (mask & 0xFF00) != 0 {
                    self.write_int_control(off + 1, (val >> 8) as u8);
                }
            }
            _ => {}
        }
    }

    fn write_comm_word(&mut self, a: u32, val: u16, mask: u16) {
        if matches!(self.cfg.protection, S32Protection::AirRescue | S32Protection::F1En)
            && (0x81_0000..=0x81_0FFE).contains(&a)
        {
            let idx = ((a - 0x81_0000) >> 1) as usize;
            self.dual_pcb_comms[idx] = (self.dual_pcb_comms[idx] & !mask) | (val & mask);
            return;
        }
        if (mask & 0x00FF) != 0 {
            let b = (val & 0xFF) as u8;
            if a <= 0x80_0FFE {
                self.s32comm_ram[(a as usize) & 0x0FFE] = b;
            } else if a == 0x80_1000 {
                // CN low holds the link board in reset (`s32comm.cpp` `cn_w`).
                let was_on = self.s32comm_cn != 0;
                self.s32comm_cn = b & 1;
                if self.s32comm_cn == 0 {
                    self.s32comm_fg = 0;
                } else if !was_on {
                    self.link_timer = LINK_MASTER_WAIT;
                }
            } else if a == 0x80_1002 && self.s32comm_cn != 0 {
                self.s32comm_fg = b & 1;
            }
        }
    }

    fn write_prot_word(&mut self, a: u32, val: u16, mask: u16) {
        match self.cfg.protection {
            S32Protection::AirRescue if a <= 0xA0_0006 && !self.sub_pcb => {
                let off = ((a - 0xA0_0000) >> 1) as usize;
                self.arescue_dsp_io[off] = (self.arescue_dsp_io[off] & !mask) | (val & mask);
            }
            S32Protection::Ga2 | S32Protection::ArabFgt if a <= 0xA0_0FFE => {
                if (mask & 0x00FF) != 0 {
                    let off = ((a - 0xA0_0000) >> 1) as usize;
                    self.dpram[off] = (val & 0xFF) as u8;
                }
            }
            S32Protection::Brival if a <= 0xA0_0FFE => {
                const PROT_ADDR: [(usize, usize); 6] = [
                    (0x10_9517, 0x00),
                    (0x10_9597, 0x10 / 2),
                    (0x10_9597, 0x20 / 2),
                    (0x10_9597, 0x30 / 2),
                    (0x10_9597, 0x40 / 2),
                    (0x10_9617, 0x50 / 2),
                ];
                let off = ((a - 0xA0_0000) >> 1) as usize;
                if let Some(kind) = match off {
                    0x400 => Some(0),
                    0x401 => Some(1),
                    0x402 => Some(2),
                    0x403 => Some(3),
                    0x404 => Some(4),
                    0x405 => Some(5),
                    _ => None,
                } {
                    let (src_off, dst_word) = PROT_ADDR[kind];
                    if src_off + 16 <= self.main_rom.len() {
                        for i in 0..8 {
                            self.protram[dst_word + i] = u16::from_le_bytes([
                                self.main_rom[src_off + i * 2],
                                self.main_rom[src_off + i * 2 + 1],
                            ]);
                        }
                    }
                }
            }
            S32Protection::DbzVrvs if a <= 0xA7_FFFE => {
                self.work_ram[0x80C8 / 2] = self.work_ram[0x0044 / 2];
            }
            _ => {}
        }
    }

    fn write_io_byte(&mut self, a: u32, data: u8) {
        let is_m32 = self.cfg.board.is_multi32();
        let which = if is_m32 && (a & 0x08_0000) != 0 { 1 } else { 0 };
        let sub = (a & 0x7F) as usize;
        if sub < 0x20 {
            self.write_io_chip(which, sub >> 1, data);
        } else if which == 0
            && self.cfg.board == super::segas32_roms::S32BoardKind::System32Trackball
        {
            if (0x40..0x48).contains(&sub) {
                self.write_trackball(0, data);
            } else if (0x48..0x50).contains(&sub) {
                self.write_trackball(1, data);
            } else if (0x50..0x58).contains(&sub) {
                self.write_trackball(2, data);
            }
        } else if which == 0 && (0x50..0x58).contains(&sub) && self.cfg.board.has_adc() {
            // The channel comes from the address, not the data (MAME `msm6253_device::address_w`).
            self.adc_shift = self.adc_latch(((sub - 0x50) >> 1) & 3);
        } else if which == 0 && sub == 0x60 && is_m32 && self.cfg.board.has_adc() {
            self.analog_bank = data & 1;
        } else if which == 0
            && (0x60..0x68).contains(&sub)
            && self.cfg.board.has_ppi()
            && ((sub - 0x60) >> 1) == 3
        {
            self.ppi_ctrl = data;
        }
    }
}

impl V60Bus for S32Board {
    #[inline]
    fn read_u8(&mut self, addr: u32) -> u8 {
        let a = addr & 0x00FF_FFFF;
        if a < 0x20_0000 {
            return self.main_rom[a as usize];
        }
        if a >= 0xF0_0000 {
            return self.main_rom[(a & 0x0F_FFFF) as usize];
        }
        let w = self.read_word_aligned(a);
        if (a & 1) == 0 { (w & 0xFF) as u8 } else { (w >> 8) as u8 }
    }

    #[inline]
    fn read_u16(&mut self, addr: u32) -> u16 {
        let a = addr & 0x00FF_FFFF;
        if (a & 1) == 0 {
            if a < 0x20_0000 {
                let off = a as usize;
                return u16::from_le_bytes([self.main_rom[off], self.main_rom[off + 1]]);
            }
            if a >= 0xF0_0000 {
                let off = (a & 0x0F_FFFF) as usize;
                return u16::from_le_bytes([self.main_rom[off], self.main_rom[off + 1]]);
            }
            self.read_word_aligned(a)
        } else {
            let lo = self.read_u8(a);
            let hi = self.read_u8(addr.wrapping_add(1));
            u16::from_le_bytes([lo, hi])
        }
    }

    #[inline]
    fn read_u32(&mut self, addr: u32) -> u32 {
        let lo = self.read_u16(addr);
        let hi = self.read_u16(addr.wrapping_add(2));
        u32::from(lo) | (u32::from(hi) << 16)
    }

    #[inline]
    fn write_u8(&mut self, addr: u32, val: u8) {
        if (addr & 1) == 0 {
            self.write_word_aligned(addr, u16::from(val), 0x00FF);
        } else {
            self.write_word_aligned(addr, u16::from(val) << 8, 0xFF00);
        }
    }

    #[inline]
    fn write_u16(&mut self, addr: u32, val: u16) {
        if (addr & 1) == 0 {
            self.write_word_aligned(addr, val, 0xFFFF);
        } else {
            self.write_u8(addr, (val & 0xFF) as u8);
            self.write_u8(addr.wrapping_add(1), (val >> 8) as u8);
        }
    }

    #[inline]
    fn write_u32(&mut self, addr: u32, val: u32) {
        self.write_u16(addr, (val & 0xFFFF) as u16);
        self.write_u16(addr.wrapping_add(2), (val >> 16) as u16);
    }

    #[inline]
    fn irq_pending(&mut self) -> bool {
        self.v60_pending_vector().is_some()
    }

    #[inline]
    fn acknowledge_irq(&mut self) -> u8 {
        self.v60_pending_vector().unwrap_or(0)
    }

    /// The program ROM, the work RAM and the RAM shared with the Z80, which runs only between
    /// the V60's runs (MAME `segas32.cpp` `system32_map`).
    fn read_is_pure(&self, addr: u32) -> bool {
        matches!(addr & 0x00FF_FFFF, 0x00_0000..=0x2F_FFFF | 0x70_0000..=0x7F_FFFF | 0xF0_0000..)
    }
}

struct Z80BusView<'a>(&'a mut S32Board);

impl Z80Bus for Z80BusView<'_> {
    #[inline]
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        let b = &mut self.0;
        match addr {
            0x0000..=0x9FFF => b.sound_rom[usize::from(addr)],
            0xA000..=0xBFFF => {
                let bank_off = (usize::from(b.sound_bank) * 0x2000) % b.sound_rom.len().max(0x2000);
                b.sound_rom[bank_off + usize::from(addr & 0x1FFF)]
            }
            0xC000..=0xDFFF => {
                if b.cfg.board.is_multi32() {
                    b.multipcm.read_port((addr & 3) as u8)
                } else {
                    b.rf5c68.read(addr - 0xC000)
                }
            }
            0xE000..=0xFFFF => b.z80_shared_ram[usize::from(addr & 0x1FFF)],
        }
    }

    #[inline]
    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        let b = &mut self.0;
        match addr {
            0xC000..=0xDFFF => {
                if b.cfg.board.is_multi32() {
                    b.multipcm.write_port((addr & 3) as u8, val);
                } else {
                    b.rf5c68.write(addr - 0xC000, val);
                }
            }
            0xE000..=0xFFFF => b.z80_shared_ram[usize::from(addr & 0x1FFF)] = val,
            _ => {}
        }
    }

    #[inline]
    fn input(&mut self, port: u16, _at: u64) -> u8 {
        let b = &mut self.0;
        let p = (port & 0xFF) as u8;
        match p {
            0x80..=0x8F => b.ym1.read_port(p & 3),
            0x90..=0x9F if !b.cfg.board.is_multi32() => b.ym2.read_port(p & 3),
            0xF1 => b.sound_dummy,
            _ => 0xFF,
        }
    }

    #[inline]
    fn output(&mut self, port: u16, val: u8, _at: u64) -> u32 {
        let b = &mut self.0;
        let p = (port & 0xFF) as u8;
        match p {
            0x80..=0x8F => b.ym1.write_port(p & 3, val),
            0x90..=0x9F if !b.cfg.board.is_multi32() => b.ym2.write_port(p & 3, val),
            0xA0..=0xAF => {
                b.sound_bank = (b.sound_bank & !0x3F) | u16::from(val & 0x3F);
            }
            0xB0..=0xBF => {
                if b.cfg.board.is_multi32() {
                    if b.cfg.scross_pcm_bank {
                        let base = u32::from(val & 7) << 19;
                        b.multipcm.set_bank_base(2, base);
                        b.multipcm.set_bank_base(3, base);
                    } else {
                        b.multipcm.set_bank_base(2, u32::from(val & 7) << 19);
                        b.multipcm.set_bank_base(3, u32::from((val >> 3) & 7) << 19);
                    }
                } else {
                    b.sound_bank = (b.sound_bank & 0x3F)
                        | (u16::from(val & 0x04) << 4)
                        | (u16::from(val & 0x03) << 7);
                }
            }
            0xC0..=0xCF => {
                let off = p - 0xC0;
                if (off & 1) != 0 {
                    b.sound_irq_input &= val;
                }
                if (off & 4) != 0 {
                    b.signal_v60_irq(MAIN_IRQ_SOUND);
                }
            }
            0xD0..=0xD7 => {
                b.sound_irq_control[usize::from(p & 3)] = val;
            }
            0xF1 => b.sound_dummy = val,
            _ => {}
        }
        0
    }

    #[inline]
    fn int(&mut self, _at: u64) -> bool {
        self.0.z80_pending_irq().is_some()
    }

    #[inline]
    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.0.z80_pending_irq().unwrap_or(0xFF)
    }
}

impl Stateful for S32Board {
    fn state(&mut self, io: &mut StateIo) {
        self.work_ram.state(io);
        self.z80_shared_ram.state(io);
        self.video.state(io);
        self.v60_irq_control.state(io);
        self.v60_timer0_rem.state(io);
        self.v60_timer1_rem.state(io);
        self.sound_irq_control.state(io);
        self.sound_irq_input.state(io);
        self.sound_bank.state(io);
        self.sound_dummy.state(io);
        self.sound_reset.state(io);
        self.ym1.state(io);
        self.ym2.state(io);
        self.rf5c68.state(io);
        self.multipcm.state(io);
        self.ym_prev_irq.state(io);
        self.io_chip[0].state(io);
        self.io_chip[1].state(io);
        self.eeprom.state(io);
        self.adc_shift.state(io);
        self.analog_bank.state(io);
        self.ppi_ctrl.state(io);
        for xy in &mut self.trackball_xy {
            xy.state(io);
        }
        for l in &mut self.trackball_latch {
            l.state(io);
        }
        self.trackball_sel.state(io);
        self.s32comm_ram.state(io);
        self.s32comm_cn.state(io);
        self.s32comm_fg.state(io);
        (*self.dual_pcb_comms).state(io);
        self.protram.state(io);
        self.dpram.state(io);
        self.arescue_dsp_io.state(io);
        self.rng_state.state(io);
        self.gear.state(io);
    }
}

// ============================================================================
// ArcadeDriver implementation
// ============================================================================

/// Sega System 32 V25 protection MCU opcode decryption table for Golden Axe II (`ga2`,
/// MAME `segas32_m.cpp`, `BSD-3-Clause`).
const GA2_V25_OPCODE_TABLE: [u8; 256] = [
    0x00, 0x00, 0xEA, 0x00, 0x00, 0x8B, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xFA,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x3B, 0x00, 0x49, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0xE8, 0x00, 0x00, 0x75, 0x00, 0x00, 0x00, 0x00, 0x3A, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x8D, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xBF, 0x00, 0x88, 0x00,
    0x00, 0x00, 0x00, 0x81, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xBC,
    0x00, 0x00, 0x00, 0x8A, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x83, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xB8, 0x26, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xB5, 0x00, 0xEB,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xB2, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0xC3, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xB9, 0xBB, 0x00, 0x43, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x8E, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xBE, 0x00, 0x80, 0x00, 0x00,
];

/// Sega System 32 V25 protection MCU opcode decryption table for Arabian Fight (`arabfgt`,
/// MAME `segas32_m.cpp`, `BSD-3-Clause`).
const ARF_V25_OPCODE_TABLE: [u8; 256] = [
    0x00, 0x00, 0x43, 0x00, 0x00, 0x00, 0x83, 0x00, 0x00, 0x00, 0xEA, 0x00, 0x00, 0xBC, 0x73, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x3A, 0x00, 0x00, 0xBE, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x80, 0x00,
    0x00, 0xB5, 0x00, 0x00, 0x00, 0x00, 0x00, 0x26, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xE8, 0x8D, 0x00, 0x8B, 0x00,
    0x00, 0x00, 0x00, 0xFA, 0x00, 0x8A, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xBA, 0x88, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xBB, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x75, 0x00, 0xBF,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x03, 0x3B, 0x8E, 0x74, 0x00, 0x00, 0x81, 0x00,
    0x00, 0x00, 0x00, 0xC3, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xB9, 0xB2, 0x00, 0x00, 0x00, 0x00, 0x49, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xEB, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x02, 0xB8,
];

/// Unscrambles the 64 KiB Sega System 32 V25 protection ROM address lines (`segas32_m.cpp`).
fn decrypt_v25_protrom(raw: &[u8]) -> Vec<u8> {
    let mut out = vec![0xFFu8; 0x1_0000];
    for (i, dst) in out.iter_mut().enumerate() {
        let src = (((i >> 14) & 1) << 15)
            | (((i >> 11) & 1) << 14)
            | (((i >> 15) & 1) << 13)
            | (((i >> 12) & 1) << 12)
            | (((i >> 13) & 1) << 11)
            | (((i >> 4) & 1) << 10)
            | (((i >> 3) & 1) << 9)
            | (((i >> 7) & 1) << 8)
            | (((i >> 5) & 1) << 7)
            | (((i >> 10) & 1) << 6)
            | (((i >> 2) & 1) << 5)
            | (((i >> 8) & 1) << 4)
            | (((i >> 9) & 1) << 3)
            | (((i >> 6) & 1) << 2)
            | (i & 3);
        *dst = raw[src];
    }
    out
}

/// NEC V25 protection MCU bus view: 64 KiB decrypted ROM at `0x00000`/`0xF0000` and 2 KiB
/// MB8421 dual-port RAM mirrored across `0x10000..=0x1FFFF`.
struct V25BusView<'a> {
    rom: &'a [u8],
    op_rom: &'a [u8],
    dpram: &'a mut [u8; 0x800],
    opcode_table: &'static [u8; 256],
}

impl V30Bus for V25BusView<'_> {
    #[inline(always)]
    fn read_u8(&mut self, addr: u32) -> u8 {
        let a = addr & 0xF_FFFF;
        match a >> 16 {
            0x0 | 0xF => self.rom[(a as usize) & 0xFFFF],
            0x1 => self.dpram[(a as usize) & 0x07FF],
            _ => 0xFF,
        }
    }

    #[inline(always)]
    fn read_u16(&mut self, addr: u32) -> u16 {
        let a = addr & 0xF_FFFF;
        let seg = a >> 16;
        let off = (a as usize) & 0xFFFF;
        if (seg == 0x0 || seg == 0xF) && off < 0xFFFF {
            return u16::from_le_bytes([self.rom[off], self.rom[off + 1]]);
        }
        if seg == 0x1 && (off & 0x07FF) < 0x07FF {
            let d = off & 0x07FF;
            return u16::from_le_bytes([self.dpram[d], self.dpram[d + 1]]);
        }
        let lo = self.read_u8(addr);
        let hi = self.read_u8((addr + 1) & 0xF_FFFF);
        u16::from_le_bytes([lo, hi])
    }

    #[inline(always)]
    fn write_u8(&mut self, addr: u32, val: u8) {
        let a = addr & 0xF_FFFF;
        if (a >> 16) == 0x1 {
            self.dpram[(a as usize) & 0x07FF] = val;
        }
    }

    #[inline(always)]
    fn write_u16(&mut self, addr: u32, val: u16) {
        let a = addr & 0xF_FFFF;
        if (a >> 16) == 0x1 {
            let d = (a as usize) & 0x07FF;
            let [lo, hi] = val.to_le_bytes();
            self.dpram[d] = lo;
            self.dpram[(d + 1) & 0x07FF] = hi;
        }
    }

    #[inline(always)]
    fn fetch_u8(&mut self, addr: u32) -> u8 {
        let a = addr & 0xF_FFFF;
        let seg = a >> 16;
        if seg == 0x0 || seg == 0xF {
            self.rom[(a as usize) & 0xFFFF]
        } else if seg == 0x1 {
            self.dpram[(a as usize) & 0x07FF]
        } else {
            0xFF
        }
    }

    #[inline(always)]
    fn fetch_op_u8(&mut self, addr: u32) -> u8 {
        let a = addr & 0xF_FFFF;
        let seg = a >> 16;
        if seg == 0x0 || seg == 0xF {
            self.op_rom[(a as usize) & 0xFFFF]
        } else {
            let raw = self.read_u8(addr);
            self.opcode_table[usize::from(raw)]
        }
    }

    #[inline(always)]
    fn fetch_u16(&mut self, addr: u32) -> u16 {
        self.read_u16(addr)
    }

    /// ROM, and the dual-port RAM, which the V60 writes only between this MCU's runs. The MCU
    /// has no interrupt input here.
    fn read_is_pure(&self, _addr: u32) -> bool {
        true
    }
}

/// Second PCB of a twin cabinet: the same board and program, which answers the first through
/// the shared RAM at `0x810000`. Its picture and sound belong to the other cabinet and are
/// not output; its sound CPU and YM3438 timers run because its program waits on them.
struct SubPcb {
    cpu: V60,
    z80: Z80Cpu,
    board: S32Board,
    ym_frac: f64,
}

impl SubPcb {
    /// Runs one scanline: the main CPU up to `main_target` cycles of the frame (from
    /// `main_done`), the sound CPU up to `z80_target`, and `samples` output samples of YM3438
    /// timers. Returns the main CPU cycles done in the frame.
    fn run_line(
        &mut self,
        line: u32,
        main_target: u64,
        mut main_done: u64,
        z80_target: u64,
        samples: usize,
    ) -> u64 {
        if line == 0 {
            self.board.signal_v60_irq(MAIN_IRQ_VBSTOP);
            self.board.video.update_sprites();
        } else if line == VBLANK_START_LINE {
            self.board.signal_v60_irq(MAIN_IRQ_VBSTART);
        }
        let budget = main_target.saturating_sub(main_done) as i64;
        main_done += self.board.run_v60(&mut self.cpu, budget);
        if self.board.sound_reset {
            self.z80 = z80::power_on();
            self.z80.set_cycles(z80_target);
        } else {
            self.z80.run(&mut Z80BusView(&mut self.board), z80_target);
        }
        let ym_step = (S32_Z80_CLOCK_HZ as f64)
            / f64::from(YM_CLOCKS_PER_SAMPLE)
            / f64::from(DEFAULT_SAMPLE_RATE);
        for _ in 0..samples {
            self.ym_frac += ym_step;
            while self.ym_frac >= 1.0 {
                self.ym_frac -= 1.0;
                self.board.ym1.step_timers_only(1);
                self.board.ym2.step_timers_only(1);
                self.board.update_ym_irq();
            }
        }
        main_done
    }
}

/// Sega System 32 and System Multi 32 arcade board driver (`sega_s32`).
pub struct SegaS32Driver {
    desc: &'static RomSetDesc,
    config: DriverConfig,
    main_cpu: V60,
    sound_cpu: Z80Cpu,
    mcu_cpu: Option<V30>,
    board: S32Board,
    sub: Option<Box<SubPcb>>,
    audio_mixer: AudioMixer,
    audio_scratch: Vec<i16>,
    ym_sample_frac: f64,
    pcm_sample_frac: f64,
    ym_last: (i16, i16),
    pcm_last: (i16, i16),
    frame_count: u64,
}

impl SegaS32Driver {
    /// Constructs a new Sega System 32 / Multi 32 driver from a validated [`LoadedRomSet`].
    ///
    /// # Errors
    /// Returns an error if the ROM set has no `"maincpu"` region.
    #[allow(clippy::new_ret_no_self)]
    pub fn new(
        rom_set: &LoadedRomSet,
        config: &DriverConfig,
    ) -> Result<Box<dyn ArcadeDriver>, String> {
        if rom_set.region("maincpu").is_none() {
            return Err("sega_s32: missing 'maincpu' ROM region".to_string());
        }
        let cfg = game_config(rom_set.desc.shortname);
        let model = if cfg.board.is_multi32() { V60Model::V70 } else { V60Model::V60 };
        let mut board = S32Board::new(rom_set, cfg);
        board.link = link_program(rom_set.desc.shortname);
        // Air Rescue runs a second PCB that answers the first through shared RAM (`segas32.cpp`
        // `init_arescue`); F1 Exhaust Note's sees an empty link and runs alone.
        let sub = (cfg.board == super::segas32_roms::S32BoardKind::System32DualDsp).then(|| {
            let mut board = S32Board::new(rom_set, cfg);
            board.sub_pcb = true;
            Box::new(SubPcb {
                cpu: V60::with_model(model),
                z80: z80::power_on(),
                board,
                ym_frac: 0.0,
            })
        });
        let mut main_cpu = V60::with_model(model);
        main_cpu.reset();
        let sound_cpu = z80::power_on();
        let mcu_cpu = if !board.mcu_rom.is_empty() {
            let mut mcu = V30::v25();
            mcu.reset();
            Some(mcu)
        } else {
            None
        };

        Ok(Box::new(Self {
            desc: rom_set.desc,
            config: *config,
            main_cpu,
            sound_cpu,
            mcu_cpu,
            board,
            sub,
            audio_mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_scratch: Vec::with_capacity(SAMPLES_PER_FRAME * 2),
            ym_sample_frac: 0.0,
            pcm_sample_frac: 0.0,
            ym_last: (0, 0),
            pcm_last: (0, 0),
            frame_count: 0,
        }))
    }

    fn step_audio_samples(&mut self, count: usize, render_audio: bool) {
        let is_multi = self.board.cfg.board.is_multi32();
        let ym_rate = if is_multi {
            (M32_Z80_CLOCK_HZ as f64) / f64::from(YM_CLOCKS_PER_SAMPLE)
        } else {
            (S32_Z80_CLOCK_HZ as f64) / f64::from(YM_CLOCKS_PER_SAMPLE)
        };
        let pcm_rate = if is_multi { MULTIPCM_RATE } else { RF5C68_NATIVE_RATE };
        let out_rate = f64::from(DEFAULT_SAMPLE_RATE);

        let ym_step = ym_rate / out_rate;
        let pcm_step = pcm_rate / out_rate;

        for _ in 0..count {
            self.ym_sample_frac += ym_step;
            while self.ym_sample_frac >= 1.0 {
                self.ym_sample_frac -= 1.0;
                if render_audio {
                    let (l1, r1) = self.board.ym1.step_sample_stereo();
                    if is_multi {
                        self.ym_last = (l1, r1);
                    } else {
                        let (l2, r2) = self.board.ym2.step_sample_stereo();
                        self.ym_last = (
                            ((i32::from(l1) + i32::from(l2)) >> 1) as i16,
                            ((i32::from(r1) + i32::from(r2)) >> 1) as i16,
                        );
                    }
                } else {
                    self.board.ym1.step_timers_only(1);
                    if !is_multi {
                        self.board.ym2.step_timers_only(1);
                    }
                }
                self.board.update_ym_irq();
            }

            if render_audio {
                self.pcm_sample_frac += pcm_step;
                while self.pcm_sample_frac >= 1.0 {
                    self.pcm_sample_frac -= 1.0;
                    self.pcm_last = if is_multi {
                        self.board.multipcm.step_sample(&self.board.pcm_rom)
                    } else {
                        self.board.rf5c68.step_sample()
                    };
                }
                // MAME's `segas32.cpp`: System 32's two YM3438s at 0.30 each, whose mean is here, and
                // its RF5C68 at 0.40, the first a fifth louder as measured; Multi 32's YM3438 at 0.15 and its MultiPCM at 0.35.
                let (ym, pcm) = if is_multi {
                    (route(0.15, YM3438), route(0.35, MULTI_PCM))
                } else {
                    (route(0.72, YM3438), route(0.40, RF5C68))
                };
                let at = |y: i16, p: i16| half(i32::from(y) * ym / 256 + i32::from(p) * pcm / 256);
                let l = at(self.ym_last.0, self.pcm_last.0);
                let r = at(self.ym_last.1, self.pcm_last.1);
                self.audio_scratch.push(l);
                self.audio_scratch.push(r);
            }
        }
    }
}

impl ArcadeDriver for SegaS32Driver {
    fn light_guns(&self) -> usize {
        if matches!(self.board.cfg.controls, S32ControlScheme::LightGun2p { .. }) { 2 } else { 0 }
    }

    fn control_hints(&self) -> Vec<ControlHint> {
        match self.board.cfg.controls {
            S32ControlScheme::DrivingS32 { radm_buttons: true, .. } => {
                crate::drive::hints(Shifter::None, true, &["lights", "wiper"])
            }
            S32ControlScheme::DrivingS32 { toggle_gear: true, .. } => {
                crate::drive::hints(Shifter::LowHigh, true, &[])
            }
            S32ControlScheme::DrivingS32 { .. } if self.desc.canonical_parent() == "f1lap" => {
                crate::drive::hints(Shifter::UpDown, true, &["overtake"])
            }
            S32ControlScheme::DrivingS32 { .. } => crate::drive::hints(Shifter::UpDown, true, &[]),
            S32ControlScheme::DrivingOutRunners => {
                crate::drive::hints(Shifter::UpDown, true, &["music (DJ)", "next song"])
            }
            S32ControlScheme::DrivingStadiumCross => {
                crate::drive::hints(Shifter::None, true, &["attack", "wheelie"])
            }
            _ => Vec::new(),
        }
    }

    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        if self.board.cfg.board.is_multi32() {
            "Sega System Multi 32 (V70 @ 20 MHz, Z80 @ 8 MHz, YM3438 + MultiPCM)".to_string()
        } else {
            "Sega System 32 (V60 @ 16.1 MHz, Z80 @ 8.05 MHz, 2x YM3438 + RF5C68)".to_string()
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.audio_scratch.clear();
        self.board.latch_inputs(input, &self.config);
        if let Some(sub) = &mut self.sub {
            sub.board.latch_inputs(&FrameInput::default(), &self.config);
        }

        let is_multi = self.board.cfg.board.is_multi32();
        let speed_pct = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        let base_main_frame =
            if is_multi { M32_MAIN_CLOCK_HZ / 60 } else { S32_MAIN_CLOCK_HZ / 60 };
        let main_frame_cycles = (base_main_frame * speed_pct) / 100;
        let z80_frame_cycles = if is_multi { M32_Z80_CLOCK_HZ / 60 } else { S32_Z80_CLOCK_HZ / 60 };
        let v25_frame_cycles = S32_V25_CLOCK_HZ / 60;

        let mut main_done = 0u64;
        let mut v25_done = 0u64;
        let z80_base = self.sound_cpu.cycles();
        let mut audio_done = 0usize;
        let sub_z80_base = self.sub.as_ref().map_or(0, |s| s.z80.cycles());
        let mut sub_done = 0u64;

        for line in 0..TOTAL_LINES {
            if line == 0 {
                // End of VBLANK -> MAIN_IRQ_VBSTOP + automatic/manual sprite swap & list render.
                self.board.signal_v60_irq(MAIN_IRQ_VBSTOP);
                self.board.video.update_sprites();
            } else if line == VBLANK_START_LINE {
                // Start of VBLANK -> MAIN_IRQ_VBSTART + protection VBLANK hook.
                self.board.signal_v60_irq(MAIN_IRQ_VBSTART);
                self.board.prot_vblank();
                self.board.link_vblank();
            }

            let target_main = (main_frame_cycles * u64::from(line + 1)) / u64::from(TOTAL_LINES);
            let budget = target_main.saturating_sub(main_done) as i64;
            main_done += self.board.run_v60(&mut self.main_cpu, budget);

            if let Some(mcu) = &mut self.mcu_cpu {
                let target_v25 = (v25_frame_cycles * u64::from(line + 1)) / u64::from(TOTAL_LINES);
                let v25_budget = target_v25.saturating_sub(v25_done) as u32;
                if v25_budget > 0 {
                    let table = match self.board.cfg.protection {
                        S32Protection::ArabFgt => &ARF_V25_OPCODE_TABLE,
                        _ => &GA2_V25_OPCODE_TABLE,
                    };
                    let mut vbus = V25BusView {
                        rom: &self.board.mcu_rom,
                        op_rom: &self.board.mcu_op_rom,
                        dpram: &mut self.board.dpram,
                        opcode_table: table,
                    };
                    let spent = mcu.run(&mut vbus, v25_budget);
                    v25_done += u64::from(spent);
                }
            }

            let target_z80 =
                z80_base + (z80_frame_cycles * u64::from(line + 1)) / u64::from(TOTAL_LINES);
            if self.board.sound_reset {
                self.sound_cpu = z80::power_on();
                self.sound_cpu.set_cycles(target_z80);
            } else {
                let mut zbus = Z80BusView(&mut self.board);
                self.sound_cpu.run(&mut zbus, target_z80);
            }

            let target_audio = (SAMPLES_PER_FRAME * (line as usize + 1)) / (TOTAL_LINES as usize);
            let audio_step = target_audio.saturating_sub(audio_done);
            if let Some(sub) = &mut self.sub {
                std::mem::swap(&mut self.board.dual_pcb_comms, &mut sub.board.dual_pcb_comms);
                let z80_target = sub_z80_base
                    + (z80_frame_cycles * u64::from(line + 1)) / u64::from(TOTAL_LINES);
                sub_done = sub.run_line(line, target_main, sub_done, z80_target, audio_step);
                std::mem::swap(&mut self.board.dual_pcb_comms, &mut sub.board.dual_pcb_comms);
            }
            if audio_step > 0 {
                self.step_audio_samples(audio_step, render_audio);
                audio_done += audio_step;
            }
        }

        if render_audio {
            self.audio_mixer.begin_frame(SAMPLES_PER_FRAME);
            self.audio_mixer.mix_stereo(&self.audio_scratch, DOUBLE);
            self.audio_mixer.finish_frame(false);
        } else {
            self.audio_mixer.begin_frame(0);
            self.audio_mixer.finish_frame(false);
        }

        if render_video {
            self.board.video.render_frame();
        }
        self.frame_count += 1;
    }

    fn reset(&mut self) {
        self.board.reset();
        self.main_cpu.reset();
        if let Some(sub) = &mut self.sub {
            sub.board.reset();
            sub.cpu.reset();
            sub.z80 = z80::power_on();
            sub.ym_frac = 0.0;
        }
        self.sound_cpu = z80::power_on();
        if let Some(mcu) = &mut self.mcu_cpu {
            mcu.reset();
        }
        self.audio_mixer.reset();
        self.audio_scratch.clear();
        self.ym_sample_frac = 0.0;
        self.pcm_sample_frac = 0.0;
        self.ym_last = (0, 0);
        self.pcm_last = (0, 0);
        self.frame_count = 0;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        let w = self.board.video.cur_width;
        let bytes = (w as usize) * SCREEN_HEIGHT * 4;
        VideoFrame { width: w, height: SCREEN_HEIGHT as u32, rgba: &self.board.video.fb[..bytes] }
    }

    fn audio_samples(&self) -> &[i16] {
        self.audio_mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(STATE_TAG, STATE_VERSION, |io, v| {
            self.main_cpu.state(io);
            self.sound_cpu.state(io);
            if let Some(mcu) = &mut self.mcu_cpu {
                mcu.state(io);
            }
            self.board.state(io);
            self.ym_sample_frac.state(io);
            self.pcm_sample_frac.state(io);
            self.ym_last.0.state(io);
            self.ym_last.1.state(io);
            self.pcm_last.0.state(io);
            self.pcm_last.1.state(io);
            self.frame_count.state(io);
            if v >= 3 {
                self.board.link_timer.state(io);
            }
            if v >= 3
                && let Some(sub) = &mut self.sub
            {
                sub.cpu.state(io);
                sub.z80.state(io);
                sub.board.state(io);
                sub.ym_frac.state(io);
            }
            if io.loading() {
                self.board.video.render_frame();
            }
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.board.eeprom.bytes)
    }

    fn load_nvram(&mut self, data: &[u8]) {
        if !data.is_empty() {
            self.board.eeprom.load_bytes(data);
        }
    }

    fn system_ram_words(&self) -> Option<&[u16]> {
        Some(&self.board.work_ram)
    }
}
