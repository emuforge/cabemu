//! Nichibutsu NB1412M2 protection decrypter, timer, and DAC playback device.
//!
//! Used by Nichibutsu arcade boards including `amazon`, `amazont`, `amatelas`,
//! `horekid` (`terracre` family) and `dangarj` (`galivan` family).
//!
//! Derived from audited MAME `mame0289` (`src/mame/nichibutsu/nb1412m2.cpp`,
//! `nb1412m2.h`, LGPL-2.1+, Angelo Salese, compatible with GPL-3.0-or-later).
#![forbid(unsafe_code)]

use forge_state::{StateIo, Stateful};

/// Nichibutsu NB1412M2 custom protection / timer / DAC playback chip.
#[derive(Clone, Debug)]
pub struct Nb1412m2 {
    /// Protection / sample ROM (`prot_chip` region, power-of-two length).
    rom: Vec<u8>,
    /// Selected internal register address (`command_w`).
    command: u8,
    /// ROM read address latch (`0x33..=0x34`).
    rom_address: u16,
    /// Adjustment lookup address latch (`0x35..=0x36`).
    adj_address: u16,
    /// DAC sample start address (`0x51..=0x52`).
    dac_start_address: u16,
    /// Active DAC sample pointer.
    dac_current_address: u16,
    /// ROM operation command (`0x32`).
    rom_op: u8,
    /// Tempo / constant latch (`0x90`).
    const90: u8,
    /// Timer rate multiplier (`1..=4`, from `0x18`).
    timer_rate: u8,
    /// Main timer expired flag (`0x41` bit 0).
    timer_reg: bool,
    /// Whether the one-shot main timer is currently armed.
    timer_armed: bool,
    /// Countdown in chip clock cycles until main timer expires.
    timer_countdown: u32,
    /// Whether autonomous ROM-to-DAC playback is active.
    dac_playback: bool,
    /// Countdown in chip clock cycles until next DAC byte.
    dac_countdown: u32,
    /// Latest DAC output byte produced during playback.
    dac_value: u8,
    /// General-purpose internal latches (`0x92`, `0x94`, `0xA0..=0xA3`).
    ram_92: u8,
    ram_94: u8,
    ram_a0: [u8; 4],
}

impl Nb1412m2 {
    /// Creates a new NB1412M2 device backed by `rom`.
    #[must_use]
    pub fn new(rom: Vec<u8>) -> Self {
        let mut dev = Self {
            rom,
            command: 0xFF,
            rom_address: 0,
            adj_address: 0,
            dac_start_address: 0,
            dac_current_address: 0,
            rom_op: 0,
            const90: 0x18,
            timer_rate: 2,
            timer_reg: false,
            timer_armed: false,
            timer_countdown: 0,
            dac_playback: false,
            dac_countdown: 0,
            dac_value: 0x80,
            ram_92: 0,
            ram_94: 0,
            ram_a0: [0; 4],
        };
        dev.reset();
        dev
    }

    /// Resets all internal registers and timers to power-on state.
    pub fn reset(&mut self) {
        self.command = 0xFF;
        self.rom_address = 0;
        self.adj_address = 0;
        self.dac_start_address = 0;
        self.dac_current_address = 0;
        self.rom_op = 0;
        self.const90 = 0x18;
        self.timer_reg = false;
        self.timer_armed = false;
        self.timer_countdown = 0;
        self.dac_playback = false;
        self.dac_countdown = 0;
        self.dac_value = 0x80;
        self.ram_92 = 0;
        self.ram_94 = 0;
        self.ram_a0 = [0; 4];
        self.dac_timer_w(0xD0);
    }

    /// Latches the internal register index (`command_w`).
    pub fn command_w(&mut self, data: u8) {
        self.command = data;
    }

    /// Writes `data` to the currently selected internal register (`data_w`).
    pub fn data_w(&mut self, data: u8) {
        match self.command {
            0x11 => {
                if data == 0 {
                    self.dac_playback = false;
                }
            }
            0x18 => self.dac_timer_w(data),
            0x19 | 0x42 | 0x43 => {}
            0x32 => self.rom_op_w(data),
            0x33 => self.rom_address = (self.rom_address & 0x00FF) | (u16::from(data) << 8),
            0x34 => self.rom_address = (self.rom_address & 0xFF00) | u16::from(data),
            0x35 => self.adj_address = (self.adj_address & 0x00FF) | (u16::from(data) << 8),
            0x36 => self.adj_address = (self.adj_address & 0xFF00) | u16::from(data),
            0x40 => self.timer_w(data),
            0x41 => {
                self.timer_reg = false;
                self.timer_armed = false;
                self.timer_countdown = 0;
            }
            0x51 => {
                self.dac_start_address = (self.dac_start_address & 0x00FF) | (u16::from(data) << 8);
            }
            0x52 => {
                self.dac_start_address = (self.dac_start_address & 0xFF00) | u16::from(data);
            }
            0x90 => self.const90 = data,
            0x92 => self.ram_92 = data,
            0x94 => self.ram_94 = data,
            0xA0..=0xA3 => self.ram_a0[usize::from(self.command - 0xA0)] = data,
            _ => {}
        }
    }

    /// Reads the currently selected internal register (`data_r`).
    #[must_use]
    pub fn data_r(&self) -> u8 {
        match self.command {
            0x37 => self.rom_decrypt_r(),
            0x41 => u8::from(self.timer_reg),
            0x90 => self.const90,
            0x92 => self.ram_92,
            0x94 => self.ram_94,
            0xA0..=0xA3 => self.ram_a0[usize::from(self.command - 0xA0)],
            _ => 0xFF,
        }
    }

    /// Advances internal timer and DAC playback state by `clocks` chip cycles.
    /// Returns the latest DAC output byte when playback steps.
    pub fn tick_clocks(&mut self, clocks: u32) -> Option<u8> {
        if self.timer_armed {
            if clocks >= self.timer_countdown {
                self.timer_reg = true;
                self.timer_armed = false;
                self.timer_countdown = 0;
            } else {
                self.timer_countdown -= clocks;
            }
        }

        let mut out = None;
        if self.dac_playback && !self.rom.is_empty() {
            let period = self.dac_period_clocks();
            let mut rem = clocks;
            while rem >= self.dac_countdown && self.dac_playback {
                rem -= self.dac_countdown;
                let mask = self.rom.len() - 1;
                let sample = self.rom[usize::from(self.dac_current_address) & mask];
                self.dac_value = sample;
                out = Some(sample);
                self.dac_current_address = self.dac_current_address.wrapping_add(1) & (mask as u16);
                if sample == 0x80 {
                    self.dac_playback = false;
                } else {
                    self.dac_countdown = period;
                }
            }
            if self.dac_playback {
                self.dac_countdown = self.dac_countdown.saturating_sub(rem);
            }
        }
        out
    }

    /// Latest DAC output value.
    #[inline]
    #[must_use]
    pub const fn dac_value(&self) -> u8 {
        self.dac_value
    }

    #[inline]
    fn rom_byte(&self, addr: u16) -> u8 {
        if self.rom.is_empty() { 0xFF } else { self.rom[usize::from(addr) % self.rom.len()] }
    }

    #[inline]
    fn rom_decrypt_r(&self) -> u8 {
        let prot_adj = 0x43u8.wrapping_sub(self.rom_byte(self.adj_address));
        self.rom_byte(self.rom_address & 0x1FFF).wrapping_sub(prot_adj)
    }

    #[inline]
    fn timer_period_clocks(&self) -> u32 {
        let rate = u32::from(self.timer_rate.max(1));
        (256 * 35) / rate
    }

    #[inline]
    fn dac_period_clocks(&self) -> u32 {
        let rate = u32::from(self.timer_rate.max(1));
        (256 * 12) / rate
    }

    fn rom_op_w(&mut self, data: u8) {
        if data == 2 {
            self.dac_current_address = self.dac_start_address;
            self.dac_countdown = self.dac_period_clocks();
            self.dac_playback = true;
        }
        self.rom_op = data;
    }

    fn timer_w(&mut self, _data: u8) {
        self.timer_countdown = self.timer_period_clocks();
        self.timer_armed = true;
    }

    fn dac_timer_w(&mut self, data: u8) {
        self.timer_rate = ((data & 0x30) >> 4) + 1;
    }
}

impl Stateful for Nb1412m2 {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"12M2", 1, |io, _| {
            self.command.state(io);
            self.rom_address.state(io);
            self.adj_address.state(io);
            self.dac_start_address.state(io);
            self.dac_current_address.state(io);
            self.rom_op.state(io);
            self.const90.state(io);
            self.timer_rate.state(io);
            self.timer_reg.state(io);
            self.timer_armed.state(io);
            self.timer_countdown.state(io);
            self.dac_playback.state(io);
            self.dac_countdown.state(io);
            self.dac_value.state(io);
            self.ram_92.state(io);
            self.ram_94.state(io);
            self.ram_a0.state(io);
        });
    }
}
