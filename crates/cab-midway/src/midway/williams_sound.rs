//! Shared Williams / Midway MC6809E sound boards (CVSD, NARC dual-6809, and ADPCM).
//!
//! Hardware model based on MAME `shared/williamssound.h` and `shared/williamssound.cpp`
//! (BSD-3-Clause; Aaron Giles).
//!
//! Supported boards:
//! - [`WilliamsSoundKind::Cvsd`]: Single MC6809E @ 2 MHz + MC6821 PIA + YM2151 + HC55516 CVSD +
//!   MC1408 8-bit DAC (used on Y-Unit early titles: Smash TV, High Impact, Super High Impact,
//!   Strike Force, Trog, Y-Unit Test).
//! - [`WilliamsSoundKind::Narc`]: Dual MC6809E @ 2 MHz (master + slave) + YM2151 + HC55516 CVSD +
//!   dual AD7224 8-bit DACs (used on Z-Unit: Narc).
//! - [`WilliamsSoundKind::Adpcm`]: Single MC6809E @ 2 MHz + YM2151 + OKI MSM6295 (1 MHz, Pin 7
//!   High, banked 256 KiB ROM window) + AD7524 8-bit DAC (used on Y-Unit late titles:
//!   Terminator 2, Mortal Kombat, Total Carnage; and T-Unit: MK1, NBA Jam, NBA Jam TE, Judge
//!   Dredd).

#![forbid(unsafe_code)]

use cab_sched::AudioMixer;
use cab_sched::levels::{DAC, HC55516, MSM6295, YM2151, route};
use forge_hc55516::Hc55516;
use forge_m6809::{Bus as M6809Bus, Cpu as M6809};
use forge_oki6295::Oki6295;
use forge_state::{StateIo, Stateful, state_enum};
use forge_ym2151::Ym2151;

/// Williams 6809E CPU E-clock frequency (`8 MHz / 4 = 2.0 MHz`).
pub const SOUND_CPU_HZ: u64 = 2_000_000;

/// YM2151 master clock frequency (`3.579545 MHz`).
pub const YM2151_CLOCK_HZ: u64 = 3_579_545;

/// YM2151 native sample rate (`3,579,545 / 64 = 55,930.39 Hz`).
const YM2151_DIV: u64 = 64;

/// ADPCM board OKI MSM6295 master clock (`8 MHz / 8 = 1.0 MHz`, Pin 7 High -> divide by 132).
const OKI_CLOCK_HZ: u64 = 1_000_000;
const OKI_DIV: u64 = 132;

/// Williams 6809 sound board variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WilliamsSoundKind {
    /// Single 6809 + MC6821 PIA + YM2151 + HC55516 CVSD + 8-bit DAC.
    Cvsd,
    /// Dual 6809 (master + slave) + YM2151 + HC55516 CVSD + dual 8-bit DACs.
    Narc,
    /// Single 6809 + YM2151 + OKI MSM6295 ADPCM + 8-bit DAC.
    Adpcm,
}

state_enum!(WilliamsSoundKind { Cvsd, Narc, Adpcm });

/// Minimal MC6821 PIA used on the Williams CVSD sound board.
#[derive(Clone, Debug, Default)]
struct Pia6821 {
    ora: u8,
    ddra: u8,
    cra: u8,
    orb: u8,
    ddrb: u8,
    crb: u8,
    in_b: u8,
    ca1: bool,
    cb1: bool,
    cb2_in: bool,
    ca2_out: bool,
}

impl Pia6821 {
    fn reset(&mut self) {
        self.ora = 0;
        self.ddra = 0;
        self.cra = 0;
        self.orb = 0;
        self.ddrb = 0;
        self.crb = 0;
        self.in_b = 0;
        self.ca1 = true;
        self.cb1 = false;
        self.cb2_in = false;
        self.ca2_out = true;
    }

    #[inline]
    fn irqa(&self) -> bool {
        let f1 = (self.cra & 0x80) != 0 && (self.cra & 0x01) != 0;
        let f2 = (self.cra & 0x40) != 0 && (self.cra & 0x20) == 0 && (self.cra & 0x08) != 0;
        f1 || f2
    }

    #[inline]
    fn irqb(&self) -> bool {
        let f1 = (self.crb & 0x80) != 0 && (self.crb & 0x01) != 0;
        let f2 = (self.crb & 0x40) != 0 && (self.crb & 0x20) == 0 && (self.crb & 0x08) != 0;
        f1 || f2
    }

    fn set_ca1(&mut self, level: bool) {
        let rising = level && !self.ca1;
        let falling = !level && self.ca1;
        self.ca1 = level;
        let trig = if (self.cra & 0x02) != 0 { rising } else { falling };
        if trig {
            self.cra |= 0x80;
        }
    }

    fn set_cb1(&mut self, level: bool) {
        let rising = level && !self.cb1;
        let falling = !level && self.cb1;
        self.cb1 = level;
        let trig = if (self.crb & 0x02) != 0 { rising } else { falling };
        if trig {
            self.crb |= 0x80;
        }
    }

    fn set_cb2(&mut self, level: bool) {
        let rising = level && !self.cb2_in;
        let falling = !level && self.cb2_in;
        self.cb2_in = level;
        if (self.crb & 0x20) == 0 {
            let trig = if (self.crb & 0x10) != 0 { rising } else { falling };
            if trig {
                self.crb |= 0x40;
            }
        }
    }

    fn read(&mut self, reg: u8) -> u8 {
        match reg & 3 {
            0 => {
                if (self.cra & 0x04) != 0 {
                    self.cra &= 0x3F;
                    self.ora & self.ddra
                } else {
                    self.ddra
                }
            }
            1 => self.cra,
            2 => {
                if (self.crb & 0x04) != 0 {
                    self.crb &= 0x3F;
                    (self.orb & self.ddrb) | (self.in_b & !self.ddrb)
                } else {
                    self.ddrb
                }
            }
            _ => self.crb,
        }
    }

    /// Writes PIA register and returns `(dac_a_write, talkback_b_write, ym_reset_low)`.
    fn write(&mut self, reg: u8, val: u8) -> (Option<u8>, Option<u8>, bool) {
        let mut dac = None;
        let mut tb = None;
        let mut ym_reset = false;
        match reg & 3 {
            0 => {
                if (self.cra & 0x04) != 0 {
                    self.ora = val;
                    dac = Some(self.ora & self.ddra);
                } else {
                    self.ddra = val;
                }
            }
            1 => {
                self.cra = (self.cra & 0xC0) | (val & 0x3F);
                let ca2_mode = (self.cra >> 3) & 7;
                if ca2_mode == 6 {
                    self.ca2_out = false;
                    ym_reset = true;
                } else if ca2_mode == 7 {
                    self.ca2_out = true;
                }
            }
            2 => {
                if (self.crb & 0x04) != 0 {
                    self.orb = val;
                    if self.ddrb != 0 {
                        tb = Some(self.orb & self.ddrb);
                    }
                } else {
                    self.ddrb = val;
                }
            }
            _ => {
                self.crb = (self.crb & 0xC0) | (val & 0x3F);
            }
        }
        (dac, tb, ym_reset)
    }
}

impl Stateful for Pia6821 {
    fn state(&mut self, io: &mut StateIo) {
        self.ora.state(io);
        self.ddra.state(io);
        self.cra.state(io);
        self.orb.state(io);
        self.ddrb.state(io);
        self.crb.state(io);
        self.in_b.state(io);
        self.ca1.state(io);
        self.cb1.state(io);
        self.cb2_in.state(io);
        self.ca2_out.state(io);
    }
}

/// Inner memory/IO state split from the MC6809 CPU instances so bus borrows stay clean.
#[derive(Clone, Debug)]
struct SoundHw {
    kind: WilliamsSoundKind,
    ram0: Vec<u8>,
    ram1: Vec<u8>,
    rom0: Vec<u8>,
    rom1: Vec<u8>,
    oki_rom: Vec<u8>,
    oki_window: Vec<u8>,
    bank0: u8,
    bank1: u8,
    oki_bank: u8,
    pia: Pia6821,
    ym: Ym2151,
    cvsd: Hc55516,
    oki: Oki6295,
    latch: u8,
    latch2: u8,
    talkback: u8,
    audio_sync: u8,
    sync_clear_cycles: [i32; 2],
    sound_int_state: u8,
    irq_clear_cycles: i32,
    dac1: i16,
    dac2: i16,
    cpu0_irq: bool,
    cpu0_firq: bool,
    cpu0_nmi: bool,
    cpu1_firq: bool,
    hidden_ram_start: Option<u16>,
    hidden_ram_init_bank0: bool,
    hidden_ram: Vec<u8>,
}

impl SoundHw {
    fn new(kind: WilliamsSoundKind, rom0: Vec<u8>, rom1: Vec<u8>, oki_rom: Vec<u8>) -> Self {
        let ram0_len = if kind == WilliamsSoundKind::Cvsd { 0x0800 } else { 0x2000 };
        let ram1_len = if kind == WilliamsSoundKind::Narc { 0x2000 } else { 0 };
        let oki_window =
            if kind == WilliamsSoundKind::Adpcm { vec![0; 0x4_0000] } else { Vec::new() };
        let mut hw = Self {
            kind,
            ram0: vec![0; ram0_len],
            ram1: vec![0; ram1_len],
            rom0,
            rom1,
            oki_rom,
            oki_window,
            bank0: 0,
            bank1: 0,
            oki_bank: 0,
            pia: Pia6821::default(),
            ym: Ym2151::new(),
            cvsd: Hc55516::new(),
            oki: Oki6295::new(true),
            latch: 0,
            latch2: 0,
            talkback: 0,
            audio_sync: 0,
            sync_clear_cycles: [0; 2],
            sound_int_state: 0,
            irq_clear_cycles: 0,
            dac1: 0,
            dac2: 0,
            cpu0_irq: false,
            cpu0_firq: false,
            cpu0_nmi: false,
            cpu1_firq: false,
            hidden_ram_start: None,
            hidden_ram_init_bank0: false,
            hidden_ram: Vec::new(),
        };
        hw.rebuild_oki_window();
        hw
    }

    fn reset_hw(&mut self) {
        self.ram0.fill(0);
        self.ram1.fill(0);
        self.init_hidden_ram();
        self.bank0 = 0;
        self.bank1 = 0;
        self.oki_bank = 0;
        self.pia.reset();
        self.ym.reset();
        self.cvsd.reset();
        self.oki.reset();
        self.latch = 0;
        self.latch2 = 0;
        self.talkback = 0;
        self.audio_sync = 0;
        self.sync_clear_cycles = [0; 2];
        self.sound_int_state = 0;
        self.irq_clear_cycles = 0;
        self.dac1 = 0;
        self.dac2 = 0;
        self.cpu0_irq = false;
        self.cpu0_firq = false;
        self.cpu0_nmi = false;
        self.cpu1_firq = false;
        self.rebuild_oki_window();
    }

    fn init_hidden_ram(&mut self) {
        if self.hidden_ram.is_empty() {
            return;
        }
        if self.hidden_ram_init_bank0
            && let Some(start) = self.hidden_ram_start
        {
            let off = 0x1_0000 + usize::from(start.saturating_sub(0x8000));
            copy_rom_slice(&self.rom0, off, &mut self.hidden_ram);
            return;
        }
        self.hidden_ram.fill(0);
    }

    fn rebuild_oki_window(&mut self) {
        if self.kind != WilliamsSoundKind::Adpcm {
            return;
        }
        const BANK_OFFSETS: [usize; 8] =
            [0x4_0000, 0x4_0000, 0x2_0000, 0x0_0000, 0xE_0000, 0xC_0000, 0xA_0000, 0x8_0000];
        if self.oki_window.len() != 0x4_0000 {
            self.oki_window.resize(0x4_0000, 0);
        }
        // Lower 128 KiB: banked.
        let lo_off = BANK_OFFSETS[usize::from(self.oki_bank & 7)];
        copy_rom_slice(&self.oki_rom, lo_off, &mut self.oki_window[0x0_0000..0x2_0000]);
        // Upper 128 KiB: fixed at 0x60000.
        copy_rom_slice(&self.oki_rom, 0x6_0000, &mut self.oki_window[0x2_0000..0x4_0000]);
    }

    #[inline]
    fn rom0_byte(&self, off: usize) -> u8 {
        self.rom0.get(off).copied().unwrap_or(0xFF)
    }

    #[inline]
    fn rom1_byte(&self, off: usize) -> u8 {
        self.rom1.get(off).copied().unwrap_or(0xFF)
    }

    fn update_ym_irq(&mut self) {
        let ym_irq = self.ym.irq();
        match self.kind {
            WilliamsSoundKind::Cvsd => {
                self.pia.set_ca1(!ym_irq);
                self.cpu0_firq = self.pia.irqa();
                self.cpu0_nmi = self.pia.irqb();
            }
            WilliamsSoundKind::Narc | WilliamsSoundKind::Adpcm => {
                self.cpu0_firq = ym_irq;
            }
        }
    }
}

#[inline]
fn copy_rom_slice(src: &[u8], off: usize, dst: &mut [u8]) {
    if off < src.len() {
        let avail = (src.len() - off).min(dst.len());
        dst[..avail].copy_from_slice(&src[off..off + avail]);
        if avail < dst.len() {
            dst[avail..].fill(0xFF);
        }
    } else {
        dst.fill(0xFF);
    }
}

/// Bus adapter for the primary (or sole) MC6809E CPU.
struct MasterBus<'a>(&'a mut SoundHw);

impl M6809Bus for MasterBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        let hw = &mut *self.0;
        if let Some(start) = hw.hidden_ram_start {
            let len = hw.hidden_ram.len();
            // What lies over the small boards' ROM is in its bank 0 alone.
            let there = !hw.hidden_ram_init_bank0 || hw.bank0 & 0x0F == 0;
            if there && len > 0 && addr >= start {
                let idx = usize::from(addr - start);
                if idx < len {
                    return hw.hidden_ram[idx];
                }
            }
        }
        match hw.kind {
            WilliamsSoundKind::Cvsd => match addr {
                0x0000..=0x1FFF => hw.ram0[usize::from(addr & 0x07FF)],
                0x2000..=0x3FFF => hw.ym.read_port((addr & 1) as u8),
                0x4000..=0x5FFF => {
                    let v = hw.pia.read((addr & 3) as u8);
                    hw.cpu0_firq = hw.pia.irqa();
                    hw.cpu0_nmi = hw.pia.irqb();
                    v
                }
                0x8000..=0xFFFF => {
                    let b = usize::from(hw.bank0 & 0x0F);
                    let base = 0x1_0000 + 0x8000 * ((b >> 2) & 3) + 0x2_0000 * (b & 3);
                    hw.rom0_byte(base + usize::from(addr - 0x8000))
                }
                _ => 0xFF,
            },
            WilliamsSoundKind::Narc => match addr {
                0x0000..=0x1FFF => hw.ram0[usize::from(addr)],
                0x2000..=0x23FF => hw.ym.read_port((addr & 1) as u8),
                0x3400..=0x37FF => {
                    hw.cpu0_irq = false;
                    hw.sound_int_state = 0;
                    hw.latch
                }
                0x4000..=0xBFFF => {
                    let b = usize::from(hw.bank0 & 0x0F);
                    let base = 0x1_0000
                        + 0x8000 * (b & 1)
                        + 0x1_0000 * ((b >> 3) & 1)
                        + 0x2_0000 * ((b >> 1) & 3);
                    hw.rom0_byte(base + usize::from(addr - 0x4000))
                }
                0xC000..=0xFFFF => {
                    let base = 0x1_0000 + 0x4000 + 0x8000 + 0x1_0000 + 0x2_0000 * 3;
                    hw.rom0_byte(base + usize::from(addr - 0xC000))
                }
                _ => 0xFF,
            },
            WilliamsSoundKind::Adpcm => match addr {
                0x0000..=0x1FFF => hw.ram0[usize::from(addr)],
                0x2400..=0x27FF => hw.ym.read_port((addr & 1) as u8),
                0x2C00..=0x2FFF => hw.oki.read_status(),
                0x3000..=0x33FF => {
                    hw.cpu0_irq = false;
                    // Delay clearing external IRQ line by ~10 usec (20 E-cycles) for self-test.
                    hw.irq_clear_cycles = 20;
                    hw.latch
                }
                0x4000..=0xBFFF => {
                    let base = 0x1_0000 + 0x8000 * usize::from(hw.bank0 & 7);
                    hw.rom0_byte(base + usize::from(addr - 0x4000))
                }
                0xC000..=0xFFFF => {
                    let base = 0x1_0000 + 0x4000 + 7 * 0x8000;
                    hw.rom0_byte(base + usize::from(addr - 0xC000))
                }
                _ => 0xFF,
            },
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        let hw = &mut *self.0;
        if let Some(start) = hw.hidden_ram_start {
            let len = hw.hidden_ram.len();
            if len > 0 && addr >= start {
                let idx = usize::from(addr - start);
                if idx < len {
                    hw.hidden_ram[idx] = val;
                    return;
                }
            }
        }
        match hw.kind {
            WilliamsSoundKind::Cvsd => match addr {
                0x0000..=0x1FFF => hw.ram0[usize::from(addr & 0x07FF)] = val,
                0x2000..=0x3FFF => {
                    hw.ym.write_port((addr & 1) as u8, val);
                    hw.update_ym_irq();
                }
                0x4000..=0x5FFF => {
                    let (dac, tb, ym_reset) = hw.pia.write((addr & 3) as u8, val);
                    if let Some(d) = dac {
                        hw.dac1 = ((i32::from(d) - 128) << 8) as i16;
                    }
                    if let Some(t) = tb {
                        hw.talkback = t;
                    }
                    if ym_reset {
                        hw.ym.reset();
                    }
                    hw.update_ym_irq();
                }
                0x6000..=0x67FF => {
                    let _ = hw.cvsd.set_clock(false);
                    hw.cvsd.set_digit((val & 1) != 0);
                }
                0x6800..=0x6FFF => {
                    let _ = hw.cvsd.set_clock(true);
                }
                0x7800..=0x7FFF => {
                    hw.bank0 = val & 0x0F;
                }
                _ => {}
            },
            WilliamsSoundKind::Narc => match addr {
                0x0000..=0x1FFF => hw.ram0[usize::from(addr)] = val,
                0x2000..=0x23FF => {
                    hw.ym.write_port((addr & 1) as u8, val);
                    hw.update_ym_irq();
                }
                0x2800..=0x2BFF => hw.talkback = val,
                0x2C00..=0x2FFF => {
                    hw.latch2 = val;
                    hw.cpu1_firq = true;
                }
                0x3000..=0x33FF => hw.dac1 = ((i32::from(val) - 128) << 8) as i16,
                0x3800..=0x3BFF => hw.bank0 = val & 0x0F,
                0x3C00..=0x3FFF => {
                    hw.audio_sync |= 0x01;
                    // 74LS123 RC pulse (~81 ms = 162,000 E-cycles).
                    hw.sync_clear_cycles[0] = 162_000;
                }
                _ => {}
            },
            WilliamsSoundKind::Adpcm => match addr {
                0x0000..=0x1FFF => hw.ram0[usize::from(addr)] = val,
                0x2000..=0x23FF => hw.bank0 = val & 7,
                0x2400..=0x27FF => {
                    hw.ym.write_port((addr & 1) as u8, val);
                    hw.update_ym_irq();
                }
                0x2800..=0x2BFF => hw.dac1 = ((i32::from(val) - 128) << 8) as i16,
                0x2C00..=0x2FFF => hw.oki.write(val, &hw.oki_window),
                0x3400..=0x37FF => {
                    let nb = val & 7;
                    if nb != hw.oki_bank {
                        hw.oki_bank = nb;
                        hw.rebuild_oki_window();
                    }
                }
                0x3C00..=0x3FFF => hw.talkback = val,
                _ => {}
            },
        }
    }
}

/// Bus adapter for the NARC slave MC6809E CPU.
struct SlaveBus<'a>(&'a mut SoundHw);

impl M6809Bus for SlaveBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        let hw = &mut *self.0;
        match addr {
            0x0000..=0x1FFF => hw.ram1[usize::from(addr)],
            0x3400..=0x37FF => {
                hw.cpu1_firq = false;
                hw.latch2
            }
            0x4000..=0xBFFF => {
                let b = usize::from(hw.bank1 & 0x0F);
                let base = 0x1_0000
                    + 0x8000 * (b & 1)
                    + 0x1_0000 * ((b >> 3) & 1)
                    + 0x2_0000 * ((b >> 1) & 3);
                hw.rom1_byte(base + usize::from(addr - 0x4000))
            }
            0xC000..=0xFFFF => {
                let base = 0x1_0000 + 0x4000 + 0x8000 + 0x1_0000 + 0x2_0000 * 3;
                hw.rom1_byte(base + usize::from(addr - 0xC000))
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        let hw = &mut *self.0;
        match addr {
            0x0000..=0x1FFF => hw.ram1[usize::from(addr)] = val,
            0x2000..=0x23FF => {
                let _ = hw.cvsd.set_clock(true);
            }
            0x2400..=0x27FF => {
                let _ = hw.cvsd.set_clock(false);
                hw.cvsd.set_digit((val & 1) != 0);
            }
            0x3000..=0x33FF => hw.dac2 = ((i32::from(val) - 128) << 8) as i16,
            0x3800..=0x3BFF => hw.bank1 = val & 0x0F,
            0x3C00..=0x3FFF => {
                hw.audio_sync |= 0x02;
                hw.sync_clear_cycles[1] = 162_000;
            }
            _ => {}
        }
    }
}

/// Complete Williams / Midway MC6809E sound board subsystem.
#[derive(Clone, Debug)]
pub struct WilliamsSound {
    cpu0: M6809,
    cpu1: Option<M6809>,
    hw: SoundHw,
    in_reset: bool,
    cpu0_rem: i64,
    cpu1_rem: i64,
    ym_acc: u64,
    oki_acc: u64,
    ym_buf: Vec<i16>,
    oki_buf: Vec<i16>,
    dac_buf: Vec<i16>,
    cvsd_buf: Vec<i16>,
    dac_hp_prev_x: f32,
    dac_hp_prev_y: f32,
}

impl WilliamsSound {
    /// Creates a new Williams sound board of type `kind`.
    ///
    /// - `rom0`: primary 6809 ROM region (layout matching MAME `cvsd:cpu`, `narc:cpu0`, `adpcm:cpu`).
    /// - `rom1`: slave 6809 ROM region for [`WilliamsSoundKind::Narc`] (empty otherwise).
    /// - `oki_rom`: ADPCM sample ROM region for [`WilliamsSoundKind::Adpcm`] (empty otherwise).
    #[must_use]
    pub fn new(kind: WilliamsSoundKind, rom0: Vec<u8>, rom1: Vec<u8>, oki_rom: Vec<u8>) -> Self {
        let cpu1 = if kind == WilliamsSoundKind::Narc { Some(M6809::new()) } else { None };
        let mut snd = Self {
            cpu0: M6809::new(),
            cpu1,
            hw: SoundHw::new(kind, rom0, rom1, oki_rom),
            in_reset: false,
            cpu0_rem: 0,
            cpu1_rem: 0,
            ym_acc: 0,
            oki_acc: 0,
            ym_buf: Vec::with_capacity(2048),
            oki_buf: Vec::with_capacity(512),
            dac_buf: Vec::with_capacity(1024),
            cvsd_buf: Vec::with_capacity(1024),
            dac_hp_prev_x: 0.0,
            dac_hp_prev_y: 0.0,
        };
        snd.reset();
        snd
    }

    /// Installs a hidden RAM overlay at `start..=end` in the master 6809 address space
    /// (used by Williams Y/Z/T-Unit sound-chip copy protection).
    ///
    /// When `init_from_rom0_bank0` is `true` (CVSD small boards), the overlay is pre-populated
    /// from `rom0` bank 0 on installation and reset, matching MAME `midyunit` `SOUND_CVSD_SMALL`.
    pub fn set_hidden_ram(&mut self, start: u16, end: u16, init_from_rom0_bank0: bool) {
        let len = usize::from(end.saturating_sub(start)) + 1;
        self.hw.hidden_ram_start = Some(start);
        self.hw.hidden_ram_init_bank0 = init_from_rom0_bank0;
        self.hw.hidden_ram = vec![0; len];
        self.hw.init_hidden_ram();
    }

    /// Performs a full power-on reset of the sound board.
    pub fn reset(&mut self) {
        self.hw.reset_hw();
        self.in_reset = false;
        self.cpu0_rem = 0;
        self.cpu1_rem = 0;
        self.ym_acc = 0;
        self.oki_acc = 0;
        self.dac_hp_prev_x = 0.0;
        self.dac_hp_prev_y = 0.0;
        let mut bus0 = MasterBus(&mut self.hw);
        self.cpu0.reset(&mut bus0);
        if let Some(cpu1) = &mut self.cpu1 {
            let mut bus1 = SlaveBus(&mut self.hw);
            cpu1.reset(&mut bus1);
        }
    }

    /// Drives the hardware reset line (`true` = assert reset / halt CPU, `false` = release).
    pub fn reset_write(&mut self, assert_reset: bool) {
        if assert_reset {
            self.in_reset = true;
            self.hw.bank0 = 0;
            self.hw.bank1 = 0;
            self.hw.sound_int_state = 0;
            self.hw.cpu0_irq = false;
            self.hw.cpu0_firq = false;
            self.hw.cpu0_nmi = false;
            self.hw.cpu1_firq = false;
            self.cpu0.set_irq(false);
            self.cpu0.set_firq(false);
            self.cpu0.set_nmi(false);
            if let Some(cpu1) = &mut self.cpu1 {
                cpu1.set_irq(false);
                cpu1.set_firq(false);
                cpu1.set_nmi(false);
            }
        } else if self.in_reset {
            self.in_reset = false;
            let mut bus0 = MasterBus(&mut self.hw);
            self.cpu0.reset(&mut bus0);
            if let Some(cpu1) = &mut self.cpu1 {
                let mut bus1 = SlaveBus(&mut self.hw);
                cpu1.reset(&mut bus1);
            }
        }
    }

    /// Writes a 10-bit command word from the main CPU to the sound board.
    pub fn write(&mut self, data: u16) {
        match self.hw.kind {
            WilliamsSoundKind::Cvsd => {
                self.hw.pia.in_b = (data & 0xFF) as u8;
                self.hw.pia.set_cb1((data & 0x100) != 0);
                self.hw.pia.set_cb2((data & 0x200) != 0);
                self.hw.cpu0_firq = self.hw.pia.irqa();
                self.hw.cpu0_nmi = self.hw.pia.irqb();
            }
            WilliamsSoundKind::Narc => {
                self.hw.latch = (data & 0xFF) as u8;
                self.hw.cpu0_nmi = (data & 0x100) == 0;
                if (data & 0x200) == 0 {
                    self.hw.cpu0_irq = true;
                    self.hw.sound_int_state = 1;
                }
            }
            WilliamsSoundKind::Adpcm => {
                self.hw.latch = (data & 0xFF) as u8;
                if (data & 0x200) == 0 {
                    self.hw.cpu0_irq = true;
                    self.hw.sound_int_state = 1;
                }
            }
        }
    }

    /// Reads the talkback register (and NARC sync bits in bits 9..=8).
    #[inline]
    #[must_use]
    pub const fn read(&self) -> u16 {
        match self.hw.kind {
            WilliamsSoundKind::Narc => {
                (self.hw.talkback as u16) | ((self.hw.audio_sync as u16) << 8)
            }
            WilliamsSoundKind::Cvsd | WilliamsSoundKind::Adpcm => self.hw.talkback as u16,
        }
    }

    /// Reads the external sound IRQ status line (used by ADPCM self-test and main CPU polling).
    #[inline]
    #[must_use]
    pub const fn irq_read(&self) -> bool {
        self.hw.sound_int_state != 0
    }

    /// Steps the sound CPU(s) and audio chips across `slice_cycles` E-clock cycles (2 MHz)
    /// while capturing audio samples at the output sample rate.
    pub fn step_cycles(&mut self, e_cycles: u32, sample_rate: u32, emit_dac_samples: usize) {
        let rate = u64::from(sample_rate.max(8_000));
        let steps = emit_dac_samples.max(1);
        let cyc_per_step_num = u64::from(e_cycles);

        for s in 0..steps {
            let target_start = (cyc_per_step_num * (s as u64)) / (steps as u64);
            let target_end = (cyc_per_step_num * ((s + 1) as u64)) / (steps as u64);
            let step_cyc = (target_end - target_start) as u32;

            if !self.in_reset && step_cyc > 0 {
                self.run_cpus(step_cyc);
            }

            // Advance YM2151 at 3.579545 MHz / 64 relative to 2 MHz E-clock.
            self.ym_acc += u64::from(step_cyc) * YM2151_CLOCK_HZ;
            let ym_den = SOUND_CPU_HZ * YM2151_DIV;
            while self.ym_acc >= ym_den {
                self.ym_acc -= ym_den;
                let (l, r) = self.hw.ym.step_sample();
                self.ym_buf.push(l);
                self.ym_buf.push(r);
                self.hw.update_ym_irq();
            }

            // Advance OKI MSM6295 for ADPCM board.
            if self.hw.kind == WilliamsSoundKind::Adpcm {
                self.oki_acc += u64::from(step_cyc) * OKI_CLOCK_HZ;
                let oki_den = SOUND_CPU_HZ * OKI_DIV;
                while self.oki_acc >= oki_den {
                    self.oki_acc -= oki_den;
                    let sample = self.hw.oki.step_sample(&self.hw.oki_window);
                    self.oki_buf.push(sample);
                }
            }

            // Sample DAC(s) and HC55516 at output rate.
            if emit_dac_samples > 0 {
                let _ = rate;
                let dac_sum = match self.hw.kind {
                    WilliamsSoundKind::Narc => {
                        ((i32::from(self.hw.dac1) + i32::from(self.hw.dac2)) >> 1) as i16
                    }
                    _ => self.hw.dac1,
                };
                // First-order AC-coupling DC blocker (models hardware output cap on unipolar DAC).
                let x = f32::from(dac_sum);
                let y = x - self.dac_hp_prev_x + 0.995 * self.dac_hp_prev_y;
                self.dac_hp_prev_x = x;
                self.dac_hp_prev_y = y;
                self.dac_buf.push(y.clamp(-32768.0, 32767.0) as i16);
                if matches!(self.hw.kind, WilliamsSoundKind::Cvsd | WilliamsSoundKind::Narc) {
                    self.cvsd_buf.push(self.hw.cvsd.output());
                }
            }
        }
    }

    fn run_cpus(&mut self, cycles: u32) {
        // Update delayed IRQ / sync clear timers.
        if self.hw.irq_clear_cycles > 0 {
            self.hw.irq_clear_cycles -= cycles as i32;
            if self.hw.irq_clear_cycles <= 0 {
                self.hw.irq_clear_cycles = 0;
                self.hw.sound_int_state = 0;
            }
        }
        for i in 0..2 {
            if self.hw.sync_clear_cycles[i] > 0 {
                self.hw.sync_clear_cycles[i] -= cycles as i32;
                if self.hw.sync_clear_cycles[i] <= 0 {
                    self.hw.sync_clear_cycles[i] = 0;
                    self.hw.audio_sync &= !(1 << i);
                }
            }
        }

        // Run master 6809.
        self.cpu0_rem += i64::from(cycles);
        while self.cpu0_rem > 0 {
            self.cpu0.set_irq(self.hw.cpu0_irq);
            self.cpu0.set_firq(self.hw.cpu0_firq);
            self.cpu0.set_nmi(self.hw.cpu0_nmi);
            let mut bus = MasterBus(&mut self.hw);
            let used = self.cpu0.step(&mut bus);
            self.cpu0_rem -= i64::from(used.max(1));
        }

        // Run slave 6809 (NARC).
        if let Some(cpu1) = &mut self.cpu1 {
            self.cpu1_rem += i64::from(cycles);
            while self.cpu1_rem > 0 {
                cpu1.set_firq(self.hw.cpu1_firq);
                let mut bus = SlaveBus(&mut self.hw);
                let used = cpu1.step(&mut bus);
                self.cpu1_rem -= i64::from(used.max(1));
            }
        }
    }

    /// Mixes all captured audio buffers for the frame, at the gains of MAME's `williamssound.cpp`, into `mixer` and clears scratch buffers.
    pub fn flush_audio(&mut self, mixer: &mut AudioMixer) {
        if !self.ym_buf.is_empty() {
            mixer.mix_resampled_sum(&self.ym_buf, route(0.10, YM2151));
            self.ym_buf.clear();
        }
        if !self.dac_buf.is_empty() {
            let gain = match self.hw.kind {
                WilliamsSoundKind::Adpcm => 0.10,
                // The mean of two DACs.
                WilliamsSoundKind::Narc => 0.50,
                _ => 0.25,
            };
            mixer.mix_resampled_mono(&self.dac_buf, route(gain, DAC));
            self.dac_buf.clear();
        }
        if !self.cvsd_buf.is_empty() {
            mixer.mix_resampled_mono(&self.cvsd_buf, route(0.60, HC55516));
            self.cvsd_buf.clear();
        }
        if !self.oki_buf.is_empty() {
            mixer.mix_resampled_mono(&self.oki_buf, route(0.15, MSM6295));
            self.oki_buf.clear();
        }
    }
}

impl Stateful for WilliamsSound {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"WSND", 1, |io, _v| {
            self.hw.kind.state(io);
            self.cpu0.state(io);
            if let Some(cpu1) = &mut self.cpu1 {
                cpu1.state(io);
            }
            self.hw.ram0.state(io);
            self.hw.ram1.state(io);
            self.hw.hidden_ram.state(io);
            self.hw.bank0.state(io);
            self.hw.bank1.state(io);
            self.hw.oki_bank.state(io);
            self.hw.pia.state(io);
            self.hw.ym.state(io);
            self.hw.cvsd.state(io);
            self.hw.oki.state(io);
            self.hw.latch.state(io);
            self.hw.latch2.state(io);
            self.hw.talkback.state(io);
            self.hw.audio_sync.state(io);
            self.hw.sync_clear_cycles.state(io);
            self.hw.sound_int_state.state(io);
            self.hw.irq_clear_cycles.state(io);
            self.hw.dac1.state(io);
            self.hw.dac2.state(io);
            self.hw.cpu0_irq.state(io);
            self.hw.cpu0_firq.state(io);
            self.hw.cpu0_nmi.state(io);
            self.hw.cpu1_firq.state(io);
            self.in_reset.state(io);
            self.cpu0_rem.state(io);
            self.cpu1_rem.state(io);
            self.ym_acc.state(io);
            self.oki_acc.state(io);
            self.dac_hp_prev_x.state(io);
            self.dac_hp_prev_y.state(io);
            if io.loading() {
                self.hw.rebuild_oki_window();
                self.ym_buf.clear();
                self.oki_buf.clear();
                self.dac_buf.clear();
                self.cvsd_buf.clear();
            }
        });
    }
}
