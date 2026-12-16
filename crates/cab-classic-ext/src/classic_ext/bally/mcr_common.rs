//! Shared hardware primitives for Bally Midway MCR 1/2/3/Mono/68k boards:
//! - Zilog Z80 CTC (4-channel counter/timer with IM2 daisy-chain vectoring)
//! - National Semiconductor ADC0844 4-channel 8-bit A/D converter
//! - MCR tile/sprite ROM decoders (`mcr_bg_layout`, `mcr_sprite_layout`, Spy Hunter layouts)
//! - MCR 9-bit `xRBG_333` and 12-bit `xRBG_444` palette converters
//! - Modern gamepad adaptation helpers (spinner, trackball, racing wheel/pedal/shifter, 49-way)

use forge_state::{StateIo, Stateful};

use crate::{ArcadePad, FrameInput};

// ---------------------------------------------------------------------------
// Zilog Z80 CTC (4-Channel Counter/Timer Circuit)
// ---------------------------------------------------------------------------

/// Single channel of a Zilog Z80 CTC.
#[derive(Clone, Debug, Default)]
struct CtcChannel {
    control: u8,
    time_constant: u8,
    down_counter: u8,
    prescaler_count: u16,
    waiting_for_tc: bool,
    running: bool,
    irq_pending: bool,
    last_trg: bool,
    /// Acknowledged and not yet ended by `RETI`: it holds off this channel and lower ones.
    in_service: bool,
}

impl Stateful for CtcChannel {
    fn state(&mut self, io: &mut StateIo) {
        self.control.state(io);
        self.time_constant.state(io);
        self.down_counter.state(io);
        self.prescaler_count.state(io);
        self.waiting_for_tc.state(io);
        self.running.state(io);
        self.irq_pending.state(io);
        self.last_trg.state(io);
    }
}

/// Zilog Z80 CTC 4-channel counter/timer controller with IM2 interrupt vectoring.
///
/// On Midway MCR boards, channel 0 ZC/TO0 cascades into channel 1 `TRG1`, channel 2 `TRG2`
/// receives VBLANK pulses (twice per 30 Hz interlaced frame), and channel 3 `TRG3` receives
/// the 30 Hz `493` vertical sync pulse.
#[derive(Clone, Debug)]
pub struct Z80Ctc {
    channels: [CtcChannel; 4],
    vector_base: u8,
    /// When `true`, ZC/TO0 automatically pulses channel 1's `TRG1` input.
    pub cascade_ch0_to_ch1: bool,
}

impl Default for Z80Ctc {
    fn default() -> Self {
        Self::new(true)
    }
}

impl Z80Ctc {
    /// Creates a freshly reset Z80 CTC.
    #[must_use]
    pub fn new(cascade_ch0_to_ch1: bool) -> Self {
        Self {
            channels: core::array::from_fn(|_| CtcChannel::default()),
            vector_base: 0,
            cascade_ch0_to_ch1,
        }
    }

    /// Resets all 4 CTC channels and clears pending interrupts.
    pub fn reset(&mut self) {
        for ch in &mut self.channels {
            *ch = CtcChannel::default();
        }
        self.vector_base = 0;
    }

    /// Reads the current down-counter of channel `ch & 3`.
    #[must_use]
    pub fn read(&self, ch: u8) -> u8 {
        self.channels[usize::from(ch & 3)].down_counter
    }

    /// Writes a control word, interrupt vector, or time constant to channel `ch & 3`.
    pub fn write(&mut self, ch: u8, val: u8) {
        let idx = usize::from(ch & 3);
        let c = &mut self.channels[idx];
        if c.waiting_for_tc {
            c.time_constant = val;
            c.waiting_for_tc = false;
            let reset_pending = (c.control & 0x02) != 0 || !c.running;
            c.control &= !0x02;
            if reset_pending {
                c.down_counter = val;
                c.prescaler_count = 0;
                // In timer mode, bit 3 == 0 starts automatically; bit 3 == 1 waits for trigger.
                // In counter mode (bit 6 == 1), it is always armed for external trigger edges.
                c.running = (c.control & 0x40) != 0 || (c.control & 0x08) == 0;
            }
            return;
        }

        if (val & 0x01) == 0 {
            // Interrupt vector write (bits 7..3 set base vector for all 4 channels).
            self.vector_base = val & 0xF8;
            return;
        }

        // Control word write.
        c.control = val;
        if (val & 0x80) == 0 {
            c.irq_pending = false;
        }
        if (val & 0x02) != 0 {
            c.running = false;
            c.irq_pending = false;
            c.prescaler_count = 0;
        }
        if (val & 0x04) != 0 {
            c.waiting_for_tc = true;
        }
    }

    /// Drives the external trigger input `TRG` of channel `ch & 3`.
    pub fn trigger(&mut self, ch: u8, high: bool) {
        let idx = usize::from(ch & 3);
        let rising_edge = (self.channels[idx].control & 0x10) != 0;
        let prev = self.channels[idx].last_trg;
        self.channels[idx].last_trg = high;

        if high == prev || high != rising_edge {
            return;
        }

        let is_counter = (self.channels[idx].control & 0x40) != 0;
        if !is_counter {
            // Timer mode: trigger starts a timer configured with bit 3 = 1 (wait for trigger).
            if !self.channels[idx].running
                && (self.channels[idx].control & 0x08) != 0
                && !self.channels[idx].waiting_for_tc
                && (self.channels[idx].control & 0x02) == 0
            {
                self.channels[idx].running = true;
                self.channels[idx].prescaler_count = 0;
            }
            return;
        }

        if self.channels[idx].running {
            self.decrement_channel(idx);
        }
    }

    /// Pulses external trigger `TRG` of channel `ch` high then low (matching MAME `trg(1); trg(0)`).
    pub fn pulse_trigger(&mut self, ch: u8) {
        self.trigger(ch, true);
        self.trigger(ch, false);
    }

    /// Advances all timer-mode CTC channels by `cycles` CPU clock cycles.
    pub fn step(&mut self, cycles: u32) {
        for idx in 0..4 {
            let c = &self.channels[idx];
            if !c.running || (c.control & 0x40) != 0 {
                continue;
            }
            let prescale = if (c.control & 0x20) != 0 { 256u32 } else { 16u32 };
            let total = u32::from(c.prescaler_count) + cycles;
            let ticks = total / prescale;
            self.channels[idx].prescaler_count = (total % prescale) as u16;
            for _ in 0..ticks {
                self.decrement_channel(idx);
            }
        }
    }

    fn decrement_channel(&mut self, idx: usize) {
        let c = &mut self.channels[idx];
        c.down_counter = c.down_counter.wrapping_sub(1);
        if c.down_counter == 0 {
            c.down_counter = c.time_constant;
            if (c.control & 0x80) != 0 {
                c.irq_pending = true;
            }
            if idx == 0 && self.cascade_ch0_to_ch1 {
                self.pulse_trigger(1);
            }
        }
    }

    /// Whether the CTC holds `/INT` low: a channel has an interrupt pending and no channel of
    /// higher or equal priority is in service (the Z80 daisy chain: channel 0 first).
    #[inline]
    #[must_use]
    pub fn irq_pending(&self) -> bool {
        for ch in &self.channels {
            if ch.in_service {
                return false;
            }
            if ch.irq_pending {
                return true;
            }
        }
        false
    }

    /// The CPU ran `RETI` (`ED 4D`, which the CTC reads off the data bus): the channel in
    /// service ends its interrupt.
    pub fn reti(&mut self) {
        if let Some(ch) = self.channels.iter_mut().find(|c| c.in_service) {
            ch.in_service = false;
        }
    }

    /// Acknowledges the highest-priority pending channel interrupt and returns its IM2 vector.
    pub fn acknowledge(&mut self) -> u8 {
        for (idx, ch) in self.channels.iter_mut().enumerate() {
            if ch.in_service {
                break;
            }
            if ch.irq_pending {
                ch.irq_pending = false;
                ch.in_service = true;
                return self.vector_base | ((idx as u8) << 1);
            }
        }
        self.vector_base
    }
}

impl Stateful for Z80Ctc {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"ZCTC", 2, |io, v| {
            for ch in &mut self.channels {
                ch.state(io);
            }
            self.vector_base.state(io);
            if v >= 2 {
                for ch in &mut self.channels {
                    ch.in_service.state(io);
                }
            }
        });
    }
}

// ---------------------------------------------------------------------------
// National Semiconductor ADC0844 4-Channel 8-Bit A/D Converter
// (Used by Max RPM and Spy Hunter II)
// ---------------------------------------------------------------------------

/// 4-channel 8-bit A/D converter (`ADC0844`) used on Max RPM and Spy Hunter II.
#[derive(Clone, Debug, Default)]
pub struct Adc0844 {
    channel: u8,
    latched: u8,
}

impl Adc0844 {
    /// Resets channel selection and latched reading.
    pub fn reset(&mut self) {
        self.channel = 0;
        self.latched = 0x80;
    }

    /// Writes the 4-bit mux control nibble (`bits 0..=1` select channel `0..=3`).
    pub fn write(&mut self, mux: u8, inputs: [u8; 4]) {
        self.channel = mux & 0x03;
        self.latched = inputs[usize::from(self.channel)];
    }

    /// Reads the currently latched conversion byte.
    #[inline]
    #[must_use]
    pub const fn read(&self) -> u8 {
        self.latched
    }
}

impl Stateful for Adc0844 {
    fn state(&mut self, io: &mut StateIo) {
        self.channel.state(io);
        self.latched.state(io);
    }
}

// ---------------------------------------------------------------------------
// Palette & GFX Decoding Helpers
// ---------------------------------------------------------------------------

/// Expands a 3-bit channel (`0..=7`) to 8-bit (`0..=255`).
#[inline]
#[must_use]
pub const fn pal3bit(v: u16) -> u8 {
    let c = (v & 7) as u8;
    (c << 5) | (c << 2) | (c >> 1)
}

/// Expands a 4-bit channel (`0..=15`) to 8-bit (`0..=255`).
#[inline]
#[must_use]
pub const fn pal4bit(v: u16) -> u8 {
    let c = (v & 15) as u8;
    (c << 4) | c
}

/// Converts a 9-bit MCR `xRBG_333` palette entry (`R` bits 8..6, `B` bits 5..3, `G` bits 2..0)
/// to packed RGBA8888 `[r, g, b, 0xFF]`.
#[inline]
#[must_use]
pub const fn mcr_rbg333_to_rgba(data: u16) -> [u8; 4] {
    [pal3bit(data >> 6), pal3bit(data), pal3bit(data >> 3), 0xFF]
}

/// Converts a 12-bit MCR-I `xRBG_444` palette entry (`R` bits 11..8, `B` bits 7..4, `G` bits 3..0)
/// to packed RGBA8888 `[r, g, b, 0xFF]`.
#[inline]
#[must_use]
pub const fn mcr_rbg444_to_rgba(data: u16) -> [u8; 4] {
    [pal4bit(data >> 8), pal4bit(data), pal4bit(data >> 4), 0xFF]
}

/// Converts a 15-bit `xRGB_555` / `xRBG_555` Zwackery palette entry (`R` 14..10, `G` 9..5, `B` 4..0)
/// to packed RGBA8888.
#[inline]
#[must_use]
pub const fn pal5bit(v: u16) -> u8 {
    let c = (v & 31) as u8;
    (c << 3) | (c >> 2)
}

/// Decodes MCR 8x8 4bpp background tiles (`mcr_bg_layout`) into a flat array of `tile_count * 64`
/// 4-bit pen indices.
#[must_use]
pub fn decode_mcr_bg_tiles(rom: &[u8]) -> (Vec<u8>, usize) {
    let half = rom.len() / 2;
    let count = half / 16;
    let mut out = vec![0u8; count * 64];
    for code in 0..count {
        let base = code * 16;
        let dst_base = code * 64;
        for y in 0..8 {
            for x in 0..8 {
                let off = base + y * 2 + (x >> 2);
                let shift = 6 - 2 * (x & 3);
                let hi = (rom[half + off] >> shift) & 3;
                let lo = (rom[off] >> shift) & 3;
                out[dst_base + y * 8 + x] = (hi << 2) | lo;
            }
        }
    }
    (out, count)
}

/// Decodes MCR 32x32 4bpp sprites (`mcr_sprite_layout`) into a flat array of `sprite_count * 1024`
/// 4-bit pen indices.
#[must_use]
pub fn decode_mcr_sprites(rom: &[u8]) -> (Vec<u8>, usize) {
    let quarter = rom.len() / 4;
    let count = quarter / 128;
    let mut out = vec![0u8; count * 1024];
    for code in 0..count {
        let dst_base = code * 1024;
        let tile_off = code * 128;
        for y in 0..32 {
            let row_off = tile_off + y * 4;
            let dst_row = dst_base + y * 32;
            for x in 0..32 {
                let q = (x >> 1) & 3;
                let b_in_row = x >> 3;
                let byte = rom[q * quarter + row_off + b_in_row];
                let pen = if (x & 1) == 0 { byte >> 4 } else { byte & 0x0F };
                out[dst_row + x] = pen;
            }
        }
    }
    (out, count)
}

/// Decodes Spy Hunter / Crater Raider 32x16 source tiles (drawn 2x2 as 64x32, `spyhunt_charlayout`).
#[must_use]
pub fn decode_spyhunt_bg_tiles(rom: &[u8]) -> (Vec<u8>, usize) {
    let half = rom.len() / 2;
    let count = half / 128;
    let mut out = vec![0u8; count * 32 * 16];
    for code in 0..count {
        let base = code * 128;
        let dst_base = code * 32 * 16;
        for y in 0..16 {
            for x in 0..32 {
                let off = base + y * 8 + (x >> 2);
                let shift = 6 - 2 * (x & 3);
                let hi = (rom[half + off] >> shift) & 3;
                let lo = (rom[off] >> shift) & 3;
                out[dst_base + y * 32 + x] = (hi << 2) | lo;
            }
        }
    }
    (out, count)
}

/// Decodes Spy Hunter 8x8 2bpp alpha overlay tiles (drawn 2x2 as 16x16, `spyhunt_alphalayout`).
#[must_use]
pub fn decode_spyhunt_alpha_tiles(rom: &[u8]) -> (Vec<u8>, usize) {
    let count = rom.len() / 16;
    let mut out = vec![0u8; count * 64];
    for code in 0..count {
        let base = code * 16;
        let dst_base = code * 64;
        for y in 0..8 {
            for x in 0..8 {
                let off = base + y * 2 + (x >> 2);
                let shift = 6 - 2 * (x & 3);
                out[dst_base + y * 8 + x] = (rom[off] >> shift) & 3;
            }
        }
    }
    (out, count)
}

// ---------------------------------------------------------------------------
// Modern Gamepad Helpers (Spinner, Trackball, Racing, 49-Way Joystick)
// ---------------------------------------------------------------------------

/// Computes a signed spinner delta for player `player` combining:
/// - Mouse/Pointer `dx` (player 0)
/// - Right Analog Stick X (`axes[p][2]`)
/// - Shoulder buttons `L1` (`BTN5`) / `R1` (`BTN6`)
/// - Optional fallback `BTN2`/`BTN3` or D-pad `LEFT`/`RIGHT` when `allow_dpad` is `true`
#[must_use]
pub fn spinner_delta(input: &FrameInput, player: usize, allow_dpad: bool, scale: f32) -> f32 {
    let pad = input.pads[player];
    let axes = input.axes[player];
    let mut delta = 0.0f32;
    if player == 0 {
        delta += input.pointer.dx * 0.65;
    }
    let rx = f32::from(axes[2]) / 32767.0;
    if rx.abs() > 0.15 {
        delta += rx * 6.0;
    }
    if allow_dpad {
        let lx = f32::from(axes[0]) / 32767.0;
        if lx.abs() > 0.15 {
            delta += lx * 6.0;
        }
        if pad.has(ArcadePad::LEFT) {
            delta -= 4.5;
        }
        if pad.has(ArcadePad::RIGHT) {
            delta += 4.5;
        }
    }
    if pad.has(ArcadePad::BTN5) {
        delta -= 4.5;
    }
    if pad.has(ArcadePad::BTN6) {
        delta += 4.5;
    }
    delta * scale
}

/// Computes a trackball `(dx, dy)` delta for player `player` combining Mouse/Pointer,
/// Right Stick, Left Stick, and D-pad.
#[must_use]
pub fn trackball_delta(input: &FrameInput, player: usize, include_dpad: bool) -> (f32, f32) {
    let pad = input.pads[player];
    let axes = input.axes[player];
    let mut dx = 0.0f32;
    let mut dy = 0.0f32;
    if player == 0 {
        dx += input.pointer.dx * 0.7;
        dy += input.pointer.dy * 0.7;
    }
    let rx = f32::from(axes[2]) / 32767.0;
    let ry = f32::from(axes[3]) / 32767.0;
    if rx.abs() > 0.15 {
        dx += rx * 5.0;
    }
    if ry.abs() > 0.15 {
        // Host axes have +Y = up; screen/trackball +Y is down.
        dy -= ry * 5.0;
    }
    if include_dpad {
        let lx = f32::from(axes[0]) / 32767.0;
        let ly = f32::from(axes[1]) / 32767.0;
        if lx.abs() > 0.15 {
            dx += lx * 5.0;
        }
        if ly.abs() > 0.15 {
            dy -= ly * 5.0;
        }
        if pad.has(ArcadePad::LEFT) {
            dx -= 4.0;
        }
        if pad.has(ArcadePad::RIGHT) {
            dx += 4.0;
        }
        if pad.has(ArcadePad::UP) {
            dy -= 4.0;
        }
        if pad.has(ArcadePad::DOWN) {
            dy += 4.0;
        }
    }
    (dx, dy)
}

/// Computes normalized steering in `-1.0..=1.0` from Left Stick X and D-pad Left/Right.
#[must_use]
pub fn racing_steer(input: &FrameInput, player: usize) -> f32 {
    let pad = input.pads[player];
    let lx = f32::from(input.axes[player][0]) / 32767.0;
    if lx.abs() > 0.12 {
        return lx.clamp(-1.0, 1.0);
    }
    let mut s = 0.0f32;
    if pad.has(ArcadePad::LEFT) {
        s -= 1.0;
    }
    if pad.has(ArcadePad::RIGHT) {
        s += 1.0;
    }
    s
}

/// Computes normalized gas pedal pressure in `0.0..=1.0` from `R2`, `BTN1`, `UP`, or Right Stick Y Up.
#[must_use]
pub fn racing_gas(input: &FrameInput, player: usize) -> f32 {
    let pad = input.pads[player];
    let r2 = f32::from(input.triggers[player][1]) / 255.0;
    let ry = (f32::from(input.axes[player][3]) / 32767.0).max(0.0);
    let digital = if pad.has(ArcadePad::BTN1) || pad.has(ArcadePad::UP) { 1.0 } else { 0.0 };
    r2.max(ry).max(digital)
}

/// Computes normalized brake pressure in `0.0..=1.0` from `L2`, `BTN2`, `DOWN`, or Right Stick Y Down.
#[must_use]
pub fn racing_brake(input: &FrameInput, player: usize) -> f32 {
    let pad = input.pads[player];
    let l2 = f32::from(input.triggers[player][0]) / 255.0;
    let ry_down = (-f32::from(input.axes[player][3]) / 32767.0).max(0.0);
    let digital = if pad.has(ArcadePad::BTN2) || pad.has(ArcadePad::DOWN) { 1.0 } else { 0.0 };
    l2.max(ry_down).max(digital)
}

/// Translates a Williams/Midway 49-way joystick axis (`-1.0..=1.0`) into its 4-bit optical code.
///
/// Mapping from `bally/mcr68.cpp`:
/// `0111` (-full), `0011` (-2/3), `0001` (-1/3), `0000` (center),
/// `1100` (+1/3), `1110` (+2/3), `1111` (+full).
#[must_use]
pub fn encode_49way_axis(val: f32) -> u8 {
    const TABLE: [u8; 7] = [0x7, 0x3, 0x1, 0x0, 0xC, 0xE, 0xF];
    let idx = if val < -0.72 {
        0
    } else if val < -0.42 {
        1
    } else if val < -0.15 {
        2
    } else if val <= 0.15 {
        3
    } else if val <= 0.42 {
        4
    } else if val <= 0.72 {
        5
    } else {
        6
    };
    TABLE[idx]
}

/// Encodes player `player`'s Left Stick / D-pad into Williams 49-way `(x_code, y_code)` nibbles.
///
/// Positive Y on host is UP, whereas 49-way index `0` (`0x7`) is UP and `6` (`0xF`) is DOWN.
#[must_use]
pub fn read_49way_stick(input: &FrameInput, player: usize) -> (u8, u8) {
    let pad = input.pads[player];
    let lx = f32::from(input.axes[player][0]) / 32767.0;
    let ly = f32::from(input.axes[player][1]) / 32767.0;

    let x_val = if lx.abs() > 0.15 {
        lx
    } else if pad.has(ArcadePad::LEFT) {
        -1.0
    } else if pad.has(ArcadePad::RIGHT) {
        1.0
    } else {
        0.0
    };

    // Invert host +Y=up so UP -> -1.0 -> 0x7 and DOWN -> +1.0 -> 0xF.
    let y_val = if ly.abs() > 0.15 {
        -ly
    } else if pad.has(ArcadePad::UP) {
        -1.0
    } else if pad.has(ArcadePad::DOWN) {
        1.0
    } else {
        0.0
    };

    (encode_49way_axis(x_val), encode_49way_axis(y_val))
}
