//! Shared Irem M52 / M62 arcade sound board emulation.
//!
//! Hardware modeled from MAME `mame0289` (`irem.cpp` / `irem.h`, BSD-3-Clause):
//! - Motorola MC6803 CPU at `3.579545 MHz` (`E = 894,886.25 Hz`) with 128-byte internal RAM
//!   and on-chip I/O ports 1 and 2;
//! - Two General Instrument AY-3-8910 PSGs (`45M` and `45L`) at `3.579545 / 4 MHz`, driven
//!   through MC6803 Ports 1 and 2;
//! - One (`M52Small`) or two (`M52Large`, `M62`) OKI MSM5205 ADPCM speech chips at `384 kHz`,
//!   with chip 1's `VCK` strobe driving MC6803 `NMI` and (when present) clocking chip 2 in
//!   slave mode;
//! - Four discrete percussion triggers on AY `45L` Port A (`BD`, `SD`, `OH`, `CH`);
//! - Host sound command latch (`cmd_w`) asserting MC6803 `IRQ` when bit 7 is low, acknowledged
//!   by the sound CPU when bit 7 is high.

use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_m6800::{Bus as M6800Bus, Cpu as M6800Cpu, Variant as M6800Variant};
use forge_msm5205::{BitWidth, Msm5205};
use forge_state::{StateIo, Stateful, state_enum};
use forge_ym2149::Ym2149;

/// Master crystal frequency of the Irem M52/M62 sound board in Hz.
pub const SOUND_XTAL_HZ: u64 = 3_579_545;

/// MC6803 E-clock and AY-3-8910 input clock (`XTAL / 4`) numerator/denominator.
const E_CLOCK_DIV: u64 = 4;

/// OKI MSM5205 master clock frequency in Hz.
const MSM5205_CLOCK_HZ: u64 = 384_000;

/// Hardware variant of the Irem M52 / M62 sound board.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IremAudioVariant {
    /// M62 sound board (`kungfum`, `ldrun`, `kidniki`, `spelunkr`, `battroad`, `lotlot`, etc.):
    /// 64 KiB ROM map (`0x4000..=0xFFFF`), 2x AY-3-8910, 2x MSM5205.
    M62,
    /// M52 small/Sound-C board (`mpatrol`, `troangel`, `travrusa`, `wilytowr`, `atomboy`):
    /// 32 KiB mirrored ROM map (`0x2000..=0x7FFF`), 2x AY-3-8910, 1x MSM5205.
    M52Small,
    /// M52 large board (`10yard` and clones):
    /// 64 KiB ROM map (`0x4000..=0xFFFF`), 2x AY-3-8910, 2x MSM5205.
    M52Large,
}

state_enum!(IremAudioVariant { M62, M52Small, M52Large });

impl IremAudioVariant {
    /// Returns whether the board populates the second slave MSM5205 chip.
    #[inline]
    #[must_use]
    pub const fn has_adpcm2(self) -> bool {
        matches!(self, Self::M62 | Self::M52Large)
    }
}

/// Lightweight deterministic percussion synthesizer for AY `45L` Port A (`BD`, `SD`, `OH`, `CH`).
///
/// Decays cleanly to exact zero so the idle audio floor has zero residual noise.
#[derive(Clone, Debug)]
struct AnalogDrums {
    prev_port: u8,
    bd_env: f32,
    bd_phase: f32,
    sd_env: f32,
    sd_phase: f32,
    oh_env: f32,
    ch_env: f32,
    lfsr: u32,
}

impl Default for AnalogDrums {
    fn default() -> Self {
        Self::new()
    }
}

impl AnalogDrums {
    fn new() -> Self {
        Self {
            prev_port: 0,
            bd_env: 0.0,
            bd_phase: 0.0,
            sd_env: 0.0,
            sd_phase: 0.0,
            oh_env: 0.0,
            ch_env: 0.0,
            lfsr: 0xACE1,
        }
    }

    fn reset(&mut self) {
        *self = Self::new();
    }

    fn write_port(&mut self, data: u8) {
        let rising = data & !self.prev_port;
        self.prev_port = data;
        if rising & 0x01 != 0 {
            self.bd_env = 1.0;
            self.bd_phase = 0.0;
        }
        if rising & 0x02 != 0 {
            self.sd_env = 1.0;
            self.sd_phase = 0.0;
        }
        if rising & 0x04 != 0 {
            self.oh_env = 1.0;
        }
        if rising & 0x08 != 0 {
            self.ch_env = 1.0;
            self.oh_env *= 0.2;
        }
    }

    fn step_sample(&mut self) -> f32 {
        if self.bd_env == 0.0 && self.sd_env == 0.0 && self.oh_env == 0.0 && self.ch_env == 0.0 {
            return 0.0;
        }

        // Advance 16-bit maximal-length LFSR for snare / hi-hat noise.
        let bit = (self.lfsr ^ (self.lfsr >> 2) ^ (self.lfsr >> 3) ^ (self.lfsr >> 5)) & 1;
        self.lfsr = (self.lfsr >> 1) | (bit << 15);
        let noise = if (self.lfsr & 1) != 0 { 1.0_f32 } else { -1.0_f32 };

        let mut out = 0.0_f32;

        if self.bd_env > 0.0 {
            // Swept low-frequency kick (~110 Hz down to ~48 Hz).
            let freq = 48.0 + 62.0 * self.bd_env;
            self.bd_phase = (self.bd_phase + freq / (DEFAULT_SAMPLE_RATE as f32)) % 1.0;
            let s = (self.bd_phase * std::f32::consts::TAU).sin();
            out += s * self.bd_env * 0.45;
            self.bd_env *= 0.9992;
            if self.bd_env < 1.0e-4 {
                self.bd_env = 0.0;
            }
        }

        if self.sd_env > 0.0 {
            self.sd_phase = (self.sd_phase + 185.0 / (DEFAULT_SAMPLE_RATE as f32)) % 1.0;
            let tone = (self.sd_phase * std::f32::consts::TAU).sin();
            out += (tone * 0.4 + noise * 0.6) * self.sd_env * 0.30;
            self.sd_env *= 0.9986;
            if self.sd_env < 1.0e-4 {
                self.sd_env = 0.0;
            }
        }

        if self.oh_env > 0.0 {
            out += noise * self.oh_env * 0.16;
            self.oh_env *= 0.9990;
            if self.oh_env < 1.0e-4 {
                self.oh_env = 0.0;
            }
        }

        if self.ch_env > 0.0 {
            out += noise * self.ch_env * 0.18;
            self.ch_env *= 0.9950;
            if self.ch_env < 1.0e-4 {
                self.ch_env = 0.0;
            }
        }

        out
    }
}

impl Stateful for AnalogDrums {
    fn state(&mut self, io: &mut StateIo) {
        self.prev_port.state(io);
        self.bd_env.state(io);
        self.bd_phase.state(io);
        self.sd_env.state(io);
        self.sd_phase.state(io);
        self.oh_env.state(io);
        self.ch_env.state(io);
        self.lfsr.state(io);
    }
}

/// Complete Irem M52 / M62 sound board subsystem.
#[derive(Clone, Debug)]
pub struct IremAudio {
    variant: IremAudioVariant,
    cpu: M6800Cpu,
    rom: Vec<u8>,
    ay_45m: Ym2149,
    ay_45l: Ym2149,
    ay_45m_addr: u8,
    ay_45l_addr: u8,
    adpcm1: Msm5205,
    adpcm2: Msm5205,
    port1: u8,
    port2: u8,
    soundlatch: u8,
    irq_clear_pending: bool,
    drums: AnalogDrums,
    // Cycle / sample fractional accumulators (all serialized for deterministic reload).
    e_cycle_carry: u64,
    msm_clock_acc: u64,
    adpcm1_vck_div: u32,
    adpcm1_vck_acc: u64,
    sample_acc: u64,
    frame_sample_frac: u64,
    dc_prev_in: f32,
    dc_prev_out: f32,
    lp1: f32,
    sample_buf: Vec<i16>,
    mixer: AudioMixer,
}

/// Temporary MC6803 bus borrow used while stepping the sound CPU.
struct SoundBus<'a> {
    variant: IremAudioVariant,
    rom: &'a [u8],
    ay_45m: &'a mut Ym2149,
    ay_45l: &'a mut Ym2149,
    ay_45m_addr: &'a mut u8,
    ay_45l_addr: &'a mut u8,
    adpcm1: &'a mut Msm5205,
    adpcm2: &'a mut Msm5205,
    adpcm1_vck_div: &'a mut u32,
    port1: &'a mut u8,
    port2: &'a mut u8,
    soundlatch: u8,
    irq_clear_pending: &'a mut bool,
    drums: &'a mut AnalogDrums,
}

impl SoundBus<'_> {
    fn apply_45m_port_b(&mut self, data: u8) {
        let mode1 = (data >> 2) & 0x07;
        apply_msm_playmode(self.adpcm1, mode1);
        *self.adpcm1_vck_div = match mode1 & 0x03 {
            0 => 96,
            1 => 48,
            2 => 64,
            _ => 0,
        };
        if self.variant.has_adpcm2() {
            // Second MSM5205 is always slaved to chip 1's VCK (S1=1, S2=1).
            let mode2 = ((data >> 2) & 0x04) | 0x03;
            apply_msm_playmode(self.adpcm2, mode2);
        }
        self.adpcm1.set_reset((data & 0x01) != 0);
        if self.variant.has_adpcm2() {
            self.adpcm2.set_reset((data & 0x02) != 0);
        }
    }

    fn ay_45m_data_w(&mut self, val: u8) {
        let reg = *self.ay_45m_addr & 0x0F;
        let prev_mixer = self.ay_45m.read(7);
        self.ay_45m.write(reg, val);
        if reg == 15 {
            self.apply_45m_port_b(val);
        } else if reg == 7 && (prev_mixer & 0x80) == 0 && (val & 0x80) != 0 {
            let out = self.ay_45m.port_b_out();
            self.apply_45m_port_b(out);
        }
    }

    fn ay_45l_data_w(&mut self, val: u8) {
        let reg = *self.ay_45l_addr & 0x0F;
        self.ay_45l.write(reg, val);
        if reg == 14 {
            self.drums.write_port(val);
        }
    }

    fn m52_adpcm_w(&mut self, offset: u16, data: u8) {
        if (offset & 0x01) != 0 {
            self.adpcm1.write_data(data);
        }
        if (offset & 0x02) != 0 && self.variant.has_adpcm2() {
            self.adpcm2.write_data(data);
        }
    }

    fn m62_adpcm_w(&mut self, offset: u16, data: u8) {
        if (offset & 0x01) != 0 {
            if self.variant.has_adpcm2() {
                self.adpcm2.write_data(data);
            }
        } else {
            self.adpcm1.write_data(data);
        }
    }

    fn sound_irq_ack_w(&mut self) {
        if (self.soundlatch & 0x80) != 0 {
            *self.irq_clear_pending = true;
        }
    }
}

fn apply_msm_playmode(chip: &mut Msm5205, mode: u8) {
    chip.set_bit_width(if (mode & 0x04) != 0 { BitWidth::Bit4 } else { BitWidth::Bit3 });
    chip.set_prescaler_code(mode & 0x03);
}

impl M6800Bus for SoundBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match self.variant {
            IremAudioVariant::M52Small => {
                let masked = usize::from(addr & 0x7FFF);
                if masked >= 0x2000 && masked < self.rom.len() { self.rom[masked] } else { 0xFF }
            }
            IremAudioVariant::M52Large | IremAudioVariant::M62 => {
                let idx = usize::from(addr);
                if idx >= 0x4000 && idx < self.rom.len() { self.rom[idx] } else { 0xFF }
            }
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match self.variant {
            IremAudioVariant::M52Small => {
                let masked = addr & 0x7FFF;
                match masked {
                    0x0000..=0x0FFF => self.m52_adpcm_w(masked, val),
                    0x1000..=0x1FFF => self.sound_irq_ack_w(),
                    _ => {}
                }
            }
            IremAudioVariant::M52Large => match addr {
                0x0000..=0x1FFF => self.m52_adpcm_w(addr, val),
                0x2000..=0x3FFF => self.sound_irq_ack_w(),
                _ => {}
            },
            IremAudioVariant::M62 => {
                // map(0x0800, 0x0800).mirror(0xf7fc) -> irq ack
                // map(0x0801, 0x0802).mirror(0xf7fc) -> adpcm1 (offset 0) / adpcm2 (offset 1)
                if (addr & 0x0800) != 0 {
                    match addr & 0x0003 {
                        0 => self.sound_irq_ack_w(),
                        1 => self.m62_adpcm_w(0, val),
                        2 => self.m62_adpcm_w(1, val),
                        _ => {}
                    }
                }
            }
        }
    }

    fn read_port(&mut self, port: u8) -> u8 {
        match port {
            1 => {
                if (*self.port2 & 0x08) != 0 {
                    // On M52/M62 PCBs, the 74LS374 sound latch drives AY_45M Port A directly;
                    // games such as Kid Niki write 0xFF to R7 while muted yet still read R14.
                    if *self.ay_45m_addr == 14 {
                        self.soundlatch
                    } else {
                        self.ay_45m.set_port_a(self.soundlatch);
                        self.ay_45m.read(*self.ay_45m_addr)
                    }
                } else if (*self.port2 & 0x10) != 0 {
                    self.ay_45l.read(*self.ay_45l_addr)
                } else {
                    0xFF
                }
            }
            2 => 0x00,
            _ => 0xFF,
        }
    }

    fn write_port(&mut self, port: u8, val: u8) {
        match port {
            1 => {
                *self.port1 = val;
            }
            2 => {
                // Falling edge on Port 2 bit 0 latches address or data into selected AY chip(s).
                if (*self.port2 & 0x01) != 0 && (val & 0x01) == 0 {
                    if (*self.port2 & 0x04) != 0 {
                        if (*self.port2 & 0x08) != 0 {
                            *self.ay_45m_addr = *self.port1 & 0x0F;
                        }
                        if (*self.port2 & 0x10) != 0 {
                            *self.ay_45l_addr = *self.port1 & 0x0F;
                        }
                    } else {
                        let data = *self.port1;
                        if (*self.port2 & 0x08) != 0 {
                            self.ay_45m_data_w(data);
                        }
                        if (*self.port2 & 0x10) != 0 {
                            self.ay_45l_data_w(data);
                        }
                    }
                }
                *self.port2 = val;
            }
            _ => {}
        }
    }
}

impl IremAudio {
    /// Creates a new Irem M52/M62 sound board for `variant` with the given sound ROM image.
    #[must_use]
    pub fn new(variant: IremAudioVariant, rom: Vec<u8>) -> Self {
        let mut audio = Self {
            variant,
            cpu: M6800Cpu::new(M6800Variant::M6803),
            rom,
            ay_45m: Ym2149::ay38910(),
            ay_45l: Ym2149::ay38910(),
            ay_45m_addr: 0,
            ay_45l_addr: 0,
            adpcm1: Msm5205::new(),
            adpcm2: Msm5205::new(),
            port1: 0,
            port2: 0,
            soundlatch: 0,
            irq_clear_pending: false,
            drums: AnalogDrums::new(),
            e_cycle_carry: 0,
            msm_clock_acc: 0,
            adpcm1_vck_div: 96,
            adpcm1_vck_acc: 0,
            sample_acc: 0,
            frame_sample_frac: 0,
            dc_prev_in: 0.0,
            dc_prev_out: 0.0,
            lp1: 0.0,
            sample_buf: Vec::with_capacity(1024),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        };
        audio.reset();
        audio
    }

    /// Resets the MC6803, AY-3-8910s, MSM5205s, latch, and audio filter state.
    pub fn reset(&mut self) {
        self.ay_45m = Ym2149::ay38910();
        self.ay_45l = Ym2149::ay38910();
        self.ay_45m_addr = 0;
        self.ay_45l_addr = 0;
        self.adpcm1 = Msm5205::new();
        self.adpcm1.set_bit_width(BitWidth::Bit4);
        self.adpcm1.set_prescaler_code(0); // S96_4B (4 kHz)
        self.adpcm1.set_reset(true);
        self.adpcm2 = Msm5205::new();
        self.adpcm2.set_bit_width(BitWidth::Bit4);
        self.adpcm2.set_prescaler_code(3); // SEX_4B (slave)
        self.adpcm2.set_reset(true);
        self.port1 = 0;
        self.port2 = 0;
        self.soundlatch = 0;
        self.irq_clear_pending = false;
        self.drums.reset();
        self.e_cycle_carry = 0;
        self.msm_clock_acc = 0;
        self.adpcm1_vck_div = 96;
        self.adpcm1_vck_acc = 0;
        self.sample_acc = 0;
        self.frame_sample_frac = 0;
        self.dc_prev_in = 0.0;
        self.dc_prev_out = 0.0;
        self.lp1 = 0.0;
        self.sample_buf.clear();
        self.mixer.reset();

        let mut bus = SoundBus {
            variant: self.variant,
            rom: &self.rom,
            ay_45m: &mut self.ay_45m,
            ay_45l: &mut self.ay_45l,
            ay_45m_addr: &mut self.ay_45m_addr,
            ay_45l_addr: &mut self.ay_45l_addr,
            adpcm1: &mut self.adpcm1,
            adpcm2: &mut self.adpcm2,
            adpcm1_vck_div: &mut self.adpcm1_vck_div,
            port1: &mut self.port1,
            port2: &mut self.port2,
            soundlatch: self.soundlatch,
            irq_clear_pending: &mut self.irq_clear_pending,
            drums: &mut self.drums,
        };
        self.cpu.reset(&mut bus);
        // Match MAME irem_audio_device::device_reset: assert IRQ line 0 at reset.
        self.cpu.set_irq(true);
    }

    /// Writes a sound command byte from the main CPU (`cmd_w`).
    ///
    /// Bit 7 low asserts the MC6803 external `IRQ` line; bit 7 high allows the
    /// sound CPU's IRQ acknowledge write to release `IRQ`.
    pub fn write_cmd(&mut self, data: u8) {
        self.soundlatch = data;
        if (data & 0x80) == 0 {
            self.cpu.set_irq(true);
        }
    }

    /// Clears the per-frame PCM sample buffer at the start of a video frame.
    pub fn begin_frame(&mut self) {
        self.sample_buf.clear();
    }

    /// Advances the sound board by the time corresponding to `main_cycles` of a host CPU
    /// running at `main_clock_hz` Hz.
    pub fn step_for_main_cycles(
        &mut self,
        main_cycles: u64,
        main_clock_hz: u64,
        render_audio: bool,
    ) {
        if main_cycles == 0 || main_clock_hz == 0 {
            return;
        }
        let denom = main_clock_hz * E_CLOCK_DIV;
        self.e_cycle_carry += main_cycles * SOUND_XTAL_HZ;
        let e_cycles = (self.e_cycle_carry / denom) as u32;
        self.e_cycle_carry %= denom;
        self.step_e_cycles(e_cycles, render_audio);
    }

    /// Advances the MC6803, AY-3-8910s, MSM5205s, and sample generator by `e_cycles` E-clocks.
    pub fn step_e_cycles(&mut self, e_cycles: u32, render_audio: bool) {
        if e_cycles == 0 {
            return;
        }
        let mut remaining = e_cycles;
        let sample_step_num = u64::from(DEFAULT_SAMPLE_RATE) * E_CLOCK_DIV;

        while remaining > 0 {
            // Run in ~20 E-cycle chunks (roughly one 44.1 kHz output sample) so MSM5205 VCK NMIs
            // and AY register changes are resolved with sub-sample precision.
            let chunk = remaining.min(20);
            remaining -= chunk;

            // 1. Advance MC6803 by `chunk` E-clock cycles.
            let target = self.cpu.cycles + u64::from(chunk);
            while self.cpu.cycles < target {
                self.irq_clear_pending = false;
                let mut bus = SoundBus {
                    variant: self.variant,
                    rom: &self.rom,
                    ay_45m: &mut self.ay_45m,
                    ay_45l: &mut self.ay_45l,
                    ay_45m_addr: &mut self.ay_45m_addr,
                    ay_45l_addr: &mut self.ay_45l_addr,
                    adpcm1: &mut self.adpcm1,
                    adpcm2: &mut self.adpcm2,
                    adpcm1_vck_div: &mut self.adpcm1_vck_div,
                    port1: &mut self.port1,
                    port2: &mut self.port2,
                    soundlatch: self.soundlatch,
                    irq_clear_pending: &mut self.irq_clear_pending,
                    drums: &mut self.drums,
                };
                self.cpu.step(&mut bus);
                if self.irq_clear_pending {
                    self.cpu.set_irq(false);
                }
            }

            // 2. Advance MSM5205 master clock (384 kHz) and deliver VCK NMI + slave clock.
            // Note: On real OKI MSM5205 silicon, VCK continues oscillating while RESET is high
            // (RESET only holds the ADPCM decoder/DAC at zero). Irem sound ROMs rely on VCK NMI
            // as their master timing heartbeat even while ADPCM output is muted.
            self.msm_clock_acc += u64::from(chunk) * MSM5205_CLOCK_HZ * E_CLOCK_DIV;
            let msm_clocks = (self.msm_clock_acc / SOUND_XTAL_HZ) as u32;
            self.msm_clock_acc %= SOUND_XTAL_HZ;
            if msm_clocks > 0 && self.adpcm1_vck_div > 0 {
                self.adpcm1_vck_acc += u64::from(msm_clocks);
                let div = u64::from(self.adpcm1_vck_div);
                let edges = (self.adpcm1_vck_acc / div) as u32;
                self.adpcm1_vck_acc %= div;
                for _ in 0..edges {
                    let _ = self.adpcm1.step_vck();
                    self.cpu.set_nmi(true);
                    self.cpu.set_nmi(false);
                    if self.variant.has_adpcm2() {
                        let _ = self.adpcm2.step_vck();
                    }
                }
            }

            // 3. Advance both AY-3-8910 chips (clocked at XTAL/4 == E-clock).
            self.ay_45m.clock_many(chunk);
            self.ay_45l.clock_many(chunk);

            // 4. Emit output samples at 44.1 kHz.
            self.sample_acc += u64::from(chunk) * sample_step_num;
            while self.sample_acc >= SOUND_XTAL_HZ {
                self.sample_acc -= SOUND_XTAL_HZ;
                let sample = self.mix_sample(render_audio);
                if render_audio {
                    self.sample_buf.push(sample);
                }
            }
        }
    }

    fn mix_sample(&mut self, render_audio: bool) -> i16 {
        let drum = self.drums.step_sample();
        if !render_audio {
            return 0;
        }
        // AY-3-8910 output is unipolar 0.0..=3.0 per chip; mix both chips, MSM5205(s), and drums.
        let ay_sum = (self.ay_45m.output() + self.ay_45l.output()) * 0.20;
        let adpcm1 = if self.adpcm1.is_reset() {
            0.0_f32
        } else {
            f32::from(self.adpcm1.output()) / 32768.0 * 0.42
        };
        let adpcm2 = if !self.variant.has_adpcm2() || self.adpcm2.is_reset() {
            0.0_f32
        } else {
            f32::from(self.adpcm2.output()) / 32768.0 * 0.42
        };

        // On M62 PCBs, the analog output stage applies an RC low-pass filter to the
        // AY-3-8910 and discrete drum buses while MSM5205 speech keeps its 1-2 kHz formant band.
        let ay_drum = ay_sum + drum * 0.35;
        let filtered_ay_drum = if self.variant == IremAudioVariant::M62 {
            const LP_ALPHA: f32 = 0.20;
            self.lp1 += LP_ALPHA * (ay_drum - self.lp1);
            if self.lp1.abs() < 1.0e-6 && ay_drum == 0.0 {
                self.lp1 = 0.0;
            }
            self.lp1
        } else {
            ay_drum
        };

        let raw = filtered_ay_drum + adpcm1 + adpcm2;

        // First-order DC-blocking high-pass filter (~27 Hz cutoff at 44.1 kHz) removes
        // unipolar AY-3-8910 bias and any residual ADPCM predictor offset cleanly to zero.
        let mut hp = raw - self.dc_prev_in + 0.996 * self.dc_prev_out;
        if hp.abs() < 1.0e-5 && raw == 0.0 && self.dc_prev_in == 0.0 {
            hp = 0.0;
        }
        self.dc_prev_in = raw;
        self.dc_prev_out = hp;

        (hp * 23_000.0).clamp(-32768.0, 32767.0) as i16
    }

    /// Finalizes the current frame's stereo PCM buffer matching `refresh_hz` via [`AudioMixer`].
    pub fn finish_frame(&mut self, refresh_hz: f64, render_audio: bool) -> &[i16] {
        let hz_milli = (refresh_hz * 1000.0).round() as u64;
        self.frame_sample_frac += u64::from(DEFAULT_SAMPLE_RATE) * 1000;
        let out_frames = ((self.frame_sample_frac / hz_milli) as usize).max(1);
        self.frame_sample_frac %= hz_milli;

        self.mixer.begin_frame(out_frames);
        if render_audio && !self.sample_buf.is_empty() {
            self.mixer.mix_resampled_mono(&self.sample_buf, 256);
        }
        self.mixer.finish_frame(render_audio)
    }

    /// Returns the last finalized interleaved stereo `i16` PCM buffer.
    #[inline]
    #[must_use]
    pub fn samples(&self) -> &[i16] {
        self.mixer.samples()
    }
}

impl Stateful for IremAudio {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"IRMA", 2, |io, ver| {
            self.variant.state(io);
            self.cpu.state(io);
            self.ay_45m.state(io);
            self.ay_45l.state(io);
            self.ay_45m_addr.state(io);
            self.ay_45l_addr.state(io);
            self.adpcm1.state(io);
            self.adpcm2.state(io);
            self.port1.state(io);
            self.port2.state(io);
            self.soundlatch.state(io);
            self.irq_clear_pending.state(io);
            self.drums.state(io);
            self.e_cycle_carry.state(io);
            self.msm_clock_acc.state(io);
            self.adpcm1_vck_div.state(io);
            self.adpcm1_vck_acc.state(io);
            self.sample_acc.state(io);
            self.frame_sample_frac.state(io);
            self.dc_prev_in.state(io);
            self.dc_prev_out.state(io);
            if ver >= 2 {
                self.lp1.state(io);
            } else if io.loading() {
                self.lp1 = 0.0;
            }
            self.mixer.state(io);
        });
    }
}
