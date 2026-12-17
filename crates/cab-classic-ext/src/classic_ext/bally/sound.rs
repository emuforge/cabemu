//! Shared Bally Midway arcade sound boards and peripheral ICs:
//! - Motorola MC6821 PIA (`Pia6821`)
//! - Midway SSIO (Super Sound I/O: Z80 + dual AY-3-8910 + pure Rust duty-cycle volume
//!   modulation with zero external `midssio.zip` PROM dependency)
//! - Midway Cheap Squeak Deluxe (`ChipSqueakDeluxe`: M68000 + PIA + 10-bit AD7533 DAC)
//! - Midway Sounds Good (`SoundsGoodBoard`: M68000 + PIA + 10-bit AD7533 DAC + MFB filter)
//! - Midway Turbo Cheap Squeak (`TurboChipSqueak`: M6809 + PIA + 10-bit AD7533 DAC + MFB filter)
//! - Bally Squawk & Talk (`SquawkAndTalk`: M6802 + dual PIA + 8-bit DAC + TMS5200 interface)
//! - Williams/Midway System 11 Background Sound (`S11BgSoundBoard`: M6809 + PIA + YM2151 +
//!   HC55516 CVSD + MC1408 8-bit DAC)
//!
//! Hardware register maps and filter networks follow audited BSD-3-Clause MAME `mame0289`
//! sources (`src/mame/bally/midway_sound.cpp`, `src/mame/bally/csd.cpp`,
//! `src/mame/shared/ballysound.cpp`, `src/mame/shared/s11c_bg.cpp`).

use cab_sched::AudioMixer;
use forge_hc55516::{CvsdVariant, Hc55516};
use forge_m6800::{Bus as M6800Bus, Cpu as M6800Cpu, Variant as M6800Variant};
use forge_m6809::{Bus as M6809Bus, Cpu as M6809Cpu};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_state::{StateIo, Stateful};
use forge_ym2149::Ym2149;
use forge_ym2151::Ym2151;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

// ---------------------------------------------------------------------------
// Audio filter helpers (cascaded 1-pole / biquad low-pass & DC blocker)
// ---------------------------------------------------------------------------

/// Single-pole RC low-pass filter with fixed-point alpha (`0..=65536`).
#[derive(Clone, Debug, Default)]
pub struct LowPass1 {
    state: i32,
    alpha_q16: i32,
}

impl LowPass1 {
    /// Creates a 1-pole low-pass filter for cutoff `fc_hz` at `sample_rate_hz`.
    #[must_use]
    pub fn new(fc_hz: f64, sample_rate_hz: f64) -> Self {
        let rc = 1.0 / (2.0 * std::f64::consts::PI * fc_hz.max(1.0));
        let dt = 1.0 / sample_rate_hz.max(1.0);
        let alpha = (dt / (rc + dt)).clamp(0.0, 1.0);
        Self { state: 0, alpha_q16: (alpha * 65536.0) as i32 }
    }

    /// Resets filter memory.
    pub fn reset(&mut self) {
        self.state = 0;
    }

    /// Processes one sample.
    #[inline]
    pub fn process(&mut self, input: i32) -> i32 {
        let diff = input - self.state;
        self.state += ((i64::from(diff) * i64::from(self.alpha_q16)) >> 16) as i32;
        self.state
    }
}

impl Stateful for LowPass1 {
    fn state(&mut self, io: &mut StateIo) {
        self.state.state(io);
    }
}

/// First-order DC-blocking high-pass filter for unipolar DAC / AY outputs.
#[derive(Clone, Debug, Default)]
pub struct DcBlocker {
    prev_in: f32,
    prev_out: f32,
}

impl DcBlocker {
    /// Resets DC blocker state.
    pub fn reset(&mut self) {
        self.prev_in = 0.0;
        self.prev_out = 0.0;
    }

    /// Processes one sample (`y[n] = x[n] - x[n-1] + 0.9997 * y[n-1]`).
    #[inline]
    pub fn process(&mut self, input: i32) -> i32 {
        let x = input as f32;
        let out = (x - self.prev_in + 0.9997 * self.prev_out).clamp(-1_000_000.0, 1_000_000.0);
        self.prev_in = x;
        self.prev_out = out;
        out.round() as i32
    }
}

impl Stateful for DcBlocker {
    fn state(&mut self, io: &mut StateIo) {
        self.prev_in.state(io);
        self.prev_out.state(io);
    }
}

// ---------------------------------------------------------------------------
// Motorola MC6821 Peripheral Interface Adapter (PIA)
// ---------------------------------------------------------------------------

/// Motorola MC6821 Peripheral Interface Adapter (PIA).
#[derive(Clone, Debug, Default)]
pub struct Pia6821 {
    /// Output Register A.
    pub ora: u8,
    /// Data Direction Register A (`1` = output, `0` = input).
    pub ddra: u8,
    /// Control Register A (bits 0..5 writable; bits 6..7 are IRQA2/IRQA1 flags).
    pub cra: u8,
    /// Output Register B.
    pub orb: u8,
    /// Data Direction Register B (`1` = output, `0` = input).
    pub ddrb: u8,
    /// Control Register B (bits 0..5 writable; bits 6..7 are IRQB2/IRQB1 flags).
    pub crb: u8,
    /// External input pins on Port A.
    pub port_a_in: u8,
    /// External input pins on Port B.
    pub port_b_in: u8,
    /// Current CA1 input pin level.
    pub ca1: bool,
    /// Current CA2 input/output pin level.
    pub ca2: bool,
    /// Current CB1 input pin level.
    pub cb1: bool,
    /// Current CB2 input/output pin level.
    pub cb2: bool,
    /// Latched IRQA1 flag (CR bit 7).
    pub irqa1: bool,
    /// Latched IRQA2 flag (CR bit 6).
    pub irqa2: bool,
    /// Latched IRQB1 flag (CR bit 7).
    pub irqb1: bool,
    /// Latched IRQB2 flag (CR bit 6).
    pub irqb2: bool,
}

impl Pia6821 {
    /// Creates a freshly reset MC6821 PIA.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            ora: 0,
            ddra: 0,
            cra: 0,
            orb: 0,
            ddrb: 0,
            crb: 0,
            port_a_in: 0xFF,
            port_b_in: 0xFF,
            ca1: false,
            ca2: false,
            cb1: false,
            cb2: false,
            irqa1: false,
            irqa2: false,
            irqb1: false,
            irqb2: false,
        }
    }

    /// Resets internal PIA registers while keeping external input lines intact.
    pub fn reset(&mut self) {
        self.ora = 0;
        self.ddra = 0;
        self.cra = 0;
        self.orb = 0;
        self.ddrb = 0;
        self.crb = 0;
        self.irqa1 = false;
        self.irqa2 = false;
        self.irqb1 = false;
        self.irqb2 = false;
    }

    /// Returns the effective output byte driven on Port A (inputs pulled high).
    #[inline]
    #[must_use]
    pub const fn port_a_out(&self) -> u8 {
        (self.ora & self.ddra) | !self.ddra
    }

    /// Returns the effective output byte driven on Port B (inputs pulled low/Z masked).
    #[inline]
    #[must_use]
    pub const fn port_b_out(&self) -> u8 {
        self.orb & self.ddrb
    }

    /// Returns the high-impedance input bitmask of Port B (`~ddrb`).
    #[inline]
    #[must_use]
    pub const fn port_b_z_mask(&self) -> u8 {
        !self.ddrb
    }

    /// Returns `true` when IRQA output pin is asserted.
    #[inline]
    #[must_use]
    pub const fn irq_a(&self) -> bool {
        (self.irqa1 && (self.cra & 0x01) != 0)
            || (self.irqa2 && (self.cra & 0x20) == 0 && (self.cra & 0x08) != 0)
    }

    /// Returns `true` when IRQB output pin is asserted.
    #[inline]
    #[must_use]
    pub const fn irq_b(&self) -> bool {
        (self.irqb1 && (self.crb & 0x01) != 0)
            || (self.irqb2 && (self.crb & 0x20) == 0 && (self.crb & 0x08) != 0)
    }

    /// Returns current CA2 output state (when configured as output).
    #[inline]
    #[must_use]
    pub const fn ca2_out(&self) -> bool {
        self.ca2
    }

    /// Returns current CB2 output state (when configured as output).
    #[inline]
    #[must_use]
    pub const fn cb2_out(&self) -> bool {
        self.cb2
    }

    /// Updates external Port A input lines.
    #[inline]
    pub fn set_port_a_in(&mut self, val: u8) {
        self.port_a_in = val;
    }

    /// Updates external Port B input lines.
    #[inline]
    pub fn set_port_b_in(&mut self, val: u8) {
        self.port_b_in = val;
    }

    /// Drives the external CA1 line, latching IRQA1 on the configured active edge.
    pub fn set_ca1(&mut self, high: bool) {
        if high != self.ca1 {
            let rising_active = (self.cra & 0x02) != 0;
            if high == rising_active {
                self.irqa1 = true;
                if (self.cra & 0x38) == 0x20 {
                    self.ca2 = true;
                }
            }
            self.ca1 = high;
        }
    }

    /// Drives the external CA2 line (when configured as input).
    pub fn set_ca2(&mut self, high: bool) {
        if (self.cra & 0x20) == 0 && high != self.ca2 {
            let rising_active = (self.cra & 0x10) != 0;
            if high == rising_active {
                self.irqa2 = true;
            }
            self.ca2 = high;
        }
    }

    /// Drives the external CB1 line, latching IRQB1 on the configured active edge.
    pub fn set_cb1(&mut self, high: bool) {
        if high != self.cb1 {
            let rising_active = (self.crb & 0x02) != 0;
            if high == rising_active {
                self.irqb1 = true;
                if (self.crb & 0x38) == 0x20 {
                    self.cb2 = true;
                }
            }
            self.cb1 = high;
        }
    }

    /// Drives the external CB2 line (when configured as input).
    pub fn set_cb2(&mut self, high: bool) {
        if (self.crb & 0x20) == 0 && high != self.cb2 {
            let rising_active = (self.crb & 0x10) != 0;
            if high == rising_active {
                self.irqb2 = true;
            }
            self.cb2 = high;
        }
    }

    /// Reads register `reg & 3` in standard RS1:RS0 order (`0=PA/DDRA, 1=CRA, 2=PB/DDRB, 3=CRB`).
    pub fn read(&mut self, reg: u8) -> u8 {
        match reg & 3 {
            0 => {
                if (self.cra & 0x04) != 0 {
                    self.irqa1 = false;
                    self.irqa2 = false;
                    if (self.cra & 0x38) == 0x20 {
                        self.ca2 = false;
                    }
                    (self.ora & self.ddra) | (self.port_a_in & !self.ddra)
                } else {
                    self.ddra
                }
            }
            1 => {
                let mut val = self.cra & 0x3F;
                if self.irqa1 {
                    val |= 0x80;
                }
                if self.irqa2 && (self.cra & 0x20) == 0 {
                    val |= 0x40;
                }
                val
            }
            2 => {
                if (self.crb & 0x04) != 0 {
                    self.irqb1 = false;
                    self.irqb2 = false;
                    (self.orb & self.ddrb) | (self.port_b_in & !self.ddrb)
                } else {
                    self.ddrb
                }
            }
            _ => {
                let mut val = self.crb & 0x3F;
                if self.irqb1 {
                    val |= 0x80;
                }
                if self.irqb2 && (self.crb & 0x20) == 0 {
                    val |= 0x40;
                }
                val
            }
        }
    }

    /// Writes register `reg & 3` in standard RS1:RS0 order.
    ///
    /// Returns `(wrote_pa, wrote_pb)` so callers can immediately propagate DAC/status writes.
    pub fn write(&mut self, reg: u8, val: u8) -> (bool, bool) {
        match reg & 3 {
            0 => {
                if (self.cra & 0x04) != 0 {
                    self.ora = val;
                    (true, false)
                } else {
                    self.ddra = val;
                    (false, false)
                }
            }
            1 => {
                self.cra = val & 0x3F;
                if (self.cra & 0x30) == 0x30 {
                    self.ca2 = (self.cra & 0x08) != 0;
                }
                (false, false)
            }
            2 => {
                if (self.crb & 0x04) != 0 {
                    self.orb = val;
                    if (self.crb & 0x38) == 0x20 {
                        self.cb2 = false;
                    }
                    (false, true)
                } else {
                    self.ddrb = val;
                    (false, false)
                }
            }
            _ => {
                self.crb = val & 0x3F;
                if (self.crb & 0x30) == 0x30 {
                    self.cb2 = (self.crb & 0x08) != 0;
                }
                (false, false)
            }
        }
    }

    /// Reads register with swapped RS0/RS1 address lines (`read_alt` on CSD / Sounds Good / TCS).
    #[inline]
    pub fn read_alt(&mut self, offset: u8) -> u8 {
        let reg = ((offset << 1) & 0x02) | ((offset >> 1) & 0x01);
        self.read(reg)
    }

    /// Writes register with swapped RS0/RS1 address lines (`write_alt` on CSD / Sounds Good / TCS).
    #[inline]
    pub fn write_alt(&mut self, offset: u8, val: u8) -> (bool, bool) {
        let reg = ((offset << 1) & 0x02) | ((offset >> 1) & 0x01);
        self.write(reg, val)
    }
}

impl Stateful for Pia6821 {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"PIA6", 1, |io, _| {
            self.ora.state(io);
            self.ddra.state(io);
            self.cra.state(io);
            self.orb.state(io);
            self.ddrb.state(io);
            self.crb.state(io);
            self.port_a_in.state(io);
            self.port_b_in.state(io);
            self.ca1.state(io);
            self.ca2.state(io);
            self.cb1.state(io);
            self.cb2.state(io);
            self.irqa1.state(io);
            self.irqa2.state(io);
            self.irqb1.state(io);
            self.irqb2.state(io);
        });
    }
}

// ---------------------------------------------------------------------------
// Midway SSIO (Super Sound I/O) Sound Board (ZERO external midssio.zip!)
// ---------------------------------------------------------------------------

/// SSIO Z80 and AY-3-8910 clock (`16 MHz / 8 = 2 MHz`).
pub const SSIO_CPU_HZ: u64 = 2_000_000;

/// Z80 cycles per native stereo sample (`2 MHz / 32 = 62,500 Hz`).
const SSIO_CYCLES_PER_SAMPLE: u32 = 32;

/// Z80 cycles per 14024 async counter clock (`16 MHz / (2 * 16 * 10) = 50 kHz` -> 40 Z80 cycles).
const SSIO_14024_PERIOD: u32 = 40;

/// AY-3-8910 4-bit logarithmic DAC amplitude table (3 dB/step, 0..=15 -> 0..=4096).
const AY_DAC_LEVELS: [i32; 16] =
    [0, 29, 41, 58, 82, 116, 164, 232, 328, 464, 656, 928, 1312, 1856, 2624, 3712];

/// Pure hardware-logic duty-cycle volume attenuation table for the SSIO 4-bit down-counters
/// (`F3/F4/F5/F8/F9/F10`) clocked across 160 cycles (Q8 fixed-point `0..=256`).
///
/// In SSIO hardware, writing `0` to a down-counter leaves the 4016 multiplexer open for the
/// longest duty cycle (full volume, 256), while writing `15` mutes the channel (0).
/// Computed analytically in Rust with zero dependency on `midssio.zip` / `82s123.12d`.
pub const SSIO_DUTY_VOL_Q8: [i32; 16] =
    [256, 238, 219, 200, 181, 162, 144, 126, 108, 91, 74, 58, 43, 29, 15, 0];

/// Midway Super Sound I/O (SSIO) board: Z80 + dual AY-3-8910 + 14024 IRQ counter +
/// pure Rust duty-cycle volume modulation (no external `midssio.zip` required).
#[derive(Clone)]
pub struct SsioBoard {
    cpu: Z80Cpu,
    rom: Vec<u8>,
    ram: [u8; 0x400],
    ay0: Ym2149,
    ay1: Ym2149,
    ay0_addr: u8,
    ay1_addr: u8,
    data_latch: [u8; 4],
    status: u8,
    dip: u8,
    count_14024: u8,
    timer_14024: u32,
    sample_acc: u32,
    duty_cycle: [[u8; 3]; 2],
    overall: [u8; 2],
    mute: bool,
    reset_held: bool,
    suspended: bool,
    dc_l: DcBlocker,
    dc_r: DcBlocker,
    stereo_buf: Vec<i16>,
}

struct SsioBus<'a> {
    rom: &'a [u8],
    ram: &'a mut [u8; 0x400],
    ay0: &'a mut Ym2149,
    ay1: &'a mut Ym2149,
    ay0_addr: &'a mut u8,
    ay1_addr: &'a mut u8,
    data_latch: &'a [u8; 4],
    status: &'a mut u8,
    dip: u8,
    count_14024: &'a mut u8,
    duty_cycle: &'a mut [[u8; 3]; 2],
    overall: &'a mut [u8; 2],
    mute: &'a mut bool,
}

impl Z80Bus for SsioBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x3FFF => self.rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0x8000..=0x8FFF => self.ram[usize::from(address & 0x3FF)],
            0x9000..=0x9FFF => self.data_latch[usize::from(address & 3)],
            0xA000..=0xAFFF => {
                if (address & 3) == 1 {
                    self.ay0.read(*self.ay0_addr)
                } else {
                    0xFF
                }
            }
            0xB000..=0xBFFF => {
                if (address & 3) == 1 {
                    self.ay1.read(*self.ay1_addr)
                } else {
                    0xFF
                }
            }
            0xE000..=0xEFFF => {
                *self.count_14024 = 0;
                0xFF
            }
            0xF000..=0xFFFF => self.dip,
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0x8000..=0x8FFF => self.ram[usize::from(address & 0x3FF)] = value,
            0xA000..=0xAFFF => match address & 3 {
                0 => *self.ay0_addr = value & 0x0F,
                2 => {
                    let reg = *self.ay0_addr;
                    self.ay0.write(reg, value);
                    if reg == 14 {
                        self.duty_cycle[0][0] = value & 0x0F;
                        self.duty_cycle[0][1] = value >> 4;
                    } else if reg == 15 {
                        self.duty_cycle[0][2] = value & 0x0F;
                        self.overall[0] = (value >> 4) & 0x07;
                    }
                }
                _ => {}
            },
            0xB000..=0xBFFF => match address & 3 {
                0 => *self.ay1_addr = value & 0x0F,
                2 => {
                    let reg = *self.ay1_addr;
                    self.ay1.write(reg, value);
                    if reg == 14 {
                        self.duty_cycle[1][0] = value & 0x0F;
                        self.duty_cycle[1][1] = value >> 4;
                    } else if reg == 15 {
                        self.duty_cycle[1][2] = value & 0x0F;
                        self.overall[1] = (value >> 4) & 0x07;
                        *self.mute = (value & 0x80) != 0;
                    }
                }
                _ => {}
            },
            0xC000..=0xCFFF => *self.status = value,
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        (*self.count_14024 & 0x40) != 0
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        0xFF
    }
}

impl SsioBoard {
    /// Creates an SSIO sound board from its Z80 ROM image.
    #[must_use]
    pub fn new(rom: Vec<u8>, suspended: bool) -> Self {
        Self {
            cpu: crate::z80::power_on(),
            rom,
            ram: [0; 0x400],
            ay0: Ym2149::ay38910(),
            ay1: Ym2149::ay38910(),
            ay0_addr: 0,
            ay1_addr: 0,
            data_latch: [0; 4],
            status: 0,
            dip: 0xFF,
            count_14024: 0,
            timer_14024: 0,
            sample_acc: 0,
            duty_cycle: [[0; 3]; 2],
            overall: [0; 2],
            mute: false,
            reset_held: false,
            suspended,
            dc_l: DcBlocker::default(),
            dc_r: DcBlocker::default(),
            stereo_buf: Vec::with_capacity(4096),
        }
    }

    /// Resets the SSIO CPU, latches, timers, and AY-3-8910 chips.
    pub fn reset(&mut self) {
        self.cpu.reset();
        self.ram.fill(0);
        self.ay0 = Ym2149::ay38910();
        self.ay1 = Ym2149::ay38910();
        self.ay0_addr = 0;
        self.ay1_addr = 0;
        self.data_latch = [0; 4];
        self.status = 0;
        self.count_14024 = 0;
        self.timer_14024 = 0;
        self.sample_acc = 0;
        self.duty_cycle = [[0; 3]; 2];
        self.overall = [0; 2];
        self.mute = false;
        self.reset_held = false;
        self.dc_l.reset();
        self.dc_r.reset();
        self.stereo_buf.clear();
    }

    /// Clears the per-frame stereo sample buffer before stepping a new frame.
    pub fn begin_frame(&mut self) {
        self.stereo_buf.clear();
    }

    /// Reads the SSIO outgoing status register (main CPU port `0x07`).
    #[inline]
    #[must_use]
    pub const fn read_status(&self) -> u8 {
        self.status
    }

    /// Writes one of the 4 incoming command latches (main CPU ports `0x1C..=0x1F`).
    #[inline]
    pub fn write_latch(&mut self, offset: u8, data: u8) {
        self.data_latch[usize::from(offset & 3)] = data;
    }

    /// Controls the SSIO reset line (`true` holds CPU in reset and clears latches).
    pub fn set_reset(&mut self, active: bool) {
        if active {
            self.data_latch = [0; 4];
            self.status = 0;
            self.count_14024 = 0;
            self.reset_held = true;
        } else if self.reset_held {
            self.reset_held = false;
            self.cpu.reset();
        }
    }

    /// Sets the 6-bit SSIO DIP switch bank (`0xF000`).
    pub fn set_dip(&mut self, dip: u8) {
        self.dip = dip;
    }

    /// Steps the SSIO board by `cycles` 2 MHz Z80 cycles, generating native 62.5 kHz stereo PCM.
    pub fn step_cycles(&mut self, cycles: u32, render_audio: bool) {
        if self.suspended || self.rom.is_empty() {
            return;
        }
        let mut remaining = cycles;
        while remaining > 0 {
            let to_14024 = SSIO_14024_PERIOD - self.timer_14024;
            let to_sample = SSIO_CYCLES_PER_SAMPLE - self.sample_acc;
            let chunk = remaining.min(to_14024).min(to_sample);

            if !self.reset_held {
                let target = self.cpu.cycles() + u64::from(chunk);
                let mut bus = SsioBus {
                    rom: &self.rom,
                    ram: &mut self.ram,
                    ay0: &mut self.ay0,
                    ay1: &mut self.ay1,
                    ay0_addr: &mut self.ay0_addr,
                    ay1_addr: &mut self.ay1_addr,
                    data_latch: &self.data_latch,
                    status: &mut self.status,
                    dip: self.dip,
                    count_14024: &mut self.count_14024,
                    duty_cycle: &mut self.duty_cycle,
                    overall: &mut self.overall,
                    mute: &mut self.mute,
                };
                self.cpu.run(&mut bus, target);
            }

            self.timer_14024 += chunk;
            if self.timer_14024 >= SSIO_14024_PERIOD {
                self.timer_14024 -= SSIO_14024_PERIOD;
                self.count_14024 = self.count_14024.wrapping_add(1) & 0x7F;
            }

            self.sample_acc += chunk;
            if self.sample_acc >= SSIO_CYCLES_PER_SAMPLE {
                self.sample_acc -= SSIO_CYCLES_PER_SAMPLE;
                let (l, r) = self.clock_and_sample_stereo(render_audio);
                if render_audio {
                    self.stereo_buf.push(l);
                    self.stereo_buf.push(r);
                }
            }

            remaining -= chunk;
        }
    }

    #[inline]
    fn clock_and_sample_stereo(&mut self, render_audio: bool) -> (i16, i16) {
        if !render_audio {
            self.ay0.clock_many(SSIO_CYCLES_PER_SAMPLE);
            self.ay1.clock_many(SSIO_CYCLES_PER_SAMPLE);
            return (0, 0);
        }
        // Average all 4 internal AY-3-8910 ticks (4 x 8 = 32 clocks) to suppress aliasing.
        let mut acc0 = 0i32;
        let mut acc1 = 0i32;
        for _ in 0..4 {
            self.ay0.clock_many(8);
            self.ay1.clock_many(8);
            if !self.mute {
                for ch in 0..3 {
                    let a0 = AY_DAC_LEVELS[usize::from(self.ay0.channel(ch) & 0x0F)];
                    let v0 = SSIO_DUTY_VOL_Q8[usize::from(self.duty_cycle[0][ch] & 0x0F)];
                    acc0 += (a0 * v0) >> 8;

                    let a1 = AY_DAC_LEVELS[usize::from(self.ay1.channel(ch) & 0x0F)];
                    let v1 = SSIO_DUTY_VOL_Q8[usize::from(self.duty_cycle[1][ch] & 0x0F)];
                    acc1 += (a1 * v1) >> 8;
                }
            }
        }
        // Apply DC blocking and boost to comfortable stereo headroom (`acc / 4 * 2 == acc / 2`).
        let l = self.dc_l.process(acc0 >> 1).clamp(-32768, 32767) as i16;
        let r = self.dc_r.process(acc1 >> 1).clamp(-32768, 32767) as i16;
        (l, r)
    }

    /// Mixes the accumulated native 62.5 kHz stereo buffer into `mixer`.
    pub fn mix_into(&self, mixer: &mut AudioMixer, gain_q8: i32) {
        if !self.stereo_buf.is_empty() {
            mixer.mix_resampled_stereo(&self.stereo_buf, gain_q8);
        }
    }
}

impl Stateful for SsioBoard {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SSIO", 1, |io, _| {
            self.cpu.state(io);
            self.ram.state(io);
            self.ay0.state(io);
            self.ay1.state(io);
            self.ay0_addr.state(io);
            self.ay1_addr.state(io);
            self.data_latch.state(io);
            self.status.state(io);
            self.dip.state(io);
            self.count_14024.state(io);
            self.timer_14024.state(io);
            self.sample_acc.state(io);
            self.duty_cycle.state(io);
            self.overall.state(io);
            self.mute.state(io);
            self.reset_held.state(io);
            self.dc_l.state(io);
            self.dc_r.state(io);
        });
    }
}

// ---------------------------------------------------------------------------
// Midway 68000 + PIA + 10-bit DAC Boards (Cheap Squeak Deluxe & Sounds Good)
// ---------------------------------------------------------------------------

/// M68000 clock on both Cheap Squeak Deluxe and Sounds Good (`16 MHz / 2 = 8 MHz`).
pub const M68K_SOUND_CPU_HZ: u64 = 8_000_000;

/// M68000 cycles per native DAC sample (`8 MHz / 128 = 62,500 Hz`).
const M68K_DAC_CYCLES_PER_SAMPLE: u32 = 128;

/// Hardware variant of the Bally Midway M68000 + PIA6821 + AD7533 10-bit DAC board.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum M68kDacBoardKind {
    /// Cheap Squeak Deluxe (32 KiB ROM at `0x00000`, PIA at `0x18000` MSB+LSB, RAM at `0x1C000`).
    CheapSqueakDeluxe,
    /// Sounds Good (up to 256 KiB ROM at `0x00000`, PIA at `0x60000` MSB, RAM at `0x70000`).
    SoundsGood,
}

/// Unified Bally Midway M68000 + MC6821 PIA + 10-bit AD7533 DAC sound board
/// serving both **Cheap Squeak Deluxe** (`csd`) and **Sounds Good** (`sg`).
#[derive(Clone)]
pub struct M68kDacBoard {
    kind: M68kDacBoardKind,
    cpu: M68kCpu,
    rom: Vec<u8>,
    ram: [u8; 0x1000],
    pia: Pia6821,
    status: u8,
    dac_val: u16,
    reset_held: bool,
    suspended: bool,
    sample_acc: u32,
    lp1: LowPass1,
    lp2: LowPass1,
    dc: DcBlocker,
    mono_buf: Vec<i16>,
}

struct M68kDacBus<'a> {
    kind: M68kDacBoardKind,
    rom: &'a [u8],
    ram: &'a mut [u8; 0x1000],
    pia: &'a mut Pia6821,
    status: &'a mut u8,
    dac_val: &'a mut u16,
}

impl M68kDacBus<'_> {
    fn handle_pia_write(&mut self, offset: u8, val: u8) {
        let (wrote_pa, wrote_pb) = self.pia.write_alt(offset, val);
        if wrote_pa {
            let pa = self.pia.port_a_out();
            *self.dac_val = (u16::from(pa) << 2) | (*self.dac_val & 3);
        }
        if wrote_pb {
            let pb = self.pia.port_b_out();
            let z_mask = self.pia.port_b_z_mask();
            if (!z_mask & 0x10) != 0 {
                *self.status = (*self.status & !1) | ((pb >> 4) & 1);
            }
            if (!z_mask & 0x20) != 0 {
                *self.status = (*self.status & !2) | ((pb >> 4) & 2);
            }
            *self.dac_val = (*self.dac_val & !3) | u16::from(pb >> 6);
        }
    }
}

impl M68kBus for M68kDacBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        match self.kind {
            M68kDacBoardKind::CheapSqueakDeluxe => {
                let a = addr & 0x1_FFFF;
                match a {
                    0x00000..=0x07FFF => self.rom.get(a as usize).copied().unwrap_or(0xFF),
                    0x18000..=0x1BFFF => self.pia.read_alt(((a >> 1) & 3) as u8),
                    0x1C000..=0x1CFFF => self.ram[(a & 0xFFF) as usize],
                    _ => 0xFF,
                }
            }
            M68kDacBoardKind::SoundsGood => {
                let a = addr & 0x7_FFFF;
                match a {
                    0x00000..=0x3FFFF => self.rom.get(a as usize).copied().unwrap_or(0xFF),
                    0x60000..=0x6FFFF => {
                        if (a & 1) == 0 {
                            self.pia.read_alt(((a >> 1) & 3) as u8)
                        } else {
                            0xFF
                        }
                    }
                    0x70000..=0x7FFFF => self.ram[(a & 0xFFF) as usize],
                    _ => 0xFF,
                }
            }
        }
    }

    fn read_word(&mut self, addr: u32, at: u64) -> u16 {
        let hi = self.read_byte(addr, at);
        let lo = self.read_byte(addr.wrapping_add(1), at);
        u16::from_be_bytes([hi, lo])
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        match self.kind {
            M68kDacBoardKind::CheapSqueakDeluxe => {
                let a = addr & 0x1_FFFF;
                match a {
                    0x18000..=0x1BFFF => self.handle_pia_write(((a >> 1) & 3) as u8, val),
                    0x1C000..=0x1CFFF => self.ram[(a & 0xFFF) as usize] = val,
                    _ => {}
                }
            }
            M68kDacBoardKind::SoundsGood => {
                let a = addr & 0x7_FFFF;
                match a {
                    0x60000..=0x6FFFF => {
                        if (a & 1) == 0 {
                            self.handle_pia_write(((a >> 1) & 3) as u8, val);
                        }
                    }
                    0x70000..=0x7FFFF => self.ram[(a & 0xFFF) as usize] = val,
                    _ => {}
                }
            }
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, at: u64) {
        let [hi, lo] = val.to_be_bytes();
        self.write_byte(addr, hi, at);
        self.write_byte(addr.wrapping_add(1), lo, at);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if self.pia.irq_a() || self.pia.irq_b() { 4 } else { 0 }
    }
}

impl M68kDacBoard {
    /// Creates a Cheap Squeak Deluxe sound board (`csd`).
    #[must_use]
    pub fn new_csd(rom: Vec<u8>, suspended: bool) -> Self {
        Self::new(M68kDacBoardKind::CheapSqueakDeluxe, rom, suspended)
    }

    /// Creates a Sounds Good sound board (`sg`).
    #[must_use]
    pub fn new_sounds_good(rom: Vec<u8>) -> Self {
        Self::new(M68kDacBoardKind::SoundsGood, rom, false)
    }

    fn new(kind: M68kDacBoardKind, rom: Vec<u8>, suspended: bool) -> Self {
        let rate = (M68K_SOUND_CPU_HZ / u64::from(M68K_DAC_CYCLES_PER_SAMPLE)) as f64;
        let mut board = Self {
            kind,
            cpu: M68kCpu::new(),
            rom,
            ram: [0; 0x1000],
            pia: Pia6821::new(),
            status: 0,
            dac_val: 512,
            reset_held: false,
            suspended,
            sample_acc: 0,
            // Cascaded ~5.3 kHz low-pass modeling the LM359 MFB DAC reconstruction network.
            lp1: LowPass1::new(5350.0, rate),
            lp2: LowPass1::new(5350.0, rate),
            dc: DcBlocker::default(),
            mono_buf: Vec::with_capacity(2048),
        };
        board.reset();
        board
    }

    /// Resets the M68000 sound CPU, PIA, RAM, and DAC filter state.
    pub fn reset(&mut self) {
        self.ram.fill(0);
        self.pia.reset();
        self.status = 0;
        self.dac_val = 512;
        self.reset_held = false;
        self.sample_acc = 0;
        self.lp1.reset();
        self.lp2.reset();
        self.dc.reset();
        self.mono_buf.clear();
        if !self.suspended && self.rom.len() >= 8 {
            let mut bus = M68kDacBus {
                kind: self.kind,
                rom: &self.rom,
                ram: &mut self.ram,
                pia: &mut self.pia,
                status: &mut self.status,
                dac_val: &mut self.dac_val,
            };
            self.cpu.reset(&mut bus);
        }
    }

    /// Clears the per-frame mono sample buffer.
    pub fn begin_frame(&mut self) {
        self.mono_buf.clear();
    }

    /// Reads the 2-bit status register returned to the main CPU.
    #[inline]
    #[must_use]
    pub const fn read_status(&self) -> u8 {
        self.status
    }

    /// Sounds Good external write: bits 1..4 -> PIA Port B nibble, inverted bit 0 -> PIA CA1.
    pub fn write_sounds_good(&mut self, data: u8) {
        self.pia.set_port_b_in((data >> 1) & 0x0F);
        self.pia.set_ca1((data & 0x01) == 0);
        self.cpu.invalidate_irq_cache();
    }

    /// Cheap Squeak Deluxe external 4-bit data nibble write (`sr_w`).
    pub fn write_csd_data(&mut self, data: u8) {
        self.pia.set_port_b_in(data & 0x0F);
    }

    /// Cheap Squeak Deluxe external SIRQ line write (`sirq_w`: inverted into PIA CA1).
    pub fn write_csd_sirq(&mut self, high: bool) {
        self.pia.set_ca1(!high);
        self.cpu.invalidate_irq_cache();
    }

    /// Drives the board reset line (`true` holds CPU in reset, release triggers reset vector).
    pub fn set_reset(&mut self, active: bool) {
        if active {
            self.reset_held = true;
            self.pia.reset();
        } else if self.reset_held {
            self.reset_held = false;
            if !self.suspended && self.rom.len() >= 8 {
                let mut bus = M68kDacBus {
                    kind: self.kind,
                    rom: &self.rom,
                    ram: &mut self.ram,
                    pia: &mut self.pia,
                    status: &mut self.status,
                    dac_val: &mut self.dac_val,
                };
                self.cpu.reset(&mut bus);
            }
        }
    }

    /// Steps the M68000 sound board by `cycles` 8 MHz cycles, rendering 62.5 kHz mono PCM.
    pub fn step_cycles(&mut self, cycles: u32, render_audio: bool) {
        if self.suspended || self.rom.len() < 8 {
            return;
        }
        let mut remaining = cycles;
        while remaining > 0 {
            let chunk = remaining.min(M68K_DAC_CYCLES_PER_SAMPLE - self.sample_acc);
            if !self.reset_held {
                let target = self.cpu.cycles() + u64::from(chunk);
                let mut bus = M68kDacBus {
                    kind: self.kind,
                    rom: &self.rom,
                    ram: &mut self.ram,
                    pia: &mut self.pia,
                    status: &mut self.status,
                    dac_val: &mut self.dac_val,
                };
                self.cpu.run(&mut bus, target);
            }
            self.sample_acc += chunk;
            if self.sample_acc >= M68K_DAC_CYCLES_PER_SAMPLE {
                self.sample_acc -= M68K_DAC_CYCLES_PER_SAMPLE;
                if render_audio {
                    // 10-bit unsigned AD7533 DAC centered around 512 -> signed i16 range.
                    let raw = (i32::from(self.dac_val) - 512) * 56;
                    let f1 = self.lp1.process(raw);
                    let f2 = self.lp2.process(f1);
                    let out = self.dc.process(f2).clamp(-32768, 32767) as i16;
                    self.mono_buf.push(out);
                }
            }
            remaining -= chunk;
        }
    }

    /// Mixes the accumulated native 62.5 kHz mono PCM into `mixer`.
    pub fn mix_into(&self, mixer: &mut AudioMixer, gain_q8: i32) {
        if !self.mono_buf.is_empty() {
            mixer.mix_resampled_mono(&self.mono_buf, gain_q8);
        }
    }
}

impl Stateful for M68kDacBoard {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"M68S", 1, |io, _| {
            self.cpu.state(io);
            self.ram.state(io);
            self.pia.state(io);
            self.status.state(io);
            self.dac_val.state(io);
            self.reset_held.state(io);
            self.sample_acc.state(io);
            self.lp1.state(io);
            self.lp2.state(io);
            self.dc.state(io);
        });
    }
}

// ---------------------------------------------------------------------------
// Midway Turbo Cheap Squeak (MC6809E @ 2 MHz + PIA6821 + 10-bit AD7533 DAC)
// ---------------------------------------------------------------------------

/// Turbo Cheap Squeak MC6809E E-clock (`8 MHz / 4 = 2 MHz`).
pub const TCS_CPU_HZ: u64 = 2_000_000;

/// E-clock cycles per native DAC sample (`2 MHz / 32 = 62,500 Hz`).
const TCS_CYCLES_PER_SAMPLE: u32 = 32;

/// Midway Turbo Cheap Squeak sound board (MC6809E + MC6821 PIA + 10-bit AD7533 DAC).
#[derive(Clone)]
pub struct TurboChipSqueak {
    cpu: M6809Cpu,
    rom: Vec<u8>,
    ram: [u8; 0x800],
    pia: Pia6821,
    status: u8,
    dac_val: u16,
    reset_held: bool,
    cycle_debt: i32,
    sample_acc: u32,
    lp1: LowPass1,
    lp2: LowPass1,
    dc: DcBlocker,
    mono_buf: Vec<i16>,
}

struct TcsBus<'a> {
    rom: &'a [u8],
    ram: &'a mut [u8; 0x800],
    pia: &'a mut Pia6821,
    status: &'a mut u8,
    dac_val: &'a mut u16,
}

impl M6809Bus for TcsBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x3FFF => self.ram[usize::from(addr & 0x7FF)],
            0x4000..=0x7FFF => self.pia.read_alt((addr & 3) as u8),
            0x8000..=0xFFFF => {
                let off = if self.rom.len() >= 0x10000 {
                    usize::from(addr)
                } else {
                    usize::from(addr - 0x8000)
                };
                self.rom.get(off).copied().unwrap_or(0xFF)
            }
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x3FFF => self.ram[usize::from(addr & 0x7FF)] = val,
            0x4000..=0x7FFF => {
                let (wrote_pa, wrote_pb) = self.pia.write_alt((addr & 3) as u8, val);
                if wrote_pa {
                    let pa = self.pia.port_a_out();
                    *self.dac_val = (u16::from(pa) << 2) | (*self.dac_val & 3);
                }
                if wrote_pb {
                    let pb = self.pia.port_b_out();
                    *self.dac_val = (*self.dac_val & !3) | u16::from(pb >> 6);
                    *self.status = (pb >> 4) & 3;
                }
            }
            _ => {}
        }
    }
}

impl TurboChipSqueak {
    /// Creates a Turbo Cheap Squeak board from its 32 KiB ROM image (mapped at `0x8000..=0xFFFF`).
    #[must_use]
    pub fn new(rom: Vec<u8>) -> Self {
        let rate = (TCS_CPU_HZ / u64::from(TCS_CYCLES_PER_SAMPLE)) as f64;
        let mut board = Self {
            cpu: M6809Cpu::new(),
            rom,
            ram: [0; 0x800],
            pia: Pia6821::new(),
            status: 0,
            dac_val: 512,
            reset_held: false,
            cycle_debt: 0,
            sample_acc: 0,
            lp1: LowPass1::new(5350.0, rate),
            lp2: LowPass1::new(5350.0, rate),
            dc: DcBlocker::default(),
            mono_buf: Vec::with_capacity(2048),
        };
        board.reset();
        board
    }

    /// Resets the MC6809E CPU, PIA, RAM, and DAC filters.
    pub fn reset(&mut self) {
        self.ram.fill(0);
        self.pia.reset();
        self.status = 0;
        self.dac_val = 512;
        self.reset_held = false;
        self.cycle_debt = 0;
        self.sample_acc = 0;
        self.lp1.reset();
        self.lp2.reset();
        self.dc.reset();
        self.mono_buf.clear();
        if !self.rom.is_empty() {
            let mut bus = TcsBus {
                rom: &self.rom,
                ram: &mut self.ram,
                pia: &mut self.pia,
                status: &mut self.status,
                dac_val: &mut self.dac_val,
            };
            self.cpu.reset(&mut bus);
        }
    }

    /// Clears the per-frame mono PCM buffer.
    pub fn begin_frame(&mut self) {
        self.mono_buf.clear();
    }

    /// Reads the 2-bit outgoing status value.
    #[inline]
    #[must_use]
    pub const fn read_status(&self) -> u8 {
        self.status
    }

    /// Writes a command byte from the main CPU (`bits 1..4 -> Port B`, `~bit 0 -> CA1`).
    pub fn write(&mut self, data: u8) {
        self.pia.set_port_b_in((data >> 1) & 0x0F);
        self.pia.set_ca1((data & 0x01) == 0);
        self.cpu.set_irq(self.pia.irq_a() || self.pia.irq_b());
    }

    /// Controls the reset line.
    pub fn set_reset(&mut self, active: bool) {
        if active {
            self.reset_held = true;
            self.pia.reset();
        } else if self.reset_held {
            self.reset_held = false;
            if !self.rom.is_empty() {
                let mut bus = TcsBus {
                    rom: &self.rom,
                    ram: &mut self.ram,
                    pia: &mut self.pia,
                    status: &mut self.status,
                    dac_val: &mut self.dac_val,
                };
                self.cpu.reset(&mut bus);
            }
        }
    }

    /// Steps the Turbo Cheap Squeak board by `cycles` 2 MHz E-clock cycles.
    pub fn step_cycles(&mut self, cycles: u32, render_audio: bool) {
        if self.rom.is_empty() {
            return;
        }
        let mut remaining = cycles;
        while remaining > 0 {
            let chunk = remaining.min(TCS_CYCLES_PER_SAMPLE - self.sample_acc);
            if !self.reset_held {
                self.cycle_debt += chunk as i32;
                while self.cycle_debt > 0 {
                    self.cpu.set_irq(self.pia.irq_a() || self.pia.irq_b());
                    let mut bus = TcsBus {
                        rom: &self.rom,
                        ram: &mut self.ram,
                        pia: &mut self.pia,
                        status: &mut self.status,
                        dac_val: &mut self.dac_val,
                    };
                    let used = self.cpu.step(&mut bus) as i32;
                    self.cycle_debt -= used.max(1);
                }
            }
            self.sample_acc += chunk;
            if self.sample_acc >= TCS_CYCLES_PER_SAMPLE {
                self.sample_acc -= TCS_CYCLES_PER_SAMPLE;
                if render_audio {
                    let raw = (i32::from(self.dac_val) - 512) * 56;
                    let f1 = self.lp1.process(raw);
                    let f2 = self.lp2.process(f1);
                    let out = self.dc.process(f2).clamp(-32768, 32767) as i16;
                    self.mono_buf.push(out);
                }
            }
            remaining -= chunk;
        }
    }

    /// Mixes the accumulated native 62.5 kHz mono PCM into `mixer`.
    pub fn mix_into(&self, mixer: &mut AudioMixer, gain_q8: i32) {
        if !self.mono_buf.is_empty() {
            mixer.mix_resampled_mono(&self.mono_buf, gain_q8);
        }
    }
}

impl Stateful for TurboChipSqueak {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"MTCS", 1, |io, _| {
            self.cpu.state(io);
            self.ram.state(io);
            self.pia.state(io);
            self.status.state(io);
            self.dac_val.state(io);
            self.reset_held.state(io);
            self.cycle_debt.state(io);
            self.sample_acc.state(io);
            self.lp1.state(io);
            self.lp2.state(io);
            self.dc.state(io);
        });
    }
}

// ---------------------------------------------------------------------------
// Bally Squawk & Talk (MC6802 @ 894,886 Hz + Dual PIA6821 + AD558 DAC + TMS5200)
// ---------------------------------------------------------------------------

/// Squawk & Talk M6802 E-clock (`3.579545 MHz / 4 = 894,886 Hz`).
pub const SNT_CPU_HZ: u64 = 894_886;

/// E-clock cycles per native DAC sample (`894,886 / 16 ~= 55,930 Hz`).
const SNT_CYCLES_PER_SAMPLE: u32 = 16;

/// Minimal TMS5200 Speak-External FIFO/status interface used by Squawk & Talk (`dotrone`/`nflfoot`).
///
/// Tracks ready/buffer-low/talk-status handshake flags so the M6802 sound ROM executes cleanly
/// without stalling on speech commands while also outputting the board's 8-bit AD558 DAC audio.
#[derive(Clone, Debug, Default)]
pub struct Tms5200Interface {
    fifo: [u8; 16],
    fifo_len: u8,
    rsq: bool,
    wsq: bool,
    data_bus: u8,
    talking: bool,
    frame_timer: u32,
}

impl Tms5200Interface {
    /// Resets the TMS5200 handshake state.
    pub fn reset(&mut self) {
        self.fifo = [0; 16];
        self.fifo_len = 0;
        self.rsq = true;
        self.wsq = true;
        self.data_bus = 0;
        self.talking = false;
        self.frame_timer = 0;
    }

    /// Reads the TMS5200 status byte (bit 7 = Talk Status, bit 6 = Buffer Low, bit 5 = Buffer Empty).
    #[must_use]
    pub const fn status_r(&self) -> u8 {
        let mut s = 0u8;
        if self.talking {
            s |= 0x80;
        }
        if self.fifo_len <= 8 {
            s |= 0x40;
        }
        if self.fifo_len == 0 {
            s |= 0x20;
        }
        s
    }

    /// Latches data written on PIA1 Port A.
    pub fn data_w(&mut self, data: u8) {
        self.data_bus = data;
    }

    /// Updates `/RS` and `/WS` strobes from PIA1 Port B.
    pub fn control_w(&mut self, rsq: bool, wsq: bool) {
        let prev_wsq = self.wsq;
        self.rsq = rsq;
        self.wsq = wsq;
        if prev_wsq && !wsq {
            // Falling edge of /WS: command or Speak External FIFO byte.
            if !self.talking {
                if (self.data_bus & 0x70) == 0x60 {
                    // Speak External command
                    self.talking = true;
                    self.fifo_len = 0;
                } else if (self.data_bus & 0x70) == 0x70 {
                    // Reset command
                    self.talking = false;
                    self.fifo_len = 0;
                }
            } else if (self.fifo_len as usize) < self.fifo.len() {
                self.fifo[usize::from(self.fifo_len)] = self.data_bus;
                self.fifo_len += 1;
            }
        }
    }

    /// Advances the speech frame drain timer (`~40 Hz` = 25 ms per LPC frame).
    pub fn tick(&mut self, cycles: u32) -> bool {
        if self.talking {
            self.frame_timer += cycles;
            if self.frame_timer >= 22_000 {
                self.frame_timer -= 22_000;
                if self.fifo_len > 0 {
                    self.fifo_len -= 1;
                } else {
                    self.talking = false;
                }
            }
        }
        // IRQ asserted low when buffer low or finished talking.
        self.talking && self.fifo_len <= 8
    }
}

impl Stateful for Tms5200Interface {
    fn state(&mut self, io: &mut StateIo) {
        self.fifo.state(io);
        self.fifo_len.state(io);
        self.rsq.state(io);
        self.wsq.state(io);
        self.data_bus.state(io);
        self.talking.state(io);
        self.frame_timer.state(io);
    }
}

/// Bally Squawk & Talk sound board (MC6802 + dual MC6821 PIA + AD558 8-bit DAC + TMS5200).
#[derive(Clone)]
pub struct SquawkAndTalk {
    cpu: M6800Cpu,
    rom: Vec<u8>,
    pia1: Pia6821,
    pia2: Pia6821,
    tms: Tms5200Interface,
    sound_select: u8,
    dac_val: u8,
    cycle_debt: i32,
    sample_acc: u32,
    dc: DcBlocker,
    mono_buf: Vec<i16>,
}

struct SntBus<'a> {
    rom: &'a [u8],
    pia1: &'a mut Pia6821,
    pia2: &'a mut Pia6821,
    tms: &'a mut Tms5200Interface,
    sound_select: u8,
    dac_val: &'a mut u8,
}

impl M6800Bus for SntBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0080..=0x7FFF => {
                // MAME squawk_n_talk_map:
                // 0x0080..=0x0083 mirror 0x4F6C -> pia2 (bit 4 == 0, bit 7 == 1)
                // 0x0090..=0x0093 mirror 0x4F6C -> pia1 (bit 4 == 1, bit 7 == 1)
                if (addr & 0x3080) == 0x0080 {
                    if (addr & 0x0010) != 0 {
                        self.pia1.set_port_a_in(self.tms.status_r());
                        self.pia1.read((addr & 3) as u8)
                    } else {
                        self.pia2.set_port_a_in(!self.sound_select & 0x1F);
                        self.pia2.read((addr & 3) as u8)
                    }
                } else {
                    0xFF
                }
            }
            0x8000..=0xFFFF => {
                let off = if self.rom.len() >= 0x10000 {
                    usize::from(0x8000 | (addr & 0x3FFF))
                } else {
                    usize::from(addr & 0x3FFF)
                };
                self.rom.get(off).copied().unwrap_or(0xFF)
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        if (addr & 0xB000) == 0x1000 {
            *self.dac_val = val;
        } else if (0x0080..=0x7FFF).contains(&addr) && (addr & 0x3080) == 0x0080 {
            if (addr & 0x0010) != 0 {
                let (wrote_pa, wrote_pb) = self.pia1.write((addr & 3) as u8, val);
                if wrote_pa {
                    self.tms.data_w(self.pia1.port_a_out());
                }
                if wrote_pb {
                    let pb = self.pia1.port_b_out();
                    self.tms.control_w((pb & 0x01) != 0, (pb & 0x02) != 0);
                }
            } else {
                let _ = self.pia2.write((addr & 3) as u8, val);
            }
        }
    }
}

impl SquawkAndTalk {
    /// Creates a Bally Squawk & Talk sound board from its 16 KiB ROM image (`0x8000..=0xBFFF`).
    #[must_use]
    pub fn new(rom: Vec<u8>) -> Self {
        let mut board = Self {
            cpu: M6800Cpu::new(M6800Variant::M6802),
            rom,
            pia1: Pia6821::new(),
            pia2: Pia6821::new(),
            tms: Tms5200Interface::default(),
            sound_select: 0,
            dac_val: 0x80,
            cycle_debt: 0,
            sample_acc: 0,
            dc: DcBlocker::default(),
            mono_buf: Vec::with_capacity(2048),
        };
        board.reset();
        board
    }

    /// Resets the Squawk & Talk board.
    pub fn reset(&mut self) {
        self.pia1.reset();
        self.pia2.reset();
        self.tms.reset();
        self.sound_select = 0;
        self.dac_val = 0x80;
        self.cycle_debt = 0;
        self.sample_acc = 0;
        self.dc.reset();
        self.mono_buf.clear();
        if !self.rom.is_empty() {
            let mut bus = SntBus {
                rom: &self.rom,
                pia1: &mut self.pia1,
                pia2: &mut self.pia2,
                tms: &mut self.tms,
                sound_select: self.sound_select,
                dac_val: &mut self.dac_val,
            };
            self.cpu.reset(&mut bus);
        }
    }

    /// Clears the per-frame mono PCM buffer.
    pub fn begin_frame(&mut self) {
        self.mono_buf.clear();
    }

    /// Sets the 5-bit sound select latch (inverted into PIA2 Port A).
    pub fn sound_select(&mut self, data: u8) {
        self.sound_select = data & 0x1F;
    }

    /// Drives the sound interrupt strobe (inverted into PIA2 CB1).
    pub fn sound_int(&mut self, high: bool) {
        self.pia2.set_cb1(!high);
    }

    /// Steps Squawk & Talk by `cycles` 894.9 kHz M6802 E-cycles.
    pub fn step_cycles(&mut self, cycles: u32, render_audio: bool) {
        if self.rom.is_empty() {
            return;
        }
        let mut remaining = cycles;
        while remaining > 0 {
            let chunk = remaining.min(SNT_CYCLES_PER_SAMPLE - self.sample_acc);
            let tms_irq = self.tms.tick(chunk);
            self.pia1.set_cb1(tms_irq);
            self.cycle_debt += chunk as i32;
            while self.cycle_debt > 0 {
                let irq = self.pia1.irq_a()
                    || self.pia1.irq_b()
                    || self.pia2.irq_a()
                    || self.pia2.irq_b();
                self.cpu.set_irq(irq);
                let mut bus = SntBus {
                    rom: &self.rom,
                    pia1: &mut self.pia1,
                    pia2: &mut self.pia2,
                    tms: &mut self.tms,
                    sound_select: self.sound_select,
                    dac_val: &mut self.dac_val,
                };
                let used = self.cpu.step(&mut bus) as i32;
                self.cycle_debt -= used.max(1);
            }
            self.sample_acc += chunk;
            if self.sample_acc >= SNT_CYCLES_PER_SAMPLE {
                self.sample_acc -= SNT_CYCLES_PER_SAMPLE;
                if render_audio {
                    let raw = (i32::from(self.dac_val) - 128) * 180;
                    let out = self.dc.process(raw).clamp(-32768, 32767) as i16;
                    self.mono_buf.push(out);
                }
            }
            remaining -= chunk;
        }
    }

    /// Mixes the accumulated mono PCM into `mixer`.
    pub fn mix_into(&self, mixer: &mut AudioMixer, gain_q8: i32) {
        if !self.mono_buf.is_empty() {
            mixer.mix_resampled_mono(&self.mono_buf, gain_q8);
        }
    }
}

impl Stateful for SquawkAndTalk {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"BSNT", 1, |io, _| {
            self.cpu.state(io);
            self.pia1.state(io);
            self.pia2.state(io);
            self.tms.state(io);
            self.sound_select.state(io);
            self.dac_val.state(io);
            self.cycle_debt.state(io);
            self.sample_acc.state(io);
            self.dc.state(io);
        });
    }
}

// ---------------------------------------------------------------------------
// Williams / Midway System 11 Background Sound Board (MCR68: archrivl, pigskin, trisport)
// MC6809E @ 2 MHz + MC6821 PIA + YM2151 @ 3.579545 MHz + HC55516 CVSD + MC1408 8-bit DAC
// ---------------------------------------------------------------------------

/// System 11 BG MC6809E E-clock (`8 MHz / 4 = 2 MHz`).
pub const S11BG_CPU_HZ: u64 = 2_000_000;

/// YM2151 native sample clock (`3,579,545 / 64 = 55,930.39 Hz`).
const S11BG_YM_SAMPLE_NUM: u64 = 3_579_545;
const S11BG_YM_SAMPLE_DEN: u64 = 64 * S11BG_CPU_HZ;

/// Williams/Midway System 11 Background Sound Board (`D-11581` / `S11C_BG`):
/// MC68B09E + MC6821 PIA + YM2151 OPM + HC55516 CVSD + MC1408 8-bit DAC.
#[derive(Clone)]
pub struct S11BgSoundBoard {
    cpu: M6809Cpu,
    rom: Vec<u8>,
    ram: [u8; 0x800],
    pia: Pia6821,
    ym2151: Ym2151,
    cvsd: Hc55516,
    bank: u8,
    dac_val: u8,
    cvsd_sample: i16,
    old_resetq: bool,
    cycle_debt: i32,
    ym_acc: u64,
    cvsd_lp1: LowPass1,
    cvsd_lp2: LowPass1,
    dac_dc: DcBlocker,
    stereo_buf: Vec<i16>,
}

struct S11BgBus<'a> {
    rom: &'a [u8],
    ram: &'a mut [u8; 0x800],
    pia: &'a mut Pia6821,
    ym2151: &'a mut Ym2151,
    cvsd: &'a mut Hc55516,
    bank: &'a mut u8,
    dac_val: &'a mut u8,
    cvsd_sample: &'a mut i16,
}

impl M6809Bus for S11BgBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x1FFF => self.ram[usize::from(addr & 0x7FF)],
            0x2000..=0x3FFF => self.ym2151.read_port((addr & 1) as u8),
            0x4000..=0x5FFF => self.pia.read((addr & 3) as u8),
            0x8000..=0xFFFF => {
                let bank_off = usize::from(*self.bank) * 0x8000;
                let off = bank_off + usize::from(addr & 0x7FFF);
                self.rom.get(off).copied().unwrap_or(0xFF)
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x1FFF => self.ram[usize::from(addr & 0x7FF)] = val,
            0x2000..=0x3FFF => self.ym2151.write_port((addr & 1) as u8, val),
            0x4000..=0x5FFF => {
                let prev_ca2 = self.pia.ca2_out();
                let (wrote_pa, _wrote_pb) = self.pia.write((addr & 3) as u8, val);
                if wrote_pa {
                    *self.dac_val = self.pia.port_a_out();
                }
                let new_ca2 = self.pia.ca2_out();
                if prev_ca2 && !new_ca2 {
                    self.ym2151.reset();
                }
            }
            0x6000..=0x67FF => {
                if let Some(s) = self.cvsd.set_clock(true) {
                    *self.cvsd_sample = s;
                }
            }
            0x6800..=0x6FFF => {
                let _ = self.cvsd.set_clock(false);
                self.cvsd.set_digit((val & 1) != 0);
            }
            0x7800..=0x7FFF => {
                // bitswap<8>(data, 7,6,5,4,1,0,3,2) & 0x0F
                let b = ((val & 0x03) << 2) | ((val >> 2) & 0x03);
                *self.bank = b & 0x0F;
            }
            _ => {}
        }
    }
}

impl S11BgSoundBoard {
    /// Creates a System 11 Background Sound Board from its 512 KiB banked ROM image
    /// (16 banks of 32 KiB: U4 at 0x00000, U19 at 0x20000, U20 at 0x40000).
    #[must_use]
    pub fn new(rom: Vec<u8>) -> Self {
        let ym_rate = 3_579_545.0 / 64.0;
        let mut board = Self {
            cpu: M6809Cpu::new(),
            rom,
            ram: [0; 0x800],
            pia: Pia6821::new(),
            ym2151: Ym2151::new(),
            cvsd: Hc55516::with_variant(CvsdVariant::Hc55516),
            bank: 0,
            dac_val: 0x80,
            cvsd_sample: 0,
            old_resetq: true,
            cycle_debt: 0,
            ym_acc: 0,
            // Cascaded CVSD low-pass reconstruction filter (~3.6 kHz).
            cvsd_lp1: LowPass1::new(3600.0, ym_rate),
            cvsd_lp2: LowPass1::new(3600.0, ym_rate),
            dac_dc: DcBlocker::default(),
            stereo_buf: Vec::with_capacity(4096),
        };
        board.reset();
        board
    }

    /// Resets the MC6809E CPU, PIA, YM2151, HC55516, and bank register.
    pub fn reset(&mut self) {
        self.ram.fill(0);
        self.pia.reset();
        self.ym2151.reset();
        self.cvsd.reset();
        self.bank = 0;
        self.dac_val = 0x80;
        self.cvsd_sample = 0;
        self.old_resetq = true;
        self.cycle_debt = 0;
        self.ym_acc = 0;
        self.cvsd_lp1.reset();
        self.cvsd_lp2.reset();
        self.dac_dc.reset();
        self.stereo_buf.clear();
        self.reset_cpu();
    }

    fn reset_cpu(&mut self) {
        self.bank = 0;
        if !self.rom.is_empty() {
            let mut bus = S11BgBus {
                rom: &self.rom,
                ram: &mut self.ram,
                pia: &mut self.pia,
                ym2151: &mut self.ym2151,
                cvsd: &mut self.cvsd,
                bank: &mut self.bank,
                dac_val: &mut self.dac_val,
                cvsd_sample: &mut self.cvsd_sample,
            };
            self.cpu.reset(&mut bus);
        }
    }

    /// Clears the per-frame stereo PCM buffer.
    pub fn begin_frame(&mut self) {
        self.stereo_buf.clear();
    }

    /// Writes the 8-bit command byte from the MCR68 main CPU to PIA Port B.
    pub fn data_w(&mut self, data: u8) {
        self.pia.set_port_b_in(data);
    }

    /// Drives the PIA CB1 strobe (`/STB`) from MCR68 control bit 8.
    pub fn ctrl_w(&mut self, high: bool) {
        self.pia.set_cb1(high);
        self.update_irqs();
    }

    /// Drives the PIA CB2 extra strobe (`/STBR`) from MCR68 control bit 9.
    pub fn extra_w(&mut self, high: bool) {
        self.pia.set_cb2(high);
        self.update_irqs();
    }

    /// Drives the active-low `/RESET` line from MCR68 control bit 10 (`resetq_w`).
    pub fn resetq_w(&mut self, state: bool) {
        if self.old_resetq && !state {
            self.reset_cpu();
        }
        self.old_resetq = state;
    }

    fn update_irqs(&mut self) {
        // S11 BG wiring: PIA IRQA -> FIRQ, PIA IRQB -> NMI.
        self.cpu.set_firq(self.pia.irq_a());
        self.cpu.set_nmi(self.pia.irq_b());
    }

    /// Steps the System 11 BG sound board by `cycles` 2 MHz MC6809E E-cycles.
    pub fn step_cycles(&mut self, cycles: u32, render_audio: bool) {
        if self.rom.is_empty() {
            return;
        }
        // Step in small sub-chunks (~36 E-cycles ~= 1 YM2151 sample) for crisp DAC/CVSD timing.
        let mut remaining = cycles;
        while remaining > 0 {
            let chunk = remaining.min(36);
            self.cycle_debt += chunk as i32;
            while self.cycle_debt > 0 {
                self.update_irqs();
                let mut bus = S11BgBus {
                    rom: &self.rom,
                    ram: &mut self.ram,
                    pia: &mut self.pia,
                    ym2151: &mut self.ym2151,
                    cvsd: &mut self.cvsd,
                    bank: &mut self.bank,
                    dac_val: &mut self.dac_val,
                    cvsd_sample: &mut self.cvsd_sample,
                };
                let used = self.cpu.step(&mut bus) as i32;
                self.cycle_debt -= used.max(1);
            }

            self.ym_acc += u64::from(chunk) * S11BG_YM_SAMPLE_NUM;
            while self.ym_acc >= S11BG_YM_SAMPLE_DEN {
                self.ym_acc -= S11BG_YM_SAMPLE_DEN;
                let (ym_l, ym_r) = if render_audio {
                    self.ym2151.step_sample()
                } else {
                    self.ym2151.step_timers_only(1);
                    (0, 0)
                };
                // YM2151 /IRQ is inverted into PIA CA1.
                self.pia.set_ca1(!self.ym2151.irq());
                self.update_irqs();

                if render_audio {
                    let dac = self.dac_dc.process((i32::from(self.dac_val) - 128) * 140);
                    let cvsd_f1 = self.cvsd_lp1.process(i32::from(self.cvsd_sample));
                    let cvsd_f2 = self.cvsd_lp2.process(cvsd_f1);
                    // Mix YM2151 stereo + MC1408 DAC + HC55516 CVSD per D-11581 resistor weights.
                    let l =
                        (i32::from(ym_l) * 3 / 4 + dac + cvsd_f2 / 2).clamp(-32768, 32767) as i16;
                    let r =
                        (i32::from(ym_r) * 3 / 4 + dac + cvsd_f2 / 2).clamp(-32768, 32767) as i16;
                    self.stereo_buf.push(l);
                    self.stereo_buf.push(r);
                }
            }
            remaining -= chunk;
        }
    }

    /// Mixes the accumulated native 55.93 kHz stereo PCM into `mixer`.
    pub fn mix_into(&self, mixer: &mut AudioMixer, gain_q8: i32) {
        if !self.stereo_buf.is_empty() {
            mixer.mix_resampled_stereo(&self.stereo_buf, gain_q8);
        }
    }
}

impl Stateful for S11BgSoundBoard {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"S11B", 1, |io, _| {
            self.cpu.state(io);
            self.ram.state(io);
            self.pia.state(io);
            self.ym2151.state(io);
            self.cvsd.state(io);
            self.bank.state(io);
            self.dac_val.state(io);
            self.cvsd_sample.state(io);
            self.old_resetq.state(io);
            self.cycle_debt.state(io);
            self.ym_acc.state(io);
            self.cvsd_lp1.state(io);
            self.cvsd_lp2.state(io);
            self.dac_dc.state(io);
        });
    }
}
