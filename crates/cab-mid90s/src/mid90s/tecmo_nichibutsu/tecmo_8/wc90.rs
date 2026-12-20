//! Tecmo World Cup '90 (`wc90`), Pac-Man on WC90 hardware (`pac90`), and
//! Euro League / WC90 bootlegs (`wc90b`, `eurogael`) arcade board drivers.
//!
//! Hardware overview (from audited MAME `mame0289` BSD-3-Clause `src/mame/tecmo/wc90.cpp`,
//! `src/mame/tecmo/wc90b.cpp`, and `src/mame/shared/tecmo_spr.cpp`):
//! - `wc90` (`twcup90`, `twcup90a`, `twcup90b`, `twcup90c`, `twcup90t`, `pac90`):
//!   - 3x Z80 (`maincpu` @ 8 MHz, `sub` @ 8 MHz, `audiocpu` @ 4 MHz).
//!   - Sound: Yamaha YM2608 (OPNA) @ 8 MHz (6-channel 4-op FM + 3-channel SSG + Delta-T ADPCM-B
//!     from `ymsnd` ROM, with Timer A/B IRQ to `audiocpu` and NMI soundlatch).
//!   - Video: `256 x 224` visible (`y = 16..240` at `59.17 Hz`), 1024-color big-endian `xBRG_444`
//!     palette, 3 scrolled tilemaps (BG/FG 16x16 + TX 8x8), and Tecmo chained sprites with
//!     per-layer priority masking.
//! - `wc90b` (`twcup90b1`, `twcup90ba`, `twcup90b3`, `twcup90b2`, `twcup90bb`, `eurogael`):
//!   - 3x Z80 (`maincpu` and `sub` @ `7.159 MHz` or `8 MHz`, `audiocpu` @ `5 MHz`).
//!   - Sound: dual Yamaha YM2203 (OPN) + OKI MSM5205 (`S96_4B`, `4 kHz` 4-bit ADPCM via NMI).
//!   - Video: `256 x 224` visible (`60 Hz`), 1024-color big-endian palette (`xBGR_444` on standard
//!     bootlegs, `xBRG_444` on `eurogael`), planar 4bpp tile/char/sprite ROMs with transparent pen
//!     `15` and two sprite priority passes.
#![forbid(unsafe_code)]

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{DOUBLE, MSM5205, YM2203_FM, YM2203_SSG, half, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_msm5205::{BitWidth, Msm5205};
use forge_state::{StateIo, Stateful};
use forge_ym2149::Ym2149;
use forge_ym2203::Ym2203;
use forge_ym2612::Ym2612;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{self, DcBlocker, DecodedGfx, SoundLatch, draw_tile};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, Region, VideoFrame};

/// Board driver identifier for original Tecmo World Cup '90 hardware (`wc90.cpp`).
pub const DRIVER_ID_WC90: &str = "wc90";
/// Board driver identifier for World Cup '90 / Euro League bootleg hardware (`wc90b.cpp`).
pub const DRIVER_ID_WC90B: &str = "wc90b";

/// Visible framebuffer width in pixels.
const SCREEN_WIDTH: usize = 256;
/// Visible framebuffer height in pixels (`y = 16..240`).
const SCREEN_HEIGHT: usize = 224;
/// Top crop offset in hardware coordinates (`2 * 8 = 16`).
const VIS_Y_OFFSET: i32 = 16;
/// Number of palette entries (`0xE000..=0xE7FF` = 1024 big-endian 16-bit entries).
const PALETTE_COLORS: usize = 1024;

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

/// Merges digital pad bits with left/right analog sticks (`+X` right, `+Y` up).
#[inline]
fn pad_with_sticks(input: &FrameInput, player: usize) -> u16 {
    let mut bits = input.pads[player].0;
    const DEADZONE: i16 = 8192;
    let lx = input.axes[player][0];
    let ly = input.axes[player][1];
    let rx = input.axes[player][2];
    let ry = input.axes[player][3];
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
    bits
}

// ============================================================================
// YM2608 (OPNA) Synthesizer Wrapper for wc90
// ============================================================================

/// Yamaha YM2608 Delta-T ADPCM-B step-size scaling multipliers (1/64 fixed point).
const ADPCM_B_SCALE: [i32; 8] = [57, 57, 57, 57, 77, 102, 128, 153];

/// YM2608 Delta-T ADPCM-B decoder (Port B `$00..=$0D`).
#[derive(Clone, Debug)]
struct Ym2608AdpcmB {
    playing: bool,
    repeat: bool,
    pan_l: bool,
    pan_r: bool,
    addr_shift: u8,
    start_reg: u16,
    end_reg: u16,
    limit_reg: u16,
    delta_n: u16,
    level: u8,
    cur_addr: u32,
    end_addr: u32,
    low_nibble: bool,
    phase: u32,
    acc: i32,
    prev_acc: i32,
    step_size: i32,
    eos_flag: bool,
}

impl Ym2608AdpcmB {
    const fn new() -> Self {
        Self {
            playing: false,
            repeat: false,
            pan_l: true,
            pan_r: true,
            addr_shift: 2,
            start_reg: 0,
            end_reg: 0,
            limit_reg: 0xFFFF,
            delta_n: 0,
            level: 0,
            cur_addr: 0,
            end_addr: 0,
            low_nibble: false,
            phase: 0,
            acc: 0,
            prev_acc: 0,
            step_size: 127,
            eos_flag: false,
        }
    }

    fn reset(&mut self) {
        *self = Self::new();
    }

    fn write_reg(&mut self, reg: u8, val: u8) {
        match reg {
            0x00 => {
                self.repeat = (val & 0x10) != 0;
                if (val & 0x01) != 0 {
                    self.playing = false;
                    self.acc = 0;
                    self.prev_acc = 0;
                    self.step_size = 127;
                    self.phase = 0;
                }
                if (val & 0x80) != 0 {
                    let shift = u32::from(self.addr_shift);
                    let tail = (1u32 << shift) - 1;
                    self.playing = true;
                    self.cur_addr = u32::from(self.start_reg) << shift;
                    self.end_addr = (u32::from(self.end_reg) << shift) | tail;
                    self.low_nibble = false;
                    self.acc = 0;
                    self.prev_acc = 0;
                    self.step_size = 127;
                    self.phase = 0;
                }
            }
            0x01 => {
                self.pan_l = (val & 0x80) != 0;
                self.pan_r = (val & 0x40) != 0;
                self.addr_shift = if (val & 0x01) != 0 { 5 } else { 2 };
            }
            0x02 => self.start_reg = (self.start_reg & 0xFF00) | u16::from(val),
            0x03 => self.start_reg = (self.start_reg & 0x00FF) | (u16::from(val) << 8),
            0x04 => self.end_reg = (self.end_reg & 0xFF00) | u16::from(val),
            0x05 => self.end_reg = (self.end_reg & 0x00FF) | (u16::from(val) << 8),
            0x09 => self.delta_n = (self.delta_n & 0xFF00) | u16::from(val),
            0x0A => self.delta_n = (self.delta_n & 0x00FF) | (u16::from(val) << 8),
            0x0B => self.level = val,
            0x0C => self.limit_reg = (self.limit_reg & 0xFF00) | u16::from(val),
            0x0D => self.limit_reg = (self.limit_reg & 0x00FF) | (u16::from(val) << 8),
            0x10 if (val & 0x80) != 0 => {
                self.eos_flag = false;
            }
            _ => {}
        }
    }

    fn step(&mut self, rom: &[u8]) -> i32 {
        if !self.playing {
            return 0;
        }
        self.phase += u32::from(self.delta_n);
        if self.phase >= 0x1_0000 {
            self.phase &= 0xFFFF;
            if rom.is_empty() {
                self.playing = false;
                self.eos_flag = true;
                return 0;
            }
            let addr = (self.cur_addr as usize) % rom.len();
            let byte = rom[addr];
            let nibble = if self.low_nibble { byte & 0x0F } else { byte >> 4 };

            self.prev_acc = self.acc;
            let mut delta = ((2 * i32::from(nibble & 7) + 1) * self.step_size) >> 3;
            if (nibble & 8) != 0 {
                delta = -delta;
            }
            self.acc = (self.acc + delta).clamp(-32768, 32767);
            self.step_size =
                ((self.step_size * ADPCM_B_SCALE[usize::from(nibble & 7)]) >> 6).clamp(127, 24576);

            if self.low_nibble {
                self.low_nibble = false;
                if self.cur_addr >= self.end_addr {
                    self.eos_flag = true;
                    if self.repeat {
                        self.cur_addr = u32::from(self.start_reg) << u32::from(self.addr_shift);
                        self.acc = 0;
                        self.prev_acc = 0;
                        self.step_size = 127;
                    } else {
                        self.playing = false;
                    }
                } else {
                    self.cur_addr = self.cur_addr.wrapping_add(1);
                }
            } else {
                self.low_nibble = true;
            }
        }
        if !self.pan_l && !self.pan_r {
            return 0;
        }
        let interp = self.prev_acc + (((self.acc - self.prev_acc) * (self.phase as i32)) >> 16);
        (interp * i32::from(self.level)) >> 9
    }
}

impl Stateful for Ym2608AdpcmB {
    fn state(&mut self, io: &mut StateIo) {
        self.playing.state(io);
        self.repeat.state(io);
        self.pan_l.state(io);
        self.pan_r.state(io);
        self.addr_shift.state(io);
        self.start_reg.state(io);
        self.end_reg.state(io);
        self.limit_reg.state(io);
        self.delta_n.state(io);
        self.level.state(io);
        self.cur_addr.state(io);
        self.end_addr.state(io);
        self.low_nibble.state(io);
        self.phase.state(io);
        self.acc.state(io);
        self.prev_acc.state(io);
        self.step_size.state(io);
        self.eos_flag.state(io);
    }
}

/// Yamaha YM2608 (OPNA) synthesizer combining 6ch FM (`Ym2612`), 3ch SSG (`Ym2149`),
/// and Delta-T ADPCM-B at `8 MHz / 144 = 55,555.56 Hz`.
struct Ym2608Unit {
    fm: Ym2612,
    ssg: Ym2149,
    ssg_dc: DcBlocker,
    adpcm_b: Ym2608AdpcmB,
    addr0: u8,
    addr1: u8,
    irq_mask: u8,
    clock_accum: u64,
    buf: Vec<i16>,
}

impl Ym2608Unit {
    const CLOCK_HZ: u64 = 8_000_000;
    const CLOCKS_PER_SAMPLE: u64 = 144;

    fn new() -> Self {
        Self {
            fm: Ym2612::new_ym3438(),
            ssg: Ym2149::new(),
            ssg_dc: DcBlocker::default(),
            adpcm_b: Ym2608AdpcmB::new(),
            addr0: 0,
            addr1: 0,
            irq_mask: 0x03,
            clock_accum: 0,
            buf: Vec::with_capacity(1024),
        }
    }

    fn reset(&mut self) {
        self.fm.reset();
        self.ssg = Ym2149::new();
        self.ssg_dc.reset();
        self.adpcm_b.reset();
        self.addr0 = 0;
        self.addr1 = 0;
        self.irq_mask = 0x03;
        self.clock_accum = 0;
        self.buf.clear();
    }

    fn begin_frame(&mut self) {
        self.buf.clear();
    }

    fn irq(&self) -> bool {
        self.fm.timer_flag()
    }

    fn read_port(&self, port: u8) -> u8 {
        match port & 3 {
            0 => self.fm.read_status() & 0x83,
            1 => {
                if self.addr0 <= 0x0F {
                    self.ssg.read(self.addr0)
                } else if self.addr0 == 0xFF {
                    0x01 // YM2608 chip ID
                } else {
                    0xFF
                }
            }
            2 => {
                let mut st = self.fm.read_status() & 0x83;
                if self.adpcm_b.eos_flag {
                    st |= 0x04;
                }
                st
            }
            _ => 0xFF,
        }
    }

    fn write_port(&mut self, port: u8, val: u8) {
        match port & 3 {
            0 => self.addr0 = val,
            1 => {
                let reg = self.addr0;
                match reg {
                    0x00..=0x0F => self.ssg.write(reg, val),
                    0x29 => self.irq_mask = val,
                    0x22 | 0x24..=0x28 | 0x30..=0xB6 => self.fm.write_reg(0, reg, val),
                    _ => {}
                }
            }
            2 => self.addr1 = val,
            3 => {
                let reg = self.addr1;
                match reg {
                    0x00..=0x10 => self.adpcm_b.write_reg(reg, val),
                    0x30..=0xB6 => self.fm.write_reg(1, reg, val),
                    _ => {}
                }
            }
            _ => unreachable!(),
        }
    }

    fn step_cpu_cycles(
        &mut self,
        cpu_cycles: u64,
        cpu_clock_hz: u64,
        adpcm_rom: &[u8],
        render_audio: bool,
    ) {
        if cpu_cycles == 0 || cpu_clock_hz == 0 {
            return;
        }
        self.clock_accum += cpu_cycles * Self::CLOCK_HZ;
        let denom = cpu_clock_hz * Self::CLOCKS_PER_SAMPLE;
        let samples = self.clock_accum / denom;
        self.clock_accum %= denom;
        if samples == 0 {
            return;
        }

        if render_audio {
            for _ in 0..samples {
                let fm_s = i32::from(self.fm.step_sample());
                // YM2608 SSG ticks at 8 MHz / 4 = 2 MHz -> 250 kHz half-periods = 72 Ym2149 clocks/sample.
                self.ssg.clock_many(72);
                // MAME `wc90.cpp`: the SSG at 0.75, the left and the right at 0.50 into one speaker.
                let ssg_raw = common::f32_to_i16(self.ssg.output(), 8_190.0);
                let ssg_s = i32::from(self.ssg_dc.process(ssg_raw));
                let adpcm_s = self.adpcm_b.step(adpcm_rom);
                self.buf.push(half(fm_s + ssg_s + adpcm_s));
            }
        } else {
            self.fm.step_timers_only(samples as u32);
        }
    }
}

impl Stateful for Ym2608Unit {
    fn state(&mut self, io: &mut StateIo) {
        self.fm.state(io);
        self.ssg.state(io);
        self.ssg_dc.state(io);
        self.adpcm_b.state(io);
        self.addr0.state(io);
        self.addr1.state(io);
        self.irq_mask.state(io);
        self.clock_accum.state(io);
    }
}

// ============================================================================
// Part 1: Original World Cup '90 (`wc90`) & `pac90`
// ============================================================================

/// Hardware variant for `wc90.cpp`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Wc90Variant {
    Standard,
    Trackball,
    Pac90,
}

impl Wc90Variant {
    fn from_shortname(name: &str) -> Self {
        match name {
            "twcup90t" => Self::Trackball,
            "pac90" => Self::Pac90,
            _ => Self::Standard,
        }
    }
}

const WC90_AUDIO_CLOCK_HZ: u64 = 4_000_000;
const WC90_REFRESH_HZ: f64 = 59.17;
const WC90_MAIN_CYCLES_PER_FRAME: u64 = 135_204;
const WC90_AUDIO_CYCLES_PER_FRAME: u64 = 67_602;
const WC90_SLICES_PER_FRAME: u32 = 16;

struct Wc90State {
    variant: Wc90Variant,
    config: DriverConfig,

    // ROMs & decoded graphics
    main_rom: Vec<u8>,
    sub_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    ymsnd_rom: Vec<u8>,
    gfx_chars: DecodedGfx,
    gfx_fg: DecodedGfx,
    gfx_bg: DecodedGfx,
    gfx_spr: DecodedGfx,

    // RAM & VRAM
    main_ram: [u8; 0x2000],
    fg_vram: [u8; 0x1000],
    extra_ram1: [u8; 0x1000],
    bg_vram: [u8; 0x1000],
    extra_ram2: [u8; 0x1000],
    tx_vram: [u8; 0x1000],
    shared_ram: [u8; 0x0400],
    sub_ram: [u8; 0x1000],
    spriteram: [u8; 0x0800],
    sub_extra_ram: [u8; 0x0800],
    palette_ram: [u8; 0x0800],
    audio_ram: [u8; 0x0800],
    palette_rgba: [[u8; 4]; PALETTE_COLORS],

    // Banking & scroll registers (0=TX, 1=FG, 2=BG)
    main_bank: u8,
    sub_bank: u8,
    scrollx_lo: [u8; 3],
    scrollx_hi: [u8; 3],
    scrolly_lo: [u8; 3],
    scrolly_hi: [u8; 3],

    // Interrupts & sound
    main_irq: bool,
    sub_irq: bool,
    audio_nmi_pending: bool,
    soundlatch: SoundLatch,
    ym: Ym2608Unit,
    audio_last_cycle: u64,
    render_audio: bool,

    // Cached input & audio timing
    input: FrameInput,
    audio_frac_num: u64,
}

impl Wc90State {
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
        self.fg_vram.fill(0);
        self.extra_ram1.fill(0);
        self.bg_vram.fill(0);
        self.extra_ram2.fill(0);
        self.tx_vram.fill(0);
        self.shared_ram.fill(0);
        self.sub_ram.fill(0);
        self.spriteram.fill(0);
        self.sub_extra_ram.fill(0);
        self.palette_ram.fill(0);
        self.audio_ram.fill(0);
        self.rebuild_palette();

        self.main_bank = 0;
        self.sub_bank = 0;
        self.scrollx_lo = [0; 3];
        self.scrollx_hi = [0; 3];
        self.scrolly_lo = [0; 3];
        self.scrolly_hi = [0; 3];

        self.main_irq = false;
        self.sub_irq = false;
        self.audio_nmi_pending = false;
        self.soundlatch.clear();
        self.ym.reset();
        self.audio_last_cycle = 0;
        self.audio_frac_num = 0;
    }

    fn catch_up_ym(&mut self, at: u64) {
        if at > self.audio_last_cycle {
            let delta = at - self.audio_last_cycle;
            self.audio_last_cycle = at;
            self.ym.step_cpu_cycles(delta, WC90_AUDIO_CLOCK_HZ, &self.ymsnd_rom, self.render_audio);
        }
    }

    fn read_player(&self, player: usize) -> u8 {
        let mut bits = pad_with_sticks(&self.input, player);
        if player == 0 && self.variant == Wc90Variant::Trackball {
            if self.input.pointer.dx < -0.5 {
                bits |= ArcadePad::LEFT;
            } else if self.input.pointer.dx > 0.5 {
                bits |= ArcadePad::RIGHT;
            }
            if self.input.pointer.dy < -0.5 {
                bits |= ArcadePad::UP;
            } else if self.input.pointer.dy > 0.5 {
                bits |= ArcadePad::DOWN;
            }
            if self.input.pointer.left {
                bits |= ArcadePad::BTN1;
            }
            if self.input.pointer.right {
                bits |= ArcadePad::BTN2;
            }
        }
        let mut v = 0xFFu8;
        if (bits & ArcadePad::UP) != 0 {
            v &= !0x01;
        }
        if (bits & ArcadePad::DOWN) != 0 {
            v &= !0x02;
        }
        if (bits & ArcadePad::LEFT) != 0 {
            v &= !0x04;
        }
        if (bits & ArcadePad::RIGHT) != 0 {
            v &= !0x08;
        }
        if (bits & ArcadePad::BTN1) != 0 {
            v &= !0x10;
        }
        if (bits & ArcadePad::BTN2) != 0 {
            v &= !0x20;
        }
        v
    }

    fn read_system(&self) -> u8 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let coin1 = p1.has(ArcadePad::COIN) || p1.has(ArcadePad::SERVICE);
        let coin2 = p2.has(ArcadePad::COIN);
        if self.variant == Wc90Variant::Pac90 {
            // pac90: coins and starts are all active LOW.
            let mut v = 0xFFu8;
            if coin1 {
                v &= !0x01;
            }
            if coin2 {
                v &= !0x02;
            }
            if p1.has(ArcadePad::START) {
                v &= !0x04;
            }
            if p2.has(ArcadePad::START) {
                v &= !0x08;
            }
            v
        } else {
            // wc90: coins active HIGH (bits 0..1), starts active LOW (bits 2..3).
            let mut v = 0xFCu8;
            if coin1 {
                v |= 0x01;
            }
            if coin2 {
                v |= 0x02;
            }
            if p1.has(ArcadePad::START) {
                v &= !0x04;
            }
            if p2.has(ArcadePad::START) {
                v &= !0x08;
            }
            v
        }
    }

    fn read_dsw1(&self) -> u8 {
        let default = if self.variant == Wc90Variant::Pac90 {
            let coin = if self.config.free_play { 0x00 } else { 0x01 };
            let diff = match self.config.difficulty {
                Difficulty::Hard | Difficulty::Hardest => 0x00,
                _ => 0x40,
            };
            // 3 lives (0x08), 10k bonus (0x00), normal ghost names (0x80).
            0x88 | coin | diff
        } else {
            let diff = match self.config.difficulty {
                Difficulty::Easiest | Difficulty::Easy => 0x30,
                Difficulty::Default | Difficulty::Normal => 0x10,
                Difficulty::Hard => 0x20,
                Difficulty::Hardest => 0x00,
            };
            // 1C/1C (0x0F), 1 count/sec (0x40), demo sounds on (0x80).
            0xCF | diff
        };
        common::dip_override(self.input.dip_a, self.config.dip_a, default)
    }

    fn read_dsw2(&self) -> u8 {
        let default = if self.variant == Wc90Variant::Pac90 {
            0xFF
        } else {
            let lang = match self.config.region {
                Region::Japan => 0x80,
                _ => 0x00,
            };
            0x7F | lang
        };
        common::dip_override(self.input.dip_b, self.config.dip_b, default)
    }

    fn main_read(&self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x7FFF => {
                let idx = usize::from(addr);
                if idx < self.main_rom.len() { self.main_rom[idx] } else { 0xFF }
            }
            0x8000..=0x9FFF => self.main_ram[usize::from(addr - 0x8000)],
            0xA000..=0xAFFF => self.fg_vram[usize::from(addr - 0xA000)],
            0xB000..=0xBFFF => self.extra_ram1[usize::from(addr - 0xB000)],
            0xC000..=0xCFFF => self.bg_vram[usize::from(addr - 0xC000)],
            0xD000..=0xDFFF => self.extra_ram2[usize::from(addr - 0xD000)],
            0xE000..=0xEFFF => self.tx_vram[usize::from(addr - 0xE000)],
            0xF000..=0xF7FF => {
                let idx = 0x10000
                    + usize::from(self.main_bank & 0x1F) * 0x800
                    + usize::from(addr - 0xF000);
                if idx < self.main_rom.len() { self.main_rom[idx] } else { 0xFF }
            }
            0xF800..=0xFBFF => self.shared_ram[usize::from(addr - 0xF800)],
            0xFC00 => self.read_player(0),
            0xFC02 => self.read_player(1),
            0xFC05 => self.read_system(),
            0xFC06 => self.read_dsw1(),
            0xFC07 => self.read_dsw2(),
            _ => 0xFF,
        }
    }

    fn main_write(&mut self, addr: u16, val: u8) {
        match addr {
            0x8000..=0x9FFF => self.main_ram[usize::from(addr - 0x8000)] = val,
            0xA000..=0xAFFF => self.fg_vram[usize::from(addr - 0xA000)] = val,
            0xB000..=0xBFFF => self.extra_ram1[usize::from(addr - 0xB000)] = val,
            0xC000..=0xCFFF => self.bg_vram[usize::from(addr - 0xC000)] = val,
            0xD000..=0xDFFF => self.extra_ram2[usize::from(addr - 0xD000)] = val,
            0xE000..=0xEFFF => self.tx_vram[usize::from(addr - 0xE000)] = val,
            0xF800..=0xFBFF => self.shared_ram[usize::from(addr - 0xF800)] = val,
            0xFC02 => self.scrolly_lo[0] = val,
            0xFC03 => self.scrolly_hi[0] = val,
            0xFC06 => self.scrollx_lo[0] = val,
            0xFC07 => self.scrollx_hi[0] = val,
            0xFC22 => self.scrolly_lo[1] = val,
            0xFC23 => self.scrolly_hi[1] = val,
            0xFC26 => self.scrollx_lo[1] = val,
            0xFC27 => self.scrollx_hi[1] = val,
            0xFC42 => self.scrolly_lo[2] = val,
            0xFC43 => self.scrolly_hi[2] = val,
            0xFC46 => self.scrollx_lo[2] = val,
            0xFC47 => self.scrollx_hi[2] = val,
            0xFCC0 => {
                self.soundlatch.write(val);
                self.audio_nmi_pending = true;
            }
            0xFCD0 => {} // watchdog
            0xFCE0 => self.main_bank = (val >> 3) & 0x1F,
            _ => {}
        }
    }

    fn sub_read(&self, addr: u16) -> u8 {
        match addr {
            0x0000..=0xBFFF => {
                let idx = usize::from(addr);
                if idx < self.sub_rom.len() { self.sub_rom[idx] } else { 0xFF }
            }
            0xC000..=0xCFFF => self.sub_ram[usize::from(addr - 0xC000)],
            0xD000..=0xD7FF => self.spriteram[usize::from(addr - 0xD000)],
            0xD800..=0xDFFF => self.sub_extra_ram[usize::from(addr - 0xD800)],
            0xE000..=0xE7FF => self.palette_ram[usize::from(addr - 0xE000)],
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
            0xC000..=0xCFFF => self.sub_ram[usize::from(addr - 0xC000)] = val,
            0xD000..=0xD7FF => self.spriteram[usize::from(addr - 0xD000)] = val,
            0xD800..=0xDFFF => self.sub_extra_ram[usize::from(addr - 0xD800)] = val,
            0xE000..=0xE7FF => self.write_palette(usize::from(addr - 0xE000), val),
            0xF800..=0xFBFF => self.shared_ram[usize::from(addr - 0xF800)] = val,
            0xFC00 => self.sub_bank = (val >> 3) & 0x1F,
            0xFC01 => {} // watchdog
            _ => {}
        }
    }

    fn audio_read(&mut self, addr: u16, at: u64) -> u8 {
        match addr {
            0x0000..=0xBFFF => {
                let idx = usize::from(addr);
                if idx < self.audio_rom.len() { self.audio_rom[idx] } else { 0xFF }
            }
            0xF000..=0xF7FF => self.audio_ram[usize::from(addr - 0xF000)],
            0xF800..=0xF803 => {
                self.catch_up_ym(at);
                self.ym.read_port((addr & 3) as u8)
            }
            0xFC00 => 0x00,
            0xFC10 => self.soundlatch.read(),
            _ => 0xFF,
        }
    }

    fn audio_write(&mut self, addr: u16, val: u8, at: u64) {
        match addr {
            0xF000..=0xF7FF => self.audio_ram[usize::from(addr - 0xF000)] = val,
            0xF800..=0xF803 => {
                self.catch_up_ym(at);
                self.ym.write_port((addr & 3) as u8, val);
            }
            0xFC00 => {}
            _ => {}
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_tilemap_16(
        &self,
        rgba: &mut [u8],
        prio_buf: &mut [u8],
        vram: &[u8; 0x1000],
        gfx: &DecodedGfx,
        color_base: usize,
        scroll_x: i32,
        scroll_y: i32,
        transparent: bool,
        prio_val: u8,
    ) {
        if gfx.count == 0 {
            if !transparent {
                for px in 0..(SCREEN_WIDTH * SCREEN_HEIGHT) {
                    let c = self.palette_rgba[color_base];
                    rgba[px * 4..px * 4 + 4].copy_from_slice(&c);
                    prio_buf[px] = prio_val;
                }
            }
            return;
        }

        let track_mode = self.variant == Wc90Variant::Trackball;
        for vy in 0..SCREEN_HEIGHT {
            let map_y = (vy as i32 + VIS_Y_OFFSET + scroll_y) & 511;
            let ty = (map_y >> 4) as usize;
            let py = (map_y & 15) as usize;
            let dst_row = vy * SCREEN_WIDTH;

            for vx in 0..SCREEN_WIDTH {
                let map_x = (vx as i32 + scroll_x) & 1023;
                let tx = (map_x >> 4) as usize;
                let px = (map_x & 15) as usize;

                let idx = ty * 64 + tx;
                let attr = vram[idx];
                let hi = if track_mode {
                    usize::from(attr & 7)
                } else {
                    usize::from((attr & 3) + ((attr >> 1) & 4))
                };
                let code = usize::from(vram[idx + 0x800]) + (hi << 8);
                let tile = gfx.tile(code);
                let pen = tile[py * 16 + px];
                if transparent && pen == 0 {
                    continue;
                }
                let cidx = color_base + usize::from(attr >> 4) * 16 + usize::from(pen);
                let color = self.palette_rgba[cidx & (PALETTE_COLORS - 1)];
                let p_off = dst_row + vx;
                rgba[p_off * 4..p_off * 4 + 4].copy_from_slice(&color);
                prio_buf[p_off] = prio_val;
            }
        }
    }

    fn draw_tilemap_8(&self, rgba: &mut [u8], prio_buf: &mut [u8], scroll_x: i32, scroll_y: i32) {
        if self.gfx_chars.count == 0 {
            return;
        }
        for vy in 0..SCREEN_HEIGHT {
            let map_y = (vy as i32 + VIS_Y_OFFSET + scroll_y) & 255;
            let ty = (map_y >> 3) as usize;
            let py = (map_y & 7) as usize;
            let dst_row = vy * SCREEN_WIDTH;

            for vx in 0..SCREEN_WIDTH {
                let map_x = (vx as i32 + scroll_x) & 511;
                let tx = (map_x >> 3) as usize;
                let px = (map_x & 7) as usize;

                let idx = ty * 64 + tx;
                let attr = self.tx_vram[idx];
                let code = usize::from(self.tx_vram[idx + 0x800]) + (usize::from(attr & 0x07) << 8);
                let tile = self.gfx_chars.tile(code);
                let pen = tile[py * 8 + px];
                if pen == 0 {
                    continue;
                }
                let cidx = 256 + usize::from(attr >> 4) * 16 + usize::from(pen);
                let color = self.palette_rgba[cidx & (PALETTE_COLORS - 1)];
                let p_off = dst_row + vx;
                rgba[p_off * 4..p_off * 4 + 4].copy_from_slice(&color);
                prio_buf[p_off] = 4;
            }
        }
    }

    fn draw_sprites(&self, rgba: &mut [u8], prio_buf: &[u8]) {
        if self.gfx_spr.count == 0 {
            return;
        }
        let yoffset = if self.variant == Wc90Variant::Pac90 { 16 } else { 0 };

        // Draw back-to-front (offs = 0x7F0 down to 0) matching tecmo_spr.cpp.
        let mut offs = self.spriteram.len();
        while offs >= 16 {
            offs -= 16;
            let bank = self.spriteram[offs];
            if (bank & 0x04) == 0 {
                continue;
            }
            let pri = bank >> 4;
            let max_prio = match pri {
                0 => 8u8,
                1 => 4u8,
                2 => 2u8,
                _ => 0u8,
            };
            if max_prio == 0 {
                continue;
            }

            let code =
                u32::from(self.spriteram[offs + 2]) | (u32::from(self.spriteram[offs + 3]) << 8);
            let mut xpos = i32::from(self.spriteram[offs + 8])
                | (i32::from(self.spriteram[offs + 9] & 3) << 8);
            let mut ypos = (i32::from(self.spriteram[offs + 6]) + yoffset) & 0xFF;
            ypos -= i32::from(self.spriteram[offs + 7] & 1) << 8;
            if xpos >= 0x0300 {
                xpos -= 0x0400;
            }

            let flags = self.spriteram[offs + 4];
            let sizex = 1usize << (flags & 3);
            let sizey = 1usize << ((flags >> 2) & 3);
            let color_base = usize::from((flags >> 4) & 0x0F) * 16;
            let flipx = (bank & 0x01) != 0;
            let flipy = (bank & 0x02) != 0;

            for (y, row) in TECMO_SPR_LAYOUT.iter().enumerate().take(sizey) {
                for (x, &tile_off) in row.iter().enumerate().take(sizex) {
                    let sx = xpos + 8 * (if flipx { sizex - 1 - x } else { x }) as i32;
                    let sy =
                        ypos + 8 * (if flipy { sizey - 1 - y } else { y }) as i32 - VIS_Y_OFFSET;
                    if sx >= SCREEN_WIDTH as i32
                        || sy >= SCREEN_HEIGHT as i32
                        || sx + 8 <= 0
                        || sy + 8 <= 0
                    {
                        continue;
                    }
                    let sub_code = (code + tile_off) as usize;
                    let tile = self.gfx_spr.tile(sub_code);
                    let y0 = (-sy).max(0) as usize;
                    let y1 = (SCREEN_HEIGHT as i32 - sy).min(8) as usize;
                    let x0 = (-sx).max(0) as usize;
                    let x1 = (SCREEN_WIDTH as i32 - sx).min(8) as usize;
                    for py in y0..y1 {
                        let ty = if flipy { 7 - py } else { py };
                        let dst_row = ((sy + py as i32) as usize) * SCREEN_WIDTH;
                        for px in x0..x1 {
                            let tx = if flipx { 7 - px } else { px };
                            let pen = tile[ty * 8 + tx];
                            if pen == 0 {
                                continue;
                            }
                            let p_off = dst_row + (sx + px as i32) as usize;
                            if prio_buf[p_off] < max_prio {
                                let color = self.palette_rgba[color_base + usize::from(pen)];
                                rgba[p_off * 4..p_off * 4 + 4].copy_from_slice(&color);
                            }
                        }
                    }
                }
            }
        }
    }

    fn render_frame(&self, rgba: &mut [u8]) {
        let mut prio_buf = [0u8; SCREEN_WIDTH * SCREEN_HEIGHT];

        let bg_sx = i32::from(self.scrollx_lo[2]) + 256 * i32::from(self.scrollx_hi[2]);
        let bg_sy = i32::from(self.scrolly_lo[2]) + 256 * i32::from(self.scrolly_hi[2]);
        let fg_sx = i32::from(self.scrollx_lo[1]) + 256 * i32::from(self.scrollx_hi[1]);
        let fg_sy = i32::from(self.scrolly_lo[1]) + 256 * i32::from(self.scrolly_hi[1]);
        let tx_sx = i32::from(self.scrollx_lo[0]) + 256 * i32::from(self.scrollx_hi[0]);
        let tx_sy = i32::from(self.scrolly_lo[0]) + 256 * i32::from(self.scrolly_hi[0]);

        self.draw_tilemap_16(
            rgba,
            &mut prio_buf,
            &self.bg_vram,
            &self.gfx_bg,
            768,
            bg_sx,
            bg_sy,
            false,
            1,
        );
        self.draw_tilemap_16(
            rgba,
            &mut prio_buf,
            &self.fg_vram,
            &self.gfx_fg,
            512,
            fg_sx,
            fg_sy,
            true,
            2,
        );
        self.draw_tilemap_8(rgba, &mut prio_buf, tx_sx, tx_sy);
        self.draw_sprites(rgba, &prio_buf);
    }
}

struct Wc90MainBus<'a>(&'a mut Wc90State);
impl Z80Bus for Wc90MainBus<'_> {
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

struct Wc90SubBus<'a>(&'a mut Wc90State);
impl Z80Bus for Wc90SubBus<'_> {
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

struct Wc90AudioBus<'a>(&'a mut Wc90State);
impl Z80Bus for Wc90AudioBus<'_> {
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
        self.0.catch_up_ym(at);
        self.0.ym.irq()
    }
}

/// Tecmo World Cup '90 (`wc90`) and `pac90` arcade board driver.
pub struct Wc90Board {
    rom_set: &'static RomSetDesc,
    main_cpu: Z80Cpu,
    sub_cpu: Z80Cpu,
    audio_cpu: Z80Cpu,
    state: Wc90State,
    framebuffer: Framebuffer,
    audio_mixer: AudioMixer,
    frame_count: u64,
}

impl Wc90Board {
    /// Creates a new `wc90` board instance from a loaded ROM set and configuration.
    ///
    /// # Errors
    /// Returns an error if required ROM regions are missing.
    pub fn new(roms: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_rom = roms.require_region("maincpu")?.to_vec();
        let sub_rom = roms.require_region("sub")?.to_vec();
        let audio_rom = roms.require_region("audiocpu")?.to_vec();
        let chars_rom = roms.require_region("chars")?;
        let tiles1_2_rom = roms.region("tiles1_2").unwrap_or(&[]);
        let tiles3_4_rom = roms.region("tiles3_4").unwrap_or(&[]);
        let sprites_rom = roms.require_region("sprites")?;
        let ymsnd_rom = roms.region("ymsnd").map(|s| s.to_vec()).unwrap_or_default();

        let state = Wc90State {
            variant: Wc90Variant::from_shortname(roms.desc.shortname),
            config: *config,
            main_rom,
            sub_rom,
            audio_rom,
            ymsnd_rom,
            gfx_chars: decode_8x8_packed_msb(chars_rom),
            gfx_fg: decode_16x16_row_2x2_packed_msb(tiles1_2_rom),
            gfx_bg: decode_16x16_row_2x2_packed_msb(tiles3_4_rom),
            gfx_spr: decode_8x8_packed_msb(sprites_rom),
            main_ram: [0; 0x2000],
            fg_vram: [0; 0x1000],
            extra_ram1: [0; 0x1000],
            bg_vram: [0; 0x1000],
            extra_ram2: [0; 0x1000],
            tx_vram: [0; 0x1000],
            shared_ram: [0; 0x0400],
            sub_ram: [0; 0x1000],
            spriteram: [0; 0x0800],
            sub_extra_ram: [0; 0x0800],
            palette_ram: [0; 0x0800],
            audio_ram: [0; 0x0800],
            palette_rgba: [[0, 0, 0, 0xFF]; PALETTE_COLORS],
            main_bank: 0,
            sub_bank: 0,
            scrollx_lo: [0; 3],
            scrollx_hi: [0; 3],
            scrolly_lo: [0; 3],
            scrolly_hi: [0; 3],
            main_irq: false,
            sub_irq: false,
            audio_nmi_pending: false,
            soundlatch: SoundLatch::default(),
            ym: Ym2608Unit::new(),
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
        let denom = (WC90_REFRESH_HZ * 1_000_000.0).round() as u64;
        let total = u64::from(DEFAULT_SAMPLE_RATE) * 1_000_000 + self.state.audio_frac_num;
        let count = total / denom;
        self.state.audio_frac_num = total % denom;
        count as usize
    }
}

/// Registry constructor for [`Wc90Board`] (`wc90`).
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_wc90(
    roms: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(Wc90Board::new(roms, config)?))
}

impl ArcadeDriver for Wc90Board {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.rom_set
    }

    fn hardware_summary(&self) -> String {
        "Tecmo World Cup '90: 2x Z80 @ 8 MHz + Z80 @ 4 MHz + YM2608 OPNA (256x224)".to_owned()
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
        self.state.ym.begin_frame();

        let speed_pct = u64::from(self.state.config.cpu_speed_percent.clamp(25, 400));
        let main_budget =
            ((WC90_MAIN_CYCLES_PER_FRAME * speed_pct) / 100).max(u64::from(WC90_SLICES_PER_FRAME));
        let audio_budget = WC90_AUDIO_CYCLES_PER_FRAME;

        let main_start = self.main_cpu.cycles();
        let sub_start = self.sub_cpu.cycles();
        let audio_start = self.audio_cpu.cycles();
        self.state.audio_last_cycle = audio_start;

        for slice in 0..WC90_SLICES_PER_FRAME {
            let main_end = (main_budget * u64::from(slice + 1)) / u64::from(WC90_SLICES_PER_FRAME);
            let audio_end =
                (audio_budget * u64::from(slice + 1)) / u64::from(WC90_SLICES_PER_FRAME);

            if slice == WC90_SLICES_PER_FRAME - 2 {
                self.state.main_irq = true;
                self.state.sub_irq = true;
            }

            {
                let mut bus = Wc90MainBus(&mut self.state);
                self.main_cpu.run(&mut bus, main_start + main_end);
            }
            {
                let mut bus = Wc90SubBus(&mut self.state);
                self.sub_cpu.run(&mut bus, sub_start + main_end);
            }
            if std::mem::take(&mut self.state.audio_nmi_pending) {
                self.audio_cpu.nmi();
            }
            {
                let mut bus = Wc90AudioBus(&mut self.state);
                self.audio_cpu.run(&mut bus, audio_start + audio_end);
            }
            self.state.catch_up_ym(self.audio_cpu.cycles());
        }

        if render_video {
            let rgba = self.framebuffer.rgba_mut();
            self.state.render_frame(rgba);
        }

        if render_audio {
            let out_samples = self.frame_audio_samples();
            self.audio_mixer.begin_frame(out_samples);
            self.audio_mixer.mix_resampled_mono(&self.state.ym.buf, DOUBLE);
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
        io.section(*b"WC90", 1, |io, _| {
            self.main_cpu.state(io);
            self.sub_cpu.state(io);
            self.audio_cpu.state(io);

            self.state.main_ram.state(io);
            self.state.fg_vram.state(io);
            self.state.extra_ram1.state(io);
            self.state.bg_vram.state(io);
            self.state.extra_ram2.state(io);
            self.state.tx_vram.state(io);
            self.state.shared_ram.state(io);
            self.state.sub_ram.state(io);
            self.state.spriteram.state(io);
            self.state.sub_extra_ram.state(io);
            self.state.palette_ram.state(io);
            self.state.audio_ram.state(io);

            self.state.main_bank.state(io);
            self.state.sub_bank.state(io);
            self.state.scrollx_lo.state(io);
            self.state.scrollx_hi.state(io);
            self.state.scrolly_lo.state(io);
            self.state.scrolly_hi.state(io);

            self.state.main_irq.state(io);
            self.state.sub_irq.state(io);
            self.state.audio_nmi_pending.state(io);
            self.state.soundlatch.state(io);
            self.state.ym.state(io);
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

// ============================================================================
// Part 2: World Cup '90 / Euro League Bootlegs (`wc90b` & `eurogael`)
// ============================================================================

/// Bootleg hardware variant for `wc90b.cpp`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Wc90bVariant {
    /// Standard Italian/European bootleg PCBs (`twcup90b1`, `twcup90ba`, `twcup90b3`, `twcup90b2`, `twcup90bb`).
    Standard,
    /// Gaelco Modular System bootleg (`eurogael`).
    Eurogael,
}

const WC90B_AUDIO_CLOCK_HZ: u64 = 5_000_000;
const WC90B_AUDIO_CYCLES_PER_FRAME: u64 = WC90B_AUDIO_CLOCK_HZ / 60;
const WC90B_MSM_VCK_HZ: u64 = 4_000; // 384_000 / 96 (S96_4B)
const WC90B_SLICES_PER_FRAME: u32 = 64;

/// Native-rate YM2203 runner with AC-coupled output.
struct Ym2203Unit {
    chip: Ym2203,
    clock_hz: u64,
    clock_accum: u64,
    buf: Vec<i16>,
}

impl Ym2203Unit {
    fn new(clock_hz: u64) -> Self {
        Self { chip: Ym2203::new(), clock_hz, clock_accum: 0, buf: Vec::with_capacity(1024) }
    }

    fn reset(&mut self) {
        self.chip.reset();
        self.clock_accum = 0;
        self.buf.clear();
    }

    fn begin_frame(&mut self) {
        self.buf.clear();
    }

    fn step_cpu_cycles(&mut self, cpu_cycles: u64, cpu_clock_hz: u64, render_audio: bool) {
        if cpu_cycles == 0 || cpu_clock_hz == 0 {
            return;
        }
        self.clock_accum += cpu_cycles * self.clock_hz;
        let denom = cpu_clock_hz * u64::from(self.chip.clocks_per_sample().max(1));
        let samples = self.clock_accum / denom;
        self.clock_accum %= denom;
        if samples == 0 {
            return;
        }
        if render_audio {
            for _ in 0..samples {
                self.buf.push(half(
                    self.chip.step_sample_mixed(route(0.40, YM2203_FM), route(0.40, YM2203_SSG)),
                ));
            }
        } else {
            self.chip.step_timers_only(samples as u32);
        }
    }
}

impl Stateful for Ym2203Unit {
    fn state(&mut self, io: &mut StateIo) {
        self.chip.state(io);
        self.clock_accum.state(io);
    }
}

struct Wc90bState {
    variant: Wc90bVariant,
    config: DriverConfig,

    // ROMs & decoded graphics
    main_rom: Vec<u8>,
    sub_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    gfx_chars: DecodedGfx,
    gfx_tiles: DecodedGfx,
    gfx_sprites: DecodedGfx,

    // RAM & VRAM
    main_ram: [u8; 0x2000],
    fg_vram: [u8; 0x1000],
    bg_vram: [u8; 0x1000],
    bgscroll_ram: [u8; 0x1000], // eurogael 0xD000..=0xDFFF
    tx_vram: [u8; 0x1000],
    shared_ram: [u8; 0x0400],
    sub_ram: [u8; 0x1000],
    spriteram: [u8; 0x0800],
    sub_extra_ram: [u8; 0x0800],
    palette_ram: [u8; 0x0800],
    audio_ram: [u8; 0x0800],
    palette_rgba: [[u8; 4]; PALETTE_COLORS],

    // Banking & scroll latches
    main_bank: u8,
    sub_bank: u8,
    audio_bank: u8,
    scrollx: [u8; 2],
    scrolly: [u8; 2],
    scroll_x_lo: u8,

    // Interrupts & sound
    main_irq: bool,
    sub_irq: bool,
    audio_irq: bool,
    audio_nmi_pending: bool,
    soundlatch: SoundLatch,
    ym1: Ym2203Unit,
    ym2: Ym2203Unit,
    msm: Msm5205,
    msm_next: u8,
    msm_toggle: u8,
    msm_accum: u64,
    msm_buf: Vec<i16>,

    input: FrameInput,
    audio_frac_num: u64,
}

impl Wc90bState {
    /// Extracts 4x `0x4000` char ROM planes from either a `0x10000` or `0x20000` `chargfx` region.
    ///
    /// For `0x20000` regions (`twcup90b2`, `twcup90bb`, `eurogael`), each chip sits at stride
    /// `0x8000`; we extract the second `0x4000` half when non-zero (matching MAME `ROM_CONTINUE`),
    /// or the first `0x4000` half when the upper half is empty.
    fn compact_chargfx(raw: &[u8], invert: bool) -> Vec<u8> {
        let mut out = if raw.len() >= 0x20000 {
            let mut buf = vec![0u8; 0x10000];
            for chip in 0..4usize {
                let chip_base = chip * 0x8000;
                let lo = &raw[chip_base..chip_base + 0x4000];
                let hi = &raw[chip_base + 0x4000..chip_base + 0x8000];
                let use_hi = hi.iter().any(|&b| b != 0);
                let src = if use_hi { hi } else { lo };
                buf[chip * 0x4000..(chip + 1) * 0x4000].copy_from_slice(src);
            }
            buf
        } else {
            let mut buf = vec![0u8; 0x10000];
            let copy_len = raw.len().min(0x10000);
            buf[..copy_len].copy_from_slice(&raw[..copy_len]);
            buf
        };
        if invert {
            for b in &mut out {
                *b ^= 0xFF;
            }
        }
        out
    }

    /// Applies MAME `init_wc90b` `bitswap<19>` permutation to `tilegfx` (`0x80000` bytes).
    fn unscramble_tilegfx(raw: &[u8], invert: bool) -> Vec<u8> {
        let len = raw.len().max(0x80000);
        let mut src = vec![0u8; len];
        src[..raw.len()].copy_from_slice(raw);
        if invert {
            for b in &mut src {
                *b ^= 0xFF;
            }
        }
        let mut out = vec![0u8; len];
        for (i, &byte) in src.iter().enumerate() {
            let j = (i & 0x7E000) | ((i & 0x007F8) << 2) | ((i & 0x01800) >> 8) | (i & 0x00007);
            if j < out.len() {
                out[j] = byte;
            }
        }
        out
    }

    fn decode_wc90b_chars(rom: &[u8]) -> DecodedGfx {
        let planes = [
            common::rgn_frac(rom.len(), 0, 4),
            common::rgn_frac(rom.len(), 1, 4),
            common::rgn_frac(rom.len(), 2, 4),
            common::rgn_frac(rom.len(), 3, 4),
        ];
        let count = (rom.len() / 4) / 8;
        DecodedGfx::decode(rom, &planes, &common::X_OFF_8, &common::Y_OFF_8, 64, count)
    }

    fn decode_wc90b_16x16(rom: &[u8]) -> DecodedGfx {
        let planes = [
            common::rgn_frac(rom.len(), 0, 4),
            common::rgn_frac(rom.len(), 1, 4),
            common::rgn_frac(rom.len(), 2, 4),
            common::rgn_frac(rom.len(), 3, 4),
        ];
        const X_OFF: [usize; 16] = [0, 1, 2, 3, 4, 5, 6, 7, 128, 129, 130, 131, 132, 133, 134, 135];
        const Y_OFF: [usize; 16] =
            [0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120];
        let count = (rom.len() / 4) / 32;
        DecodedGfx::decode(rom, &planes, &X_OFF, &Y_OFF, 32 * 8, count)
    }

    fn decode_palette_entry(&self, hi: u8, lo: u8) -> [u8; 4] {
        match self.variant {
            Wc90bVariant::Standard => common::rgb444_xbgr(hi, lo),
            Wc90bVariant::Eurogael => rgb444_xbrg(hi, lo),
        }
    }

    fn write_palette(&mut self, offset: usize, val: u8) {
        if offset >= self.palette_ram.len() {
            return;
        }
        self.palette_ram[offset] = val;
        let idx = offset >> 1;
        let base = idx << 1;
        self.palette_rgba[idx] =
            self.decode_palette_entry(self.palette_ram[base], self.palette_ram[base + 1]);
    }

    fn rebuild_palette(&mut self) {
        for idx in 0..PALETTE_COLORS {
            let base = idx << 1;
            self.palette_rgba[idx] =
                self.decode_palette_entry(self.palette_ram[base], self.palette_ram[base + 1]);
        }
    }

    fn reset(&mut self) {
        self.main_ram.fill(0);
        self.fg_vram.fill(0);
        self.bg_vram.fill(0);
        self.bgscroll_ram.fill(0);
        self.tx_vram.fill(0);
        self.shared_ram.fill(0);
        self.sub_ram.fill(0);
        self.spriteram.fill(0);
        self.sub_extra_ram.fill(0);
        self.palette_ram.fill(0);
        self.audio_ram.fill(0);
        self.rebuild_palette();

        self.main_bank = 0;
        self.sub_bank = 0;
        self.audio_bank = 0;
        self.scrollx = [0; 2];
        self.scrolly = [0; 2];
        self.scroll_x_lo = 0;

        self.main_irq = false;
        self.sub_irq = false;
        self.audio_irq = false;
        self.audio_nmi_pending = false;
        self.soundlatch.clear();
        self.ym1.reset();
        self.ym2.reset();
        self.msm.reset();
        self.msm.set_bit_width(BitWidth::Bit4);
        self.msm.set_s1_s2(false, false); // S96_4B = 4 kHz @ 384 kHz
        self.msm.set_reset(false);
        self.msm_next = 0;
        self.msm_toggle = 0;
        self.msm_accum = 0;
        self.msm_buf.clear();
        self.audio_frac_num = 0;
    }

    fn read_player(&self, player: usize) -> u8 {
        let bits = pad_with_sticks(&self.input, player);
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
        if pad.has(ArcadePad::START) {
            v &= !0x40;
        }
        if pad.has(ArcadePad::COIN) || (player == 0 && pad.has(ArcadePad::SERVICE)) {
            v &= !0x80;
        }
        v
    }

    fn read_dsw1(&self) -> u8 {
        let diff = match self.config.difficulty {
            Difficulty::Easiest | Difficulty::Easy => 0x30,
            Difficulty::Default | Difficulty::Normal => 0x10,
            Difficulty::Hard => 0x20,
            Difficulty::Hardest => 0x00,
        };
        common::dip_override(self.input.dip_a, self.config.dip_a, 0xCF | diff)
    }

    fn read_dsw2(&self) -> u8 {
        let lang = match self.config.region {
            Region::Japan => 0x80,
            _ => 0x00,
        };
        common::dip_override(self.input.dip_b, self.config.dip_b, 0x7F | lang)
    }

    fn main_read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x7FFF => {
                let idx = usize::from(addr);
                if idx < self.main_rom.len() { self.main_rom[idx] } else { 0xFF }
            }
            0x8000..=0x9FFF => self.main_ram[usize::from(addr - 0x8000)],
            0xA000..=0xAFFF => self.fg_vram[usize::from(addr - 0xA000)],
            0xC000..=0xCFFF => self.bg_vram[usize::from(addr - 0xC000)],
            0xD000..=0xDFFF if self.variant == Wc90bVariant::Eurogael => {
                self.bgscroll_ram[usize::from(addr - 0xD000)]
            }
            0xE000..=0xEFFF => self.tx_vram[usize::from(addr - 0xE000)],
            0xF000..=0xF7FF => {
                let idx = 0x10000
                    + usize::from(self.main_bank & 0x1F) * 0x800
                    + usize::from(addr - 0xF000);
                if idx < self.main_rom.len() { self.main_rom[idx] } else { 0xFF }
            }
            0xF800..=0xFBFF => self.shared_ram[usize::from(addr - 0xF800)],
            0xFD00 => self.read_player(0),
            0xFD02 => self.read_player(1),
            0xFD06 => self.read_dsw1(),
            0xFD08 => self.read_dsw2(),
            0xFD0C if self.variant == Wc90bVariant::Standard => {
                self.main_irq = false;
                0xFF
            }
            _ => 0xFF,
        }
    }

    fn main_write(&mut self, addr: u16, val: u8) {
        match addr {
            0x8000..=0x9FFF => self.main_ram[usize::from(addr - 0x8000)] = val,
            0xA000..=0xAFFF => self.fg_vram[usize::from(addr - 0xA000)] = val,
            0xC000..=0xCFFF => self.bg_vram[usize::from(addr - 0xC000)] = val,
            0xD000..=0xDFFF if self.variant == Wc90bVariant::Eurogael => {
                self.bgscroll_ram[usize::from(addr - 0xD000)] = val;
            }
            0xE000..=0xEFFF => self.tx_vram[usize::from(addr - 0xE000)] = val,
            0xF800..=0xFBFF => self.shared_ram[usize::from(addr - 0xF800)] = val,
            0xFC00 => self.main_bank = (val >> 3) & 0x1F,
            0xFD00 if self.variant == Wc90bVariant::Standard => {
                self.soundlatch.write(val);
                self.audio_irq = true;
            }
            0xFD04 if self.variant == Wc90bVariant::Standard => self.scrolly[0] = val,
            0xFD06 if self.variant == Wc90bVariant::Standard => self.scrollx[0] = val,
            0xFD08 if self.variant == Wc90bVariant::Standard => self.scrolly[1] = val,
            0xFD0A if self.variant == Wc90bVariant::Standard => self.scrollx[1] = val,
            0xFD0C if self.variant == Wc90bVariant::Eurogael => self.main_irq = false,
            0xFD0E => {
                if self.variant == Wc90bVariant::Eurogael {
                    self.soundlatch.write(val);
                    self.audio_irq = true;
                } else {
                    self.scroll_x_lo = val;
                }
            }
            _ => {}
        }
    }

    fn sub_read(&self, addr: u16) -> u8 {
        match addr {
            0x0000..=0xBFFF | 0xE800..=0xEFFF => {
                let idx = usize::from(addr);
                if idx < self.sub_rom.len() { self.sub_rom[idx] } else { 0xFF }
            }
            0xC000..=0xCFFF => self.sub_ram[usize::from(addr - 0xC000)],
            0xD000..=0xD7FF => self.spriteram[usize::from(addr - 0xD000)],
            0xD800..=0xDFFF => self.sub_extra_ram[usize::from(addr - 0xD800)],
            0xE000..=0xE7FF => self.palette_ram[usize::from(addr - 0xE000)],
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
            0xC000..=0xCFFF => self.sub_ram[usize::from(addr - 0xC000)] = val,
            0xD000..=0xD7FF => self.spriteram[usize::from(addr - 0xD000)] = val,
            0xD800..=0xDFFF => self.sub_extra_ram[usize::from(addr - 0xD800)] = val,
            0xE000..=0xE7FF => self.write_palette(usize::from(addr - 0xE000), val),
            0xF800..=0xFBFF => self.shared_ram[usize::from(addr - 0xF800)] = val,
            0xFC00 => self.sub_bank = (val >> 3) & 0x1F,
            0xFD0C => self.sub_irq = false,
            _ => {}
        }
    }

    fn audio_read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x7FFF => {
                let idx = usize::from(addr);
                if idx < self.audio_rom.len() { self.audio_rom[idx] } else { 0xFF }
            }
            0x8000..=0xBFFF => {
                let idx =
                    0x8000 + usize::from(self.audio_bank & 1) * 0x4000 + usize::from(addr - 0x8000);
                if idx < self.audio_rom.len() { self.audio_rom[idx] } else { 0xFF }
            }
            0xE800..=0xE801 => self.ym1.chip.read_port((addr & 1) as u8),
            0xEC00..=0xEC01 => self.ym2.chip.read_port((addr & 1) as u8),
            0xF000..=0xF7FF => self.audio_ram[usize::from(addr - 0xF000)],
            0xF800 => {
                self.audio_irq = false;
                self.soundlatch.read()
            }
            _ => 0xFF,
        }
    }

    fn audio_write(&mut self, addr: u16, val: u8) {
        match addr {
            0xE000 => {
                self.audio_bank = val & 0x01;
                self.msm.set_reset((val & 0x08) != 0);
            }
            0xE400 => self.msm_next = val,
            0xE800..=0xE801 => self.ym1.chip.write_port((addr & 1) as u8, val),
            0xEC00..=0xEC01 => self.ym2.chip.write_port((addr & 1) as u8, val),
            0xF000..=0xF7FF => self.audio_ram[usize::from(addr - 0xF000)] = val,
            _ => {}
        }
    }

    fn step_audio_slice(&mut self, audio_cycles: u64, render_audio: bool) {
        self.ym1.step_cpu_cycles(audio_cycles, WC90B_AUDIO_CLOCK_HZ, render_audio);
        self.ym2.step_cpu_cycles(audio_cycles, WC90B_AUDIO_CLOCK_HZ, render_audio);

        self.msm_accum += audio_cycles * WC90B_MSM_VCK_HZ;
        let vck_ticks = self.msm_accum / WC90B_AUDIO_CLOCK_HZ;
        self.msm_accum %= WC90B_AUDIO_CLOCK_HZ;
        for _ in 0..vck_ticks {
            let sample = if self.msm.is_reset() {
                0
            } else {
                self.msm_toggle ^= 1;
                if self.msm_toggle != 0 {
                    self.msm.write_data((self.msm_next >> 4) & 0x0F);
                    self.audio_nmi_pending = true;
                } else {
                    self.msm.write_data(self.msm_next & 0x0F);
                }
                self.msm.step_vck()
            };
            if render_audio {
                self.msm_buf.push(sample);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_tilemap_16(
        &self,
        rgba: &mut [u8],
        vram: &[u8; 0x1000],
        is_bg: bool,
        scroll_x: i32,
        scroll_y: i32,
        transparent: bool,
    ) {
        if self.gfx_tiles.count == 0 {
            return;
        }
        for vy in 0..SCREEN_HEIGHT {
            let map_y = (vy as i32 + VIS_Y_OFFSET + scroll_y) & 511;
            let ty = (map_y >> 4) as usize;
            let py = (map_y & 15) as usize;
            let dst_row = vy * SCREEN_WIDTH;

            for vx in 0..SCREEN_WIDTH {
                let map_x = (vx as i32 + scroll_x) & 1023;
                let tx = (map_x >> 4) as usize;
                let px = (map_x & 15) as usize;

                let idx = ty * 64 + tx;
                let attr = vram[idx];
                let tile_lo = usize::from(vram[idx + 0x800]);
                let hi = usize::from((attr & 3) + ((attr >> 1) & 4));
                let code = (hi << 8) | tile_lo | if is_bg { 0x800 } else { 0 };
                let color = usize::from(attr >> 4) | if is_bg { 0x10 } else { 0 };

                let tile = self.gfx_tiles.tile(code);
                let pen = tile[py * 16 + px];
                if transparent && pen == 15 {
                    continue;
                }
                let cidx = 0x200 + color * 16 + usize::from(pen);
                let c = self.palette_rgba[cidx & (PALETTE_COLORS - 1)];
                let off = (dst_row + vx) * 4;
                rgba[off..off + 4].copy_from_slice(&c);
            }
        }
    }

    fn draw_tx(&self, rgba: &mut [u8], scroll_x: i32, scroll_y: i32) {
        if self.gfx_chars.count == 0 {
            return;
        }
        for vy in 0..SCREEN_HEIGHT {
            let map_y = (vy as i32 + VIS_Y_OFFSET + scroll_y) & 255;
            let ty = (map_y >> 3) as usize;
            let py = (map_y & 7) as usize;
            let dst_row = vy * SCREEN_WIDTH;

            for vx in 0..SCREEN_WIDTH {
                let map_x = (vx as i32 + scroll_x) & 511;
                let tx = (map_x >> 3) as usize;
                let px = (map_x & 7) as usize;

                let idx = ty * 64 + tx;
                let attr = self.tx_vram[idx];
                let code = usize::from(self.tx_vram[idx + 0x800]) + (usize::from(attr & 0x07) << 8);
                let tile = self.gfx_chars.tile(code);
                let pen = tile[py * 8 + px];
                if pen == 15 {
                    continue;
                }
                let cidx = 0x100 + usize::from(attr >> 4) * 16 + usize::from(pen);
                let c = self.palette_rgba[cidx & (PALETTE_COLORS - 1)];
                let off = (dst_row + vx) * 4;
                rgba[off..off + 4].copy_from_slice(&c);
            }
        }
    }

    fn draw_sprites(&self, rgba: &mut [u8], priority: u8) {
        if self.gfx_sprites.count == 0 {
            return;
        }
        match self.variant {
            Wc90bVariant::Standard => {
                let mut offs = self.spriteram.len();
                while offs >= 8 {
                    offs -= 8;
                    let pri = (!(self.spriteram[offs + 3] >> 7)) & 1;
                    if pri != priority {
                        continue;
                    }
                    let tile_lo = self.spriteram[offs];
                    let flags = self.spriteram[offs + 4];
                    let code = (usize::from(self.spriteram[offs + 3] & 0x3F) << 6)
                        + usize::from((tile_lo & 0xFC) >> 2);
                    let mut sx = i32::from(self.spriteram[offs + 2]);
                    if (self.spriteram[offs + 3] & 0x40) == 0 {
                        sx -= 0x100;
                    }
                    let sy = 240 - i32::from(self.spriteram[offs + 1]);
                    draw_tile(
                        rgba,
                        SCREEN_WIDTH,
                        SCREEN_HEIGHT,
                        &self.gfx_sprites,
                        code,
                        &self.palette_rgba,
                        usize::from(flags >> 4) * 16,
                        sx,
                        sy - VIS_Y_OFFSET,
                        (tile_lo & 1) != 0,
                        (tile_lo & 2) != 0,
                        Some(15),
                    );
                }
            }
            Wc90bVariant::Eurogael => {
                let mut offs = 0x200usize;
                while offs > 4 {
                    offs -= 4;
                    let b3 = self.spriteram[offs + 3];
                    let pri = (b3 >> 4) & 1;
                    if pri != priority {
                        continue;
                    }
                    let attr = b3 >> 4;
                    let code = (usize::from(b3 & 0x0F) << 8) + usize::from(self.spriteram[offs]);
                    let flags = self.spriteram[offs + 0x200];
                    let mut sx = i32::from(self.spriteram[offs + 2]);
                    if (attr & 0x02) == 0 {
                        sx -= 0x100;
                    }
                    let sy = 240 - i32::from(self.spriteram[offs + 1]);
                    let color = usize::from((flags & 0x07) | 0x08);
                    draw_tile(
                        rgba,
                        SCREEN_WIDTH,
                        SCREEN_HEIGHT,
                        &self.gfx_sprites,
                        code,
                        &self.palette_rgba,
                        color * 16,
                        sx,
                        sy - VIS_Y_OFFSET,
                        (attr & 4) != 0,
                        (attr & 8) != 0,
                        Some(15),
                    );
                }
            }
        }
    }

    fn render_frame(&self, rgba: &mut [u8]) {
        let (bg_sx, bg_sy, fg_sx, fg_sy, tx_sx, tx_sy) = match self.variant {
            Wc90bVariant::Standard => {
                let bg_sx = 8 * i32::from(self.scrollx[1] & 0x7F) + 256 - 4
                    + i32::from(self.scroll_x_lo & 0x07);
                let bg_sy = i32::from(self.scrolly[1])
                    + 1
                    + if (self.scrollx[1] & 0x80) != 0 { 256 } else { 0 };
                let fg_sx = 8 * i32::from(self.scrollx[0] & 0x7F) + 256 - 6
                    + i32::from((self.scroll_x_lo & 0x38) >> 3);
                let fg_sy = i32::from(self.scrolly[0])
                    + 1
                    + if (self.scrollx[0] & 0x80) != 0 { 256 } else { 0 };
                (bg_sx, bg_sy, fg_sx, fg_sy, 0, 0)
            }
            Wc90bVariant::Eurogael => {
                let fg_sx =
                    (i32::from(self.fg_vram[0xFFC]) | (i32::from(self.fg_vram[0xFFD]) << 8)) + 33;
                let fg_sy =
                    (i32::from(self.fg_vram[0xFFE]) | (i32::from(self.fg_vram[0xFFF]) << 8)) + 1;
                let bg_sx = (i32::from(self.bgscroll_ram[0xF00])
                    | (i32::from(self.bgscroll_ram[0xF01]) << 8))
                    + 33;
                let bg_sy = (i32::from(self.bgscroll_ram[0xF02])
                    | (i32::from(self.bgscroll_ram[0xF03]) << 8))
                    + 1;
                let tx_sx =
                    (i32::from(self.tx_vram[0xFFC]) | (i32::from(self.tx_vram[0xFFD]) << 8)) + 33;
                let tx_sy =
                    (i32::from(self.tx_vram[0xFFE]) | (i32::from(self.tx_vram[0xFFF]) << 8)) + 1;
                (bg_sx, bg_sy, fg_sx, fg_sy, tx_sx, tx_sy)
            }
        };

        self.draw_tilemap_16(rgba, &self.bg_vram, true, bg_sx, bg_sy, false);
        self.draw_sprites(rgba, 1);
        self.draw_tilemap_16(rgba, &self.fg_vram, false, fg_sx, fg_sy, true);
        self.draw_tx(rgba, tx_sx, tx_sy);
        self.draw_sprites(rgba, 0);
    }
}

struct Wc90bMainBus<'a>(&'a mut Wc90bState);
impl Z80Bus for Wc90bMainBus<'_> {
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
    // irq0_line_assert: cleared only by master_irq_ack_r/w, not Z80 acknowledge.
}

struct Wc90bSubBus<'a>(&'a mut Wc90bState);
impl Z80Bus for Wc90bSubBus<'_> {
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
    // irq0_line_assert: cleared only by slave_irq_ack_w, not Z80 acknowledge.
}

struct Wc90bAudioBus<'a>(&'a mut Wc90bState);
impl Z80Bus for Wc90bAudioBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        self.0.audio_read(address)
    }
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        self.0.audio_write(address, value);
    }
    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }
    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }
    fn int(&mut self, _at: u64) -> bool {
        self.0.audio_irq
    }
    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.audio_irq { at } else { u64::MAX }
    }
    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.0.audio_irq = false;
        0xFF
    }
}

/// World Cup '90 / Euro League bootleg (`wc90b`, `eurogael`) arcade board driver.
pub struct Wc90bBoard {
    rom_set: &'static RomSetDesc,
    main_cpu: Z80Cpu,
    sub_cpu: Z80Cpu,
    audio_cpu: Z80Cpu,
    state: Wc90bState,
    framebuffer: Framebuffer,
    audio_mixer: AudioMixer,
    frame_count: u64,
}

impl Wc90bBoard {
    /// Creates a new `wc90b` bootleg board instance from a loaded ROM set and configuration.
    ///
    /// # Errors
    /// Returns an error if required ROM regions are missing.
    pub fn new(roms: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let variant = if roms.desc.shortname == "eurogael" {
            Wc90bVariant::Eurogael
        } else {
            Wc90bVariant::Standard
        };
        let is_eurogael = variant == Wc90bVariant::Eurogael;

        let main_rom = roms.require_region("maincpu")?.to_vec();
        let sub_rom = roms.require_region("sub")?.to_vec();
        let audio_rom = roms.require_region("audiocpu")?.to_vec();
        let chargfx_raw = roms.require_region("chargfx")?;
        let tilegfx_raw = roms.require_region("tilegfx")?;
        let spritegfx_raw = roms.require_region("spritegfx")?;

        let chargfx = Wc90bState::compact_chargfx(chargfx_raw, is_eurogael);
        let tilegfx = Wc90bState::unscramble_tilegfx(tilegfx_raw, is_eurogael);
        let spritegfx: Vec<u8> = spritegfx_raw.iter().map(|&b| b ^ 0xFF).collect();

        let ym_clock_hz = if is_eurogael { 4_000_000 } else { 1_250_000 };

        let state = Wc90bState {
            variant,
            config: *config,
            main_rom,
            sub_rom,
            audio_rom,
            gfx_chars: Wc90bState::decode_wc90b_chars(&chargfx),
            gfx_tiles: Wc90bState::decode_wc90b_16x16(&tilegfx),
            gfx_sprites: Wc90bState::decode_wc90b_16x16(&spritegfx),
            main_ram: [0; 0x2000],
            fg_vram: [0; 0x1000],
            bg_vram: [0; 0x1000],
            bgscroll_ram: [0; 0x1000],
            tx_vram: [0; 0x1000],
            shared_ram: [0; 0x0400],
            sub_ram: [0; 0x1000],
            spriteram: [0; 0x0800],
            sub_extra_ram: [0; 0x0800],
            palette_ram: [0; 0x0800],
            audio_ram: [0; 0x0800],
            palette_rgba: [[0, 0, 0, 0xFF]; PALETTE_COLORS],
            main_bank: 0,
            sub_bank: 0,
            audio_bank: 0,
            scrollx: [0; 2],
            scrolly: [0; 2],
            scroll_x_lo: 0,
            main_irq: false,
            sub_irq: false,
            audio_irq: false,
            audio_nmi_pending: false,
            soundlatch: SoundLatch::default(),
            ym1: Ym2203Unit::new(ym_clock_hz),
            ym2: Ym2203Unit::new(ym_clock_hz),
            msm: Msm5205::new(),
            msm_next: 0,
            msm_toggle: 0,
            msm_accum: 0,
            msm_buf: Vec::with_capacity(128),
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

/// Registry constructor for [`Wc90bBoard`] (`wc90b`).
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_wc90b(
    roms: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(Wc90bBoard::new(roms, config)?))
}

impl ArcadeDriver for Wc90bBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.rom_set
    }

    fn hardware_summary(&self) -> String {
        if self.state.variant == Wc90bVariant::Eurogael {
            "Euro League (Gaelco bootleg): 2x Z80 @ 8 MHz + Z80 @ 5 MHz + 2x YM2203 + MSM5205 (256x224)"
                .to_owned()
        } else {
            "World Cup '90 Bootleg: 2x Z80 @ 7.16 MHz + Z80 @ 5 MHz + 2x YM2203 + MSM5205 (256x224)"
                .to_owned()
        }
    }

    fn reset(&mut self) {
        self.state.reset();
        self.main_cpu.reset();
        self.sub_cpu.reset();
        self.audio_cpu.reset();
        self.framebuffer.clear([0, 0, 0, 0xFF]);
        self.audio_mixer.reset();
        self.frame_count = 0;
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.input = *input;
        self.state.ym1.begin_frame();
        self.state.ym2.begin_frame();
        self.state.msm_buf.clear();

        let base_main_cycles: u64 = match self.state.variant {
            Wc90bVariant::Standard => 119_318, // 14.318181 MHz / 2 / 60
            Wc90bVariant::Eurogael => 133_333, // 8 MHz / 60
        };
        let speed_pct = u64::from(self.state.config.cpu_speed_percent.clamp(25, 400));
        let main_budget =
            ((base_main_cycles * speed_pct) / 100).max(u64::from(WC90B_SLICES_PER_FRAME));
        let audio_budget = WC90B_AUDIO_CYCLES_PER_FRAME;

        let main_start = self.main_cpu.cycles();
        let sub_start = self.sub_cpu.cycles();
        let audio_start = self.audio_cpu.cycles();
        let mut prev_audio_end = 0u64;

        for slice in 0..WC90B_SLICES_PER_FRAME {
            let main_end = (main_budget * u64::from(slice + 1)) / u64::from(WC90B_SLICES_PER_FRAME);
            let audio_end =
                (audio_budget * u64::from(slice + 1)) / u64::from(WC90B_SLICES_PER_FRAME);

            if slice == WC90B_SLICES_PER_FRAME - 4 {
                self.state.main_irq = true;
                self.state.sub_irq = true;
            }

            {
                let mut bus = Wc90bMainBus(&mut self.state);
                self.main_cpu.run(&mut bus, main_start + main_end);
            }
            {
                let mut bus = Wc90bSubBus(&mut self.state);
                self.sub_cpu.run(&mut bus, sub_start + main_end);
            }
            if std::mem::take(&mut self.state.audio_nmi_pending) {
                self.audio_cpu.nmi();
            }
            {
                let mut bus = Wc90bAudioBus(&mut self.state);
                self.audio_cpu.run(&mut bus, audio_start + audio_end);
            }

            let slice_audio = audio_end - prev_audio_end;
            prev_audio_end = audio_end;
            self.state.step_audio_slice(slice_audio, render_audio);
        }

        if render_video {
            let rgba = self.framebuffer.rgba_mut();
            self.state.render_frame(rgba);
        }

        if render_audio {
            let out_samples = self.frame_audio_samples();
            self.audio_mixer.begin_frame(out_samples);
            self.audio_mixer.mix_resampled_mono(&self.state.ym1.buf, DOUBLE);
            self.audio_mixer.mix_resampled_mono(&self.state.ym2.buf, DOUBLE);
            self.audio_mixer.mix_resampled_mono(&self.state.msm_buf, route(0.20, MSM5205));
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
        io.section(*b"WC9B", 1, |io, _| {
            self.main_cpu.state(io);
            self.sub_cpu.state(io);
            self.audio_cpu.state(io);

            self.state.main_ram.state(io);
            self.state.fg_vram.state(io);
            self.state.bg_vram.state(io);
            self.state.bgscroll_ram.state(io);
            self.state.tx_vram.state(io);
            self.state.shared_ram.state(io);
            self.state.sub_ram.state(io);
            self.state.spriteram.state(io);
            self.state.sub_extra_ram.state(io);
            self.state.palette_ram.state(io);
            self.state.audio_ram.state(io);

            self.state.main_bank.state(io);
            self.state.sub_bank.state(io);
            self.state.audio_bank.state(io);
            self.state.scrollx.state(io);
            self.state.scrolly.state(io);
            self.state.scroll_x_lo.state(io);

            self.state.main_irq.state(io);
            self.state.sub_irq.state(io);
            self.state.audio_irq.state(io);
            self.state.audio_nmi_pending.state(io);
            self.state.soundlatch.state(io);
            self.state.ym1.state(io);
            self.state.ym2.state(io);
            self.state.msm.state(io);
            self.state.msm_next.state(io);
            self.state.msm_toggle.state(io);
            self.state.msm_accum.state(io);
            self.state.audio_frac_num.state(io);

            self.audio_mixer.state(io);
            self.frame_count.state(io);

            if io.loading() {
                self.state.rebuild_palette();
            }
        });
    }
}
