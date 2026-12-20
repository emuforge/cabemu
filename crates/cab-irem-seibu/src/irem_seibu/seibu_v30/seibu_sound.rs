//! Seibu Sound System v1.02 (YM3931 interface + Z80 + YM3812/YM2151 + 1-2x OKI MSM6295).
//!
//! Reference: MAME `shared/seibusound.cpp` and `shared/seibusound.h` (BSD-3-Clause).

use cab_sched::AudioMixer;
use cab_sched::levels::{MSM6295, OPL, YM2151, route};
use forge_oki6295::Oki6295;
use forge_opl::Opl;
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::sei80bu::{sei80bu_decrypt_data, sei80bu_decrypt_opcode};

/// FM synthesizer chip installed on the Seibu sound board.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeibuFmKind {
    /// Yamaha YM3812 (OPL2), mono FM.
    Ym3812,
    /// Yamaha YM2151 (OPM), stereo FM.
    Ym2151,
}

/// Hardware configuration for a [`SeibuSound`] board instance.
#[derive(Clone, Copy, Debug)]
pub struct SeibuSoundConfig {
    /// FM synthesizer chip type.
    pub fm_kind: SeibuFmKind,
    /// Z80 CPU clock frequency in Hz.
    pub z80_clock_hz: u32,
    /// FM synthesizer input clock frequency in Hz.
    pub fm_clock_hz: u32,
    /// OKI MSM6295 input clock frequency in Hz.
    pub oki_clock_hz: u32,
    /// Whether a second OKI MSM6295 is mapped at `0x6002`.
    pub has_oki2: bool,
    /// Whether the Z80 ROM is encrypted via SEI80BU.
    pub encrypted_z80: bool,
    /// Whether ROM bank select is at `0x401A` (`true`, Raiden 2/Zero Team) or `0x4007` (`false`).
    pub bank_at_401a: bool,
    /// Whether coin inputs at `0x4013` are active-low (`SEIBU_COIN_INPUTS_INVERT`).
    pub invert_coins: bool,
    /// Number of frames each coin edge pulse stays asserted (`PORT_IMPULSE`).
    pub coin_impulse_frames: u8,
    /// Whether Z80 I/O port `0x00` selects the 256 KiB bank on OKI 1 (Godzilla).
    pub godzilla_oki_bank_io: bool,
    /// FM mixer gain in Q8 (`256` = unity).
    pub fm_route: f64,
    /// OKI ADPCM mixer gain in Q8 (`256` = unity).
    pub oki_route: f64,
}

/// Expands a raw Seibu Z80 sound ROM (typically 64 KiB) into MAME's 128 KiB banked layout:
/// - `0x00000..0x08000`: first 32 KiB
/// - `0x10000..0x18000`: second 32 KiB (bank 0 at `0x8000..0xFFFF`)
/// - `0x18000..0x20000`: mirror of first 32 KiB (bank 1 at `0x8000..0xFFFF`)
#[must_use]
pub fn expand_seibu_audio_rom(raw: &[u8]) -> Vec<u8> {
    if raw.len() <= 0x8000 {
        let mut out = vec![0xFF; 0x10000];
        out[..raw.len()].copy_from_slice(raw);
        return out;
    }
    let out_len = if raw.len() > 0x10000 { 0x30000 } else { 0x20000 };
    let mut out = vec![0xFF; out_len];
    out[0x00000..0x08000].copy_from_slice(&raw[0x0000..0x8000]);
    let second_len = (raw.len() - 0x8000).min(0x8000);
    out[0x10000..0x10000 + second_len].copy_from_slice(&raw[0x8000..0x8000 + second_len]);
    out[0x18000..0x20000].copy_from_slice(&raw[0x0000..0x8000]);
    if raw.len() > 0x10000 {
        let extra_len = (raw.len() - 0x10000).min(0x10000);
        out[0x20000..0x20000 + extra_len].copy_from_slice(&raw[0x10000..0x10000 + extra_len]);
    }
    out
}

/// Internal YM3931 latch, IRQ, RAM, and sound chip state borrowed by the Z80 bus.
#[derive(Clone)]
struct SeibuSoundState {
    cfg: SeibuSoundConfig,
    rom: Vec<u8>,
    ram: [u8; 0x800],
    oki1_rom: Vec<u8>,
    oki2_rom: Vec<u8>,

    rom_bank: u8,
    oki1_bank: u8,

    main2sub: [u8; 2],
    sub2main: [u8; 2],
    main2sub_pending: bool,
    sub2main_pending: bool,

    rst10_irq: bool,
    rst18_irq: bool,
    rst10_service: bool,
    rst18_service: bool,

    coin_byte: u8,
    coin_prev_mask: u8,
    coin_timers: [u8; 4],

    opl: Opl,
    opm: Ym2151,
    oki1: Oki6295,
    oki2: Oki6295,
}

impl SeibuSoundState {
    fn new(cfg: SeibuSoundConfig, rom: Vec<u8>, oki1_rom: Vec<u8>, oki2_rom: Vec<u8>) -> Self {
        let mut opl = Opl::ym3812();
        opl.reset();
        let mut opm = Ym2151::new();
        opm.reset();
        let mut oki1 = Oki6295::new(true);
        oki1.reset();
        let mut oki2 = Oki6295::new(true);
        oki2.reset();

        Self {
            cfg,
            rom,
            ram: [0; 0x800],
            oki1_rom,
            oki2_rom,
            rom_bank: 0,
            oki1_bank: 0,
            main2sub: [0; 2],
            sub2main: [0; 2],
            main2sub_pending: false,
            sub2main_pending: false,
            rst10_irq: false,
            rst18_irq: false,
            rst10_service: false,
            rst18_service: false,
            coin_byte: if cfg.invert_coins { 0xFF } else { 0x00 },
            coin_prev_mask: 0,
            coin_timers: [0; 4],
            opl,
            opm,
            oki1,
            oki2,
        }
    }

    fn reset(&mut self) {
        self.ram.fill(0);
        self.rom_bank = 0;
        self.oki1_bank = 0;
        self.main2sub = [0; 2];
        self.sub2main = [0; 2];
        self.main2sub_pending = false;
        self.sub2main_pending = false;
        self.rst10_irq = false;
        self.rst18_irq = false;
        self.rst10_service = false;
        self.rst18_service = false;
        self.coin_byte = if self.cfg.invert_coins { 0xFF } else { 0x00 };
        self.coin_prev_mask = 0;
        self.coin_timers = [0; 4];
        self.opl.reset();
        self.opm.reset();
        self.oki1.reset();
        self.oki2.reset();
    }

    #[inline]
    fn read_rom_raw(&self, addr: u16) -> u8 {
        if addr < 0x8000 {
            self.rom.get(usize::from(addr)).copied().unwrap_or(0xFF)
        } else {
            let off = usize::from(addr - 0x8000);
            let base = if self.rom.len() > 0x10000 {
                let banks = (self.rom.len() - 0x10000) / 0x8000;
                let bank = if banks > 0 { usize::from(self.rom_bank) % banks } else { 0 };
                0x10000 + bank * 0x8000
            } else {
                0x8000
            };
            self.rom.get(base + off).copied().unwrap_or(0xFF)
        }
    }

    #[inline]
    fn update_fm_irq(&mut self) {
        self.rst10_irq = match self.cfg.fm_kind {
            SeibuFmKind::Ym3812 => self.opl.irq(),
            SeibuFmKind::Ym2151 => self.opm.irq(),
        };
    }

    #[inline]
    fn irq_asserted(&self) -> bool {
        (self.rst10_irq && !self.rst10_service) || (self.rst18_irq && !self.rst18_service)
    }
}

impl Z80Bus for SeibuSoundState {
    fn fetch(&mut self, address: u16, _at: u64) -> u8 {
        if self.cfg.encrypted_z80 {
            if (0x2000..0x2800).contains(&address) {
                return self.ram[usize::from(address - 0x2000)];
            }
            let raw = self.read_rom_raw(address);
            return sei80bu_decrypt_opcode(address, raw);
        }
        self.read(address, _at)
    }

    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x1FFF => {
                let raw = self.read_rom_raw(address);
                if self.cfg.encrypted_z80 { sei80bu_decrypt_data(address, raw) } else { raw }
            }
            0x2000..=0x27FF => self.ram[usize::from(address - 0x2000)],
            0x4008..=0x4009 => {
                let port = (address & 1) as u8;
                match self.cfg.fm_kind {
                    SeibuFmKind::Ym3812 => self.opl.read_port(port),
                    SeibuFmKind::Ym2151 => self.opm.read_port(port),
                }
            }
            0x4010..=0x4011 => self.main2sub[usize::from(address & 1)],
            0x4012 => u8::from(self.sub2main_pending),
            0x4013 => self.coin_byte,
            0x6000 => self.oki1.read_status(),
            0x6002 if self.cfg.has_oki2 => self.oki2.read_status(),
            0x8000..=0xFFFF => {
                let raw = self.read_rom_raw(address);
                if self.cfg.encrypted_z80 { sei80bu_decrypt_data(address, raw) } else { raw }
            }
            _ => {
                if self.cfg.encrypted_z80 {
                    sei80bu_decrypt_data(address, self.read_rom_raw(address))
                } else {
                    0xFF
                }
            }
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0x2000..=0x27FF => {
                self.ram[usize::from(address - 0x2000)] = value;
            }
            0x4000 => {
                self.main2sub_pending = false;
                self.sub2main_pending = true;
            }
            0x4001 => {
                self.rst18_service = false;
            }
            0x4002 => {
                self.rst10_service = false;
            }
            0x4003 => {
                self.rst18_service = false;
            }
            0x4007 if !self.cfg.bank_at_401a => {
                self.rom_bank = value & 1;
            }
            0x4008..=0x4009 => {
                let port = (address & 1) as u8;
                match self.cfg.fm_kind {
                    SeibuFmKind::Ym3812 => self.opl.write_port(port, value),
                    SeibuFmKind::Ym2151 => self.opm.write_port(port, value),
                }
                self.update_fm_irq();
            }
            0x4018..=0x4019 => {
                self.sub2main[usize::from(address & 1)] = value;
            }
            0x401A if self.cfg.bank_at_401a => {
                self.rom_bank = value & 1;
            }
            0x401B => {
                // Coin counters (bookkeeping only).
            }
            0x6000 => {
                let bank = usize::from(self.oki1_bank) * 0x40000;
                let rom = if bank < self.oki1_rom.len() {
                    &self.oki1_rom[bank..]
                } else {
                    &self.oki1_rom
                };
                self.oki1.write(value, rom);
            }
            0x6002 if self.cfg.has_oki2 => {
                self.oki2.write(value, &self.oki2_rom);
            }
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        if self.cfg.godzilla_oki_bank_io && (port & 0xFF) == 0x00 {
            self.oki1_bank = value & 1;
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.irq_asserted()
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        if self.rst18_irq && !self.rst18_service {
            self.rst18_service = true;
            self.rst18_irq = false;
            0xDF
        } else if self.rst10_irq && !self.rst10_service {
            self.rst10_service = true;
            0xD7
        } else {
            0x00
        }
    }
}

/// Complete Seibu Z80 sound subsystem with FM/ADPCM sample buffering and savestates.
#[derive(Clone)]
pub struct SeibuSound {
    z80: Z80Cpu,
    state: SeibuSoundState,
    fm_cyc_acc: u64,
    oki_cyc_acc: u64,
    fm_buf: Vec<i16>,
    oki1_buf: Vec<i16>,
    oki2_buf: Vec<i16>,
}

impl SeibuSound {
    /// Creates a new [`SeibuSound`] subsystem with expanded audio ROM and OKI voice ROM(s).
    #[must_use]
    pub fn new(
        cfg: SeibuSoundConfig,
        raw_audio_rom: &[u8],
        oki1_rom: Vec<u8>,
        oki2_rom: Vec<u8>,
    ) -> Self {
        let rom = expand_seibu_audio_rom(raw_audio_rom);
        let mut z80 = crate::z80::power_on();
        z80.reset();
        Self {
            z80,
            state: SeibuSoundState::new(cfg, rom, oki1_rom, oki2_rom),
            fm_cyc_acc: 0,
            oki_cyc_acc: 0,
            fm_buf: Vec::with_capacity(2048),
            oki1_buf: Vec::with_capacity(512),
            oki2_buf: Vec::with_capacity(512),
        }
    }

    /// Resets the Z80, latches, FM chip, and OKI chips to power-on state.
    pub fn reset(&mut self) {
        self.z80.reset();
        self.state.reset();
        self.fm_cyc_acc = 0;
        self.oki_cyc_acc = 0;
        self.fm_buf.clear();
        self.oki1_buf.clear();
        self.oki2_buf.clear();
    }

    /// Updates coin switch inputs once per video frame with clean rising-edge impulse shaping.
    ///
    /// `coin_mask` bits 0..3 correspond to Coin 1..4 (active-high).
    pub fn update_coins(&mut self, coin_mask: u8) {
        let rising = coin_mask & !self.state.coin_prev_mask;
        self.state.coin_prev_mask = coin_mask;
        let impulse = self.state.cfg.coin_impulse_frames.max(1);
        let mut active = 0u8;
        for (i, timer) in self.state.coin_timers.iter_mut().enumerate() {
            if (rising & (1 << i)) != 0 {
                *timer = impulse;
            }
            if *timer > 0 {
                active |= 1 << i;
                *timer -= 1;
            }
        }
        self.state.coin_byte = if self.state.cfg.invert_coins { !active } else { active };
    }

    /// Main-CPU read from the YM3931 interface (`offset = 0..=7`).
    #[inline]
    #[must_use]
    pub fn main_read(&self, offset: usize) -> u8 {
        match offset {
            2 | 3 => self.state.sub2main[offset - 2],
            5 => u8::from(self.state.main2sub_pending),
            _ => 0xFF,
        }
    }

    /// Main-CPU write to the YM3931 interface (`offset = 0..=7`).
    #[inline]
    pub fn main_write(&mut self, offset: usize, data: u8) {
        match offset {
            0 | 1 => {
                self.state.main2sub[offset] = data;
            }
            4 => {
                self.state.rst18_irq = true;
            }
            2 | 6 => {
                self.state.sub2main_pending = false;
                self.state.main2sub_pending = true;
            }
            _ => {}
        }
    }

    /// Clears per-frame audio buffers at the start of a video frame.
    pub fn begin_frame(&mut self) {
        self.fm_buf.clear();
        self.oki1_buf.clear();
        self.oki2_buf.clear();
    }

    /// Advances the Z80, FM chip, and OKI chip(s) by `z80_cycles` T-states.
    pub fn step_cycles(&mut self, z80_cycles: u64, render_audio: bool) {
        let fm_div = match self.state.cfg.fm_kind {
            SeibuFmKind::Ym3812 => u64::from(forge_opl::OPL_CLOCKS_PER_SAMPLE),
            SeibuFmKind::Ym2151 => u64::from(forge_ym2151::CLOCKS_PER_SAMPLE),
        };
        let z80_hz = u64::from(self.state.cfg.z80_clock_hz.max(1));
        let fm_hz = u64::from(self.state.cfg.fm_clock_hz.max(1));
        let oki_hz = u64::from(self.state.cfg.oki_clock_hz.max(1));
        let oki_div = u64::from(forge_oki6295::DIVIDER_PIN7_HIGH);

        let fm_period_num = fm_div * z80_hz;
        let oki_period_num = oki_div * z80_hz;

        let mut remaining = z80_cycles;
        while remaining > 0 {
            // Step in chunks of up to 64 Z80 cycles so FM timer IRQs remain sample-accurate.
            let chunk = remaining.min(64);
            let target = self.z80.cycles() + chunk;
            self.z80.run(&mut self.state, target);
            remaining -= chunk;

            self.fm_cyc_acc += chunk * fm_hz;
            while self.fm_cyc_acc >= fm_period_num {
                self.fm_cyc_acc -= fm_period_num;
                match self.state.cfg.fm_kind {
                    SeibuFmKind::Ym3812 => {
                        let s = self.state.opl.step_sample();
                        if render_audio {
                            self.fm_buf.push(s);
                        }
                    }
                    SeibuFmKind::Ym2151 => {
                        let (l, r) = self.state.opm.step_sample();
                        if render_audio {
                            self.fm_buf.push(l);
                            self.fm_buf.push(r);
                        }
                    }
                }
                self.state.update_fm_irq();
            }

            self.oki_cyc_acc += chunk * oki_hz;
            while self.oki_cyc_acc >= oki_period_num {
                self.oki_cyc_acc -= oki_period_num;
                let s1 = {
                    let bank = usize::from(self.state.oki1_bank) * 0x40000;
                    let rom = if bank < self.state.oki1_rom.len() {
                        &self.state.oki1_rom[bank..]
                    } else {
                        &self.state.oki1_rom
                    };
                    self.state.oki1.step_sample(rom)
                };
                if render_audio {
                    self.oki1_buf.push(s1);
                }
                if self.state.cfg.has_oki2 {
                    let s2 = self.state.oki2.step_sample(&self.state.oki2_rom);
                    if render_audio {
                        self.oki2_buf.push(s2);
                    }
                }
            }
        }
    }

    /// Resamples and mixes the frame's FM and OKI buffers into `mixer`.
    pub fn mix_into(&self, mixer: &mut AudioMixer) {
        match self.state.cfg.fm_kind {
            SeibuFmKind::Ym3812 => {
                mixer.mix_resampled_mono(&self.fm_buf, route(self.state.cfg.fm_route, OPL));
            }
            SeibuFmKind::Ym2151 => {
                mixer.mix_resampled_sum(&self.fm_buf, route(self.state.cfg.fm_route, YM2151));
            }
        }
        let oki = route(self.state.cfg.oki_route, MSM6295);
        mixer.mix_resampled_mono(&self.oki1_buf, oki);
        if self.state.cfg.has_oki2 {
            mixer.mix_resampled_mono(&self.oki2_buf, oki);
        }
    }
}

impl Stateful for SeibuSound {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SSND", 1, |io, _| {
            self.z80.state(io);
            self.state.ram.state(io);
            self.state.rom_bank.state(io);
            self.state.oki1_bank.state(io);
            self.state.main2sub.state(io);
            self.state.sub2main.state(io);
            self.state.main2sub_pending.state(io);
            self.state.sub2main_pending.state(io);
            self.state.rst10_irq.state(io);
            self.state.rst18_irq.state(io);
            self.state.rst10_service.state(io);
            self.state.rst18_service.state(io);
            self.state.coin_byte.state(io);
            self.state.coin_prev_mask.state(io);
            self.state.coin_timers.state(io);
            self.state.opl.state(io);
            self.state.opm.state(io);
            self.state.oki1.state(io);
            self.state.oki2.state(io);
            self.fm_cyc_acc.state(io);
            self.oki_cyc_acc.state(io);
        });
    }
}
