//! Shared Data East sound subsystems and chip-clock audio resampling helpers.
//!
//! Includes [`DecoHucSoundBoard`] (the standard Data East HuC6280 + YM2151 + optional YM2203 +
//! 1 or 2 OKI6295 sound PCB used across `cninja`, `rohga`, `cbuster`, `darkseal`, `dassault`,
//! `boogwing`, `dietgo`, `funkyjet`, `vaportra`, `supbtime`, `madmotor`, and `dec0`).

use std::collections::VecDeque;

use cab_sched::AudioMixer;
use cab_sched::levels::{DOUBLE, MSM6295, YM2151, YM2203_FM, YM2203_SSG, half, route};
use forge_huc6280::{Bus as HucBus, Huc6280, Psg, irq as huc_irq};
use forge_oki6295::Oki6295;
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;
use forge_ym2203::Ym2203;

/// A sound board's speakers and MAME's routes of its chips. The HuC6280's own sound is not wired on any.
#[derive(Clone, Copy, Debug, Default)]
pub struct DecoMix {
    /// One speaker takes both sides of the YM2151.
    pub mono: bool,
    /// The YM2203, all of its outputs alike.
    pub ym2203: f64,
    /// Each side of the YM2151.
    pub ym2151: f64,
    /// The first MSM6295, and the second.
    pub oki: [f64; 2],
}

impl DecoMix {
    /// Mixes the two sides of a YM2151.
    pub fn ym2151(&self, mixer: &mut AudioMixer, stereo: &[i16]) {
        let gain = route(self.ym2151, YM2151);
        if self.mono {
            mixer.mix_resampled_sum(stereo, gain);
        } else {
            mixer.mix_resampled_stereo(stereo, gain);
        }
    }
}

/// Steps of a frame in which a sound board's CPU and chips take turns.
pub const SLICES: u32 = 32;

/// Commands to a sound board that runs after the main CPU's whole frame. A game sends several in a frame, and
/// on the board the sound CPU reads each before the next comes: here they wait in line.
/// None is left at the frame's end, so a savestate has none.
#[derive(Clone, Debug, Default)]
pub struct Commands(VecDeque<u8>);

impl Commands {
    /// The main CPU writes the latch.
    pub fn send(&mut self, data: u8, latch: &mut u8, pending: &mut bool) {
        if *pending {
            self.0.push_back(data);
        } else {
            (*latch, *pending) = (data, true);
        }
    }

    /// Puts the next command into the latch once the one before was read.
    pub fn deliver(&mut self, latch: &mut u8, pending: &mut bool) {
        if !*pending && let Some(data) = self.0.pop_front() {
            (*latch, *pending) = (data, true);
        }
    }

    /// The frame is over: what is still in line goes, but for the last.
    pub fn finish(&mut self, latch: &mut u8, pending: &mut bool) {
        if let Some(data) = self.0.pop_back() {
            (*latch, *pending) = (data, true);
            self.0.clear();
        }
    }
}

/// Configuration for a Data East HuC6280 sound board.
#[derive(Clone, Debug)]
pub struct DecoHucSoundConfig {
    /// HuC6280 master clock in Hz (typically `3_579_545` or `12_000_000 / 2`, run at 21.477 MHz ratio).
    pub huc_clock_hz: u32,
    /// YM2151 clock in Hz (typically `3_579_545` or `3_580_000` or `4_000_000`).
    pub ym2151_clock_hz: u32,
    /// Optional YM2203 clock in Hz (`0` if absent).
    pub ym2203_clock_hz: u32,
    /// OKI6295 #1 clock in Hz (`0` if absent, typically `1_000_000`..`1_512_000`).
    pub oki1_clock_hz: u32,
    /// OKI6295 #1 pin 7 (`true` = clock / 132, `false` = clock / 165).
    pub oki1_pin7: bool,
    /// OKI6295 #2 clock in Hz (`0` if absent).
    pub oki2_clock_hz: u32,
    /// OKI6295 #2 pin 7.
    pub oki2_pin7: bool,
    /// HuC6280 IRQ line for YM2151 (`huc_irq::IRQ1` or `huc_irq::IRQ2`, `0` = none).
    pub ym2151_irq_mask: u8,
    /// HuC6280 IRQ line for YM2203 (`0` = none).
    pub ym2203_irq_mask: u8,
    /// HuC6280 IRQ line for soundlatch (`huc_irq::IRQ2` or `huc_irq::IRQ1` or `0` = NMI).
    pub soundlatch_irq_mask: u8,
    /// Whether soundlatch triggers NMI instead of maskable IRQ.
    pub soundlatch_triggers_nmi: bool,
    /// Whether HuC6280 internal PSG is wired to the audio mixer (e.g. `rohga` / `wizdfire` / `boogwing`).
    pub enable_psg: bool,
    /// Physical address base for YM2203 (normally `0x10_0000`, `0` = disabled).
    pub ym2203_base: u32,
    /// Physical address base for YM2151 (normally `0x11_0000`).
    pub ym2151_base: u32,
    /// Physical address base for OKI #1 (normally `0x12_0000`).
    pub oki1_base: u32,
    /// Physical address base for OKI #2 (normally `0x13_0000`, `0` = disabled).
    pub oki2_base: u32,
    /// Physical address base for soundlatch read (normally `0x14_0000`).
    pub latch_base: u32,
    /// Physical address base for RAM (normally `0x1F_0000`).
    pub ram_base: u32,
    /// Whether YM2151 CT2 switches OKI #1 ROM bank (in 256 KiB banks).
    pub ct2_switches_oki1_bank: bool,
    /// Whether YM2151 CT1 switches OKI #2 ROM bank.
    pub ct1_switches_oki2_bank: bool,
    /// The board's speakers and levels.
    pub mix: DecoMix,
}

impl Default for DecoHucSoundConfig {
    fn default() -> Self {
        Self {
            huc_clock_hz: 3_579_545,
            ym2151_clock_hz: 3_579_545,
            ym2203_clock_hz: 0,
            oki1_clock_hz: 1_009_090,
            oki1_pin7: true,
            oki2_clock_hz: 0,
            oki2_pin7: true,
            ym2151_irq_mask: huc_irq::IRQ1,
            ym2203_irq_mask: 0,
            soundlatch_irq_mask: huc_irq::IRQ2,
            soundlatch_triggers_nmi: false,
            enable_psg: false,
            ym2203_base: 0,
            ym2151_base: 0x11_0000,
            oki1_base: 0x12_0000,
            oki2_base: 0,
            latch_base: 0x14_0000,
            ram_base: 0x1F_0000,
            ct2_switches_oki1_bank: false,
            ct1_switches_oki2_bank: false,
            mix: DecoMix::default(),
        }
    }
}

/// Complete Data East HuC6280 sound PCB (`Huc6280` + `Ym2151` + optional `Ym2203` + up to 2 `Oki6295` + `Psg`).
#[derive(Clone, Debug)]
pub struct DecoHucSoundBoard {
    /// Board wiring configuration.
    pub cfg: DecoHucSoundConfig,
    /// HuC6280 sound CPU.
    pub cpu: Huc6280,
    /// HuC6280 internal 6-channel wavetable PSG.
    pub psg: Psg,
    /// Sound CPU program ROM.
    pub rom: Vec<u8>,
    /// Sound CPU work RAM (`8 KiB`).
    pub ram: Vec<u8>,
    /// YM2151 OPM synthesizer.
    pub ym2151: Ym2151,
    /// Optional YM2203 OPN synthesizer.
    pub ym2203: Ym2203,
    /// OKI MSM6295 #1 ADPCM synthesizer.
    pub oki1: Oki6295,
    /// OKI MSM6295 #2 ADPCM synthesizer.
    pub oki2: Oki6295,
    /// OKI #1 sample ROM.
    pub oki1_rom: Vec<u8>,
    /// OKI #2 sample ROM.
    pub oki2_rom: Vec<u8>,
    /// Current 256 KiB bank offset for OKI #1.
    pub oki1_bank: usize,
    /// Current 256 KiB bank offset for OKI #2.
    pub oki2_bank: usize,
    /// When `true`, YM2151 CT1 selects OKI #1 bank and CT2 selects OKI #2 bank (`rohga`).
    ct1_ct2_oki_banking: bool,
    /// Host-to-sound 8-bit command latch.
    pub soundlatch: u8,
    /// Whether an unread command is latched.
    pub soundlatch_pending: bool,
    /// Commands sent while one was unread.
    waiting: Commands,
    /// Sound-to-host optional response byte.
    pub reply_latch: u8,
    /// Fractional sample accumulator for YM2151 (Q16).
    ym2151_frac: u64,
    /// Fractional sample accumulator for YM2203 (Q16).
    ym2203_frac: u64,
    /// Fractional sample accumulator for OKI #1 (Q16).
    oki1_frac: u64,
    /// Fractional sample accumulator for OKI #2 (Q16).
    oki2_frac: u64,
    /// Reusable stereo scratch buffers.
    ym2151_buf: Vec<i16>,
    ym2203_buf: Vec<i16>,
    oki1_buf: Vec<i16>,
    oki2_buf: Vec<i16>,
    psg_buf: Vec<i16>,
}

impl DecoHucSoundBoard {
    /// Creates a new HuC6280 sound board from ROM slices and wiring configuration.
    #[must_use]
    pub fn new(
        cfg: DecoHucSoundConfig,
        rom: Vec<u8>,
        oki1_rom: Vec<u8>,
        oki2_rom: Vec<u8>,
    ) -> Self {
        let mut cpu = Huc6280::new();
        cpu.internal_io = true;
        let mut board = Self {
            psg: Psg::with_clock(f64::from(cfg.huc_clock_hz), cab_sched::DEFAULT_SAMPLE_RATE),
            oki1: deco_oki(cfg.oki1_pin7),
            oki2: deco_oki(cfg.oki2_pin7),
            cfg,
            cpu,
            rom,
            ram: vec![0u8; 0x2000],
            ym2151: Ym2151::new(),
            ym2203: Ym2203::new(),
            oki1_rom,
            oki2_rom,
            oki1_bank: 0,
            oki2_bank: 0,
            ct1_ct2_oki_banking: false,
            soundlatch: 0,
            soundlatch_pending: false,
            waiting: Commands::default(),
            reply_latch: 0,
            ym2151_frac: 0,
            ym2203_frac: 0,
            oki1_frac: 0,
            oki2_frac: 0,
            ym2151_buf: Vec::with_capacity(2048),
            ym2203_buf: Vec::with_capacity(2048),
            oki1_buf: Vec::with_capacity(1024),
            oki2_buf: Vec::with_capacity(1024),
            psg_buf: Vec::with_capacity(2048),
        };
        board.reset();
        board
    }

    /// Resets the HuC6280 CPU, sound chips, RAM, and latches.
    pub fn reset(&mut self) {
        self.ram.fill(0);
        self.ym2151.reset();
        self.ym2203.reset();
        self.oki1.reset();
        self.oki2.reset();
        self.psg.reset();
        self.oki1_bank = 0;
        self.oki2_bank = 0;
        self.soundlatch = 0;
        self.soundlatch_pending = false;
        self.reply_latch = 0;
        self.ym2151_frac = 0;
        self.ym2203_frac = 0;
        self.oki1_frac = 0;
        self.oki2_frac = 0;

        let mut cpu = core::mem::take(&mut self.cpu);
        cpu.internal_io = true;
        cpu.reset(self);
        self.cpu = cpu;
    }

    /// Writes a command byte from the main CPU to the sound latch and raises the configured IRQ/NMI.
    pub fn write_soundlatch(&mut self, data: u8) {
        self.waiting.send(data, &mut self.soundlatch, &mut self.soundlatch_pending);
        if self.cfg.soundlatch_triggers_nmi {
            self.cpu.trigger_nmi();
        }
    }

    /// Sets the OKI #1 256 KiB bank index.
    pub fn set_oki1_bank(&mut self, bank: usize) {
        self.oki1_bank = bank;
    }

    /// Sets the OKI #2 256 KiB bank index.
    pub fn set_oki2_bank(&mut self, bank: usize) {
        self.oki2_bank = bank;
    }

    /// Enables YM2151 CT1 -> OKI #1 bank and CT2 -> OKI #2 bank switching (`rohga`).
    pub fn set_ct1_ct2_oki_banking(&mut self, enabled: bool) {
        self.ct1_ct2_oki_banking = enabled;
    }

    /// Executes the sound CPU and sound chips for one video frame (`refresh_hz`) and mixes
    /// all active channels into `mixer` (which should already have `begin_frame` called).
    pub fn step_frame(&mut self, refresh_hz: f64, render_audio: bool, mixer: &mut AudioMixer) {
        let slices = SLICES;
        // HuC6280 internal run_budget counts master cycles (3 master cycles per high-speed cycle,
        // 12 per low-speed cycle, i.e., 3x the high-speed CPU clock).
        let huc_master_per_frame =
            ((f64::from(self.cfg.huc_clock_hz) * 3.0) / refresh_hz).round() as u32;
        let master_per_slice = (huc_master_per_frame / slices).max(1);

        let ym2151_rate = f64::from(self.cfg.ym2151_clock_hz) / 64.0;
        let ym2151_q16 = ((ym2151_rate / (refresh_hz * f64::from(slices))) * 65536.0) as u64;

        let ym2203_q16 = if self.cfg.ym2203_clock_hz > 0 {
            let rate = f64::from(self.cfg.ym2203_clock_hz)
                / f64::from(self.ym2203.clocks_per_sample().max(1));
            ((rate / (refresh_hz * f64::from(slices))) * 65536.0) as u64
        } else {
            0
        };

        let oki1_q16 = if self.cfg.oki1_clock_hz > 0 {
            let rate = f64::from(self.cfg.oki1_clock_hz) / f64::from(self.oki1.clocks_per_sample());
            ((rate / (refresh_hz * f64::from(slices))) * 65536.0) as u64
        } else {
            0
        };

        let oki2_q16 = if self.cfg.oki2_clock_hz > 0 {
            let rate = f64::from(self.cfg.oki2_clock_hz) / f64::from(self.oki2.clocks_per_sample());
            ((rate / (refresh_hz * f64::from(slices))) * 65536.0) as u64
        } else {
            0
        };

        self.ym2151_buf.clear();
        self.ym2203_buf.clear();
        self.oki1_buf.clear();
        self.oki2_buf.clear();
        self.psg_buf.clear();

        for _ in 0..slices {
            self.waiting.deliver(&mut self.soundlatch, &mut self.soundlatch_pending);
            let mut cpu = core::mem::take(&mut self.cpu);
            cpu.run_budget(self, master_per_slice);
            self.cpu = cpu;

            if self.cfg.enable_psg {
                self.psg.tick(master_per_slice, !render_audio);
            }

            // Step YM2151
            self.ym2151_frac += ym2151_q16;
            let n_opm = (self.ym2151_frac >> 16) as u32;
            self.ym2151_frac &= 0xFFFF;
            if render_audio {
                for _ in 0..n_opm {
                    let (l, r) = self.ym2151.step_sample();
                    self.ym2151_buf.push(l);
                    self.ym2151_buf.push(r);
                }
            } else {
                self.ym2151.step_timers_only(n_opm);
            }

            // Step optional YM2203
            if ym2203_q16 > 0 {
                self.ym2203_frac += ym2203_q16;
                let n_opn = (self.ym2203_frac >> 16) as u32;
                self.ym2203_frac &= 0xFFFF;
                if render_audio {
                    let r = self.cfg.mix.ym2203;
                    let (fm, ssg) = (route(r, YM2203_FM), route(r, YM2203_SSG));
                    for _ in 0..n_opn {
                        self.ym2203_buf.push(half(self.ym2203.step_sample_mixed(fm, ssg)));
                    }
                } else {
                    self.ym2203.step_timers_only(n_opn);
                }
            }

            // Step OKI #1
            if oki1_q16 > 0 {
                self.oki1_frac += oki1_q16;
                let n_oki1 = (self.oki1_frac >> 16) as u32;
                self.oki1_frac &= 0xFFFF;
                let bank_slice = oki_bank_slice(&self.oki1_rom, self.oki1_bank);
                for _ in 0..n_oki1 {
                    let s = self.oki1.step_sample(bank_slice);
                    if render_audio {
                        self.oki1_buf.push(s);
                    }
                }
            }

            // Step OKI #2
            if oki2_q16 > 0 {
                self.oki2_frac += oki2_q16;
                let n_oki2 = (self.oki2_frac >> 16) as u32;
                self.oki2_frac &= 0xFFFF;
                let bank_slice = oki_bank_slice(&self.oki2_rom, self.oki2_bank);
                for _ in 0..n_oki2 {
                    let s = self.oki2.step_sample(bank_slice);
                    if render_audio {
                        self.oki2_buf.push(s);
                    }
                }
            }
        }

        self.waiting.finish(&mut self.soundlatch, &mut self.soundlatch_pending);

        if render_audio {
            if !self.ym2151_buf.is_empty() {
                self.cfg.mix.ym2151(mixer, &self.ym2151_buf);
            }
            if !self.ym2203_buf.is_empty() {
                mixer.mix_resampled_mono(&self.ym2203_buf, DOUBLE);
            }
            if !self.oki1_buf.is_empty() {
                mixer.mix_resampled_mono(&self.oki1_buf, route(self.cfg.mix.oki[0], MSM6295));
            }
            if !self.oki2_buf.is_empty() {
                mixer.mix_resampled_mono(&self.oki2_buf, route(self.cfg.mix.oki[1], MSM6295));
            }
            if self.cfg.enable_psg {
                let stereo_frames =
                    ((f64::from(mixer.sample_rate()) / refresh_hz).round() as usize).max(1);
                self.psg_buf.resize(stereo_frames * 2, 0);
                self.psg.render_interleaved(&mut self.psg_buf);
                mixer.mix_stereo(&self.psg_buf, 140);
            }
        }
    }
}

/// An MSM6295 as Data East used it: the music is phrase 0 of a bank.
#[must_use]
pub fn deco_oki(pin7_high: bool) -> Oki6295 {
    let mut chip = Oki6295::new(pin7_high);
    chip.set_phrase_zero(true);
    chip
}

/// Returns the active 256 KiB slice of an OKI6295 ROM for `bank`.
#[inline]
#[must_use]
pub fn oki_bank_slice(rom: &[u8], bank: usize) -> &[u8] {
    if rom.is_empty() {
        return rom;
    }
    let bank_bytes = 0x4_0000usize;
    let start = (bank * bank_bytes) % rom.len();
    let end = (start + bank_bytes).min(rom.len());
    &rom[start..end]
}

impl HucBus for DecoHucSoundBoard {
    fn read(&mut self, phys: u32) -> u8 {
        if phys < 0x10_0000 {
            let len = self.rom.len();
            return if len > 0 { self.rom[(phys as usize) % len] } else { 0xFF };
        }
        if self.cfg.ram_base != 0 && phys >= self.cfg.ram_base && phys < self.cfg.ram_base + 0x2000
        {
            return self.ram[(phys - self.cfg.ram_base) as usize];
        }
        if self.cfg.ym2203_base != 0 && (phys & !0xFF) == self.cfg.ym2203_base {
            return self.ym2203.read_port((phys & 1) as u8);
        }
        if self.cfg.ym2203_base == 0 && (phys & !0xFF) == 0x10_0000 {
            // Unpopulated YM2203 slot (noprw): bit 7 must be clear so shared Data East
            // HuC6280 sound drivers polling the busy flag do not spin forever.
            return 0x00;
        }
        if (phys & !0xFF) == self.cfg.ym2151_base {
            return self.ym2151.read_port((phys & 1) as u8);
        }
        if self.cfg.oki1_base != 0 && (phys & !0xFF) == self.cfg.oki1_base {
            return self.oki1.read_status();
        }
        if self.cfg.oki2_base != 0 && (phys & !0xFF) == self.cfg.oki2_base {
            return self.oki2.read_status();
        }
        if self.cfg.latch_base != 0 && (phys & !0xFF) == self.cfg.latch_base {
            self.soundlatch_pending = false;
            return self.soundlatch;
        }
        0xFF
    }

    fn write(&mut self, phys: u32, val: u8) {
        if (phys >> 13) == 0xFF {
            let off = (phys & 0x1FFF) as u16;
            if (0x0800..=0x0BFF).contains(&off) {
                self.psg.write(off & 0x0F, val);
                return;
            }
        }
        if self.cfg.ram_base != 0 && phys >= self.cfg.ram_base && phys < self.cfg.ram_base + 0x2000
        {
            self.ram[(phys - self.cfg.ram_base) as usize] = val;
            return;
        }
        if self.cfg.ym2203_base != 0 && (phys & !0xFF) == self.cfg.ym2203_base {
            self.ym2203.write_port((phys & 1) as u8, val);
            return;
        }
        if (phys & !0xFF) == self.cfg.ym2151_base {
            self.ym2151.write_port((phys & 1) as u8, val);
            if self.ct1_ct2_oki_banking {
                self.oki1_bank = usize::from(self.ym2151.ct1());
                self.oki2_bank = usize::from(self.ym2151.ct2());
            } else if self.cfg.ct2_switches_oki1_bank {
                self.oki1_bank = usize::from(self.ym2151.ct2());
            } else if self.cfg.ct1_switches_oki2_bank {
                self.oki2_bank = usize::from(self.ym2151.ct1());
            }
            return;
        }
        if self.cfg.oki1_base != 0 && (phys & !0xFF) == self.cfg.oki1_base {
            let slice = oki_bank_slice(&self.oki1_rom, self.oki1_bank);
            self.oki1.write(val, slice);
            return;
        }
        if self.cfg.oki2_base != 0 && (phys & !0xFF) == self.cfg.oki2_base {
            let slice = oki_bank_slice(&self.oki2_rom, self.oki2_bank);
            self.oki2.write(val, slice);
            return;
        }
        if self.cfg.latch_base != 0 && (phys & !0xFF) == self.cfg.latch_base {
            self.reply_latch = val;
        }
    }

    fn irq_lines(&self) -> u8 {
        let mut lines = 0u8;
        if self.ym2151.irq() {
            lines |= self.cfg.ym2151_irq_mask;
        }
        if self.cfg.ym2203_clock_hz > 0 && self.ym2203.irq() {
            lines |= self.cfg.ym2203_irq_mask;
        }
        if self.soundlatch_pending && !self.cfg.soundlatch_triggers_nmi {
            lines |= self.cfg.soundlatch_irq_mask;
        }
        lines
    }
}

impl Stateful for DecoHucSoundBoard {
    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.psg.state(io);
        self.ram.state(io);
        self.ym2151.state(io);
        self.ym2203.state(io);
        self.oki1.state(io);
        self.oki2.state(io);
        let mut b1 = self.oki1_bank as u32;
        b1.state(io);
        self.oki1_bank = b1 as usize;
        let mut b2 = self.oki2_bank as u32;
        b2.state(io);
        self.oki2_bank = b2 as usize;
        self.soundlatch.state(io);
        self.soundlatch_pending.state(io);
        self.reply_latch.state(io);
        self.ym2151_frac.state(io);
        self.ym2203_frac.state(io);
        self.oki1_frac.state(io);
        self.oki2_frac.state(io);
    }
}
