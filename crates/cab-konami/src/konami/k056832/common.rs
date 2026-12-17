//! Shared helpers for Konami `K056832` / `K054156` late-16-bit arcade boards.
//!
//! Includes:
//! - [`Er5911`]: 128-byte 8-bit Microwire serial EEPROM with 9-bit command address
//!   and separate `READY/BUSY` pin (`ER5911` as used on Konami GX067/GX068/GX069/GX128/GX151/GX191).
//! - Priority layer sorters (`konami_sortlayers3`, `konami_sortlayers4`, `konami_sortlayers5`).
//! - Standard Konami 16-bit player input packing (`konami16_player_byte`).
//! - ROM interleaving helpers (`interleave_64_word`, `assemble_mystwarr_tiles_raw`,
//!   `decode_mystwarr_5bpp_tiles`, `combine_gx_5bpp_sprites`).
//! - Alpha-blended `K056832` tilemap draw helper (`draw_k056832_layer_alpha`).
//!
//! Hardware facts derived from audited MAME `mame0289` (`eepromser.cpp`, `konami_helper.h`,
//! `mystwarr_v.cpp`, `k053246_k053247_k055673.cpp`, all `BSD-3-Clause`).

use forge_konami_snd::K054539;
use forge_state::{StateIo, Stateful};

use crate::ArcadePad;
use crate::konami::chips::k056832::K056832Tile;
use crate::konami::chips::{
    GfxBank, K056832, K056832Bpp, KonamiPalette, KonamiSurface, alpha_blend,
};

// ---------------------------------------------------------------------------
// ER5911 128x8-bit Microwire Serial EEPROM (9-bit address frame)
// ---------------------------------------------------------------------------

const ER_STATE_RESET: u8 = 0;
const ER_STATE_WAIT_START: u8 = 1;
const ER_STATE_WAIT_CMD: u8 = 2;
const ER_STATE_READING: u8 = 3;
const ER_STATE_WAIT_DATA: u8 = 4;
const ER_STATE_DONE: u8 = 5;

/// Konami-used `ER5911` 128x8-bit Microwire serial EEPROM.
///
/// Unlike a 93C46 (7 address bits), the `ER5911` in 8-bit mode shifts a 2-bit
/// opcode + 9-bit address frame (11 bits after the start bit), maps opcode `3`
/// to `WRITE` (no per-cell erase), and provides an independent `READY` output.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Er5911 {
    /// Persistent 128-byte EEPROM storage.
    pub data: [u8; 128],
    cs: bool,
    clk: bool,
    di: bool,
    state: u8,
    bits_accum: u8,
    cmd_addr: u16,
    addr: u8,
    shift_reg: u32,
    locked: bool,
    do_bit: bool,
}

impl Default for Er5911 {
    fn default() -> Self {
        Self::new()
    }
}

impl Er5911 {
    /// Creates an erased (`0xFF`) `ER5911` EEPROM.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            data: [0xFF; 128],
            cs: false,
            clk: false,
            di: false,
            state: ER_STATE_RESET,
            bits_accum: 0,
            cmd_addr: 0,
            addr: 0,
            shift_reg: 0,
            locked: true,
            do_bit: true,
        }
    }

    /// Resets serial bus state while preserving stored EEPROM contents.
    pub fn reset_bus(&mut self) {
        self.cs = false;
        self.clk = false;
        self.di = false;
        self.state = ER_STATE_RESET;
        self.bits_accum = 0;
        self.cmd_addr = 0;
        self.addr = 0;
        self.shift_reg = 0;
        self.locked = true;
        self.do_bit = true;
    }

    /// Loads saved or factory-default EEPROM bytes (up to 128 bytes).
    pub fn load(&mut self, src: &[u8]) {
        if src.is_empty() {
            return;
        }
        let n = src.len().min(self.data.len());
        self.data[..n].copy_from_slice(&src[..n]);
    }

    /// Returns the raw 128-byte EEPROM buffer.
    #[inline]
    #[must_use]
    pub const fn data(&self) -> &[u8] {
        &self.data
    }

    /// Returns the `DO` pin logic level (`true` = high / pull-up).
    #[inline]
    #[must_use]
    pub const fn do_read(&self) -> bool {
        self.do_bit
    }

    /// Returns the dedicated `READY/BUSY` pin (`true` = ready; writes finish immediately).
    #[inline]
    #[must_use]
    pub const fn ready_read(&self) -> bool {
        true
    }

    /// Drives `(cs, clk, di)` from a single CPU latch write.
    ///
    /// Matches hardware/MAME edge precedence: a rising `CLK` edge on the exact
    /// same write that asserts `CS` is ignored so games asserting `CS | CLK`
    /// simultaneously do not spuriously latch a start bit.
    pub fn write_lines(&mut self, cs: bool, clk: bool, di: bool) {
        self.di = di;
        if !cs {
            if self.cs {
                self.state = ER_STATE_RESET;
                self.do_bit = true;
            }
            self.cs = false;
            self.clk = clk;
            return;
        }

        if !self.cs {
            // CS rising edge: enter WAIT_START and ignore simultaneous CLK edge.
            self.cs = true;
            self.clk = clk;
            self.state = ER_STATE_WAIT_START;
            self.do_bit = true;
            return;
        }

        let rising_clk = clk && !self.clk;
        self.clk = clk;
        if rising_clk {
            self.clock_rising();
        }
    }

    fn clock_rising(&mut self) {
        match self.state {
            ER_STATE_WAIT_START => {
                if self.di {
                    self.cmd_addr = 0;
                    self.bits_accum = 0;
                    self.state = ER_STATE_WAIT_CMD;
                    self.do_bit = true;
                }
            }
            ER_STATE_WAIT_CMD => {
                self.cmd_addr = (self.cmd_addr << 1) | u16::from(self.di);
                self.bits_accum += 1;
                if self.bits_accum == 11 {
                    self.execute_command();
                }
            }
            ER_STATE_READING => {
                let bit_index = self.bits_accum;
                self.bits_accum = self.bits_accum.wrapping_add(1);
                if bit_index == 0 {
                    let byte = self.data[usize::from(self.addr & 0x7F)];
                    self.shift_reg = u32::from(byte) << 24;
                } else {
                    self.shift_reg = (self.shift_reg << 1) | 1;
                }
                self.do_bit = (self.shift_reg & 0x8000_0000) != 0;
            }
            ER_STATE_WAIT_DATA => {
                self.shift_reg = (self.shift_reg << 1) | u32::from(self.di);
                self.bits_accum += 1;
                if self.bits_accum == 8 {
                    if !self.locked {
                        self.data[usize::from(self.addr & 0x7F)] = self.shift_reg as u8;
                    }
                    self.state = ER_STATE_DONE;
                    self.do_bit = true;
                }
            }
            _ => {}
        }
    }

    fn execute_command(&mut self) {
        let opcode = (self.cmd_addr >> 9) & 3;
        let raw_addr = self.cmd_addr & 0x01FF;
        self.addr = (raw_addr & 0x7F) as u8;
        match opcode {
            0 => {
                match (raw_addr >> 7) & 3 {
                    0 => self.locked = true,
                    2 => {
                        if !self.locked {
                            self.data.fill(0xFF);
                        }
                    }
                    3 => self.locked = false,
                    _ => {}
                }
                self.state = ER_STATE_DONE;
                self.do_bit = true;
            }
            1 | 3 => {
                // ER5911 maps both opcode 1 and opcode 3 to WRITE.
                self.shift_reg = 0;
                self.bits_accum = 0;
                self.state = ER_STATE_WAIT_DATA;
                self.do_bit = true;
            }
            2 => {
                // READ: output dummy 0 bit on DO until first data clock.
                self.shift_reg = 0;
                self.bits_accum = 0;
                self.state = ER_STATE_READING;
                self.do_bit = false;
            }
            _ => {
                self.state = ER_STATE_DONE;
                self.do_bit = true;
            }
        }
    }
}

impl Stateful for Er5911 {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"ER59", 1, |io, _| {
            io.bytes(&mut self.data);
            self.cs.state(io);
            self.clk.state(io);
            self.di.state(io);
            self.state.state(io);
            self.bits_accum.state(io);
            self.cmd_addr.state(io);
            self.addr.state(io);
            self.shift_reg.state(io);
            self.locked.state(io);
            self.do_bit.state(io);
        });
    }
}

// ---------------------------------------------------------------------------
// K054539 Port Wrapper (32 KiB Internal RAM, ROM Readback, and 0x227 Timer)
// ---------------------------------------------------------------------------

/// Native `K054539` timer frequency unit (`48_000 / 14_400 = 10/3 Hz` at `18.432 MHz`).
const K054539_TIMER_UNIT_HZ: f64 = 48_000.0 / 14_400.0;

/// Wraps [`K054539`] with MAME-accurate `0x22D`/`0x22E` 32 KiB RAM & sample ROM readback
/// and the programmable `0x227` / `0x22F` bit 5 timer IRQ generator.
#[derive(Clone)]
pub struct K054539Port {
    /// Underlying 8-channel stereo PCM/DPCM synthesizer.
    pub chip: K054539,
    /// 32 KiB internal RAM tested by Konami POST via `rom_addr == 0x80` (`0x22D`/`0x22E`).
    pub ram: Vec<u8>,
    /// Timer period register (`0x227`).
    pub reg_227: u8,
    /// Control register mirror (`0x22F`: bit 4 = ROM/RAM readback enable, bit 5 = timer enable).
    pub reg_22f: u8,
    /// Bank / RAM select written to `0x22E` (`0x80` = internal RAM, else PCM ROM bank).
    pub rom_addr: u8,
    /// Auto-incrementing 17-bit address pointer (`0..0x20000`).
    pub cur_ptr: u32,
    /// Current square-wave timer output state (`0` or `1`).
    pub timer_state: bool,
    /// Fractional half-period accumulator.
    pub timer_phase: f64,
}

impl Default for K054539Port {
    fn default() -> Self {
        Self::new()
    }
}

impl K054539Port {
    /// Creates a reset `K054539Port`.
    #[must_use]
    pub fn new() -> Self {
        Self {
            chip: K054539::new(),
            ram: vec![0; 0x8000],
            reg_227: 0,
            reg_22f: 0,
            rom_addr: 0,
            cur_ptr: 0,
            timer_state: false,
            timer_phase: 0.0,
        }
    }

    /// Resets chip registers, 32 KiB internal RAM, and timer state.
    pub fn reset(&mut self) {
        self.chip.reset();
        self.ram.fill(0);
        self.reg_227 = 0;
        self.reg_22f = 0;
        self.rom_addr = 0;
        self.cur_ptr = 0;
        self.timer_state = false;
        self.timer_phase = 0.0;
    }

    #[inline]
    const fn ram_addr(cur_ptr: u32) -> usize {
        ((cur_ptr & 0x3FFF) | ((cur_ptr & 0x1_0000) >> 2)) as usize
    }

    /// Reads one `K054539` register (`0x000..=0x22F`) with exact `0x22D` RAM/ROM readback.
    pub fn read(&mut self, reg: u16, pcm_rom: &[u8]) -> u8 {
        if reg == 0x22D {
            if (self.reg_22f & 0x10) != 0 {
                let res = if self.rom_addr == 0x80 {
                    self.ram[Self::ram_addr(self.cur_ptr)]
                } else if pcm_rom.is_empty() {
                    0
                } else {
                    let idx = (usize::from(self.rom_addr) * 0x20000 + self.cur_ptr as usize)
                        % pcm_rom.len();
                    pcm_rom[idx]
                };
                self.cur_ptr = (self.cur_ptr + 1) & 0x1_FFFF;
                return res;
            }
            return 0;
        }
        self.chip.read(reg)
    }

    /// Writes one `K054539` register (`0x000..=0x22F`), handling `0x227`, `0x22D`, `0x22E`, `0x22F`.
    pub fn write(&mut self, reg: u16, val: u8, pcm_rom: &[u8]) {
        match reg {
            0x227 => {
                self.reg_227 = val;
                self.timer_phase = 0.0;
                self.timer_state = false;
            }
            0x22D => {
                if self.rom_addr == 0x80 {
                    let idx = Self::ram_addr(self.cur_ptr);
                    self.ram[idx] = val;
                }
                self.cur_ptr = (self.cur_ptr + 1) & 0x1_FFFF;
                return;
            }
            0x22E => {
                self.rom_addr = val;
                self.cur_ptr = 0;
                return;
            }
            0x22F => {
                self.reg_22f = val;
                if (val & 0x20) == 0 {
                    self.timer_state = false;
                }
            }
            _ => {}
        }
        self.chip.write(reg, val, Some(pcm_rom));
    }

    /// Advances the programmable `0x227` timer by `elapsed_secs`, returning `true` if a
    /// rising edge (`0 -> 1`) occurred while `0x22F` bit 5 is set.
    pub fn advance_timer(&mut self, elapsed_secs: f64) -> bool {
        if (self.reg_22f & 0x20) == 0 {
            self.timer_state = false;
            return false;
        }
        let freq_hz = (38.0 + f64::from(self.reg_227)) * K054539_TIMER_UNIT_HZ;
        self.timer_phase += elapsed_secs * freq_hz * 2.0;
        let mut rising = false;
        while self.timer_phase >= 1.0 {
            self.timer_phase -= 1.0;
            let next = !self.timer_state;
            if !self.timer_state && next {
                rising = true;
            }
            self.timer_state = next;
        }
        rising
    }

    /// Advances the audio synthesizer by one 48 kHz stereo sample `(ch0, ch1)`.
    #[inline]
    pub fn step_sample_stereo(&mut self, pcm_rom: &[u8]) -> (i16, i16) {
        self.chip.step_sample_stereo(pcm_rom)
    }
}

impl Stateful for K054539Port {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"K539", 1, |io, _| {
            self.chip.state(io);
            io.bytes(&mut self.ram);
            self.reg_227.state(io);
            self.reg_22f.state(io);
            self.rom_addr.state(io);
            self.cur_ptr.state(io);
            self.timer_state.state(io);
            let mut tp = self.timer_phase.to_bits();
            tp.state(io);
            self.timer_phase = f64::from_bits(tp);
        });
    }
}

// ---------------------------------------------------------------------------
// Priority Layer Sorters (matching MAME konami_helper.h)
// ---------------------------------------------------------------------------

/// Sorts 3 layers into back-to-front draw order (descending priority value, strict `<`).
#[inline]
pub fn konami_sortlayers3(layer: &mut [i32; 3], pri: &mut [i32; 3]) {
    if pri[0] < pri[1] {
        pri.swap(0, 1);
        layer.swap(0, 1);
    }
    if pri[0] < pri[2] {
        pri.swap(0, 2);
        layer.swap(0, 2);
    }
    if pri[1] < pri[2] {
        pri.swap(1, 2);
        layer.swap(1, 2);
    }
}

/// Sorts 4 layers into back-to-front draw order (descending priority value, `<=`).
#[inline]
pub fn konami_sortlayers4(layer: &mut [i32; 4], pri: &mut [i32; 4]) {
    for a in 0..3 {
        for b in (a + 1)..4 {
            if pri[a] <= pri[b] {
                pri.swap(a, b);
                layer.swap(a, b);
            }
        }
    }
}

/// Sorts 5 layers into back-to-front draw order (descending priority value, `<=`).
#[inline]
pub fn konami_sortlayers5(layer: &mut [i32; 5], pri: &mut [i32; 5]) {
    for a in 0..4 {
        for b in (a + 1)..5 {
            if pri[a] <= pri[b] {
                pri.swap(a, b);
                layer.swap(a, b);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Input Helpers
// ---------------------------------------------------------------------------

/// Packs one player's `ArcadePad` into the standard active-low Konami 8-bit port byte:
/// `bit 0=Left, 1=Right, 2=Up, 3=Down, 4=Btn1, 5=Btn2, 6=Btn3, 7=Start`.
#[inline]
#[must_use]
pub const fn konami16_player_byte(pad: ArcadePad, has_btn3: bool, has_start: bool) -> u8 {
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
    if has_btn3 && pad.has(ArcadePad::BTN3) {
        v &= !0x40;
    }
    if has_start && pad.has(ArcadePad::START) {
        v &= !0x80;
    }
    v
}

// ---------------------------------------------------------------------------
// ROM Interleave / Decoding Helpers
// ---------------------------------------------------------------------------

/// Interleaves 4 16-bit word ROM slices matching MAME `ROM_LOAD64_WORD`
/// (`offset +0`, `+2`, `+4`, `+6`, stride 8).
#[must_use]
pub fn interleave_64_word(w0: &[u8], w1: &[u8], w2: &[u8], w3: &[u8]) -> Vec<u8> {
    let n_words = (w0.len().max(w1.len()).max(w2.len()).max(w3.len())) / 2;
    let mut out = vec![0u8; n_words * 8];
    let lanes = [w0, w1, w2, w3];
    for (lane_idx, lane) in lanes.iter().enumerate() {
        let words = lane.len() / 2;
        for i in 0..words {
            let dst = i * 8 + lane_idx * 2;
            out[dst] = lane[i * 2];
            out[dst + 1] = lane[i * 2 + 1];
        }
    }
    out
}

/// Assembles raw `mystwarr`-family 5-byte-stride tile ROMs from 2 word lanes and optional 5th-bit byte lane.
///
/// When `reverse_words` is `true`, matches `ROM_LOADTILE_WORD` (`ROM_GROUPWORD | ROM_SKIP(3) | ROM_REVERSE`)
/// where each 16-bit word from `w0`/`w1` is byte-swapped into offsets `5*i + 0..2` and `5*i + 2..4`.
/// When `reverse_words` is `false`, writes bytes in-order (for split hi/lo bootleg dumps).
#[must_use]
pub fn assemble_mystwarr_tiles_raw(
    w0: &[u8],
    w1: &[u8],
    b2: &[u8],
    total_len: usize,
    reverse_words: bool,
) -> Vec<u8> {
    let mut out = vec![0u8; total_len];
    let n0 = w0.len() / 2;
    for i in 0..n0 {
        let dst = i * 5;
        if dst + 1 < total_len {
            if reverse_words {
                out[dst] = w0[i * 2 + 1];
                out[dst + 1] = w0[i * 2];
            } else {
                out[dst] = w0[i * 2];
                out[dst + 1] = w0[i * 2 + 1];
            }
        }
    }
    let n1 = w1.len() / 2;
    for i in 0..n1 {
        let dst = i * 5 + 2;
        if dst + 1 < total_len {
            if reverse_words {
                out[dst] = w1[i * 2 + 1];
                out[dst + 1] = w1[i * 2];
            } else {
                out[dst] = w1[i * 2];
                out[dst + 1] = w1[i * 2 + 1];
            }
        }
    }
    for (i, &byte) in b2.iter().enumerate() {
        let dst = i * 5 + 4;
        if dst < total_len {
            out[dst] = byte;
        }
    }
    out
}

/// Decodes raw `mystwarr`-family 5bpp tile ROM (chunky 4bpp + planar 5th bit) into a `GfxBank`.
///
/// Leaves `raw` untouched so `K056832::mw_rom_word_r` checksum readback passes on original ROM bytes.
#[must_use]
pub fn decode_mystwarr_5bpp_tiles(raw: &[u8]) -> GfxBank {
    let len = (raw.len() / 5) * 5;
    let mut decoded = vec![0u8; len];
    let mut i = 0;
    while i + 4 < len {
        let s0 = raw[i];
        let s1 = raw[i + 1];
        let s2 = raw[i + 2];
        let s3 = raw[i + 3];
        let d0 = (s0 & 0x80)
            | ((s0 & 0x08) << 3)
            | ((s1 & 0x80) >> 2)
            | ((s1 & 0x08) << 1)
            | ((s2 & 0x80) >> 4)
            | ((s2 & 0x08) >> 1)
            | ((s3 & 0x80) >> 6)
            | ((s3 & 0x08) >> 3);
        let d1 = ((s0 & 0x40) << 1)
            | ((s0 & 0x04) << 4)
            | ((s1 & 0x40) >> 1)
            | ((s1 & 0x04) << 2)
            | ((s2 & 0x40) >> 3)
            | (s2 & 0x04)
            | ((s3 & 0x40) >> 5)
            | ((s3 & 0x04) >> 2);
        let d2 = ((s0 & 0x20) << 2)
            | ((s0 & 0x02) << 5)
            | (s1 & 0x20)
            | ((s1 & 0x02) << 3)
            | ((s2 & 0x20) >> 2)
            | ((s2 & 0x02) << 1)
            | ((s3 & 0x20) >> 4)
            | ((s3 & 0x02) >> 1);
        let d3 = ((s0 & 0x10) << 3)
            | ((s0 & 0x01) << 6)
            | ((s1 & 0x10) << 1)
            | ((s1 & 0x01) << 4)
            | ((s2 & 0x10) >> 1)
            | ((s2 & 0x01) << 2)
            | ((s3 & 0x10) >> 3)
            | (s3 & 0x01);

        decoded[i] = d3;
        decoded[i + 1] = d1;
        decoded[i + 2] = d2;
        decoded[i + 3] = d0;
        decoded[i + 4] = raw[i + 4];
        i += 5;
    }
    GfxBank::decode_k056832(&decoded, K056832Bpp::Bpp5)
}

/// Combines raw `K055673` 5bpp sprite ROM (`4bpp` section + `1bpp` 5th-bit section)
/// into interleaved 5-byte chunks for `GfxBank::decode_k055673(..., K055673Layout::Gx5Bpp)`.
#[must_use]
pub fn combine_gx_5bpp_sprites(raw: &[u8]) -> Vec<u8> {
    let size4 = ((raw.len() / 0x10_0000) / 5) * 0x40_0000;
    if size4 == 0 || size4 + size4 / 4 > raw.len() {
        return Vec::new();
    }
    let mut out = vec![0u8; (size4 / 4) * 5];
    let s1 = &raw[..size4];
    let s2 = &raw[size4..size4 + size4 / 4];
    for (i, &hi_byte) in s2.iter().enumerate() {
        let dst = i * 5;
        let src = i * 4;
        out[dst] = s1[src];
        out[dst + 1] = s1[src + 1];
        out[dst + 2] = s1[src + 2];
        out[dst + 3] = s1[src + 3];
        out[dst + 4] = hi_byte;
    }
    out
}

// ---------------------------------------------------------------------------
// Alpha-Blended K056832 Layer Renderer
// ---------------------------------------------------------------------------

/// Renders a `K056832` tilemap layer with alpha blending (`alpha = 0..=255`).
///
/// Mirrors `K056832::draw_layer` geometry, flip, and linescroll math while blending
/// non-transparent tile pixels over the existing framebuffer via [`alpha_blend`].
#[allow(clippy::too_many_arguments)]
pub fn draw_k056832_layer_alpha<F>(
    k056832: &K056832,
    surface: &mut KonamiSurface,
    layer: usize,
    gfx: &GfxBank,
    palette: &KonamiPalette,
    alpha: u8,
    additive: bool,
    category_filter: Option<u8>,
    prio_val: u8,
    prio_mask: u8,
    mut tile_cb: F,
) where
    F: FnMut(usize, usize, usize, bool, bool, u16) -> K056832Tile,
{
    const SHIFTMASKS: [(u32, u16, u32, u16); 4] =
        [(6, 0x3F, 0, 0x00), (4, 0x0F, 2, 0x30), (2, 0x03, 2, 0x3C), (0, 0x00, 2, 0x3F)];

    if layer >= 4 || gfx.count == 0 || alpha == 0 {
        return;
    }
    if alpha == 255 && !additive {
        k056832.draw_layer(
            surface,
            layer,
            gfx,
            palette,
            false,
            category_filter,
            prio_val,
            prio_mask,
            tile_cb,
        );
        return;
    }

    let rowstart = k056832.layer_y[layer];
    let colstart = k056832.layer_x[layer];
    let rowspan = k056832.layer_h[layer] + 1;
    let colspan = k056832.layer_w[layer] + 1;
    let map_w = (colspan * 512) as i32;
    let map_h = (rowspan * 256) as i32;

    let flipy = (k056832.regs[0] & 0x20) != 0;
    let flipx = (k056832.regs[0] & 0x10) != 0;
    let corr_y = if flipy {
        let mut c = i32::from(k056832.regs[0x1E]);
        if (c & 0x400) != 0 {
            c |= !0x7FF;
        }
        c
    } else {
        0
    };
    let corr_x = if flipx {
        let mut c = i32::from(k056832.regs[0x1D]);
        if (c & 0x800) != 0 {
            c |= !0xFFF;
        }
        c
    } else {
        0
    } - k056832.layer_offs[layer][0];

    let dy_total = k056832.dy[layer] + corr_y - k056832.layer_offs[layer][1];
    let scrollbank = if k056832.use_ext_linescroll {
        16
    } else {
        usize::from(((k056832.regs[0x18] >> 1) & 0x0C) | (k056832.regs[0x18] & 3))
    };
    let scrollmode = (k056832.regs[0x05] >> (k056832.lsram_page[layer][0] * 2)) & 3;
    let ls_base = (scrollbank << 12) + (k056832.lsram_page[layer][1] >> 1);

    let fbits = usize::from((k056832.regs[3] >> 6) & 3);
    let (flips, palm1, pals2, palm2) = SHIFTMASKS[fbits];
    let flip_override = (k056832.regs[1] >> (layer * 2)) & 3;

    let w = surface.width as usize;
    let h = surface.height as usize;
    let w_i32 = w as i32;
    let h_i32 = h as i32;
    let origin_x = surface.origin_x;
    let origin_y = surface.origin_y;
    let yextent = 2 * origin_y + h_i32;
    let map_w_pow2 = map_w > 0 && (map_w as u32).is_power_of_two();
    let map_w_mask = map_w - 1;
    let map_h_pow2 = map_h > 0 && (map_h as u32).is_power_of_two();
    let map_h_mask = map_h - 1;
    let ay = if map_h_pow2 { dy_total & map_h_mask } else { dy_total.rem_euclid(map_h) };
    let pal_rgba = palette.rgba.as_slice();
    let pal_len = pal_rgba.len();
    let pal_pow2 = pal_len > 0 && pal_len.is_power_of_two();
    let pal_mask = pal_len.wrapping_sub(1);
    let update_prio = !(prio_mask == 0xFF && prio_val == 0);
    let (fb_pixels, _) = surface.fb.rgba_mut().as_chunks_mut::<4>();
    let prio_buf = &mut surface.prio;

    for sy in 0..h {
        let screen_y = (sy as i32) + origin_y;
        let (page_r, local_y, sdat_y) = if flipy {
            let raw_py = map_h - 1 - screen_y + ay;
            let page_y = if map_h_pow2 { raw_py & map_h_mask } else { raw_py.rem_euclid(map_h) };
            let pr = (page_y >> 8) as usize;
            let ly = ((yextent - 1 - screen_y + ay) & 0xFF) as usize;
            let sdy =
                if rowspan == 1 { ((255 - screen_y) & 0xFF) as usize } else { page_y as usize };
            (pr, ly, sdy)
        } else {
            let raw_wy = screen_y.wrapping_add(dy_total);
            let world_y = if map_h_pow2 { raw_wy & map_h_mask } else { raw_wy.rem_euclid(map_h) };
            ((world_y >> 8) as usize, (world_y & 0xFF) as usize, world_y as usize)
        };

        let line_dx = match scrollmode {
            0 => {
                let sdat_offs = (sdat_y * 2) & 0x3FF;
                let w_hi = k056832.videoram.get(ls_base + sdat_offs).copied().unwrap_or(0);
                let w_lo = k056832.videoram.get(ls_base + sdat_offs + 1).copied().unwrap_or(0);
                ((i32::from(w_hi) << 16) | i32::from(w_lo)).wrapping_add(corr_x)
            }
            2 => {
                let sdat_offs = ((sdat_y & !7) * 2) & 0x3FF;
                let w_hi = k056832.videoram.get(ls_base + sdat_offs).copied().unwrap_or(0);
                let w_lo = k056832.videoram.get(ls_base + sdat_offs + 1).copied().unwrap_or(0);
                ((i32::from(w_hi) << 16) | i32::from(w_lo)).wrapping_add(corr_x)
            }
            _ => k056832.dx[layer].wrapping_add(corr_x),
        };

        let tile_row = local_y >> 3;
        let ty = local_y & 7;
        let row_start = sy * w;
        let dst_rgba = &mut fb_pixels[row_start..row_start + w];
        let dst_prio = &mut prio_buf[row_start..row_start + w];

        let mut sx = 0usize;
        while sx < w {
            let sx_i32 = sx as i32;
            let vx = if flipx { origin_x + w_i32 - 1 - sx_i32 } else { sx_i32 + origin_x };
            let raw_wx = vx.wrapping_add(line_dx);
            let world_x = if map_w_pow2 { raw_wx & map_w_mask } else { raw_wx.rem_euclid(map_w) };
            let local_x = (world_x & 0x1FF) as usize;
            let fine_x = local_x & 7;
            let span = if flipx { (fine_x + 1).min(w - sx) } else { (8 - fine_x).min(w - sx) };

            let page_c = (world_x >> 9) as usize;
            let page_idx = (((rowstart + page_r) & 3) << 2) | ((colstart + page_c) & 3);

            if k056832.layer_assoc {
                if k056832.page_owner[page_idx] != layer as i8 {
                    sx += span;
                    continue;
                }
            } else if k056832.page_owner[page_idx] == -1 {
                sx += span;
                continue;
            }

            let tile_col = local_x >> 3;
            let tile_index = (tile_row << 6) | tile_col;
            let vram_off = (page_idx << 12) + (tile_index << 1);
            let attr = k056832.videoram[vram_off];
            let raw_code = usize::from(k056832.videoram[vram_off + 1]);

            let f = flip_override & ((attr >> flips) & 3);
            let raw_color = usize::from((attr & palm1) | ((attr >> pals2) & palm2));
            let init_fx = (f & 1) != 0;
            let init_fy = (f & 2) != 0;

            let info = tile_cb(layer, raw_code, raw_color, init_fx, init_fy, attr);
            if let Some(want) = category_filter
                && info.category != want
            {
                sx += span;
                continue;
            }
            let tile = gfx.tile(info.code);
            if tile.len() < 64 {
                sx += span;
                continue;
            }
            let py = if info.flip_y { 7 - ty } else { ty };
            let tile_line = &tile[py * 8..py * 8 + 8];
            let pal_base = info.color * 16;
            let start_px = if info.flip_x { 7 - fine_x } else { fine_x };
            let step_forward = flipx == info.flip_x;

            let out_rgba = &mut dst_rgba[sx..sx + span];
            let out_prio = &mut dst_prio[sx..sx + span];

            if gfx.granularity <= 16
                && let Some(pal16) = palette.bank16(pal_base)
            {
                if step_forward {
                    let src = &tile_line[start_px..start_px + span];
                    if update_prio {
                        for k in 0..span {
                            let pen = src[k];
                            if pen != 0 {
                                let rgba = pal16[usize::from(pen) & 0x0F];
                                out_rgba[k] = alpha_blend(out_rgba[k], rgba, alpha, additive);
                                out_prio[k] = (out_prio[k] & prio_mask) | prio_val;
                            }
                        }
                    } else {
                        for (dst, &pen) in out_rgba.iter_mut().zip(src) {
                            if pen != 0 {
                                let rgba = pal16[usize::from(pen) & 0x0F];
                                *dst = alpha_blend(*dst, rgba, alpha, additive);
                            }
                        }
                    }
                } else {
                    for k in 0..span {
                        let pen = tile_line[start_px - k];
                        if pen != 0 {
                            let rgba = pal16[usize::from(pen) & 0x0F];
                            out_rgba[k] = alpha_blend(out_rgba[k], rgba, alpha, additive);
                            if update_prio {
                                out_prio[k] = (out_prio[k] & prio_mask) | prio_val;
                            }
                        }
                    }
                }
            } else {
                for k in 0..span {
                    let px = if step_forward { start_px + k } else { start_px - k };
                    let pen = tile_line[px];
                    if pen != 0 {
                        let idx = pal_base + usize::from(pen);
                        let rgba =
                            if pal_pow2 { pal_rgba[idx & pal_mask] } else { palette.get(idx) };
                        out_rgba[k] = alpha_blend(out_rgba[k], rgba, alpha, additive);
                        if update_prio {
                            out_prio[k] = (out_prio[k] & prio_mask) | prio_val;
                        }
                    }
                }
            }
            sx += span;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn er_send(ee: &mut Er5911, bits: u32, count: u32) {
        for i in (0..count).rev() {
            let di = ((bits >> i) & 1) != 0;
            ee.write_lines(true, false, di);
            ee.write_lines(true, true, di);
            ee.write_lines(true, false, di);
        }
    }

    #[test]
    fn er5911_unlock_write_read_and_savestate() {
        let mut ee = Er5911::new();
        assert!(ee.ready_read());
        assert!(ee.do_read());

        // UNLOCK: start(1) + op(00) + 11_0000000 = 0b1_00_110000000 (12 bits)
        ee.write_lines(false, false, false);
        ee.write_lines(true, true, true); // simultaneous CS+CLK ignored
        ee.write_lines(true, false, false);
        er_send(&mut ee, 0b1001_1000_0000, 12);
        ee.write_lines(false, false, false);

        // WRITE addr 0x25 = 0xA7 using ER5911 opcode 3: start(1) + op(11) + addr(9b) + data(8b)
        ee.write_lines(true, false, false);
        er_send(&mut ee, (1 << 19) | (3 << 17) | (0x25 << 8) | 0xA7, 20);
        ee.write_lines(false, false, false);
        assert_eq!(ee.data[0x25], 0xA7);

        // READ addr 0x25: start(1) + op(10) + addr(9b), then dummy 0, then 8 data bits
        ee.write_lines(true, false, false);
        er_send(&mut ee, (1 << 11) | (2 << 9) | 0x25, 12);
        assert!(!ee.do_read(), "ER5911 READ must present dummy 0 bit");
        let mut got = 0u8;
        for _ in 0..8 {
            ee.write_lines(true, true, false);
            got = (got << 1) | u8::from(ee.do_read());
            ee.write_lines(true, false, false);
        }
        ee.write_lines(false, false, false);
        assert_eq!(got, 0xA7);

        // Savestate roundtrip
        let mut io = StateIo::save();
        ee.state(&mut io);
        let mut restored = Er5911::new();
        let mut load_io = StateIo::load(io.into_bytes());
        restored.state(&mut load_io);
        assert!(load_io.failed().is_none());
        assert_eq!(restored.data[0x25], 0xA7);
    }

    #[test]
    fn k054539_port_ram_rom_timer_and_savestate() {
        let mut port = K054539Port::new();
        let rom = [0x11u8, 0x22, 0x33, 0x44];

        // 0x22F bit 5 gates the programmable 0x227 timer.
        port.write(0x227, 0x40, &rom);
        port.write(0x22F, 0x00, &rom);
        assert!(!port.advance_timer(0.05));
        port.write(0x22F, 0x20, &rom);
        assert!(port.advance_timer(0.05));

        // Enable ROM/RAM readback (0x22F bit 4) and write/read internal 32 KiB RAM at 0x80xxxx.
        port.write(0x22F, 0x30, &rom);
        port.write(0x22E, 0x80, &rom);
        port.write(0x22D, 0x5A, &rom);
        port.write(0x22D, 0xC3, &rom);
        port.write(0x22E, 0x80, &rom);
        assert_eq!(port.read(0x22D, &rom), 0x5A);
        assert_eq!(port.read(0x22D, &rom), 0xC3);

        // External PCM ROM readback when rom_addr != 0x80.
        port.write(0x22E, 0x00, &rom);
        assert_eq!(port.read(0x22D, &rom), 0x11);
        assert_eq!(port.read(0x22D, &rom), 0x22);

        // Savestate roundtrip preserves internal RAM and registers.
        let mut io = StateIo::save();
        port.state(&mut io);
        let mut restored = K054539Port::new();
        let mut load_io = StateIo::load(io.into_bytes());
        restored.state(&mut load_io);
        assert!(load_io.failed().is_none());
        restored.write(0x22E, 0x80, &rom);
        assert_eq!(restored.read(0x22D, &rom), 0x5A);
        assert_eq!(restored.read(0x22D, &rom), 0xC3);
    }
}
