//! Shared infrastructure for Konami `K052109`-generation arcade board drivers:
//! - `ER5911` 128x8-bit Microwire serial EEPROM (`simpsons`, `tmnt2`, `vendetta`, `xmen`),
//! - `ROM_LOAD64_WORD` 4-chip 64-bit word interleaver for `K053246`/`K053247` sprite ROMs,
//! - MAME-compatible `GFX_PMASK_*` constants and `K053251` priority-sorting helpers,
//! - Standard Konami active-low digital joystick/coin/DIP packing helpers,
//! - Reusable Z80 + YM2151 + Konami PCM/ADPCM sound frame-stepping utilities.

use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_konami_snd::{K007232, K053260, K054539};
use forge_opl::Opl;
use forge_state::{StateIo, Stateful};
use forge_upd7759::Upd7759;
use forge_ym2151::Ym2151;

use crate::ArcadePad;
use crate::konami::chips::{K052109, K053251};

pub use crate::konami::chips::k051960::K051960Sprite;
pub use crate::konami::chips::k052109::K052109Tile;
pub use crate::konami::chips::k053244::K053244Sprite;
pub use crate::konami::chips::k053246::K053247Sprite;

/// Exact Konami `K052109` video refresh rate (`24 MHz / 4 / (384 * 264)` = `59.185606 Hz`).
pub const K052109_REFRESH_HZ: f64 = 6_000_000.0 / (384.0 * 264.0);

/// Total scanlines per frame on Konami `K052109` boards.
pub const K052109_TOTAL_LINES: usize = 264;

/// VBlank start scanline on Konami `K052109` boards.
pub const K052109_VBLANK_LINE: usize = 240;

/// Standard output stereo sample frames per video frame (`44_100 / 59.185606` ~= 745).
pub const K052109_AUDIO_FRAMES: usize = 745;

/// MAME-compatible priority bitmask matching pixels with priority bit 0 (`1`) set.
pub const PMASK_1: u32 = 0xAAAA_AAAA;
/// MAME-compatible priority bitmask matching pixels with priority bit 1 (`2`) set.
pub const PMASK_2: u32 = 0xCCCC_CCCC;
/// MAME-compatible priority bitmask matching pixels with priority bit 2 (`4`) set.
pub const PMASK_4: u32 = 0xF0F0_F0F0;
/// MAME-compatible priority bitmask matching pixels with priority bit 3 (`8`) set.
pub const PMASK_8: u32 = 0xFF00_FF00;

/// Creates a `K052109` configured with the standard Konami horizontal scroll offsets
/// (`scrolldx = [96, 90, 90]`, matching MAME's `set_scrolldx(-96, -90, -90)` convention
/// where screen `vx = 0` maps to tilemap pixel `vx + 96` = column 12).
#[must_use]
pub fn new_k052109() -> K052109 {
    let mut k = K052109::new();
    k.scrolldx = [96, 90, 90];
    k
}

/// Interleaves 4 sequential quarters of `raw` as 16-bit big-endian words at stride 8,
/// matching MAME's `ROM_LOAD64_WORD` layout for `K053246`/`K053247` sprite ROMs.
#[must_use]
pub fn interleave_load64_word(raw: &[u8]) -> Vec<u8> {
    if raw.len() < 8 {
        return raw.to_vec();
    }
    let q = (raw.len() / 4) & !1;
    let words = q / 2;
    let mut out = vec![0u8; words * 8];
    let c0 = &raw[0..q];
    let c1 = &raw[q..q * 2];
    let c2 = &raw[q * 2..q * 3];
    let c3 = &raw[q * 3..q * 4];
    for i in 0..words {
        let si = i * 2;
        let di = i * 8;
        out[di] = c0[si];
        out[di + 1] = c0[si + 1];
        out[di + 2] = c1[si];
        out[di + 3] = c1[si + 1];
        out[di + 4] = c2[si];
        out[di + 5] = c2[si + 1];
        out[di + 6] = c3[si];
        out[di + 7] = c3[si + 1];
    }
    out
}

/// Sorts three `K052109` layer indices `[FIX=0, A=1, B=2]` back-to-front by their
/// `K053251` priority values (larger numeric priority = further back).
///
/// Returns `(order, sorted_pri)` where `order[0]` is drawn first (backmost, prio bit 1),
/// `order[1]` second (middle, prio bit 2), and `order[2]` last (frontmost, prio bit 4).
#[must_use]
pub fn k053251_sort_3(pri: [u8; 3]) -> ([usize; 3], [u8; 3]) {
    let mut pairs = [(0usize, pri[0]), (1usize, pri[1]), (2usize, pri[2])];
    // Stable descending sort by priority (higher value = drawn first / behind).
    for i in 0..3 {
        for j in (i + 1)..3 {
            if pairs[j].1 > pairs[i].1 {
                pairs.swap(i, j);
            }
        }
    }
    ([pairs[0].0, pairs[1].0, pairs[2].0], [pairs[0].1, pairs[1].1, pairs[2].1])
}

/// Computes a MAME-compatible `prio_mask` for a sprite with `K053251` priority `spr_pri`
/// against three back-to-front tilemap layers with priorities `sorted_pri` drawn with
/// priority bits `1`, `2`, and `4`.
///
/// When `strict_gt` is `true`, a layer occludes the sprite if `spr_pri > layer_pri`;
/// when `false`, if `spr_pri >= layer_pri`.
#[inline]
#[must_use]
pub const fn k053251_sprite_mask(spr_pri: u8, sorted_pri: [u8; 3], strict_gt: bool) -> u32 {
    let mut mask = 0u32;
    let b0 = if strict_gt { spr_pri > sorted_pri[0] } else { spr_pri >= sorted_pri[0] };
    let b1 = if strict_gt { spr_pri > sorted_pri[1] } else { spr_pri >= sorted_pri[1] };
    let b2 = if strict_gt { spr_pri > sorted_pri[2] } else { spr_pri >= sorted_pri[2] };
    if b0 {
        mask |= PMASK_1;
    }
    if b1 {
        mask |= PMASK_2;
    }
    if b2 {
        mask |= PMASK_4;
    }
    mask
}

/// Computes a `K053251` `prio_mask` matching the classic MAME `tmnt2` / `simpsons` /
/// `vendetta` / `xmen` convention where `sorted_pri` has layers `[0, 1, 2]` drawn into
/// priority bitmap values `0`, `1`, `2` (or `1`, `2`, `4`) and the sprite is tested
/// against `bg_pri[0..3]`.
///
/// Matches `k053251_get_priority`: lower number = closer to viewer (higher visual priority).
#[inline]
#[must_use]
pub fn k053251_channel_pri(k053251: &K053251, ci: usize) -> u8 {
    k053251.get_priority(ci)
}

/// Packs a standard Konami active-low 8-bit player input byte:
/// - bit 0: Left
/// - bit 1: Right
/// - bit 2: Up
/// - bit 3: Down
/// - bit 4: Button 1
/// - bit 5: Button 2
/// - bit 6: Button 3 (when `include_btn3` is `true`)
/// - bit 7: Start (when `include_start` is `true`)
#[inline]
#[must_use]
pub const fn pack_konami_player(pad: ArcadePad, include_btn3: bool, include_start: bool) -> u8 {
    let mut v = 0xFFu8;
    if pad.has(ArcadePad::LEFT) {
        v &= !0x01;
    }
    if pad.has(ArcadePad::RIGHT) {
        v &= !0x02;
    }
    if pad.has(ArcadePad::UP) {
        v &= !0x04;
    }
    if pad.has(ArcadePad::DOWN) {
        v &= !0x08;
    }
    if pad.has(ArcadePad::BTN1) {
        v &= !0x10;
    }
    if pad.has(ArcadePad::BTN2) {
        v &= !0x20;
    }
    if include_btn3 && pad.has(ArcadePad::BTN3) {
        v &= !0x40;
    }
    if include_start && pad.has(ArcadePad::START) {
        v &= !0x80;
    }
    v
}

// ---------------------------------------------------------------------------
// ER5911 128x8-bit Serial EEPROM (GI / Microchip ER5911 in 8-bit ORG=0 mode)
// ---------------------------------------------------------------------------

const ER_RESET: u8 = 0;
const ER_WAIT_START: u8 = 1;
const ER_WAIT_CMD: u8 = 2;
const ER_READ_DATA: u8 = 3;
const ER_WAIT_DATA: u8 = 4;
const ER_WAIT_DONE: u8 = 5;

const CMD_INVALID: u8 = 0;
const CMD_READ: u8 = 1;
const CMD_WRITE: u8 = 2;
const CMD_LOCK: u8 = 3;
const CMD_UNLOCK: u8 = 4;
const CMD_ERASEALL: u8 = 5;

/// General Instrument / Microchip `ER5911` 128x8-bit Microwire serial EEPROM.
///
/// Protocol parameters match MAME `eepromser.cpp` (`BSD-3-Clause`):
/// - 8-bit data width (`128` bytes, 7-bit memory address),
/// - 9-bit command address field after the 2-bit opcode (11 bits total after the start bit),
/// - Opcode `3` acts as `WRITE` (rather than 93C46 `ERASE`),
/// - Dummy `0` bit on `DO` immediately after a `READ` command, followed by MSB-first data
///   bits with continuous address streaming while `CS` remains asserted,
/// - Simultaneous `CS` rising + `CLK` rising edge does not consume a start bit.
#[derive(Clone, Debug)]
pub struct Er5911 {
    /// 128 bytes of non-volatile EEPROM memory.
    pub data: Vec<u8>,
    cs: bool,
    clk: bool,
    di: bool,
    do_out: bool,
    locked: bool,
    state: u8,
    cmd: u8,
    address: u16,
    cmd_accum: u32,
    bits_accum: u8,
    shift_reg: u32,
    /// Streaming read enabled (standard on ER5911).
    pub streaming: bool,
}

impl Default for Er5911 {
    fn default() -> Self {
        Self::new()
    }
}

impl Er5911 {
    /// Size of the ER5911 EEPROM in bytes (`128`).
    pub const SIZE: usize = 128;

    /// Creates a blank (`0xFF`-erased) ER5911 EEPROM.
    #[must_use]
    pub fn new() -> Self {
        Self {
            data: vec![0xFF; Self::SIZE],
            cs: false,
            clk: false,
            di: false,
            do_out: true,
            locked: true,
            state: ER_RESET,
            cmd: CMD_INVALID,
            address: 0,
            cmd_accum: 0,
            bits_accum: 0,
            shift_reg: 0,
            streaming: true,
        }
    }

    /// Resets serial bus state while keeping stored EEPROM bytes intact.
    pub fn reset_bus(&mut self) {
        self.cs = false;
        self.clk = false;
        self.di = false;
        self.do_out = true;
        self.locked = true;
        self.state = ER_RESET;
        self.cmd = CMD_INVALID;
        self.address = 0;
        self.cmd_accum = 0;
        self.bits_accum = 0;
        self.shift_reg = 0;
    }

    /// Loads up to 128 bytes of EEPROM contents (e.g. from `.nv` ROM region or `.sav`).
    pub fn load(&mut self, bytes: &[u8]) {
        if bytes.is_empty() {
            return;
        }
        let n = bytes.len().min(Self::SIZE);
        self.data[..n].copy_from_slice(&bytes[..n]);
    }

    /// Returns `true` if EEPROM memory is completely erased (all `0x00` or all `0xFF`).
    #[must_use]
    pub fn is_blank(&self) -> bool {
        self.data.iter().all(|&b| b == 0x00) || self.data.iter().all(|&b| b == 0xFF)
    }

    /// Drives `CS`, `CLK`, and `DI` pins simultaneously (common on Konami I/O ports).
    pub fn write_lines(&mut self, cs: bool, clk: bool, di: bool) {
        let prev_cs = self.cs;
        let prev_clk = self.clk;
        self.di = di;
        self.cs = cs;
        self.clk = clk;

        let cs_rise = cs && !prev_cs;
        let cs_fall = !cs && prev_cs;
        let clk_rise = clk && !prev_clk;

        if cs_fall {
            self.state = ER_RESET;
            self.do_out = true;
            return;
        }
        if cs_rise {
            // Per MAME eepromser.cpp: CS rising enters WAIT_START and ignores a simultaneous CLK rise.
            self.state = ER_WAIT_START;
            self.do_out = true;
            return;
        }
        if !cs || !clk_rise {
            return;
        }

        match self.state {
            ER_WAIT_START => {
                if self.di {
                    self.cmd_accum = 0;
                    self.bits_accum = 0;
                    self.state = ER_WAIT_CMD;
                }
            }
            ER_WAIT_CMD => {
                self.cmd_accum = (self.cmd_accum << 1) | u32::from(self.di);
                self.bits_accum += 1;
                // 2 opcode bits + 9 command-address bits = 11 bits
                if self.bits_accum == 11 {
                    self.execute_command();
                }
            }
            ER_READ_DATA => {
                let bit_idx = usize::from(self.bits_accum);
                self.bits_accum = self.bits_accum.wrapping_add(1);
                if bit_idx.is_multiple_of(8) && (bit_idx == 0 || self.streaming) {
                    let addr = (usize::from(self.address) + (bit_idx / 8)) & 0x7F;
                    self.shift_reg = u32::from(self.data[addr]) << 24;
                } else {
                    self.shift_reg = (self.shift_reg << 1) | 1;
                }
                self.do_out = (self.shift_reg & 0x8000_0000) != 0;
            }
            ER_WAIT_DATA => {
                self.shift_reg = (self.shift_reg << 1) | u32::from(self.di);
                self.bits_accum += 1;
                if self.bits_accum == 8 {
                    let byte = (self.shift_reg & 0xFF) as u8;
                    if self.cmd == CMD_WRITE && !self.locked {
                        let addr = usize::from(self.address) & 0x7F;
                        self.data[addr] = byte;
                    }
                    self.state = ER_WAIT_DONE;
                    self.do_out = true;
                }
            }
            _ => {}
        }
    }

    fn execute_command(&mut self) {
        let addr_field = (self.cmd_accum & 0x1FF) as u16;
        let opcode = (self.cmd_accum >> 9) & 0x03;
        self.address = addr_field & 0x7F;
        self.bits_accum = 0;

        self.cmd = match opcode {
            0 => {
                self.address = 0;
                match (addr_field >> 7) & 0x03 {
                    0 => CMD_LOCK,
                    2 => CMD_ERASEALL,
                    3 => CMD_UNLOCK,
                    _ => CMD_INVALID,
                }
            }
            1 | 3 => CMD_WRITE,
            2 => CMD_READ,
            _ => CMD_INVALID,
        };

        match self.cmd {
            CMD_READ => {
                // Dummy 0 bit appears on DO before first read clock.
                self.shift_reg = 0;
                self.do_out = false;
                self.state = ER_READ_DATA;
            }
            CMD_WRITE => {
                self.shift_reg = 0;
                self.state = ER_WAIT_DATA;
            }
            CMD_LOCK => {
                self.locked = true;
                self.state = ER_RESET;
            }
            CMD_UNLOCK => {
                self.locked = false;
                self.state = ER_RESET;
            }
            CMD_ERASEALL => {
                if !self.locked {
                    self.data.fill(0xFF);
                }
                self.state = ER_WAIT_DONE;
                self.do_out = true;
            }
            _ => {
                self.state = ER_RESET;
            }
        }
    }

    /// Reads the `DO` (serial data out) pin.
    #[inline]
    #[must_use]
    pub const fn do_read(&self) -> bool {
        self.do_out
    }

    /// Reads the `RDY/BUSY` pin (always ready = `true` in instant-write emulation).
    #[inline]
    #[must_use]
    pub const fn ready_read(&self) -> bool {
        true
    }
}

impl Stateful for Er5911 {
    fn state(&mut self, io: &mut StateIo) {
        io.bytes(&mut self.data);
        self.cs.state(io);
        self.clk.state(io);
        self.di.state(io);
        self.do_out.state(io);
        self.locked.state(io);
        self.state.state(io);
        self.cmd.state(io);
        self.address.state(io);
        self.cmd_accum.state(io);
        self.bits_accum.state(io);
        self.shift_reg.state(io);
    }
}

// ---------------------------------------------------------------------------
// Audio resampling helpers (native chip sample rates -> 44.1 kHz AudioMixer)
// ---------------------------------------------------------------------------

/// Renders `native_frames` stereo samples from a `Ym2151` into `scratch` and mixes into `mixer`.
pub fn mix_ym2151(
    mixer: &mut AudioMixer,
    ym: &mut Ym2151,
    clock_hz: f64,
    scratch: &mut Vec<i16>,
    gain_q8: i32,
) {
    let native_frames = ((clock_hz / 64.0) / K052109_REFRESH_HZ).round().max(1.0) as usize;
    scratch.clear();
    scratch.reserve(native_frames * 2);
    for _ in 0..native_frames {
        let (l, r) = ym.step_sample();
        scratch.push(l);
        scratch.push(r);
    }
    mixer.mix_resampled_stereo(scratch, gain_q8);
}

/// Renders one frame of `Opl` (`YM3812`) mono samples into `scratch` and mixes into `mixer`.
pub fn mix_opl(
    mixer: &mut AudioMixer,
    opl: &mut Opl,
    clock_hz: f64,
    scratch: &mut Vec<i16>,
    gain_q8: i32,
) {
    let native_frames = ((clock_hz / f64::from(opl.clocks_per_sample())) / K052109_REFRESH_HZ)
        .round()
        .max(1.0) as usize;
    scratch.clear();
    scratch.reserve(native_frames);
    for _ in 0..native_frames {
        scratch.push(opl.step_sample());
    }
    mixer.mix_resampled_mono(scratch, gain_q8);
}

/// Renders one frame of `K007232` stereo samples into `scratch` and mixes into `mixer`.
pub fn mix_k007232(
    mixer: &mut AudioMixer,
    chip: &mut K007232,
    rom: &[u8],
    scratch: &mut Vec<i16>,
    gain_q8: i32,
) {
    let native_frames = (chip.sample_rate() / K052109_REFRESH_HZ).round().max(1.0) as usize;
    scratch.clear();
    scratch.reserve(native_frames * 2);
    for _ in 0..native_frames {
        let (l, r) = chip.step_sample_stereo(rom);
        scratch.push(l);
        scratch.push(r);
    }
    mixer.mix_resampled_stereo(scratch, gain_q8);
}

/// Renders one frame of `K053260` stereo samples into `scratch` and mixes into `mixer`.
pub fn mix_k053260(
    mixer: &mut AudioMixer,
    chip: &mut K053260,
    rom: &[u8],
    scratch: &mut Vec<i16>,
    gain_q8: i32,
) {
    let native_frames = (chip.sample_rate() / K052109_REFRESH_HZ).round().max(1.0) as usize;
    scratch.clear();
    scratch.reserve(native_frames * 2);
    for _ in 0..native_frames {
        let (l, r) = chip.step_sample_stereo(rom);
        scratch.push(l);
        scratch.push(r);
    }
    mixer.mix_resampled_stereo(scratch, gain_q8);
}

/// Renders one frame of `K054539` stereo samples into `scratch` and mixes into `mixer`.
pub fn mix_k054539(
    mixer: &mut AudioMixer,
    chip: &mut K054539,
    rom: &[u8],
    scratch: &mut Vec<i16>,
    gain_q8: i32,
) {
    let native_frames = (chip.sample_rate() / K052109_REFRESH_HZ).round().max(1.0) as usize;
    scratch.clear();
    scratch.reserve(native_frames * 2);
    for _ in 0..native_frames {
        let (l, r) = chip.step_sample_stereo(rom);
        scratch.push(l);
        scratch.push(r);
    }
    mixer.mix_resampled_stereo(scratch, gain_q8);
}

/// Renders one frame of `Upd7759` mono samples into `scratch` and mixes into `mixer`.
pub fn mix_upd7759(
    mixer: &mut AudioMixer,
    chip: &mut Upd7759,
    clock_hz: f64,
    rom: &[u8],
    scratch: &mut Vec<i16>,
    gain_q8: i32,
) {
    let native_frames = ((clock_hz / f64::from(chip.clocks_per_sample())) / K052109_REFRESH_HZ)
        .round()
        .max(1.0) as usize;
    scratch.clear();
    scratch.reserve(native_frames);
    for _ in 0..native_frames {
        scratch.push(chip.step_sample(rom));
    }
    mixer.mix_resampled_mono(scratch, gain_q8);
}

/// Creates a standard `AudioMixer` at `DEFAULT_SAMPLE_RATE` (`44_100` Hz).
#[must_use]
pub fn new_mixer() -> AudioMixer {
    AudioMixer::new(DEFAULT_SAMPLE_RATE)
}
