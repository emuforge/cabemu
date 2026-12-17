//! Shared Namco Galaga-family custom IC HLE (06xx, 50xx, 52xx, 53xx, 05xx)
//! and graphics decoding helpers used by Dig Dug, Xevious, Bosconian, and Gatsbee.
//!
//! Hardware references: audited BSD-3-Clause MAME `mame0289`
//! `src/mame/namco/galaga.cpp`, `galaga_a.cpp`, `namco06.cpp`, `namco50.cpp`,
//! `namco52.cpp`, `namco53.cpp`, and `starfield_05xx.cpp`.

use cab_sched::DEFAULT_SAMPLE_RATE;
use forge_state::{StateIo, Stateful};

/// Z80 T-states per scanline (`18.432 MHz / 6 / 60.606061 Hz / 264 = 192`).
pub const NAMCO_CYCLES_PER_LINE: u64 = 192;
/// Total scanlines per video frame on Namco Galaga-family boards.
pub const NAMCO_TOTAL_LINES: u64 = 264;
/// Scanline at which VBLANK interrupts fire.
pub const NAMCO_VBLANK_LINE: u64 = 224;
/// Native `96,000 Hz` WSG ticks per scanline (`192 / 32 = 6`, `1584` ticks/frame).
pub const NAMCO_WSG_TICKS_PER_LINE: usize = 6;
/// Native `96,000 Hz` WSG samples generated per video frame.
pub const NAMCO_WSG_SAMPLES_PER_FRAME: usize =
    (NAMCO_TOTAL_LINES as usize) * NAMCO_WSG_TICKS_PER_LINE;
/// Stereo output PCM frames per video frame at `44,100 Hz` (`44_100 / 60.606061 ~ 728`).
pub const NAMCO_AUDIO_SAMPLES_PER_FRAME: usize = 728;

/// Namco 06xx bus controller bridging a Z80 CPU to up to four `5xXX` custom chips.
#[derive(Clone, Debug)]
pub struct Namco06xx {
    /// Last written control byte (`bits 7..5 = divider shift`, `bit 4 = R/W`, `bits 3..0 = CS3..0`).
    pub control: u8,
    /// Base cycle divider (`64` for standard `06xx`, `512` for Bosconian `06xx_1`).
    base_div: u32,
    /// Remaining Z80 T-states until the next NMI pulse.
    nmi_countdown: u32,
    /// Reload period between consecutive NMI pulses.
    nmi_period: u32,
    /// Whether periodic NMI transfers are currently active.
    nmi_active: bool,
}

impl Namco06xx {
    /// Creates a new Namco 06xx with the given base cycle divider (`64` or `512`).
    #[must_use]
    pub fn new(base_div: u32) -> Self {
        Self {
            control: 0x10,
            base_div: base_div.max(1),
            nmi_countdown: 0,
            nmi_period: 0,
            nmi_active: false,
        }
    }

    /// Resets the 06xx bus controller state.
    pub fn reset(&mut self) {
        self.control = 0x10;
        self.nmi_countdown = 0;
        self.nmi_period = 0;
        self.nmi_active = false;
    }

    /// Updates the control register and arms/disarms NMI pacing.
    ///
    /// Returns `(is_read, cs_mask)` so the caller can prepare selected custom chips.
    pub fn write_ctrl(&mut self, data: u8) -> (bool, u8) {
        self.control = data;
        let shifts = (data & 0xE0) >> 5;
        let is_read = (data & 0x10) != 0;
        let cs_mask = data & 0x0F;
        if shifts == 0 {
            self.nmi_active = false;
            self.nmi_countdown = 0;
            self.nmi_period = 0;
        } else {
            let period = self.base_div << shifts;
            self.nmi_period = period;
            self.nmi_countdown = if is_read { period * 2 } else { period };
            self.nmi_active = true;
        }
        (is_read, cs_mask)
    }

    /// Returns `true` when the control register is configured for reading (`bit 4 = 1`).
    #[inline]
    #[must_use]
    pub const fn is_read(&self) -> bool {
        (self.control & 0x10) != 0
    }

    /// Returns the 4-bit active chip select mask (`CS0..CS3`).
    #[inline]
    #[must_use]
    pub const fn cs_mask(&self) -> u8 {
        self.control & 0x0F
    }

    /// Advances the NMI timer by `cycles` Z80 T-states and returns `true` when an NMI fires.
    pub fn tick(&mut self, cycles: u32) -> bool {
        if !self.nmi_active || self.nmi_period == 0 {
            return false;
        }
        if cycles >= self.nmi_countdown {
            let rem = cycles - self.nmi_countdown;
            self.nmi_countdown = self.nmi_period - (rem % self.nmi_period);
            true
        } else {
            self.nmi_countdown -= cycles;
            false
        }
    }
}

impl Stateful for Namco06xx {
    fn state(&mut self, io: &mut StateIo) {
        self.control.state(io);
        self.base_div.state(io);
        self.nmi_countdown.state(io);
        self.nmi_period.state(io);
        self.nmi_active.state(io);
    }
}

/// High-level emulation of the Namco 51xx input and credit management MCU.
///
/// Implements the documented command protocol from audited BSD-3-Clause MAME
/// `src/mame/namco/namco51.cpp`:
/// - `0x00`, `0x06`, `0x07`: NOP
/// - `0x01` + 4 arguments: set coinage (`[c1_per_cred, cred_per_c1, c2_per_cred, cred_per_c2]`)
/// - `0x02`: enter credit mode and enable start buttons
/// - `0x03`: disable 8-way joystick remapping
/// - `0x04`: enable 8-way joystick remapping (also enabled by default on reset)
/// - `0x05`: enter raw switch mode
#[derive(Clone, Debug)]
pub struct Namco51xxHle {
    /// `false` = switch mode (`0x05`), `true` = credit mode (`0x02`).
    credit_mode: bool,
    /// Whether 4-bit raw joystick bits are remapped to `0..=8` direction codes (`8` = centered).
    remap_joy: bool,
    /// True while `/RESET` is asserted low.
    in_reset: bool,
    /// Remaining Z80 T-states of post-reset MCU initialization before `/IRQ` is enabled.
    reset_warmup_cycles: u32,
    /// Remaining parameter bytes expected for command `0x01` (4 coinage bytes).
    coin_args_left: u8,
    /// Staged coinage arguments committed only once all 4 bytes arrive.
    coin_buf: [u8; 4],
    /// Active coinage table `[c1_per_cred, cred_per_c1, c2_per_cred, cred_per_c2]`.
    coinage: [u8; 4],
    /// Current credit count (`0..=99`).
    credits: u8,
    /// Accumulated coins for chute 1 and chute 2.
    coins: [u8; 2],
    /// Previous `IN1` raw byte for falling-edge detection (active-LOW).
    prev_in1: u8,
    /// Read index within the 3-byte transfer (`0..=2`).
    read_idx: u8,
    /// Cached 3-byte reply prepared at the start of a read sequence.
    reply: [u8; 3],
}

impl Default for Namco51xxHle {
    fn default() -> Self {
        Self::new()
    }
}

impl Namco51xxHle {
    /// Post-reset MB8843 initialization window (~1.6 ms at 3.072 MHz) before `/IRQ` sampling.
    const RESET_WARMUP_CYCLES: u32 = 5_000;

    /// Creates a freshly initialized Namco 51xx HLE instance ready for commands.
    #[must_use]
    pub fn new() -> Self {
        Self {
            credit_mode: false,
            remap_joy: true,
            in_reset: false,
            reset_warmup_cycles: 0,
            coin_args_left: 0,
            coin_buf: [1, 1, 1, 1],
            coinage: [1, 1, 1, 1],
            credits: 0,
            coins: [0; 2],
            prev_in1: 0xFF,
            read_idx: 0,
            reply: [0xFF, 0xFF, 0xFF],
        }
    }

    /// Asserts `/RESET` low on the 51xx MCU (triggered by `misclatch` Q3 low).
    pub fn reset(&mut self) {
        *self = Self::new();
        self.in_reset = true;
    }

    /// Releases `/RESET` high on the 51xx MCU and starts its brief boot warmup window.
    pub fn release_reset(&mut self) {
        self.in_reset = false;
        self.reset_warmup_cycles = Self::RESET_WARMUP_CYCLES;
    }

    /// Advances the post-reset warmup timer by `cycles` host Z80 T-states.
    pub fn tick(&mut self, cycles: u32) {
        if !self.in_reset && self.reset_warmup_cycles > 0 {
            self.reset_warmup_cycles = self.reset_warmup_cycles.saturating_sub(cycles);
        }
    }

    /// Remaps an active-LOW 4-bit joystick nibble (`bit0=U, bit1=R, bit2=D, bit3=L`)
    /// to the Namco 51xx direction code (`0..=7` clockwise from Up, `8` = centered).
    #[must_use]
    pub const fn remap_joystick(raw_active_low: u8) -> u8 {
        let active = (!raw_active_low) & 0x0F;
        match active {
            0x01 => 0, // Up
            0x03 => 1, // Up-Right
            0x02 => 2, // Right
            0x06 => 3, // Down-Right
            0x04 => 4, // Down
            0x0C => 5, // Down-Left
            0x08 => 6, // Left
            0x09 => 7, // Up-Left
            _ => 8,    // Centered / invalid opposing
        }
    }

    /// Receives one command or argument byte written through Namco 06xx (low 3 bits on K0..K2).
    pub fn write(&mut self, data: u8) {
        if self.in_reset || self.reset_warmup_cycles > 0 {
            return;
        }
        let val = data & 0x07;
        if self.coin_args_left > 0 {
            let idx = (4 - self.coin_args_left) as usize;
            self.coin_buf[idx] = val;
            self.coin_args_left -= 1;
            if self.coin_args_left == 0 {
                self.coinage = self.coin_buf;
            }
            return;
        }
        match val {
            0x01 => {
                self.coin_args_left = 4;
            }
            0x02 => {
                self.credit_mode = true;
            }
            0x03 => {
                self.remap_joy = false;
            }
            0x04 => {
                self.remap_joy = true;
            }
            0x05 => {
                self.credit_mode = false;
            }
            _ => {}
        }
    }

    /// Begins a 3-byte read transaction from the 51xx using current active-LOW `in0` and `in1`.
    pub fn begin_read(&mut self, in0: u8, in1: u8) {
        self.read_idx = 0;
        // A read cycle (`R/W = 1`) aborts any incomplete multi-byte write sequence.
        self.coin_args_left = 0;

        if !self.credit_mode {
            self.reply = [in0, in1, 0x00];
            self.prev_in1 = in1;
            return;
        }

        let falling = self.prev_in1 & !in1;
        self.prev_in1 = in1;

        let free_play = self.coinage[0] == 0;

        // Test switch overrides byte 0 with 0xBB
        if (in1 & 0x80) == 0 {
            self.reply = [0xBB, 0xFF, 0xFF];
            return;
        }

        if !free_play {
            // Coin 1 (IN1 bit 4)
            if (falling & 0x10) != 0 {
                self.coins[0] = self.coins[0].saturating_add(1);
                let needed = self.coinage[0].max(1);
                if self.coins[0] >= needed {
                    self.coins[0] -= needed;
                    let add = self.coinage[1].max(1);
                    self.credits = self.credits.saturating_add(add).min(99);
                }
            }
            // Coin 2 (IN1 bit 5)
            if (falling & 0x20) != 0 {
                self.coins[1] = self.coins[1].saturating_add(1);
                let needed = self.coinage[2].max(1);
                if self.coins[1] >= needed {
                    self.coins[1] -= needed;
                    let add = self.coinage[3].max(1);
                    self.credits = self.credits.saturating_add(add).min(99);
                }
            }
            // Service credit (IN1 bit 6)
            if (falling & 0x40) != 0 {
                self.credits = self.credits.saturating_add(1).min(99);
            }
        } else {
            self.credits = 99;
        }

        // Start 1 (IN1 bit 2) / Start 2 (IN1 bit 3) decrement credits
        if (falling & 0x04) != 0 && self.credits >= 1 {
            self.credits -= 1;
        } else if (falling & 0x08) != 0 && self.credits >= 2 {
            self.credits -= 2;
        }

        let bcd_credits = if free_play && (falling & 0x0C) == 0 {
            0xA0
        } else {
            ((self.credits / 10) << 4) | (self.credits % 10)
        };

        let p1_dir = if self.remap_joy { Self::remap_joystick(in0 & 0x0F) } else { in0 & 0x0F };
        let p2_dir = if self.remap_joy { Self::remap_joystick(in0 >> 4) } else { in0 >> 4 };

        // Bits 4 (press edge) and 5 (held) are active-LOW for fire buttons
        let p1_fire_edge = if (falling & 0x01) != 0 { 0 } else { 0x10 };
        let p1_fire_held = if (in1 & 0x01) == 0 { 0 } else { 0x20 };
        let p2_fire_edge = if (falling & 0x02) != 0 { 0 } else { 0x10 };
        let p2_fire_held = if (in1 & 0x02) == 0 { 0 } else { 0x20 };

        let b1 = 0xC0 | p1_fire_held | p1_fire_edge | (p1_dir & 0x0F);
        let b2 = 0xC0 | p2_fire_held | p2_fire_edge | (p2_dir & 0x0F);
        self.reply = [bcd_credits, b1, b2];
    }

    /// Reads the next byte in the current 3-byte transfer.
    #[must_use]
    pub fn read_next(&mut self) -> u8 {
        let idx = usize::from(self.read_idx.min(2));
        let val = self.reply[idx];
        self.read_idx = (self.read_idx + 1).min(2);
        val
    }
}

impl Stateful for Namco51xxHle {
    fn state(&mut self, io: &mut StateIo) {
        self.credit_mode.state(io);
        self.remap_joy.state(io);
        self.in_reset.state(io);
        self.reset_warmup_cycles.state(io);
        self.coin_args_left.state(io);
        self.coin_buf.state(io);
        self.coinage.state(io);
        self.credits.state(io);
        self.coins.state(io);
        self.prev_in1.state(io);
        self.read_idx.state(io);
        self.reply.state(io);
    }
}

/// High-level emulation of the Namco 50xx score, bonus-life, and protection MCU.
///
/// Implements the documented command protocol from audited BSD-3-Clause MAME
/// `src/mame/namco/namco50.cpp`:
/// - `0x0x`: NOP
/// - `0x1x`: Reset scores and bonus flags
/// - `0x2x`: Set first bonus score (3 BCD bytes)
/// - `0x3x`: Set interval bonus score (3 BCD bytes)
/// - `0x5x`: Set high score (3 BCD bytes)
/// - `0x60`/`0x68`: Select player 1 / player 2
/// - `0x70`/`0x7x`: Switch to increment / decrement mode
/// - `0x80..=0xFF`: Add or subtract fixed score table entries
#[derive(Clone, Debug)]
pub struct Namco50xxHle {
    scores: [u32; 2],
    high_score: u32,
    first_bonus: u32,
    interval_bonus: u32,
    next_bonus: [u32; 2],
    first_bonus_awarded: [bool; 2],
    bonus_flag_first: [bool; 2],
    bonus_flag_interval: [bool; 2],
    high_score_flag: [bool; 2],
    active_player: u8,
    decrement_mode: bool,
    pending_cmd: u8,
    args_left: u8,
    arg_buf: [u8; 3],
    read_idx: u8,
    reply: [u8; 4],
}

impl Default for Namco50xxHle {
    fn default() -> Self {
        Self::new()
    }
}

impl Namco50xxHle {
    /// Creates a freshly reset Namco 50xx HLE instance.
    #[must_use]
    pub fn new() -> Self {
        Self {
            scores: [0; 2],
            high_score: 0,
            first_bonus: 0,
            interval_bonus: 0,
            next_bonus: [0; 2],
            first_bonus_awarded: [false; 2],
            bonus_flag_first: [false; 2],
            bonus_flag_interval: [false; 2],
            high_score_flag: [false; 2],
            active_player: 0,
            decrement_mode: false,
            pending_cmd: 0,
            args_left: 0,
            arg_buf: [0; 3],
            read_idx: 0,
            reply: [0; 4],
        }
    }

    /// Resets the 50xx MCU state.
    pub fn reset(&mut self) {
        *self = Self::new();
    }

    #[inline]
    fn bcd_to_u32(bytes: [u8; 3]) -> u32 {
        let mut val = 0u32;
        for b in bytes {
            let hi = u32::from((b >> 4).min(9));
            let lo = u32::from((b & 0x0F).min(9));
            val = val * 100 + hi * 10 + lo;
        }
        val
    }

    fn decode_score_delta(cmd: u8) -> u32 {
        const BASE_8: [u32; 16] =
            [5, 10, 15, 20, 25, 30, 40, 50, 60, 70, 80, 90, 100, 200, 300, 500];
        const BASE_B: [u32; 16] =
            [10, 20, 30, 40, 50, 60, 80, 100, 120, 140, 160, 180, 200, 400, 600, 1000];
        const BASE_E: [u32; 16] =
            [15, 30, 45, 60, 75, 90, 120, 150, 180, 210, 240, 270, 300, 600, 900, 1500];
        let lo = usize::from(cmd & 0x0F);
        match cmd & 0xF0 {
            0x80 => BASE_8[lo],
            0x90 => BASE_8[lo] * 10,
            0xA0 => BASE_8[lo] * 100,
            0xB0 => BASE_B[lo],
            0xC0 => BASE_B[lo] * 10,
            0xD0 => BASE_B[lo] * 100,
            0xE0 => BASE_E[lo],
            0xF0 => BASE_E[lo] * 10,
            _ => 0,
        }
    }

    /// Writes one command or parameter byte from the Z80 via Namco 06xx.
    pub fn write(&mut self, data: u8) {
        if self.args_left > 0 {
            let idx = (3 - self.args_left) as usize;
            self.arg_buf[idx] = data;
            self.args_left -= 1;
            if self.args_left == 0 {
                let val = Self::bcd_to_u32(self.arg_buf);
                match self.pending_cmd & 0xF0 {
                    0x20 => {
                        self.first_bonus = val;
                        self.next_bonus = [val, val];
                    }
                    0x30 => {
                        self.interval_bonus = val;
                    }
                    0x50 => {
                        self.high_score = val;
                    }
                    _ => {}
                }
            }
            return;
        }

        match data & 0xF0 {
            0x00 => {}
            0x10 => {
                self.scores = [0; 2];
                self.first_bonus_awarded = [false; 2];
                self.bonus_flag_first = [false; 2];
                self.bonus_flag_interval = [false; 2];
                self.high_score_flag = [false; 2];
                self.next_bonus = [self.first_bonus; 2];
            }
            0x20 | 0x30 | 0x50 => {
                self.pending_cmd = data;
                self.args_left = 3;
            }
            0x40 => {
                // Clear pending bonus flags
                let p = usize::from(self.active_player & 1);
                self.bonus_flag_first[p] = false;
                self.bonus_flag_interval[p] = false;
            }
            0x60 => {
                self.active_player = if (data & 0x08) != 0 { 1 } else { 0 };
            }
            0x70 => {
                self.decrement_mode = (data & 0x0F) != 0;
            }
            0x80..=0xF0 => {
                let p = usize::from(self.active_player & 1);
                let delta = Self::decode_score_delta(data);
                if self.decrement_mode {
                    self.scores[p] = self.scores[p].saturating_sub(delta);
                } else {
                    self.scores[p] = (self.scores[p] + delta) % 10_000_000;
                    if self.scores[p] > self.high_score {
                        self.high_score = self.scores[p];
                        self.high_score_flag[p] = true;
                    }
                    if self.first_bonus > 0
                        && !self.first_bonus_awarded[p]
                        && self.scores[p] >= self.first_bonus
                    {
                        self.first_bonus_awarded[p] = true;
                        self.bonus_flag_first[p] = true;
                        if self.interval_bonus > 0 {
                            self.next_bonus[p] = self.first_bonus + self.interval_bonus;
                        } else {
                            self.next_bonus[p] = 0;
                        }
                    } else if self.interval_bonus > 0
                        && self.next_bonus[p] > 0
                        && self.scores[p] >= self.next_bonus[p]
                    {
                        self.bonus_flag_interval[p] = true;
                        self.next_bonus[p] += self.interval_bonus;
                    }
                }
            }
            _ => {}
        }
    }

    /// Prepares the 4-byte BCD score and status flags reply for the active player.
    pub fn begin_read(&mut self) {
        self.read_idx = 0;
        let p = usize::from(self.active_player & 1);
        let mut s = self.scores[p];
        let d0 = (s % 10) as u8;
        s /= 10;
        let d1 = (s % 10) as u8;
        s /= 10;
        let d2 = (s % 10) as u8;
        s /= 10;
        let d3 = (s % 10) as u8;
        s /= 10;
        let d4 = (s % 10) as u8;
        s /= 10;
        let d5 = (s % 10) as u8;
        s /= 10;
        let d6 = (s % 10) as u8;

        let mut flags = 0u8;
        if self.high_score_flag[p] {
            flags |= 0x80;
        }
        if self.bonus_flag_first[p] {
            flags |= 0x40;
            self.bonus_flag_first[p] = false;
        }
        if self.bonus_flag_interval[p] {
            flags |= 0x20;
            self.bonus_flag_interval[p] = false;
        }

        self.reply = [flags | d6, (d5 << 4) | d4, (d3 << 4) | d2, (d1 << 4) | d0];
    }

    /// Reads the next byte in the 4-byte reply sequence.
    #[must_use]
    pub fn read_next(&mut self) -> u8 {
        let idx = usize::from(self.read_idx.min(3));
        let val = self.reply[idx];
        self.read_idx = (self.read_idx + 1).min(3);
        val
    }
}

impl Stateful for Namco50xxHle {
    fn state(&mut self, io: &mut StateIo) {
        self.scores.state(io);
        self.high_score.state(io);
        self.first_bonus.state(io);
        self.interval_bonus.state(io);
        self.next_bonus.state(io);
        self.first_bonus_awarded.state(io);
        self.bonus_flag_first.state(io);
        self.bonus_flag_interval.state(io);
        self.high_score_flag.state(io);
        self.active_player.state(io);
        self.decrement_mode.state(io);
        self.pending_cmd.state(io);
        self.args_left.state(io);
        self.arg_buf.state(io);
        self.read_idx.state(io);
        self.reply.state(io);
    }
}

/// High-level emulation of the Namco 53xx I/O and DIP switch reader (Dig Dug mode 7).
#[derive(Clone, Debug)]
pub struct Namco53xxHle {
    read_idx: u8,
    reply: [u8; 2],
}

impl Default for Namco53xxHle {
    fn default() -> Self {
        Self::new()
    }
}

impl Namco53xxHle {
    /// Creates a freshly reset Namco 53xx HLE instance.
    #[must_use]
    pub fn new() -> Self {
        Self { read_idx: 0, reply: [0xFF, 0xFF] }
    }

    /// Resets the 53xx read pointer.
    pub fn reset(&mut self) {
        self.read_idx = 0;
        self.reply = [0xFF, 0xFF];
    }

    /// Begins a 2-byte DIP switch read sequence in mode 7 (`DSWA`, `DSWB`).
    pub fn begin_read(&mut self, dswa: u8, dswb: u8) {
        self.read_idx = 0;
        self.reply = [dswa, dswb];
    }

    /// Returns the next byte in the 2-byte DIP read sequence.
    #[must_use]
    pub fn read_next(&mut self) -> u8 {
        let idx = usize::from(self.read_idx & 1);
        let val = self.reply[idx];
        self.read_idx = self.read_idx.wrapping_add(1);
        val
    }
}

impl Stateful for Namco53xxHle {
    fn state(&mut self, io: &mut StateIo) {
        self.read_idx.state(io);
        self.reply.state(io);
    }
}

/// 2nd-order biquad filter (`DISCRETE_FILTER2`) for Bosconian Namco 52xx speech output.
#[derive(Clone, Debug)]
struct BiquadFilter {
    b0: f64,
    b1: f64,
    b2: f64,
    a1: f64,
    a2: f64,
    x1: f64,
    x2: f64,
    y1: f64,
    y2: f64,
}

impl BiquadFilter {
    fn new(freq_hz: f64, damp: f64, highpass: bool) -> Self {
        let fs = f64::from(DEFAULT_SAMPLE_RATE);
        let w = 2.0 * std::f64::consts::PI * freq_hz;
        let k = w / (w / (2.0 * fs)).tan();
        let k2 = k * k;
        let w2 = w * w;
        let den = k2 + damp * w * k + w2;
        let (b0, b1, b2) = if highpass {
            (k2 / den, -2.0 * k2 / den, k2 / den)
        } else {
            (w2 / den, 2.0 * w2 / den, w2 / den)
        };
        let a1 = 2.0 * (w2 - k2) / den;
        let a2 = (k2 - damp * w * k + w2) / den;
        Self { b0, b1, b2, a1, a2, x1: 0.0, x2: 0.0, y1: 0.0, y2: 0.0 }
    }

    fn reset(&mut self) {
        self.x1 = 0.0;
        self.x2 = 0.0;
        self.y1 = 0.0;
        self.y2 = 0.0;
    }

    #[inline]
    fn step(&mut self, x: f64) -> f64 {
        let y = self.b0 * x + self.b1 * self.x1 + self.b2 * self.x2
            - self.a1 * self.y1
            - self.a2 * self.y2;
        self.x2 = self.x1;
        self.x1 = x;
        self.y2 = self.y1;
        self.y1 = y;
        y
    }
}

impl Stateful for BiquadFilter {
    fn state(&mut self, io: &mut StateIo) {
        self.x1.state(io);
        self.x2.state(io);
        self.y1.state(io);
        self.y2.state(io);
    }
}

/// High-level emulation of the Namco 52xx 4-bit sample player used on Bosconian.
///
/// Plays 4-bit packed ROM samples triggered by command nibbles `1..=15` and filters
/// the 4-bit R1 ladder DAC (`100k/47k/22k/10k`) through Bosconian's SPICE-modeled
/// 80 Hz highpass + 2400 Hz lowpass stage (`galaga_a.cpp`).
#[derive(Clone, Debug)]
pub struct Namco52xxHle {
    rom: Vec<u8>,
    playing: bool,
    nibble_pos: u32,
    nibble_end: u32,
    phase_accum: f64,
    sample_rate_hz: f64,
    hpf: BiquadFilter,
    lpf: BiquadFilter,
}

impl Namco52xxHle {
    /// Bosconian 555 external clock (`R1=33k, R2=10k, C=0.0047uF` -> ~5766 Hz).
    const DEFAULT_RATE_HZ: f64 = 5_766.0;

    /// Creates a new Namco 52xx HLE backed by the `52xx` sample ROM bytes.
    #[must_use]
    pub fn new(rom: &[u8]) -> Self {
        Self {
            rom: rom.to_vec(),
            playing: false,
            nibble_pos: 0,
            nibble_end: 0,
            phase_accum: 0.0,
            sample_rate_hz: Self::DEFAULT_RATE_HZ,
            hpf: BiquadFilter::new(80.0, 1.0 / 0.3, true),
            lpf: BiquadFilter::new(2400.0, 1.0 / 0.9, false),
        }
    }

    /// Resets playback and filter memory.
    pub fn reset(&mut self) {
        self.playing = false;
        self.nibble_pos = 0;
        self.nibble_end = 0;
        self.phase_accum = 0.0;
        self.hpf.reset();
        self.lpf.reset();
    }

    /// Triggers a sample command (`0` stops playback; `1..=15` selects a sample bank).
    pub fn write(&mut self, data: u8) {
        let cmd = data & 0x0F;
        if cmd == 0 || self.rom.is_empty() {
            self.playing = false;
            return;
        }
        // Bosconian 52xx ROMs store 3 speech clips across the 3x4 KiB ROMs:
        // Blast Off, Alert Alert, Battle Stations / Spy Ship Sighted / Condition Red.
        let total_nibbles = (self.rom.len() * 2) as u32;
        let bank = u32::from(cmd - 1) % 3;
        let bank_len = (total_nibbles / 3).max(1);
        self.nibble_pos = (bank * bank_len).min(total_nibbles);
        self.nibble_end = ((bank + 1) * bank_len).min(total_nibbles);
        self.phase_accum = 0.0;
        self.playing = self.nibble_pos < self.nibble_end;
    }

    #[inline]
    fn dac_r1_voltage(val: u8) -> f64 {
        const RES: [f64; 4] = [100_000.0, 47_000.0, 22_000.0, 10_000.0];
        let mut g_tot = 0.0;
        let mut g_on = 0.0;
        for (bit, &r) in RES.iter().enumerate() {
            let g = 1.0 / r;
            g_tot += g;
            if ((val >> bit) & 1) != 0 {
                g_on += g;
            }
        }
        4.0 * (g_on / g_tot)
    }

    /// Mixes filtered 52xx speech samples into `dst` at `44,100 Hz`.
    pub fn mix_mono(&mut self, dst: &mut [i16]) {
        if !self.playing && self.hpf.y1.abs() < 1e-9 && self.lpf.y1.abs() < 1e-9 {
            return;
        }
        let step = self.sample_rate_hz / f64::from(DEFAULT_SAMPLE_RATE);
        for slot in dst.iter_mut() {
            let nibble = if self.playing && self.nibble_pos < self.nibble_end {
                let byte = self.rom[(self.nibble_pos >> 1) as usize];
                let n = if (self.nibble_pos & 1) == 0 { byte & 0x0F } else { byte >> 4 };
                self.phase_accum += step;
                if self.phase_accum >= 1.0 {
                    let adv = self.phase_accum as u32;
                    self.phase_accum -= f64::from(adv);
                    self.nibble_pos = self.nibble_pos.saturating_add(adv);
                    if self.nibble_pos >= self.nibble_end {
                        self.playing = false;
                    }
                }
                n
            } else {
                0x08
            };
            let v_dac = Self::dac_r1_voltage(nibble);
            let v_hp = self.hpf.step(v_dac);
            let v_lp = self.lpf.step(v_hp) * 0.25;
            let sample = (v_lp * 18_000.0).round().clamp(-32_768.0, 32_767.0) as i32;
            *slot = (i32::from(*slot) + sample).clamp(-32_768, 32_767) as i16;
        }
    }
}

impl Stateful for Namco52xxHle {
    fn state(&mut self, io: &mut StateIo) {
        self.playing.state(io);
        self.nibble_pos.state(io);
        self.nibble_end.state(io);
        self.phase_accum.state(io);
        self.hpf.state(io);
        self.lpf.state(io);
    }
}

/// Namco 05xx 16-bit Fibonacci LFSR starfield generator supporting X and Y scroll
/// (ported from audited BSD-3-Clause MAME `src/mame/namco/starfield_05xx.cpp`).
#[derive(Clone, Debug)]
pub struct Starfield05xx {
    enabled: bool,
    lfsr: u16,
    pre_vis: u16,
    post_vis: u16,
    set_a: u8,
    set_b: u8,
    offset_x: usize,
    limit_x: usize,
    star_palette: [[u8; 4]; 64],
}

impl Starfield05xx {
    const LFSR_SEED: u16 = 0x7FFF;
    const LFSR_HIT_MASK: u16 = 0xFA14;
    const LFSR_HIT_VALUE: u16 = 0x7800;
    const SPEED_X_OFFSET: [i32; 8] = [0, 1, 2, 3, -4, -3, -2, -1];
    const PRE_VIS_Y: [i32; 8] =
        [22 * 256, 23 * 256, 22 * 256, 23 * 256, 19 * 256, 20 * 256, 20 * 256, 22 * 256];
    const POST_VIS_Y: [u16; 8] =
        [10 * 256, 10 * 256, 12 * 256, 12 * 256, 9 * 256, 9 * 256, 10 * 256, 9 * 256];

    /// Creates a new Namco 05xx starfield with board-specific screen offsets and X limit.
    #[must_use]
    pub fn new(offset_x: usize, _offset_y: usize, limit_x: usize) -> Self {
        const RG_MAP: [u8; 4] = [0, 77, 165, 242];
        const B_MAP: [u8; 4] = [0, 81, 174, 255];
        let mut star_palette = [[0, 0, 0, 0xFF]; 64];
        for (i, slot) in star_palette.iter_mut().enumerate() {
            *slot = [RG_MAP[i & 3], RG_MAP[(i >> 2) & 3], B_MAP[(i >> 4) & 3], 0xFF];
        }
        Self {
            enabled: false,
            lfsr: Self::LFSR_SEED,
            pre_vis: 22 * 256,
            post_vis: 10 * 256,
            set_a: 0,
            set_b: 2,
            offset_x,
            limit_x,
            star_palette,
        }
    }

    /// Resets the starfield generator.
    pub fn reset(&mut self) {
        self.enabled = false;
        self.lfsr = Self::LFSR_SEED;
        self.pre_vis = 22 * 256;
        self.post_vis = 10 * 256;
        self.set_a = 0;
        self.set_b = 2;
    }

    /// Enables or disables the starfield (`false` resets the LFSR to `0x7FFF`).
    pub fn set_enabled(&mut self, on: bool) {
        if !on {
            self.lfsr = Self::LFSR_SEED;
        }
        self.enabled = on;
    }

    /// Updates horizontal and vertical scroll speed indices (`0..=7`).
    pub fn set_scroll_speed(&mut self, idx_x: u8, idx_y: u8) {
        let ix = usize::from(idx_x & 7);
        let iy = usize::from(idx_y & 7);
        self.pre_vis = (Self::PRE_VIS_Y[iy] + Self::SPEED_X_OFFSET[ix]) as u16;
        self.post_vis = Self::POST_VIS_Y[iy];
    }

    /// Selects the two active starfield banks (`0..=3`).
    pub fn set_active_sets(&mut self, set_a: u8, set_b: u8) {
        self.set_a = set_a & 3;
        self.set_b = set_b & 3;
    }

    #[inline]
    fn next_lfsr(lfsr: u16) -> u16 {
        let bit = (lfsr ^ (lfsr >> 3) ^ (lfsr >> 5) ^ (lfsr >> 10)) & 1;
        (lfsr >> 1) | (bit << 15)
    }

    /// Draws the starfield into a `width x height` RGBA8888 framebuffer within `[clip_min_x, clip_max_x)`.
    pub fn draw(
        &mut self,
        rgba: &mut [u8],
        width: usize,
        height: usize,
        clip_min_x: usize,
        clip_max_x: usize,
        flip: bool,
    ) {
        if !self.enabled {
            return;
        }
        for _ in 0..self.pre_vis {
            self.lfsr = Self::next_lfsr(self.lfsr);
        }

        for y in 0..224usize {
            let row_ptr = y * width * 4;
            for x in self.offset_x..(self.offset_x + 256) {
                if (self.lfsr & Self::LFSR_HIT_MASK) == Self::LFSR_HIT_VALUE {
                    let star_set = ((((self.lfsr >> 10) & 1) << 1) | ((self.lfsr >> 8) & 1)) as u8;
                    if (star_set == self.set_a || star_set == self.set_b) && x < self.limit_x {
                        let dx = if flip { x + 64 } else { x };
                        if dx >= clip_min_x && dx < clip_max_x && y < height {
                            let mut c = ((self.lfsr >> 5) & 0x07) as u8;
                            c |= ((self.lfsr << 3) & 0x18) as u8;
                            c |= ((self.lfsr << 2) & 0x20) as u8;
                            c = (!c) & 0x3F;
                            let off = row_ptr + dx * 4;
                            rgba[off..off + 4].copy_from_slice(&self.star_palette[usize::from(c)]);
                        }
                    }
                }
                self.lfsr = Self::next_lfsr(self.lfsr);
            }
        }

        for _ in 0..self.post_vis {
            self.lfsr = Self::next_lfsr(self.lfsr);
        }
    }
}

impl Stateful for Starfield05xx {
    fn state(&mut self, io: &mut StateIo) {
        self.enabled.state(io);
        self.lfsr.state(io);
        self.pre_vis.state(io);
        self.post_vis.state(io);
        self.set_a.state(io);
        self.set_b.state(io);
    }
}

/// Decodes standard Namco 2bpp 8x8 characters (`charlayout_2bpp` in MAME `galaga.cpp`).
#[must_use]
pub fn decode_char_2bpp(rom: &[u8]) -> Vec<[u8; 64]> {
    let count = (rom.len() / 16).max(1);
    let mut tiles = vec![[0u8; 64]; count];
    for (t, tile) in tiles.iter_mut().enumerate() {
        let base = t * 16;
        if base + 16 > rom.len() {
            break;
        }
        for y in 0..8usize {
            let b_left = rom[base + 8 + y];
            let b_right = rom[base + y];
            for bx in 0..4usize {
                let p0 = (b_left >> (7 - bx)) & 1;
                let p1 = (b_left >> (3 - bx)) & 1;
                tile[y * 8 + bx] = (p0 << 1) | p1;

                let q0 = (b_right >> (7 - bx)) & 1;
                let q1 = (b_right >> (3 - bx)) & 1;
                tile[y * 8 + 4 + bx] = (q0 << 1) | q1;
            }
        }
    }
    tiles
}

/// Decodes Galaga / Dig Dug 2bpp 16x16 sprites (`spritelayout_galaga`).
#[must_use]
pub fn decode_sprite_galaga(rom: &[u8]) -> Vec<[u8; 256]> {
    let count = (rom.len() / 64).max(1);
    let mut sprites = vec![[0u8; 256]; count];
    const X_OFF: [usize; 4] = [0, 8, 16, 24];
    for (s, sprite) in sprites.iter_mut().enumerate() {
        let base = s * 64;
        if base + 64 > rom.len() {
            break;
        }
        for y in 0..16usize {
            let row_off = if y < 8 { y } else { 32 + (y - 8) };
            for (chunk, &xo) in X_OFF.iter().enumerate() {
                let byte = rom[base + row_off + xo];
                for bx in 0..4usize {
                    let p0 = (byte >> (7 - bx)) & 1;
                    let p1 = (byte >> (3 - bx)) & 1;
                    sprite[y * 16 + chunk * 4 + bx] = (p0 << 1) | p1;
                }
            }
        }
    }
    sprites
}

/// Decodes Bosconian 2bpp 16x16 sprites (`spritelayout_bosco`).
#[must_use]
pub fn decode_sprite_bosco(rom: &[u8]) -> Vec<[u8; 256]> {
    let count = (rom.len() / 64).max(1);
    let mut sprites = vec![[0u8; 256]; count];
    const X_OFF: [usize; 4] = [8, 16, 24, 0];
    for (s, sprite) in sprites.iter_mut().enumerate() {
        let base = s * 64;
        if base + 64 > rom.len() {
            break;
        }
        for y in 0..16usize {
            let row_off = if y < 8 { y } else { 32 + (y - 8) };
            for (chunk, &xo) in X_OFF.iter().enumerate() {
                let byte = rom[base + row_off + xo];
                for bx in 0..4usize {
                    let p0 = (byte >> (7 - bx)) & 1;
                    let p1 = (byte >> (3 - bx)) & 1;
                    sprite[y * 16 + chunk * 4 + bx] = (p0 << 1) | p1;
                }
            }
        }
    }
    sprites
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn namco51_xevious_boot_sequence_sets_credit_mode_coinage_and_centered_joy() {
        let mut n51 = Namco51xxHle::new();
        n51.reset();
        n51.release_reset();

        // Xevious writes 8 bytes at 2048 cycles/byte right after releasing /RESET:
        // [01, 01, 01, CoinA0=2, CoinA1=1, CoinB0=1, CoinB1=6, 02]
        let seq = [0x01u8, 0x01, 0x01, 0x02, 0x01, 0x01, 0x06, 0x02];
        for b in seq {
            n51.tick(2048);
            n51.write(b);
        }

        // Neutral inputs -> credit mode active (0 credits), P1/P2 joystick centered (0x08).
        n51.begin_read(0xFF, 0xFF);
        assert_eq!(n51.read_next(), 0x00);
        assert_eq!(n51.read_next(), 0xF8);
        assert_eq!(n51.read_next(), 0xF8);

        // Coin A is 2C/1C: first coin gives 0 credits, second coin gives 1 credit.
        n51.begin_read(0xFF, 0xEF);
        assert_eq!(n51.read_next(), 0x00);
        n51.begin_read(0xFF, 0xFF);
        n51.begin_read(0xFF, 0xEF);
        assert_eq!(n51.read_next(), 0x01);

        // Coin B is 1C/6C: one coin adds 6 credits (total 7).
        n51.begin_read(0xFF, 0xDF);
        assert_eq!(n51.read_next(), 0x07);

        // Start 1 decrements 1 credit (total 6).
        n51.begin_read(0xFF, 0xFB);
        assert_eq!(n51.read_next(), 0x06);

        // Verify all 8 directions remap cleanly to 0..=7 and neutral to 8.
        let cases = [
            (0xFE, 0xF0), // Up -> 0
            (0xFC, 0xF1), // Up-Right -> 1
            (0xFD, 0xF2), // Right -> 2
            (0xF9, 0xF3), // Down-Right -> 3
            (0xFB, 0xF4), // Down -> 4
            (0xF3, 0xF5), // Down-Left -> 5
            (0xF7, 0xF6), // Left -> 6
            (0xF6, 0xF7), // Up-Left -> 7
            (0xFF, 0xF8), // Centered -> 8
        ];
        for (in0, expected_b1) in cases {
            n51.begin_read(in0, 0xFF);
            let _ = n51.read_next();
            assert_eq!(n51.read_next(), expected_b1, "in0={in0:02X}");
        }
    }

    #[test]
    fn namco51_digdug_sequence_and_read_abort() {
        let mut n51 = Namco51xxHle::new();
        n51.reset();
        n51.release_reset();
        // Dig Dug waits ~60,000 cycles after reset before sending commands.
        n51.tick(60_000);
        for b in [0x00, 0x01, 0x01, 0x01, 0x01, 0x01, 0x04, 0x02, 0x02] {
            n51.write(b);
        }
        n51.begin_read(0xFF, 0xFF);
        assert_eq!(n51.read_next(), 0x00);
        assert_eq!(n51.read_next(), 0xF8);

        // An incomplete 0x01 write followed by a read must not corrupt coinage or swallow 0x02.
        n51.write(0x05); // switch mode
        n51.write(0x01); // start coinage
        n51.write(0x00); // partial arg 0 (would be free play if committed prematurely!)
        n51.begin_read(0xFF, 0xFF); // read aborts incomplete 0x01
        n51.write(0x02); // re-enter credit mode
        n51.begin_read(0xFF, 0xFF);
        assert_eq!(n51.read_next(), 0x00); // still 1C/1C, NOT free play 0xA0!
    }

    #[test]
    fn namco51_fire_bit4_is_edge_and_bit5_is_held() {
        let mut n51 = Namco51xxHle::new();
        n51.write(0x02); // credit mode

        n51.begin_read(0xFF, 0xFF);
        let _ = n51.read_next();
        assert_eq!(n51.read_next(), 0xF8);
        assert_eq!(n51.read_next(), 0xF8);

        // Initial P1 fire press -> bit 4 (edge) and bit 5 (held) both low (0xC8).
        n51.begin_read(0xFF, 0xFE);
        let _ = n51.read_next();
        assert_eq!(n51.read_next(), 0xC8);
        assert_eq!(n51.read_next(), 0xF8);

        // Sustained P1 fire hold -> bit 4 returns high, bit 5 remains low (0xD8).
        n51.begin_read(0xFF, 0xFE);
        let _ = n51.read_next();
        assert_eq!(n51.read_next(), 0xD8);
        assert_eq!(n51.read_next(), 0xF8);

        // Initial P2 fire press -> P2 reports 0xC8 then 0xD8 while held.
        n51.begin_read(0xFF, 0xFC);
        let _ = n51.read_next();
        assert_eq!(n51.read_next(), 0xD8);
        assert_eq!(n51.read_next(), 0xC8);

        n51.begin_read(0xFF, 0xFC);
        let _ = n51.read_next();
        assert_eq!(n51.read_next(), 0xD8);
        assert_eq!(n51.read_next(), 0xD8);
    }
}
