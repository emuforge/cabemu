//! The sound and the speech board of Century's CVS: two S2650s, two DACs, three beepers and a
//! TMS5100.

use cab_sched::AudioMixer;
use forge_s2650::{Bus, Cpu};
use forge_state::{StateIo, Stateful};
use forge_tms5220::{Ctl, Tms5110, Vsm};

use super::tms5100::TMS5100;
use crate::kit::chips::Level;
use crate::state_all;

/// Both processors' cycles a second, 14.318181 MHz over 16 and 3.
pub const CLOCK: u64 = 298_296;
/// Twice the frequency of the oscillator on the processors' sense pins, as measured.
const SENSE: u64 = 760;
/// The TMS5100's clock, which an RC circuit gives.
const VOICE: u64 = 620_000;
/// Cycles in a sample.
const BIN: u32 = 6;

struct Player {
    rom: Box<[u8; 0x1000]>,
    ram: [u8; 0x80],
    command: u8,
    irq: bool,
    four: [bool; 4],
    trigger: [bool; 4],
    eight: u8,
    /// The beepers' phases and the sound.
    phase: [u64; 3],
    out: Level,
    at: u64,
}

impl Player {
    /// Runs the beepers to the cycle `at`.
    fn run_to(&mut self, at: u64) {
        while self.at < at {
            let step = (at - self.at).min(u64::from(BIN));
            let hertz = [600, 150, u64::from(self.eight) * 4];
            let on = [self.trigger[2], self.trigger[3], self.trigger[0]];
            let loud = [0.15, 0.15, if self.trigger[1] { 0.0375 } else { 0.075 }];
            let four = (0..4).fold(0, |v, n| v | u8::from(self.four[n]) << n);
            let mut v = f64::from(self.eight) / 256.0 * 0.3 + f64::from(four) / 16.0 * 0.4;
            for n in 0..3 {
                if on[n] && hertz[n] != 0 {
                    self.phase[n] = (self.phase[n] + hertz[n] * step) % CLOCK;
                    v += if self.phase[n] < CLOCK / 2 { loud[n] } else { -loud[n] };
                }
            }
            self.out.set((v * 32_767.0) as i32, self.at);
            self.at += step;
            self.out.run_to(self.at);
        }
    }
}

const fn sense(at: u64) -> bool {
    (at * SENSE / CLOCK) & 1 != 0
}

impl Bus for Player {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address & 0x7FFF {
            a @ 0..0x1000 => self.rom[usize::from(a)],
            a @ 0x1000..0x1080 => self.ram[usize::from(a & 0x7F)],
            0x1800 => self.command,
            _ => 0,
        }
    }

    fn write(&mut self, address: u16, value: u8, at: u64) {
        match address & 0x7FFF {
            a @ 0x1000..0x1080 => self.ram[usize::from(a & 0x7F)] = value,
            0x1840 => {
                self.run_to(at);
                self.eight = value;
            }
            a @ 0x1880..0x1888 => {
                self.run_to(at);
                let n = usize::from(a & 3);
                if a & 4 == 0 {
                    self.four[n] = value & 0x80 != 0;
                } else {
                    self.trigger[n] = value & 1 != 0;
                }
            }
            _ => {}
        }
    }

    fn sense(&mut self, at: u64) -> bool {
        sense(at)
    }

    fn int(&mut self, _at: u64) -> bool {
        self.irq
    }

    fn next_interrupt(&mut self, _at: u64) -> u64 {
        u64::MAX
    }

    fn int_vector(&mut self, _at: u64) -> u8 {
        self.irq = false;
        3
    }
}

/// The ROM with the speech, which a counter of bits walks through.
struct Words {
    rom: Box<[u8; 0x1000]>,
    at: u16,
}

impl Vsm for Words {
    fn bit(&mut self) -> bool {
        let at = usize::from(self.at);
        self.at = self.at.wrapping_add(1);
        self.rom[at >> 3 & 0xFFF] >> (at & 7) & 1 != 0
    }
}

struct Speaker {
    rom: Box<[u8; 0x800]>,
    command: u8,
    words: Words,
    ctl: [bool; 3],
    voice: Tms5110,
    out: Vec<i16>,
    at: u64,
}

impl Speaker {
    fn run_to(&mut self, at: u64) {
        let at = at.max(self.at);
        let clocks = at * VOICE / CLOCK - self.at * VOICE / CLOCK;
        self.at = at;
        self.voice.run(clocks as u32, &mut self.words, |v| self.out.push(v));
    }
}

impl Bus for Speaker {
    fn read(&mut self, address: u16, at: u64) -> u8 {
        match address & 0x7FFF {
            a @ 0..0x800 => self.rom[usize::from(a)],
            0x1D80 => {
                self.run_to(at);
                let busy = match self.voice.ctl() {
                    (Ctl::Input, _) => self.voice.talking(),
                    (_, pins) => pins & 1 != 0,
                };
                u8::from(!busy) << 7 | self.command & 0x7F
            }
            _ => 0,
        }
    }

    fn write(&mut self, address: u16, value: u8, at: u64) {
        match address & 0x7FFF {
            0x1D00 => self.words.at = self.words.at & 0xF800 | u16::from(value) << 3,
            0x1D40 => self.words.at = self.words.at & 0x07FF | u16::from(value) << 11,
            a @ 0x1DDC..=0x1DDE => {
                self.run_to(at);
                self.ctl[usize::from(a - 0x1DDC)] = value & 0x80 == 0;
                let pin = |n: usize, to: u8| u8::from(self.ctl[n]) << to;
                // CTL8 is wired with CTL2.
                self.voice.set_ctl(pin(1, 1) | pin(2, 2) | pin(1, 3));
            }
            0x1DDF => {
                self.run_to(at);
                self.voice.set_pdc(value & 0x80 == 0, &mut self.words);
            }
            _ => {}
        }
    }

    fn sense(&mut self, at: u64) -> bool {
        sense(at)
    }

    fn int(&mut self, _at: u64) -> bool {
        false
    }
}

/// Both boards.
pub struct Sound {
    players: Cpu,
    player: Player,
    speakers: Cpu,
    speaker: Speaker,
}

impl Sound {
    /// The boards with their programs and the speech.
    pub fn new(
        sound: Box<[u8; 0x1000]>,
        speech: Box<[u8; 0x800]>,
        words: Box<[u8; 0x1000]>,
    ) -> Self {
        Self {
            players: Cpu::default(),
            player: Player {
                rom: sound,
                ram: [0; 0x80],
                command: 0,
                irq: false,
                four: [false; 4],
                trigger: [false; 4],
                eight: 0,
                phase: [0; 3],
                out: Level::new(BIN),
                at: 0,
            },
            speakers: Cpu::default(),
            speaker: Speaker {
                rom: speech,
                command: 0,
                words: Words { rom: words, at: 0 },
                ctl: [false; 3],
                voice: Tms5110::with_tables(&TMS5100),
                out: Vec::new(),
                at: 0,
            },
        }
    }

    /// Runs both to the cycle `at`.
    pub fn run_to(&mut self, at: u64) {
        self.players.run(&mut self.player, at);
        self.speakers.run(&mut self.speaker, at);
    }

    /// The game board's command in the cycle `at`.
    pub fn command(&mut self, value: u8, at: u64) {
        if value != self.player.command {
            self.run_to(at);
            self.player.irq |= !self.player.command & value & 0x80 != 0;
            self.player.command = value;
            self.speaker.command = value;
        }
    }

    /// Adds the sound up to the cycle `at`.
    pub fn mix(&mut self, mixer: &mut AudioMixer, at: u64) {
        self.player.run_to(at);
        self.speaker.run_to(at);
        self.player.out.mix(mixer, 256);
        mixer.mix_resampled_mono(&self.speaker.out, 77);
        self.speaker.out.clear();
    }

    /// The reset pin.
    pub fn reset(&mut self) {
        self.players.reset();
        self.speakers.reset();
        self.player.command = 0;
        self.player.irq = false;
        self.speaker.command = 0;
        self.speaker.words.at = 0;
    }
}

impl Stateful for Sound {
    fn state(&mut self, io: &mut StateIo) {
        let p = &mut self.player;
        state_all!(io, self.players, p.ram, p.command, p.irq, p.four, p.trigger, p.eight, p.phase);
        let s = &mut self.speaker;
        state_all!(io, p.out, p.at, self.speakers, s.command, s.words.at, s.ctl, s.voice, s.at);
    }
}
