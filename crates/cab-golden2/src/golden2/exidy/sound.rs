//! Exidy's sound board: a 6502 with a RIOT, a PIA to the game board, an 8253 that plays music, a
//! 6840 with noise for the effects and, on Mouse Trap's, a Z80 that clocks speech into an MC3417.
//!
//! Port of MAME 0.289's `src/mame/shared/exidysound.cpp` by Aaron Giles (BSD-3-Clause). The 6840's
//! half is the same as on Stern's boards, whose [`Effects`] it uses.

use cab_early80s::early80s::stern::effects::Effects;
use cab_rom::LoadedRomSet;
use cab_sched::AudioMixer;
use forge_6502::{Bus, Cpu, Variant};
use forge_hc55516::{CvsdParams, CvsdVariant, Hc55516};
use forge_riot::Riot;
use forge_state::{StateIo, Stateful};

use crate::kit::mos6502::{self, Side};
use crate::kit::pia::{Half, Pia};
use crate::kit::pit::Pit;
use crate::kit::region_in;
use crate::state_all;

/// The 6502's clock, the E clock of the chips around it: 3.579545 MHz over 4.
pub const CLOCK: u64 = 894_886;
/// E clocks in a sample of the music, as in one of the effects.
const BIN: u64 = 8;
/// One voice at full volume.
const FULL: i32 = 32_767 / 6;

/// The MC3417's filters, which are parts around the chip: 4.8 ms for the slope, 2.9 ms for the
/// signal. Nobody has published the board's values; these were fitted to the sound that MAME's chip
/// makes of the game's speech.
const CVSD: CvsdParams = CvsdParams {
    shift_bits: 3,
    syl_decay_q16: 64_644,
    int_decay_q16: 64_059,
    syl_charge: 125 << 8,
    syl_max: 5_380 << 8,
    min_step: 102 << 8,
};

/// The speech half of Mouse Trap's board.
struct Speech {
    cpu: forge_z80::Cpu,
    side: SpeechSide,
    /// Held in reset by the RIOT's port A.
    reset: bool,
    filters: [LowPass; 2],
    out: Vec<i16>,
    /// Edges of the sample clock so far.
    edges: u64,
}

struct SpeechSide {
    rom: Box<[u8; 0x4000]>,
    /// What the 6502 asks for.
    command: u8,
    chip: Hc55516,
    digit: bool,
    busy: bool,
    edges: u64,
}

/// Edges of the 555's clock by the Z80's cycle `at`: 1 / (0.693 * (2.4k + 2 * 20k) * 2200 pF) Hz.
fn edges(at: u64) -> u64 {
    // 2 * 15,469.43 Hz over 1,789,772.5 Hz.
    (u128::from(at) * 3_093_886 / 178_977_250) as u64
}

impl forge_z80::Bus for SpeechSide {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        self.rom[usize::from(address & 0x3FFF)]
    }

    fn write(&mut self, _address: u16, _value: u8, _at: u64) {}

    fn input(&mut self, port: u16, at: u64) -> u8 {
        let mut v = 0xFF;
        if port & 0x80 == 0 {
            let c = self.command;
            v = v & 0xF0 | c & 8 | (c & 1) << 2 | c >> 1 & 2 | c >> 1 & 1;
        }
        if port & 0x40 == 0 {
            v = v & 0x7F | ((edges(at) & 1) as u8) << 7;
        }
        v
    }

    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        if port & 0x10 == 0 {
            self.digit = value & 1 != 0;
        }
        if port & 0x20 == 0 {
            self.busy = value & 1 != 0;
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        false
    }

    fn next_interrupt(&mut self, _at: u64) -> u64 {
        u64::MAX
    }
}

/// A multiple-feedback low pass: 10k, 3.9k, 18k, 20 nF and 2.2 nF, at the sample clock's edges.
#[derive(Clone, Copy, Default)]
struct LowPass {
    x: [f64; 2],
    y: [f64; 2],
}

impl LowPass {
    fn step(&mut self, input: f64) -> f64 {
        const RATE: f64 = 30_938.86;
        let (r1, r2, r3, c1, c2) = (10_000.0f64, 3_900.0f64, 18_000.0f64, 20e-9f64, 2.2e-9f64);
        // Continuous: -g w^2 / (s^2 + s w / q + w^2), through the bilinear transform.
        let root = (r2 * r3 * c1 * c2).sqrt();
        let gain = r3 / r1;
        let q = root / (r3 * c2 + r2 * c2 + r2 * c2 * gain);
        let k = (1.0 / root / (2.0 * RATE)).tan();
        let den = 1.0 + k / q + k * k;
        let b = k * k / den;
        let a1 = 2.0 * (k * k - 1.0) / den;
        let a2 = (1.0 - k / q + k * k) / den;
        // The two stages' signs cancel.
        let y = gain * b * (input + 2.0 * self.x[0] + self.x[1]) - a1 * self.y[0] - a2 * self.y[1];
        self.x = [input, self.x[0]];
        self.y = [if y.abs() < 1e-6 { 0.0 } else { y }, self.y[0]];
        y
    }
}

impl Speech {
    fn run_to(&mut self, at: u64) {
        while self.edges < edges(at) {
            // Up to the next edge.
            let next = ((self.edges + 1) * 178_977_250).div_ceil(3_093_886);
            self.run_cpu(next.min(at));
            self.edges += 1;
            if let Some(s) = self.side.clock(self.edges & 1 != 0) {
                self.side.chip.last_sample = s;
            }
            let mut v = f64::from(self.side.chip.last_sample) * 0.3086;
            for f in &mut self.filters {
                v = f.step(v);
            }
            self.out.push(v.clamp(-32_768.0, 32_767.0) as i16);
        }
        self.run_cpu(at);
    }

    fn run_cpu(&mut self, until: u64) {
        if self.reset {
            self.cpu.set_cycles(self.cpu.cycles().max(until));
        } else {
            self.cpu.run(&mut self.side, until);
        }
    }

    fn command(&mut self, value: u8) {
        self.side.command = value;
        let reset = value & 0x10 == 0;
        if reset && !self.reset {
            self.cpu.reset();
        }
        self.reset = reset;
    }
}

impl SpeechSide {
    fn clock(&mut self, level: bool) -> Option<i16> {
        self.edges += 1;
        self.chip.set_digit(self.digit);
        self.chip.set_clock(level)
    }
}

/// Carries C2 of one port to C1 of the other.
fn cross(from: &mut Half, to: &mut Half) {
    if from.take_strobe() {
        to.set_c1(false);
        to.set_c1(true);
    }
    to.set_c1(from.c2());
}

/// What is on the 6502's bus.
pub struct Chips {
    rom: Box<[u8; 0x8000]>,
    riot: Riot,
    riot_at: u64,
    /// The cycle at which the RIOT's timer next asks for an interrupt.
    riot_due: u64,
    /// The board's own PIA and the game board's, whose ports meet.
    pub pia: Pia,
    /// The game board's PIA.
    pub game: Pia,
    pit: Pit,
    pit_at: u64,
    music: Vec<i16>,
    part: [u32; 2],
    effects: Effects,
    now: u64,
    speech: Option<Speech>,
}

impl Chips {
    fn riot_sync(&mut self) {
        self.riot.tick((self.now - self.riot_at) as u32);
        self.riot_at = self.now;
    }

    fn riot_plan(&mut self) {
        self.riot_due = self.now + u64::from(self.riot.clocks_to_underflow());
    }

    /// Runs the music to the present, two of its clocks to each of the CPU's.
    fn music_sync(&mut self) {
        while self.pit_at < self.now {
            let n = (self.now - self.pit_at).min(BIN - u64::from(self.part[1]));
            let high: u32 = self.pit.run(2 * n as u32).iter().sum();
            self.part[0] += high;
            self.part[1] += n as u32;
            self.pit_at += n;
            if u64::from(self.part[1]) == BIN {
                self.music.push((self.part[0] as i32 * FULL / (2 * BIN as i32)) as i16);
                self.part = [0; 2];
            }
        }
    }

    /// Carries the levels between the two PIAs until nothing changes.
    fn join(&mut self) {
        for _ in 0..4 {
            let before = (self.pia, self.game);
            let (own, game) = (&mut self.pia, &mut self.game);
            own.b.set_pins(game.a.out());
            own.a.set_pins(game.b.out());
            game.b.set_pins(own.a.out());
            game.a.set_pins(own.b.out());
            cross(&mut game.a, &mut own.b);
            cross(&mut game.b, &mut own.a);
            cross(&mut own.a, &mut game.b);
            cross(&mut own.b, &mut game.a);
            if before == (self.pia, self.game) {
                break;
            }
        }
    }

    fn ram_or_register(&mut self, address: u16, value: Option<u8>) -> u8 {
        let register = address & 0x0800 != 0;
        if !register {
            if let Some(v) = value {
                self.riot.write_ram(address & 0x7F, v);
            }
            return self.riot.read_ram(address & 0x7F);
        }
        self.riot_sync();
        if let Some(s) = &mut self.speech {
            s.run_to(2 * self.now);
            self.riot.set_port_b_in(0xFE | u8::from(s.side.busy));
        }
        let out = match value {
            Some(v) => {
                self.riot.write_reg(address & 0x1F, v);
                0
            }
            None => self.riot.read_reg(address & 0x1F),
        };
        if let Some(s) = &mut self.speech {
            s.command(self.riot.port_a_pins());
        }
        self.riot_plan();
        out
    }
}

impl Bus for Chips {
    fn read(&mut self, address: u16) -> u8 {
        self.now += 1;
        let a = address & 0x7FFF;
        match a >> 11 {
            0 | 1 => self.ram_or_register(a, None),
            2 => {
                let v = self.pia.read(a & 3);
                self.join();
                v
            }
            5 => {
                self.effects.run_to(self.now);
                self.effects.read((a & 7) as u8)
            }
            0xB.. => self.rom[usize::from(a)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8) {
        self.now += 1;
        let a = address & 0x7FFF;
        match a >> 11 {
            0 | 1 => {
                self.ram_or_register(a, Some(value));
            }
            2 => {
                self.pia.write(a & 3, value);
                self.join();
            }
            3 => {
                self.music_sync();
                self.pit.write(a & 3, value);
            }
            5 => {
                self.effects.run_to(self.now);
                self.effects.write((a & 7) as u8, value);
            }
            6 => {
                self.effects.run_to(self.now);
                // The latch takes the address where Stern's board has the two high data bits.
                self.effects.write_latch((a as u8 & 3) << 6 | value & 0x3F);
            }
            _ => {}
        }
    }

    fn irq(&mut self) -> bool {
        if self.now >= self.riot_due {
            self.riot_sync();
            self.riot_plan();
        }
        self.riot.irq() || self.pia.a.irq() || self.pia.b.irq()
    }
}

impl Side for Chips {
    fn now(&self) -> u64 {
        self.now
    }

    fn quiet_until(&self, until: u64) -> u64 {
        until.min(self.riot_due)
    }

    fn peek(&self, address: u16) -> Option<u8> {
        let a = address & 0x7FFF;
        match a >> 11 {
            0 => Some(self.riot.read_ram(a & 0x7F)),
            0xB.. => Some(self.rom[usize::from(a)]),
            _ => None,
        }
    }

    fn pass(&mut self, cycles: u64) {
        self.now += cycles;
    }
}

/// The sound board.
pub struct SoundBoard {
    cpu: Cpu,
    /// What is on the 6502's bus.
    pub chips: Chips,
}

impl SoundBoard {
    /// The board with the set's ROMs.
    ///
    /// # Errors
    /// When the set has no sound program.
    pub fn new(set: &LoadedRomSet) -> Result<Self, String> {
        let speech = match set.region("soundbd:cvsdcpu") {
            Some(_) => Some(Speech {
                cpu: crate::z80::power_on(),
                side: SpeechSide {
                    rom: region_in(set, "soundbd:cvsdcpu")?,
                    command: 0,
                    chip: Hc55516::with_params(CvsdVariant::Mc3417, CVSD),
                    digit: false,
                    busy: false,
                    edges: 0,
                },
                reset: false,
                filters: [LowPass::default(); 2],
                out: Vec::new(),
                edges: 0,
            }),
            None => None,
        };
        let mut chips = Chips {
            rom: region_in(set, "soundbd:audiocpu")?,
            riot: Riot::new(),
            riot_at: 0,
            riot_due: 0,
            pia: Pia::default(),
            game: Pia::default(),
            pit: Pit::default(),
            pit_at: 0,
            music: Vec::new(),
            part: [0; 2],
            effects: Effects::default(),
            now: mos6502::START,
            speech,
        };
        chips.riot.set_port_a_in(0xFF);
        chips.riot_plan();
        Ok(Self { cpu: Cpu::new(Variant::Nmos), chips })
    }

    /// Runs the 6502 to its cycle `until`.
    pub fn run_to(&mut self, until: u64) {
        mos6502::run("soundbd:audiocpu", &mut self.cpu, &mut self.chips, until);
    }

    /// The game board reads its PIA.
    pub fn game_read(&mut self, reg: u16) -> u8 {
        let v = self.chips.game.read(reg);
        self.chips.join();
        v
    }

    /// The game board writes its PIA.
    pub fn game_write(&mut self, reg: u16, value: u8) {
        self.chips.game.write(reg, value);
        self.chips.join();
    }

    /// Ends a frame at the cycle `until`.
    pub fn end_frame(&mut self, until: u64) {
        self.run_to(until);
        let c = &mut self.chips;
        c.music_sync();
        c.effects.run_to(c.now);
        if let Some(s) = &mut c.speech {
            s.run_to(2 * c.now);
        }
    }

    /// Adds the frame's sound.
    pub fn mix(&mut self, mixer: &mut AudioMixer) {
        let c = &mut self.chips;
        mixer.mix_resampled_mono(&c.music, 128);
        mixer.mix_resampled_mono(c.effects.output(), 128);
        c.music.clear();
        c.effects.begin_frame();
        if let Some(s) = &mut c.speech {
            mixer.mix_resampled_mono(&s.out, 256);
            s.out.clear();
        }
    }

    /// The reset pin.
    pub fn reset(&mut self) {
        self.cpu.reset();
        let c = &mut self.chips;
        c.riot.reset();
        c.riot_plan();
        c.pia.reset();
        c.game.reset();
        c.effects.reset();
    }
}

impl Stateful for SoundBoard {
    fn state(&mut self, io: &mut StateIo) {
        let c = &mut self.chips;
        state_all!(
            io, self.cpu, c.riot, c.riot_at, c.riot_due, c.pia, c.game, c.pit, c.pit_at, c.part,
            c.effects, c.now
        );
        if let Some(s) = &mut c.speech {
            state_all!(io, s.cpu, s.reset, s.edges, s.side.command, s.side.chip, s.side.digit);
            state_all!(io, s.side.busy, s.side.edges);
            for f in &mut s.filters {
                state_all!(io, f.x, f.y);
            }
        }
        if io.loading() {
            c.part[1] %= BIN as u32;
            c.part[0] = c.part[0].min(6 * BIN as u32);
        }
    }
}
