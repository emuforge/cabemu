//! Tehkan World Cup, Gridiron Fight, and Tee'd Off arcade board driver (`tehkanwc` family).
//!
//! Hardware overview (from audited MAME `mame0289` BSD-3-Clause `src/mame/tecmo/tehkanwc.cpp`):
//! - Three Z80 CPUs (`maincpu`, `sub`, `audiocpu`) all clocked at `4.608 MHz` (`18.432 MHz / 4`),
//!   sharing `0xC800..=0xEC02` between main and sub CPUs.
//! - Audio: dual AY-3-8910 / YM2149 PSG chips clocked at `1.536 MHz` (`18.432 MHz / 12`) whose
//!   I/O ports drive an external 16-bit ADPCM ROM address counter, plus an OKI MSM5205 4-bit
//!   ADPCM decoder clocked at `384 kHz` (`S48_4B`, `8 kHz` VCK).
//! - Video: `256 x 224` visible (`y = 16..240` of `256 x 256` at `60.6061 Hz`), 768-color
//!   big-endian `xBGR_444` palette, 16x8 scrolled background tilemap, 8x8 two-priority
//!   foreground tilemap, and 256 16x16 sprites.
//! - Controls: dual 2-axis optical trackballs driven by pointer deltas (`FrameInput.pointer`),
//!   left/right analog sticks (`FrameInput.axes[p][0..4]`), and D-pad fallback, plus fire/pass
//!   buttons.
#![forbid(unsafe_code)]

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{MSM5205, route, ssg};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_msm5205::{BitWidth, Msm5205};
use forge_state::{StateIo, Stateful};
use forge_ym2149::{AY_CLOCKS_PER_STEP, Ym2149};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{self, DcBlocker, DecodedGfx, SoundLatch, draw_tile};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Tehkan World Cup / Gridiron Fight / Tee'd Off hardware.
pub const DRIVER_ID: &str = "tehkanwc";

/// Visible framebuffer width in pixels.
const SCREEN_WIDTH: usize = 256;
/// Visible framebuffer height in pixels (`y = 16..240`).
const SCREEN_HEIGHT: usize = 224;
/// Vertical visible-area top crop in raw hardware coordinates.
const VIS_Y_OFFSET: i32 = 16;

/// Master oscillator clock in Hz (`18.432 MHz`).
const MASTER_CLOCK_HZ: u64 = 18_432_000;
/// Z80 CPU clock in Hz (`18.432 MHz / 4 = 4.608 MHz`).
const CPU_CLOCK_HZ: u64 = MASTER_CLOCK_HZ / 4;
/// AY-3-8910 / YM2149 PSG clock in Hz (`18.432 MHz / 12 = 1.536 MHz`).
const PSG_CLOCK_HZ: u64 = MASTER_CLOCK_HZ / 12;
/// MSM5205 master clock in Hz (`384 kHz`, `/48` prescaler = `8 kHz` VCK).
const MSM_CLOCK_HZ: u64 = 384_000;
/// MSM5205 VCK sample rate in Hz (`384_000 / 48 = 8_000 Hz`).
const MSM_VCK_HZ: u64 = MSM_CLOCK_HZ / 48;
/// Exact Z80 cycles per video frame (`384 * 264 * (3/4) = 76_032`).
const CYCLES_PER_FRAME: u64 = 76_032;
/// Exact screen refresh rate (`6_144_000 / (384 * 264) = 60.6060606... Hz`).
const REFRESH_HZ: f64 = 6_144_000.0 / (384.0 * 264.0);
/// Number of inter-CPU synchronization slices per frame (`~970 Hz` quantum).
const SLICES_PER_FRAME: u32 = 16;
/// Number of palette colors (`0xD800..=0xDDFF` = `0x600` bytes = 768 16-bit entries).
const PALETTE_COLORS: usize = 768;

/// Game hardware/input-port variant within the `tehkanwc` board family.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum GameVariant {
    /// Standard Tehkan World Cup (`tehkanwc`, `tehkanwcb`, `tehkanwcc`).
    Tehkanwc,
    /// Earlier PCB / year hack with DSW4/DSW5 on button ports (`tehkanwcd`, `tehkanwch`).
    Tehkanwcd,
    /// Gridiron Fight / All American Football (`gridiron`, `aafootb`).
    Gridiron,
    /// Tee'd Off (`teedoff`, `teedoffj`).
    Teedoff,
}

impl GameVariant {
    fn from_shortname(name: &str) -> Self {
        match name {
            "tehkanwcd" | "tehkanwch" => Self::Tehkanwcd,
            "gridiron" | "aafootb" => Self::Gridiron,
            "teedoff" | "teedoffj" => Self::Teedoff,
            _ => Self::Tehkanwc,
        }
    }
}

/// Native-rate AY-3-8910 runner with boxcar decimation and DC blocking.
#[derive(Clone, Debug)]
struct AyChannelRunner {
    chip: Ym2149,
    addr: u8,
    clock_accum: u64,
    decim_accum: u64,
    box_sum: f32,
    box_count: u32,
    dc: DcBlocker,
    buf: Vec<i16>,
}

impl AyChannelRunner {
    fn new() -> Self {
        Self {
            chip: Ym2149::ay38910(),
            addr: 0,
            clock_accum: 0,
            decim_accum: 0,
            box_sum: 0.0,
            box_count: 0,
            dc: DcBlocker::default(),
            buf: Vec::with_capacity(1024),
        }
    }

    fn reset(&mut self) {
        self.chip = Ym2149::ay38910();
        self.addr = 0;
        self.clock_accum = 0;
        self.decim_accum = 0;
        self.box_sum = 0.0;
        self.box_count = 0;
        self.dc.reset();
        self.buf.clear();
    }

    fn begin_frame(&mut self) {
        self.buf.clear();
    }

    fn step_cpu_cycles(&mut self, cpu_cycles: u64, render_audio: bool) {
        if cpu_cycles == 0 {
            return;
        }
        let step_clocks = u64::from(AY_CLOCKS_PER_STEP);
        self.clock_accum += cpu_cycles * PSG_CLOCK_HZ;
        let denom = CPU_CLOCK_HZ * step_clocks;
        let steps = self.clock_accum / denom;
        self.clock_accum %= denom;
        if steps == 0 {
            return;
        }

        let step_rate = PSG_CLOCK_HZ / step_clocks;
        let out_rate = u64::from(DEFAULT_SAMPLE_RATE);

        if !render_audio {
            self.chip.clock_many((steps * step_clocks) as u32);
            return;
        }

        for _ in 0..steps {
            self.chip.clock_many(step_clocks as u32);
            self.box_sum += self.chip.output();
            self.box_count += 1;
            self.decim_accum += out_rate;
            while self.decim_accum >= step_rate {
                self.decim_accum -= step_rate;
                let avg =
                    if self.box_count > 0 { self.box_sum / (self.box_count as f32) } else { 0.0 };
                self.box_sum = 0.0;
                self.box_count = 0;
                let raw = common::f32_to_i16(avg, 9_000.0);
                let clean = self.dc.process(raw);
                self.buf.push(clean);
            }
        }
    }
}

impl Stateful for AyChannelRunner {
    fn state(&mut self, io: &mut StateIo) {
        self.chip.state(io);
        self.addr.state(io);
        self.clock_accum.state(io);
        self.decim_accum.state(io);
        self.box_sum.state(io);
        self.box_count.state(io);
        self.dc.state(io);
    }
}

/// Shared mutable board state accessed by the three Z80 CPUs.
struct TehkanwcState {
    variant: GameVariant,
    config: DriverConfig,

    // Immutable ROM regions and pre-decoded graphics
    main_rom: Vec<u8>,
    sub_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    adpcm_rom: Vec<u8>,
    gfx_fg: DecodedGfx,
    gfx_spr: DecodedGfx,
    gfx_bg: DecodedGfx,

    // CPU-private and shared RAM
    main_ram: [u8; 0x0800],
    sub_ram: [u8; 0x4800],
    audio_ram: [u8; 0x0800],
    share_ram: [u8; 0x0800],
    videoram: [u8; 0x0400],
    colorram: [u8; 0x0400],
    palette_ram: [u8; 0x0600],
    palette2_ram: [u8; 0x0200],
    videoram2: [u8; 0x0800],
    spriteram: [u8; 0x0400],
    palette_rgba: [[u8; 4]; PALETTE_COLORS],

    // Video registers
    scroll_x: [u8; 2],
    scroll_y: u8,
    flip_x: bool,
    flip_y: bool,
    gridiron_led: [u8; 2],

    // Inter-CPU control, IRQs, and sound latches
    sub_in_reset: bool,
    sub_reset_pulse: bool,
    audio_in_reset: bool,
    audio_reset_pulse: bool,
    main_irq: bool,
    sub_irq: bool,
    audio_irq: bool,
    audio_nmi_pending: bool,
    /// Main CPU cycle of the last sound command (NMI); taken within the slice, not saved.
    audio_nmi_at: u64,
    /// Main CPU cycle where the sound CPU left reset in this slice; not saved.
    audio_release_at: Option<u64>,
    soundlatch: SoundLatch,
    soundlatch2: SoundLatch,

    // Sound chips and ADPCM counter state
    ay1: AyChannelRunner,
    ay2: AyChannelRunner,
    msm: Msm5205,
    msm_data_offs: u16,
    msm_toggle: u8,
    msm_accum: u64,
    msm_buf: Vec<i16>,

    // Optical trackball counters and smooth per-slice accumulators (2 players x [X, Y])
    track_pos: [[u8; 2]; 2],
    track_reset: [[u8; 2]; 2],
    track_frac: [[i32; 2]; 2],
    pending_delta: [[i32; 2]; 2],

    // Tee'd Off edge-triggered coin pulse state
    prev_coin: [bool; 2],
    coin_pulse: [u8; 2],

    // Cached current-frame input snapshot
    input: FrameInput,
    audio_frac_num: u64,
}

impl TehkanwcState {
    fn decode_fg(rom: &[u8]) -> DecodedGfx {
        const PLANES: [usize; 4] = [0, 1, 2, 3];
        const X_OFF: [usize; 8] = [4, 0, 12, 8, 20, 16, 28, 24];
        const Y_OFF: [usize; 8] = [0, 32, 64, 96, 128, 160, 192, 224];
        DecodedGfx::decode(rom, &PLANES, &X_OFF, &Y_OFF, 32 * 8, 512)
    }

    fn decode_sprites(rom: &[u8]) -> DecodedGfx {
        const PLANES: [usize; 4] = [0, 1, 2, 3];
        const X_OFF: [usize; 16] =
            [4, 0, 12, 8, 20, 16, 28, 24, 260, 256, 268, 264, 276, 272, 284, 280];
        const Y_OFF: [usize; 16] =
            [0, 32, 64, 96, 128, 160, 192, 224, 512, 544, 576, 608, 640, 672, 704, 736];
        DecodedGfx::decode(rom, &PLANES, &X_OFF, &Y_OFF, 128 * 8, 512)
    }

    fn decode_bg(rom: &[u8]) -> DecodedGfx {
        const PLANES: [usize; 4] = [0, 1, 2, 3];
        const X_OFF: [usize; 16] =
            [4, 0, 12, 8, 20, 16, 28, 24, 260, 256, 268, 264, 276, 272, 284, 280];
        const Y_OFF: [usize; 8] = [0, 32, 64, 96, 128, 160, 192, 224];
        DecodedGfx::decode(rom, &PLANES, &X_OFF, &Y_OFF, 64 * 8, 1024)
    }

    fn write_palette(&mut self, offset: usize, val: u8) {
        if offset >= self.palette_ram.len() {
            return;
        }
        self.palette_ram[offset] = val;
        let idx = offset >> 1;
        let base = idx << 1;
        self.palette_rgba[idx] =
            common::rgb444_xbgr(self.palette_ram[base], self.palette_ram[base + 1]);
    }

    fn rebuild_palette(&mut self) {
        for idx in 0..PALETTE_COLORS {
            let base = idx << 1;
            self.palette_rgba[idx] =
                common::rgb444_xbgr(self.palette_ram[base], self.palette_ram[base + 1]);
        }
    }

    fn reset(&mut self) {
        self.main_ram.fill(0);
        self.sub_ram.fill(0);
        self.audio_ram.fill(0);
        self.share_ram.fill(0);
        self.videoram.fill(0);
        self.colorram.fill(0);
        self.palette_ram.fill(0);
        self.palette2_ram.fill(0);
        self.videoram2.fill(0);
        self.spriteram.fill(0);
        self.rebuild_palette();

        self.scroll_x = [0; 2];
        self.scroll_y = 0;
        self.flip_x = false;
        self.flip_y = false;
        self.gridiron_led = [0; 2];

        self.sub_in_reset = false;
        self.sub_reset_pulse = false;
        self.audio_in_reset = false;
        self.audio_reset_pulse = false;
        self.main_irq = false;
        self.sub_irq = false;
        self.audio_irq = false;
        self.audio_nmi_pending = false;
        self.audio_nmi_at = 0;
        self.audio_release_at = None;
        self.soundlatch.clear();
        self.soundlatch2.clear();

        self.ay1.reset();
        self.ay2.reset();
        self.msm.reset();
        self.msm.set_bit_width(BitWidth::Bit4);
        self.msm.set_s1_s2(true, false); // S48_4B = 8 kHz @ 384 kHz
        self.msm.set_reset(false);
        self.msm_data_offs = 0;
        self.msm_toggle = 0;
        self.msm_accum = 0;
        self.msm_buf.clear();

        self.track_pos = [[0; 2]; 2];
        self.track_reset = [[0; 2]; 2];
        self.track_frac = [[0; 2]; 2];
        self.pending_delta = [[0; 2]; 2];
        self.prev_coin = [false; 2];
        self.coin_pulse = [0; 2];
        self.audio_frac_num = 0;
    }

    /// Prepares per-frame optical trackball deltas from pointer, left/right analog sticks,
    /// and D-pad inputs for both players.
    fn prepare_trackball_frame(&mut self) {
        let sens = f32::from(self.config.analog_sensitivity_pct.clamp(25, 300)) / 100.0;
        let sens_fp = (sens * 256.0) as i32;

        // Update Tee'd Off coin pulse counters (2..15 frame impulse requirement).
        for p in 0..2 {
            let coin_now = self.input.pads[p].has(ArcadePad::COIN);
            if coin_now && !self.prev_coin[p] {
                self.coin_pulse[p] = 4;
            } else if self.coin_pulse[p] > 0 {
                self.coin_pulse[p] -= 1;
            }
            self.prev_coin[p] = coin_now;
        }

        for p in 0..2 {
            let mut dx_fp: i32 = 0;
            let mut dy_fp: i32 = 0;

            // Pointer deltas feed Player 1 trackball directly.
            if p == 0 {
                dx_fp = dx_fp.saturating_add(
                    (self.input.pointer.dx * 256.0 * sens).clamp(-32_768.0, 32_767.0) as i32,
                );
                dy_fp = dy_fp.saturating_add(
                    (self.input.pointer.dy * 256.0 * sens).clamp(-32_768.0, 32_767.0) as i32,
                );
            }

            // Left and right analog sticks (choose stronger deflection per axis).
            // FrameInput axes: +X = right, +Y = up; trackball Y is +down.
            let lx = i32::from(self.input.axes[p][0]);
            let ly = i32::from(self.input.axes[p][1]);
            let rx = i32::from(self.input.axes[p][2]);
            let ry = i32::from(self.input.axes[p][3]);
            let sx = if lx.abs() >= rx.abs() { lx } else { rx };
            let sy = if ly.abs() >= ry.abs() { ly } else { ry };

            const DEADZONE: i32 = 3_000;
            if sx.abs() > DEADZONE {
                let raw = (sx * 16) >> 7; // up to ~4096 (16 counts/frame at unity)
                dx_fp = dx_fp.saturating_add((raw * sens_fp) >> 8);
            }
            if sy.abs() > DEADZONE {
                let raw = (-sy * 16) >> 7; // negate +up to +down
                dy_fp = dy_fp.saturating_add((raw * sens_fp) >> 8);
            }

            // Digital D-pad fallback for keyboard and gamepad D-pad play.
            let pad = self.input.pads[p];
            let dpad_speed = (14 * sens_fp).clamp(1024, 10_240);
            if pad.has(ArcadePad::LEFT) {
                dx_fp = dx_fp.saturating_sub(dpad_speed);
            }
            if pad.has(ArcadePad::RIGHT) {
                dx_fp = dx_fp.saturating_add(dpad_speed);
            }
            if pad.has(ArcadePad::UP) {
                dy_fp = dy_fp.saturating_sub(dpad_speed);
            }
            if pad.has(ArcadePad::DOWN) {
                dy_fp = dy_fp.saturating_add(dpad_speed);
            }

            self.track_frac[p][0] = self.track_frac[p][0].saturating_add(dx_fp);
            self.track_frac[p][1] = self.track_frac[p][1].saturating_add(dy_fp);

            let whole_x = self.track_frac[p][0] / 256;
            let whole_y = self.track_frac[p][1] / 256;
            self.track_frac[p][0] -= whole_x * 256;
            self.track_frac[p][1] -= whole_y * 256;

            self.pending_delta[p][0] = whole_x.clamp(-63, 63);
            self.pending_delta[p][1] = whole_y.clamp(-63, 63);
        }
    }

    /// Distributes pending trackball counts smoothly across frame slices.
    fn step_trackball_slice(&mut self, slices_remaining: i32) {
        if slices_remaining <= 0 {
            return;
        }
        for p in 0..2 {
            for axis in 0..2 {
                let step = self.pending_delta[p][axis] / slices_remaining;
                self.pending_delta[p][axis] -= step;
                if step != 0 {
                    self.track_pos[p][axis] = self.track_pos[p][axis].wrapping_add(step as u8);
                }
            }
        }
    }

    fn read_track(&self, player: usize, axis: usize) -> u8 {
        self.track_pos[player][axis].wrapping_sub(self.track_reset[player][axis])
    }

    fn write_track_reset(&mut self, player: usize, axis: usize, data: u8) {
        self.track_reset[player][axis] = self.track_pos[player][axis].wrapping_add(data);
    }

    fn read_system(&self) -> u8 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut v = 0x0Fu8; // bits 0..3 active low, bits 4..7 unknown (active high = 0)

        let coin1 = if self.variant == GameVariant::Teedoff {
            self.coin_pulse[0] > 0
        } else {
            p1.has(ArcadePad::COIN) || p1.has(ArcadePad::SERVICE)
        };
        let coin2 = if self.variant == GameVariant::Teedoff {
            self.coin_pulse[1] > 0
        } else {
            p2.has(ArcadePad::COIN)
        };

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
    }

    fn read_p1_but(&self) -> u8 {
        let p1 = self.input.pads[0];
        let mut v = if self.variant == GameVariant::Tehkanwcd {
            // Low nibble carries DSW4 (Difficulty, Timer Speed, Demo Sounds).
            0xF0 | (self.difficulty_bits_twc() | 0x0C)
        } else {
            0xFF
        };
        if p1.has(ArcadePad::BTN1)
            || p1.has(ArcadePad::BTN2)
            || self.input.pointer.left
            || self.input.pointer.right
        {
            v &= !0x20;
        }
        v
    }

    fn read_p2_but(&self) -> u8 {
        let p2 = self.input.pads[1];
        let mut v = 0xFFu8;
        if p2.has(ArcadePad::BTN1) || p2.has(ArcadePad::BTN2) {
            v &= !0x20;
        }
        v
    }

    fn difficulty_bits_twc(&self) -> u8 {
        match self.config.difficulty {
            Difficulty::Easiest | Difficulty::Easy => 0x02,
            Difficulty::Default | Difficulty::Normal => 0x03,
            Difficulty::Hard => 0x01,
            Difficulty::Hardest => 0x00,
        }
    }

    fn read_dsw1(&self) -> u8 {
        match self.variant {
            GameVariant::Tehkanwc => {
                // Active low: bits 0..1 difficulty, bit 2 timer 60/60, bit 3 demo sounds on.
                0xF0 | 0x0C | self.difficulty_bits_twc()
            }
            GameVariant::Tehkanwcd => 0xFF,
            GameVariant::Gridiron | GameVariant::Teedoff => 0xF0,
        }
    }

    fn read_dsw2(&self) -> u8 {
        let default = match self.variant {
            GameVariant::Tehkanwc | GameVariant::Tehkanwcd | GameVariant::Gridiron => 0xFF,
            // Tee'd Off: bit 6 = 0 (Upright cabinet), bit 7 = 1 (Demo sounds on),
            // bits 0..3 = 1C/1C, bits 4..5 = 5 balls => 0xBF.
            GameVariant::Teedoff => 0xBF,
        };
        common::dip_override(self.input.dip_a, self.config.dip_a, default)
    }

    fn read_dsw3(&self) -> u8 {
        let default = match self.variant {
            GameVariant::Teedoff => {
                let diff = match self.config.difficulty {
                    Difficulty::Easiest | Difficulty::Easy => 0x80,
                    Difficulty::Default | Difficulty::Normal => 0xC0,
                    Difficulty::Hard => 0x40,
                    Difficulty::Hardest => 0x00,
                };
                0x3F | diff
            }
            _ => 0xFF,
        };
        common::dip_override(self.input.dip_b, self.config.dip_b, default)
    }

    fn shared_read(&self, addr: u16) -> Option<u8> {
        match addr {
            0xC800..=0xCFFF => Some(self.share_ram[usize::from(addr - 0xC800)]),
            0xD000..=0xD3FF => Some(self.videoram[usize::from(addr - 0xD000)]),
            0xD400..=0xD7FF => Some(self.colorram[usize::from(addr - 0xD400)]),
            0xD800..=0xDDFF => Some(self.palette_ram[usize::from(addr - 0xD800)]),
            0xDE00..=0xDFFF => Some(self.palette2_ram[usize::from(addr - 0xDE00)]),
            0xE000..=0xE7FF => Some(self.videoram2[usize::from(addr - 0xE000)]),
            0xE800..=0xEBFF => Some(self.spriteram[usize::from(addr - 0xE800)]),
            _ => None,
        }
    }

    fn shared_write(&mut self, addr: u16, val: u8) -> bool {
        match addr {
            0xC800..=0xCFFF => self.share_ram[usize::from(addr - 0xC800)] = val,
            0xD000..=0xD3FF => self.videoram[usize::from(addr - 0xD000)] = val,
            0xD400..=0xD7FF => self.colorram[usize::from(addr - 0xD400)] = val,
            0xD800..=0xDDFF => self.write_palette(usize::from(addr - 0xD800), val),
            0xDE00..=0xDFFF => self.palette2_ram[usize::from(addr - 0xDE00)] = val,
            0xE000..=0xE7FF => self.videoram2[usize::from(addr - 0xE000)] = val,
            0xE800..=0xEBFF => self.spriteram[usize::from(addr - 0xE800)] = val,
            0xEC00..=0xEC01 => self.scroll_x[usize::from(addr - 0xEC00)] = val,
            0xEC02 => self.scroll_y = val,
            _ => return false,
        }
        true
    }

    fn main_read(&mut self, addr: u16) -> u8 {
        if addr == 0xDA00 {
            // Tee'd Off unknown/open-bus read at 0xDA00 (must return 0x80 on main CPU).
            return 0x80;
        }
        if let Some(v) = self.shared_read(addr) {
            return v;
        }
        match addr {
            0x0000..=0xBFFF => {
                let idx = usize::from(addr);
                if idx < self.main_rom.len() { self.main_rom[idx] } else { 0xFF }
            }
            0xC000..=0xC7FF => self.main_ram[usize::from(addr - 0xC000)],
            0xF800..=0xF801 => self.read_track(0, usize::from(addr & 1)),
            0xF802 | 0xF806 => self.read_system(),
            0xF803 => self.read_p1_but(),
            0xF810..=0xF811 => self.read_track(1, usize::from(addr & 1)),
            0xF813 => self.read_p2_but(),
            0xF820 => self.soundlatch2.read(),
            0xF840 => self.read_dsw2(),
            0xF850 => self.read_dsw3(),
            0xF860 => 0xFF, // watchdog reset read
            0xF870 => self.read_dsw1(),
            _ => 0xFF,
        }
    }

    fn main_write(&mut self, addr: u16, val: u8, at: u64) {
        if self.shared_write(addr, val) {
            return;
        }
        match addr {
            0xC000..=0xC7FF => self.main_ram[usize::from(addr - 0xC000)] = val,
            0xF800..=0xF801 => self.write_track_reset(0, usize::from(addr & 1), val),
            0xF802 => self.gridiron_led[0] = if (val & 0x80) != 0 { val & 0x7F } else { 0 },
            0xF810..=0xF811 => self.write_track_reset(1, usize::from(addr & 1), val),
            0xF812 => self.gridiron_led[1] = if (val & 0x80) != 0 { val & 0x7F } else { 0 },
            0xF820 => {
                self.soundlatch.write(val);
                // An NMI pulse while the sound CPU is held in reset is lost; one after release
                // is taken even when the reset and the command fall in the same slice.
                if !self.audio_in_reset {
                    self.audio_nmi_pending = true;
                    self.audio_nmi_at = at;
                }
            }
            0xF840 => {
                let reset = val == 0;
                if reset && !self.sub_in_reset {
                    self.sub_reset_pulse = true;
                }
                self.sub_in_reset = reset;
            }
            0xF850 => {
                let reset = val == 0;
                if reset && !self.audio_in_reset {
                    self.audio_reset_pulse = true;
                    self.audio_nmi_pending = false;
                }
                if !reset && self.audio_in_reset {
                    self.audio_release_at = Some(at);
                }
                self.audio_in_reset = reset;
                self.msm.set_reset(reset);
            }
            0xF860 => self.flip_x = (val & 0x40) != 0,
            0xF870 => self.flip_y = (val & 0x40) != 0,
            _ => {}
        }
    }

    fn sub_read(&self, addr: u16) -> u8 {
        if let Some(v) = self.shared_read(addr) {
            return v;
        }
        match addr {
            0x0000..=0x7FFF => {
                let idx = usize::from(addr);
                if idx < self.sub_rom.len() { self.sub_rom[idx] } else { 0xFF }
            }
            0x8000..=0xC7FF => self.sub_ram[usize::from(addr - 0x8000)],
            0xF860 => 0xFF, // watchdog reset read
            _ => 0xFF,
        }
    }

    fn sub_write(&mut self, addr: u16, val: u8) {
        if self.shared_write(addr, val) {
            return;
        }
        if (0x8000..=0xC7FF).contains(&addr) {
            self.sub_ram[usize::from(addr - 0x8000)] = val;
        }
    }

    fn audio_read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x3FFF => {
                let idx = usize::from(addr);
                if idx < self.audio_rom.len() { self.audio_rom[idx] } else { 0xFF }
            }
            0x4000..=0x47FF => self.audio_ram[usize::from(addr - 0x4000)],
            0xC000 => self.soundlatch.read(),
            _ => 0xFF,
        }
    }

    fn audio_write(&mut self, addr: u16, val: u8) {
        match addr {
            0x4000..=0x47FF => self.audio_ram[usize::from(addr - 0x4000)] = val,
            0x8001 => self.msm.set_reset(val == 0),
            0x8002 | 0x8003 => {}
            0xC000 => self.soundlatch2.write(val),
            _ => {}
        }
    }

    fn audio_in(&mut self, port: u16) -> u8 {
        match port & 0xFF {
            0x00 => self.ay1.chip.read(self.ay1.addr),
            0x02 => {
                self.ay2.chip.set_port_a((self.msm_data_offs & 0xFF) as u8);
                self.ay2.chip.set_port_b((self.msm_data_offs >> 8) as u8);
                self.ay2.chip.read(self.ay2.addr)
            }
            _ => 0xFF,
        }
    }

    fn audio_out(&mut self, port: u16, val: u8) {
        // MAME ay8910::data_address_w: offset 0 = data, offset 1 = address.
        match port & 0xFF {
            0x00 => {
                self.ay1.chip.write(self.ay1.addr, val);
                if self.ay1.addr == 14 {
                    self.msm_data_offs = (self.msm_data_offs & 0xFF00) | u16::from(val);
                } else if self.ay1.addr == 15 {
                    self.msm_data_offs = (self.msm_data_offs & 0x00FF) | (u16::from(val) << 8);
                }
            }
            0x01 => self.ay1.addr = val & 0x0F,
            0x02 => self.ay2.chip.write(self.ay2.addr, val),
            0x03 => self.ay2.addr = val & 0x0F,
            _ => {}
        }
    }

    fn step_audio_slice(&mut self, cpu_cycles: u64, render_audio: bool) {
        self.ay1.step_cpu_cycles(cpu_cycles, render_audio);
        self.ay2.step_cpu_cycles(cpu_cycles, render_audio);

        // Advance MSM5205 at 8 kHz VCK (384 kHz / 48).
        self.msm_accum += cpu_cycles * MSM_VCK_HZ;
        let vck_ticks = self.msm_accum / CPU_CLOCK_HZ;
        self.msm_accum %= CPU_CLOCK_HZ;
        for _ in 0..vck_ticks {
            let sample = if self.msm.is_reset() {
                0
            } else {
                let idx = usize::from(self.msm_data_offs & 0x7FFF);
                let byte = if idx < self.adpcm_rom.len() { self.adpcm_rom[idx] } else { 0 };
                let nibble = if self.msm_toggle == 0 {
                    (byte >> 4) & 0x0F
                } else {
                    self.msm_data_offs = self.msm_data_offs.wrapping_add(1);
                    byte & 0x0F
                };
                self.msm_toggle ^= 1;
                self.msm.write_data(nibble);
                self.msm.step_vck()
            };
            if render_audio {
                self.msm_buf.push(sample);
            }
        }
    }

    /// Renders BG tilemap, FG category 0, sprites, and FG category 1 into `rgba`.
    fn render_frame(&self, rgba: &mut [u8]) {
        // 1. Background tilemap (32 x 32 tiles of 16 x 8 = 512 x 256, opaque).
        let scroll_x = (i32::from(self.scroll_x[0]) + 256 * i32::from(self.scroll_x[1])) & 511;
        let scroll_y = i32::from(self.scroll_y) & 255;

        for vy in 0..SCREEN_HEIGHT {
            let raw_y = (vy as i32) + VIS_Y_OFFSET;
            let sy_screen = if self.flip_y { 255 - raw_y } else { raw_y };
            let map_y = (sy_screen + scroll_y) & 255;
            let ty = (map_y >> 3) as usize;
            let tile_py = (map_y & 7) as usize;
            let dst_row = vy * SCREEN_WIDTH;

            for vx in 0..SCREEN_WIDTH {
                let sx_screen = if self.flip_x { 255 - (vx as i32) } else { vx as i32 };
                let map_x = (sx_screen + scroll_x) & 511;
                let tx = (map_x >> 4) as usize;
                let tile_px = (map_x & 15) as usize;

                let offs = (ty * 32 + tx) * 2;
                let attr = self.videoram2[offs + 1];
                let code = usize::from(self.videoram2[offs]) + (usize::from(attr & 0x30) << 4);
                let color = usize::from(attr & 0x0F);
                let fx = (attr & 0x40) != 0;
                let fy = (attr & 0x80) != 0;

                let tile = self.gfx_bg.tile(code);
                let src_x = if fx { 15 - tile_px } else { tile_px };
                let src_y = if fy { 7 - tile_py } else { tile_py };
                let pen = tile[src_y * 16 + src_x];
                let cidx = 512 + color * 16 + usize::from(pen);
                let color_rgba = self.palette_rgba[cidx];
                let off = (dst_row + vx) * 4;
                rgba[off..off + 4].copy_from_slice(&color_rgba);
            }
        }

        // 2. Foreground tilemap category 0 (attr bit 5 set, behind sprites).
        self.render_fg_category(rgba, true);

        // 3. Sprites (256 entries x 4 bytes, 16x16, transparent pen 0).
        for offs in (0..self.spriteram.len()).step_by(4) {
            let attr = self.spriteram[offs + 1];
            let code = usize::from(self.spriteram[offs]) + (usize::from(attr & 0x08) << 5);
            let color = usize::from(attr & 0x07);
            let mut flipx = (attr & 0x40) != 0;
            let mut flipy = (attr & 0x80) != 0;
            let mut sx = i32::from(self.spriteram[offs + 2]) + (i32::from(attr & 0x20) << 3) - 128;
            let mut sy = i32::from(self.spriteram[offs + 3]);

            if self.flip_x {
                sx = 240 - sx;
                flipx = !flipx;
            }
            if self.flip_y {
                sy = 240 - sy;
                flipy = !flipy;
            }

            draw_tile(
                rgba,
                SCREEN_WIDTH,
                SCREEN_HEIGHT,
                &self.gfx_spr,
                code,
                &self.palette_rgba,
                256 + color * 16,
                sx,
                sy - VIS_Y_OFFSET,
                flipx,
                flipy,
                Some(0),
            );
        }

        // 4. Foreground tilemap category 1 (attr bit 5 clear, above sprites).
        self.render_fg_category(rgba, false);
    }

    fn render_fg_category(&self, rgba: &mut [u8], behind_sprites: bool) {
        for ty in 0..32usize {
            for tx in 0..32usize {
                let idx = ty * 32 + tx;
                let attr = self.colorram[idx];
                let is_behind = (attr & 0x20) != 0;
                if is_behind != behind_sprites {
                    continue;
                }
                let code = usize::from(self.videoram[idx]) + (usize::from(attr & 0x10) << 4);
                let color = usize::from(attr & 0x0F);
                let mut fx = (attr & 0x40) != 0;
                let mut fy = (attr & 0x80) != 0;

                let mut sx = (tx as i32) * 8;
                let mut sy = (ty as i32) * 8;
                if self.flip_x {
                    sx = 248 - sx;
                    fx = !fx;
                }
                if self.flip_y {
                    sy = 248 - sy;
                    fy = !fy;
                }

                draw_tile(
                    rgba,
                    SCREEN_WIDTH,
                    SCREEN_HEIGHT,
                    &self.gfx_fg,
                    code,
                    &self.palette_rgba,
                    color * 16,
                    sx,
                    sy - VIS_Y_OFFSET,
                    fx,
                    fy,
                    Some(0),
                );
            }
        }
    }
}

struct MainBus<'a>(&'a mut TehkanwcState);

impl Z80Bus for MainBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        self.0.main_read(address)
    }
    fn write(&mut self, address: u16, value: u8, at: u64) {
        self.0.main_write(address, value, at);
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

struct SubBus<'a>(&'a mut TehkanwcState);

impl Z80Bus for SubBus<'_> {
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

struct AudioBus<'a>(&'a mut TehkanwcState);

impl Z80Bus for AudioBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        self.0.audio_read(address)
    }
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        self.0.audio_write(address, value);
    }
    fn input(&mut self, port: u16, _at: u64) -> u8 {
        self.0.audio_in(port)
    }
    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        self.0.audio_out(port, value);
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

/// Tehkan World Cup / Gridiron Fight / Tee'd Off arcade board driver.
pub struct TehkanwcBoard {
    rom_set: &'static RomSetDesc,
    main_cpu: Z80Cpu,
    sub_cpu: Z80Cpu,
    audio_cpu: Z80Cpu,
    state: TehkanwcState,
    framebuffer: Framebuffer,
    audio_mixer: AudioMixer,
    frame_count: u64,
}

impl TehkanwcBoard {
    /// Creates a new Tehkan World Cup family board from a loaded ROM set and config.
    ///
    /// # Errors
    /// Returns an error string if required ROM regions are missing.
    pub fn new(roms: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_rom = roms.require_region("maincpu")?.to_vec();
        let sub_rom = roms.require_region("sub")?.to_vec();
        let audio_rom = roms.require_region("audiocpu")?.to_vec();
        let gfx1 = roms.require_region("gfx1")?;
        let gfx2 = roms.require_region("gfx2")?;
        let gfx3 = roms.require_region("gfx3")?;
        let adpcm_rom = roms.region("adpcm").map(|s| s.to_vec()).unwrap_or_default();

        let variant = GameVariant::from_shortname(roms.desc.shortname);
        let state = TehkanwcState {
            variant,
            config: *config,
            main_rom,
            sub_rom,
            audio_rom,
            adpcm_rom,
            gfx_fg: TehkanwcState::decode_fg(gfx1),
            gfx_spr: TehkanwcState::decode_sprites(gfx2),
            gfx_bg: TehkanwcState::decode_bg(gfx3),
            main_ram: [0; 0x0800],
            sub_ram: [0; 0x4800],
            audio_ram: [0; 0x0800],
            share_ram: [0; 0x0800],
            videoram: [0; 0x0400],
            colorram: [0; 0x0400],
            palette_ram: [0; 0x0600],
            palette2_ram: [0; 0x0200],
            videoram2: [0; 0x0800],
            spriteram: [0; 0x0400],
            palette_rgba: [[0, 0, 0, 0xFF]; PALETTE_COLORS],
            scroll_x: [0; 2],
            scroll_y: 0,
            flip_x: false,
            flip_y: false,
            gridiron_led: [0; 2],
            sub_in_reset: false,
            sub_reset_pulse: false,
            audio_in_reset: false,
            audio_reset_pulse: false,
            main_irq: false,
            sub_irq: false,
            audio_irq: false,
            audio_nmi_pending: false,
            audio_nmi_at: 0,
            audio_release_at: None,
            soundlatch: SoundLatch::default(),
            soundlatch2: SoundLatch::default(),
            ay1: AyChannelRunner::new(),
            ay2: AyChannelRunner::new(),
            msm: Msm5205::new(),
            msm_data_offs: 0,
            msm_toggle: 0,
            msm_accum: 0,
            msm_buf: Vec::with_capacity(256),
            track_pos: [[0; 2]; 2],
            track_reset: [[0; 2]; 2],
            track_frac: [[0; 2]; 2],
            pending_delta: [[0; 2]; 2],
            prev_coin: [false; 2],
            coin_pulse: [0; 2],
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
        let denom = (REFRESH_HZ * 1_000_000.0).round() as u64;
        let total = u64::from(DEFAULT_SAMPLE_RATE) * 1_000_000 + self.state.audio_frac_num;
        let count = total / denom;
        self.state.audio_frac_num = total % denom;
        count as usize
    }
}

/// Registry constructor for [`TehkanwcBoard`].
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_driver(
    roms: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(TehkanwcBoard::new(roms, config)?))
}

impl ArcadeDriver for TehkanwcBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.rom_set
    }

    fn hardware_summary(&self) -> String {
        "Tehkan World Cup: 3x Z80 @ 4.608 MHz + 2x AY-3-8910 + MSM5205 (256x224)".to_owned()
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
        self.state.prepare_trackball_frame();
        self.state.ay1.begin_frame();
        self.state.ay2.begin_frame();
        self.state.msm_buf.clear();

        let speed_pct = u64::from(self.state.config.cpu_speed_percent.clamp(25, 400));
        let frame_cycles = ((CYCLES_PER_FRAME * speed_pct) / 100).max(u64::from(SLICES_PER_FRAME));

        let main_start = self.main_cpu.cycles();
        let mut sub_target = self.sub_cpu.cycles();
        let mut audio_target = self.audio_cpu.cycles();
        let mut prev_slice_end = 0u64;

        for slice in 0..SLICES_PER_FRAME {
            let remaining = (SLICES_PER_FRAME - slice) as i32;
            self.state.step_trackball_slice(remaining);

            let slice_start_abs = main_start + prev_slice_end;
            let slice_end = (frame_cycles * u64::from(slice + 1)) / u64::from(SLICES_PER_FRAME);
            let slice_len = slice_end - prev_slice_end;
            let slice_end_abs = main_start + slice_end;
            prev_slice_end = slice_end;

            // Trigger VBlank IRQs at the end of the active display (slice 14 of 16).
            if slice == SLICES_PER_FRAME - 2 {
                self.state.main_irq = true;
                if !self.state.sub_in_reset {
                    self.state.sub_irq = true;
                }
                if !self.state.audio_in_reset {
                    self.state.audio_irq = true;
                }
            }

            {
                let mut bus = MainBus(&mut self.state);
                self.main_cpu.run(&mut bus, main_start + slice_end);
            }

            if std::mem::take(&mut self.state.sub_reset_pulse) {
                self.sub_cpu.reset();
                self.state.sub_irq = false;
                sub_target = self.sub_cpu.cycles();
            }
            if !self.state.sub_in_reset {
                sub_target += slice_len;
                let mut bus = SubBus(&mut self.state);
                self.sub_cpu.run(&mut bus, sub_target);
            } else {
                sub_target = self.sub_cpu.cycles();
            }

            if std::mem::take(&mut self.state.audio_reset_pulse) {
                self.audio_cpu.reset();
                self.state.audio_irq = false;
                audio_target = self.audio_cpu.cycles();
            }
            if !self.state.audio_in_reset {
                // The sound CPU starts at its release and takes the command NMI at the main
                // CPU's write: the program sets its stack in between.
                let (base_audio, base_main) = match self.state.audio_release_at.take() {
                    Some(at) => (self.audio_cpu.cycles(), at.clamp(slice_start_abs, slice_end_abs)),
                    None => (audio_target, slice_start_abs),
                };
                audio_target = base_audio + (slice_end_abs - base_main);
                if std::mem::take(&mut self.state.audio_nmi_pending) {
                    let nmi_at = self.state.audio_nmi_at.clamp(base_main, slice_end_abs);
                    let mut bus = AudioBus(&mut self.state);
                    self.audio_cpu.run(&mut bus, base_audio + (nmi_at - base_main));
                    self.audio_cpu.nmi();
                }
                let mut bus = AudioBus(&mut self.state);
                self.audio_cpu.run(&mut bus, audio_target);
            } else {
                audio_target = self.audio_cpu.cycles();
            }
            self.state.audio_release_at = None;

            self.state.step_audio_slice(slice_len, render_audio);
        }

        if render_video {
            let rgba = self.framebuffer.rgba_mut();
            self.state.render_frame(rgba);
        }

        if render_audio {
            let out_samples = self.frame_audio_samples();
            self.audio_mixer.begin_frame(out_samples);
            self.audio_mixer.mix_resampled_mono(&self.state.ay1.buf, route(0.25, ssg(9_000.0)));
            self.audio_mixer.mix_resampled_mono(&self.state.ay2.buf, route(0.25, ssg(9_000.0)));
            self.audio_mixer.mix_resampled_mono(&self.state.msm_buf, route(0.45, MSM5205));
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
        60
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.state.main_ram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TKWC", 1, |io, _| {
            self.main_cpu.state(io);
            self.sub_cpu.state(io);
            self.audio_cpu.state(io);

            self.state.main_ram.state(io);
            self.state.sub_ram.state(io);
            self.state.audio_ram.state(io);
            self.state.share_ram.state(io);
            self.state.videoram.state(io);
            self.state.colorram.state(io);
            self.state.palette_ram.state(io);
            self.state.palette2_ram.state(io);
            self.state.videoram2.state(io);
            self.state.spriteram.state(io);

            self.state.scroll_x.state(io);
            self.state.scroll_y.state(io);
            self.state.flip_x.state(io);
            self.state.flip_y.state(io);
            self.state.gridiron_led.state(io);

            self.state.sub_in_reset.state(io);
            self.state.sub_reset_pulse.state(io);
            self.state.audio_in_reset.state(io);
            self.state.audio_reset_pulse.state(io);
            self.state.main_irq.state(io);
            self.state.sub_irq.state(io);
            self.state.audio_irq.state(io);
            self.state.audio_nmi_pending.state(io);
            self.state.soundlatch.state(io);
            self.state.soundlatch2.state(io);

            self.state.ay1.state(io);
            self.state.ay2.state(io);
            self.state.msm.state(io);
            self.state.msm_data_offs.state(io);
            self.state.msm_toggle.state(io);
            self.state.msm_accum.state(io);

            self.state.track_pos.state(io);
            self.state.track_reset.state(io);
            self.state.track_frac.state(io);
            self.state.pending_delta.state(io);
            self.state.prev_coin.state(io);
            self.state.coin_pulse.state(io);
            self.state.audio_frac_num.state(io);

            self.audio_mixer.state(io);
            self.frame_count.state(io);

            if io.loading() {
                self.state.rebuild_palette();
            }
        });
    }
}
