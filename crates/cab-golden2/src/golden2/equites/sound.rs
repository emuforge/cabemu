//! Alpha Denshi's 59MC07 sound board: an 8085A with an MSM5232, an AY-3-8910, two DACs and drums.
//!
//! Port of MAME 0.289's `src/mame/alpha/ad_sound.cpp` by Acho A. Tang and Nicola Salmoria
//! (BSD-3-Clause). The bongos' circuits are not in MAME, which wants recordings of them: they are
//! approximations.

use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Stream};
use forge_i8080::{Bus, Cpu};
use forge_msm5232::{CLOCKS_PER_SAMPLE, Msm5232};
use forge_state::{StateIo, Stateful};

use super::i8155::I8155;
use crate::kit::chips::{Ay, Level};
use crate::kit::cues::{Cue, Cues};
use crate::state_all;

/// The 8085's states a second.
pub const CLOCK: u64 = 3_072_000;
/// What a voice of the MSM5232 at full level gives, of 32,768.
const VOICE: f32 = 1_024.0;
/// The mixer's resistors, 22, 15, 10 and 10 kilohms for the 2, 4, 8 and 16 foot outputs.
const FEET: [f32; 4] = [1.0, 1.0, 1.0 / 1.5, 1.0 / 2.2];

const fn bongo(from: f32, to: f32, falls: f32) -> Cue {
    Cue {
        tone: (from, to),
        wave: crate::kit::cues::Wave::Triangle,
        envelope: (0.001, 0.01, falls),
        length: falls * 5.0,
        low_pass: 2_000.0,
        level: 8_000.0,
        ..Cue::BASE
    }
}
static BONGOS: [Cue; 3] =
    [bongo(420.0, 330.0, 0.05), bongo(300.0, 230.0, 0.07), bongo(200.0, 150.0, 0.1)];

struct Board {
    rom: Box<[u8; 0x10000]>,
    chip: I8155,
    command: u8,
    /// The timer's interrupt line, whether it has just risen, and the other two interrupts.
    trap: bool,
    rises: bool,
    rst75: bool,
    irq: bool,
    ay: Ay,
    /// What the drums were asked for last.
    drums: [u8; 2],
    cymbal: f32,
    hat: f32,
    dac: u8,
    dacs: [Level; 2],
    msm: Msm5232,
    msm_clock: u64,
    msm_at: u64,
    /// The volumes of the two groups and of the solo outputs.
    volumes: [f32; 4],
    tones: Stream,
    cues: Cues,
}

impl Board {
    fn msm_to(&mut self, at: u64) {
        let until = at * self.msm_clock / CLOCK / u64::from(CLOCKS_PER_SAMPLE);
        while self.msm_at < until {
            self.msm_at += 1;
            let out = self.msm.step();
            let mut sum = 0.0;
            for (group, volume) in out.as_chunks::<4>().0.iter().zip(&self.volumes) {
                sum += volume * group.iter().zip(FEET).map(|(v, foot)| v * foot).sum::<f32>();
            }
            let [low, high] = self.msm.solo();
            sum += high * self.volumes[2] + low * self.volumes[3];
            let hiss = self.hat + self.cymbal * f32::from(self.drums[1] & 3) * 0.33;
            sum += if self.msm.noise() { hiss } else { -hiss } * (0.084 / 0.7);
            self.tones.push([(sum * VOICE * 4.0) as i16]);
        }
    }

    /// The 8155's ports set volumes and open the DACs.
    fn follow(&mut self, at: u64) {
        self.msm_to(at);
        let part = |v: u8| f32::from(v & 15) / 15.0;
        if let Some(a) = self.chip.port(0) {
            (self.volumes[0], self.volumes[1]) = (part(a >> 4), part(a));
        }
        if let Some(c) = self.chip.port(2) {
            self.volumes[2] = part(c);
            self.volumes[3] = if c & 0x20 != 0 { part(c) } else { 0.0 };
        }
        let open = self.chip.port(1).unwrap_or(0);
        for (n, dac) in self.dacs.iter_mut().enumerate() {
            if open >> n & 1 != 0 {
                dac.set((i32::from(self.dac & 0x3F) - 0x20) << 8, at);
            }
        }
    }

    fn drum(&mut self, n: usize, value: u8, at: u64) {
        self.msm_to(at);
        self.cues.run_to(at, CLOCK);
        let rose = value & !self.drums[n];
        self.drums[n] = value;
        if rose & 0x80 != 0 && value & 0x30 != 0 {
            self.cues.start(n * 2, n * 2, false);
        }
        if n == 0 {
            if rose & 8 != 0 && value & 3 != 0 {
                self.cues.start(1, 1, false);
            }
            return;
        }
        if rose & 8 != 0 {
            self.cymbal = 1.0;
        }
        if rose & 4 != 0 {
            self.hat = 0.8;
        }
        if value & 0x40 == 0 {
            self.hat = 0.0;
        }
    }
}

impl Bus for Board {
    #[inline(always)]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0..0xC000 => self.rom[usize::from(address)],
            0xC000 => self.command,
            0xE000..0xE100 => self.chip.read(address),
            _ => 0,
        }
    }

    fn write(&mut self, address: u16, value: u8, at: u64) {
        match address {
            0xC080..=0xC08D => {
                self.msm_to(at);
                self.msm.write(address as u8 & 15, value);
            }
            0xC0A0 => {
                let n = self.ay.latched();
                self.ay.write(value, at / 2);
                if n == 14 || n == 15 {
                    self.drum(usize::from(n) - 14, value, at);
                }
            }
            0xC0A1 => self.ay.address(value),
            0xC0D0 | 0xC0E0 => {
                self.dac = value;
                self.follow(at);
            }
            0xC0F8 => self.trap = false,
            0xC0F9 => self.rst75 = true,
            0xC0FA => self.irq = true,
            0xC0FF => self.command = 0,
            0xE000..0xE100 => self.chip.write(address, value),
            _ => {}
        }
    }

    fn input(&mut self, port: u8, at: u64) -> u8 {
        if port & 0xF8 == 0xE0 { self.chip.input(port, at) } else { 0 }
    }

    fn output(&mut self, port: u8, value: u8, at: u64) {
        if port & 0xF8 == 0xE0 {
            self.chip.output(port, value, at);
            self.follow(at);
        }
    }

    fn int(&mut self, _at: u64) -> bool {
        self.irq
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.irq = false;
        0xFF
    }
}

/// The processor and its board.
pub struct Sound {
    cpu: Cpu,
    board: Board,
    /// Sixtieths of a second, in which the cymbals fade.
    ticks: u64,
}

impl Sound {
    /// The board with its program and the MSM5232's clock, which a potentiometer sets.
    pub fn new(rom: Box<[u8; 0x10000]>, clock: u32) -> Self {
        Self {
            cpu: Cpu::new_8085(),
            board: Board {
                rom,
                chip: I8155::new(),
                command: 0,
                trap: false,
                rises: false,
                rst75: false,
                irq: false,
                ay: Ay::ay38910(),
                drums: [0; 2],
                cymbal: 0.0,
                hat: 0.0,
                dac: 0,
                dacs: [Level::new(64), Level::new(64)],
                msm: Msm5232::new(clock, [0.47e-6; 8]),
                msm_clock: u64::from(clock),
                msm_at: 0,
                volumes: [0.0; 4],
                tones: Stream::new(u64::from(clock / CLOCKS_PER_SAMPLE), DEFAULT_SAMPLE_RATE),
                cues: Cues::new(&BONGOS, 3),
            },
            ticks: 1,
        }
    }

    /// Runs to the 8085's cycle `until`.
    pub fn run_to(&mut self, until: u64) {
        let b = &mut self.board;
        while self.cpu.cycles() < until {
            while b.chip.next() <= self.cpu.cycles() {
                if b.chip.turn() && !b.trap {
                    (b.trap, b.rises) = (true, true);
                }
            }
            if std::mem::take(&mut b.rises) {
                self.cpu.trap(b);
            }
            self.cpu.step(b);
            if std::mem::take(&mut b.rst75) {
                self.cpu.rst75();
            }
            if self.cpu.cycles() >= self.ticks * (CLOCK / 60) {
                self.ticks += 1;
                b.msm_to(self.cpu.cycles());
                b.cymbal *= 0.94;
                b.hat *= 0.94;
            }
        }
        b.ay.run_to(until / 2);
        b.msm_to(until);
        b.cues.run_to(until, CLOCK);
        b.dacs.iter_mut().for_each(|d| d.run_to(until));
    }

    /// The game's command.
    pub fn command(&mut self, value: u8, at: u64) {
        self.run_to(at);
        self.board.command = value;
    }

    /// Adds the frame's sound.
    pub fn mix(&mut self, mixer: &mut AudioMixer) {
        let b = &mut self.board;
        b.ay.mix(mixer, 43);
        b.dacs.iter_mut().for_each(|d| d.mix(mixer, 358));
        mixer.mix_stream(&mut b.tones, (0.7 / 4.0 * 65_536.0) as i32);
        b.cues.mix(mixer, 54);
    }

    /// The reset pin.
    pub fn reset(&mut self) {
        let b = &mut self.board;
        self.cpu.reset();
        b.chip.reset();
        b.ay.reset();
        (b.trap, b.rises, b.rst75, b.irq, b.command) = (false, false, false, false, 0);
    }
}

impl Stateful for Sound {
    fn state(&mut self, io: &mut StateIo) {
        let b = &mut self.board;
        state_all!(io, self.cpu, self.ticks, b.chip, b.command, b.trap, b.rises, b.rst75, b.irq);
        state_all!(io, b.ay, b.drums, b.cymbal, b.hat, b.dac, b.msm, b.msm_at, b.volumes, b.tones);
        b.dacs.iter_mut().for_each(|d| d.state(io));
        b.cues.state(io);
    }
}
