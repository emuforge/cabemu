//! Williams 1st-Generation extended, Speech (HC55516 CVSD), 2nd-Generation,
//! and System 11 Older Background Audio (`s11_obg`) sound boards.
//!
//! Hardware references (audited MAME `mame0289` BSD-3-Clause):
//! - `src/mame/williams/williams.cpp`, `src/mame/williams/williams_m.cpp`
//! - `src/mame/shared/s11c_bg.cpp`, `src/mame/shared/s11c_bg.h`
//!
//! Speech synthesis uses clean-room `forge-hc55516` (Harris HC-55516 CVSD)
//! and FM music on Joust 2 uses `forge-ym2151` (Yamaha YM2151 OPM).

use cab_sched::levels::{HC55516, route};
use forge_hc55516::Hc55516;
use forge_m6809::{Bus as Bus6809, Cpu as Cpu6809};
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;

use crate::classic::williams_sound::{M6800Bus, M6800Cpu};
use crate::classic_ext::wave1::williams_ext::pia::{ExtPia6821, PiaEvent};

/// Standard Williams 1st-Gen sound CPU effective clock in Hz (`3_579_545 / 4`).
pub const SOUND_CLOCK_STANDARD_HZ: u64 = 894_886;
/// Next Century bootleg sound CPU effective clock in Hz (`3_120_000 / 4`).
pub const SOUND_CLOCK_NEXTCENT_HZ: u64 = 780_000;
/// Williams 2nd-Gen sound CPU effective clock in Hz (`12_000_000 / 3 / 4`).
pub const SOUND_CLOCK_GEN2_HZ: u64 = 1_000_000;
/// Joust 2 S11 OBG background sound CPU clock in Hz (`8_000_000 / 4`).
pub const S11_OBG_CPU_CLOCK_HZ: u64 = 2_000_000;
/// Joust 2 S11 OBG YM2151 input clock in Hz (`3_579_545`).
const S11_OBG_YM2151_CLOCK_HZ: u64 = 3_579_545;

/// Sound CPU cycles per native DAC/CVSD sample capture (`~44.74 kHz` at 894.886 kHz,
/// `39.0 kHz` at 780 kHz, `50.0 kHz` at 1 MHz).
const DAC_SAMPLE_DIV: u32 = 20;

/// Memory map variant for a Williams 6808/6802 sound board.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SoundMapKind {
    /// 1st-Gen sound map: RAM `$0000..=$007F` or `$00FF`, PIA2 at `$0400/$8400`, ROM `$B000..=$FFFF`.
    Gen1,
    /// 2nd-Gen sound map: RAM `$0000..=$00FF`, PIA2 at `$2000..=$3FFF`, ROM `$E000..=$FFFF`.
    Gen2,
}

/// Configuration for [`WilliamsExtSoundBoard`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SoundBoardConfig {
    /// Effective CPU E-clock frequency in Hz.
    pub clock_hz: u64,
    /// Whether the extra 128B MC6810 RAM (`$0080..=$00FF`) is populated.
    pub extended_ram: bool,
    /// Whether a Harris HC-55516 CVSD speech decoder is wired to PIA2 CA2 (digit) and CB2 (clock).
    pub has_cvsd: bool,
    /// Sound CPU address map (1st-Gen vs 2nd-Gen).
    pub map_kind: SoundMapKind,
    /// Whether Port A external input overrides output mask on PIA2 (`inferno`).
    pub pia_pa_input_override: bool,
}

/// Williams 6808/6802 sound board with MC1408 DAC and optional HC55516 CVSD speech.
pub struct WilliamsExtSoundBoard {
    cfg: SoundBoardConfig,
    rom: Vec<u8>,
    ram: [u8; 256],
    cpu: M6800Cpu,
    pia: ExtPia6821,
    cvsd: Hc55516,
    dac_level: u8,
    cycle_credit: i32,
    sample_accum: u32,
    dac_dc_prev_in: i32,
    dac_dc_prev_out: i32,
    cvsd_lp: i32,
    cvsd_dc_prev_in: i32,
    cvsd_dc_prev_out: i32,
    cvsd_bits_clocked: u64,
    /// Latest Port A output written by a Gen2 sound board (fed back to Main PIA1 Port B).
    gen2_reply_pa: u8,
    /// Latest CA2 output written by a Gen2 sound board (fed back to Main PIA1 CB1).
    gen2_reply_ca2: bool,
    samples: Vec<i16>,
}

impl WilliamsExtSoundBoard {
    /// Creates a new Williams extended sound board from a 64 KiB ROM image.
    #[must_use]
    pub fn new(rom_image: &[u8], cfg: SoundBoardConfig) -> Self {
        let mut rom = vec![0u8; 0x10000];
        let len = rom_image.len().min(0x10000);
        rom[..len].copy_from_slice(&rom_image[..len]);

        let mut pia = ExtPia6821::new();
        if cfg.pia_pa_input_override {
            pia.set_port_a_input_override_mask(0xFF);
        }

        let mut board = Self {
            cfg,
            rom,
            ram: [0; 256],
            cpu: M6800Cpu::new(),
            pia,
            cvsd: Hc55516::new(),
            dac_level: 0x80,
            cycle_credit: 0,
            sample_accum: 0,
            dac_dc_prev_in: 0,
            dac_dc_prev_out: 0,
            cvsd_lp: 0,
            cvsd_dc_prev_in: 0,
            cvsd_dc_prev_out: 0,
            cvsd_bits_clocked: 0,
            gen2_reply_pa: 0xFF,
            gen2_reply_ca2: true,
            samples: Vec::with_capacity(1024),
        };
        board.reset();
        board
    }

    /// Returns the board's effective sound CPU clock in Hz.
    #[inline]
    #[must_use]
    pub const fn clock_hz(&self) -> u64 {
        self.cfg.clock_hz
    }

    /// Returns the total number of CVSD speech bits clocked into the HC55516 since reset.
    #[inline]
    #[must_use]
    pub const fn cvsd_bits_clocked(&self) -> u64 {
        self.cvsd_bits_clocked
    }

    /// Returns the latest Port A output from a Williams 2nd-Gen sound board.
    #[inline]
    #[must_use]
    pub const fn gen2_reply_pa(&self) -> u8 {
        self.gen2_reply_pa
    }

    /// Returns the latest CA2 output from a Williams 2nd-Gen sound board.
    #[inline]
    #[must_use]
    pub const fn gen2_reply_ca2(&self) -> bool {
        self.gen2_reply_ca2
    }

    /// Resets the sound CPU, RAM, PIA2, HC55516 CVSD chip, and audio filter state.
    pub fn reset(&mut self) {
        self.ram.fill(0);
        self.pia.reset();
        if self.cfg.pia_pa_input_override {
            self.pia.set_port_a_input_override_mask(0xFF);
        }
        self.pia.set_port_a_input(0xFF);
        self.pia.set_port_b_input(0xFF);
        let _ = self.pia.set_ca1(false);
        let _ = self.pia.set_cb1(false);
        self.cvsd.reset();
        self.cvsd.set_digit(self.pia.ca2_out());
        self.cvsd.clock_pin = self.pia.cb2_out();
        self.dac_level = 0x80;
        self.cycle_credit = 0;
        self.sample_accum = 0;
        self.dac_dc_prev_in = 0;
        self.dac_dc_prev_out = 0;
        self.cvsd_lp = 0;
        self.cvsd_dc_prev_in = 0;
        self.cvsd_dc_prev_out = 0;
        self.cvsd_bits_clocked = 0;
        self.gen2_reply_pa = 0xFF;
        self.gen2_reply_ca2 = self.pia.ca2_out();
        self.samples.clear();

        let mut cpu = std::mem::take(&mut self.cpu);
        {
            let mut bus = ExtSoundBus { board: self };
            cpu.reset(&mut bus);
        }
        self.cpu = cpu;
    }

    /// Delivers a 1st-Gen 6-bit command byte (`data | 0xC0`) into Sound PIA2 Port B + CB1.
    pub fn write_command_gen1(&mut self, data: u8) {
        self.write_command_raw_pb(data | 0xC0);
    }

    /// Delivers a full 8-bit command byte directly into Sound PIA2 Port B + CB1
    /// (used by PlayBall! and Blaster left/right sound boards).
    pub fn write_command_raw_pb(&mut self, val: u8) {
        self.pia.set_port_b_input(val);
        let ev = self.pia.set_cb1(val != 0xFF);
        self.apply_pia_event(ev);
        self.cpu.set_irq(self.pia.irq());
    }

    /// Delivers a 2nd-Gen command byte into Sound PIA2 Port A.
    pub fn write_command_gen2_pa(&mut self, data: u8) {
        self.pia.set_port_a_input(data);
    }

    /// Drives the 2nd-Gen Sound PIA2 CA1 line (from Main PIA1 CB2).
    pub fn write_gen2_ca1(&mut self, state: bool) {
        let ev = self.pia.set_ca1(state);
        self.apply_pia_event(ev);
        self.cpu.set_irq(self.pia.irq());
    }

    /// Drives the 2nd-Gen Sound PIA2 CB1 line (used by Joust 2 S11 OBG handshake).
    pub fn write_gen2_cb1(&mut self, state: bool) {
        let ev = self.pia.set_cb1(state);
        self.apply_pia_event(ev);
        self.cpu.set_irq(self.pia.irq());
    }

    /// Clears the per-frame native-rate sample buffer before starting a new frame.
    pub fn begin_frame(&mut self) {
        self.samples.clear();
    }

    /// Runs the sound CPU for `cycles` E-cycles and captures native-rate audio samples.
    pub fn run_cycles(&mut self, cycles: u32) {
        self.cycle_credit += cycles as i32;
        while self.cycle_credit > 0 {
            self.cpu.set_irq(self.pia.irq());
            let mut cpu = std::mem::take(&mut self.cpu);
            let ran = {
                let mut bus = ExtSoundBus { board: self };
                cpu.step(&mut bus)
            };
            self.cpu = cpu;
            self.cpu.set_irq(self.pia.irq());

            self.sample_accum += ran;
            while self.sample_accum >= DAC_SAMPLE_DIV {
                self.sample_accum -= DAC_SAMPLE_DIV;
                self.push_sample();
            }

            self.cycle_credit -= ran as i32;
        }
    }

    /// Returns the mono samples generated during the current frame at `clock_hz / 20` Hz.
    #[inline]
    #[must_use]
    pub fn audio(&self) -> &[i16] {
        &self.samples
    }

    fn apply_pia_event(&mut self, ev: PiaEvent) {
        match self.cfg.map_kind {
            SoundMapKind::Gen1 => {
                if let Some(dac) = ev.port_a {
                    self.dac_level = dac;
                }
                if self.cfg.has_cvsd {
                    if ev.ca2_strobe {
                        self.cvsd.set_digit(false);
                        self.cvsd.set_digit(true);
                    } else if let Some(digit) = ev.ca2 {
                        self.cvsd.set_digit(digit);
                    }

                    if ev.cb2_strobe {
                        let _ = self.cvsd.set_clock(false);
                        if self.cvsd.set_clock(true).is_some() {
                            self.cvsd_bits_clocked = self.cvsd_bits_clocked.saturating_add(1);
                        }
                    } else if let Some(clk) = ev.cb2
                        && self.cvsd.set_clock(clk).is_some()
                    {
                        self.cvsd_bits_clocked = self.cvsd_bits_clocked.saturating_add(1);
                    }
                }
            }
            SoundMapKind::Gen2 => {
                if let Some(pa) = ev.port_a {
                    self.gen2_reply_pa = pa;
                }
                if let Some(dac) = ev.port_b {
                    self.dac_level = dac;
                }
                if let Some(ca2) = ev.ca2 {
                    self.gen2_reply_ca2 = ca2;
                }
            }
        }
    }

    #[inline]
    fn push_sample(&mut self) {
        // MC1408 8-bit unsigned DAC centered around 0 + single-pole DC blocker. Its full swing
        // reaches the speaker at 0.25 on the first boards and 0.5 on the second generation
        // (`williams.cpp` williams_base, williams2_base).
        let dac_scale = match self.cfg.map_kind {
            SoundMapKind::Gen1 => 64,
            SoundMapKind::Gen2 => 128,
        };
        let dx = (i32::from(self.dac_level) - 128) * dac_scale;
        let dy = dx - self.dac_dc_prev_in + ((self.dac_dc_prev_out * 255) >> 8);
        self.dac_dc_prev_in = dx;
        self.dac_dc_prev_out = dy;

        let mixed = if self.cfg.has_cvsd {
            // Smooth CVSD staircase via single-pole reconstruction LPF + DC blocker.
            let raw_cvsd = i32::from(self.cvsd.output());
            self.cvsd_lp = (raw_cvsd * 104 + self.cvsd_lp * 152) >> 8;
            let cx = self.cvsd_lp;
            let cy = cx - self.cvsd_dc_prev_in + ((self.cvsd_dc_prev_out * 255) >> 8);
            self.cvsd_dc_prev_in = cx;
            self.cvsd_dc_prev_out = cy;
            dy + ((cy * route(0.80, HC55516)) >> 8)
        } else {
            dy
        };

        self.samples.push(mixed.clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16);
    }

    fn bus_read(&mut self, addr: u16) -> u8 {
        let ram_limit = if self.cfg.extended_ram { 0x00FF } else { 0x007F };
        match self.cfg.map_kind {
            SoundMapKind::Gen1 => match addr {
                0x0000..=0x00FF => {
                    if addr <= ram_limit {
                        self.ram[usize::from(addr)]
                    } else {
                        0xFF
                    }
                }
                0x0400..=0x0403 | 0x8400..=0x8403 => {
                    let (v, ev) = self.pia.read(addr & 3, None, None);
                    self.apply_pia_event(ev);
                    v
                }
                0xB000..=0xFFFF => self.rom[usize::from(addr)],
                _ => 0xFF,
            },
            SoundMapKind::Gen2 => match addr {
                0x0000..=0x00FF => self.ram[usize::from(addr)],
                0x2000..=0x3FFF => {
                    let (v, ev) = self.pia.read(addr & 3, None, None);
                    self.apply_pia_event(ev);
                    v
                }
                0xE000..=0xFFFF => self.rom[usize::from(addr)],
                _ => 0xFF,
            },
        }
    }

    fn bus_write(&mut self, addr: u16, val: u8) {
        let ram_limit = if self.cfg.extended_ram { 0x00FF } else { 0x007F };
        match self.cfg.map_kind {
            SoundMapKind::Gen1 => match addr {
                0x0000..=0x00FF => {
                    if addr <= ram_limit {
                        self.ram[usize::from(addr)] = val;
                    }
                }
                0x0400..=0x0403 | 0x8400..=0x8403 => {
                    let ev = self.pia.write(addr & 3, val);
                    self.apply_pia_event(ev);
                }
                _ => {}
            },
            SoundMapKind::Gen2 => match addr {
                0x0000..=0x00FF => {
                    self.ram[usize::from(addr)] = val;
                }
                0x2000..=0x3FFF => {
                    let ev = self.pia.write(addr & 3, val);
                    self.apply_pia_event(ev);
                }
                _ => {}
            },
        }
    }
}

struct ExtSoundBus<'a> {
    board: &'a mut WilliamsExtSoundBoard,
}

impl M6800Bus for ExtSoundBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        self.board.bus_read(addr)
    }

    fn write(&mut self, addr: u16, val: u8) {
        self.board.bus_write(addr, val);
    }
}

impl Stateful for WilliamsExtSoundBoard {
    fn state(&mut self, io: &mut StateIo) {
        self.ram.state(io);
        self.cpu.state(io);
        self.pia.state(io);
        self.cvsd.state(io);
        self.dac_level.state(io);
        self.cycle_credit.state(io);
        self.sample_accum.state(io);
        self.dac_dc_prev_in.state(io);
        self.dac_dc_prev_out.state(io);
        self.cvsd_lp.state(io);
        self.cvsd_dc_prev_in.state(io);
        self.cvsd_dc_prev_out.state(io);
        self.cvsd_bits_clocked.state(io);
        self.gen2_reply_pa.state(io);
        self.gen2_reply_ca2.state(io);
    }
}

/// Williams System 11 (Older) Background Audio Board (`D-11298`, used by Joust 2).
///
/// Hardware: MC68B09E @ 2 MHz + 2 KiB RAM + MC6821 PIA + YM2151 @ 3.579545 MHz
/// + MC1408 DAC + Harris HC-55516 CVSD + 512 KiB banked ROM (`16 x 32 KiB`).
pub struct S11ObgSoundBoard {
    rom: Vec<u8>,
    ram: [u8; 0x800],
    cpu: Cpu6809,
    pia: ExtPia6821,
    ym2151: Ym2151,
    cvsd: Hc55516,
    bank: u8,
    dac_level: u8,
    cycle_credit: i32,
    ym_sample_frac: u64,
    dac_dc_prev_in: i32,
    dac_dc_prev_out: i32,
    cvsd_lp: i32,
    cvsd_dc_prev_in: i32,
    cvsd_dc_prev_out: i32,
    cb2_state: bool,
    samples_stereo: Vec<i16>,
}

impl S11ObgSoundBoard {
    /// Creates a new S11 OBG sound board from the `"bg:cpu"` ROM region.
    #[must_use]
    pub fn new(rom_image: &[u8]) -> Self {
        let mut rom = vec![0xFFu8; 0x80000];
        let len = rom_image.len().min(0x80000);
        rom[..len].copy_from_slice(&rom_image[..len]);

        let mut board = Self {
            rom,
            ram: [0; 0x800],
            cpu: Cpu6809::new(),
            pia: ExtPia6821::new(),
            ym2151: Ym2151::new(),
            cvsd: Hc55516::new(),
            bank: 0,
            dac_level: 0x80,
            cycle_credit: 0,
            ym_sample_frac: 0,
            dac_dc_prev_in: 0,
            dac_dc_prev_out: 0,
            cvsd_lp: 0,
            cvsd_dc_prev_in: 0,
            cvsd_dc_prev_out: 0,
            cb2_state: false,
            samples_stereo: Vec::with_capacity(2048),
        };
        board.reset();
        board
    }

    /// Resets the S11 OBG CPU, RAM, PIA, YM2151, and HC55516.
    pub fn reset(&mut self) {
        self.ram.fill(0);
        self.pia.reset();
        self.ym2151.reset();
        self.cvsd.reset();
        self.bank = 0;
        self.dac_level = 0x80;
        self.cycle_credit = 0;
        self.ym_sample_frac = 0;
        self.dac_dc_prev_in = 0;
        self.dac_dc_prev_out = 0;
        self.cvsd_lp = 0;
        self.cvsd_dc_prev_in = 0;
        self.cvsd_dc_prev_out = 0;
        self.cb2_state = false;
        self.samples_stereo.clear();

        let _ = self.pia.set_ca1(true);
        let mut cpu = std::mem::take(&mut self.cpu);
        {
            let mut bus = S11ObgBus { board: self };
            cpu.reset(&mut bus);
        }
        self.cpu = cpu;
    }

    /// Writes the 8-bit command byte to PIA40 Port B.
    pub fn write_data(&mut self, data: u8) {
        self.pia.set_port_b_input(data);
    }

    /// Drives the strobe input on PIA40 CB1 (from Main PIA1 CA2).
    pub fn write_ctrl(&mut self, state: bool) {
        let ev = self.pia.set_cb1(state);
        self.apply_pia_event(ev);
    }

    /// Returns the latest PIA40 CB2 output line (fed back to Gen2 Sound PIA2 CB1).
    #[inline]
    #[must_use]
    pub const fn cb2_out(&self) -> bool {
        self.cb2_state
    }

    /// Clears per-frame stereo samples before stepping a frame.
    pub fn begin_frame(&mut self) {
        self.samples_stereo.clear();
    }

    /// Runs the 2 MHz MC6809E, YM2151, DAC, and HC55516 for `cycles` E-cycles.
    pub fn run_cycles(&mut self, cycles: u32) {
        self.cycle_credit += cycles as i32;
        while self.cycle_credit > 0 {
            self.cpu.set_firq(self.pia.irq_a());
            self.cpu.set_nmi(self.pia.irq_b());

            let mut cpu = std::mem::take(&mut self.cpu);
            let ran = {
                let mut bus = S11ObgBus { board: self };
                cpu.step(&mut bus)
            };
            self.cpu = cpu;

            // YM2151 native sample rate = 3_579_545 / 64 Hz; advance exact fraction per 2 MHz E-cycle.
            self.ym_sample_frac += u64::from(ran) * S11_OBG_YM2151_CLOCK_HZ;
            let denom = S11_OBG_CPU_CLOCK_HZ * 64;
            while self.ym_sample_frac >= denom {
                self.ym_sample_frac -= denom;
                let (ym_l, ym_r) = self.ym2151.step_sample();
                let ev = self.pia.set_ca1(!self.ym2151.irq());
                self.apply_pia_event(ev);
                self.push_stereo_sample(ym_l, ym_r);
            }

            self.cycle_credit -= ran as i32;
        }
    }

    /// Returns the interleaved stereo samples generated this frame at YM2151 native rate (`~55.93 kHz`).
    #[inline]
    #[must_use]
    pub fn audio_stereo(&self) -> &[i16] {
        &self.samples_stereo
    }

    fn push_stereo_sample(&mut self, ym_l: i16, ym_r: i16) {
        let dx = (i32::from(self.dac_level) - 128) * 96;
        let dy = dx - self.dac_dc_prev_in + ((self.dac_dc_prev_out * 255) >> 8);
        self.dac_dc_prev_in = dx;
        self.dac_dc_prev_out = dy;

        let raw_cvsd = i32::from(self.cvsd.output());
        self.cvsd_lp = (raw_cvsd * 80 + self.cvsd_lp * 176) >> 8;
        let cx = self.cvsd_lp;
        let cy = cx - self.cvsd_dc_prev_in + ((self.cvsd_dc_prev_out * 255) >> 8);
        self.cvsd_dc_prev_in = cx;
        self.cvsd_dc_prev_out = cy;

        let shared = dy + ((cy * 160) >> 8);
        let l =
            (i32::from(ym_l) / 2 + shared).clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16;
        let r =
            (i32::from(ym_r) / 2 + shared).clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16;
        self.samples_stereo.push(l);
        self.samples_stereo.push(r);
    }

    fn apply_pia_event(&mut self, ev: PiaEvent) {
        if let Some(dac) = ev.port_a {
            self.dac_level = dac;
        }
        if let Some(ca2) = ev.ca2
            && !ca2
        {
            self.ym2151.reset();
        }
        if let Some(cb2) = ev.cb2 {
            self.cb2_state = cb2;
        }
    }

    fn bus_read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x1FFF => self.ram[usize::from(addr & 0x07FF)],
            0x2000..=0x3FFF => self.ym2151.read_port((addr & 1) as u8),
            0x4000..=0x5FFF => {
                let (v, ev) = self.pia.read(addr & 3, None, None);
                self.apply_pia_event(ev);
                v
            }
            0x8000..=0xFFFF => {
                let off = usize::from(self.bank & 0x0F) * 0x8000 + usize::from(addr - 0x8000);
                self.rom[off]
            }
            _ => 0xFF,
        }
    }

    fn bus_write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x1FFF => self.ram[usize::from(addr & 0x07FF)] = val,
            0x2000..=0x3FFF => self.ym2151.write_port((addr & 1) as u8, val),
            0x4000..=0x5FFF => {
                let ev = self.pia.write(addr & 3, val);
                self.apply_pia_event(ev);
            }
            0x6000..=0x67FF => {
                let _ = self.cvsd.set_clock(true);
            }
            0x6800..=0x6FFF => {
                let _ = self.cvsd.set_clock(false);
                self.cvsd.set_digit((val & 1) != 0);
            }
            0x7800..=0x7FFF => {
                // Swap bits (1, 0, 3, 2) per s11c_bg.cpp::bgbank_w.
                self.bank = ((val & 0x03) << 2) | ((val >> 2) & 0x03);
            }
            _ => {}
        }
    }
}

struct S11ObgBus<'a> {
    board: &'a mut S11ObgSoundBoard,
}

impl Bus6809 for S11ObgBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        self.board.bus_read(addr)
    }

    fn write(&mut self, addr: u16, val: u8) {
        self.board.bus_write(addr, val);
    }

    fn idle(&mut self, _cycles: u32) {}
}

impl Stateful for S11ObgSoundBoard {
    fn state(&mut self, io: &mut StateIo) {
        self.ram.state(io);
        self.cpu.state(io);
        self.pia.state(io);
        self.ym2151.state(io);
        self.cvsd.state(io);
        self.bank.state(io);
        self.dac_level.state(io);
        self.cycle_credit.state(io);
        self.ym_sample_frac.state(io);
        self.dac_dc_prev_in.state(io);
        self.dac_dc_prev_out.state(io);
        self.cvsd_lp.state(io);
        self.cvsd_dc_prev_in.state(io);
        self.cvsd_dc_prev_out.state(io);
        self.cb2_state.state(io);
    }
}

#[cfg(test)]
mod tests {
    use super::{SoundBoardConfig, SoundMapKind, WilliamsExtSoundBoard};

    fn first_step(map_kind: SoundMapKind) -> i16 {
        let cfg = SoundBoardConfig {
            clock_hz: 894_886,
            extended_ram: false,
            has_cvsd: true,
            map_kind,
            pia_pa_input_override: false,
        };
        let mut board = WilliamsExtSoundBoard::new(&[0; 0x10000], cfg);
        board.dac_level = 0xFF;
        board.push_sample();
        board.samples[0]
    }

    #[test]
    fn dac_full_swing_reaches_the_speaker_at_a_quarter_then_a_half() {
        // From the 0x80 rest level to 0xFF: half of the swing, at route 0.25 and 0.5.
        assert_eq!(first_step(SoundMapKind::Gen1), 127 * 64);
        assert_eq!(first_step(SoundMapKind::Gen2), 127 * 128);
    }
}
