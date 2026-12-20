//! Tecmo Bowl arcade board driver (`tbowl`, `tbowla`, `tbowlp`, `tbowlj`).
//!
//! Hardware overview (from audited MAME `mame0289` BSD-3-Clause `src/mame/tecmo/tbowl.cpp`
//! and `src/mame/shared/tecmo_spr.cpp`):
//! - Three Z80 CPUs across three boards:
//!   - Board 6206B (`maincpu`, NEC D70008AC-8 Z80 clone @ 8 MHz): inputs, banking, scroll
//!     registers, and BG/TX tilemaps; VBlank IRQ + NMI triggered by Board C.
//!   - Board 6206C (`sub`, NEC D70008AC-8 Z80 clone @ 8 MHz): sprites and palette; VBlank IRQ.
//!   - Board 6206A (`audiocpu`, Z80 @ 4 MHz): soundlatch NMI (separate acknowledge at `0xE006`)
//!     and YM3812 #1 timer IRQ.
//! - Audio: dual Yamaha YM3812 (OPL2) @ 4 MHz + dual OKI MSM5205 4-bit ADPCM decoders @ 384 kHz
//!   (`S48_4B`, `8 kHz` VCK) with independent 7-bit output volume controls.
//! - Video: renders the active primary `256 x 224` (`y = 16..240` at `60 Hz`) playfield with
//!   2048-color big-endian `xBRG_444` palette, two scrolled 16x16 background tilemaps, Tecmo
//!   chained 8x8 sprites, and an 8x8 foreground text layer.
#![forbid(unsafe_code)]

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{MSM5205, OPL, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_msm5205::{BitWidth, Msm5205};
use forge_opl::Opl;
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{self, DecodedGfx, SoundLatch, draw_tile};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Tecmo Bowl hardware (`tbowl.cpp`).
pub const DRIVER_ID: &str = "tbowl";

/// Visible framebuffer width in pixels (primary left screen).
const SCREEN_WIDTH: usize = 256;
/// Visible framebuffer height in pixels (`y = 16..240`).
const SCREEN_HEIGHT: usize = 224;
/// Top crop offset in hardware coordinates (`2 * 8 = 16`).
const VIS_Y_OFFSET: i32 = 16;
/// Number of palette colors (`0xE000..=0xEFFF` = 2048 big-endian 16-bit entries).
const PALETTE_COLORS: usize = 2048;

/// Main and sub Z80 clock in Hz (`8 MHz`).
const MAIN_CLOCK_HZ: u64 = 8_000_000;
/// Audio Z80 and YM3812 clock in Hz (`4 MHz`).
const AUDIO_CLOCK_HZ: u64 = 4_000_000;
/// MSM5205 VCK sample rate in Hz (`384_000 / 48 = 8_000 Hz`).
const MSM_VCK_HZ: u64 = 8_000;
/// Main/sub Z80 cycles per 60 Hz frame (`8_000_000 / 60`).
const MAIN_CYCLES_PER_FRAME: u64 = MAIN_CLOCK_HZ / 60;
/// Audio Z80 cycles per 60 Hz frame (`4_000_000 / 60`).
const AUDIO_CYCLES_PER_FRAME: u64 = AUDIO_CLOCK_HZ / 60;
/// Inter-CPU synchronization slices per frame (`6000 Hz` quantum matching `tbowl.cpp`).
const SLICES_PER_FRAME: u32 = 100;

/// Tecmo 8x8 chained-sprite sub-tile lookup table (from `tecmo_spr.cpp`).
const TECMO_SPR_LAYOUT: [[u32; 8]; 8] = [
    [0, 1, 4, 5, 16, 17, 20, 21],
    [2, 3, 6, 7, 18, 19, 22, 23],
    [8, 9, 12, 13, 24, 25, 28, 29],
    [10, 11, 14, 15, 26, 27, 30, 31],
    [32, 33, 36, 37, 48, 49, 52, 53],
    [34, 35, 38, 39, 50, 51, 54, 55],
    [40, 41, 44, 45, 56, 57, 60, 61],
    [42, 43, 46, 47, 58, 59, 62, 63],
];

/// Decodes a 12-bit `xxxx_BBBB_RRRR_GGGG` big-endian palette pair (`hi`, `lo`) into RGBA8888.
#[inline]
const fn rgb444_xbrg(hi: u8, lo: u8) -> [u8; 4] {
    [common::expand4(lo >> 4), common::expand4(lo & 0x0F), common::expand4(hi & 0x0F), 0xFF]
}

/// Decodes MAME `gfx_8x8x4_packed_msb` (32 bytes per 8x8 tile, high nibble = even x).
fn decode_8x8_packed_msb(rom: &[u8]) -> DecodedGfx {
    let count = rom.len() / 32;
    let mut pixels = vec![0u8; count * 64];
    for t in 0..count {
        let src = &rom[t * 32..(t + 1) * 32];
        let dst = &mut pixels[t * 64..(t + 1) * 64];
        for (i, &b) in src.iter().enumerate() {
            dst[i * 2] = b >> 4;
            dst[i * 2 + 1] = b & 0x0F;
        }
    }
    DecodedGfx { width: 8, height: 8, count, pixels }
}

/// Decodes MAME `gfx_8x8x4_row_2x2_group_packed_msb` (128 bytes per 16x16 tile).
fn decode_16x16_row_2x2_packed_msb(rom: &[u8]) -> DecodedGfx {
    let count = rom.len() / 128;
    let mut pixels = vec![0u8; count * 256];
    for t in 0..count {
        let base = t * 128;
        let dst = &mut pixels[t * 256..(t + 1) * 256];
        for sub_y in 0..2 {
            for sub_x in 0..2 {
                let sub = sub_y * 2 + sub_x;
                let sub_base = base + sub * 32;
                for y in 0..8 {
                    let row_off = (sub_y * 8 + y) * 16 + sub_x * 8;
                    for bx in 0..4 {
                        let b = rom[sub_base + y * 4 + bx];
                        dst[row_off + bx * 2] = b >> 4;
                        dst[row_off + bx * 2 + 1] = b & 0x0F;
                    }
                }
            }
        }
    }
    DecodedGfx { width: 16, height: 16, count, pixels }
}

/// Native-rate YM3812 (OPL2) runner clocked at `4 MHz`.
struct Opl2Unit {
    chip: Opl,
    clock_accum: u64,
    buf: Vec<i16>,
}

impl Opl2Unit {
    fn new() -> Self {
        Self { chip: Opl::ym3812(), clock_accum: 0, buf: Vec::with_capacity(1024) }
    }

    fn reset(&mut self) {
        self.chip.reset();
        self.clock_accum = 0;
        self.buf.clear();
    }

    fn begin_frame(&mut self) {
        self.buf.clear();
    }

    fn step_cpu_cycles(&mut self, cpu_cycles: u64, render_audio: bool) {
        if cpu_cycles == 0 {
            return;
        }
        // YM3812 runs at the exact same 4 MHz clock as the audio Z80 (72 clocks per sample).
        self.clock_accum += cpu_cycles;
        let cps = u64::from(self.chip.clocks_per_sample().max(1));
        let samples = self.clock_accum / cps;
        self.clock_accum %= cps;
        if samples == 0 {
            return;
        }
        if render_audio {
            for _ in 0..samples {
                self.buf.push(self.chip.step_sample());
            }
        } else {
            self.chip.step_timers_only(samples as u32);
        }
    }
}

impl Stateful for Opl2Unit {
    fn state(&mut self, io: &mut StateIo) {
        self.chip.state(io);
        self.clock_accum.state(io);
    }
}

/// Shared mutable board state for Tecmo Bowl (Boards 6206A, 6206B, 6206C).
struct TbowlState {
    config: DriverConfig,

    // Immutable ROM regions and pre-decoded graphics
    main_rom: Vec<u8>,
    sub_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    adpcm_rom: Vec<u8>,
    gfx_chars: DecodedGfx,
    gfx_bg: DecodedGfx,
    gfx_spr: DecodedGfx,

    // Board B, Board C, and Board A RAM/VRAM
    main_ram: [u8; 0x2000],
    bg_vram: [[u8; 0x2000]; 2],
    tx_vram: [u8; 0x1000],
    shared_ram: [u8; 0x0400],
    sub_ram: [u8; 0x1800],
    spriteram: [u8; 0x0800],
    palette_ram: [u8; 0x1000],
    audio_ram: [u8; 0x0800],
    palette_rgba: [[u8; 4]; PALETTE_COLORS],

    // Banking and scroll registers
    main_bank: u8,
    sub_bank: u8,
    bgxscroll: [u16; 2],
    bgyscroll: [u16; 2],

    // Interrupts and inter-CPU latches
    main_irq: bool,
    main_nmi_pending: bool,
    sub_irq: bool,
    audio_nmi_pending: bool,
    soundlatch: SoundLatch,

    // Sound hardware (2x YM3812 + 2x MSM5205)
    ym1: Opl2Unit,
    ym2: Opl2Unit,
    msm: [Msm5205; 2],
    adpcm_pos: [u32; 2],
    adpcm_end: [u32; 2],
    adpcm_data: [i16; 2],
    adpcm_vol: [u8; 2],
    msm_accum: u64,
    msm_buf: [Vec<i16>; 2],
    audio_last_cycle: u64,
    render_audio: bool,

    // Cached inputs and fractional sample accumulator
    input: FrameInput,
    audio_frac_num: u64,
}

impl TbowlState {
    fn write_palette(&mut self, offset: usize, val: u8) {
        if offset >= self.palette_ram.len() {
            return;
        }
        self.palette_ram[offset] = val;
        let idx = offset >> 1;
        let base = idx << 1;
        self.palette_rgba[idx] = rgb444_xbrg(self.palette_ram[base], self.palette_ram[base + 1]);
    }

    fn rebuild_palette(&mut self) {
        for idx in 0..PALETTE_COLORS {
            let base = idx << 1;
            self.palette_rgba[idx] =
                rgb444_xbrg(self.palette_ram[base], self.palette_ram[base + 1]);
        }
    }

    fn reset(&mut self) {
        self.main_ram.fill(0);
        self.bg_vram[0].fill(0);
        self.bg_vram[1].fill(0);
        self.tx_vram.fill(0);
        self.shared_ram.fill(0);
        self.sub_ram.fill(0);
        self.spriteram.fill(0);
        self.palette_ram.fill(0);
        self.audio_ram.fill(0);
        self.rebuild_palette();

        self.main_bank = 0;
        self.sub_bank = 0;
        self.bgxscroll = [0; 2];
        self.bgyscroll = [0; 2];

        self.main_irq = false;
        self.main_nmi_pending = false;
        self.sub_irq = false;
        self.audio_nmi_pending = false;
        self.soundlatch.clear();

        self.ym1.reset();
        self.ym2.reset();
        for ch in 0..2 {
            self.msm[ch].reset();
            self.msm[ch].set_bit_width(BitWidth::Bit4);
            self.msm[ch].set_s1_s2(true, false); // S48_4B = 8 kHz @ 384 kHz
            self.msm[ch].set_reset(true);
            self.msm_buf[ch].clear();
        }
        self.adpcm_pos = [0; 2];
        self.adpcm_end = [0; 2];
        self.adpcm_data = [-1; 2];
        self.adpcm_vol = [127; 2];
        self.msm_accum = 0;
        self.audio_last_cycle = 0;
        self.audio_frac_num = 0;
    }

    fn catch_up_audio(&mut self, at: u64) {
        if at <= self.audio_last_cycle {
            return;
        }
        let delta = at - self.audio_last_cycle;
        self.audio_last_cycle = at;

        self.ym1.step_cpu_cycles(delta, self.render_audio);
        self.ym2.step_cpu_cycles(delta, self.render_audio);

        self.msm_accum += delta * MSM_VCK_HZ;
        let vck_ticks = self.msm_accum / AUDIO_CLOCK_HZ;
        self.msm_accum %= AUDIO_CLOCK_HZ;

        let half_len = (self.adpcm_rom.len() / 2) as u32;
        for _ in 0..vck_ticks {
            for ch in 0..2 {
                let sample = if self.msm[ch].is_reset() {
                    0
                } else if self.adpcm_pos[ch] >= self.adpcm_end[ch] || self.adpcm_pos[ch] >= half_len
                {
                    self.msm[ch].set_reset(true);
                    0
                } else {
                    if self.adpcm_data[ch] != -1 {
                        self.msm[ch].write_data((self.adpcm_data[ch] & 0x0F) as u8);
                        self.adpcm_data[ch] = -1;
                    } else {
                        let rom_idx = ch * 0x10000 + self.adpcm_pos[ch] as usize;
                        self.adpcm_pos[ch] += 1;
                        let byte = if rom_idx < self.adpcm_rom.len() {
                            self.adpcm_rom[rom_idx]
                        } else {
                            0
                        };
                        self.adpcm_data[ch] = i16::from(byte);
                        self.msm[ch].write_data((byte >> 4) & 0x0F);
                    }
                    let raw = self.msm[ch].step_vck();
                    ((i32::from(raw) * i32::from(self.adpcm_vol[ch])) / 127).clamp(-32768, 32767)
                        as i16
                };
                if self.render_audio {
                    self.msm_buf[ch].push(sample);
                }
            }
        }
    }

    fn read_player(&self, player: usize) -> u8 {
        let mut bits = self.input.pads[player].0;
        const DEADZONE: i16 = 8192;
        let lx = self.input.axes[player][0];
        let ly = self.input.axes[player][1];
        let rx = self.input.axes[player][2];
        let ry = self.input.axes[player][3];
        let sx = if lx.abs() >= rx.abs() { lx } else { rx };
        let sy = if ly.abs() >= ry.abs() { ly } else { ry };
        if sx < -DEADZONE {
            bits |= ArcadePad::LEFT;
        } else if sx > DEADZONE {
            bits |= ArcadePad::RIGHT;
        }
        if sy > DEADZONE {
            bits |= ArcadePad::UP;
        } else if sy < -DEADZONE {
            bits |= ArcadePad::DOWN;
        }

        let pad = self.input.pads[player];
        let mut v = 0xFFu8;
        if (bits & ArcadePad::RIGHT) != 0 {
            v &= !0x01;
        }
        if (bits & ArcadePad::LEFT) != 0 {
            v &= !0x02;
        }
        if (bits & ArcadePad::DOWN) != 0 {
            v &= !0x04;
        }
        if (bits & ArcadePad::UP) != 0 {
            v &= !0x08;
        }
        if pad.has(ArcadePad::BTN1) {
            v &= !0x10;
        }
        if pad.has(ArcadePad::BTN2) {
            v &= !0x20;
        }
        if pad.has(ArcadePad::SERVICE) {
            v &= !0x40;
        }
        if pad.has(ArcadePad::START) {
            v &= !0x80;
        }
        v
    }

    fn read_system(&self) -> u8 {
        let mut v = 0xFFu8;
        if self.input.pads[0].has(ArcadePad::COIN) {
            v &= !0x01;
        }
        if self.input.pads[1].has(ArcadePad::COIN) {
            v &= !0x02;
        }
        if self.input.pads[2].has(ArcadePad::COIN) {
            v &= !0x04;
        }
        if self.input.pads[3].has(ArcadePad::COIN) {
            v &= !0x08;
        }
        if self.input.service_active || self.input.pads[0].has(ArcadePad::TEST) {
            v &= !0x10;
        }
        v
    }

    fn read_dsw1(&self) -> u8 {
        // Default: 1C/1C (0x07), 1:00 player time (0xB8) => 0xBF.
        common::dip_override(self.input.dip_a, self.config.dip_a, 0xBF)
    }

    fn read_dsw2(&self) -> u8 {
        let diff = match self.config.difficulty {
            Difficulty::Easiest | Difficulty::Easy => 0x02,
            Difficulty::Default | Difficulty::Normal => 0x03,
            Difficulty::Hard => 0x01,
            Difficulty::Hardest => 0x00,
        };
        // Normal extra time (0x0C), normal timer speed (0x30), demo sounds on (0x40), hi-score reset off (0x80).
        common::dip_override(self.input.dip_b, self.config.dip_b, 0xFC | diff)
    }

    fn read_dsw3(&self) -> u8 {
        // 4:00 quarter (0x03), normal bonus frequency (0x08), unused bits high (0xF0) => 0xFB.
        0xFB
    }

    fn main_read(&self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x7FFF => {
                let idx = usize::from(addr);
                if idx < self.main_rom.len() { self.main_rom[idx] } else { 0xFF }
            }
            0x8000..=0x9FFF => self.main_ram[usize::from(addr - 0x8000)],
            0xA000..=0xBFFF => self.bg_vram[1][usize::from(addr - 0xA000)],
            0xC000..=0xDFFF => self.bg_vram[0][usize::from(addr - 0xC000)],
            0xE000..=0xEFFF => self.tx_vram[usize::from(addr - 0xE000)],
            0xF000..=0xF7FF => {
                let idx = 0x10000
                    + usize::from(self.main_bank & 0x1F) * 0x800
                    + usize::from(addr - 0xF000);
                if idx < self.main_rom.len() { self.main_rom[idx] } else { 0xFF }
            }
            0xF800..=0xFBFF => self.shared_ram[usize::from(addr - 0xF800)],
            0xFC00 => self.read_player(0),
            0xFC01 => self.read_player(1),
            0xFC02 => self.read_player(2),
            0xFC03 => self.read_player(3),
            0xFC07 => self.read_system(),
            0xFC08 => self.read_dsw1(),
            0xFC09 => self.read_dsw2(),
            0xFC0A => self.read_dsw3(),
            _ => 0xFF,
        }
    }

    fn main_write(&mut self, addr: u16, val: u8) {
        match addr {
            0x8000..=0x9FFF => self.main_ram[usize::from(addr - 0x8000)] = val,
            0xA000..=0xBFFF => self.bg_vram[1][usize::from(addr - 0xA000)] = val,
            0xC000..=0xDFFF => self.bg_vram[0][usize::from(addr - 0xC000)] = val,
            0xE000..=0xEFFF => self.tx_vram[usize::from(addr - 0xE000)] = val,
            0xF800..=0xFBFF => self.shared_ram[usize::from(addr - 0xF800)] = val,
            0xFC00 => self.main_bank = (val >> 3) & 0x1F,
            0xFC0D => {
                let was_pending = self.soundlatch.pending;
                self.soundlatch.write(val);
                if !was_pending {
                    self.audio_nmi_pending = true;
                }
            }
            0xFC10 => self.bgxscroll[1] = (self.bgxscroll[1] & 0xFF00) | u16::from(val),
            0xFC11 => self.bgxscroll[1] = (self.bgxscroll[1] & 0x00FF) | (u16::from(val) << 8),
            0xFC12 => self.bgyscroll[1] = (self.bgyscroll[1] & 0xFF00) | u16::from(val),
            0xFC13 => self.bgyscroll[1] = (self.bgyscroll[1] & 0x00FF) | (u16::from(val) << 8),
            0xFC14 => self.bgxscroll[0] = (self.bgxscroll[0] & 0xFF00) | u16::from(val),
            0xFC15 => self.bgxscroll[0] = (self.bgxscroll[0] & 0x00FF) | (u16::from(val) << 8),
            0xFC16 => self.bgyscroll[0] = (self.bgyscroll[0] & 0xFF00) | u16::from(val),
            0xFC17 => self.bgyscroll[0] = (self.bgyscroll[0] & 0x00FF) | (u16::from(val) << 8),
            _ => {}
        }
    }

    fn sub_read(&self, addr: u16) -> u8 {
        match addr {
            0x0000..=0xBFFF => {
                let idx = usize::from(addr);
                if idx < self.sub_rom.len() { self.sub_rom[idx] } else { 0xFF }
            }
            0xC000..=0xD7FF => self.sub_ram[usize::from(addr - 0xC000)],
            0xD800..=0xDFFF => self.spriteram[usize::from(addr - 0xD800)],
            0xE000..=0xEFFF => self.palette_ram[usize::from(addr - 0xE000)],
            0xF000..=0xF7FF => {
                let idx = 0x10000
                    + usize::from(self.sub_bank & 0x1F) * 0x800
                    + usize::from(addr - 0xF000);
                if idx < self.sub_rom.len() { self.sub_rom[idx] } else { 0xFF }
            }
            0xF800..=0xFBFF => self.shared_ram[usize::from(addr - 0xF800)],
            _ => 0xFF,
        }
    }

    fn sub_write(&mut self, addr: u16, val: u8) {
        match addr {
            0xC000..=0xD7FF => self.sub_ram[usize::from(addr - 0xC000)] = val,
            0xD800..=0xDFFF => self.spriteram[usize::from(addr - 0xD800)] = val,
            0xE000..=0xEFFF => self.write_palette(usize::from(addr - 0xE000), val),
            0xF800..=0xFBFF => self.shared_ram[usize::from(addr - 0xF800)] = val,
            0xFC00 => self.sub_bank = (val >> 3) & 0x1F,
            0xFC02 => self.main_nmi_pending = true,
            _ => {}
        }
    }

    fn audio_read(&mut self, addr: u16, at: u64) -> u8 {
        match addr {
            0x0000..=0x7FFF => {
                let idx = usize::from(addr);
                if idx < self.audio_rom.len() { self.audio_rom[idx] } else { 0xFF }
            }
            0xC000..=0xC7FF => self.audio_ram[usize::from(addr - 0xC000)],
            0xD000..=0xD001 => {
                self.catch_up_audio(at);
                self.ym1.chip.read_port((addr & 1) as u8)
            }
            0xD800..=0xD801 => {
                self.catch_up_audio(at);
                self.ym2.chip.read_port((addr & 1) as u8)
            }
            // Separate acknowledge mode: reading 0xE010 returns the latched byte without clearing pending.
            0xE010 => self.soundlatch.peek(),
            _ => 0xFF,
        }
    }

    fn audio_write(&mut self, addr: u16, val: u8, at: u64) {
        match addr {
            0xC000..=0xC7FF => self.audio_ram[usize::from(addr - 0xC000)] = val,
            0xD000..=0xD001 => {
                self.catch_up_audio(at);
                self.ym1.chip.write_port((addr & 1) as u8, val);
            }
            0xD800..=0xD801 => {
                self.catch_up_audio(at);
                self.ym2.chip.write_port((addr & 1) as u8, val);
            }
            0xE000 => {
                self.catch_up_audio(at);
                self.adpcm_end[0] = (u32::from(val) + 1) << 8;
            }
            0xE001 => {
                self.catch_up_audio(at);
                self.adpcm_end[1] = (u32::from(val) + 1) << 8;
            }
            0xE002 => {
                self.catch_up_audio(at);
                self.adpcm_pos[0] = u32::from(val) << 8;
                self.adpcm_data[0] = -1;
                self.msm[0].set_reset(false);
            }
            0xE003 => {
                self.catch_up_audio(at);
                self.adpcm_pos[1] = u32::from(val) << 8;
                self.adpcm_data[1] = -1;
                self.msm[1].set_reset(false);
            }
            0xE004 => {
                self.catch_up_audio(at);
                self.adpcm_vol[0] = val & 0x7F;
            }
            0xE005 => {
                self.catch_up_audio(at);
                self.adpcm_vol[1] = val & 0x7F;
            }
            0xE006 => self.soundlatch.pending = false,
            0xE007 => {} // sound watchdog
            _ => {}
        }
    }

    fn draw_bg_layer(&self, rgba: &mut [u8], which: usize, x_offset: i32) {
        if self.gfx_bg.count == 0 {
            return;
        }
        let scroll_x = i32::from(self.bgxscroll[which]) + x_offset;
        let scroll_y = i32::from(self.bgyscroll[which]);
        let color_base = if which == 0 { 768 } else { 512 };
        let tile_xor = if which == 0 { 0usize } else { 0x400usize };
        let vram = &self.bg_vram[which];

        for vy in 0..SCREEN_HEIGHT {
            let map_y = (vy as i32 + VIS_Y_OFFSET + scroll_y) & 511;
            let ty = (map_y >> 4) as usize;
            let py = (map_y & 15) as usize;
            let dst_row = vy * SCREEN_WIDTH;

            for vx in 0..SCREEN_WIDTH {
                let map_x = (vx as i32 + scroll_x) & 2047;
                let tx = (map_x >> 4) as usize;
                let px = (map_x & 15) as usize;

                let idx = ty * 128 + tx;
                let attr = vram[idx + 0x1000];
                let code = (usize::from(vram[idx]) | (usize::from(attr & 0x0F) << 8)) ^ tile_xor;
                let tile = self.gfx_bg.tile(code);
                let pen = tile[py * 16 + px];
                if pen == 0 {
                    continue;
                }
                let cidx = color_base + usize::from(attr >> 4) * 16 + usize::from(pen);
                let color = self.palette_rgba[cidx & (PALETTE_COLORS - 1)];
                let off = (dst_row + vx) * 4;
                rgba[off..off + 4].copy_from_slice(&color);
            }
        }
    }

    fn draw_sprites(&self, rgba: &mut [u8], xscroll: i32) {
        if self.gfx_spr.count == 0 {
            return;
        }
        for offs in (0..self.spriteram.len()).step_by(8) {
            let b0 = self.spriteram[offs];
            if (b0 & 0x80) == 0 {
                continue;
            }
            let code =
                u32::from(self.spriteram[offs + 2]) | (u32::from(self.spriteram[offs + 1]) << 8);
            let color = usize::from(self.spriteram[offs + 3] & 0x0F);
            let sizex = 1usize << (b0 & 0x03);
            let sizey = 1usize << ((b0 >> 2) & 0x03);
            let flipx = (b0 & 0x20) != 0;
            let b4 = self.spriteram[offs + 4];
            let xpos = i32::from(self.spriteram[offs + 6]) + (i32::from(b4 & 0x03) << 8);
            let ypos = i32::from(self.spriteram[offs + 5]) + (i32::from(b4 & 0x10) << 4);

            for (y, row) in TECMO_SPR_LAYOUT.iter().enumerate().take(sizey) {
                for (x, &tile_off) in row.iter().enumerate().take(sizex) {
                    let sx = xpos + 8 * (if flipx { sizex - 1 - x } else { x }) as i32 - xscroll;
                    let sy = ypos + 8 * (y as i32) - VIS_Y_OFFSET;
                    let sub_code = (code + tile_off) as usize;
                    let cbase = color * 16;

                    // Draw with horizontal (0x400) and vertical (0x200) wraparound matching tecmo_spr.cpp.
                    for &(ox, oy) in &[(0, 0), (0, -0x200), (-0x400, 0), (-0x400, -0x200)] {
                        draw_tile(
                            rgba,
                            SCREEN_WIDTH,
                            SCREEN_HEIGHT,
                            &self.gfx_spr,
                            sub_code,
                            &self.palette_rgba,
                            cbase,
                            sx + ox,
                            sy + oy,
                            flipx,
                            false,
                            Some(0),
                        );
                    }
                }
            }
        }
    }

    fn draw_tx_layer(&self, rgba: &mut [u8], x_offset: i32) {
        if self.gfx_chars.count == 0 {
            return;
        }
        for vy in 0..SCREEN_HEIGHT {
            let map_y = (vy as i32 + VIS_Y_OFFSET) & 255;
            let ty = (map_y >> 3) as usize;
            let py = (map_y & 7) as usize;
            let dst_row = vy * SCREEN_WIDTH;

            for vx in 0..SCREEN_WIDTH {
                let map_x = (vx as i32 + x_offset) & 511;
                let tx = (map_x >> 3) as usize;
                let px = (map_x & 7) as usize;

                let idx = ty * 64 + tx;
                let attr = self.tx_vram[idx + 0x800];
                let code = usize::from(self.tx_vram[idx]) | (usize::from(attr & 0x07) << 8);
                let tile = self.gfx_chars.tile(code);
                let pen = tile[py * 8 + px];
                if pen == 0 {
                    continue;
                }
                let cidx = 256 + usize::from(attr >> 4) * 16 + usize::from(pen);
                let color = self.palette_rgba[cidx & (PALETTE_COLORS - 1)];
                let off = (dst_row + vx) * 4;
                rgba[off..off + 4].copy_from_slice(&color);
            }
        }
    }

    fn render_frame(&self, rgba: &mut [u8]) {
        // Primary left screen (x_offset = 0): bg0 -> sprites -> bg1 -> tx.
        let bg_color = self.palette_rgba[0x100];
        for px in rgba.as_chunks_mut::<4>().0 {
            px.copy_from_slice(&bg_color);
        }
        self.draw_bg_layer(rgba, 0, 0);
        self.draw_sprites(rgba, 0);
        self.draw_bg_layer(rgba, 1, 0);
        self.draw_tx_layer(rgba, 0);
    }
}

struct TbowlMainBus<'a>(&'a mut TbowlState);
impl Z80Bus for TbowlMainBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        self.0.main_read(address)
    }
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        self.0.main_write(address, value);
    }
    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }
    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }
    fn int(&mut self, _at: u64) -> bool {
        self.0.main_irq
    }
    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.main_irq { at } else { u64::MAX }
    }
    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.0.main_irq = false;
        0xFF
    }
}

struct TbowlSubBus<'a>(&'a mut TbowlState);
impl Z80Bus for TbowlSubBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        self.0.sub_read(address)
    }
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        self.0.sub_write(address, value);
    }
    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }
    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }
    fn int(&mut self, _at: u64) -> bool {
        self.0.sub_irq
    }
    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.sub_irq { at } else { u64::MAX }
    }
    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.0.sub_irq = false;
        0xFF
    }
}

struct TbowlAudioBus<'a>(&'a mut TbowlState);
impl Z80Bus for TbowlAudioBus<'_> {
    fn read(&mut self, address: u16, at: u64) -> u8 {
        self.0.audio_read(address, at)
    }
    fn write(&mut self, address: u16, value: u8, at: u64) {
        self.0.audio_write(address, value, at);
    }
    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }
    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }
    fn int(&mut self, at: u64) -> bool {
        self.0.catch_up_audio(at);
        self.0.ym1.chip.irq()
    }
}

/// Tecmo Bowl arcade board driver.
pub struct TbowlBoard {
    rom_set: &'static RomSetDesc,
    main_cpu: Z80Cpu,
    sub_cpu: Z80Cpu,
    audio_cpu: Z80Cpu,
    state: TbowlState,
    framebuffer: Framebuffer,
    audio_mixer: AudioMixer,
    frame_count: u64,
}

impl TbowlBoard {
    /// Creates a new Tecmo Bowl board from a loaded ROM set and configuration.
    ///
    /// # Errors
    /// Returns an error if required ROM regions are missing.
    pub fn new(roms: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_rom = roms.require_region("maincpu")?.to_vec();
        let sub_rom = roms.require_region("sub")?.to_vec();
        let audio_rom = roms.require_region("audiocpu")?.to_vec();
        let chars_rom = roms.require_region("characters")?;
        let bg_rom = roms.require_region("bg_tiles")?;
        let spr_rom = roms.require_region("sprites")?;
        let adpcm_rom = roms.region("adpcm").map(|s| s.to_vec()).unwrap_or_default();

        let state = TbowlState {
            config: *config,
            main_rom,
            sub_rom,
            audio_rom,
            adpcm_rom,
            gfx_chars: decode_8x8_packed_msb(chars_rom),
            gfx_bg: decode_16x16_row_2x2_packed_msb(bg_rom),
            gfx_spr: decode_8x8_packed_msb(spr_rom),
            main_ram: [0; 0x2000],
            bg_vram: [[0; 0x2000]; 2],
            tx_vram: [0; 0x1000],
            shared_ram: [0; 0x0400],
            sub_ram: [0; 0x1800],
            spriteram: [0; 0x0800],
            palette_ram: [0; 0x1000],
            audio_ram: [0; 0x0800],
            palette_rgba: [[0, 0, 0, 0xFF]; PALETTE_COLORS],
            main_bank: 0,
            sub_bank: 0,
            bgxscroll: [0; 2],
            bgyscroll: [0; 2],
            main_irq: false,
            main_nmi_pending: false,
            sub_irq: false,
            audio_nmi_pending: false,
            soundlatch: SoundLatch::default(),
            ym1: Opl2Unit::new(),
            ym2: Opl2Unit::new(),
            msm: [Msm5205::new(), Msm5205::new()],
            adpcm_pos: [0; 2],
            adpcm_end: [0; 2],
            adpcm_data: [-1; 2],
            adpcm_vol: [127; 2],
            msm_accum: 0,
            msm_buf: [Vec::with_capacity(256), Vec::with_capacity(256)],
            audio_last_cycle: 0,
            render_audio: true,
            input: FrameInput::default(),
            audio_frac_num: 0,
        };

        let mut board = Self {
            rom_set: roms.desc,
            main_cpu: crate::z80::power_on(),
            sub_cpu: crate::z80::power_on(),
            audio_cpu: crate::z80::power_on(),
            state,
            framebuffer: Framebuffer::new(SCREEN_WIDTH as u32, SCREEN_HEIGHT as u32),
            audio_mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            frame_count: 0,
        };
        board.reset();
        Ok(board)
    }

    fn frame_audio_samples(&mut self) -> usize {
        let denom = 60_000_000u64;
        let total = u64::from(DEFAULT_SAMPLE_RATE) * 1_000_000 + self.state.audio_frac_num;
        let count = total / denom;
        self.state.audio_frac_num = total % denom;
        count as usize
    }
}

/// Registry constructor for [`TbowlBoard`].
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_driver(
    roms: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(TbowlBoard::new(roms, config)?))
}

impl ArcadeDriver for TbowlBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.rom_set
    }

    fn hardware_summary(&self) -> String {
        "Tecmo Bowl: 2x Z80 @ 8 MHz + Z80 @ 4 MHz + 2x YM3812 + 2x MSM5205 (256x224)".to_owned()
    }

    fn reset(&mut self) {
        self.state.reset();
        self.main_cpu.reset();
        self.sub_cpu.reset();
        self.audio_cpu.reset();
        self.state.audio_last_cycle = self.audio_cpu.cycles();
        self.framebuffer.clear([0, 0, 0, 0xFF]);
        self.audio_mixer.reset();
        self.frame_count = 0;
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.input = *input;
        self.state.render_audio = render_audio;
        self.state.ym1.begin_frame();
        self.state.ym2.begin_frame();
        self.state.msm_buf[0].clear();
        self.state.msm_buf[1].clear();

        let speed_pct = u64::from(self.state.config.cpu_speed_percent.clamp(25, 400));
        let main_budget =
            ((MAIN_CYCLES_PER_FRAME * speed_pct) / 100).max(u64::from(SLICES_PER_FRAME));
        let audio_budget = AUDIO_CYCLES_PER_FRAME;

        let main_start = self.main_cpu.cycles();
        let sub_start = self.sub_cpu.cycles();
        let audio_start = self.audio_cpu.cycles();
        self.state.audio_last_cycle = audio_start;

        for slice in 0..SLICES_PER_FRAME {
            let main_end = (main_budget * u64::from(slice + 1)) / u64::from(SLICES_PER_FRAME);
            let audio_end = (audio_budget * u64::from(slice + 1)) / u64::from(SLICES_PER_FRAME);

            if slice == SLICES_PER_FRAME - 4 {
                self.state.main_irq = true;
                self.state.sub_irq = true;
            }

            if std::mem::take(&mut self.state.main_nmi_pending) {
                self.main_cpu.nmi();
            }
            {
                let mut bus = TbowlMainBus(&mut self.state);
                self.main_cpu.run(&mut bus, main_start + main_end);
            }
            {
                let mut bus = TbowlSubBus(&mut self.state);
                self.sub_cpu.run(&mut bus, sub_start + main_end);
            }
            if std::mem::take(&mut self.state.audio_nmi_pending) {
                self.audio_cpu.nmi();
            }
            {
                let mut bus = TbowlAudioBus(&mut self.state);
                self.audio_cpu.run(&mut bus, audio_start + audio_end);
            }
            self.state.catch_up_audio(self.audio_cpu.cycles());
        }

        if render_video {
            let rgba = self.framebuffer.rgba_mut();
            self.state.render_frame(rgba);
        }

        if render_audio {
            let out_samples = self.frame_audio_samples();
            self.audio_mixer.begin_frame(out_samples);
            self.audio_mixer.mix_resampled_mono(&self.state.ym1.buf, route(0.80, OPL));
            self.audio_mixer.mix_resampled_mono(&self.state.ym2.buf, route(0.80, OPL));
            self.audio_mixer.mix_resampled_mono(&self.state.msm_buf[0], route(0.50, MSM5205));
            self.audio_mixer.mix_resampled_mono(&self.state.msm_buf[1], route(0.50, MSM5205));
            let _ = self.audio_mixer.finish_frame(false);
        }

        self.frame_count += 1;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame {
            width: self.framebuffer.width(),
            height: self.framebuffer.height(),
            rgba: self.framebuffer.rgba(),
        }
    }

    fn audio_samples(&self) -> &[i16] {
        self.audio_mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.state.config = *config;
    }

    fn fast_boot_frames(&self) -> usize {
        90
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.state.main_ram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TBWL", 1, |io, _| {
            self.main_cpu.state(io);
            self.sub_cpu.state(io);
            self.audio_cpu.state(io);

            self.state.main_ram.state(io);
            self.state.bg_vram[0].state(io);
            self.state.bg_vram[1].state(io);
            self.state.tx_vram.state(io);
            self.state.shared_ram.state(io);
            self.state.sub_ram.state(io);
            self.state.spriteram.state(io);
            self.state.palette_ram.state(io);
            self.state.audio_ram.state(io);

            self.state.main_bank.state(io);
            self.state.sub_bank.state(io);
            self.state.bgxscroll.state(io);
            self.state.bgyscroll.state(io);

            self.state.main_irq.state(io);
            self.state.main_nmi_pending.state(io);
            self.state.sub_irq.state(io);
            self.state.audio_nmi_pending.state(io);
            self.state.soundlatch.state(io);

            self.state.ym1.state(io);
            self.state.ym2.state(io);
            self.state.msm[0].state(io);
            self.state.msm[1].state(io);
            self.state.adpcm_pos.state(io);
            self.state.adpcm_end.state(io);
            self.state.adpcm_data.state(io);
            self.state.adpcm_vol.state(io);
            self.state.msm_accum.state(io);
            self.state.audio_last_cycle.state(io);
            self.state.audio_frac_num.state(io);

            self.audio_mixer.state(io);
            self.frame_count.state(io);

            if io.loading() {
                self.state.rebuild_palette();
            }
        });
    }
}
