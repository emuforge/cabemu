//! Shared Seibu Sound System v1.02 (Z80 + YM3931 + SEI80BU + FM + OKI6295/MSM5205).
//!
//! Hardware architecture derived from audited MAME `mame0289`
//! (`src/mame/shared/seibusound.cpp`, `src/mame/shared/seibusound.h`,
//! `src/mame/seibu/sei80bu.cpp`, `src/mame/seibu/sei80bu.h` [BSD-3-Clause]).

use cab_sched::AudioMixer;
use cab_sched::levels::{
    DOUBLE, MSM5205, MSM6295, OPL, YM2151, YM2203_FM, YM2203_SSG, half, route,
};
use forge_msm5205::Msm5205;
use forge_oki6295::Oki6295;
use forge_opl::Opl;
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;
use forge_ym2203::Ym2203;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{CoinImpulse, bitswap8};

/// Decrypts a single data byte read through the Seibu `SEI80BU` custom chip.
#[inline]
#[must_use]
pub fn sei80bu_decrypt_data(offset: u16, raw: u8) -> u8 {
    let a = offset;
    let mut src = raw;
    if ((a >> 9) & (a >> 8) & 1) != 0 {
        src ^= 0x80;
    }
    if ((a >> 11) & (a >> 4) & (a >> 1) & 1) != 0 {
        src ^= 0x40;
    }
    if ((a >> 11) & (!a >> 8) & (a >> 1) & 1) != 0 {
        src ^= 0x04;
    }
    if ((a >> 13) & (!a >> 6) & (a >> 4) & 1) != 0 {
        src ^= 0x02;
    }
    if ((!a >> 11) & (a >> 9) & (a >> 2) & 1) != 0 {
        src ^= 0x01;
    }

    if ((a >> 13) & (a >> 4) & 1) != 0 {
        src = bitswap8(src, 7, 6, 5, 4, 3, 2, 0, 1);
    }
    if ((a >> 8) & (a >> 4) & 1) != 0 {
        src = bitswap8(src, 7, 6, 5, 4, 2, 3, 1, 0);
    }
    src
}

/// Decrypts a single M1 opcode fetch byte read through the Seibu `SEI80BU` custom chip.
#[inline]
#[must_use]
pub fn sei80bu_decrypt_opcode(offset: u16, raw: u8) -> u8 {
    let a = offset;
    let mut src = raw;
    if ((a >> 9) & (a >> 8) & 1) != 0 {
        src ^= 0x80;
    }
    if ((a >> 11) & (a >> 4) & (a >> 1) & 1) != 0 {
        src ^= 0x40;
    }
    if ((!a >> 13) & (a >> 12) & 1) != 0 {
        src ^= 0x20;
    }
    if ((!a >> 6) & (a >> 1) & 1) != 0 {
        src ^= 0x10;
    }
    if ((!a >> 12) & (a >> 2) & 1) != 0 {
        src ^= 0x08;
    }
    if ((a >> 11) & (!a >> 8) & (a >> 1) & 1) != 0 {
        src ^= 0x04;
    }
    if ((a >> 13) & (!a >> 6) & (a >> 4) & 1) != 0 {
        src ^= 0x02;
    }
    if ((!a >> 11) & (a >> 9) & (a >> 2) & 1) != 0 {
        src ^= 0x01;
    }

    if ((a >> 13) & (a >> 4) & 1) != 0 {
        src = bitswap8(src, 7, 6, 5, 4, 3, 2, 0, 1);
    }
    if ((a >> 8) & (a >> 4) & 1) != 0 {
        src = bitswap8(src, 7, 6, 5, 4, 2, 3, 1, 0);
    }
    if ((a >> 12) & (a >> 9) & 1) != 0 {
        src = bitswap8(src, 7, 6, 4, 5, 3, 2, 1, 0);
    }
    if ((a >> 11) & (!a >> 6) & 1) != 0 {
        src = bitswap8(src, 6, 7, 5, 4, 3, 2, 1, 0);
    }
    src
}

/// Pre-decrypted `SEI80BU` ROM view providing fast O(1) opcode and data reads.
#[derive(Clone, Debug)]
pub struct Sei80buRom {
    data: Vec<u8>,
    opcodes: Vec<u8>,
}

impl Sei80buRom {
    /// Builds pre-decrypted opcode and data views for `raw[..limit]`.
    #[must_use]
    pub fn new(raw: &[u8], limit: usize) -> Self {
        let len = raw.len().min(limit);
        let mut data = Vec::with_capacity(len);
        let mut opcodes = Vec::with_capacity(len);
        for (i, &b) in raw.iter().take(len).enumerate() {
            let addr = i as u16;
            data.push(sei80bu_decrypt_data(addr, b));
            opcodes.push(sei80bu_decrypt_opcode(addr, b));
        }
        Self { data, opcodes }
    }

    /// Reads a decrypted data byte at `offset`.
    #[inline]
    #[must_use]
    pub fn data_r(&self, offset: u16) -> u8 {
        self.data.get(usize::from(offset)).copied().unwrap_or(0xFF)
    }

    /// Reads a decrypted M1 opcode byte at `offset`.
    #[inline]
    #[must_use]
    pub fn opcode_r(&self, offset: u16) -> u8 {
        self.opcodes.get(usize::from(offset)).copied().unwrap_or(0xFF)
    }
}

/// Descramble helper for Seibu MSM5205 ADPCM ROMs (`bitswap<8>(b, 7, 5, 3, 1, 6, 4, 2, 0)`).
pub fn decrypt_seibu_adpcm(rom: &mut [u8]) {
    for b in rom.iter_mut() {
        *b = bitswap8(*b, 7, 5, 3, 1, 6, 4, 2, 0);
    }
}

/// Single Seibu ADPCM channel (`SEIBU_ADPCM`: YM3931 DMA feeder + OKI MSM5205).
#[derive(Clone, Debug)]
pub struct SeibuAdpcm {
    msm: Msm5205,
    rom: Vec<u8>,
    current: u32,
    end: u32,
    nibble: u8,
    playing: bool,
    /// Master MSM5205 clock in Hz (typically `12_000_000 / 32 = 375_000`).
    clock_hz: u32,
    /// Prescaler divider (`S1`/`S2`: `48`, `64`, or `96`; Seibu uses `/48` -> ~7812.5 Hz).
    prescaler_code: u8,
}

impl SeibuAdpcm {
    /// Creates a new Seibu ADPCM channel backed by `rom`.
    ///
    /// When `decrypt` is `true`, applies [`decrypt_seibu_adpcm`] to the sample ROM.
    #[must_use]
    pub fn new(mut rom: Vec<u8>, clock_hz: u32, prescaler_code: u8, decrypt: bool) -> Self {
        if decrypt {
            decrypt_seibu_adpcm(&mut rom);
        }
        let mut msm = Msm5205::new();
        msm.set_prescaler_code(prescaler_code);
        msm.set_reset(true);
        Self {
            msm,
            rom,
            current: 0,
            end: 0,
            nibble: 4,
            playing: false,
            clock_hz: clock_hz.max(1),
            prescaler_code,
        }
    }

    /// Resets the ADPCM channel and holds MSM5205 in reset.
    pub fn reset(&mut self) {
        self.msm.reset();
        self.msm.set_prescaler_code(self.prescaler_code);
        self.msm.set_reset(true);
        self.current = 0;
        self.end = 0;
        self.nibble = 4;
        self.playing = false;
    }

    /// Writes start (`offset == 0`) or end (`offset != 0`) page address.
    pub fn adr_w(&mut self, offset: u8, data: u8) {
        if offset != 0 {
            self.end = u32::from(data) << 8;
        } else {
            self.current = u32::from(data) << 8;
            self.nibble = 4;
        }
    }

    /// Writes ADPCM playback control (`0` = stop/reset, `1` = start, `2` = nop).
    pub fn ctl_w(&mut self, data: u8) {
        match data {
            0 => {
                self.msm.set_reset(true);
                self.playing = false;
            }
            1 => {
                self.msm.set_reset(false);
                self.playing = true;
            }
            _ => {}
        }
    }

    /// Native VCK sample rate in Hz.
    #[must_use]
    pub fn sample_rate_hz(&self) -> f64 {
        let div = match self.prescaler_code & 3 {
            0 => 96.0,
            1 => 64.0,
            2 => 48.0,
            _ => 48.0,
        };
        f64::from(self.clock_hz) / div
    }

    /// Steps one VCK sample and returns the decoded 16-bit PCM sample.
    pub fn step_vck(&mut self) -> i16 {
        if self.playing && !self.rom.is_empty() {
            let idx = (self.current as usize) % self.rom.len();
            let val = (self.rom[idx] >> self.nibble) & 0x0F;
            self.msm.write_data(val);
            let sample = self.msm.step_vck();
            self.nibble ^= 4;
            if self.nibble == 4 {
                self.current = self.current.wrapping_add(1);
                if self.current >= self.end {
                    self.msm.set_reset(true);
                    self.playing = false;
                }
            }
            sample
        } else {
            0
        }
    }
}

impl Stateful for SeibuAdpcm {
    fn state(&mut self, io: &mut StateIo) {
        self.msm.state(io);
        self.current.state(io);
        self.end.state(io);
        self.nibble.state(io);
        self.playing.state(io);
    }
}

/// The route that two YM2203s' samples are made for.
const DUAL_OPN: f64 = 0.25;

/// FM synthesizer configuration for [`SeibuSound`].
#[derive(Clone, Debug)]
pub enum SeibuFm {
    /// Single Yamaha YM3812 (OPL2) at `clock_hz`.
    Ym3812 {
        /// OPL2 synthesizer instance.
        chip: Opl,
        /// Input clock in Hz.
        clock_hz: u32,
    },
    /// Single Yamaha YM2151 (OPM) at `clock_hz`.
    Ym2151 {
        /// OPM synthesizer instance.
        chip: Ym2151,
        /// Input clock in Hz.
        clock_hz: u32,
    },
    /// Dual Yamaha YM2203 (OPN) at `clock_hz` (e.g. *Dead Angle*).
    DualYm2203 {
        /// Primary YM2203 mapped at `$4008..$4009` (drives FM IRQ).
        chip0: Ym2203,
        /// Secondary YM2203 mapped at `$6008..$6009`.
        chip1: Ym2203,
        /// Input clock in Hz.
        clock_hz: u32,
    },
}

impl SeibuFm {
    /// Creates a YM3812 FM configuration.
    #[must_use]
    pub fn ym3812(clock_hz: u32) -> Self {
        Self::Ym3812 { chip: Opl::ym3812(), clock_hz: clock_hz.max(1) }
    }

    /// Creates a YM2151 FM configuration.
    #[must_use]
    pub fn ym2151(clock_hz: u32) -> Self {
        Self::Ym2151 { chip: Ym2151::new(), clock_hz: clock_hz.max(1) }
    }

    /// Creates a dual YM2203 FM configuration.
    #[must_use]
    pub fn dual_ym2203(clock_hz: u32) -> Self {
        Self::DualYm2203 { chip0: Ym2203::new(), chip1: Ym2203::new(), clock_hz: clock_hz.max(1) }
    }

    /// Resets the FM chip(s).
    pub fn reset(&mut self) {
        match self {
            Self::Ym3812 { chip, .. } => chip.reset(),
            Self::Ym2151 { chip, .. } => chip.reset(),
            Self::DualYm2203 { chip0, chip1, .. } => {
                chip0.reset();
                chip1.reset();
            }
        }
    }

    /// Reads primary FM chip port (`0` or `1`).
    #[must_use]
    pub fn read_primary(&self, offset: u8) -> u8 {
        match self {
            Self::Ym3812 { chip, .. } => chip.read_port(offset & 1),
            Self::Ym2151 { chip, .. } => chip.read_port(offset & 1),
            Self::DualYm2203 { chip0, .. } => chip0.read_port(offset & 1),
        }
    }

    /// Writes primary FM chip port (`0` or `1`).
    pub fn write_primary(&mut self, offset: u8, data: u8) {
        match self {
            Self::Ym3812 { chip, .. } => chip.write_port(offset & 1, data),
            Self::Ym2151 { chip, .. } => chip.write_port(offset & 1, data),
            Self::DualYm2203 { chip0, .. } => chip0.write_port(offset & 1, data),
        }
    }

    /// Reads secondary FM chip port (only populated for `DualYm2203`).
    #[must_use]
    pub fn read_secondary(&self, offset: u8) -> u8 {
        match self {
            Self::DualYm2203 { chip1, .. } => chip1.read_port(offset & 1),
            _ => 0xFF,
        }
    }

    /// Writes secondary FM chip port (only populated for `DualYm2203`).
    pub fn write_secondary(&mut self, offset: u8, data: u8) {
        if let Self::DualYm2203 { chip1, .. } = self {
            chip1.write_port(offset & 1, data);
        }
    }

    /// Returns `true` if the primary FM chip currently asserts its timer IRQ.
    #[must_use]
    pub fn irq(&self) -> bool {
        match self {
            Self::Ym3812 { chip, .. } => chip.irq(),
            Self::Ym2151 { chip, .. } => chip.irq(),
            Self::DualYm2203 { chip0, .. } => chip0.irq(),
        }
    }

    /// Native sample rate in Hz for the FM synthesizer.
    #[must_use]
    pub fn sample_rate_hz(&self) -> f64 {
        match self {
            Self::Ym3812 { chip, clock_hz } => {
                f64::from(*clock_hz) / f64::from(chip.clocks_per_sample())
            }
            Self::Ym2151 { clock_hz, .. } => {
                f64::from(*clock_hz) / f64::from(forge_ym2151::CLOCKS_PER_SAMPLE)
            }
            Self::DualYm2203 { chip0, clock_hz, .. } => {
                f64::from(*clock_hz) / f64::from(chip0.clocks_per_sample())
            }
        }
    }

    /// Steps one native stereo sample.
    pub fn step_sample_stereo(&mut self) -> (i16, i16) {
        match self {
            Self::Ym3812 { chip, .. } => {
                let s = chip.step_sample();
                (s, s)
            }
            Self::Ym2151 { chip, .. } => chip.step_sample(),
            Self::DualYm2203 { chip0, chip1, .. } => {
                let (fm, ssg) = (route(DUAL_OPN, YM2203_FM), route(DUAL_OPN, YM2203_SSG));
                let mixed =
                    half(chip0.step_sample_mixed(fm, ssg) + chip1.step_sample_mixed(fm, ssg));
                (mixed, mixed)
            }
        }
    }

    /// Advances FM timers without synthesizing audio samples.
    pub fn step_timers_only(&mut self, samples: u32) {
        if samples == 0 {
            return;
        }
        match self {
            Self::Ym3812 { chip, .. } => chip.step_timers_only(samples),
            Self::Ym2151 { chip, .. } => chip.step_timers_only(samples),
            Self::DualYm2203 { chip0, chip1, .. } => {
                chip0.step_timers_only(samples);
                chip1.step_timers_only(samples);
            }
        }
    }
}

impl Stateful for SeibuFm {
    fn state(&mut self, io: &mut StateIo) {
        match self {
            Self::Ym3812 { chip, .. } => chip.state(io),
            Self::Ym2151 { chip, .. } => chip.state(io),
            Self::DualYm2203 { chip0, chip1, .. } => {
                chip0.state(io);
                chip1.state(io);
            }
        }
    }
}

/// Optional sample/ADPCM playback hardware attached to [`SeibuSound`].
#[derive(Clone, Debug)]
pub enum SeibuSample {
    /// No ADPCM chip attached.
    None,
    /// Single OKI MSM6295 mapped at `$6000`.
    Oki6295 {
        /// MSM6295 chip instance.
        oki: Oki6295,
        /// Sample ROM backing the MSM6295.
        rom: Vec<u8>,
        /// Input clock in Hz (e.g. `1_000_000` or `1_056_000`).
        clock_hz: u32,
        /// Pin 7 divider selection (`true` = `/132`, `false` = `/165`).
        pin7_high: bool,
    },
    /// Dual Seibu ADPCM channels (`$4005..$4006/$401A` and `$6005..$6006/$601A`).
    DualAdpcm {
        /// Channel 0 and Channel 1 ADPCM controllers.
        ch: [SeibuAdpcm; 2],
    },
}

impl SeibuSample {
    /// Creates an OKI MSM6295 attachment.
    #[must_use]
    pub fn oki6295(rom: Vec<u8>, clock_hz: u32, pin7_high: bool) -> Self {
        let oki = Oki6295::new(pin7_high);
        Self::Oki6295 { oki, rom, clock_hz: clock_hz.max(1), pin7_high }
    }

    /// Creates a dual Seibu MSM5205 ADPCM attachment.
    #[must_use]
    pub fn dual_adpcm(
        rom0: Vec<u8>,
        rom1: Vec<u8>,
        clock_hz: u32,
        prescaler_code: u8,
        decrypt: bool,
    ) -> Self {
        Self::DualAdpcm {
            ch: [
                SeibuAdpcm::new(rom0, clock_hz, prescaler_code, decrypt),
                SeibuAdpcm::new(rom1, clock_hz, prescaler_code, decrypt),
            ],
        }
    }

    /// Resets the attached sample hardware.
    pub fn reset(&mut self) {
        match self {
            Self::None => {}
            Self::Oki6295 { oki, pin7_high, .. } => {
                oki.reset();
                oki.set_pin7(*pin7_high);
            }
            Self::DualAdpcm { ch } => {
                ch[0].reset();
                ch[1].reset();
            }
        }
    }

    /// Native sample rate in Hz (or `0.0` when `None`).
    #[must_use]
    pub fn sample_rate_hz(&self) -> f64 {
        match self {
            Self::None => 0.0,
            Self::Oki6295 { clock_hz, pin7_high, .. } => {
                let div = if *pin7_high {
                    forge_oki6295::DIVIDER_PIN7_HIGH
                } else {
                    forge_oki6295::DIVIDER_PIN7_LOW
                };
                f64::from(*clock_hz) / f64::from(div)
            }
            Self::DualAdpcm { ch } => ch[0].sample_rate_hz(),
        }
    }

    /// Steps one native mono sample.
    pub fn step_sample(&mut self) -> i16 {
        match self {
            Self::None => 0,
            Self::Oki6295 { oki, rom, .. } => oki.step_sample(rom),
            Self::DualAdpcm { ch } => {
                let s0 = i32::from(ch[0].step_vck());
                let s1 = i32::from(ch[1].step_vck());
                ((s0 + s1) >> 1).clamp(-32768, 32767) as i16
            }
        }
    }
}

impl Stateful for SeibuSample {
    fn state(&mut self, io: &mut StateIo) {
        match self {
            Self::None => {}
            Self::Oki6295 { oki, .. } => oki.state(io),
            Self::DualAdpcm { ch } => {
                ch[0].state(io);
                ch[1].state(io);
            }
        }
    }
}

/// Complete Seibu Sound System v1.02 subsystem (Z80 + YM3931 + optional SEI80BU + FM + ADPCM/OKI).
#[derive(Clone)]
pub struct SeibuSound {
    /// Sound Z80 CPU.
    pub cpu: Z80Cpu,
    /// Sound Z80 clock in Hz (typically `3_579_545`).
    pub z80_clock_hz: u32,
    /// Raw sound ROM (full region: `0x0000..0xFFFF` or `0x0000..0x1FFFF` for banked sets).
    rom: Vec<u8>,
    /// Optional pre-decrypted `SEI80BU` ROM covering `0x0000..0x2000`.
    sei80bu: Option<Sei80buRom>,
    /// When `true`, also applies `SEI80BU` decryption to banked ROM at `0x8000..=0xFFFF` (`dynduke`).
    full_sei80bu: bool,
    /// 2 KiB sound Z80 work RAM (`0x2000..=0x27FF`).
    ram: [u8; 0x800],
    /// Selected 32 KiB upper ROM bank (`0x8000..=0xFFFF`).
    rom_bank: u8,
    /// Main-to-sub latch bytes (`main_w(0..=1)` -> `soundlatch_r(0..=1)`).
    main2sub: [u8; 2],
    /// Sub-to-main latch bytes (`main_data_w(0..=1)` -> `main_r(2..=3)`).
    sub2main: [u8; 2],
    /// Pending flag read by main CPU at offset 5.
    main2sub_pending: bool,
    /// Pending flag read by sound Z80 at `$4012`.
    sub2main_pending: bool,
    /// FM timer IRQ (`RST 10h`, `0xD7`) currently asserted.
    rst10_irq: bool,
    /// Main CPU command IRQ (`RST 18h`, `0xDF`) currently asserted.
    rst18_irq: bool,
    /// `RST 10h` currently being serviced (cleared by `$4002`).
    rst10_service: bool,
    /// `RST 18h` currently being serviced (cleared by `$4001`/`$4003`).
    rst18_service: bool,
    /// Whether coin inputs at `$4013` are active-low (`SEIBU_COIN_INPUTS_INVERT`).
    coin_active_low: bool,
    /// Current coin byte presented on `$4013`.
    coin_byte: u8,
    /// Coin impulse shapers for slots 1 and 2.
    coin1_impulse: CoinImpulse,
    coin2_impulse: CoinImpulse,
    /// FM synthesizer.
    pub fm: SeibuFm,
    /// Optional OKI6295 / Seibu ADPCM sample playback hardware.
    pub sample: SeibuSample,
    /// Fractional FM sample accumulator (in Z80 cycles scaled by sample rate).
    fm_accum: f64,
    /// Fractional ADPCM/OKI sample accumulator.
    smp_accum: f64,
    /// Scratch buffer for native-rate FM stereo samples within a frame.
    fm_buf: Vec<i16>,
    /// Scratch buffer for native-rate sample/ADPCM mono samples within a frame.
    smp_buf: Vec<i16>,
}

impl SeibuSound {
    /// Creates a new Seibu Sound System subsystem.
    #[must_use]
    pub fn new(
        z80_clock_hz: u32,
        rom: Vec<u8>,
        encrypted_sei80bu: bool,
        coin_active_low: bool,
        fm: SeibuFm,
        sample: SeibuSample,
    ) -> Self {
        let sei80bu = if encrypted_sei80bu { Some(Sei80buRom::new(&rom, 0x2000)) } else { None };
        let mut s = Self {
            cpu: crate::z80::power_on(),
            z80_clock_hz: z80_clock_hz.max(1),
            rom,
            sei80bu,
            full_sei80bu: false,
            ram: [0; 0x800],
            rom_bank: 0,
            main2sub: [0; 2],
            sub2main: [0; 2],
            main2sub_pending: false,
            sub2main_pending: false,
            rst10_irq: false,
            rst18_irq: false,
            rst10_service: false,
            rst18_service: false,
            coin_active_low,
            coin_byte: if coin_active_low { 0xFF } else { 0x00 },
            coin1_impulse: CoinImpulse::default(),
            coin2_impulse: CoinImpulse::default(),
            fm,
            sample,
            fm_accum: 0.0,
            smp_accum: 0.0,
            fm_buf: Vec::with_capacity(2048),
            smp_buf: Vec::with_capacity(1024),
        };
        s.reset();
        s
    }

    /// Enables `SEI80BU` decryption on the upper banked ROM window (`0x8000..=0xFFFF`) as well
    /// as the lower 8 KiB window (used by *Dynamite Duke*).
    pub fn set_full_sei80bu(&mut self, enabled: bool) {
        self.full_sei80bu = enabled;
    }

    /// Resets the Z80, YM3931 latches/IRQs, FM chip, and sample hardware.
    pub fn reset(&mut self) {
        self.cpu.reset();
        self.ram.fill(0);
        self.rom_bank = 0;
        self.main2sub = [0; 2];
        self.sub2main = [0; 2];
        self.main2sub_pending = false;
        self.sub2main_pending = false;
        self.rst10_irq = false;
        self.rst18_irq = false;
        self.rst10_service = false;
        self.rst18_service = false;
        self.coin_byte = if self.coin_active_low { 0xFF } else { 0x00 };
        self.coin1_impulse.reset();
        self.coin2_impulse.reset();
        self.fm.reset();
        self.sample.reset();
        self.fm_accum = 0.0;
        self.smp_accum = 0.0;
        self.fm_buf.clear();
        self.smp_buf.clear();
    }

    /// Updates the coin inputs (slot 1 and slot 2) for the current frame using a 4-frame impulse.
    pub fn set_coins(&mut self, coin1: bool, coin2: bool) {
        let c1 = self.coin1_impulse.update(coin1, 4);
        let c2 = self.coin2_impulse.update(coin2, 4);
        let active = u8::from(c1) | (u8::from(c2) << 1);
        self.coin_byte = if self.coin_active_low { !active } else { active };
    }

    /// Overrides the raw `$4013` coin port byte directly (for boards with non-standard coin bits).
    pub fn set_raw_coin_port(&mut self, value: u8) {
        self.coin_byte = value;
    }

    /// Main CPU read from Seibu Sound System YM3931 register `offset` (`0..=7`).
    #[must_use]
    pub fn main_r(&self, offset: u8) -> u8 {
        match offset & 7 {
            2 => self.sub2main[0],
            3 => self.sub2main[1],
            5 => u8::from(self.main2sub_pending),
            _ => 0xFF,
        }
    }

    /// Main CPU write to Seibu Sound System YM3931 register `offset` (`0..=7`).
    pub fn main_w(&mut self, offset: u8, data: u8) {
        match offset & 7 {
            0 => self.main2sub[0] = data,
            1 => self.main2sub[1] = data,
            4 => self.rst18_irq = true,
            2 | 6 => {
                self.sub2main_pending = false;
                self.main2sub_pending = true;
            }
            _ => {}
        }
    }

    /// Begins a new audio frame, clearing per-frame native sample buffers.
    pub fn begin_frame(&mut self) {
        self.fm_buf.clear();
        self.smp_buf.clear();
    }

    /// Advances the sound Z80 and audio chips by `z80_cycles` T-states.
    pub fn step_cycles(&mut self, z80_cycles: u32, render_audio: bool) {
        if z80_cycles == 0 {
            return;
        }
        let target = self.cpu.cycles().saturating_add(u64::from(z80_cycles));
        let mut cpu = std::mem::take(&mut self.cpu);
        cpu.run(self, target);
        self.cpu = cpu;

        let dt = f64::from(z80_cycles) / f64::from(self.z80_clock_hz);
        self.fm_accum += dt * self.fm.sample_rate_hz();
        let fm_steps = self.fm_accum as u32;
        self.fm_accum -= f64::from(fm_steps);
        if fm_steps > 0 {
            if render_audio {
                for _ in 0..fm_steps {
                    let (l, r) = self.fm.step_sample_stereo();
                    self.fm_buf.push(l);
                    self.fm_buf.push(r);
                }
            } else {
                self.fm.step_timers_only(fm_steps);
            }
            self.rst10_irq = self.fm.irq();
        }

        let smp_rate = self.sample.sample_rate_hz();
        if smp_rate > 0.0 {
            self.smp_accum += dt * smp_rate;
            let smp_steps = self.smp_accum as u32;
            self.smp_accum -= f64::from(smp_steps);
            if smp_steps > 0 {
                for _ in 0..smp_steps {
                    let s = self.sample.step_sample();
                    if render_audio {
                        self.smp_buf.push(s);
                    }
                }
            }
        }
    }

    /// Mixes the current frame's FM and sample audio into `mixer` with balanced gains.
    pub fn mix_into(&self, mixer: &mut AudioMixer, fm_route: f64, sample_route: f64) {
        if !self.fm_buf.is_empty() {
            match self.fm {
                SeibuFm::Ym3812 { .. } => {
                    mixer.mix_resampled_stereo(&self.fm_buf, route(fm_route, OPL));
                }
                SeibuFm::Ym2151 { .. } => {
                    mixer.mix_resampled_sum(&self.fm_buf, route(fm_route, YM2151));
                }
                SeibuFm::DualYm2203 { .. } => {
                    let gain = route(fm_route / DUAL_OPN, f64::from(DOUBLE) / 256.0);
                    mixer.mix_resampled_stereo(&self.fm_buf, gain);
                }
            }
        }
        if !self.smp_buf.is_empty() {
            let scale = match self.sample {
                SeibuSample::None | SeibuSample::Oki6295 { .. } => MSM6295,
                // The two channels' mean.
                SeibuSample::DualAdpcm { .. } => MSM5205 * 2.0,
            };
            mixer.mix_resampled_mono(&self.smp_buf, route(sample_route, scale));
        }
    }

    #[inline]
    fn read_banked_rom(&self, addr: u16) -> u8 {
        let off = usize::from(addr & 0x7FFF);
        if self.rom.len() > 0x10000 {
            let num_banks = (self.rom.len() - 0x10000) / 0x8000;
            let bank = if num_banks > 0 { usize::from(self.rom_bank & 1) % num_banks } else { 0 };
            let idx = 0x10000 + bank * 0x8000 + off;
            self.rom.get(idx).copied().unwrap_or(0xFF)
        } else {
            let idx = 0x8000 + off;
            self.rom.get(idx).copied().unwrap_or(0xFF)
        }
    }
}

impl Z80Bus for SeibuSound {
    fn fetch(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x1FFF => {
                if let Some(ref enc) = self.sei80bu {
                    enc.opcode_r(address)
                } else {
                    self.rom.get(usize::from(address)).copied().unwrap_or(0xFF)
                }
            }
            0x8000..=0xFFFF => {
                let raw = self.read_banked_rom(address);
                if self.full_sei80bu { sei80bu_decrypt_opcode(address, raw) } else { raw }
            }
            _ => self.read(address, _at),
        }
    }

    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x1FFF => {
                if let Some(ref enc) = self.sei80bu {
                    enc.data_r(address)
                } else {
                    self.rom.get(usize::from(address)).copied().unwrap_or(0xFF)
                }
            }
            0x2000..=0x27FF => self.ram[usize::from(address & 0x07FF)],
            0x4008..=0x4009 => self.fm.read_primary((address & 1) as u8),
            0x4010 => self.main2sub[0],
            0x4011 => self.main2sub[1],
            0x4012 => u8::from(self.sub2main_pending),
            0x4013 => self.coin_byte,
            0x6000 => match self.sample {
                SeibuSample::Oki6295 { ref oki, .. } => oki.read_status(),
                _ => 0xFF,
            },
            0x6008..=0x6009 => self.fm.read_secondary((address & 1) as u8),
            0x8000..=0xFFFF => {
                let raw = self.read_banked_rom(address);
                if self.full_sei80bu { sei80bu_decrypt_data(address, raw) } else { raw }
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0x2000..=0x27FF => self.ram[usize::from(address & 0x07FF)] = value,
            0x4000 => {
                self.main2sub_pending = false;
                self.sub2main_pending = true;
            }
            0x4001 | 0x4003 => {
                self.rst18_service = false;
            }
            0x4002 => {
                self.rst10_service = false;
            }
            0x4005..=0x4006 => {
                if let SeibuSample::DualAdpcm { ref mut ch } = self.sample {
                    ch[0].adr_w((address - 0x4005) as u8, value);
                }
            }
            0x4007 => {
                self.rom_bank = value & 1;
            }
            0x4008..=0x4009 => {
                self.fm.write_primary((address & 1) as u8, value);
                self.rst10_irq = self.fm.irq();
            }
            0x4018 => self.sub2main[0] = value,
            0x4019 => self.sub2main[1] = value,
            0x401A => {
                if let SeibuSample::DualAdpcm { ref mut ch } = self.sample {
                    ch[0].ctl_w(value);
                }
            }
            0x401B => {
                // Coin counters (bits 0..1).
            }
            0x6000 => {
                if let SeibuSample::Oki6295 { ref mut oki, ref rom, .. } = self.sample {
                    oki.write(value, rom);
                }
            }
            0x6005..=0x6006 => {
                if let SeibuSample::DualAdpcm { ref mut ch } = self.sample {
                    ch[1].adr_w((address - 0x6005) as u8, value);
                }
            }
            0x6008..=0x6009 => {
                self.fm.write_secondary((address & 1) as u8, value);
            }
            0x601A => {
                if let SeibuSample::DualAdpcm { ref mut ch } = self.sample {
                    ch[1].ctl_w(value);
                }
            }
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
        (self.rst10_irq && !self.rst10_service) || (self.rst18_irq && !self.rst18_service)
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        if self.rst18_irq && !self.rst18_service {
            self.rst18_service = true;
            self.rst18_irq = false;
            0xDF // RST 18h
        } else if self.rst10_irq && !self.rst10_service {
            self.rst10_service = true;
            0xD7 // RST 10h
        } else {
            0x00
        }
    }
}

impl Stateful for SeibuSound {
    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.ram.state(io);
        self.rom_bank.state(io);
        self.main2sub.state(io);
        self.sub2main.state(io);
        self.main2sub_pending.state(io);
        self.sub2main_pending.state(io);
        self.rst10_irq.state(io);
        self.rst18_irq.state(io);
        self.rst10_service.state(io);
        self.rst18_service.state(io);
        self.coin_byte.state(io);
        self.coin1_impulse.state(io);
        self.coin2_impulse.state(io);
        self.fm.state(io);
        self.sample.state(io);
        self.fm_accum.state(io);
        self.smp_accum.state(io);
    }
}
