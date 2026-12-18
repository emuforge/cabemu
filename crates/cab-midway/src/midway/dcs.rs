//! Midway DCS (Digital Compression System) ROM-based audio board (`dcs_2k`, `dcs_2k_uart`,
//! `dcs_8k`).
//!
//! Hardware reference: audited MAME `mame0289` (`src/mame/shared/dcs.cpp`,
//! `src/mame/shared/dcs.h`, `src/devices/cpu/adsp2100/adsp2100.cpp`, all `BSD-3-Clause`):
//! - CPU: Analog Devices ADSP-2105 @ 10 MHz (`forge-adsp21xx`, `Model::Adsp2105`).
//! - Audio output: `SPORT1` autobuffer DMA streaming 16-bit mono PCM samples (`AD1851` DAC)
//!   resampled cleanly through `cab_sched::AudioMixer`.
//! - Host communication: 16-bit input latch (asserting ADSP `IRQ2`, auto-acknowledged on read),
//!   16-bit output latch, and latch status control register (`0x0400` = output empty,
//!   `0x0800` = input empty).
//! - Booting: loads up to 1024 24-bit words into internal PM (`0x0000..=0x03FF`) from the
//!   selected 4 KiW boot bank in the sound ROM (`pagelen = (buf[3] + 1) * 8`).

use cab_sched::AudioMixer;
use forge_adsp21xx::{Adsp21xx, Bus as AdspBus, imask, mmio};
use forge_state::{StateIo, Stateful};

/// ADSP-2105 master clock on all ROM-based DCS1 boards (10 MHz).
pub const DCS_CLOCK_HZ: u64 = 10_000_000;

/// External SPORT1 audio DAC sample clock (31.25 kHz) used when `SPORT1_CTRL.ISCLK == 0`.
const DCS_EXT_SAMPLE_HZ: u64 = 31_250;

/// Latch control bit: 1 when DCS-to-host output latch is empty.
const LCTRL_OUTPUT_EMPTY: u16 = 0x0400;
/// Latch control bit: 1 when host-to-DCS input latch is empty.
const LCTRL_INPUT_EMPTY: u16 = 0x0800;

/// `SYSCTRL` bit 9: triggers ADSP-2105 boot reload from the active ROM bank.
const SYSCTRL_BOOT_FORCE: u16 = 0x0200;
/// `SYSCTRL` bit 11: enables `SPORT1`.
const SYSCTRL_SPORT1_EN: u16 = 0x0800;
/// `SPORT1_CTRL` bit 14: selects internal serial clock (`ISCLK`).
const SPORT1_ISCLK: u16 = 0x4000;
/// `SPORT1_AUTOBUF` bit 1: enables `SPORT1` transmit autobuffer DMA.
const SPORT1_TX_AUTOBUF: u16 = 0x0002;

/// Hardware memory-map variant of the ROM-based Midway DCS audio board.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DcsVariant {
    /// Original 2K SRAM DCS board (`DCS_AUDIO_2K`): Mortal Kombat II.
    Dcs2k,
    /// 2K SRAM DCS board with SCC2691 UART (`DCS_AUDIO_2K_UART`): Revolution X.
    Dcs2kUart,
    /// 8K SRAM DCS board (`DCS_AUDIO_8K`): Mortal Kombat 3, UMK3, WWF Mania, Open Ice, Hangtime,
    /// Rampage World Tour.
    Dcs8k,
}

/// Bus adapter wiring the ADSP-2105 core to DCS PM/DM RAM, banked ROM, host latches, and audio
/// sample output buffer.
struct DcsBus<'a> {
    variant: DcsVariant,
    rom: &'a [u8],
    rom_banks: usize,
    internal_pm: &'a mut [u32; 0x400],
    external_pm: &'a mut [u32; 0x1800],
    dm_low: &'a mut [u16; 0x800],
    internal_dm: &'a mut [u16; 0x200],
    sounddata_bank: &'a mut u16,
    rom_bank_byte_base: usize,
    latch_control: &'a mut u16,
    input_data: u16,
    output_data: &'a mut u16,
    input_acked: &'a mut bool,
    output_written: &'a mut bool,
    sample_buf: &'a mut Vec<i16>,
    collect_audio: bool,
}

impl DcsBus<'_> {
    #[inline(always)]
    fn read_rom_word(&self, offset: u16) -> u16 {
        if self.rom_banks == 0 {
            return 0xFFFF;
        }
        let byte_idx = self.rom_bank_byte_base + (usize::from(offset & 0x0FFF) << 1);
        if byte_idx + 1 < self.rom.len() {
            u16::from_le_bytes([self.rom[byte_idx], self.rom[byte_idx + 1]])
        } else {
            0xFFFF
        }
    }

    #[inline]
    fn set_sounddata_bank(&mut self, bank: u16) {
        *self.sounddata_bank = bank;
        self.rom_bank_byte_base =
            if self.rom_banks == 0 { 0 } else { (usize::from(bank) % self.rom_banks) * 0x2000 };
    }

    #[inline]
    fn read_input_latch(&mut self) -> u16 {
        *self.latch_control |= LCTRL_INPUT_EMPTY;
        *self.input_acked = true;
        self.input_data
    }

    #[inline]
    fn write_output_latch(&mut self, data: u16) {
        *self.output_data = data;
        *self.latch_control &= !LCTRL_OUTPUT_EMPTY;
        *self.output_written = true;
    }
}

impl AdspBus for DcsBus<'_> {
    #[inline]
    fn read_pm(&mut self, addr: u16) -> u32 {
        let a = addr & 0x3FFF;
        if a < 0x0400 {
            return self.internal_pm[usize::from(a)];
        }
        match self.variant {
            DcsVariant::Dcs2k | DcsVariant::Dcs2kUart => {
                if (0x0800..0x2000).contains(&a) {
                    self.external_pm[usize::from(a & 0x07FF)]
                } else {
                    0
                }
            }
            DcsVariant::Dcs8k => {
                if (0x0800..0x2000).contains(&a) {
                    self.external_pm[usize::from(a - 0x0800)]
                } else if (0x3000..=0x3003).contains(&a) {
                    u32::from(self.read_input_latch()) << 8
                } else {
                    0
                }
            }
        }
    }

    #[inline]
    fn write_pm(&mut self, addr: u16, val: u32) {
        let a = addr & 0x3FFF;
        let v = val & 0x00FF_FFFF;
        if a < 0x0400 {
            self.internal_pm[usize::from(a)] = v;
            return;
        }
        match self.variant {
            DcsVariant::Dcs2k | DcsVariant::Dcs2kUart => {
                if (0x0800..0x2000).contains(&a) {
                    self.external_pm[usize::from(a & 0x07FF)] = v;
                }
            }
            DcsVariant::Dcs8k => {
                if (0x0800..0x2000).contains(&a) {
                    self.external_pm[usize::from(a - 0x0800)] = v;
                } else if (0x3000..=0x3003).contains(&a) {
                    self.write_output_latch((v >> 8) as u16);
                }
            }
        }
    }

    #[inline]
    fn read_dm(&mut self, addr: u16) -> u16 {
        let a = addr & 0x3FFF;
        if a < 0x2000 {
            return match self.variant {
                DcsVariant::Dcs2k | DcsVariant::Dcs2kUart => {
                    (self.external_pm[usize::from(a & 0x07FF)] >> 8) as u16
                }
                DcsVariant::Dcs8k => {
                    if a < 0x0800 {
                        self.dm_low[usize::from(a)]
                    } else {
                        (self.external_pm[usize::from(a - 0x0800)] >> 8) as u16
                    }
                }
            };
        }
        if a < 0x3000 {
            return self.read_rom_word(a - 0x2000);
        }
        if (0x3800..0x3A00).contains(&a) {
            return self.internal_dm[usize::from(a - 0x3800)];
        }
        match self.variant {
            DcsVariant::Dcs2k => {
                if (0x3400..0x3800).contains(&a) {
                    self.read_input_latch()
                } else {
                    0xFFFF
                }
            }
            DcsVariant::Dcs2kUart => {
                if a == 0x3403 {
                    self.read_input_latch()
                } else {
                    0xFFFF
                }
            }
            DcsVariant::Dcs8k => {
                if (0x3400..=0x3403).contains(&a) {
                    self.read_input_latch()
                } else {
                    0xFFFF
                }
            }
        }
    }

    #[inline]
    fn write_dm(&mut self, addr: u16, val: u16) {
        let a = addr & 0x3FFF;
        if a < 0x2000 {
            match self.variant {
                DcsVariant::Dcs2k | DcsVariant::Dcs2kUart => {
                    let idx = usize::from(a & 0x07FF);
                    self.external_pm[idx] = (u32::from(val) << 8) | (self.external_pm[idx] & 0xFF);
                }
                DcsVariant::Dcs8k => {
                    if a < 0x0800 {
                        self.dm_low[usize::from(a)] = val;
                    } else {
                        let idx = usize::from(a - 0x0800);
                        self.external_pm[idx] =
                            (u32::from(val) << 8) | (self.external_pm[idx] & 0xFF);
                    }
                }
            }
            return;
        }
        if (0x3800..0x3A00).contains(&a) {
            self.internal_dm[usize::from(a - 0x3800)] = val;
            return;
        }
        match self.variant {
            DcsVariant::Dcs2k => {
                if (0x3000..0x3400).contains(&a) {
                    self.set_sounddata_bank(val & 0x07FF);
                } else if (0x3400..0x3800).contains(&a) {
                    self.write_output_latch(val);
                }
            }
            DcsVariant::Dcs2kUart => {
                if (0x3000..0x3400).contains(&a) {
                    self.set_sounddata_bank(val & 0x07FF);
                } else if a == 0x3403 {
                    self.write_output_latch(val);
                }
            }
            DcsVariant::Dcs8k => {
                if a == 0x3000 {
                    self.set_sounddata_bank(val & 0x07FF);
                } else if (0x3400..=0x3403).contains(&a) {
                    self.write_output_latch(val);
                }
            }
        }
    }

    #[inline]
    fn sport1_tx(&mut self, word: u16) {
        if self.collect_audio {
            self.sample_buf.push(word as i16);
        }
    }
}

/// Complete Midway DCS ROM-based audio board state (`dcs_2k`, `dcs_2k_uart`, `dcs_8k`).
#[derive(Clone, Debug)]
pub struct DcsBoard {
    variant: DcsVariant,
    rom: Vec<u8>,
    rom_banks: usize,
    cpu: Adsp21xx,
    halted_in_reset: bool,
    internal_pm: [u32; 0x400],
    external_pm: [u32; 0x1800],
    dm_low: [u16; 0x800],
    internal_dm: [u16; 0x200],
    sounddata_bank: u16,
    latch_control: u16,
    input_data: u16,
    output_data: u16,
    output_full_irq: bool,
    ext_sport_accum: u64,
    sample_buf: Vec<i16>,
    /// Last output sample held when SPORT1 is momentarily idle.
    last_sample: i16,
}

impl DcsBoard {
    /// Creates a new Midway DCS board from the loaded `"dcs"` ROM region bytes.
    #[must_use]
    pub fn new(variant: DcsVariant, rom: Vec<u8>) -> Self {
        let rom_words = rom.len() / 2;
        let rom_banks = rom_words / 0x1000;
        let mut board = Self {
            variant,
            rom,
            rom_banks,
            cpu: Adsp21xx::new(),
            halted_in_reset: false,
            internal_pm: [0; 0x400],
            external_pm: [0; 0x1800],
            dm_low: [0; 0x800],
            internal_dm: [0; 0x200],
            sounddata_bank: 0,
            latch_control: LCTRL_INPUT_EMPTY | LCTRL_OUTPUT_EMPTY,
            input_data: 0,
            output_data: 0,
            output_full_irq: false,
            ext_sport_accum: 0,
            sample_buf: Vec::with_capacity(1024),
            last_sample: 0,
        };
        board.hard_reset();
        board
    }

    /// Performs a full DCS reset, clearing latches and booting from bank 0.
    pub fn hard_reset(&mut self) {
        self.sounddata_bank = 0;
        self.latch_control = LCTRL_INPUT_EMPTY | LCTRL_OUTPUT_EMPTY;
        self.input_data = 0;
        self.output_data = 0;
        self.output_full_irq = false;
        self.halted_in_reset = false;
        self.ext_sport_accum = 0;
        self.last_sample = 0;
        self.sample_buf.clear();
        self.cpu.reset();
        self.dcs_boot();
    }

    /// Drives the host-controlled `/RESET` line (`state == false` holds reset; `true` releases).
    pub fn reset_w(&mut self, state: bool) {
        if !state {
            self.halted_in_reset = true;
            self.sounddata_bank = 0;
            self.latch_control = LCTRL_INPUT_EMPTY | LCTRL_OUTPUT_EMPTY;
            self.output_full_irq = false;
            self.cpu.reset();
            self.dcs_boot();
        } else {
            self.halted_in_reset = false;
        }
    }

    /// Loads ADSP-2105 boot page data from the currently selected 4 KiW ROM bank into internal PM.
    ///
    /// Matches `dcs_boot()` in `src/mame/shared/dcs.cpp` and `load_boot_data()` in
    /// `src/devices/cpu/adsp2100/adsp2100.cpp`: each 16-bit word's low byte forms the 8-bit
    /// boot EPROM stream; `pagelen = (buf[3] + 1) * 8` 24-bit opcodes packed at 4-byte stride.
    pub fn dcs_boot(&mut self) {
        if self.rom_banks == 0 {
            return;
        }
        let bank = usize::from(self.sounddata_bank) % self.rom_banks;
        let base_byte = bank * 0x1000 * 2;
        if base_byte + 8 > self.rom.len() {
            return;
        }
        let pagelen = ((usize::from(self.rom[base_byte + 3 * 2]) + 1) * 8).min(0x400);
        for i in 0..pagelen {
            let b0_off = base_byte + (i * 4) * 2;
            if b0_off + 4 >= self.rom.len() {
                break;
            }
            let b0 = u32::from(self.rom[b0_off]);
            let b1 = u32::from(self.rom[b0_off + 2]);
            let b2 = u32::from(self.rom[b0_off + 4]);
            self.internal_pm[i] = (b0 << 16) | (b1 << 8) | b2;
        }
    }

    /// Reads the host latch control status register (`0x0400` = output empty, `0x0800` = input
    /// empty).
    #[inline]
    #[must_use]
    pub const fn control_r(&self) -> u16 {
        self.latch_control
    }

    /// Returns `true` if the host-to-DCS input latch currently holds an unread command word.
    #[inline]
    #[must_use]
    pub const fn is_input_full(&self) -> bool {
        (self.latch_control & LCTRL_INPUT_EMPTY) == 0
    }

    /// Returns `true` if the DCS-to-host output latch currently holds unread data.
    #[inline]
    #[must_use]
    pub const fn is_output_full(&self) -> bool {
        (self.latch_control & LCTRL_OUTPUT_EMPTY) == 0
    }

    /// Returns whether the output-full interrupt flag is currently asserted (used by Revolution X).
    #[inline]
    #[must_use]
    pub const fn output_full_irq(&self) -> bool {
        self.output_full_irq
    }

    /// Reads the DCS-to-host data latch and auto-acknowledges it (setting `OUTPUT_EMPTY`).
    #[inline]
    pub fn data_r(&mut self) -> u16 {
        self.latch_control |= LCTRL_OUTPUT_EMPTY;
        self.output_full_irq = false;
        self.output_data
    }

    /// Writes a command word from the host to the DCS input latch and asserts ADSP `IRQ2`.
    #[inline]
    pub fn data_w(&mut self, data: u16) {
        if self.halted_in_reset {
            return;
        }
        self.input_data = data;
        self.latch_control &= !LCTRL_INPUT_EMPTY;
        self.cpu.set_irq2(true);
    }

    /// Clears the per-frame sample capture buffer at the start of a video frame.
    #[inline]
    pub fn begin_frame(&mut self) {
        self.sample_buf.clear();
    }

    /// Executes a single bounded sub-chunk of `chunk` cycles, updating `IRQ2`, `SPORT1`, and
    /// `SYSCTRL` boot reload immediately after the chunk.
    #[inline]
    fn step_chunk(&mut self, chunk: u32, collect_audio: bool) {
        let mut input_acked = false;
        let mut output_written = false;

        {
            let rom_bank_byte_base = if self.rom_banks == 0 {
                0
            } else {
                (usize::from(self.sounddata_bank) % self.rom_banks) * 0x2000
            };
            let mut bus = DcsBus {
                variant: self.variant,
                rom: &self.rom,
                rom_banks: self.rom_banks,
                internal_pm: &mut self.internal_pm,
                external_pm: &mut self.external_pm,
                dm_low: &mut self.dm_low,
                internal_dm: &mut self.internal_dm,
                sounddata_bank: &mut self.sounddata_bank,
                rom_bank_byte_base,
                latch_control: &mut self.latch_control,
                input_data: self.input_data,
                output_data: &mut self.output_data,
                input_acked: &mut input_acked,
                output_written: &mut output_written,
                sample_buf: &mut self.sample_buf,
                collect_audio,
            };
            self.cpu.run(&mut bus, chunk);

            // External 31.25 kHz SPORT1 clock when SPORT1 is enabled with ISCLK = 0.
            let sysctrl = self.cpu.ctrl_reg(mmio::SYSCTRL);
            let s1_ctrl = self.cpu.ctrl_reg(mmio::SPORT1_CTRL);
            let s1_auto = self.cpu.ctrl_reg(mmio::SPORT1_AUTOBUF);
            if (sysctrl & SYSCTRL_SPORT1_EN) != 0
                && (s1_ctrl & SPORT1_ISCLK) == 0
                && (s1_auto & SPORT1_TX_AUTOBUF) != 0
            {
                self.ext_sport_accum += u64::from(chunk) * DCS_EXT_SAMPLE_HZ;
                while self.ext_sport_accum >= DCS_CLOCK_HZ {
                    self.ext_sport_accum -= DCS_CLOCK_HZ;
                    self.cpu.clock_sport1_word(&mut bus);
                }
            }
        }

        if input_acked {
            self.cpu.set_irq2(false);
            self.cpu.irq_latch &= !imask::IRQ2;
        }
        if output_written {
            self.output_full_irq = true;
        }

        // Detect ADSP software-triggered boot reload via SYSCTRL bit 9 (0x0200).
        if (self.cpu.ctrl_reg(mmio::SYSCTRL) & SYSCTRL_BOOT_FORCE) != 0 {
            self.cpu.reset();
            self.dcs_boot();
        }
    }

    /// Runs up to `max_cycles` single-cycle steps until the ADSP-2105 acknowledges the pending
    /// input latch (clearing `IRQ2`). Returns the exact number of cycles executed.
    pub fn run_until_input_acked(&mut self, max_cycles: u32, collect_audio: bool) -> u32 {
        if self.halted_in_reset || !self.is_input_full() || max_cycles == 0 {
            return 0;
        }
        let mut ran = 0u32;
        while ran < max_cycles && self.is_input_full() {
            self.step_chunk(1, collect_audio);
            ran += 1;
        }
        if let Some(&last) = self.sample_buf.last() {
            self.last_sample = last;
        }
        ran
    }

    /// Advances the ADSP-2105 DSP by `cycles` cycles at 10 MHz, capturing `SPORT1` audio output.
    pub fn run_cycles(&mut self, cycles: u32, collect_audio: bool) {
        if self.halted_in_reset || cycles == 0 {
            return;
        }

        // While IRQ2 is asserted (input latch full), step 1 cycle at a time so reading the input
        // latch deasserts level-sensitive IRQ2 immediately before RTI can re-enter the ISR and
        // duplicate the command byte. Once acknowledged, run fast 256-cycle chunks.
        let mut remaining = cycles;
        while remaining > 0 {
            let chunk = if self.is_input_full() { 1 } else { remaining.min(256) };
            self.step_chunk(chunk, collect_audio);
            remaining -= chunk;
        }

        if let Some(&last) = self.sample_buf.last() {
            self.last_sample = last;
        }
    }

    /// Mixes captured `SPORT1` mono PCM samples from the current frame into `mixer`.
    pub fn mix_into(&self, mixer: &mut AudioMixer, gain_q8: i32) {
        if !self.sample_buf.is_empty() {
            mixer.mix_resampled_mono(&self.sample_buf, gain_q8);
        }
    }

    /// Returns the raw mono sample slice captured during the current frame (for diagnostics/tests).
    #[inline]
    #[must_use]
    pub fn captured_samples(&self) -> &[i16] {
        &self.sample_buf
    }

    /// Returns the total ADSP-2105 cycles executed since reset.
    #[inline]
    #[must_use]
    pub const fn cycles(&self) -> u64 {
        self.cpu.cycles()
    }
}

impl Stateful for DcsBoard {
    /// Section `MDCS`, version 1.
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"MDCS", 1, |io, _| {
            self.cpu.state(io);
            self.halted_in_reset.state(io);
            self.internal_pm.state(io);
            self.external_pm.state(io);
            self.dm_low.state(io);
            self.internal_dm.state(io);
            self.sounddata_bank.state(io);
            self.latch_control.state(io);
            self.input_data.state(io);
            self.output_data.state(io);
            self.output_full_irq.state(io);
            self.ext_sport_accum.state(io);
            self.last_sample.state(io);
        });
    }
}
