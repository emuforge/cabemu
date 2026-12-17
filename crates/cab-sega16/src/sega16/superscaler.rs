//! Sega Super Scaler arcade board drivers:
//!
//! - `sega_hangon`: Hang-On, Space Harrier, Enduro Racer, and Super Hang-On conversion boards
//! - `sega_outrun`: OutRun, Super Hang-On, and Turbo OutRun
//! - `sega_xboard`: After Burner I/II, Thunder Blade, Line of Fire, Super Monaco GP, A.B. Cop,
//!   GP Rider, Last Survivor, Racing Hero, and Royal Ascot
//! - `sega_yboard`: Power Drift, Galaxy Force II, G-LOC, Rail Chase, and Strike Fighter
//!
//! Hardware architecture, memory maps, interrupt schedules, video mixing, custom I/O chips,
//! and input layouts are derived from audited MAME `mame0289` (`src/mame/sega/segahang.cpp`,
//! `segaorun.cpp`, `segaxbd.cpp`, `segaybd.cpp`, `sega16sp.cpp`, `segaic16.cpp`, `segaic16_m.cpp`,
//! `315_5195.cpp`, `src/devices/machine/adc0804.cpp/.h`, `cxd1095.cpp`, `msm6253.cpp`,
//! `src/devices/sound/segapcm.h`, BSD-3-Clause).

use std::collections::BTreeMap;

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_mcs51::{Bus as Mcs51Bus, Cpu as Mcs51Cpu, Model as Mcs51Model};
use forge_segapcm::{BankConfig, SegaPcm};
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;
use forge_ym2203::Ym2203;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::sega16::crypt315::{
    Compare315_5250, Div315_5249, Io315_5296, Mapper315_5195, Math315_5248,
};
use crate::sega16::fd1089::{Fd1089Variant, decrypt_region as fd1089_decrypt_region};
use crate::sega16::fd1094::Fd1094;
use crate::sega16::manifests_scaler::{find_game_meta, find_rom_layout};
use crate::sega16::rom_layout::{SegaGameMeta, unpack_set_roms};
use crate::sega16::segaic16::{
    PaletteMode, RoadKind, SegaPalette, SegaRoad, SegaTilemap, SpriteConfig, TileLayer,
    TilemapType, YBoardRotate, decode_tiles_3bpp, render_sprites_hangon,
    render_sprites_outrun_xboard, render_sprites_s16b, render_sprites_sharrier,
};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

const SCREEN_W: usize = 320;
const SCREEN_H: usize = 224;
const SCANLINES_PER_FRAME: u32 = 262;
const PIXELS: usize = SCREEN_W * SCREEN_H;

/// Standard stereo sample frames generated per ~60 Hz video frame at 44.1 kHz.
const AUDIO_FRAMES_PER_VIDEO_FRAME: usize = (DEFAULT_SAMPLE_RATE as usize) / 60;

// ---------------------------------------------------------------------------
// Shared Peripheral & Input Helpers
// ---------------------------------------------------------------------------

/// Minimal Intel 8255 PPI model supporting Mode 0, Group A Mode 1 output handshaking
/// (`/OBF` on PC7, `/ACK` on PC6), and Port C bit set/reset commands.
#[derive(Clone, Debug)]
struct I8255 {
    ctrl: u8,
    latch_a: u8,
    latch_b: u8,
    latch_c: u8,
    obf_a: bool,
    intr_a: bool,
}

impl Default for I8255 {
    fn default() -> Self {
        Self::new()
    }
}

impl I8255 {
    const fn new() -> Self {
        Self { ctrl: 0x9B, latch_a: 0, latch_b: 0, latch_c: 0, obf_a: true, intr_a: false }
    }

    fn reset(&mut self) {
        self.ctrl = 0x9B;
        self.latch_a = 0;
        self.latch_b = 0;
        self.latch_c = 0;
        self.obf_a = true;
        self.intr_a = false;
    }

    #[inline]
    fn group_a_mode(&self) -> u8 {
        (self.ctrl >> 5) & 3
    }

    #[inline]
    fn group_a_handshake_out(&self) -> bool {
        let mode = self.group_a_mode();
        mode >= 2 || (mode == 1 && (self.ctrl & 0x10) == 0)
    }

    #[inline]
    fn effective_pc(&self) -> u8 {
        if self.group_a_handshake_out() {
            let mut v = self.latch_c & 0x07;
            if self.obf_a {
                v |= 0x80;
            }
            if self.intr_a {
                v |= 0x08;
            }
            v
        } else {
            self.latch_c
        }
    }

    fn read<FA, FB, FC>(&self, offset: u32, mut in_a: FA, mut in_b: FB, mut in_c: FC) -> u8
    where
        FA: FnMut() -> u8,
        FB: FnMut() -> u8,
        FC: FnMut() -> u8,
    {
        match offset & 3 {
            0 => {
                if self.group_a_mode() < 2 && (self.ctrl & 0x10) != 0 {
                    in_a()
                } else {
                    self.latch_a
                }
            }
            1 => {
                if (self.ctrl & 0x02) != 0 {
                    in_b()
                } else {
                    self.latch_b
                }
            }
            2 => {
                let ext = in_c();
                match self.group_a_mode() {
                    0 => {
                        let hi =
                            if (self.ctrl & 0x08) != 0 { ext & 0xF0 } else { self.latch_c & 0xF0 };
                        let lo =
                            if (self.ctrl & 0x01) != 0 { ext & 0x0F } else { self.latch_c & 0x0F };
                        hi | lo
                    }
                    1 if (self.ctrl & 0x10) == 0 => {
                        let lo =
                            if (self.ctrl & 0x01) != 0 { ext & 0x07 } else { self.latch_c & 0x07 };
                        let mid =
                            if (self.ctrl & 0x08) != 0 { ext & 0x30 } else { self.latch_c & 0x30 };
                        let hi = (if self.obf_a { 0x80 } else { 0 })
                            | (self.latch_c & 0x40)
                            | mid
                            | (if self.intr_a { 0x08 } else { 0 });
                        hi | lo
                    }
                    m if m >= 2 => {
                        let lo =
                            if (self.ctrl & 0x01) != 0 { ext & 0x07 } else { self.latch_c & 0x07 };
                        let hi = (if self.obf_a { 0x80 } else { 0 })
                            | (self.latch_c & 0x50)
                            | (if self.intr_a { 0x08 } else { 0 });
                        hi | lo
                    }
                    _ => {
                        let lo =
                            if (self.ctrl & 0x01) != 0 { ext & 0x07 } else { self.latch_c & 0x07 };
                        let hi =
                            if (self.ctrl & 0x08) != 0 { ext & 0xC0 } else { self.latch_c & 0xC0 };
                        hi | (self.latch_c & 0x10) | (if self.intr_a { 0x08 } else { 0 }) | lo
                    }
                }
            }
            _ => self.ctrl,
        }
    }

    fn write<FA, FB, FC>(
        &mut self,
        offset: u32,
        data: u8,
        mut out_a: FA,
        mut out_b: FB,
        mut out_c: FC,
    ) where
        FA: FnMut(u8),
        FB: FnMut(u8),
        FC: FnMut(u8),
    {
        match offset & 3 {
            0 => {
                self.latch_a = data;
                if self.group_a_mode() >= 2 || (self.ctrl & 0x10) == 0 {
                    out_a(data);
                    if self.group_a_handshake_out() {
                        self.obf_a = false;
                        self.intr_a = false;
                        out_c(self.effective_pc());
                    }
                }
            }
            1 => {
                self.latch_b = data;
                if (self.ctrl & 0x02) == 0 {
                    out_b(data);
                }
            }
            2 => {
                self.latch_c = data;
                out_c(self.effective_pc());
            }
            _ => {
                if (data & 0x80) == 0 {
                    let bit = (data >> 1) & 7;
                    let state = (data & 1) != 0;
                    if state {
                        self.latch_c |= 1 << bit;
                    } else {
                        self.latch_c &= !(1 << bit);
                    }
                    if self.group_a_handshake_out() {
                        match bit {
                            3 => self.intr_a = state,
                            6 => self.intr_a = state && self.obf_a,
                            7 => {
                                self.obf_a = state;
                                self.intr_a = ((self.latch_c & 0x40) != 0) && self.obf_a;
                            }
                            _ => {}
                        }
                    }
                    out_c(self.effective_pc());
                } else {
                    self.ctrl = data;
                    self.latch_a = 0;
                    self.latch_b = 0;
                    self.latch_c = 0;
                    self.obf_a = true;
                    self.intr_a = false;
                    if self.group_a_mode() >= 2 || (data & 0x10) == 0 {
                        out_a(0);
                    }
                    if (data & 0x02) == 0 {
                        out_b(0);
                    }
                    out_c(self.effective_pc());
                }
            }
        }
    }

    /// Pulses `/ACK` low on PC6 (called when sound CPU reads the latch), returning `effective_pc`.
    fn ack_a(&mut self) -> u8 {
        if self.group_a_handshake_out() && !self.obf_a {
            self.obf_a = true;
            if (self.latch_c & 0x40) != 0 {
                self.intr_a = true;
            }
        }
        self.effective_pc()
    }
}

impl Stateful for I8255 {
    fn state(&mut self, io: &mut StateIo) {
        self.ctrl.state(io);
        self.latch_a.state(io);
        self.latch_b.state(io);
        self.latch_c.state(io);
        self.obf_a.state(io);
        self.intr_a.state(io);
    }
}

/// National Semiconductor ADC0804 8-bit A/D converter with deterministic cycle-based conversion.
#[derive(Clone, Debug)]
struct Adc0804 {
    result: u8,
    pending_val: u8,
    converting: bool,
    intr_active: bool,
    done_cycle: u64,
    delay_cycles: u64,
}

impl Adc0804 {
    const fn new(delay_cycles: u64) -> Self {
        Self {
            result: 0x80,
            pending_val: 0x80,
            converting: false,
            intr_active: false,
            done_cycle: 0,
            delay_cycles,
        }
    }

    fn reset(&mut self) {
        self.result = 0x80;
        self.pending_val = 0x80;
        self.converting = false;
        self.intr_active = false;
        self.done_cycle = 0;
    }

    #[inline]
    fn poll(&mut self, at: u64) {
        if self.converting && at >= self.done_cycle {
            self.converting = false;
            self.result = self.pending_val;
            self.intr_active = true;
        }
    }

    fn write(&mut self, at: u64, vin: u8) {
        self.poll(at);
        self.intr_active = false;
        if !self.converting {
            self.pending_val = vin;
            self.done_cycle = at.saturating_add(self.delay_cycles);
            self.converting = true;
        }
    }

    fn read(&mut self, at: u64) -> u8 {
        self.poll(at);
        self.intr_active = false;
        self.result
    }

    /// Returns active-low `/INTR` pin level (`0` when conversion done, `1` while busy/idle).
    fn intr_r(&mut self, at: u64) -> u8 {
        self.poll(at);
        if self.intr_active { 0 } else { 1 }
    }
}

impl Stateful for Adc0804 {
    fn state(&mut self, io: &mut StateIo) {
        self.result.state(io);
        self.pending_val.state(io);
        self.converting.state(io);
        self.intr_active.state(io);
        self.done_cycle.state(io);
    }
}

/// Sony CXD1095 CMOS 5-port I/O expander (used on Sega X-Board).
#[derive(Clone, Debug)]
struct Cxd1095 {
    data_latch: [u8; 5],
    data_dir: [u8; 5],
}

impl Default for Cxd1095 {
    fn default() -> Self {
        Self::new()
    }
}

impl Cxd1095 {
    const fn new() -> Self {
        Self { data_latch: [0; 5], data_dir: [0xFF; 5] }
    }

    fn reset(&mut self) {
        self.data_latch = [0; 5];
        self.data_dir = [0xFF; 5];
    }

    fn read<F: FnMut(usize) -> u8>(&self, offset: u32, mut read_in: F) -> u8 {
        let port = (offset & 7) as usize;
        if port < 5 {
            let mut input_mask = self.data_dir[port];
            if port == 4 {
                input_mask &= 0x0F;
            }
            let input_data = if input_mask != 0 { read_in(port) & input_mask } else { 0 };
            input_data | (self.data_latch[port] & !self.data_dir[port])
        } else {
            0
        }
    }

    fn write<F: FnMut(usize, u8)>(&mut self, offset: u32, mut data: u8, mut on_out: F) {
        let port = (offset & 7) as usize;
        if port < 5 {
            if port == 4 {
                data &= 0x0F;
            }
            self.data_latch[port] = data;
            let dataout = data & !self.data_dir[port];
            on_out(port, dataout);
        } else if port == 6 {
            let mut d = data;
            for dir in self.data_dir.iter_mut().take(4) {
                *dir =
                    (if (d & 1) != 0 { 0x0F } else { 0 }) | (if (d & 2) != 0 { 0xF0 } else { 0 });
                d >>= 2;
            }
        } else if port == 7 {
            self.data_dir[4] = (data & 0x0F) | 0xF0;
        }
    }
}

impl Stateful for Cxd1095 {
    fn state(&mut self, io: &mut StateIo) {
        self.data_latch.state(io);
        self.data_dir.state(io);
    }
}

/// OKI MSM6253 8-bit 4-channel serial A/D converter (used on Sega Y-Board).
#[derive(Clone, Debug, Default)]
struct Msm6253 {
    shift_reg: u8,
}

impl Msm6253 {
    fn reset(&mut self) {
        self.shift_reg = 0;
    }

    fn address_w(&mut self, analog_val: u8) {
        self.shift_reg = analog_val;
    }

    fn d7_r(&mut self) -> u8 {
        let msb = (self.shift_reg >> 7) & 1;
        self.shift_reg <<= 1;
        (msb << 7) | 0x7F
    }
}

impl Stateful for Msm6253 {
    fn state(&mut self, io: &mut StateIo) {
        self.shift_reg.state(io);
    }
}

/// Maps a bipolar analog axis (`-32767..=32767`) or digital pair (`neg_held`, `pos_held`) into
/// `[min_val, max_val]`, returning `center` when neutral.
#[inline]
fn analog_centered(
    axis: i16,
    neg_held: bool,
    pos_held: bool,
    min_val: u8,
    max_val: u8,
    reverse: bool,
) -> u8 {
    let raw = if axis.abs() > 512 {
        let norm = (i32::from(axis) + 32768) as u32;
        let span = u32::from(max_val.saturating_sub(min_val));
        let v = u32::from(min_val) + ((norm * span) / 65535);
        v.min(255) as u8
    } else if neg_held && !pos_held {
        min_val
    } else if pos_held && !neg_held {
        max_val
    } else {
        ((u16::from(min_val) + u16::from(max_val)) / 2) as u8
    };
    if reverse {
        (u16::from(min_val) + u16::from(max_val)).saturating_sub(u16::from(raw)).min(255) as u8
    } else {
        raw
    }
}

/// Maps a unipolar pedal/throttle input from an analog trigger (`0..=255`), positive analog
/// stick deflection (`0..=32767`), or digital button into `[rest_val, full_val]`.
#[inline]
fn analog_pedal(trigger: u8, stick_pos: i16, digital_held: bool, rest_val: u8, full_val: u8) -> u8 {
    let stick_level = if stick_pos > 512 {
        ((u32::from(stick_pos as u16) * 255) / 32767).min(255) as u8
    } else {
        0
    };
    let level = if digital_held { 255 } else { trigger.max(stick_level) };
    if level == 0 {
        return rest_val;
    }
    let lo = i32::from(rest_val);
    let hi = i32::from(full_val);
    let v = lo + (((hi - lo) * i32::from(level)) / 255);
    v.clamp(0, 255) as u8
}

/// Maps a centered flight throttle from Right Stick Y (`stick_y`, positive = faster),
/// analog triggers (`trig_down` = L2 slower, `trig_up` = R2 faster), or digital buttons
/// (`dec_held`, `inc_held`) into `[min_val, max_val]`.
#[inline]
fn analog_throttle(
    trig_down: u8,
    trig_up: u8,
    stick_y: i16,
    dec_held: bool,
    inc_held: bool,
    min_val: u8,
    max_val: u8,
) -> u8 {
    let axis = if stick_y.abs() > 512 {
        stick_y
    } else if trig_up > 8 || trig_down > 8 {
        let diff = i32::from(trig_up) - i32::from(trig_down);
        ((diff * 32767) / 255).clamp(-32767, 32767) as i16
    } else {
        0
    };
    analog_centered(axis, dec_held, inc_held, min_val, max_val, false)
}

/// Maps lightgun pointer (or fallback primary/secondary analog stick or digital pad) into
/// `0x08..=0xF8`. Pass `reverse = true` for Y axes where `+32767` / `pos_held` is screen top.
#[inline]
fn analog_lightgun(
    pointer_on: bool,
    pointer_coord: f32,
    axis_primary: i16,
    axis_secondary: i16,
    neg_held: bool,
    pos_held: bool,
    reverse: bool,
) -> u8 {
    if pointer_on {
        (pointer_coord.clamp(0.0, 1.0) * 255.0 + 0.5).clamp(0.0, 255.0) as u8
    } else {
        let axis = if axis_primary.abs() > 512 { axis_primary } else { axis_secondary };
        analog_centered(axis, neg_held, pos_held, 0x08, 0xF8, reverse)
    }
}

#[inline]
fn read_be_u8(buf: &[u8], off: usize) -> u8 {
    buf.get(off).copied().unwrap_or(0xFF)
}

#[inline]
fn read_be_u16(buf: &[u8], off: usize) -> u16 {
    if off + 1 < buf.len() { u16::from_be_bytes([buf[off], buf[off + 1]]) } else { 0xFFFF }
}

#[inline]
fn write_be_u8(buf: &mut [u8], off: usize, val: u8) {
    if off < buf.len() {
        buf[off] = val;
    }
}

#[inline]
fn write_be_u16(buf: &mut [u8], off: usize, val: u16) {
    if off + 1 < buf.len() {
        let [hi, lo] = val.to_be_bytes();
        buf[off] = hi;
        buf[off + 1] = lo;
    }
}

#[inline]
fn read_u16_slice_byte(buf: &[u16], byte_off: usize) -> u8 {
    let w = buf[(byte_off >> 1) % buf.len()];
    if (byte_off & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
}

#[inline]
fn write_u16_slice_byte(buf: &mut [u16], byte_off: usize, val: u8) {
    let idx = (byte_off >> 1) % buf.len();
    if (byte_off & 1) == 0 {
        buf[idx] = (buf[idx] & 0x00FF) | (u16::from(val) << 8);
    } else {
        buf[idx] = (buf[idx] & 0xFF00) | u16::from(val);
    }
}

#[inline]
#[allow(clippy::too_many_arguments)]
fn bitswap8(v: u8, b7: u8, b6: u8, b5: u8, b4: u8, b3: u8, b2: u8, b1: u8, b0: u8) -> u8 {
    (((v >> b7) & 1) << 7)
        | (((v >> b6) & 1) << 6)
        | (((v >> b5) & 1) << 5)
        | (((v >> b4) & 1) << 4)
        | (((v >> b3) & 1) << 3)
        | (((v >> b2) & 1) << 2)
        | (((v >> b1) & 1) << 1)
        | ((v >> b0) & 1)
}

#[inline]
#[allow(clippy::too_many_arguments)]
fn bitswap16(
    v: u16,
    b15: u8,
    b14: u8,
    b13: u8,
    b12: u8,
    b11: u8,
    b10: u8,
    b9: u8,
    b8: u8,
    b7: u8,
    b6: u8,
    b5: u8,
    b4: u8,
    b3: u8,
    b2: u8,
    b1: u8,
    b0: u8,
) -> u16 {
    (((v >> b15) & 1) << 15)
        | (((v >> b14) & 1) << 14)
        | (((v >> b13) & 1) << 13)
        | (((v >> b12) & 1) << 12)
        | (((v >> b11) & 1) << 11)
        | (((v >> b10) & 1) << 10)
        | (((v >> b9) & 1) << 9)
        | (((v >> b8) & 1) << 8)
        | (((v >> b7) & 1) << 7)
        | (((v >> b6) & 1) << 6)
        | (((v >> b5) & 1) << 5)
        | (((v >> b4) & 1) << 4)
        | (((v >> b3) & 1) << 3)
        | (((v >> b2) & 1) << 2)
        | (((v >> b1) & 1) << 1)
        | ((v >> b0) & 1)
}

/// Looks up a region in unpacked ROMs, checking `prefix:name` first when `prefix` is non-empty.
fn take_region(roms: &BTreeMap<String, Vec<u8>>, prefix: &str, name: &str) -> Vec<u8> {
    if !prefix.is_empty() {
        let full = format!("{prefix}:{name}");
        if let Some(buf) = roms.get(&full) {
            return buf.clone();
        }
    }
    roms.get(name).cloned().unwrap_or_default()
}

fn has_region(roms: &BTreeMap<String, Vec<u8>>, prefix: &str, name: &str) -> bool {
    if !prefix.is_empty() {
        let full = format!("{prefix}:{name}");
        if roms.get(&full).is_some_and(|v| !v.is_empty()) {
            return true;
        }
    }
    roms.get(name).is_some_and(|v| !v.is_empty())
}

/// Steps a 68000 CPU up to `target_cycle`, applying FD1094 state transitions when present.
fn run_m68k_to<B: M68kBus>(
    cpu: &mut M68kCpu,
    bus: &mut B,
    target_cycle: u64,
    has_fd1094: bool,
    mut on_begin: impl FnMut(&mut B, u32),
    mut on_end: impl FnMut(&mut B),
) {
    if has_fd1094 {
        while cpu.cycles() < target_cycle {
            on_begin(bus, cpu.pc);
            cpu.step(bus);
            on_end(bus);
        }
    } else {
        cpu.run(bus, target_cycle);
    }
}

/// Computes `cycles_per_frame` scaled by `cpu_speed_percent`.
#[inline]
fn scaled_cycles(base: u64, pct: u32) -> u64 {
    let p = u64::from(pct.clamp(25, 400));
    (base * p) / 100
}

#[inline]
fn read_rom_u64_be(rom: &[u8], qw_index: usize) -> u64 {
    let byte_off = qw_index * 8;
    if byte_off + 8 <= rom.len() {
        u64::from_be_bytes([
            rom[byte_off],
            rom[byte_off + 1],
            rom[byte_off + 2],
            rom[byte_off + 3],
            rom[byte_off + 4],
            rom[byte_off + 5],
            rom[byte_off + 6],
            rom[byte_off + 7],
        ])
    } else {
        0xFFFF_FFFF_FFFF_FFFF
    }
}

#[inline(always)]
#[allow(clippy::too_many_arguments)]
fn draw_yboard_512_line<const FLIP: bool, const X_POS: bool>(
    mut offs: u16,
    mut x: i32,
    minx: i32,
    maxx: i32,
    zoom: i32,
    pix_lut: &[u16; 16],
    dst_row: &mut [u16; 512],
    mut read_qword: impl FnMut(u16) -> u64,
) {
    let mut xacc = 0i32;
    let zero_trans = pix_lut[0] == 0xFFFF;

    while if X_POS { x <= maxx } else { x >= minx } {
        offs = if FLIP { offs.wrapping_sub(1) } else { offs.wrapping_add(1) };
        let pixels = read_qword(offs);
        if pixels == 0 && zero_trans {
            if xacc < 0x2000 {
                let steps = (0x1FFF - xacc) / zoom + 1;
                if X_POS {
                    x += steps;
                } else {
                    x -= steps;
                }
                xacc += steps * zoom - 0x2000;
            } else {
                xacc -= 0x2000;
            }
            continue;
        }
        let last_pix = if FLIP { (pixels >> 60) as usize } else { (pixels & 0xF) as usize };
        let mut p = pixels;
        for _ in 0..16 {
            let pix = if FLIP {
                let v = (p & 0xF) as usize;
                p >>= 4;
                v
            } else {
                let v = (p >> 60) as usize;
                p <<= 4;
                v
            };
            let val = pix_lut[pix];
            if xacc < 0x200 {
                if xacc + zoom >= 0x200 {
                    if val != 0xFFFF && x >= minx && x <= maxx {
                        dst_row[x as usize] = val;
                    }
                    if X_POS {
                        x += 1;
                    } else {
                        x -= 1;
                    }
                    xacc += zoom - 0x200;
                } else {
                    let steps = (0x1FF - xacc) / zoom + 1;
                    if val != 0xFFFF {
                        let (lo, hi) = if X_POS {
                            (x.max(minx), (x + steps - 1).min(maxx))
                        } else {
                            ((x - steps + 1).max(minx), x.min(maxx))
                        };
                        if lo <= hi {
                            dst_row[lo as usize..=hi as usize].fill(val);
                        }
                    }
                    if X_POS {
                        x += steps;
                    } else {
                        x -= steps;
                    }
                    xacc += steps * zoom - 0x200;
                }
            } else {
                xacc -= 0x200;
            }
        }
        if last_pix == 0x0F {
            break;
        }
    }
}

/// Renders Y-Board 64-bit sprites (`315-5305`) into a pre-cleared 512x512 indirect bitmap
/// with the hardware `0x600` X/Y origin applied to both sprite coordinates and rotation
/// scanline extents (`sega16sp.cpp` `sega_yboard_sprite_device::draw`, `set_local_origin(0x600, 0x600)`).
fn render_yboard_sprites_512(
    spriteram: &[u16],
    sprite_rom: &[u8],
    rotate_buf: &[u16; 0x400],
    dst_512: &mut [u16],
) {
    let num_banks = (sprite_rom.len() / 0x80000).max(1);
    let max_entries = spriteram.len() / 8;
    if max_entries == 0 {
        return;
    }

    let mut visited = [false; 0x1000];
    let mut next = 0usize;

    while next < max_entries && !visited[next & 0xFFF] {
        let base = next * 8;
        let d0 = spriteram[base];
        if (d0 & 0x8000) != 0 {
            break;
        }
        visited[next & 0xFFF] = true;
        next = usize::from(spriteram[base + 7] & 0xFFF);

        let hide = (d0 & 0x5000) != 0;
        let ind_base = usize::from(d0 & 0x7FF) << 4;
        let d1 = spriteram[base + 1];
        let d2 = spriteram[base + 2];
        let mut addr = spriteram[base + 3];
        let height = i32::from(spriteram[base + 4]);
        let d5 = spriteram[base + 5];
        let d6 = spriteram[base + 6];

        if hide || height == 0 {
            continue;
        }
        let bank = usize::from(((d1 >> 8) & 0x10) | ((d2 >> 12) & 0x0F)) % num_banks;
        let xpos = i32::from(d1 & 0xFFF) - 0x600;
        let top = i32::from(d2 & 0xFFF) - 0x600;
        let ydelta = if (d5 & 0x4000) != 0 { 1i32 } else { -1i32 };
        let flip = ((!d5) >> 13) & 1 != 0;
        let x_pos = (d5 & 0x1000) != 0;
        let zoom = i32::from(d5 & 0x7FF).max(1);
        let colpri = (d6 << 1) & 0xFE00;
        let pitch = (d6 & 0xFF) as u8 as i8;

        let (mut y, yend, skip) = if ydelta > 0 {
            if top >= 512 || top + height <= 0 {
                continue;
            }
            let s = (-top).max(0);
            (top + s, (top + height).min(512), s)
        } else {
            if top < 0 || top - height + 1 >= 512 {
                continue;
            }
            let s = (top - 511).max(0);
            (top - s, (top - height).max(-1), s)
        };

        let mut pix_lut = [0xFFFFu16; 16];
        for (p, entry) in pix_lut.iter_mut().enumerate() {
            let ind = spriteram.get(ind_base + p).copied().unwrap_or(0x1FF);
            if ind < 0x1FE {
                *entry = colpri | ind;
            }
        }

        let mut yacc = 0i32;
        if skip > 0 {
            let total = skip * zoom;
            addr = addr.wrapping_add((i32::from(pitch) * (total >> 9)) as u16);
            yacc = total & 0x1FF;
        }

        let rom_qw_base = bank * 0x10000;
        let bank_qwords: Option<&[[u8; 8]; 0x10000]> = sprite_rom
            .get(bank * 0x80000..(bank + 1) * 0x80000)
            .and_then(|s| s.as_chunks::<8>().0.try_into().ok());

        while y != yend {
            let yu = y as usize;
            let minx_raw = rotate_buf[yu & !1];
            if (minx_raw & 0x8000) != 0 && ydelta < 0 {
                break;
            }
            if (minx_raw & 0x4000) != 0 && ydelta > 0 {
                break;
            }
            if (minx_raw & 0xC000) == 0 {
                let minx = (i32::from(minx_raw) - 0x600).max(0);
                let maxx = (i32::from(rotate_buf[yu | 1]) - 0x600).min(511);
                if minx <= maxx {
                    let row = yu * 512;
                    let dst_row: &mut [u16; 512] =
                        (&mut dst_512[row..row + 512]).try_into().unwrap();
                    let start = if !flip { addr.wrapping_sub(1) } else { addr.wrapping_add(1) };

                    match (flip, x_pos, bank_qwords) {
                        (false, true, Some(bq)) => {
                            draw_yboard_512_line::<false, true>(
                                start,
                                xpos,
                                minx,
                                maxx,
                                zoom,
                                &pix_lut,
                                dst_row,
                                |o| u64::from_be_bytes(bq[usize::from(o)]),
                            );
                        }
                        (false, false, Some(bq)) => {
                            draw_yboard_512_line::<false, false>(
                                start,
                                xpos,
                                minx,
                                maxx,
                                zoom,
                                &pix_lut,
                                dst_row,
                                |o| u64::from_be_bytes(bq[usize::from(o)]),
                            );
                        }
                        (true, true, Some(bq)) => {
                            draw_yboard_512_line::<true, true>(
                                start,
                                xpos,
                                minx,
                                maxx,
                                zoom,
                                &pix_lut,
                                dst_row,
                                |o| u64::from_be_bytes(bq[usize::from(o)]),
                            );
                        }
                        (true, false, Some(bq)) => {
                            draw_yboard_512_line::<true, false>(
                                start,
                                xpos,
                                minx,
                                maxx,
                                zoom,
                                &pix_lut,
                                dst_row,
                                |o| u64::from_be_bytes(bq[usize::from(o)]),
                            );
                        }
                        (false, true, None) => {
                            draw_yboard_512_line::<false, true>(
                                start,
                                xpos,
                                minx,
                                maxx,
                                zoom,
                                &pix_lut,
                                dst_row,
                                |o| read_rom_u64_be(sprite_rom, rom_qw_base + usize::from(o)),
                            );
                        }
                        (false, false, None) => {
                            draw_yboard_512_line::<false, false>(
                                start,
                                xpos,
                                minx,
                                maxx,
                                zoom,
                                &pix_lut,
                                dst_row,
                                |o| read_rom_u64_be(sprite_rom, rom_qw_base + usize::from(o)),
                            );
                        }
                        (true, true, None) => {
                            draw_yboard_512_line::<true, true>(
                                start,
                                xpos,
                                minx,
                                maxx,
                                zoom,
                                &pix_lut,
                                dst_row,
                                |o| read_rom_u64_be(sprite_rom, rom_qw_base + usize::from(o)),
                            );
                        }
                        (true, false, None) => {
                            draw_yboard_512_line::<true, false>(
                                start,
                                xpos,
                                minx,
                                maxx,
                                zoom,
                                &pix_lut,
                                dst_row,
                                |o| read_rom_u64_be(sprite_rom, rom_qw_base + usize::from(o)),
                            );
                        }
                    }
                }
            }
            yacc += zoom;
            addr = addr.wrapping_add((i32::from(pitch) * (yacc >> 9)) as u16);
            yacc &= 0x1FF;
            y += ydelta;
        }
    }
}

// ===========================================================================
// 1. Sega Hang-On / Space Harrier / Enduro Racer (`sega_hangon`)
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum HangOnSoundKind {
    Ym2203Discrete,
    Ym2151Pcm512,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum HangOnInputKind {
    HangOn,
    HangOn2,
    ShangUpb,
    ShangOnRo,
    SpaceHarrier,
    EnduroRacer,
}

struct HangOnState {
    sharrier_video: bool,
    sound_kind: HangOnSoundKind,
    input_kind: HangOnInputKind,
    cpu_clock_hz: u64,
    has_mcu: bool,

    // Unpacked ROMs
    main_rom_op: Vec<u8>,
    main_rom_data: Vec<u8>,
    sub_rom: Vec<u8>,
    sound_rom: Vec<u8>,
    mcu_rom: Vec<u8>,
    tiles_chunky: Vec<u8>,
    sprite_rom: Vec<u8>,
    zoom_rom: Vec<u8>,
    pcm_rom: Vec<u8>,

    // Optional FD1094 on subcpu (shangonro / shangonho)
    sub_fd1094: Option<Fd1094>,

    // RAM
    workram: Vec<u8>,
    subram: Vec<u8>,
    sound_ram: Vec<u8>,
    spriteram: Vec<u16>,

    // Video hardware
    tilemap: SegaTilemap,
    road: SegaRoad,
    palette: SegaPalette,
    sprite_cfg: SpriteConfig,
    shadow: bool,

    // I/O, PPIs, ADC, Sound Latch
    ppi0: I8255,
    ppi1: I8255,
    adc: Adc0804,
    adc_select: u8,
    sound_latch: u8,
    sound_mute: bool,
    /// The sound Z80 cycle the YM2203's BUSY flag ends at.
    ym_busy_until: u64,
    sound_reset_held: bool,
    sound_reset_edge: bool,
    z80_nmi_line: bool,
    z80_nmi_edge: bool,
    sub_reset_held: bool,
    sub_reset_edge: bool,
    sub_irq4: bool,

    // Main CPU IRQ & MCU bridge
    main_irq_hold: u8,
    i8751_addr: u8,
    in_vblank: bool,

    // Sound chips & audio catch-up
    ym2203: Ym2203,
    ym2151: Ym2151,
    pcm: SegaPcm,
    fm_cycle: u64,
    pcm_cycle: u64,
    render_audio_now: bool,
    fm_mono_buf: Vec<i16>,
    fm_stereo_buf: Vec<i16>,
    pcm_buf: Vec<i16>,

    // Per-frame input & config
    input: FrameInput,
    driver_cfg: DriverConfig,
}

impl HangOnState {
    fn reset(&mut self) {
        self.workram.fill(0);
        self.subram.fill(0);
        self.sound_ram.fill(0);
        self.spriteram.fill(0);
        self.tilemap.reset();
        self.road.reset();
        self.palette.reset();
        self.sprite_cfg.flip = false;
        self.shadow = false;
        self.ppi0.reset();
        self.ppi1.reset();
        self.adc.reset();
        self.adc_select = 0;
        self.sound_latch = 0;
        self.sound_mute = true;
        self.ym_busy_until = 0;
        self.sound_reset_held = true;
        self.sound_reset_edge = false;
        self.z80_nmi_line = true;
        self.z80_nmi_edge = false;
        self.sub_reset_held = false;
        self.sub_reset_edge = false;
        self.sub_irq4 = false;
        self.main_irq_hold = 0;
        self.i8751_addr = 0;
        self.in_vblank = false;
        if let Some(fd) = &mut self.sub_fd1094 {
            fd.reset();
        }
        self.ym2203.reset();
        self.ym2151.reset();
        self.pcm.reset();
        self.fm_cycle = 0;
        self.pcm_cycle = 0;
        self.fm_mono_buf.clear();
        self.fm_stereo_buf.clear();
        self.pcm_buf.clear();
    }

    fn read_service_port(&self) -> u8 {
        let p = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut v = 0xFFu8;
        if p.has(ArcadePad::COIN) {
            v &= !0x01;
        }
        if p2.has(ArcadePad::COIN) {
            v &= !0x02;
        }
        if p.has(ArcadePad::TEST) || self.input.service_active {
            v &= !0x04;
        }
        if p.has(ArcadePad::SERVICE) {
            v &= !0x08;
        }
        match self.input_kind {
            HangOnInputKind::EnduroRacer => {
                if p.has(ArcadePad::START) {
                    v &= !0x40;
                }
            }
            HangOnInputKind::SpaceHarrier => {
                let trig = self.input.triggers[0];
                if p.has(ArcadePad::START) {
                    v &= !0x10;
                }
                if p.has(ArcadePad::BTN1) || trig[1] > 32 {
                    v &= !0x20;
                }
                if p.has(ArcadePad::BTN2) || trig[0] > 32 {
                    v &= !0x40;
                }
                if p.has(ArcadePad::BTN3) {
                    v &= !0x80;
                }
            }
            HangOnInputKind::ShangUpb => {
                if p.has(ArcadePad::START) {
                    v &= !0x10;
                }
                if p.has(ArcadePad::BTN3) || p.has(ArcadePad::BTN4) {
                    v &= !0x20;
                }
            }
            HangOnInputKind::HangOn2 | HangOnInputKind::ShangOnRo => {
                if p.has(ArcadePad::START) {
                    v &= !0x10;
                }
                if p.has(ArcadePad::BTN3) {
                    v &= !0x40;
                }
                if p.has(ArcadePad::BTN4) {
                    v &= !0x80;
                }
            }
            HangOnInputKind::HangOn => {
                if p.has(ArcadePad::START) {
                    v &= !0x10;
                }
            }
        }
        v
    }

    fn read_coinage_dsw(&self) -> u8 {
        let dip_override = self.input.dip_a | self.driver_cfg.dip_a;
        if dip_override != 0 {
            return !dip_override;
        }
        if self.driver_cfg.free_play
            && matches!(
                self.input_kind,
                HangOnInputKind::ShangUpb
                    | HangOnInputKind::ShangOnRo
                    | HangOnInputKind::EnduroRacer
            )
        {
            0x00
        } else {
            0xFF
        }
    }

    fn read_game_dsw(&self) -> u8 {
        let default_dsw = match self.input_kind {
            HangOnInputKind::SpaceHarrier => 0xFC,
            HangOnInputKind::EnduroRacer => 0x7E,
            _ => 0xFE,
        };
        let dip_override = self.input.dip_b | self.driver_cfg.dip_b;
        default_dsw ^ dip_override
    }

    fn read_analog(&self) -> u8 {
        let p = self.input.pads[0];
        let ax = self.input.axes[0];
        let trig = self.input.triggers[0];
        match self.input_kind {
            HangOnInputKind::SpaceHarrier => match self.adc_select & 3 {
                0 => analog_centered(
                    ax[0],
                    p.has(ArcadePad::LEFT),
                    p.has(ArcadePad::RIGHT),
                    0x20,
                    0xE0,
                    true,
                ),
                1 => analog_centered(
                    ax[1],
                    p.has(ArcadePad::DOWN),
                    p.has(ArcadePad::UP),
                    0x20,
                    0xE0,
                    false,
                ),
                _ => 0x80,
            },
            HangOnInputKind::EnduroRacer => match self.adc_select & 3 {
                0 => analog_pedal(
                    trig[1],
                    ax[3],
                    p.has(ArcadePad::BTN1) || p.has(ArcadePad::UP),
                    0x00,
                    0xFF,
                ),
                1 => analog_pedal(
                    trig[0],
                    ax[3].saturating_neg(),
                    p.has(ArcadePad::BTN2) || p.has(ArcadePad::DOWN),
                    0x00,
                    0xFF,
                ),
                // Bank up/down rests at 0x20 over the full 0x00-0xFF range (MAME segahang.cpp).
                2 => {
                    let v = analog_centered(
                        ax[1],
                        p.has(ArcadePad::DOWN),
                        p.has(ArcadePad::UP),
                        0x20,
                        0xE0,
                        true,
                    );
                    if v < 0x80 {
                        (u16::from(v - 0x20) * 0x20 / 0x60) as u8
                    } else {
                        (0x20 + u16::from(v - 0x80) * 0xDF / 0x60) as u8
                    }
                }
                _ => analog_centered(
                    ax[0],
                    p.has(ArcadePad::LEFT),
                    p.has(ArcadePad::RIGHT),
                    0x01,
                    0xFF,
                    true,
                ),
            },
            _ => match self.adc_select & 3 {
                0 => analog_centered(
                    ax[0],
                    p.has(ArcadePad::LEFT),
                    p.has(ArcadePad::RIGHT),
                    0x20,
                    0xE0,
                    true,
                ),
                1 => analog_pedal(
                    trig[1],
                    ax[3],
                    p.has(ArcadePad::BTN1) || p.has(ArcadePad::UP),
                    0x00,
                    0xFF,
                ),
                2 => analog_pedal(
                    trig[0],
                    ax[3].saturating_neg(),
                    p.has(ArcadePad::BTN2) || p.has(ArcadePad::DOWN),
                    0x00,
                    0xFF,
                ),
                _ => 0x80,
            },
        }
    }

    fn apply_ppi0_pb(&mut self, data: u8) {
        let flip = (data & 0x80) != 0;
        self.tilemap.flip = flip;
        self.sprite_cfg.flip = flip;
        self.shadow = (data & 0x40) == 0;
        let new_z80_reset = (data & 0x20) == 0;
        if self.sound_reset_held && !new_z80_reset {
            self.sound_reset_edge = true;
        }
        self.sound_reset_held = new_z80_reset;
        self.tilemap.display_enable = (data & 0x10) != 0;
    }

    fn apply_ppi0_pc(&mut self, data: u8) {
        let new_nmi = (data & 0x80) == 0;
        if new_nmi && !self.z80_nmi_line {
            self.z80_nmi_edge = true;
        }
        self.z80_nmi_line = new_nmi;
        self.tilemap.colscroll = (data & 0x04) == 0;
        self.tilemap.rowscroll = (data & 0x02) == 0;
        self.sound_mute = (data & 0x01) == 0;
    }

    fn apply_ppi1_pa(&mut self, data: u8) {
        self.sub_irq4 = (data & 0x40) == 0;
        let new_sub_reset = (data & 0x20) != 0;
        if self.sub_reset_held && !new_sub_reset {
            self.sub_reset_edge = true;
        }
        self.sub_reset_held = new_sub_reset;
        self.adc_select = (data >> 2) & 3;
    }

    fn main_read_byte(&mut self, addr: u32, at: u64) -> u8 {
        let a = addr & 0x00FF_FFFF;
        if !self.sharrier_video {
            match a {
                0x00_0000..=0x03_FFFF => read_be_u8(&self.main_rom_data, a as usize),
                0x20_C000..=0x20_FFFF => self.workram[(a - 0x20_C000) as usize],
                0x40_0000..=0x40_3FFF => {
                    read_u16_slice_byte(&self.tilemap.tileram, (a - 0x40_0000) as usize)
                }
                0x41_0000..=0x41_0FFF => {
                    read_u16_slice_byte(&self.tilemap.textram, (a - 0x41_0000) as usize)
                }
                0x60_0000..=0x60_07FF => {
                    read_u16_slice_byte(&self.spriteram, (a - 0x60_0000) as usize)
                }
                0xA0_0000..=0xA0_0FFF => {
                    read_u16_slice_byte(&self.palette.raw, (a - 0xA0_0000) as usize)
                }
                0xC0_0000..=0xC3_FFFF => read_be_u8(&self.sub_rom, (a - 0xC0_0000) as usize),
                0xC6_8000..=0xC6_8FFF => {
                    read_u16_slice_byte(&self.road.roadram, (a - 0xC6_8000) as usize)
                }
                0xC7_C000..=0xC7_FFFF => self.subram[(a - 0xC7_C000) as usize],
                0xE0_0000..=0xFF_FFFF if (a & 1) == 1 => self.hangon_io_read(a, at),
                _ => 0xFF,
            }
        } else {
            match a {
                0x00_0000..=0x03_FFFF => read_be_u8(&self.main_rom_data, a as usize),
                0x04_0000..=0x04_3FFF => self.workram[(a - 0x04_0000) as usize],
                0x10_0000..=0x10_7FFF => {
                    read_u16_slice_byte(&self.tilemap.tileram, (a - 0x10_0000) as usize)
                }
                0x10_8000..=0x10_8FFF => {
                    read_u16_slice_byte(&self.tilemap.textram, (a - 0x10_8000) as usize)
                }
                0x11_0000..=0x11_0FFF => {
                    read_u16_slice_byte(&self.palette.raw, (a - 0x11_0000) as usize)
                }
                0x12_4000..=0x12_7FFF => self.subram[(a - 0x12_4000) as usize],
                0x13_0000..=0x13_0FFF => {
                    read_u16_slice_byte(&self.spriteram, (a - 0x13_0000) as usize)
                }
                0x14_0000..=0x14_FFFF if (a & 1) == 1 => self.sharrier_io_read(a, at),
                0xC6_8000..=0xC6_8FFF => {
                    read_u16_slice_byte(&self.road.roadram, (a - 0xC6_8000) as usize)
                }
                _ => 0xFF,
            }
        }
    }

    fn main_read_word(&mut self, addr: u32, at: u64) -> u16 {
        let a = addr & 0x00FF_FFFE;
        if !self.sharrier_video {
            match a {
                0x00_0000..=0x03_FFFF => read_be_u16(&self.main_rom_data, a as usize),
                0x20_C000..=0x20_FFFF => read_be_u16(&self.workram, (a - 0x20_C000) as usize),
                0x40_0000..=0x40_3FFF => self.tilemap.read_tileram(((a - 0x40_0000) >> 1) as usize),
                0x41_0000..=0x41_0FFF => self.tilemap.read_textram(((a - 0x41_0000) >> 1) as usize),
                0x60_0000..=0x60_07FF => {
                    self.spriteram[(((a - 0x60_0000) >> 1) as usize) % self.spriteram.len()]
                }
                0xA0_0000..=0xA0_0FFF => self.palette.read_word(((a - 0xA0_0000) >> 1) as usize),
                0xC0_0000..=0xC3_FFFF => read_be_u16(&self.sub_rom, (a - 0xC0_0000) as usize),
                0xC6_8000..=0xC6_8FFF => self.road.read_ram(((a - 0xC6_8000) >> 1) as usize),
                0xC7_C000..=0xC7_FFFF => read_be_u16(&self.subram, (a - 0xC7_C000) as usize),
                0xE0_0000..=0xFF_FFFF => 0xFF00 | u16::from(self.hangon_io_read(a | 1, at)),
                _ => 0xFFFF,
            }
        } else {
            match a {
                0x00_0000..=0x03_FFFF => read_be_u16(&self.main_rom_data, a as usize),
                0x04_0000..=0x04_3FFF => read_be_u16(&self.workram, (a - 0x04_0000) as usize),
                0x10_0000..=0x10_7FFF => self.tilemap.read_tileram(((a - 0x10_0000) >> 1) as usize),
                0x10_8000..=0x10_8FFF => self.tilemap.read_textram(((a - 0x10_8000) >> 1) as usize),
                0x11_0000..=0x11_0FFF => self.palette.read_word(((a - 0x11_0000) >> 1) as usize),
                0x12_4000..=0x12_7FFF => read_be_u16(&self.subram, (a - 0x12_4000) as usize),
                0x13_0000..=0x13_0FFF => {
                    self.spriteram[(((a - 0x13_0000) >> 1) as usize) % self.spriteram.len()]
                }
                0x14_0000..=0x14_FFFF => 0xFF00 | u16::from(self.sharrier_io_read(a | 1, at)),
                0xC6_8000..=0xC6_8FFF => self.road.read_ram(((a - 0xC6_8000) >> 1) as usize),
                _ => 0xFFFF,
            }
        }
    }

    fn main_write_byte(&mut self, addr: u32, val: u8, at: u64) {
        let a = addr & 0x00FF_FFFF;
        let mask = if (a & 1) == 0 { 0xFF00 } else { 0x00FF };
        let wval = if (a & 1) == 0 { u16::from(val) << 8 } else { u16::from(val) };
        if !self.sharrier_video {
            match a {
                0x20_C000..=0x20_FFFF => self.workram[(a - 0x20_C000) as usize] = val,
                0x40_0000..=0x40_3FFF => {
                    self.tilemap.write_tileram(((a - 0x40_0000) >> 1) as usize, wval, mask)
                }
                0x41_0000..=0x41_0FFF => {
                    self.tilemap.write_textram(((a - 0x41_0000) >> 1) as usize, wval, mask)
                }
                0x60_0000..=0x60_07FF => {
                    write_u16_slice_byte(&mut self.spriteram, (a - 0x60_0000) as usize, val)
                }
                0xA0_0000..=0xA0_0FFF => {
                    self.palette.write_word(((a - 0xA0_0000) >> 1) as usize, wval, mask)
                }
                0xC6_8000..=0xC6_8FFF => {
                    self.road.write_ram(((a - 0xC6_8000) >> 1) as usize, wval, mask)
                }
                0xC7_C000..=0xC7_FFFF => self.subram[(a - 0xC7_C000) as usize] = val,
                0xE0_0000..=0xFF_FFFF if (a & 1) == 1 => self.hangon_io_write(a, val, at),
                _ => {}
            }
        } else {
            match a {
                0x04_0000..=0x04_3FFF => self.workram[(a - 0x04_0000) as usize] = val,
                0x10_0000..=0x10_7FFF => {
                    self.tilemap.write_tileram(((a - 0x10_0000) >> 1) as usize, wval, mask)
                }
                0x10_8000..=0x10_8FFF => {
                    self.tilemap.write_textram(((a - 0x10_8000) >> 1) as usize, wval, mask)
                }
                0x11_0000..=0x11_0FFF => {
                    self.palette.write_word(((a - 0x11_0000) >> 1) as usize, wval, mask)
                }
                0x12_4000..=0x12_7FFF => self.subram[(a - 0x12_4000) as usize] = val,
                0x13_0000..=0x13_0FFF => {
                    write_u16_slice_byte(&mut self.spriteram, (a - 0x13_0000) as usize, val)
                }
                0x14_0000..=0x14_FFFF if (a & 1) == 1 => self.sharrier_io_write(a, val, at),
                0xC6_8000..=0xC6_8FFF => {
                    self.road.write_ram(((a - 0xC6_8000) >> 1) as usize, wval, mask)
                }
                _ => {}
            }
        }
    }

    fn main_write_word(&mut self, addr: u32, val: u16, at: u64) {
        let a = addr & 0x00FF_FFFE;
        if !self.sharrier_video {
            match a {
                0x20_C000..=0x20_FFFF => {
                    write_be_u16(&mut self.workram, (a - 0x20_C000) as usize, val)
                }
                0x40_0000..=0x40_3FFF => {
                    self.tilemap.write_tileram(((a - 0x40_0000) >> 1) as usize, val, 0xFFFF)
                }
                0x41_0000..=0x41_0FFF => {
                    self.tilemap.write_textram(((a - 0x41_0000) >> 1) as usize, val, 0xFFFF)
                }
                0x60_0000..=0x60_07FF => {
                    let idx = (((a - 0x60_0000) >> 1) as usize) % self.spriteram.len();
                    self.spriteram[idx] = val;
                }
                0xA0_0000..=0xA0_0FFF => {
                    self.palette.write_word(((a - 0xA0_0000) >> 1) as usize, val, 0xFFFF)
                }
                0xC6_8000..=0xC6_8FFF => {
                    self.road.write_ram(((a - 0xC6_8000) >> 1) as usize, val, 0xFFFF)
                }
                0xC7_C000..=0xC7_FFFF => {
                    write_be_u16(&mut self.subram, (a - 0xC7_C000) as usize, val)
                }
                0xE0_0000..=0xFF_FFFF => self.hangon_io_write(a | 1, val as u8, at),
                _ => {}
            }
        } else {
            match a {
                0x04_0000..=0x04_3FFF => {
                    write_be_u16(&mut self.workram, (a - 0x04_0000) as usize, val)
                }
                0x10_0000..=0x10_7FFF => {
                    self.tilemap.write_tileram(((a - 0x10_0000) >> 1) as usize, val, 0xFFFF)
                }
                0x10_8000..=0x10_8FFF => {
                    self.tilemap.write_textram(((a - 0x10_8000) >> 1) as usize, val, 0xFFFF)
                }
                0x11_0000..=0x11_0FFF => {
                    self.palette.write_word(((a - 0x11_0000) >> 1) as usize, val, 0xFFFF)
                }
                0x12_4000..=0x12_7FFF => {
                    write_be_u16(&mut self.subram, (a - 0x12_4000) as usize, val)
                }
                0x13_0000..=0x13_0FFF => {
                    let idx = (((a - 0x13_0000) >> 1) as usize) % self.spriteram.len();
                    self.spriteram[idx] = val;
                }
                0x14_0000..=0x14_FFFF => self.sharrier_io_write(a | 1, val as u8, at),
                0xC6_8000..=0xC6_8FFF => {
                    self.road.write_ram(((a - 0xC6_8000) >> 1) as usize, val, 0xFFFF)
                }
                _ => {}
            }
        }
    }

    fn hangon_io_read(&mut self, addr: u32, at: u64) -> u8 {
        match addr & 0x003020 {
            0x000000 => self.ppi0.read((addr >> 1) & 3, || 0xFF, || 0xFF, || 0xFF),
            0x001000 => match (addr >> 1) & 3 {
                0 => self.read_service_port(),
                1 => self.read_coinage_dsw(),
                2 => self.read_game_dsw(),
                _ => 0xFF,
            },
            0x003000 => {
                let adc_intr = self.adc.intr_r(at) << 6;
                self.ppi1.read((addr >> 1) & 3, || 0xFF, || 0xFF, || adc_intr)
            }
            0x003020 => self.adc.read(at),
            _ => 0xFF,
        }
    }

    fn hangon_io_write(&mut self, addr: u32, val: u8, at: u64) {
        match addr & 0x003020 {
            0x000000 => {
                let mut out_a = None;
                let mut out_b = None;
                let mut out_c = None;
                self.ppi0.write(
                    (addr >> 1) & 3,
                    val,
                    |v| out_a = Some(v),
                    |v| out_b = Some(v),
                    |v| out_c = Some(v),
                );
                if let Some(v) = out_a {
                    self.sound_latch = v;
                }
                if let Some(v) = out_b {
                    self.apply_ppi0_pb(v);
                }
                if let Some(v) = out_c {
                    self.apply_ppi0_pc(v);
                }
            }
            0x003000 => {
                let mut out_a = None;
                self.ppi1.write((addr >> 1) & 3, val, |v| out_a = Some(v), |_| {}, |_| {});
                if let Some(v) = out_a {
                    self.apply_ppi1_pa(v);
                }
            }
            0x003020 => {
                let vin = self.read_analog();
                self.adc.write(at, vin);
            }
            _ => {}
        }
    }

    fn sharrier_io_read(&mut self, addr: u32, at: u64) -> u8 {
        match addr & 0x30 {
            0x00 => self.ppi0.read((addr >> 1) & 3, || 0xFF, || 0xFF, || 0xFF),
            0x10 => match (addr >> 1) & 3 {
                0 => self.read_service_port(),
                1 => 0xFF,
                2 => self.read_coinage_dsw(),
                _ => self.read_game_dsw(),
            },
            0x20 => {
                let adc_intr = self.adc.intr_r(at) << 6;
                self.ppi1.read((addr >> 1) & 3, || 0xFF, || 0xFF, || adc_intr)
            }
            0x30 => self.adc.read(at),
            _ => 0xFF,
        }
    }

    fn sharrier_io_write(&mut self, addr: u32, val: u8, at: u64) {
        match addr & 0x30 {
            0x00 => {
                let mut out_a = None;
                let mut out_b = None;
                let mut out_c = None;
                self.ppi0.write(
                    (addr >> 1) & 3,
                    val,
                    |v| out_a = Some(v),
                    |v| out_b = Some(v),
                    |v| out_c = Some(v),
                );
                if let Some(v) = out_a {
                    self.sound_latch = v;
                }
                if let Some(v) = out_b {
                    self.apply_ppi0_pb(v);
                }
                if let Some(v) = out_c {
                    self.apply_ppi0_pc(v);
                }
            }
            0x20 => {
                let mut out_a = None;
                self.ppi1.write((addr >> 1) & 3, val, |v| out_a = Some(v), |_| {}, |_| {});
                if let Some(v) = out_a {
                    self.apply_ppi1_pa(v);
                }
            }
            0x30 => {
                let vin = self.read_analog();
                self.adc.write(at, vin);
            }
            _ => {}
        }
    }

    fn catch_up_sound(&mut self, z80_at: u64) {
        match self.sound_kind {
            HangOnSoundKind::Ym2203Discrete => {
                let step = u64::from(self.ym2203.clocks_per_sample());
                if self.render_audio_now {
                    while self.fm_cycle + step <= z80_at {
                        self.fm_cycle += step;
                        let s = if self.sound_mute { 0 } else { self.ym2203.step_sample() };
                        if self.sound_mute {
                            self.ym2203.step_timers_only(1);
                        }
                        self.fm_mono_buf.push(s);
                    }
                } else if z80_at >= self.fm_cycle + step {
                    let n = (z80_at - self.fm_cycle) / step;
                    self.fm_cycle += n * step;
                    self.ym2203.step_timers_only(n as u32);
                }
                while self.pcm_cycle + 64 <= z80_at {
                    self.pcm_cycle += 64;
                    // Discrete SegaPCM (Hang-On / Space Harrier) only synthesizes the upper 8
                    // voices (0x40..0x7F / 0xC0..0xFF); the lower half is scratchpad RAM.
                    let mut saved_ctrl = [0u8; 8];
                    for (ch, slot) in saved_ctrl.iter_mut().enumerate() {
                        let idx = 0x86 + ch * 8;
                        *slot = self.pcm.ram[idx];
                        self.pcm.ram[idx] |= 0x01;
                    }
                    let (l, r) = self.pcm.step_sample(&self.pcm_rom);
                    for (ch, &val) in saved_ctrl.iter().enumerate() {
                        self.pcm.ram[0x86 + ch * 8] = val;
                    }
                    if self.render_audio_now {
                        if self.sound_mute {
                            self.pcm_buf.push(0);
                            self.pcm_buf.push(0);
                        } else {
                            self.pcm_buf.push(l);
                            self.pcm_buf.push(r);
                        }
                    }
                }
            }
            HangOnSoundKind::Ym2151Pcm512 => {
                if self.render_audio_now {
                    while self.fm_cycle + 64 <= z80_at {
                        self.fm_cycle += 64;
                        let (l, r) = self.ym2151.step_sample();
                        if self.sound_mute {
                            self.fm_stereo_buf.push(0);
                            self.fm_stereo_buf.push(0);
                        } else {
                            self.fm_stereo_buf.push(l);
                            self.fm_stereo_buf.push(r);
                        }
                    }
                } else if z80_at >= self.fm_cycle + 64 {
                    let n = (z80_at - self.fm_cycle) / 64;
                    self.fm_cycle += n * 64;
                    self.ym2151.step_timers_only(n as u32);
                }
                while self.pcm_cycle + 128 <= z80_at {
                    self.pcm_cycle += 128;
                    let (l, r) = self.pcm.step_sample(&self.pcm_rom);
                    if self.render_audio_now {
                        if self.sound_mute {
                            self.pcm_buf.push(0);
                            self.pcm_buf.push(0);
                        } else {
                            self.pcm_buf.push(l);
                            self.pcm_buf.push(r);
                        }
                    }
                }
            }
        }
    }
}

struct HangOnMainBus<'a>(&'a mut HangOnState);

impl M68kBus for HangOnMainBus<'_> {
    fn read_byte(&mut self, addr: u32, at: u64) -> u8 {
        self.0.main_read_byte(addr, at)
    }
    fn read_word(&mut self, addr: u32, at: u64) -> u16 {
        self.0.main_read_word(addr, at)
    }
    fn fetch_byte(&mut self, addr: u32, at: u64) -> u8 {
        let a = addr & 0x00FF_FFFF;
        if a <= 0x03_FFFF {
            read_be_u8(&self.0.main_rom_op, a as usize)
        } else {
            self.0.main_read_byte(a, at)
        }
    }
    fn fetch_word(&mut self, addr: u32, at: u64) -> u16 {
        let a = addr & 0x00FF_FFFE;
        if a <= 0x03_FFFF {
            read_be_u16(&self.0.main_rom_op, a as usize)
        } else {
            self.0.main_read_word(a, at)
        }
    }
    fn write_byte(&mut self, addr: u32, val: u8, at: u64) {
        self.0.main_write_byte(addr, val, at);
    }
    fn write_word(&mut self, addr: u32, val: u16, at: u64) {
        self.0.main_write_word(addr, val, at);
    }
    fn ipl(&mut self, _at: u64) -> u8 {
        self.0.main_irq_hold
    }
    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.main_irq_hold != 0 { at } else { u64::MAX }
    }
    fn acknowledge_interrupt(&mut self, _level: u8, _at: u64) -> Option<u8> {
        self.0.main_irq_hold = 0;
        None
    }
}

struct HangOnSubBus<'a>(&'a mut HangOnState);

impl M68kBus for HangOnSubBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let a = addr & 0x07_FFFF;
        match a {
            0x00_0000..=0x03_FFFF => read_be_u8(&self.0.sub_rom, a as usize),
            0x06_8000..=0x06_8FFF => {
                read_u16_slice_byte(&self.0.road.roadram, (a - 0x06_8000) as usize)
            }
            0x07_C000..=0x07_FFFF => self.0.subram[(a - 0x07_C000) as usize],
            _ => 0xFF,
        }
    }
    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        let a = addr & 0x07_FFFE;
        match a {
            0x00_0000..=0x03_FFFF => read_be_u16(&self.0.sub_rom, a as usize),
            0x06_8000..=0x06_8FFF => self.0.road.read_ram(((a - 0x06_8000) >> 1) as usize),
            0x07_C000..=0x07_FFFF => read_be_u16(&self.0.subram, (a - 0x07_C000) as usize),
            _ => 0xFFFF,
        }
    }
    fn fetch_byte(&mut self, addr: u32, at: u64) -> u8 {
        let a = addr & 0x07_FFFF;
        if a <= 0x03_FFFF {
            if let Some(fd) = &self.0.sub_fd1094 {
                let raw = read_be_u16(&self.0.sub_rom, (a & !1) as usize);
                let dec = fd.decrypt_fetch(a & !1, raw);
                return if (a & 1) == 0 { (dec >> 8) as u8 } else { dec as u8 };
            }
            return read_be_u8(&self.0.sub_rom, a as usize);
        }
        self.read_byte(a, at)
    }
    fn fetch_word(&mut self, addr: u32, at: u64) -> u16 {
        let a = addr & 0x07_FFFE;
        if a <= 0x03_FFFF {
            let raw = read_be_u16(&self.0.sub_rom, a as usize);
            if let Some(fd) = &mut self.0.sub_fd1094 {
                let dec = fd.decrypt_fetch_cached(a, raw);
                fd.observe_fetch(a, dec);
                return dec;
            }
            return raw;
        }
        self.read_word(a, at)
    }
    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let a = addr & 0x07_FFFF;
        match a {
            0x06_8000..=0x06_8FFF => {
                let mask = if (a & 1) == 0 { 0xFF00 } else { 0x00FF };
                let wval = if (a & 1) == 0 { u16::from(val) << 8 } else { u16::from(val) };
                self.0.road.write_ram(((a - 0x06_8000) >> 1) as usize, wval, mask);
            }
            0x07_C000..=0x07_FFFF => self.0.subram[(a - 0x07_C000) as usize] = val,
            _ => {}
        }
    }
    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        let a = addr & 0x07_FFFE;
        match a {
            0x06_8000..=0x06_8FFF => {
                self.0.road.write_ram(((a - 0x06_8000) >> 1) as usize, val, 0xFFFF)
            }
            0x07_C000..=0x07_FFFF => {
                write_be_u16(&mut self.0.subram, (a - 0x07_C000) as usize, val)
            }
            _ => {}
        }
    }
    fn ipl(&mut self, _at: u64) -> u8 {
        if self.0.sub_irq4 { 4 } else { 0 }
    }
    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.sub_irq4 { at } else { u64::MAX }
    }
    fn acknowledge_interrupt(&mut self, _level: u8, _at: u64) -> Option<u8> {
        if let Some(fd) = &mut self.0.sub_fd1094 {
            fd.on_irq();
        }
        None
    }
}

struct HangOnZ80Bus<'a>(&'a mut HangOnState);

impl Z80Bus for HangOnZ80Bus<'_> {
    fn read(&mut self, addr: u16, at: u64) -> u8 {
        match self.0.sound_kind {
            HangOnSoundKind::Ym2203Discrete => match addr {
                0x0000..=0x7FFF => read_be_u8(&self.0.sound_rom, usize::from(addr)),
                0xC000..=0xCFFF => self.0.sound_ram[usize::from(addr & 0x7FF)],
                0xD000..=0xDFFF => {
                    self.0.catch_up_sound(at);
                    // BUSY (bit 7) holds for 32 x 6 YM clocks after a data write: 192 cycles of the
                    // Z80, which shares the YM's 4 MHz (MAME ymfm `ymfm_set_busy_end`).
                    let busy = if at < self.0.ym_busy_until { 0x80 } else { 0 };
                    (self.0.ym2203.read_port((addr & 1) as u8) & 0x7F) | busy
                }
                0xE000..=0xEFFF => {
                    self.0.catch_up_sound(at);
                    self.0.pcm.read_ram((addr & 0xFF) as u8)
                }
                _ => 0xFF,
            },
            HangOnSoundKind::Ym2151Pcm512 => match addr {
                0x0000..=0x7FFF => read_be_u8(&self.0.sound_rom, usize::from(addr)),
                0xF000..=0xF7FF => {
                    self.0.catch_up_sound(at);
                    self.0.pcm.read_ram((addr & 0xFF) as u8)
                }
                0xF800..=0xFFFF => self.0.sound_ram[usize::from(addr & 0x7FF)],
                _ => 0xFF,
            },
        }
    }

    fn write(&mut self, addr: u16, val: u8, at: u64) {
        match self.0.sound_kind {
            HangOnSoundKind::Ym2203Discrete => match addr {
                0xC000..=0xCFFF => self.0.sound_ram[usize::from(addr & 0x7FF)] = val,
                0xD000..=0xDFFF => {
                    if addr & 1 != 0 {
                        self.0.ym_busy_until = at + 192;
                    }
                    self.0.catch_up_sound(at);
                    self.0.ym2203.write_port((addr & 1) as u8, val);
                }
                0xE000..=0xEFFF => {
                    self.0.catch_up_sound(at);
                    self.0.pcm.write_ram((addr & 0xFF) as u8, val);
                }
                _ => {}
            },
            HangOnSoundKind::Ym2151Pcm512 => match addr {
                0xF000..=0xF7FF => {
                    self.0.catch_up_sound(at);
                    self.0.pcm.write_ram((addr & 0xFF) as u8, val);
                }
                0xF800..=0xFFFF => self.0.sound_ram[usize::from(addr & 0x7FF)] = val,
                _ => {}
            },
        }
    }

    fn input(&mut self, port: u16, at: u64) -> u8 {
        let p = (port & 0xFF) as u8;
        match self.0.sound_kind {
            HangOnSoundKind::Ym2203Discrete => {
                if (0x40..=0x7F).contains(&p) {
                    let pc = self.0.ppi0.ack_a();
                    self.0.apply_ppi0_pc(pc);
                    self.0.sound_latch
                } else {
                    0xFF
                }
            }
            HangOnSoundKind::Ym2151Pcm512 => {
                if p <= 0x3F {
                    self.0.catch_up_sound(at);
                    self.0.ym2151.read_port(p & 1)
                } else if (0x40..=0x7F).contains(&p) {
                    let pc = self.0.ppi0.ack_a();
                    self.0.apply_ppi0_pc(pc);
                    self.0.sound_latch
                } else {
                    0xFF
                }
            }
        }
    }

    fn output(&mut self, port: u16, val: u8, at: u64) -> u32 {
        let p = (port & 0xFF) as u8;
        if self.0.sound_kind == HangOnSoundKind::Ym2151Pcm512 && p <= 0x3F {
            self.0.catch_up_sound(at);
            self.0.ym2151.write_port(p & 1, val);
        }
        0
    }

    fn int(&mut self, at: u64) -> bool {
        self.0.catch_up_sound(at);
        match self.0.sound_kind {
            HangOnSoundKind::Ym2203Discrete => self.0.ym2203.irq(),
            HangOnSoundKind::Ym2151Pcm512 => self.0.ym2151.irq(),
        }
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        // The YM's timers can fire at any of its samples: ask at each instruction.
        at
    }

    fn nmi(&mut self, _at: u64) -> bool {
        if self.0.z80_nmi_edge {
            self.0.z80_nmi_edge = false;
            true
        } else {
            false
        }
    }

    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.0.z80_nmi_edge { at } else { u64::MAX }
    }
}

struct HangOnMcuBus<'a> {
    st: &'a mut HangOnState,
    main_cycle: u64,
}

impl Mcs51Bus for HangOnMcuBus<'_> {
    fn program(&mut self, address: u16, _at: u64) -> u8 {
        if self.st.mcu_rom.is_empty() {
            0x00
        } else {
            self.st.mcu_rom[usize::from(address) % self.st.mcu_rom.len()]
        }
    }

    fn read_external(&mut self, address: u16, _at: u64) -> u8 {
        let addr = (u32::from(self.st.i8751_addr) << 16) | u32::from(address ^ 1);
        self.st.main_read_byte(addr, self.main_cycle)
    }

    fn write_external(&mut self, address: u16, value: u8, _at: u64) {
        let addr = (u32::from(self.st.i8751_addr) << 16) | u32::from(address ^ 1);
        if addr == 0x40385 {
            return;
        }
        self.st.main_write_byte(addr, value, self.main_cycle);
    }

    fn write_port(&mut self, port: u8, value: u8, _at: u64) {
        if port == 1 {
            self.st.i8751_addr = (((value >> 6) & 1) << 4) | ((value & 0x38) >> 3);
            let irq = (!value) & 0x07;
            if irq != 0 {
                self.st.main_irq_hold = irq;
            }
        }
    }

    fn int0(&mut self, _at: u64) -> bool {
        self.st.in_vblank
    }
}

struct SegaHangOnBoard {
    desc: &'static RomSetDesc,
    maincpu: M68kCpu,
    subcpu: M68kCpu,
    soundcpu: Z80Cpu,
    mcu: Mcs51Cpu,
    state: HangOnState,
    mixer: AudioMixer,
    pen_buf: Vec<u16>,
    pri_buf: Vec<u8>,
    spr_buf: Vec<u16>,
    rgba: Vec<u8>,
}

impl SegaHangOnBoard {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let desc = rom_set.desc;
        let meta = find_game_meta(desc.shortname).copied().unwrap_or(SegaGameMeta {
            shortname: desc.shortname,
            machine: "hangon",
            input: "hangon",
            init: "init_generic",
            source_driver: "segahang",
        });
        let roms = unpack_set_roms(rom_set, find_rom_layout(desc.shortname));
        Self::from_parts(desc, meta, roms, config)
    }

    fn from_parts(
        desc: &'static RomSetDesc,
        meta: SegaGameMeta,
        roms: BTreeMap<String, Vec<u8>>,
        config: &DriverConfig,
    ) -> Result<Self, String> {
        let sharrier_video =
            matches!(meta.init, "init_sharrier" | "init_endurobl" | "init_endurob2");
        let sound_kind = match meta.machine {
            "shangupb" | "shangonro" | "enduror" | "endurord" => HangOnSoundKind::Ym2151Pcm512,
            _ => HangOnSoundKind::Ym2203Discrete,
        };
        let input_kind = match meta.input {
            "hangon2" => HangOnInputKind::HangOn2,
            "shangupb" => HangOnInputKind::ShangUpb,
            "shangonro" => HangOnInputKind::ShangOnRo,
            "sharrier" => HangOnInputKind::SpaceHarrier,
            "enduror" => HangOnInputKind::EnduroRacer,
            _ => HangOnInputKind::HangOn,
        };
        let cpu_clock_hz = if sharrier_video || matches!(meta.machine, "shangupb" | "shangonro") {
            10_000_000
        } else {
            6_293_700
        };

        let raw_main = take_region(&roms, "", "maincpu");
        let (main_rom_op, main_rom_data) = if meta.init == "init_endurobl" {
            let mut op = vec![0xFFu8; 0x40000];
            let s1 = raw_main.get(0x30000..0x40000).unwrap_or(&[]);
            op[..s1.len()].copy_from_slice(s1);
            let s2 = raw_main.get(0x10000..0x30000).unwrap_or(&[]);
            op[0x10000..0x10000 + s2.len()].copy_from_slice(s2);
            (op, raw_main)
        } else if has_region(&roms, "", "maincpu:key")
            && matches!(meta.machine, "enduror" | "enduror1")
        {
            let key = take_region(&roms, "", "maincpu:key");
            fd1089_decrypt_region(Fd1089Variant::B, 0, &raw_main, &key)
        } else {
            (raw_main.clone(), raw_main)
        };

        let sub_rom = take_region(&roms, "", "subcpu");
        let sub_fd1094 = if has_region(&roms, "", "subcpu:key") {
            Some(Fd1094::new(&take_region(&roms, "", "subcpu:key")))
        } else {
            None
        };
        let sound_rom = take_region(&roms, "", "soundcpu");
        let mcu_rom = take_region(&roms, "", "mcu");
        let has_mcu = !mcu_rom.is_empty();
        let tiles_chunky = decode_tiles_3bpp(&take_region(&roms, "", "gfx1"));
        let sprite_rom = take_region(&roms, "", "sprites");
        let zoom_rom = take_region(&roms, "", "sprites:zoom");
        let road_rom = take_region(&roms, "", "segaic16road");
        let pcm_rom = take_region(&roms, "", "pcm");

        let road_kind = if sharrier_video { RoadKind::SpaceHarrier } else { RoadKind::HangOn };
        let pal_mode = if sharrier_video { PaletteMode::Standard } else { PaletteMode::HangOn };
        let pcm_bank = if sound_kind == HangOnSoundKind::Ym2151Pcm512 {
            BankConfig::BANK_512
        } else {
            BankConfig::UNBANKED
        };
        let adc_delay = (74 * cpu_clock_hz) / 1_048_950;

        let sprite_cfg = SpriteConfig { xorigin: 189, yorigin: -1, ..SpriteConfig::default() };

        let state = HangOnState {
            sharrier_video,
            sound_kind,
            input_kind,
            cpu_clock_hz,
            has_mcu,
            main_rom_op,
            main_rom_data,
            sub_rom,
            sound_rom,
            mcu_rom,
            tiles_chunky,
            sprite_rom,
            zoom_rom,
            pcm_rom,
            sub_fd1094,
            workram: vec![0; 0x4000],
            subram: vec![0; 0x4000],
            sound_ram: vec![0; 0x800],
            spriteram: vec![0; if sharrier_video { 0x800 } else { 0x400 }],
            tilemap: SegaTilemap::new(TilemapType::HangOn, 0x000, 0, 2),
            road: SegaRoad::new(road_kind, &road_rom, 0x038, 0x7C0, 0x7C0, 0),
            palette: SegaPalette::new(2048, pal_mode),
            sprite_cfg,
            shadow: false,
            ppi0: I8255::new(),
            ppi1: I8255::new(),
            adc: Adc0804::new(adc_delay),
            adc_select: 0,
            sound_latch: 0,
            sound_mute: false,
            ym_busy_until: 0,
            sound_reset_held: false,
            sound_reset_edge: false,
            z80_nmi_line: false,
            z80_nmi_edge: false,
            sub_reset_held: false,
            sub_reset_edge: false,
            sub_irq4: false,
            main_irq_hold: 0,
            i8751_addr: 0,
            in_vblank: false,
            ym2203: Ym2203::new(),
            ym2151: Ym2151::new(),
            pcm: SegaPcm::new(pcm_bank),
            fm_cycle: 0,
            pcm_cycle: 0,
            render_audio_now: false,
            fm_mono_buf: Vec::with_capacity(2048),
            fm_stereo_buf: Vec::with_capacity(4096),
            pcm_buf: Vec::with_capacity(4096),
            input: FrameInput::default(),
            driver_cfg: *config,
        };

        let mut board = Self {
            desc,
            maincpu: M68kCpu::new(),
            subcpu: M68kCpu::new(),
            soundcpu: crate::z80::power_on(),
            mcu: Mcs51Cpu::new(Mcs51Model::I8751),
            state,
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            pen_buf: vec![0; PIXELS],
            pri_buf: vec![0; PIXELS],
            spr_buf: vec![0xFFFF; PIXELS],
            rgba: vec![0; PIXELS * 4],
        };
        board.reset();
        Ok(board)
    }

    fn reset_subcpu(&mut self) {
        if let Some(fd) = &mut self.state.sub_fd1094 {
            fd.reset();
        }
        let mut bus = HangOnSubBus(&mut self.state);
        self.subcpu.reset(&mut bus);
        if let Some(fd) = &self.state.sub_fd1094 {
            let (ssp, pc) = fd.decrypt_reset_vectors(&self.state.sub_rom);
            self.subcpu.ssp = ssp;
            self.subcpu.pc = pc;
        }
    }

    fn render_video(&mut self) {
        if !self.state.tilemap.display_enable {
            for px in self.rgba.as_chunks_mut::<4>().0 {
                *px = [0, 0, 0, 255];
            }
            return;
        }

        if self.state.sharrier_video {
            render_sprites_sharrier(
                &mut self.state.spriteram,
                &self.state.sprite_rom,
                &self.state.zoom_rom,
                &self.state.sprite_cfg,
                SCREEN_W,
                SCREEN_H,
                &mut self.spr_buf,
            );
        } else {
            render_sprites_hangon(
                &mut self.state.spriteram,
                &self.state.sprite_rom,
                &self.state.zoom_rom,
                &self.state.sprite_cfg,
                SCREEN_W,
                SCREEN_H,
                &mut self.spr_buf,
            );
        }

        self.pen_buf.fill(0);
        self.pri_buf.fill(0);

        self.state.road.draw(SCREEN_W, SCREEN_H, false, &mut self.pen_buf);

        self.state.tilemap.draw_layer_dual_pri(
            &self.state.tiles_chunky,
            SCREEN_W,
            SCREEN_H,
            TileLayer::Background,
            0x01,
            0x02,
            &mut self.pen_buf,
            &mut self.pri_buf,
        );
        self.state.tilemap.draw_layer_dual_pri(
            &self.state.tiles_chunky,
            SCREEN_W,
            SCREEN_H,
            TileLayer::Foreground,
            0x02,
            0x04,
            &mut self.pen_buf,
            &mut self.pri_buf,
        );

        self.state.road.draw(SCREEN_W, SCREEN_H, true, &mut self.pen_buf);

        self.state.tilemap.draw_layer_dual_pri(
            &self.state.tiles_chunky,
            SCREEN_W,
            SCREEN_H,
            TileLayer::Text,
            0x08,
            0x08,
            &mut self.pen_buf,
            &mut self.pri_buf,
        );

        let norm_pal: &[[u8; 4]; 2048] = self.state.palette.normal.as_slice().try_into().unwrap();
        let dst_pixels = self.rgba.as_chunks_mut::<4>().0;
        if !self.state.sharrier_video {
            let eff_pal: &[[u8; 4]; 2048] = if self.state.shadow {
                self.state.palette.shadow.as_slice().try_into().unwrap()
            } else {
                self.state.palette.hilight.as_slice().try_into().unwrap()
            };
            for (dst, (&pen, (&pri, &pix))) in dst_pixels
                .iter_mut()
                .zip(self.pen_buf.iter().zip(self.pri_buf.iter().zip(self.spr_buf.iter())))
            {
                if pix != 0xFFFF {
                    let priority = (pix >> 10) & 3;
                    if (1u8 << priority) > pri {
                        if (pix & 0x3F0) == 0x3F0 {
                            *dst = eff_pal[usize::from(pen) & 0x7FF];
                        } else {
                            *dst = norm_pal[usize::from(0x400 | (pix & 0x3FF))];
                        }
                        continue;
                    }
                }
                *dst = norm_pal[usize::from(pen) & 0x7FF];
            }
        } else {
            let eff_pal: &[[u8; 4]; 2048] =
                self.state.palette.effect.as_slice().try_into().unwrap();
            for (dst, (&pen, (&pri, &pix))) in dst_pixels
                .iter_mut()
                .zip(self.pen_buf.iter().zip(self.pri_buf.iter().zip(self.spr_buf.iter())))
            {
                if pix != 0xFFFF {
                    let priority = ((pix >> 9) & 2) | 1;
                    if (1u8 << priority) > pri {
                        if (pix & 0x80F) == 0x00A {
                            *dst = eff_pal[usize::from(pen) & 0x7FF];
                        } else {
                            *dst = norm_pal[usize::from(0x400 | (pix & 0x3FF))];
                        }
                        continue;
                    }
                }
                *dst = norm_pal[usize::from(pen) & 0x7FF];
            }
        }
    }
}

impl ArcadeDriver for SegaHangOnBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        let sound = match self.state.sound_kind {
            HangOnSoundKind::Ym2203Discrete => "YM2203 + SegaPCM",
            HangOnSoundKind::Ym2151Pcm512 => "YM2151 + SegaPCM",
        };
        let mcu = if self.state.has_mcu { " + i8751" } else { "" };
        format!(
            "Sega {} (2x68000 @ {:.2} MHz + Z80 @ 4 MHz{mcu}, {sound})",
            if self.state.sharrier_video { "Space Harrier" } else { "Hang-On" },
            self.state.cpu_clock_hz as f64 / 1_000_000.0,
        )
    }

    fn reset(&mut self) {
        self.state.reset();
        self.mixer.reset();
        {
            let mut bus = HangOnMainBus(&mut self.state);
            self.maincpu.reset(&mut bus);
        }
        self.reset_subcpu();
        let cycles = self.soundcpu.cycles();
        self.soundcpu = crate::z80::power_on();
        self.soundcpu.set_cycles(cycles);
        self.state.fm_cycle = self.soundcpu.cycles();
        self.state.pcm_cycle = self.soundcpu.cycles();
        self.mcu.reset();
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.state.driver_cfg = *config;
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.input = *input;
        self.state.render_audio_now = render_audio;
        self.state.fm_mono_buf.clear();
        self.state.fm_stereo_buf.clear();
        self.state.pcm_buf.clear();

        // Pixel clock = 25.1748 MHz / 4 = 6.2937 MHz, 400 * 262 = 104,800 pixels a frame
        // (~60.054 Hz, MAME segahang.cpp); frames are counted on each CPU's clock.
        let rate = |cycles: u64, clock: u64| {
            let (s, e) = crate::frame::bounds_rate(cycles, clock, 6_293_700, 104_800);
            (s, e, e - (s + 1) as u64)
        };
        let main_clock = self.state.cpu_clock_hz
            * u64::from(self.state.driver_cfg.cpu_speed_percent.clamp(25, 400))
            / 100;
        let (main_start, main_end, main_frame_cyc) = rate(self.maincpu.cycles(), main_clock);
        let (sub_start, sub_end, sub_frame_cyc) =
            rate(self.subcpu.cycles(), self.state.cpu_clock_hz);
        let (z80_start, z80_end, z80_frame_cyc) = rate(self.soundcpu.cycles(), 4_000_000);
        // The i8751 runs at 8 MHz, a machine cycle every 12 clocks.
        let (mcu_start, mcu_end) =
            crate::frame::bounds_rate(self.mcu.cycles(), 8_000_000, 6_293_700 * 12, 104_800);
        let mcu_frame_cyc = mcu_end - (mcu_start + 1) as u64;
        let has_sub_fd = self.state.sub_fd1094.is_some();
        // Fine interleaving keeps 68000 PPI0 writes and Z80 NMI acks in lockstep
        // (MAME's sync_ppi_w yields on every PPI0 write).
        let sub_slices = 8u32;
        let total_slices = SCANLINES_PER_FRAME * sub_slices;

        // A frame starts at VBLANK, line 224 (`crate::frame`).
        for i in 0..SCANLINES_PER_FRAME {
            let line = (224 + i) % SCANLINES_PER_FRAME;
            if line == 224 {
                self.state.in_vblank = true;
                if !self.state.has_mcu && main_start >= 0 {
                    self.state.main_irq_hold = 4;
                    self.maincpu.invalidate_irq_cache();
                }
            } else if line == 0 {
                self.state.in_vblank = false;
            }

            for sub in 0..sub_slices {
                let slice_idx = u64::from(i * sub_slices + sub + 1);
                let last = slice_idx == u64::from(total_slices);
                let tgt = |start: i64, end: u64, frame: u64| {
                    if last {
                        end
                    } else {
                        crate::frame::at(start, frame * slice_idx / u64::from(total_slices))
                    }
                };
                let main_tgt = tgt(main_start, main_end, main_frame_cyc);
                let sub_tgt = tgt(sub_start, sub_end, sub_frame_cyc);
                let z80_tgt = tgt(z80_start, z80_end, z80_frame_cyc);
                let mcu_tgt = tgt(mcu_start, mcu_end, mcu_frame_cyc);

                {
                    let mut mbus = HangOnMainBus(&mut self.state);
                    self.maincpu.run(&mut mbus, main_tgt);
                }

                if self.state.sub_reset_edge {
                    self.state.sub_reset_edge = false;
                    self.reset_subcpu();
                }
                if !self.state.sub_reset_held {
                    if self.state.sub_irq4 {
                        self.subcpu.invalidate_irq_cache();
                    }
                    let mut sbus = HangOnSubBus(&mut self.state);
                    run_m68k_to(
                        &mut self.subcpu,
                        &mut sbus,
                        sub_tgt,
                        has_sub_fd,
                        |b, pc| {
                            if let Some(fd) = &mut b.0.sub_fd1094 {
                                fd.begin_instruction(pc);
                            }
                        },
                        |b| {
                            if let Some(fd) = &mut b.0.sub_fd1094 {
                                fd.end_instruction();
                            }
                        },
                    );
                } else {
                    self.subcpu.set_cycles(sub_tgt);
                }

                if self.state.has_mcu {
                    let mut mcu_bus =
                        HangOnMcuBus { st: &mut self.state, main_cycle: self.maincpu.cycles() };
                    self.mcu.run(&mut mcu_bus, mcu_tgt);
                    if self.state.main_irq_hold != 0 {
                        self.maincpu.invalidate_irq_cache();
                    }
                }

                if self.state.sound_reset_edge {
                    self.state.sound_reset_edge = false;
                    self.soundcpu.reset();
                    self.state.z80_nmi_edge = false;
                    self.state.fm_cycle = self.soundcpu.cycles();
                    self.state.pcm_cycle = self.soundcpu.cycles();
                }
                if !self.state.sound_reset_held {
                    let mut zbus = HangOnZ80Bus(&mut self.state);
                    crate::trace::run_z80_as("soundcpu", &mut self.soundcpu, &mut zbus, z80_tgt);
                    self.state.catch_up_sound(self.soundcpu.cycles());
                } else {
                    self.soundcpu.set_cycles(z80_tgt);
                    self.state.catch_up_sound(z80_tgt);
                }
            }
        }

        if render_video {
            self.render_video();
        }
        if render_audio {
            self.mixer.begin_frame(AUDIO_FRAMES_PER_VIDEO_FRAME);
            match self.state.sound_kind {
                HangOnSoundKind::Ym2203Discrete => {
                    self.mixer.mix_resampled_mono(&self.state.fm_mono_buf, 110);
                    self.mixer.mix_resampled_stereo(&self.state.pcm_buf, 180);
                }
                HangOnSoundKind::Ym2151Pcm512 => {
                    self.mixer.mix_resampled_stereo(&self.state.fm_stereo_buf, 128);
                    self.mixer.mix_resampled_stereo(&self.state.pcm_buf, 200);
                }
            }
            self.mixer.finish_frame(false);
        }
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SCREEN_W as u32, height: SCREEN_H as u32, rgba: &self.rgba }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.state.workram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SHON", 1, |io, _| {
            self.maincpu.state(io);
            self.subcpu.state(io);
            self.soundcpu.state(io);
            self.mcu.state(io);
            self.state.workram.state(io);
            self.state.subram.state(io);
            self.state.sound_ram.state(io);
            self.state.spriteram.state(io);
            self.state.tilemap.state(io);
            self.state.road.state(io);
            self.state.palette.state(io);
            self.state.sprite_cfg.state(io);
            self.state.shadow.state(io);
            self.state.ppi0.state(io);
            self.state.ppi1.state(io);
            self.state.adc.state(io);
            self.state.adc_select.state(io);
            self.state.sound_latch.state(io);
            self.state.sound_mute.state(io);
            self.state.sound_reset_held.state(io);
            self.state.sound_reset_edge.state(io);
            self.state.z80_nmi_line.state(io);
            self.state.z80_nmi_edge.state(io);
            self.state.sub_reset_held.state(io);
            self.state.sub_reset_edge.state(io);
            self.state.sub_irq4.state(io);
            self.state.main_irq_hold.state(io);
            self.state.i8751_addr.state(io);
            self.state.in_vblank.state(io);
            if let Some(fd) = &mut self.state.sub_fd1094 {
                fd.state(io);
            }
            self.state.ym2203.state(io);
            self.state.ym2151.state(io);
            self.state.pcm.state(io);
            self.state.fm_cycle.state(io);
            self.state.pcm_cycle.state(io);
            self.mixer.state(io);
        });
    }
}

/// Creates a Sega Hang-On / Space Harrier / Enduro Racer driver.
pub fn create_hangon(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(SegaHangOnBoard::new(rom_set, config)?))
}

// ===========================================================================
// 2. Sega OutRun / Super Hang-On / Turbo OutRun (`sega_outrun`)
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OutRunInputKind {
    OutRun,
    OutRunDx,
    TurboOutRun,
    TurboOutRunC,
    TurboOutRunCt,
    TurboOutRunM,
    SuperHangOn,
}

/// Checks if `addr` matches a 315-5195 sub-mapping inside region `region_idx` and returns
/// the offset within that sub-mapping.
#[inline]
fn mapper_subrange(
    mapper: &Mapper315_5195,
    region_idx: usize,
    addr: u32,
    offset: u32,
    length: u32,
    mirror: u32,
) -> Option<u32> {
    let r = mapper.regions[region_idx];
    if !r.contains(addr) {
        return None;
    }
    let rel = r.offset(addr);
    let eff_mirror = mirror & r.size_mask;
    let eff_start = offset & r.size_mask;
    let eff_len = length.min(r.size_mask + 1);
    let unmirrored = rel & !eff_mirror;
    if unmirrored >= eff_start && unmirrored < eff_start + eff_len {
        Some(unmirrored - eff_start)
    } else {
        None
    }
}

#[derive(Clone, Copy, Debug)]
enum OutRunTarget {
    MainRom(u32),
    WorkRam(u32),
    TileRam(u32),
    TextRam(u32),
    PaletteRam(u32),
    SpriteRam(u32),
    MiscIo(u32),
    SubRom(u32),
    Cpu1Ram(u32),
    RoadRam(u32),
    RoadCtrl,
    MapperReg(u32),
}

struct OutRunState {
    shangon_video: bool,
    is_bootleg: bool,
    input_kind: OutRunInputKind,

    // ROMs
    main_rom_op: Vec<u8>,
    main_rom_data: Vec<u8>,
    sub_rom: Vec<u8>,
    sound_rom: Vec<u8>,
    tiles_chunky: Vec<u8>,
    sprite_rom: Vec<u8>,
    pcm_rom: Vec<u8>,

    // Optional FD1094 on maincpu (Turbo OutRun)
    main_fd1094: Option<Fd1094>,

    // 315-5195 Memory Mapper
    mapper: Mapper315_5195,

    // RAM
    workram: Vec<u8>, // 32 KiB (also NVRAM)
    cpu1ram: Vec<u8>, // 32 KiB shared with subcpu
    sound_ram: Vec<u8>,
    spriteram: Vec<u16>,
    sprite_buffer: Vec<u16>,

    // Video hardware
    tilemap: SegaTilemap,
    road: SegaRoad,
    palette: SegaPalette,
    sprite_cfg: SpriteConfig,

    // Peripherals & IRQs
    ppi: I8255,
    adc: Adc0804,
    adc_select: u8,
    irq2_state: bool,
    vblank_irq_state: bool,
    sub_irq4: bool,
    sub_reset_pending: bool,
    sound_reset_held: bool,
    sound_reset_edge: bool,
    sound_mute: bool,
    z80_nmi_edge: bool,
    bankmotor_pos: i32,
    bankmotor_delta: i32,
    gear_high: bool,
    prev_gear_btn: bool,

    // Sound chips
    ym2151: Ym2151,
    pcm: SegaPcm,
    ym_cycle: u64,
    pcm_cycle: u64,
    render_audio_now: bool,
    ym_buf: Vec<i16>,
    pcm_buf: Vec<i16>,

    // Input & config
    input: FrameInput,
    driver_cfg: DriverConfig,
}

impl OutRunState {
    fn reset(&mut self) {
        self.mapper.reset();
        if self.is_bootleg {
            const BOOTLEG_MAP: [u8; 16] = [
                0x02, 0x00, 0x0D, 0x10, 0x00, 0x12, 0x0C, 0x13, 0x08, 0x14, 0x0F, 0x20, 0x00, 0x00,
                0x00, 0x00,
            ];
            self.mapper.configure_explicit(&BOOTLEG_MAP);
        }
        if let Some(fd) = &mut self.main_fd1094 {
            fd.reset();
        }
        self.cpu1ram.fill(0);
        self.sound_ram.fill(0);
        self.spriteram.fill(0);
        self.sprite_buffer.fill(0);
        self.tilemap.reset();
        self.road.reset();
        self.palette.reset();
        self.ppi.reset();
        self.adc.reset();
        self.adc_select = 0;
        self.irq2_state = false;
        self.vblank_irq_state = false;
        self.sub_irq4 = false;
        self.sub_reset_pending = false;
        self.sound_reset_held = false;
        self.sound_reset_edge = false;
        self.sound_mute = false;
        self.z80_nmi_edge = false;
        self.bankmotor_pos = 0x8000;
        self.bankmotor_delta = 0;
        self.gear_high = false;
        self.prev_gear_btn = false;
        self.ym2151.reset();
        self.pcm.reset();
        self.ym_cycle = 0;
        self.pcm_cycle = 0;
        self.ym_buf.clear();
        self.pcm_buf.clear();
    }

    /// Resolves a 24-bit main CPU address through the 315-5195 region priority chain (`0..=5`).
    fn decode_main_addr(&self, addr: u32) -> OutRunTarget {
        let a = addr & 0x00FF_FFFF;
        // Region 0 (highest priority)
        if let Some(off) = mapper_subrange(&self.mapper, 0, a, 0x00000, 0x60000, 0xF80000) {
            return OutRunTarget::MainRom(off);
        }
        if let Some(off) = mapper_subrange(&self.mapper, 0, a, 0x60000, 0x08000, 0xF98000) {
            return OutRunTarget::WorkRam(off);
        }
        // Region 1
        if let Some(off) = mapper_subrange(&self.mapper, 1, a, 0x10000, 0x01000, 0xFEF000) {
            return OutRunTarget::TextRam(off);
        }
        if let Some(off) = mapper_subrange(&self.mapper, 1, a, 0x00000, 0x10000, 0xFE0000) {
            return OutRunTarget::TileRam(off);
        }
        // Region 2
        if let Some(off) = mapper_subrange(&self.mapper, 2, a, 0x00000, 0x02000, 0xFFE000) {
            return OutRunTarget::PaletteRam(off);
        }
        // Region 3
        if let Some(off) = mapper_subrange(&self.mapper, 3, a, 0x00000, 0x01000, 0xFFF000) {
            return OutRunTarget::SpriteRam(off);
        }
        // Region 4
        if let Some(off) = mapper_subrange(&self.mapper, 4, a, 0x90000, 0x10000, 0xF00000) {
            return OutRunTarget::MiscIo(off);
        }
        // Region 5
        if let Some(off) = mapper_subrange(&self.mapper, 5, a, 0x00000, 0x60000, 0xF00000) {
            return OutRunTarget::SubRom(off);
        }
        if let Some(off) = mapper_subrange(&self.mapper, 5, a, 0x60000, 0x08000, 0xF18000) {
            return OutRunTarget::Cpu1Ram(off);
        }
        if let Some(off) = mapper_subrange(&self.mapper, 5, a, 0x80000, 0x01000, 0xF0F000) {
            return OutRunTarget::RoadRam(off);
        }
        if mapper_subrange(&self.mapper, 5, a, 0x90000, 0x10000, 0xF00000).is_some() {
            return OutRunTarget::RoadCtrl;
        }
        OutRunTarget::MapperReg((a >> 1) & 0x1F)
    }

    fn read_digital_port(&self, idx: usize) -> u8 {
        let p = self.input.pads[0];
        let p2 = self.input.pads[1];
        match idx & 3 {
            0 => {
                if self.shangon_video {
                    0xFF
                } else {
                    let mut v = 0xEFu8; // bit 4 gear shift is active-high
                    if p.has(ArcadePad::TEST) || self.input.service_active {
                        v &= !0x02;
                    }
                    if p.has(ArcadePad::SERVICE) {
                        v &= !0x04;
                    }
                    if p.has(ArcadePad::START) {
                        v &= !0x08;
                    }
                    if self.gear_high {
                        v |= 0x10;
                    }
                    if matches!(
                        self.input_kind,
                        OutRunInputKind::TurboOutRun
                            | OutRunInputKind::TurboOutRunC
                            | OutRunInputKind::TurboOutRunCt
                            | OutRunInputKind::TurboOutRunM
                    ) && p.has(ArcadePad::BTN4)
                    {
                        v &= !0x20;
                    }
                    if p.has(ArcadePad::COIN) {
                        v &= !0x40;
                    }
                    if p2.has(ArcadePad::COIN) {
                        v &= !0x80;
                    }
                    v
                }
            }
            1 => {
                if self.shangon_video {
                    let mut v = 0xFFu8;
                    if p.has(ArcadePad::COIN) {
                        v &= !0x01;
                    }
                    if p2.has(ArcadePad::COIN) {
                        v &= !0x02;
                    }
                    if p.has(ArcadePad::TEST) || self.input.service_active {
                        v &= !0x04;
                    }
                    if p.has(ArcadePad::SERVICE) {
                        v &= !0x08;
                    }
                    if p.has(ArcadePad::START) {
                        v &= !0x10;
                    }
                    if p.has(ArcadePad::BTN3) || p.has(ArcadePad::BTN4) {
                        v &= !0x20;
                    }
                    v
                } else {
                    0xFF
                }
            }
            2 => {
                let dip_override = self.input.dip_a | self.driver_cfg.dip_a;
                if dip_override != 0 {
                    !dip_override
                } else if self.driver_cfg.free_play {
                    0x00
                } else {
                    0xFF
                }
            }
            _ => {
                let default_dsw = match self.input_kind {
                    OutRunInputKind::OutRun => 0xF9,
                    OutRunInputKind::OutRunDx => 0xFC,
                    OutRunInputKind::TurboOutRun => 0xD9,
                    OutRunInputKind::TurboOutRunC => 0xD8,
                    OutRunInputKind::TurboOutRunCt => 0xF8,
                    OutRunInputKind::TurboOutRunM => 0xDB,
                    OutRunInputKind::SuperHangOn => 0xFE,
                };
                let dip_override = self.input.dip_b | self.driver_cfg.dip_b;
                default_dsw ^ dip_override
            }
        }
    }

    fn read_analog(&self) -> u8 {
        let p = self.input.pads[0];
        let ax = self.input.axes[0];
        let trig = self.input.triggers[0];
        let steer_rev = self.shangon_video;
        match self.adc_select & 7 {
            0 => analog_centered(
                ax[0],
                p.has(ArcadePad::LEFT),
                p.has(ArcadePad::RIGHT),
                0x20,
                0xE0,
                steer_rev,
            ),
            1 => analog_pedal(
                trig[1],
                ax[3],
                p.has(ArcadePad::BTN1) || p.has(ArcadePad::UP),
                0x00,
                0xFF,
            ),
            2 => analog_pedal(
                trig[0],
                ax[3].saturating_neg(),
                p.has(ArcadePad::BTN2) || p.has(ArcadePad::DOWN),
                0x00,
                0xFF,
            ),
            3 => {
                if self.shangon_video {
                    0x10
                } else {
                    ((self.bankmotor_pos >> 8) & 0xFF) as u8
                }
            }
            _ => 0x10,
        }
    }

    fn bankmotor_limit_r(&mut self, at: u64) -> u8 {
        let intr = self.adc.intr_r(at);
        if self.shangon_video {
            return intr << 6;
        }
        let mut ret = 0xFFu8;
        let pos = (self.bankmotor_pos >> 8) & 0xFF;
        if pos <= 0x22 {
            ret ^= 0x20;
        } else if (0x7E..=0x82).contains(&pos) {
            ret ^= 0x10;
        } else if pos >= 0xDE {
            ret ^= 0x08;
        }
        if intr == 0 {
            ret ^= 0x40;
        }
        ret
    }

    fn video_control_w(&mut self, data: u8) {
        self.tilemap.display_enable = (data & 0x20) != 0;
        self.adc_select = (data >> 2) & 7;
        let new_z80_reset = (data & 0x01) == 0;
        if self.sound_reset_held && !new_z80_reset {
            self.sound_reset_edge = true;
        }
        self.sound_reset_held = new_z80_reset;
    }

    fn misc_io_read(&mut self, byte_off: u32, at: u64) -> u16 {
        let woff = byte_off >> 1;
        if !self.shangon_video {
            let off = woff & 0x3F;
            match off & 0x38 {
                0x00 => {
                    let pa = self.bankmotor_limit_r(at);
                    u16::from(self.ppi.read(off & 3, || pa, || 0, || 0))
                }
                0x08 => u16::from(self.read_digital_port((off & 3) as usize)),
                0x18 => u16::from(self.adc.read(at)),
                0x30 => 0xFFFF, // watchdog reset_r
                _ => 0xFFFF,
            }
        } else {
            let off = woff & 0x181F;
            match off {
                0x0800..=0x0803 => u16::from(self.read_digital_port((off & 3) as usize)),
                0x1810 => u16::from(self.adc.read(at)),
                _ => 0xFFFF,
            }
        }
    }

    fn misc_io_write(&mut self, byte_off: u32, data: u16, mask: u16, at: u64) {
        let woff = byte_off >> 1;
        if !self.shangon_video {
            let off = woff & 0x3F;
            match off & 0x38 {
                0x00 => {
                    if (mask & 0x00FF) != 0 {
                        let mut out_b = None;
                        let mut out_c = None;
                        self.ppi.write(
                            off & 3,
                            data as u8,
                            |_| {},
                            |v| out_b = Some(v),
                            |v| out_c = Some(v),
                        );
                        if let Some(v) = out_b {
                            let d = i32::from(v & 0x0F);
                            if d != 0 {
                                self.bankmotor_delta = 8 - d;
                            }
                        }
                        if let Some(v) = out_c {
                            self.video_control_w(v);
                        }
                    }
                }
                0x10 => {
                    if (mask & 0x00FF) != 0 {
                        self.sound_mute = (data & 0x80) == 0;
                    }
                }
                0x18 => {
                    let vin = self.read_analog();
                    self.adc.write(at, vin);
                }
                0x30 => {} // watchdog reset
                0x38 => {
                    // Sprite double-buffer swap
                    std::mem::swap(&mut self.spriteram, &mut self.sprite_buffer);
                    if !self.spriteram.is_empty() {
                        self.spriteram[0] = 0xFFFF;
                    }
                }
                _ => {}
            }
        } else {
            let off = woff & 0x181F;
            match off {
                0x0000 => {
                    if (mask & 0x00FF) != 0 {
                        let b = data as u8;
                        self.adc_select = (b >> 6) & 3;
                        self.tilemap.display_enable = (b & 0x20) != 0;
                    }
                }
                0x0010 => {
                    if (mask & 0x00FF) != 0 {
                        let new_z80_reset = (data & 1) == 0;
                        if self.sound_reset_held && !new_z80_reset {
                            self.sound_reset_edge = true;
                        }
                        self.sound_reset_held = new_z80_reset;
                    }
                }
                0x1800 => {} // watchdog
                0x1810 => {
                    let vin = self.read_analog();
                    self.adc.write(at, vin);
                }
                _ => {}
            }
        }
    }

    fn catch_up_sound(&mut self, z80_at: u64) {
        if self.render_audio_now {
            while self.ym_cycle + 64 <= z80_at {
                self.ym_cycle += 64;
                let (l, r) = self.ym2151.step_sample();
                if self.sound_mute {
                    self.ym_buf.push(0);
                    self.ym_buf.push(0);
                } else {
                    self.ym_buf.push(l);
                    self.ym_buf.push(r);
                }
            }
        } else if z80_at >= self.ym_cycle + 64 {
            let n = (z80_at - self.ym_cycle) / 64;
            self.ym_cycle += n * 64;
            self.ym2151.step_timers_only(n as u32);
        }
        while self.pcm_cycle + 128 <= z80_at {
            self.pcm_cycle += 128;
            let (l, r) = self.pcm.step_sample(&self.pcm_rom);
            if self.render_audio_now {
                if self.sound_mute {
                    self.pcm_buf.push(0);
                    self.pcm_buf.push(0);
                } else {
                    self.pcm_buf.push(l);
                    self.pcm_buf.push(r);
                }
            }
        }
    }
}

struct OutRunMainBus<'a>(&'a mut OutRunState);

impl M68kBus for OutRunMainBus<'_> {
    fn read_byte(&mut self, addr: u32, at: u64) -> u8 {
        match self.0.decode_main_addr(addr) {
            OutRunTarget::MainRom(off) => read_be_u8(&self.0.main_rom_data, off as usize),
            OutRunTarget::WorkRam(off) => read_be_u8(&self.0.workram, off as usize),
            OutRunTarget::TileRam(off) => {
                read_u16_slice_byte(&self.0.tilemap.tileram, off as usize)
            }
            OutRunTarget::TextRam(off) => {
                read_u16_slice_byte(&self.0.tilemap.textram, off as usize)
            }
            OutRunTarget::PaletteRam(off) => read_u16_slice_byte(&self.0.palette.raw, off as usize),
            OutRunTarget::SpriteRam(off) => read_u16_slice_byte(&self.0.spriteram, off as usize),
            OutRunTarget::MiscIo(off) => {
                let w = self.0.misc_io_read(off, at);
                if (addr & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            OutRunTarget::SubRom(off) => read_be_u8(&self.0.sub_rom, off as usize),
            OutRunTarget::Cpu1Ram(off) => read_be_u8(&self.0.cpu1ram, off as usize),
            OutRunTarget::RoadRam(off) => read_u16_slice_byte(&self.0.road.roadram, off as usize),
            OutRunTarget::RoadCtrl => {
                self.0.road.swap_buffer();
                0xFF
            }
            OutRunTarget::MapperReg(reg) => {
                if (addr & 1) == 1 {
                    self.0.mapper.read_reg(reg)
                } else {
                    0xFF
                }
            }
        }
    }

    fn read_word(&mut self, addr: u32, at: u64) -> u16 {
        let a = addr & 0x00FF_FFFE;
        match self.0.decode_main_addr(a) {
            OutRunTarget::MainRom(off) => read_be_u16(&self.0.main_rom_data, off as usize),
            OutRunTarget::WorkRam(off) => read_be_u16(&self.0.workram, off as usize),
            OutRunTarget::TileRam(off) => self.0.tilemap.read_tileram((off >> 1) as usize),
            OutRunTarget::TextRam(off) => self.0.tilemap.read_textram((off >> 1) as usize),
            OutRunTarget::PaletteRam(off) => self.0.palette.read_word((off >> 1) as usize),
            OutRunTarget::SpriteRam(off) => {
                self.0.spriteram[((off >> 1) as usize) % self.0.spriteram.len()]
            }
            OutRunTarget::MiscIo(off) => self.0.misc_io_read(off, at),
            OutRunTarget::SubRom(off) => read_be_u16(&self.0.sub_rom, off as usize),
            OutRunTarget::Cpu1Ram(off) => read_be_u16(&self.0.cpu1ram, off as usize),
            OutRunTarget::RoadRam(off) => self.0.road.read_ram((off >> 1) as usize),
            OutRunTarget::RoadCtrl => {
                self.0.road.swap_buffer();
                0xFFFF
            }
            OutRunTarget::MapperReg(reg) => 0xFF00 | u16::from(self.0.mapper.read_reg(reg)),
        }
    }

    fn fetch_byte(&mut self, addr: u32, at: u64) -> u8 {
        if let OutRunTarget::MainRom(off) = self.0.decode_main_addr(addr) {
            if let Some(fd) = &self.0.main_fd1094 {
                let a = addr & 0x00FF_FFFE;
                let raw = read_be_u16(&self.0.main_rom_op, (off & !1) as usize);
                let dec = fd.decrypt_fetch(a, raw);
                return if (addr & 1) == 0 { (dec >> 8) as u8 } else { dec as u8 };
            }
            return read_be_u8(&self.0.main_rom_op, off as usize);
        }
        self.read_byte(addr, at)
    }

    fn fetch_word(&mut self, addr: u32, at: u64) -> u16 {
        let a = addr & 0x00FF_FFFE;
        if let OutRunTarget::MainRom(off) = self.0.decode_main_addr(a) {
            let raw = read_be_u16(&self.0.main_rom_op, off as usize);
            if let Some(fd) = &mut self.0.main_fd1094 {
                let dec = fd.decrypt_fetch_cached(a, raw);
                fd.observe_fetch(a, dec);
                return dec;
            }
            return raw;
        }
        self.read_word(a, at)
    }

    fn write_byte(&mut self, addr: u32, val: u8, at: u64) {
        let mask = if (addr & 1) == 0 { 0xFF00 } else { 0x00FF };
        let wval = if (addr & 1) == 0 { u16::from(val) << 8 } else { u16::from(val) };
        match self.0.decode_main_addr(addr) {
            OutRunTarget::MainRom(_) | OutRunTarget::SubRom(_) => {}
            OutRunTarget::WorkRam(off) => write_be_u8(&mut self.0.workram, off as usize, val),
            OutRunTarget::TileRam(off) => {
                self.0.tilemap.write_tileram((off >> 1) as usize, wval, mask)
            }
            OutRunTarget::TextRam(off) => {
                self.0.tilemap.write_textram((off >> 1) as usize, wval, mask)
            }
            OutRunTarget::PaletteRam(off) => {
                self.0.palette.write_word((off >> 1) as usize, wval, mask)
            }
            OutRunTarget::SpriteRam(off) => {
                write_u16_slice_byte(&mut self.0.spriteram, off as usize, val)
            }
            OutRunTarget::MiscIo(off) => self.0.misc_io_write(off, wval, mask, at),
            OutRunTarget::Cpu1Ram(off) => write_be_u8(&mut self.0.cpu1ram, off as usize, val),
            OutRunTarget::RoadRam(off) => self.0.road.write_ram((off >> 1) as usize, wval, mask),
            OutRunTarget::RoadCtrl => {
                if (addr & 1) == 1 {
                    self.0.road.write_control(val);
                }
            }
            OutRunTarget::MapperReg(reg) => {
                if (addr & 1) == 1 {
                    let prev_pending = self.0.mapper.to_sound_pending;
                    let _ = self.0.mapper.write_reg(reg, val);
                    if !prev_pending && self.0.mapper.to_sound_pending {
                        self.0.z80_nmi_edge = true;
                    }
                }
            }
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, at: u64) {
        let a = addr & 0x00FF_FFFE;
        match self.0.decode_main_addr(a) {
            OutRunTarget::MainRom(_) | OutRunTarget::SubRom(_) => {}
            OutRunTarget::WorkRam(off) => write_be_u16(&mut self.0.workram, off as usize, val),
            OutRunTarget::TileRam(off) => {
                self.0.tilemap.write_tileram((off >> 1) as usize, val, 0xFFFF)
            }
            OutRunTarget::TextRam(off) => {
                self.0.tilemap.write_textram((off >> 1) as usize, val, 0xFFFF)
            }
            OutRunTarget::PaletteRam(off) => {
                self.0.palette.write_word((off >> 1) as usize, val, 0xFFFF)
            }
            OutRunTarget::SpriteRam(off) => {
                let idx = ((off >> 1) as usize) % self.0.spriteram.len();
                self.0.spriteram[idx] = val;
            }
            OutRunTarget::MiscIo(off) => self.0.misc_io_write(off, val, 0xFFFF, at),
            OutRunTarget::Cpu1Ram(off) => write_be_u16(&mut self.0.cpu1ram, off as usize, val),
            OutRunTarget::RoadRam(off) => self.0.road.write_ram((off >> 1) as usize, val, 0xFFFF),
            OutRunTarget::RoadCtrl => self.0.road.write_control(val as u8),
            OutRunTarget::MapperReg(reg) => {
                let prev_pending = self.0.mapper.to_sound_pending;
                let _ = self.0.mapper.write_reg(reg, val as u8);
                if !prev_pending && self.0.mapper.to_sound_pending {
                    self.0.z80_nmi_edge = true;
                }
            }
        }
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        (if self.0.vblank_irq_state { 4 } else { 0 }) | (if self.0.irq2_state { 2 } else { 0 })
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.vblank_irq_state || self.0.irq2_state { at } else { u64::MAX }
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level == 2 {
            self.0.irq2_state = false;
        } else if level == 4 {
            self.0.vblank_irq_state = false;
        }
        if let Some(fd) = &mut self.0.main_fd1094 {
            fd.on_irq();
        }
        None
    }

    fn reset_peripherals(&mut self, _at: u64) {
        self.0.sub_reset_pending = true;
    }
}

struct OutRunSubBus<'a>(&'a mut OutRunState);

impl M68kBus for OutRunSubBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let a = addr & 0x0F_FFFF;
        match a {
            0x00_0000..=0x05_FFFF => read_be_u8(&self.0.sub_rom, a as usize),
            0x06_0000..=0x07_FFFF => self.0.cpu1ram[(a & 0x7FFF) as usize],
            0x08_0000..=0x08_FFFF => {
                read_u16_slice_byte(&self.0.road.roadram, (a & 0xFFF) as usize)
            }
            0x09_0000..=0x09_FFFF => {
                self.0.road.swap_buffer();
                0xFF
            }
            _ => 0xFF,
        }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        let a = addr & 0x0F_FFFE;
        match a {
            0x00_0000..=0x05_FFFF => read_be_u16(&self.0.sub_rom, a as usize),
            0x06_0000..=0x07_FFFF => read_be_u16(&self.0.cpu1ram, (a & 0x7FFF) as usize),
            0x08_0000..=0x08_FFFF => self.0.road.read_ram(((a & 0xFFF) >> 1) as usize),
            0x09_0000..=0x09_FFFF => {
                self.0.road.swap_buffer();
                0xFFFF
            }
            _ => 0xFFFF,
        }
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let a = addr & 0x0F_FFFF;
        match a {
            0x06_0000..=0x07_FFFF => self.0.cpu1ram[(a & 0x7FFF) as usize] = val,
            0x08_0000..=0x08_FFFF => {
                let mask = if (a & 1) == 0 { 0xFF00 } else { 0x00FF };
                let wval = if (a & 1) == 0 { u16::from(val) << 8 } else { u16::from(val) };
                self.0.road.write_ram(((a & 0xFFF) >> 1) as usize, wval, mask);
            }
            0x09_0000..=0x09_FFFF if (a & 1) == 1 => self.0.road.write_control(val),
            _ => {}
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        let a = addr & 0x0F_FFFE;
        match a {
            0x06_0000..=0x07_FFFF => write_be_u16(&mut self.0.cpu1ram, (a & 0x7FFF) as usize, val),
            0x08_0000..=0x08_FFFF => {
                self.0.road.write_ram(((a & 0xFFF) >> 1) as usize, val, 0xFFFF)
            }
            0x09_0000..=0x09_FFFF => self.0.road.write_control(val as u8),
            _ => {}
        }
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if self.0.sub_irq4 { 4 } else { 0 }
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.sub_irq4 { at } else { u64::MAX }
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level == 4 {
            self.0.sub_irq4 = false;
        }
        None
    }
}

struct OutRunZ80Bus<'a>(&'a mut OutRunState);

impl Z80Bus for OutRunZ80Bus<'_> {
    fn read(&mut self, addr: u16, at: u64) -> u8 {
        match addr {
            0x0000..=0xEFFF => read_be_u8(&self.0.sound_rom, usize::from(addr)),
            0xF000..=0xF7FF => {
                self.0.catch_up_sound(at);
                self.0.pcm.read_ram((addr & 0xFF) as u8)
            }
            0xF800..=0xFFFF => self.0.sound_ram[usize::from(addr & 0x7FF)],
        }
    }

    fn write(&mut self, addr: u16, val: u8, at: u64) {
        match addr {
            0xF000..=0xF7FF => {
                self.0.catch_up_sound(at);
                self.0.pcm.write_ram((addr & 0xFF) as u8, val);
            }
            0xF800..=0xFFFF => self.0.sound_ram[usize::from(addr & 0x7FF)] = val,
            _ => {}
        }
    }

    fn input(&mut self, port: u16, at: u64) -> u8 {
        let p = (port & 0xFF) as u8;
        if p <= 0x3F {
            self.0.catch_up_sound(at);
            self.0.ym2151.read_port(p & 1)
        } else if (0x40..=0x7F).contains(&p) {
            self.0.mapper.sound_read()
        } else {
            0xFF
        }
    }

    fn output(&mut self, port: u16, val: u8, at: u64) -> u32 {
        let p = (port & 0xFF) as u8;
        if p <= 0x3F {
            self.0.catch_up_sound(at);
            self.0.ym2151.write_port(p & 1, val);
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        // OutRun does not wire YM2151 IRQ to Z80 /INT.
        false
    }

    fn next_interrupt(&mut self, _at: u64) -> u64 {
        u64::MAX
    }

    fn nmi(&mut self, _at: u64) -> bool {
        if self.0.z80_nmi_edge {
            self.0.z80_nmi_edge = false;
            true
        } else {
            false
        }
    }

    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.0.z80_nmi_edge { at } else { u64::MAX }
    }
}

struct SegaOutRunBoard {
    desc: &'static RomSetDesc,
    maincpu: M68kCpu,
    subcpu: M68kCpu,
    soundcpu: Z80Cpu,
    state: OutRunState,
    mixer: AudioMixer,
    pen_buf: Vec<u16>,
    pri_buf: Vec<u8>,
    spr_buf: Vec<u16>,
    rgba: Vec<u8>,
}

impl SegaOutRunBoard {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let desc = rom_set.desc;
        let meta = find_game_meta(desc.shortname).copied().unwrap_or(SegaGameMeta {
            shortname: desc.shortname,
            machine: "outrun",
            input: "outrun",
            init: "init_outrun",
            source_driver: "segaorun",
        });
        let roms = unpack_set_roms(rom_set, find_rom_layout(desc.shortname));
        Self::from_parts(desc, meta, roms, config)
    }

    fn from_parts(
        desc: &'static RomSetDesc,
        meta: SegaGameMeta,
        roms: BTreeMap<String, Vec<u8>>,
        config: &DriverConfig,
    ) -> Result<Self, String> {
        let shangon_video = meta.init == "init_shangon";
        let is_bootleg = meta.init == "init_outrunb";
        let input_kind = match meta.input {
            "outrundx" | "outrundxeh" => OutRunInputKind::OutRunDx,
            "toutrun" => OutRunInputKind::TurboOutRun,
            "toutrunc" => OutRunInputKind::TurboOutRunC,
            "toutrunct" => OutRunInputKind::TurboOutRunCt,
            "toutrunm" => OutRunInputKind::TurboOutRunM,
            "shangon" => OutRunInputKind::SuperHangOn,
            _ => OutRunInputKind::OutRun,
        };

        let mut raw_main = take_region(&roms, "", "maincpu");
        let mut sub_rom = take_region(&roms, "", "subcpu");
        let mut road_rom = take_region(&roms, "", "segaic16road");
        let mut sound_rom = take_region(&roms, "", "soundcpu");

        if is_bootleg {
            for chunk in raw_main.as_chunks_mut::<2>().0 {
                let w = u16::from_be_bytes(*chunk);
                let sw = bitswap16(w, 15, 14, 11, 12, 13, 10, 9, 8, 6, 7, 5, 4, 3, 2, 1, 0);
                *chunk = sw.to_be_bytes();
            }
            for chunk in sub_rom.as_chunks_mut::<2>().0 {
                let w = u16::from_be_bytes(*chunk);
                let sw = bitswap16(w, 14, 15, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 2, 3, 1, 0);
                *chunk = sw.to_be_bytes();
            }
            let half = road_rom.len() / 2;
            for i in 0..half {
                road_rom[i] = bitswap8(road_rom[i], 6, 7, 5, 4, 3, 2, 1, 0);
                road_rom[i + half] = bitswap8(road_rom[i + half], 7, 5, 6, 4, 3, 2, 1, 0);
            }
            for b in &mut sound_rom {
                *b = bitswap8(*b, 7, 5, 6, 4, 3, 2, 1, 0);
            }
        }

        let key = take_region(&roms, "", "maincpu:key");
        let mut main_fd1094 = None;
        let (main_rom_op, main_rom_data) = if !key.is_empty() && meta.machine == "outrun_fd1089a" {
            fd1089_decrypt_region(Fd1089Variant::A, 0, &raw_main, &key)
        } else if !key.is_empty() && meta.machine == "shangon_fd1089b" {
            fd1089_decrypt_region(Fd1089Variant::B, 0, &raw_main, &key)
        } else {
            if !key.is_empty() && meta.machine == "outrun_fd1094" {
                main_fd1094 = Some(Fd1094::new(&key));
            }
            (raw_main.clone(), raw_main)
        };

        let tiles_chunky = decode_tiles_3bpp(&take_region(&roms, "", "gfx1"));
        let sprite_rom = take_region(&roms, "", "sprites");
        let pcm_rom = take_region(&roms, "", "pcm");

        let (tm_type, r_c1, r_c2, r_c3, spr_xorigin) = if shangon_video {
            (TilemapType::Sys16BAlt, 0x7F6, 0x7C0, 0x7C0, 184)
        } else {
            (TilemapType::Sys16B, 0x400, 0x420, 0x780, 189)
        };

        let sprite_cfg =
            SpriteConfig { xorigin: spr_xorigin, yorigin: 0, ..SpriteConfig::default() };

        let state = OutRunState {
            shangon_video,
            is_bootleg,
            input_kind,
            main_rom_op,
            main_rom_data,
            sub_rom,
            sound_rom,
            tiles_chunky,
            sprite_rom,
            pcm_rom,
            main_fd1094,
            mapper: Mapper315_5195::new(),
            workram: vec![0; 0x8000],
            cpu1ram: vec![0; 0x8000],
            sound_ram: vec![0; 0x800],
            spriteram: vec![0; 0x800],
            sprite_buffer: vec![0; 0x800],
            tilemap: SegaTilemap::new(tm_type, 0x000, 0, 2),
            road: SegaRoad::new(RoadKind::OutRun, &road_rom, r_c1, r_c2, r_c3, 0),
            palette: SegaPalette::new(4096, PaletteMode::Standard),
            sprite_cfg,
            ppi: I8255::new(),
            adc: Adc0804::new(705),
            adc_select: 0,
            irq2_state: false,
            vblank_irq_state: false,
            sub_irq4: false,
            sub_reset_pending: false,
            sound_reset_held: false,
            sound_reset_edge: false,
            sound_mute: false,
            z80_nmi_edge: false,
            bankmotor_pos: 0x8000,
            bankmotor_delta: 0,
            gear_high: false,
            prev_gear_btn: false,
            ym2151: Ym2151::new(),
            pcm: SegaPcm::new(BankConfig::BANK_512),
            ym_cycle: 0,
            pcm_cycle: 0,
            render_audio_now: false,
            ym_buf: Vec::with_capacity(4096),
            pcm_buf: Vec::with_capacity(4096),
            input: FrameInput::default(),
            driver_cfg: *config,
        };

        let mut board = Self {
            desc,
            maincpu: M68kCpu::new(),
            subcpu: M68kCpu::new(),
            soundcpu: crate::z80::power_on(),
            state,
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            pen_buf: vec![0; PIXELS],
            pri_buf: vec![0; PIXELS],
            spr_buf: vec![0xFFFF; PIXELS],
            rgba: vec![0; PIXELS * 4],
        };
        board.reset();
        Ok(board)
    }

    fn render_video(&mut self) {
        if !self.state.shangon_video && !self.state.tilemap.display_enable {
            for px in self.rgba.as_chunks_mut::<4>().0 {
                *px = [0, 0, 0, 255];
            }
            return;
        }

        if self.state.shangon_video {
            render_sprites_s16b(
                &mut self.state.spriteram,
                &self.state.sprite_rom,
                &self.state.sprite_cfg,
                SCREEN_W,
                SCREEN_H,
                &mut self.spr_buf,
            );
        } else {
            render_sprites_outrun_xboard(
                &mut self.state.sprite_buffer,
                &self.state.sprite_rom,
                &self.state.sprite_cfg,
                false,
                SCREEN_W,
                SCREEN_H,
                &mut self.spr_buf,
            );
        }

        self.pen_buf.fill(0);
        self.pri_buf.fill(0);

        self.state.road.draw(SCREEN_W, SCREEN_H, false, &mut self.pen_buf);

        self.state.tilemap.draw_layer_dual_pri(
            &self.state.tiles_chunky,
            SCREEN_W,
            SCREEN_H,
            TileLayer::Background,
            0x01,
            0x02,
            &mut self.pen_buf,
            &mut self.pri_buf,
        );
        self.state.tilemap.draw_layer_dual_pri(
            &self.state.tiles_chunky,
            SCREEN_W,
            SCREEN_H,
            TileLayer::Foreground,
            0x02,
            0x04,
            &mut self.pen_buf,
            &mut self.pri_buf,
        );

        self.state.road.draw(SCREEN_W, SCREEN_H, true, &mut self.pen_buf);

        let text_lo_pri = if self.state.shangon_video { 0x08 } else { 0x04 };
        self.state.tilemap.draw_layer_dual_pri(
            &self.state.tiles_chunky,
            SCREEN_W,
            SCREEN_H,
            TileLayer::Text,
            text_lo_pri,
            0x08,
            &mut self.pen_buf,
            &mut self.pri_buf,
        );

        let norm_pal: &[[u8; 4]; 4096] = self.state.palette.normal.as_slice().try_into().unwrap();
        let eff_pal: &[[u8; 4]; 4096] = self.state.palette.effect.as_slice().try_into().unwrap();
        let dst_pixels = self.rgba.as_chunks_mut::<4>().0;
        if self.state.shangon_video {
            for (dst, (&pen, (&pri, &pix))) in dst_pixels
                .iter_mut()
                .zip(self.pen_buf.iter().zip(self.pri_buf.iter().zip(self.spr_buf.iter())))
            {
                if pix != 0xFFFF {
                    let priority = (pix >> 10) & 3;
                    if (1u8 << priority) > pri {
                        if (pix & 0x03F0) == 0x03F0 {
                            *dst = eff_pal[usize::from(pen) & 0xFFF];
                        } else {
                            *dst = norm_pal[usize::from(0x400 | (pix & 0x3FF))];
                        }
                        continue;
                    }
                }
                *dst = norm_pal[usize::from(pen) & 0xFFF];
            }
        } else {
            for (dst, (&pen, (&pri, &pix))) in dst_pixels
                .iter_mut()
                .zip(self.pen_buf.iter().zip(self.pri_buf.iter().zip(self.spr_buf.iter())))
            {
                if pix != 0xFFFF {
                    let priority = (pix >> 12) & 3;
                    if (1u8 << priority) > pri {
                        if (pix & 0x400F) == 0x400A {
                            *dst = eff_pal[usize::from(pen) & 0xFFF];
                        } else {
                            *dst = norm_pal[usize::from(0x800 | (pix & 0x7FF))];
                        }
                        continue;
                    }
                }
                *dst = norm_pal[usize::from(pen) & 0xFFF];
            }
        }
    }
}

impl ArcadeDriver for SegaOutRunBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        format!(
            "Sega {} (2x68000 @ 10 MHz + Z80 @ 4 MHz, YM2151 + SegaPCM)",
            if self.state.shangon_video { "Super Hang-On" } else { "OutRun" }
        )
    }

    fn reset(&mut self) {
        self.state.reset();
        self.mixer.reset();
        {
            let mut mbus = OutRunMainBus(&mut self.state);
            self.maincpu.reset(&mut mbus);
        }
        if let Some(fd) = &self.state.main_fd1094 {
            let (ssp, pc) = fd.decrypt_reset_vectors(&self.state.main_rom_op);
            self.maincpu.ssp = ssp;
            self.maincpu.pc = pc;
        }
        {
            let mut sbus = OutRunSubBus(&mut self.state);
            self.subcpu.reset(&mut sbus);
        }
        let cycles = self.soundcpu.cycles();
        self.soundcpu = crate::z80::power_on();
        self.soundcpu.set_cycles(cycles);
        self.state.ym_cycle = self.soundcpu.cycles();
        self.state.pcm_cycle = self.soundcpu.cycles();
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.state.driver_cfg = *config;
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.input = *input;
        // Toggle OutRun gear shift on BTN3 / L1 (BTN5) / R1 (BTN6) rising edge.
        let gear_btn = input.pads[0].has(ArcadePad::BTN3)
            || input.pads[0].has(ArcadePad::BTN5)
            || input.pads[0].has(ArcadePad::BTN6);
        if gear_btn && !self.state.prev_gear_btn {
            self.state.gear_high = !self.state.gear_high;
        }
        self.state.prev_gear_btn = gear_btn;

        // Update deluxe bank motor position smoothly (~16.6 ms per frame).
        self.state.bankmotor_pos =
            (self.state.bankmotor_pos + 166 * self.state.bankmotor_delta).clamp(0x2000, 0xE000);

        self.state.render_audio_now = render_audio;
        self.state.ym_buf.clear();
        self.state.pcm_buf.clear();

        // 10 MHz main/sub, 4 MHz Z80; 104,800 pixels/frame @ 6.2937 MHz (~60.054 Hz)

        let (main_start, main_end) = crate::frame::bounds_rate(
            self.maincpu.cycles(),
            10_000_000 * u64::from(self.state.driver_cfg.cpu_speed_percent.clamp(25, 400)) / 100,
            6_293_700,
            104_800,
        );
        let main_len = main_end - (main_start + 1) as u64;
        let (sub_start, sub_end) =
            crate::frame::bounds_rate(self.subcpu.cycles(), 10_000_000, 6_293_700, 104_800);
        let sub_len = sub_end - (sub_start + 1) as u64;
        let (z80_start, z80_end) =
            crate::frame::bounds_rate(self.soundcpu.cycles(), 4_000_000, 6_293_700, 104_800);
        let z80_len = z80_end - (z80_start + 1) as u64;
        let has_fd = self.state.main_fd1094.is_some();

        // A frame starts at VBLANK, line 224 (`crate::frame`).
        for i in 0..SCANLINES_PER_FRAME {
            let line = (224 + i) % SCANLINES_PER_FRAME;
            match line {
                65 | 129 | 193 => {
                    self.state.irq2_state = true;
                    self.maincpu.invalidate_irq_cache();
                }
                66 | 130 | 194 => {
                    self.state.irq2_state = false;
                }
                223 => {
                    self.state.vblank_irq_state = true;
                    self.state.sub_irq4 = true;
                    self.maincpu.invalidate_irq_cache();
                    self.subcpu.invalidate_irq_cache();
                }
                224 => {
                    self.state.vblank_irq_state = false;
                    self.state.sub_irq4 = false;
                }
                _ => {}
            }

            let last = i + 1 == SCANLINES_PER_FRAME;
            let part = |n: u64| n * u64::from(i + 1) / u64::from(SCANLINES_PER_FRAME);
            let main_tgt =
                if last { main_end } else { crate::frame::at(main_start, part(main_len)) };
            let sub_tgt = if last { sub_end } else { crate::frame::at(sub_start, part(sub_len)) };
            let z80_tgt = if last { z80_end } else { crate::frame::at(z80_start, part(z80_len)) };

            {
                let mut mbus = OutRunMainBus(&mut self.state);
                run_m68k_to(
                    &mut self.maincpu,
                    &mut mbus,
                    main_tgt,
                    has_fd,
                    |b, pc| {
                        if let Some(fd) = &mut b.0.main_fd1094 {
                            fd.begin_instruction(pc);
                        }
                    },
                    |b| {
                        if let Some(fd) = &mut b.0.main_fd1094 {
                            fd.end_instruction();
                        }
                    },
                );
            }

            if self.state.sub_reset_pending {
                self.state.sub_reset_pending = false;
                let mut sbus = OutRunSubBus(&mut self.state);
                self.subcpu.reset(&mut sbus);
            }
            {
                let mut sbus = OutRunSubBus(&mut self.state);
                self.subcpu.run(&mut sbus, sub_tgt);
            }

            if self.state.sound_reset_edge {
                self.state.sound_reset_edge = false;
                self.soundcpu.reset();
                self.state.z80_nmi_edge = false;
                self.state.ym_cycle = self.soundcpu.cycles();
                self.state.pcm_cycle = self.soundcpu.cycles();
            }
            if !self.state.sound_reset_held {
                let mut zbus = OutRunZ80Bus(&mut self.state);
                self.soundcpu.run(&mut zbus, z80_tgt);
                self.state.catch_up_sound(self.soundcpu.cycles());
            } else {
                self.state.catch_up_sound(z80_tgt);
            }
        }

        self.state.tilemap.latch_16b_values();
        if render_video {
            self.render_video();
        }
        if render_audio {
            self.mixer.begin_frame(AUDIO_FRAMES_PER_VIDEO_FRAME);
            self.mixer.mix_resampled_stereo(&self.state.ym_buf, 110);
            self.mixer.mix_resampled_stereo(&self.state.pcm_buf, 200);
            self.mixer.finish_frame(false);
        }
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SCREEN_W as u32, height: SCREEN_H as u32, rgba: &self.rgba }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.state.workram)
    }

    fn load_nvram(&mut self, data: &[u8]) {
        let n = data.len().min(self.state.workram.len());
        self.state.workram[..n].copy_from_slice(&data[..n]);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.state.workram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SORN", 1, |io, _| {
            self.maincpu.state(io);
            self.subcpu.state(io);
            self.soundcpu.state(io);
            if let Some(fd) = &mut self.state.main_fd1094 {
                fd.state(io);
            }
            self.state.mapper.state(io);
            self.state.workram.state(io);
            self.state.cpu1ram.state(io);
            self.state.sound_ram.state(io);
            self.state.spriteram.state(io);
            self.state.sprite_buffer.state(io);
            self.state.tilemap.state(io);
            self.state.road.state(io);
            self.state.palette.state(io);
            self.state.sprite_cfg.state(io);
            self.state.ppi.state(io);
            self.state.adc.state(io);
            self.state.adc_select.state(io);
            self.state.irq2_state.state(io);
            self.state.vblank_irq_state.state(io);
            self.state.sub_irq4.state(io);
            self.state.sub_reset_pending.state(io);
            self.state.sound_reset_held.state(io);
            self.state.sound_reset_edge.state(io);
            self.state.sound_mute.state(io);
            self.state.z80_nmi_edge.state(io);
            self.state.bankmotor_pos.state(io);
            self.state.bankmotor_delta.state(io);
            self.state.gear_high.state(io);
            self.state.prev_gear_btn.state(io);
            self.state.ym2151.state(io);
            self.state.pcm.state(io);
            self.state.ym_cycle.state(io);
            self.state.pcm_cycle.state(io);
            self.mixer.state(io);
        });
    }
}

/// Creates a Sega OutRun / Super Hang-On / Turbo OutRun driver.
pub fn create_outrun(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(SegaOutRunBoard::new(rom_set, config)?))
}

// ===========================================================================
// 3. Sega X-Board (`sega_xboard`)
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum XBoardInputKind {
    AfterBurner,
    AfterBurner2,
    ThunderBlade,
    LastSurvivor,
    LineOfFire,
    RacingHero,
    Smgp,
    AbCop,
    GpRider,
    Rascot,
}

struct XBoardState {
    input_kind: XBoardInputKind,
    road_priority: u8,
    gprider_hack: bool,
    has_smgp_excs: bool,
    has_gprider_share: bool,
    has_sound: bool,
    adc_reverse: [bool; 8],

    // ROMs
    main_rom: Vec<u8>,
    sub_rom: Vec<u8>,
    sound_rom: Vec<u8>,
    tiles_chunky: Vec<u8>,
    sprite_rom: Vec<u8>,
    pcm_rom: Vec<u8>,

    // Optional FD1094 on maincpu
    main_fd1094: Option<Fd1094>,

    // RAM
    backup_ram: Vec<u8>, // 32 KiB: [0..0x4000] = backup1, [0x4000..0x8000] = backup2
    subram0: Vec<u8>,    // 16 KiB
    subram1: Vec<u8>,    // 16 KiB
    sound_ram: Vec<u8>,  // 2 KiB
    spriteram: Vec<u16>,
    sprite_buffer: Vec<u16>,
    gprider_shareram: Vec<u16>,
    gprider_rampage: u16,

    // Video hardware
    tilemap: SegaTilemap,
    road: SegaRoad,
    palette: SegaPalette,
    sprite_cfg: SpriteConfig,

    // Custom math / compare / I/O ASICs
    mul_main: Math315_5248,
    mul_sub: Math315_5248,
    div_main: Div315_5249,
    div_sub: Div315_5249,
    cmp_main: Compare315_5250,
    cmp_sub: Compare315_5250,
    io0: Cxd1095,
    io1: Cxd1095,
    adc: Adc0804,

    // Internal control/IRQ state
    pc_0: u8,
    lastsurv_mux: u8,
    vblank_irq_state: bool,
    sub_irq4: bool,
    sub_reset_pending: bool,
    sound_reset_held: bool,
    sound_reset_edge: bool,
    sound_mute: bool,
    z80_nmi_edge: bool,

    // Sound chips
    ym2151: Ym2151,
    pcm: SegaPcm,
    ym_cycle: u64,
    pcm_cycle: u64,
    render_audio_now: bool,
    ym_buf: Vec<i16>,
    pcm_buf: Vec<i16>,

    // Input & config
    input: FrameInput,
    driver_cfg: DriverConfig,
}

impl XBoardState {
    fn reset(&mut self) {
        if let Some(fd) = &mut self.main_fd1094 {
            fd.reset();
        }
        self.subram0.fill(0);
        self.subram1.fill(0);
        self.sound_ram.fill(0);
        self.spriteram.fill(0);
        self.sprite_buffer.fill(0);
        self.gprider_shareram.fill(0);
        self.gprider_rampage = 0;
        self.tilemap.reset();
        self.road.reset();
        self.palette.reset();
        self.mul_main.reset();
        self.mul_sub.reset();
        self.div_main.reset();
        self.div_sub.reset();
        self.cmp_main.reset();
        self.cmp_sub.reset();
        self.io0.reset();
        self.io1.reset();
        self.adc.reset();
        self.pc_0 = 0;
        self.lastsurv_mux = 0;
        self.vblank_irq_state = false;
        self.sub_irq4 = false;
        self.sub_reset_pending = false;
        self.sound_reset_held = false;
        self.sound_reset_edge = false;
        self.sound_mute = false;
        self.z80_nmi_edge = false;
        self.ym2151.reset();
        self.pcm.reset();
        self.ym_cycle = 0;
        self.pcm_cycle = 0;
        self.ym_buf.clear();
        self.pcm_buf.clear();
    }

    fn read_analog(&self) -> u8 {
        let which = usize::from((self.pc_0 >> 2) & 7);
        let p = self.input.pads[0];
        let p2 = self.input.pads[1];
        let ax = self.input.axes[0];
        let ax2 = self.input.axes[1];
        let trig = self.input.triggers[0];

        let mut val = match self.input_kind {
            XBoardInputKind::AfterBurner | XBoardInputKind::AfterBurner2 => match which {
                0 => analog_centered(
                    ax[0],
                    p.has(ArcadePad::LEFT),
                    p.has(ArcadePad::RIGHT),
                    0x20,
                    0xE0,
                    false,
                ),
                1 => analog_centered(
                    ax[1],
                    p.has(ArcadePad::DOWN),
                    p.has(ArcadePad::UP),
                    0x40,
                    0xC0,
                    false,
                ),
                2 => analog_throttle(
                    trig[0],
                    trig[1],
                    ax[3],
                    p.has(ArcadePad::BTN4),
                    p.has(ArcadePad::BTN3),
                    0x00,
                    0xFF,
                ),
                3 | 4 => 0x80,
                _ => 0x10,
            },
            XBoardInputKind::ThunderBlade => match which {
                0 => analog_centered(
                    ax[0],
                    p.has(ArcadePad::LEFT),
                    p.has(ArcadePad::RIGHT),
                    0x01,
                    0xFF,
                    true,
                ),
                1 => analog_throttle(
                    trig[0],
                    trig[1],
                    ax[3],
                    p.has(ArcadePad::BTN4),
                    p.has(ArcadePad::BTN3),
                    0x00,
                    0xFF,
                ),
                2 => analog_centered(
                    ax[1],
                    p.has(ArcadePad::DOWN),
                    p.has(ArcadePad::UP),
                    0x01,
                    0xFF,
                    true,
                ),
                _ => 0x10,
            },
            XBoardInputKind::LineOfFire => match which {
                0 => analog_lightgun(
                    self.input.pointer.on_screen,
                    self.input.pointer.x,
                    ax[0],
                    ax[2],
                    p.has(ArcadePad::LEFT),
                    p.has(ArcadePad::RIGHT),
                    false,
                ),
                1 => analog_lightgun(
                    self.input.pointer.on_screen,
                    self.input.pointer.y,
                    ax[1],
                    ax[3],
                    p.has(ArcadePad::DOWN),
                    p.has(ArcadePad::UP),
                    true,
                ),
                2 => analog_centered(
                    ax2[0],
                    p2.has(ArcadePad::LEFT),
                    p2.has(ArcadePad::RIGHT),
                    0x08,
                    0xF8,
                    false,
                ),
                3 => analog_centered(
                    ax2[1],
                    p2.has(ArcadePad::DOWN),
                    p2.has(ArcadePad::UP),
                    0x08,
                    0xF8,
                    true,
                ),
                _ => 0x80,
            },
            XBoardInputKind::RacingHero => match which {
                0 => analog_centered(
                    ax[0],
                    p.has(ArcadePad::LEFT),
                    p.has(ArcadePad::RIGHT),
                    0x20,
                    0xE0,
                    true,
                ),
                1 => analog_pedal(
                    trig[1],
                    ax[3],
                    p.has(ArcadePad::BTN1) || p.has(ArcadePad::UP),
                    0x00,
                    0xFF,
                ),
                2 => analog_pedal(
                    trig[0],
                    ax[3].saturating_neg(),
                    p.has(ArcadePad::BTN2) || p.has(ArcadePad::DOWN),
                    0x00,
                    0xFF,
                ),
                _ => 0x10,
            },
            XBoardInputKind::Smgp => match which {
                0 => analog_centered(
                    ax[0],
                    p.has(ArcadePad::LEFT),
                    p.has(ArcadePad::RIGHT),
                    0x38,
                    0xC8,
                    false,
                ),
                1 => analog_pedal(
                    trig[1],
                    ax[3],
                    p.has(ArcadePad::BTN1) || p.has(ArcadePad::UP),
                    0x38,
                    0xB8,
                ),
                2 => analog_pedal(
                    trig[0],
                    ax[3].saturating_neg(),
                    p.has(ArcadePad::BTN2) || p.has(ArcadePad::DOWN),
                    0x28,
                    0xA8,
                ),
                _ => 0x10,
            },
            XBoardInputKind::AbCop => match which {
                0 => analog_centered(
                    ax[0],
                    p.has(ArcadePad::LEFT),
                    p.has(ArcadePad::RIGHT),
                    0x20,
                    0xE0,
                    true,
                ),
                1 => analog_pedal(
                    trig[1],
                    ax[3],
                    p.has(ArcadePad::BTN2) || p.has(ArcadePad::UP),
                    0x00,
                    0xFF,
                ),
                _ => 0x10,
            },
            XBoardInputKind::GpRider => match which {
                0 => analog_centered(
                    ax[0],
                    p.has(ArcadePad::LEFT),
                    p.has(ArcadePad::RIGHT),
                    0x01,
                    0xFF,
                    false,
                ),
                1 => analog_pedal(
                    trig[1],
                    ax[3],
                    p.has(ArcadePad::BTN1) || p.has(ArcadePad::UP),
                    0xEF,
                    0x10,
                ),
                2 => analog_pedal(
                    trig[0],
                    ax[3].saturating_neg(),
                    p.has(ArcadePad::BTN2) || p.has(ArcadePad::DOWN),
                    0xEF,
                    0x10,
                ),
                _ => 0x10,
            },
            XBoardInputKind::LastSurvivor | XBoardInputKind::Rascot => 0x80,
        };

        if self.adc_reverse[which] {
            val = 255u8.wrapping_sub(val);
        }
        val
    }

    fn read_io0_port(&mut self, port: usize, at: u64) -> u8 {
        match port {
            0 => {
                let intr = self.adc.intr_r(at);
                let base = 0xBF | (intr << 6); // bit 7=1, bit 6=ADC intr, bits 5..0=1
                match self.input_kind {
                    XBoardInputKind::AfterBurner | XBoardInputKind::AfterBurner2 => {
                        (base & 0xC0) | 0x3F
                    }
                    XBoardInputKind::Smgp => base & 0xC0,
                    _ => base,
                }
            }
            _ => 0xFF,
        }
    }

    fn write_io0_port(&mut self, port: usize, data: u8) {
        match port {
            2 => {
                self.pc_0 = data;
                self.tilemap.display_enable = (data & 0x20) != 0;
                let new_z80_reset = (data & 0x01) == 0;
                if self.sound_reset_held && !new_z80_reset {
                    self.sound_reset_edge = true;
                }
                self.sound_reset_held = new_z80_reset;
            }
            3 => {
                self.sound_mute = (data & 0x80) == 0;
                if self.input_kind == XBoardInputKind::LastSurvivor {
                    self.lastsurv_mux = (data >> 5) & 3;
                }
            }
            _ => {}
        }
    }

    fn read_io1_port(&self, port: usize) -> u8 {
        let p = self.input.pads[0];
        let p2 = self.input.pads[1];
        match port {
            0 => {
                let mut v = 0xFFu8;
                if p.has(ArcadePad::TEST) || self.input.service_active {
                    v &= !0x02;
                }
                if p.has(ArcadePad::SERVICE) {
                    v &= !0x04;
                }
                if p.has(ArcadePad::COIN) {
                    v &= !0x40;
                }
                if p2.has(ArcadePad::COIN) {
                    v &= !0x80;
                }
                match self.input_kind {
                    XBoardInputKind::LineOfFire => {
                        if p.has(ArcadePad::START) {
                            v &= !0x08;
                        }
                    }
                    XBoardInputKind::LastSurvivor => {
                        if p2.has(ArcadePad::SERVICE) {
                            v &= !0x08;
                        }
                    }
                    XBoardInputKind::AbCop => {
                        if p.has(ArcadePad::START) {
                            v &= !0x08;
                        }
                        if p.has(ArcadePad::BTN1) {
                            v &= !0x20;
                        }
                    }
                    XBoardInputKind::GpRider => {
                        if p.has(ArcadePad::START) {
                            v &= !0x08;
                        }
                        if p.has(ArcadePad::BTN4) || p.has(ArcadePad::BTN6) {
                            v &= !0x10;
                        }
                        if p.has(ArcadePad::BTN3) || p.has(ArcadePad::BTN5) {
                            v &= !0x20;
                        }
                    }
                    XBoardInputKind::Smgp => {
                        if p.has(ArcadePad::START) {
                            v &= !0x08;
                        }
                        if p.has(ArcadePad::BTN4) || p.has(ArcadePad::BTN6) {
                            v &= !0x10;
                        }
                        if p.has(ArcadePad::BTN3) || p.has(ArcadePad::BTN5) {
                            v &= !0x20;
                        }
                    }
                    _ => {
                        if p.has(ArcadePad::START) {
                            v &= !0x08;
                        }
                        if p.has(ArcadePad::BTN1) {
                            v &= !0x10;
                        }
                        if p.has(ArcadePad::BTN2) {
                            v &= !0x20;
                        }
                    }
                }
                v
            }
            1 => match self.input_kind {
                XBoardInputKind::LineOfFire => {
                    let trig = self.input.triggers[0];
                    let trig2 = self.input.triggers[1];
                    let mut v = 0xFFu8;
                    if p2.has(ArcadePad::BTN2) || trig2[0] > 32 {
                        v &= !0x10;
                    }
                    if p2.has(ArcadePad::BTN1) || trig2[1] > 32 {
                        v &= !0x20;
                    }
                    if p.has(ArcadePad::BTN2) || self.input.pointer.right || trig[0] > 32 {
                        v &= !0x40;
                    }
                    if p.has(ArcadePad::BTN1) || self.input.pointer.left || trig[1] > 32 {
                        v &= !0x80;
                    }
                    v
                }
                XBoardInputKind::LastSurvivor => match self.lastsurv_mux & 3 {
                    0 => {
                        let mut v = 0xBFu8; // facing up
                        if p2.has(ArcadePad::LEFT) {
                            v &= !0x01;
                        }
                        if p2.has(ArcadePad::RIGHT) {
                            v &= !0x02;
                        }
                        if p2.has(ArcadePad::UP) {
                            v &= !0x04;
                        }
                        if p2.has(ArcadePad::DOWN) {
                            v &= !0x08;
                        }
                        v
                    }
                    1 => {
                        let mut v = 0xBFu8;
                        if p.has(ArcadePad::LEFT) {
                            v &= !0x01;
                        }
                        if p.has(ArcadePad::RIGHT) {
                            v &= !0x02;
                        }
                        if p.has(ArcadePad::UP) {
                            v &= !0x04;
                        }
                        if p.has(ArcadePad::DOWN) {
                            v &= !0x08;
                        }
                        v
                    }
                    2 => {
                        let mut v = 0xFFu8;
                        if p2.has(ArcadePad::BTN1) {
                            v &= !0x01;
                        }
                        if p.has(ArcadePad::BTN1) {
                            v &= !0x10;
                        }
                        v
                    }
                    _ => 0xFF,
                },
                _ => 0xFF,
            },
            2 => {
                let dip_override = self.input.dip_a | self.driver_cfg.dip_a;
                if dip_override != 0 {
                    !dip_override
                } else if self.driver_cfg.free_play {
                    0x00
                } else {
                    0xFF
                }
            }
            3 => {
                let default_dsw = match self.input_kind {
                    XBoardInputKind::AfterBurner => 0xC9,
                    XBoardInputKind::AfterBurner2 => 0xDD,
                    XBoardInputKind::ThunderBlade => 0xFD,
                    XBoardInputKind::LastSurvivor => 0xBF,
                    XBoardInputKind::LineOfFire => 0x9C,
                    XBoardInputKind::RacingHero | XBoardInputKind::AbCop => 0xF9,
                    XBoardInputKind::Smgp => 0x7F,
                    XBoardInputKind::GpRider => 0xFE,
                    XBoardInputKind::Rascot => 0xFF,
                };
                let dip_override = self.input.dip_b | self.driver_cfg.dip_b;
                default_dsw ^ dip_override
            }
            _ => 0xFF,
        }
    }

    fn main_ipl(&self) -> u8 {
        let mut irq = (if self.cmp_main.irq_pending { 2 } else { 0 })
            | (if self.vblank_irq_state { 4 } else { 0 });
        if self.gprider_hack && irq > 4 {
            irq = 4;
        }
        irq
    }

    fn catch_up_sound(&mut self, z80_at: u64) {
        if !self.has_sound {
            return;
        }
        if self.render_audio_now {
            while self.ym_cycle + 64 <= z80_at {
                self.ym_cycle += 64;
                let (l, r) = self.ym2151.step_sample();
                if self.sound_mute {
                    self.ym_buf.push(0);
                    self.ym_buf.push(0);
                } else {
                    self.ym_buf.push(l);
                    self.ym_buf.push(r);
                }
            }
        } else if z80_at >= self.ym_cycle + 64 {
            let n = (z80_at - self.ym_cycle) / 64;
            self.ym_cycle += n * 64;
            self.ym2151.step_timers_only(n as u32);
        }
        while self.pcm_cycle + 128 <= z80_at {
            self.pcm_cycle += 128;
            let (l, r) = self.pcm.step_sample(&self.pcm_rom);
            if self.render_audio_now {
                if self.sound_mute {
                    self.pcm_buf.push(0);
                    self.pcm_buf.push(0);
                } else {
                    self.pcm_buf.push(l);
                    self.pcm_buf.push(r);
                }
            }
        }
    }
}

struct XBoardMainBus<'a>(&'a mut XBoardState);

impl M68kBus for XBoardMainBus<'_> {
    fn read_byte(&mut self, addr: u32, at: u64) -> u8 {
        let a = addr & 0x3F_FFFF;
        match a {
            0x00_0000..=0x07_FFFF => read_be_u8(&self.0.main_rom, a as usize),
            0x08_0000..=0x09_FFFF => self.0.backup_ram[(a & 0x3FFF) as usize],
            0x0A_0000..=0x0B_FFFF => self.0.backup_ram[0x4000 + (a & 0x3FFF) as usize],
            0x0C_0000..=0x0C_FFFF => {
                read_u16_slice_byte(&self.0.tilemap.tileram, (a & 0xFFFF) as usize)
            }
            0x0D_0000..=0x0D_FFFF => {
                read_u16_slice_byte(&self.0.tilemap.textram, (a & 0x0FFF) as usize)
            }
            0x0E_0000..=0x0E_3FFF => {
                let w = self.0.mul_main.read((a >> 1) & 3);
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0x0E_4000..=0x0E_7FFF => {
                let w = self.0.div_main.read((a >> 1) & 7);
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0x0E_8000..=0x0E_BFFF => {
                let w = self.0.cmp_main.read((a >> 1) & 15);
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0x10_0000..=0x10_FFFF => read_u16_slice_byte(&self.0.spriteram, (a & 0x0FFF) as usize),
            0x12_0000..=0x12_FFFF => {
                read_u16_slice_byte(&self.0.palette.raw, (a & 0x3FFF) as usize)
            }
            0x13_0000..=0x13_FFFF if (a & 1) == 1 => self.0.adc.read(at),
            0x14_0000..=0x14_FFFF if (a & 1) == 1 => {
                let port = (a >> 1) & 7;
                let io = self.0.io0.clone();
                io.read(port, |p| self.0.read_io0_port(p, at))
            }
            0x15_0000..=0x15_FFFF if (a & 1) == 1 => {
                let port = (a >> 1) & 7;
                self.0.io1.read(port, |p| self.0.read_io1_port(p))
            }
            0x20_0000..=0x27_FFFF => read_be_u8(&self.0.sub_rom, (a - 0x20_0000) as usize),
            0x28_0000..=0x29_FFFF => self.0.subram0[(a & 0x3FFF) as usize],
            0x2A_0000..=0x2B_FFFF => self.0.subram1[(a & 0x3FFF) as usize],
            0x2E_0000..=0x2E_3FFF => {
                let w = self.0.mul_sub.read((a >> 1) & 3);
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0x2E_4000..=0x2E_7FFF => {
                let w = self.0.div_sub.read((a >> 1) & 7);
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0x2E_8000..=0x2E_BFFF => {
                let w = self.0.cmp_sub.read((a >> 1) & 15);
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0x2E_C000..=0x2E_DFFF => {
                read_u16_slice_byte(&self.0.road.roadram, (a & 0x0FFF) as usize)
            }
            0x2E_E000..=0x2E_FFFF => {
                self.0.road.swap_buffer();
                0xFF
            }
            0x2F_0000..=0x2F_003F if self.0.has_gprider_share => {
                let off = (a - 0x2F_0000) >> 1;
                let w = if off < 0x10 {
                    let idx = ((usize::from(self.0.gprider_rampage) << 4) + off as usize)
                        % self.0.gprider_shareram.len();
                    self.0.gprider_shareram[idx]
                } else {
                    0xFFFF
                };
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0x3F_8000..=0x3F_BFFF => self.0.backup_ram[(a - 0x3F_8000) as usize],
            0x3F_C000..=0x3F_FFFF => self.0.backup_ram[0x4000 + (a - 0x3F_C000) as usize],
            _ => 0xFF,
        }
    }

    fn read_word(&mut self, addr: u32, at: u64) -> u16 {
        let a = addr & 0x3F_FFFE;
        match a {
            0x00_0000..=0x07_FFFF => read_be_u16(&self.0.main_rom, a as usize),
            0x08_0000..=0x09_FFFF => read_be_u16(&self.0.backup_ram, (a & 0x3FFF) as usize),
            0x0A_0000..=0x0B_FFFF => {
                read_be_u16(&self.0.backup_ram, 0x4000 + (a & 0x3FFF) as usize)
            }
            0x0C_0000..=0x0C_FFFF => self.0.tilemap.read_tileram(((a & 0xFFFF) >> 1) as usize),
            0x0D_0000..=0x0D_FFFF => self.0.tilemap.read_textram(((a & 0x0FFF) >> 1) as usize),
            0x0E_0000..=0x0E_3FFF => self.0.mul_main.read((a >> 1) & 3),
            0x0E_4000..=0x0E_7FFF => self.0.div_main.read((a >> 1) & 7),
            0x0E_8000..=0x0E_BFFF => self.0.cmp_main.read((a >> 1) & 15),
            0x10_0000..=0x10_FFFF => {
                self.0.spriteram[(((a & 0x0FFF) >> 1) as usize) % self.0.spriteram.len()]
            }
            0x12_0000..=0x12_FFFF => self.0.palette.read_word(((a & 0x3FFF) >> 1) as usize),
            0x13_0000..=0x13_FFFF => 0xFF00 | u16::from(self.0.adc.read(at)),
            0x14_0000..=0x14_FFFF => {
                let port = (a >> 1) & 7;
                let io = self.0.io0.clone();
                0xFF00 | u16::from(io.read(port, |p| self.0.read_io0_port(p, at)))
            }
            0x15_0000..=0x15_FFFF => {
                let port = (a >> 1) & 7;
                0xFF00 | u16::from(self.0.io1.read(port, |p| self.0.read_io1_port(p)))
            }
            0x20_0000..=0x27_FFFF => read_be_u16(&self.0.sub_rom, (a - 0x20_0000) as usize),
            0x28_0000..=0x29_FFFF => read_be_u16(&self.0.subram0, (a & 0x3FFF) as usize),
            0x2A_0000..=0x2B_FFFF => read_be_u16(&self.0.subram1, (a & 0x3FFF) as usize),
            0x2E_0000..=0x2E_3FFF => self.0.mul_sub.read((a >> 1) & 3),
            0x2E_4000..=0x2E_7FFF => self.0.div_sub.read((a >> 1) & 7),
            0x2E_8000..=0x2E_BFFF => self.0.cmp_sub.read((a >> 1) & 15),
            0x2E_C000..=0x2E_DFFF => self.0.road.read_ram(((a & 0x0FFF) >> 1) as usize),
            0x2E_E000..=0x2E_FFFF => {
                self.0.road.swap_buffer();
                0xFFFF
            }
            0x2F_0000..=0x2F_003F if self.0.has_gprider_share => {
                let off = (a - 0x2F_0000) >> 1;
                if off < 0x10 {
                    let idx = ((usize::from(self.0.gprider_rampage) << 4) + off as usize)
                        % self.0.gprider_shareram.len();
                    self.0.gprider_shareram[idx]
                } else {
                    0xFFFF
                }
            }
            0x3F_8000..=0x3F_BFFF => read_be_u16(&self.0.backup_ram, (a - 0x3F_8000) as usize),
            0x3F_C000..=0x3F_FFFF => {
                read_be_u16(&self.0.backup_ram, 0x4000 + (a - 0x3F_C000) as usize)
            }
            _ => 0xFFFF,
        }
    }

    fn fetch_byte(&mut self, addr: u32, at: u64) -> u8 {
        let a = addr & 0x3F_FFFF;
        if a <= 0x07_FFFF {
            if let Some(fd) = &self.0.main_fd1094 {
                let aligned = a & 0x3F_FFFE;
                let raw = read_be_u16(&self.0.main_rom, aligned as usize);
                let dec = fd.decrypt_fetch(aligned, raw);
                return if (a & 1) == 0 { (dec >> 8) as u8 } else { dec as u8 };
            }
            return read_be_u8(&self.0.main_rom, a as usize);
        }
        self.read_byte(a, at)
    }

    fn fetch_word(&mut self, addr: u32, at: u64) -> u16 {
        let a = addr & 0x3F_FFFE;
        if a <= 0x07_FFFF {
            let raw = read_be_u16(&self.0.main_rom, a as usize);
            if let Some(fd) = &mut self.0.main_fd1094 {
                let dec = fd.decrypt_fetch_cached(a, raw);
                fd.observe_fetch(a, dec);
                return dec;
            }
            return raw;
        }
        self.read_word(a, at)
    }

    fn write_byte(&mut self, addr: u32, val: u8, at: u64) {
        let a = addr & 0x3F_FFFF;
        let mask = if (a & 1) == 0 { 0xFF00 } else { 0x00FF };
        let wval = if (a & 1) == 0 { u16::from(val) << 8 } else { u16::from(val) };
        match a {
            0x08_0000..=0x09_FFFF => self.0.backup_ram[(a & 0x3FFF) as usize] = val,
            0x0A_0000..=0x0B_FFFF => self.0.backup_ram[0x4000 + (a & 0x3FFF) as usize] = val,
            0x0C_0000..=0x0C_FFFF => {
                self.0.tilemap.write_tileram(((a & 0xFFFF) >> 1) as usize, wval, mask)
            }
            0x0D_0000..=0x0D_FFFF => {
                self.0.tilemap.write_textram(((a & 0x0FFF) >> 1) as usize, wval, mask)
            }
            0x0E_0000..=0x0E_3FFF => self.0.mul_main.write((a >> 1) & 3, wval, mask),
            0x0E_4000..=0x0E_7FFF => self.0.div_main.write((a >> 1) & 15, wval, mask),
            0x0E_8000..=0x0E_BFFF => {
                let prev = self.0.cmp_main.z80_irq_pending;
                self.0.cmp_main.write((a >> 1) & 15, wval, mask);
                if !prev && self.0.cmp_main.z80_irq_pending {
                    self.0.z80_nmi_edge = true;
                }
            }
            0x10_0000..=0x10_FFFF => {
                write_u16_slice_byte(&mut self.0.spriteram, (a & 0x0FFF) as usize, val)
            }
            0x11_0000..=0x11_FFFF => {
                std::mem::swap(&mut self.0.spriteram, &mut self.0.sprite_buffer);
                if !self.0.spriteram.is_empty() {
                    self.0.spriteram[0] = 0xFFFF;
                }
            }
            0x12_0000..=0x12_FFFF => {
                self.0.palette.write_word(((a & 0x3FFF) >> 1) as usize, wval, mask)
            }
            0x13_0000..=0x13_FFFF if (a & 1) == 1 => {
                let vin = self.0.read_analog();
                self.0.adc.write(at, vin);
            }
            0x14_0000..=0x14_FFFF if (a & 1) == 1 => {
                let mut out_event = None;
                self.0.io0.write((a >> 1) & 7, val, |p, v| out_event = Some((p, v)));
                if let Some((p, v)) = out_event {
                    self.0.write_io0_port(p, v);
                }
            }
            0x15_0000..=0x15_FFFF if (a & 1) == 1 => {
                self.0.io1.write((a >> 1) & 7, val, |_, _| {});
            }
            0x28_0000..=0x29_FFFF => self.0.subram0[(a & 0x3FFF) as usize] = val,
            0x2A_0000..=0x2B_FFFF => self.0.subram1[(a & 0x3FFF) as usize] = val,
            0x2E_0000..=0x2E_3FFF => self.0.mul_sub.write((a >> 1) & 3, wval, mask),
            0x2E_4000..=0x2E_7FFF => self.0.div_sub.write((a >> 1) & 15, wval, mask),
            0x2E_8000..=0x2E_BFFF => self.0.cmp_sub.write((a >> 1) & 15, wval, mask),
            0x2E_C000..=0x2E_DFFF => {
                self.0.road.write_ram(((a & 0x0FFF) >> 1) as usize, wval, mask)
            }
            0x2E_E000..=0x2E_FFFF if (a & 1) == 1 => self.0.road.write_control(val),
            0x2F_0000..=0x2F_003F if self.0.has_gprider_share => {
                let off = (a - 0x2F_0000) >> 1;
                if off < 0x10 {
                    let idx = ((usize::from(self.0.gprider_rampage) << 4) + off as usize)
                        % self.0.gprider_shareram.len();
                    self.0.gprider_shareram[idx] =
                        (self.0.gprider_shareram[idx] & !mask) | (wval & mask);
                } else if off == 0x10 && (a & 1) == 1 {
                    self.0.gprider_rampage = u16::from(val);
                }
            }
            0x3F_8000..=0x3F_BFFF => self.0.backup_ram[(a - 0x3F_8000) as usize] = val,
            0x3F_C000..=0x3F_FFFF => self.0.backup_ram[0x4000 + (a - 0x3F_C000) as usize] = val,
            _ => {}
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, at: u64) {
        let a = addr & 0x3F_FFFE;
        match a {
            0x08_0000..=0x09_FFFF => {
                write_be_u16(&mut self.0.backup_ram, (a & 0x3FFF) as usize, val)
            }
            0x0A_0000..=0x0B_FFFF => {
                write_be_u16(&mut self.0.backup_ram, 0x4000 + (a & 0x3FFF) as usize, val)
            }
            0x0C_0000..=0x0C_FFFF => {
                self.0.tilemap.write_tileram(((a & 0xFFFF) >> 1) as usize, val, 0xFFFF)
            }
            0x0D_0000..=0x0D_FFFF => {
                self.0.tilemap.write_textram(((a & 0x0FFF) >> 1) as usize, val, 0xFFFF)
            }
            0x0E_0000..=0x0E_3FFF => self.0.mul_main.write((a >> 1) & 3, val, 0xFFFF),
            0x0E_4000..=0x0E_7FFF => self.0.div_main.write((a >> 1) & 15, val, 0xFFFF),
            0x0E_8000..=0x0E_BFFF => {
                let prev = self.0.cmp_main.z80_irq_pending;
                self.0.cmp_main.write((a >> 1) & 15, val, 0xFFFF);
                if !prev && self.0.cmp_main.z80_irq_pending {
                    self.0.z80_nmi_edge = true;
                }
            }
            0x10_0000..=0x10_FFFF => {
                let idx = (((a & 0x0FFF) >> 1) as usize) % self.0.spriteram.len();
                self.0.spriteram[idx] = val;
            }
            0x11_0000..=0x11_FFFF => {
                std::mem::swap(&mut self.0.spriteram, &mut self.0.sprite_buffer);
                if !self.0.spriteram.is_empty() {
                    self.0.spriteram[0] = 0xFFFF;
                }
            }
            0x12_0000..=0x12_FFFF => {
                self.0.palette.write_word(((a & 0x3FFF) >> 1) as usize, val, 0xFFFF)
            }
            0x13_0000..=0x13_FFFF => {
                let vin = self.0.read_analog();
                self.0.adc.write(at, vin);
            }
            0x14_0000..=0x14_FFFF => {
                let mut out_event = None;
                self.0.io0.write((a >> 1) & 7, val as u8, |p, v| out_event = Some((p, v)));
                if let Some((p, v)) = out_event {
                    self.0.write_io0_port(p, v);
                }
            }
            0x15_0000..=0x15_FFFF => {
                self.0.io1.write((a >> 1) & 7, val as u8, |_, _| {});
            }
            0x28_0000..=0x29_FFFF => write_be_u16(&mut self.0.subram0, (a & 0x3FFF) as usize, val),
            0x2A_0000..=0x2B_FFFF => write_be_u16(&mut self.0.subram1, (a & 0x3FFF) as usize, val),
            0x2E_0000..=0x2E_3FFF => self.0.mul_sub.write((a >> 1) & 3, val, 0xFFFF),
            0x2E_4000..=0x2E_7FFF => self.0.div_sub.write((a >> 1) & 15, val, 0xFFFF),
            0x2E_8000..=0x2E_BFFF => self.0.cmp_sub.write((a >> 1) & 15, val, 0xFFFF),
            0x2E_C000..=0x2E_DFFF => {
                self.0.road.write_ram(((a & 0x0FFF) >> 1) as usize, val, 0xFFFF)
            }
            0x2E_E000..=0x2E_FFFF => self.0.road.write_control(val as u8),
            0x2F_0000..=0x2F_003F if self.0.has_gprider_share => {
                let off = (a - 0x2F_0000) >> 1;
                if off < 0x10 {
                    let idx = ((usize::from(self.0.gprider_rampage) << 4) + off as usize)
                        % self.0.gprider_shareram.len();
                    self.0.gprider_shareram[idx] = val;
                } else if off == 0x10 {
                    self.0.gprider_rampage = val & 0xFF;
                }
            }
            0x3F_8000..=0x3F_BFFF => {
                write_be_u16(&mut self.0.backup_ram, (a - 0x3F_8000) as usize, val)
            }
            0x3F_C000..=0x3F_FFFF => {
                write_be_u16(&mut self.0.backup_ram, 0x4000 + (a - 0x3F_C000) as usize, val)
            }
            _ => {}
        }
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        self.0.main_ipl()
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.main_ipl() != 0 { at } else { u64::MAX }
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level == 4 {
            self.0.vblank_irq_state = false;
        }
        if let Some(fd) = &mut self.0.main_fd1094 {
            fd.on_irq();
        }
        None
    }

    fn reset_peripherals(&mut self, _at: u64) {
        self.0.sub_reset_pending = true;
    }
}

struct XBoardSubBus<'a>(&'a mut XBoardState);

impl M68kBus for XBoardSubBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let a = addr & 0x0F_FFFF;
        match a {
            0x00_0000..=0x07_FFFF => read_be_u8(&self.0.sub_rom, a as usize),
            0x08_0000..=0x09_FFFF => self.0.subram0[(a & 0x3FFF) as usize],
            0x0A_0000..=0x0B_FFFF => self.0.subram1[(a & 0x3FFF) as usize],
            0x0E_0000..=0x0E_3FFF => {
                let w = self.0.mul_sub.read((a >> 1) & 3);
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0x0E_4000..=0x0E_7FFF => {
                let w = self.0.div_sub.read((a >> 1) & 7);
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0x0E_8000..=0x0E_BFFF => {
                let w = self.0.cmp_sub.read((a >> 1) & 15);
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0x0E_C000..=0x0E_DFFF => {
                read_u16_slice_byte(&self.0.road.roadram, (a & 0x0FFF) as usize)
            }
            0x0E_E000..=0x0E_FFFF => {
                self.0.road.swap_buffer();
                0xFF
            }
            _ => 0xFF,
        }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        let a = addr & 0x0F_FFFE;
        match a {
            0x00_0000..=0x07_FFFF => read_be_u16(&self.0.sub_rom, a as usize),
            0x08_0000..=0x09_FFFF => read_be_u16(&self.0.subram0, (a & 0x3FFF) as usize),
            0x0A_0000..=0x0B_FFFF => read_be_u16(&self.0.subram1, (a & 0x3FFF) as usize),
            0x0E_0000..=0x0E_3FFF => self.0.mul_sub.read((a >> 1) & 3),
            0x0E_4000..=0x0E_7FFF => self.0.div_sub.read((a >> 1) & 7),
            0x0E_8000..=0x0E_BFFF => self.0.cmp_sub.read((a >> 1) & 15),
            0x0E_C000..=0x0E_DFFF => self.0.road.read_ram(((a & 0x0FFF) >> 1) as usize),
            0x0E_E000..=0x0E_FFFF => {
                self.0.road.swap_buffer();
                0xFFFF
            }
            _ => 0xFFFF,
        }
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let a = addr & 0x0F_FFFF;
        let mask = if (a & 1) == 0 { 0xFF00 } else { 0x00FF };
        let wval = if (a & 1) == 0 { u16::from(val) << 8 } else { u16::from(val) };
        match a {
            0x08_0000..=0x09_FFFF => self.0.subram0[(a & 0x3FFF) as usize] = val,
            0x0A_0000..=0x0B_FFFF => self.0.subram1[(a & 0x3FFF) as usize] = val,
            0x0E_0000..=0x0E_3FFF => self.0.mul_sub.write((a >> 1) & 3, wval, mask),
            0x0E_4000..=0x0E_7FFF => self.0.div_sub.write((a >> 1) & 15, wval, mask),
            0x0E_8000..=0x0E_BFFF => self.0.cmp_sub.write((a >> 1) & 15, wval, mask),
            0x0E_C000..=0x0E_DFFF => {
                self.0.road.write_ram(((a & 0x0FFF) >> 1) as usize, wval, mask)
            }
            0x0E_E000..=0x0E_FFFF if (a & 1) == 1 => self.0.road.write_control(val),
            _ => {}
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        let a = addr & 0x0F_FFFE;
        match a {
            0x08_0000..=0x09_FFFF => write_be_u16(&mut self.0.subram0, (a & 0x3FFF) as usize, val),
            0x0A_0000..=0x0B_FFFF => write_be_u16(&mut self.0.subram1, (a & 0x3FFF) as usize, val),
            0x0E_0000..=0x0E_3FFF => self.0.mul_sub.write((a >> 1) & 3, val, 0xFFFF),
            0x0E_4000..=0x0E_7FFF => self.0.div_sub.write((a >> 1) & 15, val, 0xFFFF),
            0x0E_8000..=0x0E_BFFF => self.0.cmp_sub.write((a >> 1) & 15, val, 0xFFFF),
            0x0E_C000..=0x0E_DFFF => {
                self.0.road.write_ram(((a & 0x0FFF) >> 1) as usize, val, 0xFFFF)
            }
            0x0E_E000..=0x0E_FFFF => self.0.road.write_control(val as u8),
            _ => {}
        }
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if self.0.sub_irq4 { 4 } else { 0 }
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.sub_irq4 { at } else { u64::MAX }
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level == 4 {
            self.0.sub_irq4 = false;
        }
        None
    }
}

struct XBoardZ80Bus<'a>(&'a mut XBoardState);

impl Z80Bus for XBoardZ80Bus<'_> {
    fn read(&mut self, addr: u16, at: u64) -> u8 {
        match addr {
            0x0000..=0xEFFF => read_be_u8(&self.0.sound_rom, usize::from(addr)),
            0xF000..=0xF7FF => {
                self.0.catch_up_sound(at);
                self.0.pcm.read_ram((addr & 0xFF) as u8)
            }
            0xF800..=0xFFFF => self.0.sound_ram[usize::from(addr & 0x7FF)],
        }
    }

    fn write(&mut self, addr: u16, val: u8, at: u64) {
        match addr {
            0xF000..=0xF7FF => {
                self.0.catch_up_sound(at);
                self.0.pcm.write_ram((addr & 0xFF) as u8, val);
            }
            0xF800..=0xFFFF => self.0.sound_ram[usize::from(addr & 0x7FF)] = val,
            _ => {}
        }
    }

    fn input(&mut self, port: u16, at: u64) -> u8 {
        let p = (port & 0xFF) as u8;
        if p <= 0x3F {
            self.0.catch_up_sound(at);
            self.0.ym2151.read_port(p & 1)
        } else if (0x40..=0x7F).contains(&p) {
            self.0.cmp_main.zread()
        } else {
            0xFF
        }
    }

    fn output(&mut self, port: u16, val: u8, at: u64) -> u32 {
        let p = (port & 0xFF) as u8;
        if p <= 0x3F {
            self.0.catch_up_sound(at);
            self.0.ym2151.write_port(p & 1, val);
        }
        0
    }

    fn int(&mut self, at: u64) -> bool {
        self.0.catch_up_sound(at);
        self.0.ym2151.irq()
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        at.saturating_add(64)
    }

    fn nmi(&mut self, _at: u64) -> bool {
        if self.0.z80_nmi_edge {
            self.0.z80_nmi_edge = false;
            true
        } else {
            false
        }
    }

    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.0.z80_nmi_edge { at } else { u64::MAX }
    }
}

struct SegaXBoard {
    desc: &'static RomSetDesc,
    maincpu: M68kCpu,
    subcpu: M68kCpu,
    soundcpu: Z80Cpu,
    state: XBoardState,
    mixer: AudioMixer,
    pen_buf: Vec<u16>,
    pri_buf: Vec<u8>,
    spr_buf: Vec<u16>,
    rgba: Vec<u8>,
}

impl SegaXBoard {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let desc = rom_set.desc;
        let meta = find_game_meta(desc.shortname).copied().unwrap_or(SegaGameMeta {
            shortname: desc.shortname,
            machine: "sega_xboard",
            input: "aburner2",
            init: "empty_init",
            source_driver: "segaxbd",
        });
        let roms = unpack_set_roms(rom_set, find_rom_layout(desc.shortname));
        Self::from_parts(desc, meta, roms, config)
    }

    fn from_parts(
        desc: &'static RomSetDesc,
        meta: SegaGameMeta,
        roms: BTreeMap<String, Vec<u8>>,
        config: &DriverConfig,
    ) -> Result<Self, String> {
        let input_kind = match meta.input {
            "aburner" => XBoardInputKind::AfterBurner,
            "aburner2" => XBoardInputKind::AfterBurner2,
            "thndrbld" | "thndrbd1" => XBoardInputKind::ThunderBlade,
            "lastsurv" => XBoardInputKind::LastSurvivor,
            "loffire" => XBoardInputKind::LineOfFire,
            "rachero" => XBoardInputKind::RacingHero,
            "smgp" => XBoardInputKind::Smgp,
            "abcop" => XBoardInputKind::AbCop,
            "gprider" | "gprider_double" => XBoardInputKind::GpRider,
            "rascot" => XBoardInputKind::Rascot,
            _ => XBoardInputKind::AfterBurner2,
        };

        let road_priority = if meta.init == "init_aburner2" { 0 } else { 1 };
        let gprider_hack = matches!(meta.init, "init_gprider" | "init_gprider_double");
        let has_gprider_share = meta.init == "init_gprider_double";
        let has_smgp_excs = meta.init == "init_smgp";
        let mut adc_reverse = [false; 8];
        if meta.init == "init_loffire" {
            adc_reverse[1] = true;
            adc_reverse[3] = true;
        }

        let main_rom = take_region(&roms, "mainpcb", "maincpu");
        let sub_rom = take_region(&roms, "mainpcb", "subcpu");
        let sound_rom = take_region(&roms, "mainpcb", "soundcpu");
        let has_sound = !sound_rom.is_empty();
        let tiles_chunky = decode_tiles_3bpp(&take_region(&roms, "mainpcb", "gfx1"));
        let sprite_rom = take_region(&roms, "mainpcb", "sprites");
        let road_rom = take_region(&roms, "mainpcb", "segaic16road");
        let pcm_rom = take_region(&roms, "mainpcb", "pcm");

        let main_fd1094 = if has_region(&roms, "mainpcb", "maincpu:key") {
            Some(Fd1094::new(&take_region(&roms, "mainpcb", "maincpu:key")))
        } else {
            None
        };

        let sprite_cfg = SpriteConfig { xorigin: 190, yorigin: 0, ..SpriteConfig::default() };

        let state = XBoardState {
            input_kind,
            road_priority,
            gprider_hack,
            has_smgp_excs,
            has_gprider_share,
            has_sound,
            adc_reverse,
            main_rom,
            sub_rom,
            sound_rom,
            tiles_chunky,
            sprite_rom,
            pcm_rom,
            main_fd1094,
            backup_ram: vec![0; 0x8000],
            subram0: vec![0; 0x4000],
            subram1: vec![0; 0x4000],
            sound_ram: vec![0; 0x800],
            spriteram: vec![0; 0x800],
            sprite_buffer: vec![0; 0x800],
            gprider_shareram: vec![0; 0x800],
            gprider_rampage: 0,
            tilemap: SegaTilemap::new(TilemapType::Sys16B, 0x1C00, 0, 2),
            road: SegaRoad::new(RoadKind::XBoard, &road_rom, 0x1700, 0x1720, 0x1780, -166),
            palette: SegaPalette::new(8192, PaletteMode::Standard),
            sprite_cfg,
            mul_main: Math315_5248::default(),
            mul_sub: Math315_5248::default(),
            div_main: Div315_5249::default(),
            div_sub: Div315_5249::default(),
            cmp_main: Compare315_5250::default(),
            cmp_sub: Compare315_5250::default(),
            io0: Cxd1095::new(),
            io1: Cxd1095::new(),
            adc: Adc0804::new(740),
            pc_0: 0,
            lastsurv_mux: 0,
            vblank_irq_state: false,
            sub_irq4: false,
            sub_reset_pending: false,
            sound_reset_held: false,
            sound_reset_edge: false,
            sound_mute: false,
            z80_nmi_edge: false,
            ym2151: Ym2151::new(),
            pcm: SegaPcm::new(BankConfig::BANK_512),
            ym_cycle: 0,
            pcm_cycle: 0,
            render_audio_now: false,
            ym_buf: Vec::with_capacity(4096),
            pcm_buf: Vec::with_capacity(4096),
            input: FrameInput::default(),
            driver_cfg: *config,
        };

        let mut board = Self {
            desc,
            maincpu: M68kCpu::new(),
            subcpu: M68kCpu::new(),
            soundcpu: crate::z80::power_on(),
            state,
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            pen_buf: vec![0; PIXELS],
            pri_buf: vec![0; PIXELS],
            spr_buf: vec![0xFFFF; PIXELS],
            rgba: vec![0; PIXELS * 4],
        };
        board.reset();
        Ok(board)
    }

    fn render_video(&mut self) {
        if !self.state.tilemap.display_enable {
            for px in self.rgba.as_chunks_mut::<4>().0 {
                *px = [0, 0, 0, 255];
            }
            return;
        }

        render_sprites_outrun_xboard(
            &mut self.state.sprite_buffer,
            &self.state.sprite_rom,
            &self.state.sprite_cfg,
            true,
            SCREEN_W,
            SCREEN_H,
            &mut self.spr_buf,
        );

        self.pen_buf.fill(0);
        self.pri_buf.fill(0);

        self.state.road.draw(SCREEN_W, SCREEN_H, false, &mut self.pen_buf);
        if self.state.road_priority == 0 {
            self.state.road.draw(SCREEN_W, SCREEN_H, true, &mut self.pen_buf);
        }

        self.state.tilemap.draw_layer_dual_pri(
            &self.state.tiles_chunky,
            SCREEN_W,
            SCREEN_H,
            TileLayer::Background,
            0x01,
            0x02,
            &mut self.pen_buf,
            &mut self.pri_buf,
        );
        self.state.tilemap.draw_layer_dual_pri(
            &self.state.tiles_chunky,
            SCREEN_W,
            SCREEN_H,
            TileLayer::Foreground,
            0x02,
            0x04,
            &mut self.pen_buf,
            &mut self.pri_buf,
        );

        if self.state.road_priority == 1 {
            self.state.road.draw(SCREEN_W, SCREEN_H, true, &mut self.pen_buf);
        }

        self.state.tilemap.draw_layer_dual_pri(
            &self.state.tiles_chunky,
            SCREEN_W,
            SCREEN_H,
            TileLayer::Text,
            0x04,
            0x08,
            &mut self.pen_buf,
            &mut self.pri_buf,
        );

        let norm_pal: &[[u8; 4]; 8192] = self.state.palette.normal.as_slice().try_into().unwrap();
        let eff_pal: &[[u8; 4]; 8192] = self.state.palette.effect.as_slice().try_into().unwrap();
        let dst_pixels = self.rgba.as_chunks_mut::<4>().0;
        for (dst, (&pen, (&pri, &pix))) in dst_pixels
            .iter_mut()
            .zip(self.pen_buf.iter().zip(self.pri_buf.iter().zip(self.spr_buf.iter())))
        {
            if pix != 0xFFFF {
                let priority = (pix >> 12) & 3;
                if (1u8 << priority) > pri {
                    if (pix & 0x400F) == 0x400A {
                        *dst = eff_pal[usize::from(pen) & 0x1FFF];
                    } else {
                        *dst = norm_pal[usize::from(pix & 0xFFF)];
                    }
                    continue;
                }
            }
            *dst = norm_pal[usize::from(pen) & 0x1FFF];
        }
    }
}

impl ArcadeDriver for SegaXBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        let _ = self.state.has_smgp_excs;
        "Sega X-Board (2x68000 @ 12.5 MHz + Z80 @ 4 MHz, YM2151 + SegaPCM)".to_string()
    }

    fn reset(&mut self) {
        self.state.reset();
        self.mixer.reset();
        {
            let mut mbus = XBoardMainBus(&mut self.state);
            self.maincpu.reset(&mut mbus);
        }
        if let Some(fd) = &self.state.main_fd1094 {
            let (ssp, pc) = fd.decrypt_reset_vectors(&self.state.main_rom);
            self.maincpu.ssp = ssp;
            self.maincpu.pc = pc;
        }
        {
            let mut sbus = XBoardSubBus(&mut self.state);
            self.subcpu.reset(&mut sbus);
        }
        let cycles = self.soundcpu.cycles();
        self.soundcpu = crate::z80::power_on();
        self.soundcpu.set_cycles(cycles);
        self.state.ym_cycle = self.soundcpu.cycles();
        self.state.pcm_cycle = self.soundcpu.cycles();
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.state.driver_cfg = *config;
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.input = *input;
        self.state.render_audio_now = render_audio;
        self.state.ym_buf.clear();
        self.state.pcm_buf.clear();

        // Pixel clock = 50 MHz / 8 = 6.25 MHz, 400 * 262 = 104,800 pixels/frame (59.6374 Hz)
        // Main & Sub 68000 = 12.5 MHz -> exactly 209,600 cycles/frame (800 cycles/line)
        let main_frame_cyc = scaled_cycles(209_600, self.state.driver_cfg.cpu_speed_percent);
        let sub_frame_cyc: u64 = 209_600;
        let z80_frame_cyc: u64 = 4_000_000 * 104_800 / 6_250_000;

        let (main_start, main_end) = crate::frame::bounds(self.maincpu.cycles(), main_frame_cyc);
        let (sub_start, sub_end) = crate::frame::bounds(self.subcpu.cycles(), sub_frame_cyc);
        let (z80_start, z80_end) = crate::frame::bounds(self.soundcpu.cycles(), z80_frame_cyc);
        let has_fd = self.state.main_fd1094.is_some();

        // A frame starts at VBLANK, line 224 (`crate::frame`).
        for i in 0..SCANLINES_PER_FRAME {
            let line = (224 + i) % SCANLINES_PER_FRAME;
            // 315-5250 exck rises on every odd scanline (V0 rising edge).
            if (line & 1) == 1 {
                let prev_irq = self.state.cmp_main.irq_pending;
                self.state.cmp_main.tick_exck();
                if !prev_irq && self.state.cmp_main.irq_pending {
                    self.maincpu.invalidate_irq_cache();
                }
            }
            if line == 223 {
                self.state.vblank_irq_state = true;
                self.state.sub_irq4 = true;
                self.maincpu.invalidate_irq_cache();
                self.subcpu.invalidate_irq_cache();
            } else if line == 224 {
                self.state.vblank_irq_state = false;
                self.state.sub_irq4 = false;
            }

            let last = i + 1 == SCANLINES_PER_FRAME;
            let part = |n: u64| n * u64::from(i + 1) / u64::from(SCANLINES_PER_FRAME);
            let main_tgt =
                if last { main_end } else { crate::frame::at(main_start, part(main_frame_cyc)) };
            let sub_tgt =
                if last { sub_end } else { crate::frame::at(sub_start, part(sub_frame_cyc)) };
            let z80_tgt =
                if last { z80_end } else { crate::frame::at(z80_start, part(z80_frame_cyc)) };

            {
                let mut mbus = XBoardMainBus(&mut self.state);
                run_m68k_to(
                    &mut self.maincpu,
                    &mut mbus,
                    main_tgt,
                    has_fd,
                    |b, pc| {
                        if let Some(fd) = &mut b.0.main_fd1094 {
                            fd.begin_instruction(pc);
                        }
                    },
                    |b| {
                        if let Some(fd) = &mut b.0.main_fd1094 {
                            fd.end_instruction();
                        }
                    },
                );
            }

            if self.state.sub_reset_pending {
                self.state.sub_reset_pending = false;
                let mut sbus = XBoardSubBus(&mut self.state);
                self.subcpu.reset(&mut sbus);
            }
            {
                let mut sbus = XBoardSubBus(&mut self.state);
                self.subcpu.run(&mut sbus, sub_tgt);
            }

            if self.state.has_sound {
                if self.state.sound_reset_edge {
                    self.state.sound_reset_edge = false;
                    self.soundcpu.reset();
                    self.state.z80_nmi_edge = false;
                    self.state.ym_cycle = self.soundcpu.cycles();
                    self.state.pcm_cycle = self.soundcpu.cycles();
                }
                if !self.state.sound_reset_held {
                    let mut zbus = XBoardZ80Bus(&mut self.state);
                    self.soundcpu.run(&mut zbus, z80_tgt);
                    self.state.catch_up_sound(self.soundcpu.cycles());
                } else {
                    self.state.catch_up_sound(z80_tgt);
                }
            }
        }

        self.state.tilemap.latch_16b_values();
        if render_video {
            self.render_video();
        }
        if render_audio {
            self.mixer.begin_frame(AUDIO_FRAMES_PER_VIDEO_FRAME);
            if self.state.has_sound {
                self.mixer.mix_resampled_stereo(&self.state.ym_buf, 110);
                self.mixer.mix_resampled_stereo(&self.state.pcm_buf, 200);
            }
            self.mixer.finish_frame(false);
        }
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SCREEN_W as u32, height: SCREEN_H as u32, rgba: &self.rgba }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.state.backup_ram)
    }

    fn load_nvram(&mut self, data: &[u8]) {
        let n = data.len().min(self.state.backup_ram.len());
        self.state.backup_ram[..n].copy_from_slice(&data[..n]);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.state.backup_ram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SXBD", 1, |io, _| {
            self.maincpu.state(io);
            self.subcpu.state(io);
            self.soundcpu.state(io);
            if let Some(fd) = &mut self.state.main_fd1094 {
                fd.state(io);
            }
            self.state.backup_ram.state(io);
            self.state.subram0.state(io);
            self.state.subram1.state(io);
            self.state.sound_ram.state(io);
            self.state.spriteram.state(io);
            self.state.sprite_buffer.state(io);
            self.state.gprider_shareram.state(io);
            self.state.gprider_rampage.state(io);
            self.state.tilemap.state(io);
            self.state.road.state(io);
            self.state.palette.state(io);
            self.state.sprite_cfg.state(io);
            self.state.mul_main.state(io);
            self.state.mul_sub.state(io);
            self.state.div_main.state(io);
            self.state.div_sub.state(io);
            self.state.cmp_main.state(io);
            self.state.cmp_sub.state(io);
            self.state.io0.state(io);
            self.state.io1.state(io);
            self.state.adc.state(io);
            self.state.pc_0.state(io);
            self.state.lastsurv_mux.state(io);
            self.state.vblank_irq_state.state(io);
            self.state.sub_irq4.state(io);
            self.state.sub_reset_pending.state(io);
            self.state.sound_reset_held.state(io);
            self.state.sound_reset_edge.state(io);
            self.state.sound_mute.state(io);
            self.state.z80_nmi_edge.state(io);
            self.state.ym2151.state(io);
            self.state.pcm.state(io);
            self.state.ym_cycle.state(io);
            self.state.pcm_cycle.state(io);
            self.mixer.state(io);
        });
    }
}

/// Creates a Sega X-Board driver.
pub fn create_xboard(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(SegaXBoard::new(rom_set, config)?))
}

// ===========================================================================
// 4. Sega Y-Board (`sega_yboard`)
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum YBoardInputKind {
    GalaxyForce2,
    Gloc,
    GlocR360,
    PowerDrift,
    RailChase,
    StrikeFighter,
}

struct YBoardState {
    input_kind: YBoardInputKind,

    // ROMs
    main_rom: Vec<u8>,
    subx_rom: Vec<u8>,
    suby_rom: Vec<u8>,
    sound_rom: Vec<u8>,
    bsprites_rom: Vec<u8>,
    ysprites_rom: Vec<u8>,
    pcm_rom: Vec<u8>,

    // RAM
    shareram: Vec<u8>,  // 64 KiB shared across main, subx, suby
    main_ram: Vec<u8>,  // 64 KiB
    subx_ram: Vec<u8>,  // 16 KiB
    backupram: Vec<u8>, // 16 KiB NVRAM
    suby_ram: Vec<u8>,  // 64 KiB
    sound_ram: Vec<u8>, // 2 KiB
    ysprites_ram: Vec<u16>,
    bsprites_ram: Vec<u16>,

    // Video hardware
    rotate: YBoardRotate,
    palette: SegaPalette,
    bsprites_cfg: SpriteConfig,
    display_enable: bool,

    // Math & I/O ASICs
    mul_main: Math315_5248,
    mul_subx: Math315_5248,
    mul_suby: Math315_5248,
    div_main: Div315_5249,
    div_subx: Div315_5249,
    div_suby: Div315_5249,
    io: Io315_5296,
    adc: Msm6253,

    // Control / IRQ state (bits 0..2 = main, subx, suby pending hold lines)
    misc_io_data: u8,
    timer_irq_mask: u8,
    vblank_irq_mask: u8,
    subx_reset_held: bool,
    subx_reset_edge: bool,
    suby_reset_held: bool,
    suby_reset_edge: bool,
    sound_reset_held: bool,
    sound_reset_edge: bool,
    sound_latch: u8,
    sound_mute: bool,
    z80_nmi_edge: bool,
    gear_high: bool,
    prev_gear_btn: bool,

    // Sound chips
    ym2151: Ym2151,
    pcm: SegaPcm,
    ym_cycle: u64,
    pcm_cycle: u64,
    render_audio_now: bool,
    ym_buf: Vec<i16>,
    pcm_buf: Vec<i16>,

    // Input & config
    input: FrameInput,
    driver_cfg: DriverConfig,
}

impl YBoardState {
    fn reset(&mut self) {
        self.shareram.fill(0);
        self.main_ram.fill(0);
        self.subx_ram.fill(0);
        self.suby_ram.fill(0);
        self.sound_ram.fill(0);
        self.ysprites_ram.fill(0);
        self.bsprites_ram.fill(0);
        self.rotate.reset();
        self.palette.reset();
        self.display_enable = true;
        self.mul_main.reset();
        self.mul_subx.reset();
        self.mul_suby.reset();
        self.div_main.reset();
        self.div_subx.reset();
        self.div_suby.reset();
        self.io.reset();
        self.adc.reset();
        self.misc_io_data = 0;
        self.timer_irq_mask = 0;
        self.vblank_irq_mask = 0;
        self.subx_reset_held = false;
        self.subx_reset_edge = false;
        self.suby_reset_held = false;
        self.suby_reset_edge = false;
        self.sound_reset_held = false;
        self.sound_reset_edge = false;
        self.sound_latch = 0;
        self.sound_mute = false;
        self.z80_nmi_edge = false;
        self.gear_high = false;
        self.prev_gear_btn = false;
        self.ym2151.reset();
        self.pcm.reset();
        self.ym_cycle = 0;
        self.pcm_cycle = 0;
        self.ym_buf.clear();
        self.pcm_buf.clear();
    }

    fn ipl_for(&self, cpu_bit: u8) -> u8 {
        (if (self.vblank_irq_mask & cpu_bit) != 0 { 4 } else { 0 })
            | (if (self.timer_irq_mask & cpu_bit) != 0 { 2 } else { 0 })
    }

    fn ack_for(&mut self, cpu_bit: u8, level: u8) {
        if level == 2 {
            self.timer_irq_mask &= !cpu_bit;
        } else if level == 4 {
            self.vblank_irq_mask &= !cpu_bit;
        }
    }

    fn read_adc_channel(&self, ch: usize) -> u8 {
        let p = self.input.pads[0];
        let p2 = self.input.pads[1];
        let ax = self.input.axes[0];
        let ax2 = self.input.axes[1];
        let trig = self.input.triggers[0];

        let eff_ch = if ch == 3 { 3 + usize::from(self.misc_io_data & 3) } else { ch };

        match self.input_kind {
            YBoardInputKind::PowerDrift => match eff_ch {
                3 => analog_pedal(
                    trig[0],
                    ax[3].saturating_neg(),
                    p.has(ArcadePad::BTN2) || p.has(ArcadePad::DOWN),
                    0x00,
                    0xFF,
                ),
                4 => analog_pedal(
                    trig[1],
                    ax[3],
                    p.has(ArcadePad::BTN1) || p.has(ArcadePad::UP),
                    0x00,
                    0xFF,
                ),
                5 => analog_centered(
                    ax[0],
                    p.has(ArcadePad::LEFT),
                    p.has(ArcadePad::RIGHT),
                    0x20,
                    0xE0,
                    false,
                ),
                _ => 0x80,
            },
            YBoardInputKind::GalaxyForce2 => match eff_ch {
                0 => analog_centered(
                    ax[0],
                    p.has(ArcadePad::LEFT),
                    p.has(ArcadePad::RIGHT),
                    0x01,
                    0xFF,
                    false,
                ),
                1 => analog_centered(
                    ax[1],
                    p.has(ArcadePad::DOWN),
                    p.has(ArcadePad::UP),
                    0x01,
                    0xFF,
                    false,
                ),
                2 => analog_throttle(
                    trig[0],
                    trig[1],
                    ax[3],
                    p.has(ArcadePad::BTN4),
                    p.has(ArcadePad::BTN3),
                    0x01,
                    0xFF,
                ),
                _ => 0x80,
            },
            YBoardInputKind::Gloc | YBoardInputKind::StrikeFighter => match eff_ch {
                3 => analog_centered(
                    ax[1],
                    p.has(ArcadePad::DOWN),
                    p.has(ArcadePad::UP),
                    0x40,
                    0xC0,
                    false,
                ),
                4 => analog_throttle(
                    trig[0],
                    trig[1],
                    ax[3],
                    p.has(ArcadePad::BTN4),
                    p.has(ArcadePad::BTN3),
                    0x00,
                    0xFF,
                ),
                5 => analog_centered(
                    ax[0],
                    p.has(ArcadePad::LEFT),
                    p.has(ArcadePad::RIGHT),
                    0x20,
                    0xE0,
                    false,
                ),
                _ => 0x80,
            },
            YBoardInputKind::GlocR360 => match eff_ch {
                0 | 2 => 0x7F,
                3 => analog_centered(
                    ax[1],
                    p.has(ArcadePad::DOWN),
                    p.has(ArcadePad::UP),
                    0x20,
                    0xE0,
                    false,
                ),
                5 => analog_centered(
                    ax[0],
                    p.has(ArcadePad::LEFT),
                    p.has(ArcadePad::RIGHT),
                    0x20,
                    0xE0,
                    false,
                ),
                _ => 0x7F,
            },
            YBoardInputKind::RailChase => match eff_ch {
                0 => analog_lightgun(
                    self.input.pointer.on_screen,
                    self.input.pointer.x,
                    ax[0],
                    ax[2],
                    p.has(ArcadePad::LEFT),
                    p.has(ArcadePad::RIGHT),
                    false,
                ),
                1 => analog_lightgun(
                    self.input.pointer.on_screen,
                    self.input.pointer.y,
                    ax[1],
                    ax[3],
                    p.has(ArcadePad::DOWN),
                    p.has(ArcadePad::UP),
                    true,
                ),
                2 => analog_centered(
                    ax2[0],
                    p2.has(ArcadePad::LEFT),
                    p2.has(ArcadePad::RIGHT),
                    0x08,
                    0xF8,
                    false,
                ),
                3 => analog_centered(
                    ax2[1],
                    p2.has(ArcadePad::DOWN),
                    p2.has(ArcadePad::UP),
                    0x08,
                    0xF8,
                    true,
                ),
                _ => 0x80,
            },
        }
    }

    fn read_io_port(&self, port: usize) -> u8 {
        let p = self.input.pads[0];
        let p2 = self.input.pads[1];
        match port {
            0 => 0xFF, // P1
            1 => {
                // GENERAL
                if self.input_kind == YBoardInputKind::RailChase {
                    let trig = self.input.triggers[0];
                    let trig2 = self.input.triggers[1];
                    let mut v = 0xFFu8;
                    if p2.has(ArcadePad::BTN1) || trig2[1] > 32 {
                        v &= !0x01;
                    }
                    if p.has(ArcadePad::BTN1) || self.input.pointer.left || trig[1] > 32 {
                        v &= !0x02;
                    }
                    if p.has(ArcadePad::TEST) || self.input.service_active {
                        v &= !0x04;
                    }
                    if p.has(ArcadePad::SERVICE) {
                        v &= !0x08;
                    }
                    if p.has(ArcadePad::COIN) {
                        v &= !0x10;
                    }
                    if p2.has(ArcadePad::COIN) {
                        v &= !0x20;
                    }
                    if p2.has(ArcadePad::START) {
                        v &= !0x40;
                    }
                    if p.has(ArcadePad::START) {
                        v &= !0x80;
                    }
                    v
                } else {
                    let mut v = if self.input_kind == YBoardInputKind::PowerDrift {
                        0xDFu8 // bit 5 gear shift is active-high
                    } else {
                        0xFFu8
                    };
                    if p.has(ArcadePad::TEST) || self.input.service_active {
                        v &= !0x02;
                    }
                    if p.has(ArcadePad::SERVICE) {
                        v &= !0x04;
                    }
                    if p.has(ArcadePad::START) {
                        v &= !0x08;
                    }
                    if p.has(ArcadePad::COIN) {
                        v &= !0x40;
                    }
                    if p2.has(ArcadePad::COIN) {
                        v &= !0x80;
                    }
                    match self.input_kind {
                        YBoardInputKind::PowerDrift => {
                            if self.gear_high {
                                v |= 0x20;
                            }
                        }
                        YBoardInputKind::GalaxyForce2 => {
                            if p.has(ArcadePad::BTN1) {
                                v &= !0x10;
                            }
                            if p.has(ArcadePad::BTN2) {
                                v &= !0x20;
                            }
                        }
                        YBoardInputKind::Gloc
                        | YBoardInputKind::GlocR360
                        | YBoardInputKind::StrikeFighter => {
                            if p.has(ArcadePad::BTN3) {
                                v &= !0x01;
                            }
                            if p.has(ArcadePad::BTN1) {
                                v &= !0x10;
                            }
                            if p.has(ArcadePad::BTN2) {
                                v &= !0x20;
                            }
                        }
                        YBoardInputKind::RailChase => {}
                    }
                    v
                }
            }
            2 => {
                // LIMITSW: for PowerDrift bits 0,1,3,4 are active-high (0 = off)
                if self.input_kind == YBoardInputKind::PowerDrift { 0xE4 } else { 0xFF }
            }
            5 => {
                // DSW (SWB)
                let default_dsw = match self.input_kind {
                    YBoardInputKind::GalaxyForce2 => 0x7E,
                    YBoardInputKind::Gloc => 0x6B,
                    YBoardInputKind::GlocR360 => 0xF3,
                    YBoardInputKind::PowerDrift => 0xEA,
                    YBoardInputKind::RailChase => 0x63,
                    YBoardInputKind::StrikeFighter => 0x5B,
                };
                let dip_override = self.input.dip_b | self.driver_cfg.dip_b;
                default_dsw ^ dip_override
            }
            6 => {
                // COINAGE (SWA)
                let dip_override = self.input.dip_a | self.driver_cfg.dip_a;
                if dip_override != 0 {
                    !dip_override
                } else if self.driver_cfg.free_play {
                    0x00
                } else {
                    0xFF
                }
            }
            _ => 0xFF,
        }
    }

    fn write_io_port(&mut self, port: usize, data: u8) {
        match port {
            4 => {
                // Port E: misc_output_w
                self.display_enable = (data & 0x80) != 0;
                let new_sound_reset = (data & 0x10) == 0;
                if self.sound_reset_held && !new_sound_reset {
                    self.sound_reset_edge = true;
                }
                self.sound_reset_held = new_sound_reset;

                let new_subx_reset = (data & 0x08) != 0;
                if self.subx_reset_held && !new_subx_reset {
                    self.subx_reset_edge = true;
                }
                self.subx_reset_held = new_subx_reset;

                let new_suby_reset = (data & 0x04) != 0;
                if self.suby_reset_held && !new_suby_reset {
                    self.suby_reset_edge = true;
                }
                self.suby_reset_held = new_suby_reset;

                self.misc_io_data = data;
            }
            7 => {
                // Port H: output2_w
                self.sound_mute = (data & 0x80) == 0;
            }
            _ => {}
        }
    }

    fn catch_up_sound(&mut self, z80_at: u64) {
        if self.render_audio_now {
            while self.ym_cycle + 64 <= z80_at {
                self.ym_cycle += 64;
                let (l, r) = self.ym2151.step_sample();
                if self.sound_mute {
                    self.ym_buf.push(0);
                    self.ym_buf.push(0);
                } else {
                    self.ym_buf.push(l);
                    self.ym_buf.push(r);
                }
            }
        } else if z80_at >= self.ym_cycle + 64 {
            let n = (z80_at - self.ym_cycle) / 64;
            self.ym_cycle += n * 64;
            self.ym2151.step_timers_only(n as u32);
        }
        while self.pcm_cycle + 128 <= z80_at {
            self.pcm_cycle += 128;
            let (l, r) = self.pcm.step_sample(&self.pcm_rom);
            if self.render_audio_now {
                if self.sound_mute {
                    self.pcm_buf.push(0);
                    self.pcm_buf.push(0);
                } else {
                    self.pcm_buf.push(l);
                    self.pcm_buf.push(r);
                }
            }
        }
    }
}

struct YBoardMainBus<'a>(&'a mut YBoardState);

impl M68kBus for YBoardMainBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let a = addr & 0x1F_FFFF;
        match a {
            0x00_0000..=0x07_FFFF => read_be_u8(&self.0.main_rom, a as usize),
            0x08_0000..=0x08_1FFF => {
                let w = self.0.mul_main.read((a >> 1) & 3);
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0x08_4000..=0x08_5FFF => {
                let w = self.0.div_main.read((a >> 1) & 7);
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0x0C_0000..=0x0C_FFFF => self.0.shareram[(a - 0x0C_0000) as usize],
            0x10_0000..=0x10_001F if (a & 1) == 1 => {
                self.0.io.read((a >> 1) & 0x0F, |p| self.0.read_io_port(p))
            }
            0x10_0040..=0x10_0047 if (a & 1) == 1 => self.0.adc.d7_r(),
            0x1F_0000..=0x1F_FFFF => self.0.main_ram[(a - 0x1F_0000) as usize],
            _ => 0xFF,
        }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        let a = addr & 0x1F_FFFE;
        match a {
            0x00_0000..=0x07_FFFF => read_be_u16(&self.0.main_rom, a as usize),
            0x08_0000..=0x08_1FFF => self.0.mul_main.read((a >> 1) & 3),
            0x08_4000..=0x08_5FFF => self.0.div_main.read((a >> 1) & 7),
            0x0C_0000..=0x0C_FFFF => read_be_u16(&self.0.shareram, (a - 0x0C_0000) as usize),
            0x10_0000..=0x10_001F => {
                0xFF00 | u16::from(self.0.io.read((a >> 1) & 0x0F, |p| self.0.read_io_port(p)))
            }
            0x10_0040..=0x10_0047 => 0xFF00 | u16::from(self.0.adc.d7_r()),
            0x1F_0000..=0x1F_FFFF => read_be_u16(&self.0.main_ram, (a - 0x1F_0000) as usize),
            _ => 0xFFFF,
        }
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let a = addr & 0x1F_FFFF;
        let mask = if (a & 1) == 0 { 0xFF00 } else { 0x00FF };
        let wval = if (a & 1) == 0 { u16::from(val) << 8 } else { u16::from(val) };
        match a {
            0x08_0000..=0x08_1FFF => self.0.mul_main.write((a >> 1) & 3, wval, mask),
            0x08_2000..=0x08_3FFF if (a & 1) == 1 => {
                self.0.sound_latch = val;
                self.0.z80_nmi_edge = true;
            }
            0x08_4000..=0x08_5FFF => self.0.div_main.write((a >> 1) & 15, wval, mask),
            0x0C_0000..=0x0C_FFFF => self.0.shareram[(a - 0x0C_0000) as usize] = val,
            0x10_0000..=0x10_001F if (a & 1) == 1 => {
                let mut evs = [(0usize, 0u8); 8];
                let mut count = 0usize;
                self.0.io.write((a >> 1) & 0x0F, val, |p, v| {
                    if count < evs.len() {
                        evs[count] = (p, v);
                        count += 1;
                    }
                });
                for &(p, v) in &evs[..count] {
                    self.0.write_io_port(p, v);
                }
            }
            0x10_0040..=0x10_0047 if (a & 1) == 1 => {
                let ch = ((a >> 1) & 3) as usize;
                let analog = self.0.read_adc_channel(ch);
                self.0.adc.address_w(analog);
            }
            0x1F_0000..=0x1F_FFFF => self.0.main_ram[(a - 0x1F_0000) as usize] = val,
            _ => {}
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        let a = addr & 0x1F_FFFE;
        match a {
            0x08_0000..=0x08_1FFF => self.0.mul_main.write((a >> 1) & 3, val, 0xFFFF),
            0x08_2000..=0x08_3FFF => {
                self.0.sound_latch = val as u8;
                self.0.z80_nmi_edge = true;
            }
            0x08_4000..=0x08_5FFF => self.0.div_main.write((a >> 1) & 15, val, 0xFFFF),
            0x0C_0000..=0x0C_FFFF => {
                write_be_u16(&mut self.0.shareram, (a - 0x0C_0000) as usize, val)
            }
            0x10_0000..=0x10_001F => {
                let mut evs = [(0usize, 0u8); 8];
                let mut count = 0usize;
                self.0.io.write((a >> 1) & 0x0F, val as u8, |p, v| {
                    if count < evs.len() {
                        evs[count] = (p, v);
                        count += 1;
                    }
                });
                for &(p, v) in &evs[..count] {
                    self.0.write_io_port(p, v);
                }
            }
            0x10_0040..=0x10_0047 => {
                let ch = ((a >> 1) & 3) as usize;
                let analog = self.0.read_adc_channel(ch);
                self.0.adc.address_w(analog);
            }
            0x1F_0000..=0x1F_FFFF => {
                write_be_u16(&mut self.0.main_ram, (a - 0x1F_0000) as usize, val)
            }
            _ => {}
        }
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        self.0.ipl_for(0x01)
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.ipl_for(0x01) != 0 { at } else { u64::MAX }
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        self.0.ack_for(0x01, level);
        None
    }
}

struct YBoardSubXBus<'a>(&'a mut YBoardState);

impl M68kBus for YBoardSubXBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let a = addr & 0x1F_FFFF;
        match a {
            0x00_0000..=0x03_FFFF => read_be_u8(&self.0.subx_rom, a as usize),
            0x08_0000..=0x08_1FFF => {
                let w = self.0.mul_subx.read((a >> 1) & 3);
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0x08_4000..=0x08_5FFF => {
                let w = self.0.div_subx.read((a >> 1) & 7);
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0x0C_0000..=0x0C_FFFF => self.0.shareram[(a - 0x0C_0000) as usize],
            0x18_0000..=0x18_FFFF => {
                read_u16_slice_byte(&self.0.ysprites_ram, (a - 0x18_0000) as usize)
            }
            0x1F_8000..=0x1F_BFFF => self.0.subx_ram[(a - 0x1F_8000) as usize],
            0x1F_C000..=0x1F_FFFF => self.0.backupram[(a - 0x1F_C000) as usize],
            _ => 0xFF,
        }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        let a = addr & 0x1F_FFFE;
        match a {
            0x00_0000..=0x03_FFFF => read_be_u16(&self.0.subx_rom, a as usize),
            0x08_0000..=0x08_1FFF => self.0.mul_subx.read((a >> 1) & 3),
            0x08_4000..=0x08_5FFF => self.0.div_subx.read((a >> 1) & 7),
            0x0C_0000..=0x0C_FFFF => read_be_u16(&self.0.shareram, (a - 0x0C_0000) as usize),
            0x18_0000..=0x18_FFFF => self.0.ysprites_ram[((a - 0x18_0000) >> 1) as usize],
            0x1F_8000..=0x1F_BFFF => read_be_u16(&self.0.subx_ram, (a - 0x1F_8000) as usize),
            0x1F_C000..=0x1F_FFFF => read_be_u16(&self.0.backupram, (a - 0x1F_C000) as usize),
            _ => 0xFFFF,
        }
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let a = addr & 0x1F_FFFF;
        let mask = if (a & 1) == 0 { 0xFF00 } else { 0x00FF };
        let wval = if (a & 1) == 0 { u16::from(val) << 8 } else { u16::from(val) };
        match a {
            0x08_0000..=0x08_1FFF => self.0.mul_subx.write((a >> 1) & 3, wval, mask),
            0x08_4000..=0x08_5FFF => self.0.div_subx.write((a >> 1) & 15, wval, mask),
            0x0C_0000..=0x0C_FFFF => self.0.shareram[(a - 0x0C_0000) as usize] = val,
            0x18_0000..=0x18_FFFF => {
                write_u16_slice_byte(&mut self.0.ysprites_ram, (a - 0x18_0000) as usize, val)
            }
            0x1F_8000..=0x1F_BFFF => self.0.subx_ram[(a - 0x1F_8000) as usize] = val,
            0x1F_C000..=0x1F_FFFF => self.0.backupram[(a - 0x1F_C000) as usize] = val,
            _ => {}
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        let a = addr & 0x1F_FFFE;
        match a {
            0x08_0000..=0x08_1FFF => self.0.mul_subx.write((a >> 1) & 3, val, 0xFFFF),
            0x08_4000..=0x08_5FFF => self.0.div_subx.write((a >> 1) & 15, val, 0xFFFF),
            0x0C_0000..=0x0C_FFFF => {
                write_be_u16(&mut self.0.shareram, (a - 0x0C_0000) as usize, val)
            }
            0x18_0000..=0x18_FFFF => self.0.ysprites_ram[((a - 0x18_0000) >> 1) as usize] = val,
            0x1F_8000..=0x1F_BFFF => {
                write_be_u16(&mut self.0.subx_ram, (a - 0x1F_8000) as usize, val)
            }
            0x1F_C000..=0x1F_FFFF => {
                write_be_u16(&mut self.0.backupram, (a - 0x1F_C000) as usize, val)
            }
            _ => {}
        }
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        self.0.ipl_for(0x02)
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.ipl_for(0x02) != 0 { at } else { u64::MAX }
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        self.0.ack_for(0x02, level);
        None
    }
}

struct YBoardSubYBus<'a>(&'a mut YBoardState);

impl M68kBus for YBoardSubYBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let a = addr & 0x1F_FFFF;
        match a {
            0x00_0000..=0x03_FFFF => read_be_u8(&self.0.suby_rom, a as usize),
            0x08_0000..=0x08_1FFF => {
                let w = self.0.mul_suby.read((a >> 1) & 3);
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0x08_4000..=0x08_5FFF => {
                let w = self.0.div_suby.read((a >> 1) & 7);
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0x0C_0000..=0x0C_FFFF => self.0.shareram[(a - 0x0C_0000) as usize],
            0x18_0000..=0x18_7FFF => {
                read_u16_slice_byte(&self.0.rotate.rotateram, (a & 0x07FF) as usize)
            }
            0x18_8000..=0x18_FFFF => {
                read_u16_slice_byte(&self.0.bsprites_ram, (a & 0x0FFF) as usize)
            }
            0x19_0000..=0x19_7FFF => {
                read_u16_slice_byte(&self.0.palette.raw, (a & 0x3FFF) as usize)
            }
            0x19_8000..=0x19_FFFF => {
                self.0.rotate.swap_buffer();
                0xFF
            }
            0x1F_0000..=0x1F_FFFF => self.0.suby_ram[(a - 0x1F_0000) as usize],
            _ => 0xFF,
        }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        let a = addr & 0x1F_FFFE;
        match a {
            0x00_0000..=0x03_FFFF => read_be_u16(&self.0.suby_rom, a as usize),
            0x08_0000..=0x08_1FFF => self.0.mul_suby.read((a >> 1) & 3),
            0x08_4000..=0x08_5FFF => self.0.div_suby.read((a >> 1) & 7),
            0x0C_0000..=0x0C_FFFF => read_be_u16(&self.0.shareram, (a - 0x0C_0000) as usize),
            0x18_0000..=0x18_7FFF => self.0.rotate.rotateram[((a & 0x07FF) >> 1) as usize],
            0x18_8000..=0x18_FFFF => self.0.bsprites_ram[((a & 0x0FFF) >> 1) as usize],
            0x19_0000..=0x19_7FFF => self.0.palette.read_word(((a & 0x3FFF) >> 1) as usize),
            0x19_8000..=0x19_FFFF => {
                self.0.rotate.swap_buffer();
                0xFFFF
            }
            0x1F_0000..=0x1F_FFFF => read_be_u16(&self.0.suby_ram, (a - 0x1F_0000) as usize),
            _ => 0xFFFF,
        }
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let a = addr & 0x1F_FFFF;
        let mask = if (a & 1) == 0 { 0xFF00 } else { 0x00FF };
        let wval = if (a & 1) == 0 { u16::from(val) << 8 } else { u16::from(val) };
        match a {
            0x08_0000..=0x08_1FFF => self.0.mul_suby.write((a >> 1) & 3, wval, mask),
            0x08_4000..=0x08_5FFF => self.0.div_suby.write((a >> 1) & 15, wval, mask),
            0x0C_0000..=0x0C_FFFF => self.0.shareram[(a - 0x0C_0000) as usize] = val,
            0x18_0000..=0x18_7FFF => {
                write_u16_slice_byte(&mut self.0.rotate.rotateram, (a & 0x07FF) as usize, val)
            }
            0x18_8000..=0x18_FFFF => {
                write_u16_slice_byte(&mut self.0.bsprites_ram, (a & 0x0FFF) as usize, val)
            }
            0x19_0000..=0x19_7FFF => {
                self.0.palette.write_word(((a & 0x3FFF) >> 1) as usize, wval, mask)
            }
            0x1F_0000..=0x1F_FFFF => self.0.suby_ram[(a - 0x1F_0000) as usize] = val,
            _ => {}
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        let a = addr & 0x1F_FFFE;
        match a {
            0x08_0000..=0x08_1FFF => self.0.mul_suby.write((a >> 1) & 3, val, 0xFFFF),
            0x08_4000..=0x08_5FFF => self.0.div_suby.write((a >> 1) & 15, val, 0xFFFF),
            0x0C_0000..=0x0C_FFFF => {
                write_be_u16(&mut self.0.shareram, (a - 0x0C_0000) as usize, val)
            }
            0x18_0000..=0x18_7FFF => self.0.rotate.rotateram[((a & 0x07FF) >> 1) as usize] = val,
            0x18_8000..=0x18_FFFF => self.0.bsprites_ram[((a & 0x0FFF) >> 1) as usize] = val,
            0x19_0000..=0x19_7FFF => {
                self.0.palette.write_word(((a & 0x3FFF) >> 1) as usize, val, 0xFFFF)
            }
            0x1F_0000..=0x1F_FFFF => {
                write_be_u16(&mut self.0.suby_ram, (a - 0x1F_0000) as usize, val)
            }
            _ => {}
        }
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        self.0.ipl_for(0x04)
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.ipl_for(0x04) != 0 { at } else { u64::MAX }
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        self.0.ack_for(0x04, level);
        None
    }
}

struct YBoardZ80Bus<'a>(&'a mut YBoardState);

impl Z80Bus for YBoardZ80Bus<'_> {
    fn read(&mut self, addr: u16, at: u64) -> u8 {
        match addr {
            0x0000..=0xEFFF => read_be_u8(&self.0.sound_rom, usize::from(addr)),
            0xF000..=0xF7FF => {
                self.0.catch_up_sound(at);
                self.0.pcm.read_ram((addr & 0xFF) as u8)
            }
            0xF800..=0xFFFF => self.0.sound_ram[usize::from(addr & 0x7FF)],
        }
    }

    fn write(&mut self, addr: u16, val: u8, at: u64) {
        match addr {
            0xF000..=0xF7FF => {
                self.0.catch_up_sound(at);
                self.0.pcm.write_ram((addr & 0xFF) as u8, val);
            }
            0xF800..=0xFFFF => self.0.sound_ram[usize::from(addr & 0x7FF)] = val,
            _ => {}
        }
    }

    fn input(&mut self, port: u16, at: u64) -> u8 {
        let p = (port & 0xFF) as u8;
        if p <= 0x3F {
            self.0.catch_up_sound(at);
            self.0.ym2151.read_port(p & 1)
        } else if (0x40..=0x7F).contains(&p) {
            self.0.sound_latch
        } else {
            0xFF
        }
    }

    fn output(&mut self, port: u16, val: u8, at: u64) -> u32 {
        let p = (port & 0xFF) as u8;
        if p <= 0x3F {
            self.0.catch_up_sound(at);
            self.0.ym2151.write_port(p & 1, val);
        }
        0
    }

    fn int(&mut self, at: u64) -> bool {
        self.0.catch_up_sound(at);
        self.0.ym2151.irq()
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        at.saturating_add(64)
    }

    fn nmi(&mut self, _at: u64) -> bool {
        if self.0.z80_nmi_edge {
            self.0.z80_nmi_edge = false;
            true
        } else {
            false
        }
    }

    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.0.z80_nmi_edge { at } else { u64::MAX }
    }
}

struct SegaYBoard {
    desc: &'static RomSetDesc,
    maincpu: M68kCpu,
    subx: M68kCpu,
    suby: M68kCpu,
    soundcpu: Z80Cpu,
    state: YBoardState,
    mixer: AudioMixer,
    y_bitmap_512: Vec<u16>,
    pen_buf: Vec<u16>,
    pri_buf: Vec<u8>,
    spr_buf: Vec<u16>,
    rgba: Vec<u8>,
}

impl SegaYBoard {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let desc = rom_set.desc;
        let meta = find_game_meta(desc.shortname).copied().unwrap_or(SegaGameMeta {
            shortname: desc.shortname,
            machine: "yboard",
            input: "pdrift",
            init: "init_pdrift",
            source_driver: "segaybd",
        });
        let roms = unpack_set_roms(rom_set, find_rom_layout(desc.shortname));
        Self::from_parts(desc, meta, roms, config)
    }

    fn from_parts(
        desc: &'static RomSetDesc,
        meta: SegaGameMeta,
        roms: BTreeMap<String, Vec<u8>>,
        config: &DriverConfig,
    ) -> Result<Self, String> {
        let input_kind = match meta.input {
            "gforce2" => YBoardInputKind::GalaxyForce2,
            "gloc" => YBoardInputKind::Gloc,
            "glocr360" => YBoardInputKind::GlocR360,
            "rchase" => YBoardInputKind::RailChase,
            "strkfgtr" => YBoardInputKind::StrikeFighter,
            _ => YBoardInputKind::PowerDrift,
        };

        let main_rom = take_region(&roms, "", "maincpu");
        let subx_rom = take_region(&roms, "", "subx");
        let suby_rom = take_region(&roms, "", "suby");
        let sound_rom = take_region(&roms, "", "soundcpu");
        let bsprites_rom = take_region(&roms, "", "bsprites");
        let ysprites_rom = take_region(&roms, "", "ysprites");
        let pcm_rom = take_region(&roms, "", "pcm");

        let bsprites_cfg = SpriteConfig { xorigin: 184, yorigin: 0, ..SpriteConfig::default() };

        let state = YBoardState {
            input_kind,
            main_rom,
            subx_rom,
            suby_rom,
            sound_rom,
            bsprites_rom,
            ysprites_rom,
            pcm_rom,
            shareram: vec![0; 0x10000],
            main_ram: vec![0; 0x10000],
            subx_ram: vec![0; 0x4000],
            backupram: vec![0; 0x4000],
            suby_ram: vec![0; 0x10000],
            sound_ram: vec![0; 0x800],
            ysprites_ram: vec![0; 0x8000],
            bsprites_ram: vec![0; 0x800],
            rotate: YBoardRotate::new(0x000),
            palette: SegaPalette::new(8192, PaletteMode::Standard),
            bsprites_cfg,
            display_enable: true,
            mul_main: Math315_5248::default(),
            mul_subx: Math315_5248::default(),
            mul_suby: Math315_5248::default(),
            div_main: Div315_5249::default(),
            div_subx: Div315_5249::default(),
            div_suby: Div315_5249::default(),
            io: Io315_5296::new(),
            adc: Msm6253::default(),
            misc_io_data: 0,
            timer_irq_mask: 0,
            vblank_irq_mask: 0,
            subx_reset_held: false,
            subx_reset_edge: false,
            suby_reset_held: false,
            suby_reset_edge: false,
            sound_reset_held: false,
            sound_reset_edge: false,
            sound_latch: 0,
            sound_mute: false,
            z80_nmi_edge: false,
            gear_high: false,
            prev_gear_btn: false,
            ym2151: Ym2151::new(),
            // Y-Board uses BANK_12M | BANK_MASKF8 (shift = 13, mask = 0xF8 -> up to 2 MiB PCM)
            pcm: SegaPcm::new(BankConfig::new(13, 0xF8)),
            ym_cycle: 0,
            pcm_cycle: 0,
            render_audio_now: false,
            ym_buf: Vec::with_capacity(4096),
            pcm_buf: Vec::with_capacity(4096),
            input: FrameInput::default(),
            driver_cfg: *config,
        };

        let mut board = Self {
            desc,
            maincpu: M68kCpu::new(),
            subx: M68kCpu::new(),
            suby: M68kCpu::new(),
            soundcpu: crate::z80::power_on(),
            state,
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            y_bitmap_512: vec![0xFFFF; 512 * 512],
            pen_buf: vec![0; PIXELS],
            pri_buf: vec![0; PIXELS],
            spr_buf: vec![0xFFFF; PIXELS],
            rgba: vec![0; PIXELS * 4],
        };
        board.reset();
        Ok(board)
    }

    fn render_video(&mut self) {
        if !self.state.display_enable {
            for px in self.rgba.as_chunks_mut::<4>().0 {
                *px = [0, 0, 0, 255];
            }
            return;
        }

        self.y_bitmap_512.fill(0xFFFF);
        render_yboard_sprites_512(
            &self.state.ysprites_ram,
            &self.state.ysprites_rom,
            &self.state.rotate.buffer,
            &mut self.y_bitmap_512,
        );

        render_sprites_s16b(
            &mut self.state.bsprites_ram,
            &self.state.bsprites_rom,
            &self.state.bsprites_cfg,
            SCREEN_W,
            SCREEN_H,
            &mut self.spr_buf,
        );

        self.state.rotate.draw(
            SCREEN_W,
            SCREEN_H,
            &self.y_bitmap_512,
            &mut self.pen_buf,
            &mut self.pri_buf,
        );

        let norm_pal: &[[u8; 4]; 8192] = self.state.palette.normal.as_slice().try_into().unwrap();
        let eff_pal: &[[u8; 4]; 8192] = self.state.palette.effect.as_slice().try_into().unwrap();
        let dst_pixels = self.rgba.as_chunks_mut::<4>().0;
        for (dst, (&pen, (&pri, &pix))) in dst_pixels
            .iter_mut()
            .zip(self.pen_buf.iter().zip(self.pri_buf.iter().zip(self.spr_buf.iter())))
        {
            if pix != 0xFFFF {
                let priority = ((pix >> 11) & 0x1E) as u8;
                if priority < (pri & 0x1F) {
                    if (pix & 0x0F) == 0x0E {
                        *dst = eff_pal[usize::from(pen) & 0x1FFF];
                    } else {
                        *dst = norm_pal[usize::from(0x800 | (pix & 0x7FF))];
                    }
                    continue;
                }
            }
            *dst = norm_pal[usize::from(pen) & 0x1FFF];
        }
    }
}

impl ArcadeDriver for SegaYBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Sega Y-Board (3x68000 @ 12.5 MHz + Z80 @ 4.03 MHz, YM2151 + SegaPCM)".to_string()
    }

    fn reset(&mut self) {
        self.state.reset();
        self.mixer.reset();
        {
            let mut bus = YBoardMainBus(&mut self.state);
            self.maincpu.reset(&mut bus);
        }
        {
            let mut bus = YBoardSubXBus(&mut self.state);
            self.subx.reset(&mut bus);
        }
        {
            let mut bus = YBoardSubYBus(&mut self.state);
            self.suby.reset(&mut bus);
        }
        let cycles = self.soundcpu.cycles();
        self.soundcpu = crate::z80::power_on();
        self.soundcpu.set_cycles(cycles);
        self.state.ym_cycle = self.soundcpu.cycles();
        self.state.pcm_cycle = self.soundcpu.cycles();
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.state.driver_cfg = *config;
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.input = *input;
        let gear_btn = input.pads[0].has(ArcadePad::BTN3)
            || input.pads[0].has(ArcadePad::BTN5)
            || input.pads[0].has(ArcadePad::BTN6);
        if gear_btn && !self.state.prev_gear_btn {
            self.state.gear_high = !self.state.gear_high;
        }
        self.state.prev_gear_btn = gear_btn;

        self.state.render_audio_now = render_audio;
        self.state.ym_buf.clear();
        self.state.pcm_buf.clear();

        // Three 68000s at 12.5 MHz and a Z80 at 32.2159 MHz / 8, at 60 Hz.

        let (main_start, main_end) = crate::frame::bounds_rate(
            self.maincpu.cycles(),
            12_500_000 * u64::from(self.state.driver_cfg.cpu_speed_percent.clamp(25, 400)) / 100,
            60,
            1,
        );
        let main_len = main_end - (main_start + 1) as u64;
        let (subx_start, subx_end) =
            crate::frame::bounds_rate(self.subx.cycles(), 12_500_000, 60, 1);
        let subx_len = subx_end - (subx_start + 1) as u64;
        let (suby_start, suby_end) =
            crate::frame::bounds_rate(self.suby.cycles(), 12_500_000, 60, 1);
        let suby_len = suby_end - (suby_start + 1) as u64;
        let (z80_start, z80_end) =
            crate::frame::bounds_rate(self.soundcpu.cycles(), 32_215_900, 480, 1);
        let z80_len = z80_end - (z80_start + 1) as u64;

        // A frame starts at VBLANK, line 224 (`crate::frame`).
        for i in 0..SCANLINES_PER_FRAME {
            let line = (224 + i) % SCANLINES_PER_FRAME;
            match line {
                170 => {
                    self.state.timer_irq_mask = 0x07;
                    self.maincpu.invalidate_irq_cache();
                    self.subx.invalidate_irq_cache();
                    self.suby.invalidate_irq_cache();
                }
                171 => {
                    self.state.timer_irq_mask = 0;
                }
                223 => {
                    self.state.vblank_irq_mask = 0x07;
                    self.maincpu.invalidate_irq_cache();
                    self.subx.invalidate_irq_cache();
                    self.suby.invalidate_irq_cache();
                }
                224 => {
                    self.state.vblank_irq_mask = 0;
                }
                _ => {}
            }

            let last = i + 1 == SCANLINES_PER_FRAME;
            let part = |n: u64| n * u64::from(i + 1) / u64::from(SCANLINES_PER_FRAME);
            let main_tgt =
                if last { main_end } else { crate::frame::at(main_start, part(main_len)) };
            let subx_tgt =
                if last { subx_end } else { crate::frame::at(subx_start, part(subx_len)) };
            let suby_tgt =
                if last { suby_end } else { crate::frame::at(suby_start, part(suby_len)) };
            let z80_tgt = if last { z80_end } else { crate::frame::at(z80_start, part(z80_len)) };

            {
                let mut bus = YBoardMainBus(&mut self.state);
                self.maincpu.run(&mut bus, main_tgt);
            }

            if self.state.subx_reset_edge {
                self.state.subx_reset_edge = false;
                let mut bus = YBoardSubXBus(&mut self.state);
                self.subx.reset(&mut bus);
            }
            if !self.state.subx_reset_held {
                let mut bus = YBoardSubXBus(&mut self.state);
                self.subx.run(&mut bus, subx_tgt);
            } else {
                self.subx.set_cycles(subx_tgt);
            }

            if self.state.suby_reset_edge {
                self.state.suby_reset_edge = false;
                let mut bus = YBoardSubYBus(&mut self.state);
                self.suby.reset(&mut bus);
            }
            if !self.state.suby_reset_held {
                let mut bus = YBoardSubYBus(&mut self.state);
                self.suby.run(&mut bus, suby_tgt);
            } else {
                self.suby.set_cycles(suby_tgt);
            }

            if self.state.sound_reset_edge {
                self.state.sound_reset_edge = false;
                self.soundcpu.reset();
                self.state.z80_nmi_edge = false;
                self.state.ym_cycle = self.soundcpu.cycles();
                self.state.pcm_cycle = self.soundcpu.cycles();
            }
            if !self.state.sound_reset_held {
                let mut zbus = YBoardZ80Bus(&mut self.state);
                self.soundcpu.run(&mut zbus, z80_tgt);
                self.state.catch_up_sound(self.soundcpu.cycles());
            } else {
                self.state.catch_up_sound(z80_tgt);
            }
        }

        if render_video {
            self.render_video();
        }
        if render_audio {
            self.mixer.begin_frame(AUDIO_FRAMES_PER_VIDEO_FRAME);
            self.mixer.mix_resampled_stereo(&self.state.ym_buf, 110);
            self.mixer.mix_resampled_stereo(&self.state.pcm_buf, 200);
            self.mixer.finish_frame(false);
        }
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SCREEN_W as u32, height: SCREEN_H as u32, rgba: &self.rgba }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.state.backupram)
    }

    fn load_nvram(&mut self, data: &[u8]) {
        let n = data.len().min(self.state.backupram.len());
        self.state.backupram[..n].copy_from_slice(&data[..n]);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.state.main_ram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SYBD", 2, |io, ver| {
            self.maincpu.state(io);
            self.subx.state(io);
            self.suby.state(io);
            self.soundcpu.state(io);
            self.state.shareram.state(io);
            self.state.main_ram.state(io);
            self.state.subx_ram.state(io);
            self.state.backupram.state(io);
            self.state.suby_ram.state(io);
            self.state.sound_ram.state(io);
            self.state.ysprites_ram.state(io);
            self.state.bsprites_ram.state(io);
            self.state.rotate.state(io);
            self.state.palette.state(io);
            self.state.bsprites_cfg.state(io);
            self.state.display_enable.state(io);
            self.state.mul_main.state(io);
            self.state.mul_subx.state(io);
            self.state.mul_suby.state(io);
            self.state.div_main.state(io);
            self.state.div_subx.state(io);
            self.state.div_suby.state(io);
            self.state.io.state(io);
            self.state.adc.state(io);
            self.state.misc_io_data.state(io);
            if ver == 1 {
                let mut t = self.state.timer_irq_mask != 0;
                let mut v = self.state.vblank_irq_mask != 0;
                t.state(io);
                v.state(io);
                if io.loading() {
                    self.state.timer_irq_mask = if t { 0x07 } else { 0 };
                    self.state.vblank_irq_mask = if v { 0x07 } else { 0 };
                }
            } else {
                self.state.timer_irq_mask.state(io);
                self.state.vblank_irq_mask.state(io);
            }
            self.state.subx_reset_held.state(io);
            self.state.subx_reset_edge.state(io);
            self.state.suby_reset_held.state(io);
            self.state.suby_reset_edge.state(io);
            self.state.sound_reset_held.state(io);
            self.state.sound_reset_edge.state(io);
            self.state.sound_latch.state(io);
            self.state.sound_mute.state(io);
            self.state.z80_nmi_edge.state(io);
            self.state.gear_high.state(io);
            self.state.prev_gear_btn.state(io);
            self.state.ym2151.state(io);
            self.state.pcm.state(io);
            self.state.ym_cycle.state(io);
            self.state.pcm_cycle.state(io);
            self.mixer.state(io);
        });
    }
}

/// Creates a Sega Y-Board driver.
pub fn create_yboard(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(SegaYBoard::new(rom_set, config)?))
}

// ===========================================================================
// Unit Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use cab_rom::{Orientation, ScreenSpec};

    static SYNTH_HANGON: RomSetDesc = RomSetDesc {
        shortname: "synth_hangon",
        parent: None,
        bios: None,
        description: "Synthetic Hang-On Test",
        year: "1985",
        manufacturer: "Sega",
        driver_id: "sega_hangon",
        screen: ScreenSpec {
            width: 320,
            height: 224,
            refresh_hz: 60.054,
            orientation: Orientation::Horizontal,
        },
        players: 1,
        buttons: 2,
        uses_pointer: false,
        uses_analog: true,
        regions: &[],
    };

    static SYNTH_OUTRUN: RomSetDesc = RomSetDesc {
        shortname: "synth_outrun",
        parent: None,
        bios: None,
        description: "Synthetic OutRun Test",
        year: "1986",
        manufacturer: "Sega",
        driver_id: "sega_outrun",
        screen: ScreenSpec {
            width: 320,
            height: 224,
            refresh_hz: 60.054,
            orientation: Orientation::Horizontal,
        },
        players: 1,
        buttons: 3,
        uses_pointer: false,
        uses_analog: true,
        regions: &[],
    };

    static SYNTH_XBOARD: RomSetDesc = RomSetDesc {
        shortname: "synth_xboard",
        parent: None,
        bios: None,
        description: "Synthetic X-Board Test",
        year: "1987",
        manufacturer: "Sega",
        driver_id: "sega_xboard",
        screen: ScreenSpec {
            width: 320,
            height: 224,
            refresh_hz: 59.637,
            orientation: Orientation::Horizontal,
        },
        players: 1,
        buttons: 3,
        uses_pointer: false,
        uses_analog: true,
        regions: &[],
    };

    static SYNTH_YBOARD: RomSetDesc = RomSetDesc {
        shortname: "synth_yboard",
        parent: None,
        bios: None,
        description: "Synthetic Y-Board Test",
        year: "1988",
        manufacturer: "Sega",
        driver_id: "sega_yboard",
        screen: ScreenSpec {
            width: 320,
            height: 224,
            refresh_hz: 60.0,
            orientation: Orientation::Horizontal,
        },
        players: 1,
        buttons: 3,
        uses_pointer: false,
        uses_analog: true,
        regions: &[],
    };

    fn make_m68k_idle_rom(size: usize, sp: u32) -> Vec<u8> {
        let mut rom = vec![0u8; size];
        rom[0..4].copy_from_slice(&sp.to_be_bytes());
        rom[4..8].copy_from_slice(&0x0000_0100u32.to_be_bytes());
        // 0x0100: BRA.S -2 (0x60FE) infinite loop
        rom[0x100] = 0x60;
        rom[0x101] = 0xFE;
        rom
    }

    fn make_z80_halt_rom(size: usize) -> Vec<u8> {
        let mut rom = vec![0u8; size];
        rom[0] = 0x76; // HALT
        rom[0x66] = 0xED; // RETN at NMI vector
        rom[0x67] = 0x45;
        rom
    }

    #[test]
    fn adc0804_and_msm6253_and_cxd1095_behave_accurately() {
        let mut adc = Adc0804::new(100);
        assert_eq!(adc.intr_r(0), 1);
        adc.write(10, 0xA5);
        assert_eq!(adc.intr_r(50), 1);
        assert_eq!(adc.intr_r(110), 0);
        assert_eq!(adc.read(110), 0xA5);
        assert_eq!(adc.intr_r(111), 1);

        let mut msm = Msm6253::default();
        msm.address_w(0b1010_0101);
        let mut out = 0u8;
        for _ in 0..8 {
            out = (out << 1) | ((msm.d7_r() >> 7) & 1);
        }
        assert_eq!(out, 0b1010_0101);

        let mut cxd = Cxd1095::new();
        // Port A input, Port C output: bits 0..1=11 (PA in), 2..3=11 (PB in), 4..5=00 (PC out), 6..7=00 (PD out)
        let mut pc_written = 0u8;
        cxd.write(6, 0x0F, |_, _| {});
        assert_eq!(cxd.read(0, |_| 0x5A), 0x5A);
        cxd.write(2, 0xC3, |p, v| {
            if p == 2 {
                pc_written = v;
            }
        });
        assert_eq!(pc_written, 0xC3);
    }

    #[test]
    fn i8255_mode2_port_c_reports_obf_without_spurious_ibf_bits() {
        let mut ppi = I8255::new();
        // Configure Group A Mode 2, Port B output, Port C lower output (0xC0).
        ppi.write(3, 0xC0, |_| {}, |_| {}, |_| {});
        // /OBF (bit 7) starts high; INTE1/IBF/INTE2 (bits 6..4) and INTR (bit 3) must be 0
        // even when external Port C lines float high (0xFF).
        assert_eq!(ppi.read(2, || 0xFF, || 0xFF, || 0xFF), 0x80);

        // Writing Port A pulls /OBF low.
        let mut pc_out = 0xFF;
        ppi.write(0, 0x96, |_| {}, |_| {}, |pc| pc_out = pc);
        assert_eq!(pc_out & 0x80, 0x00);
        assert_eq!(ppi.read(2, || 0xFF, || 0xFF, || 0xFF), 0x00);

        // Sound CPU read pulses /ACK, restoring /OBF high without setting INTR when INTE1=0.
        let pc_after_ack = ppi.ack_a();
        assert_eq!(pc_after_ack & 0x88, 0x80);
        assert_eq!(ppi.read(2, || 0xFF, || 0xFF, || 0xFF), 0x80);
    }

    #[test]
    fn analog_input_maps_both_axes_and_digital() {
        assert_eq!(analog_centered(0, false, false, 0x20, 0xE0, false), 0x80);
        assert_eq!(analog_centered(0, true, false, 0x20, 0xE0, false), 0x20);
        assert_eq!(analog_centered(0, false, true, 0x20, 0xE0, false), 0xE0);
        assert_eq!(analog_centered(0, true, false, 0x20, 0xE0, true), 0xE0);
        assert_eq!(analog_centered(32767, false, false, 0x20, 0xE0, false), 0xE0);
        assert_eq!(analog_pedal(0, 0, false, 0x00, 0xFF), 0x00);
        assert_eq!(analog_pedal(0, 0, true, 0x00, 0xFF), 0xFF);
        assert_eq!(analog_pedal(128, 0, false, 0x00, 0xFF), 128);
        assert_eq!(analog_pedal(255, 0, false, 0xEF, 0x10), 0x10);
        assert_eq!(analog_pedal(0, 32767, false, 0x10, 0xEF), 0xEF);
        assert_eq!(analog_throttle(0, 0, 0, false, false, 0x00, 0xFF), 0x7F);
        assert_eq!(analog_throttle(0, 255, 0, false, false, 0x00, 0xFF), 0xFF);
        assert_eq!(analog_throttle(255, 0, 0, false, false, 0x00, 0xFF), 0x00);
        assert_eq!(analog_lightgun(false, 0.0, 0, 32767, false, false, true), 0x08);
        assert_eq!(analog_lightgun(false, 0.0, 0, -32767, false, false, true), 0xF8);
    }

    #[test]
    fn outrun_irq2_clears_on_acknowledge_so_adc_never_double_fires() {
        let cfg = DriverConfig::default();
        let mut regions = BTreeMap::new();
        regions.insert("maincpu".to_string(), make_m68k_idle_rom(0x40000, 0x0006_7FF0));
        regions.insert("subcpu".to_string(), make_m68k_idle_rom(0x40000, 0x0007_FF00));
        regions.insert("soundcpu".to_string(), make_z80_halt_rom(0x10000));
        regions.insert("gfx1".to_string(), vec![0u8; 0x18000]);
        regions.insert("sprites".to_string(), vec![0u8; 0x40000]);
        regions.insert("segaic16road".to_string(), vec![0u8; 0x10000]);
        regions.insert("pcm".to_string(), vec![0x80u8; 0x10000]);

        let outrun_meta = SegaGameMeta {
            shortname: "synth_outrun",
            machine: "outrun",
            input: "outrun",
            init: "init_outrun",
            source_driver: "segaorun",
        };
        let mut board =
            SegaOutRunBoard::from_parts(&SYNTH_OUTRUN, outrun_meta, regions, &cfg).unwrap();

        board.state.irq2_state = true;
        board.state.vblank_irq_state = true;
        board.state.sub_irq4 = true;
        {
            let mut mbus = OutRunMainBus(&mut board.state);
            assert_eq!(mbus.ipl(0), 6);
            mbus.acknowledge_interrupt(4, 0);
            assert!(!mbus.0.vblank_irq_state, "IRQ4 must clear on acknowledge");
            assert!(mbus.0.irq2_state, "acknowledging IRQ4 must preserve pending IRQ2");
            assert_eq!(mbus.ipl(0), 2);
            mbus.acknowledge_interrupt(2, 0);
            assert!(!mbus.0.irq2_state, "IRQ2 must clear on acknowledge to prevent double-firing");
            assert_eq!(mbus.ipl(0), 0);
        }
        {
            let mut sbus = OutRunSubBus(&mut board.state);
            assert_eq!(sbus.ipl(0), 4);
            sbus.acknowledge_interrupt(4, 0);
            assert!(!sbus.0.sub_irq4, "sub CPU IRQ4 must clear on acknowledge");
        }

        // Verify R2 trigger, BTN1, L2 trigger, and Left Stick map cleanly to OutRun ADC channels.
        let mut inp = FrameInput::default();
        inp.axes[0][0] = -32767;
        inp.triggers[0] = [128, 200];
        board.state.input = inp;
        board.state.adc_select = 0;
        assert_eq!(board.state.read_analog(), 0x20, "full left steering");
        board.state.adc_select = 1;
        assert_eq!(board.state.read_analog(), 200, "R2 analog trigger drives gas pedal");
        board.state.adc_select = 2;
        assert_eq!(board.state.read_analog(), 128, "L2 analog trigger drives brake pedal");
    }

    #[test]
    fn all_four_superscaler_boards_step_and_roundtrip_state() {
        let cfg = DriverConfig::default();
        let input = FrameInput::default();

        let make_roms = |prefix: &str| {
            let mut regions = BTreeMap::new();
            let k =
                |n: &str| if prefix.is_empty() { n.to_string() } else { format!("{prefix}:{n}") };
            regions.insert(k("maincpu"), make_m68k_idle_rom(0x40000, 0x0020_FF00));
            regions.insert(k("subcpu"), make_m68k_idle_rom(0x40000, 0x0007_FF00));
            regions.insert(k("subx"), make_m68k_idle_rom(0x40000, 0x001F_BFF0));
            regions.insert(k("suby"), make_m68k_idle_rom(0x40000, 0x001F_FFF0));
            regions.insert(k("soundcpu"), make_z80_halt_rom(0x10000));
            regions.insert(k("gfx1"), vec![0u8; 0x18000]);
            regions.insert(k("sprites"), vec![0u8; 0x40000]);
            regions.insert(k("bsprites"), vec![0u8; 0x20000]);
            regions.insert(k("ysprites"), vec![0u8; 0x80000]);
            regions.insert(k("sprites:zoom"), vec![0u8; 0x2000]);
            regions.insert(k("segaic16road"), vec![0u8; 0x10000]);
            regions.insert(k("pcm"), vec![0x80u8; 0x10000]);
            regions
        };

        let hangon_meta = SegaGameMeta {
            shortname: "synth_hangon",
            machine: "hangon",
            input: "hangon",
            init: "init_generic",
            source_driver: "segahang",
        };
        let outrun_meta = SegaGameMeta {
            shortname: "synth_outrun",
            machine: "outrun",
            input: "outrun",
            init: "init_outrun",
            source_driver: "segaorun",
        };
        let xboard_meta = SegaGameMeta {
            shortname: "synth_xboard",
            machine: "sega_xboard",
            input: "aburner2",
            init: "empty_init",
            source_driver: "segaxbd",
        };
        let yboard_meta = SegaGameMeta {
            shortname: "synth_yboard",
            machine: "yboard",
            input: "pdrift",
            init: "init_pdrift",
            source_driver: "segaybd",
        };

        let mut drivers: Vec<Box<dyn ArcadeDriver>> = vec![
            Box::new(
                SegaHangOnBoard::from_parts(&SYNTH_HANGON, hangon_meta, make_roms(""), &cfg)
                    .unwrap(),
            ),
            Box::new(
                SegaOutRunBoard::from_parts(&SYNTH_OUTRUN, outrun_meta, make_roms(""), &cfg)
                    .unwrap(),
            ),
            Box::new(
                SegaXBoard::from_parts(&SYNTH_XBOARD, xboard_meta, make_roms("mainpcb"), &cfg)
                    .unwrap(),
            ),
            Box::new(
                SegaYBoard::from_parts(&SYNTH_YBOARD, yboard_meta, make_roms(""), &cfg).unwrap(),
            ),
        ];

        for drv in &mut drivers {
            drv.step_frame(&input, true, true);
            assert_eq!(drv.video_frame().width, 320);
            assert_eq!(drv.video_frame().height, 224);
            assert_eq!(drv.video_frame().rgba.len(), 320 * 224 * 4);
            assert_eq!(drv.audio_samples().len(), AUDIO_FRAMES_PER_VIDEO_FRAME * 2);

            let mut save_io = StateIo::save();
            drv.state(&mut save_io);
            assert!(save_io.failed().is_none());
            let blob = save_io.into_bytes();

            drv.step_frame(&input, true, true);
            let frame_a = drv.video_frame().rgba.to_vec();
            let audio_a = drv.audio_samples().to_vec();

            let mut load_io = StateIo::load(blob);
            drv.state(&mut load_io);
            assert!(load_io.failed().is_none());

            drv.step_frame(&input, true, true);
            assert_eq!(drv.video_frame().rgba, frame_a.as_slice());
            assert_eq!(drv.audio_samples(), audio_a.as_slice());
        }
    }

    #[test]
    fn real_outrun_accelerates_steers_shifts_and_plays_audio() {
        let Some(dir) = std::env::var_os("CABEMU_TEST_ROMS_DIR") else {
            eprintln!("CABEMU_TEST_ROMS_DIR not set, skipping real OutRun driving test");
            return;
        };
        let path = std::path::PathBuf::from(dir).join("outrun.zip");
        if !path.exists() {
            eprintln!("outrun.zip not present, skipping real-ROM driving check");
            return;
        }
        let zip_bytes = std::fs::read(&path).unwrap();
        let catalog = crate::registry::all_rom_sets();
        let (desc, _) = cab_rom::identify_bytes(&zip_bytes, Some("outrun.zip"), &catalog).unwrap();
        let src = cab_rom::DirRomSource::new(path.parent().unwrap());
        let loaded = cab_rom::load_rom_set(desc, &zip_bytes, &src).unwrap();
        let mut board = SegaOutRunBoard::new(&loaded, &DriverConfig::default()).unwrap();

        let read_row = |b: &SegaOutRunBoard, row: usize| -> String {
            let mut s = String::new();
            for col in 24..64usize {
                let ch = (b.state.tilemap.textram[row * 64 + col] & 0xFF) as u8;
                s.push(if (0x20..=0x7E).contains(&ch) { ch as char } else { ' ' });
            }
            s.trim_end().to_string()
        };

        let blank = FrameInput::default();
        for _ in 0..360 {
            board.step_frame(&blank, false, false);
        }

        // Insert Coin and press Start to enter Music Select (radio dial).
        let mut coin = FrameInput::default();
        coin.pads[0] = ArcadePad(ArcadePad::COIN);
        for _ in 0..10 {
            board.step_frame(&coin, false, false);
        }
        for _ in 0..20 {
            board.step_frame(&blank, false, false);
        }
        let mut start = FrameInput::default();
        start.pads[0] = ArcadePad(ArcadePad::START);
        for _ in 0..10 {
            board.step_frame(&start, false, false);
        }
        for _ in 0..45 {
            board.step_frame(&blank, false, false);
        }
        // Verify Left Stick X steering changes the rendered radio dial on Music Select
        // (OutRun draws the radio hand, needle, and track title in sprites/tilemap).
        let mut steer_left = FrameInput::default();
        steer_left.axes[0][0] = -32767;
        for f in 0..25 {
            board.step_frame(&steer_left, f == 24, false);
        }
        let fb_music_left = board.video_frame().rgba.to_vec();
        let mut steer_right = FrameInput::default();
        steer_right.axes[0][0] = 32767;
        for f in 0..25 {
            board.step_frame(&steer_right, f == 24, false);
        }
        let fb_music_right = board.video_frame().rgba.to_vec();
        let music_diff_px = fb_music_left
            .as_chunks::<4>()
            .0
            .iter()
            .zip(fb_music_right.as_chunks::<4>().0.iter())
            .filter(|(a, b)| a != b)
            .count();
        eprintln!("OutRun Music Select Left vs Right steer pixel diff: {music_diff_px}");
        assert!(
            music_diff_px > 500,
            "Left Stick X steering should move OutRun's radio dial (diff={music_diff_px} px)"
        );

        // Hold R2 analog trigger (gas = 255) to confirm music and accelerate off the grid.
        let mut gas_r2 = FrameInput::default();
        gas_r2.triggers[0] = [0, 255];
        let mut max_audio_peak = 0i32;
        for f in 0..420 {
            let want_audio = f >= 360;
            board.step_frame(&gas_r2, false, want_audio);
            if want_audio {
                for &s in board.audio_samples() {
                    max_audio_peak = max_audio_peak.max(i32::from(s).abs());
                }
            }
        }
        let row2_low = read_row(&board, 2);
        let row25_low = read_row(&board, 25);
        let row26_low = read_row(&board, 26);
        eprintln!(
            "OutRun R2 gas (Low gear): R02='{row2_low}' R25='{row25_low}' R26='{row26_low}' audio_peak={max_audio_peak}"
        );
        assert!(
            max_audio_peak > 500,
            "OutRun gameplay audio should be active (peak={max_audio_peak})"
        );
        assert!(
            !row25_low.starts_with("     `tuv"),
            "OutRun speedometer should accelerate off 0 km/h (R25='{row25_low}')"
        );

        // Shift to High gear (R1 / BTN6 rising edge) while keeping R2 gas held.
        let mut shift_and_gas = gas_r2;
        shift_and_gas.pads[0] = ArcadePad(ArcadePad::BTN6);
        for _ in 0..6 {
            board.step_frame(&shift_and_gas, false, false);
        }
        assert!(board.state.gear_high, "R1/BTN6 should toggle OutRun into High gear");
        for _ in 0..180 {
            board.step_frame(&gas_r2, false, false);
        }
        let row2_high = read_row(&board, 2);
        let row25_high = read_row(&board, 25);
        let row26_high = read_row(&board, 26);
        eprintln!(
            "OutRun High gear + R2 gas: R02='{row2_high}' R25='{row25_high}' R26='{row26_high}'"
        );
        assert_ne!(
            row2_low, row2_high,
            "OutRun score/distance should continue advancing in High gear"
        );

        // Verify L2 brake + Left Stick X steering decelerate cleanly.
        let mut brake_left = FrameInput::default();
        brake_left.axes[0][0] = -32767;
        brake_left.triggers[0] = [255, 0];
        for _ in 0..90 {
            board.step_frame(&brake_left, false, false);
        }
        let row25_braked = read_row(&board, 25);
        eprintln!("OutRun after L2 brake + Left steer: R25='{row25_braked}'");
        assert_ne!(row25_high, row25_braked, "L2 brake should decelerate the Ferrari");
    }

    #[test]
    fn real_hangon_and_chasehq_spot_check() {
        let Some(dir_os) = std::env::var_os("CABEMU_TEST_ROMS_DIR") else {
            eprintln!("CABEMU_TEST_ROMS_DIR not set, skipping hangon/chasehq spot-check");
            return;
        };
        let dir = std::path::PathBuf::from(dir_os);
        if !dir.exists() {
            eprintln!("CABEMU_TEST_ROMS_DIR does not exist, skipping hangon/chasehq spot-check");
            return;
        }
        let catalog = crate::registry::all_rom_sets();
        let src = cab_rom::DirRomSource::new(&dir);

        for name in ["hangon.zip", "chasehq.zip"] {
            let path = dir.join(name);
            if !path.exists() {
                eprintln!("{name} not present, skipping");
                continue;
            }
            let zip_bytes = std::fs::read(&path).unwrap();
            let (desc, _) = cab_rom::identify_bytes(&zip_bytes, Some(name), &catalog).unwrap();
            let loaded = cab_rom::load_rom_set(desc, &zip_bytes, &src).unwrap();
            let mut drv =
                crate::registry::create_driver(&loaded, &DriverConfig::default()).unwrap();

            let blank = FrameInput::default();
            for _ in 0..240 {
                drv.step_frame(&blank, false, false);
            }
            let mut coin = FrameInput::default();
            coin.pads[0] = ArcadePad(ArcadePad::COIN);
            for _ in 0..8 {
                drv.step_frame(&coin, false, false);
            }
            for _ in 0..20 {
                drv.step_frame(&blank, false, false);
            }
            let mut start = FrameInput::default();
            start.pads[0] = ArcadePad(ArcadePad::START);
            for _ in 0..8 {
                drv.step_frame(&start, false, false);
            }
            let mut gas_r2 = FrameInput::default();
            gas_r2.triggers[0] = [0, 255];
            let mut peak = 0i32;
            for f in 0..240 {
                let want_v = f == 239;
                let want_a = f >= 180;
                drv.step_frame(&gas_r2, want_v, want_a);
                if want_a {
                    for &s in drv.audio_samples() {
                        peak = peak.max(i32::from(s).abs());
                    }
                }
            }
            let non_black = drv
                .video_frame()
                .rgba
                .as_chunks::<4>()
                .0
                .iter()
                .filter(|px| px[0] > 8 || px[1] > 8 || px[2] > 8)
                .count();
            eprintln!("Spot-check {name}: non_black={non_black} audio_peak={peak}");
            assert!(non_black > 1000, "{name} should render gameplay pixels");
            assert!(peak > 200, "{name} should produce active gameplay audio");
        }
    }
}
