//! The Namco 54XX noise generator of Pole Position, Galaga, Bosconian and Xevious, by what it does.
//!
//! The chip is an MB8844 with Namco's own program, which is neither needed nor read here. What
//! follows was measured from outside, on MAME 0.289 running the chip alone: commands went in through
//! the 06XX, and the output pins were sampled every half microsecond.
//!
//! - Commands are MAME's list (`namco/namco54.cpp`, BSD-3-Clause, Aaron Giles): `1x`, `2x` and `5x`
//!   play types A, B and C; `3x`, `4x` (4 bytes) and `6x` (5 bytes) set their parameters; `7x` is
//!   type C's volume.
//! - The program is one loop. Each turn steps two shift registers of 15 bits (the new bit is the
//!   inverted exclusive or of bits 3 and 14) and takes 90.5 cycles of 256 kHz and more for what
//!   plays: type A 22 for a 1, type B 15 for a 1, and each 6.5 and 3.5 while silent.
//! - Type A puts its bit times its level on pins 4 to 7. Type B turns its output over at each 0 to 1
//!   of its bit, so its noise is lower by an octave.
//! - The loop waits for the parameters of a command, with its outputs as they are. Pole Position
//!   sends `6x` and five bytes every 8 ms, which makes its explosions a third longer.
//! - Every 16 turns are a tick. A and B play at the fourth parameter's high nibble for `p0 + 1` ticks, are silent for `p1 + 1`, then play from its low nibble on, and lose a quarter of
//!   the level (rounded up) every `p2 + 1` ticks. The first three parameters have their low
//!   nibble first: `40` is 4 ticks and `04` 64.
//! - Type C adds its first parameter to a phase of 8 bits each turn, and its second one too when type
//!   A's bit is 1, and puts the phase's top bit on pins 17 to 20 at its level. `5x` plays it at the
//!   last parameter's high nibble for a count of turns (its low nibble, then the fourth's high and low
//!   ones; 0 stands for 256), then for the third parameter's ticks, and loses a quarter at a time as
//!   the others do. `7x` ends that and holds its own level. Parameters have their low nibble first.
//!   Which of the two bits it takes cannot be told from its sound.

/// Cycles a second of the program.
const HZ: u32 = 256_000;
/// Turns of the loop in a tick.
const TICK: u8 = 16;

/// Where a noise voice is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Phase {
    #[default]
    Off,
    Attack,
    Pause,
    Decay,
}

forge_state::state_enum!(Phase { Off, Attack, Pause, Decay });

/// A noise voice, type A or B.
#[derive(Clone, Copy, Debug)]
struct Noise {
    params: [u8; 4],
    phase: Phase,
    ticks: u16,
    level: u8,
    shift: u16,
    flip: bool,
}

forge_state::state_struct!(Noise { params, phase, ticks, level, shift, flip });

/// Ticks that a parameter stands for.
fn ticks(p: u8) -> u16 {
    u16::from(p.rotate_left(4)) + 1
}

impl Noise {
    const fn new(shift: u16) -> Self {
        Self { params: [0; 4], phase: Phase::Off, ticks: 0, level: 0, shift, flip: false }
    }

    fn play(&mut self) {
        self.phase = Phase::Attack;
        self.ticks = ticks(self.params[0]);
        self.level = self.params[3] >> 4;
    }

    fn tick(&mut self) {
        if self.phase == Phase::Off {
            return;
        }
        self.ticks = self.ticks.saturating_sub(1);
        if self.ticks > 0 {
            return;
        }
        let [_, pause, decay, volumes] = self.params;
        match self.phase {
            Phase::Attack => {
                (self.phase, self.level) = (Phase::Pause, 0);
                self.ticks = ticks(pause);
            }
            Phase::Pause => {
                (self.phase, self.level) = (Phase::Decay, volumes & 15);
                self.ticks = ticks(decay);
            }
            _ => {
                self.level -= self.level.div_ceil(4);
                self.ticks = ticks(decay);
            }
        }
        if self.phase == Phase::Decay && (self.level == 0 || decay == 0) {
            (self.phase, self.level) = (Phase::Off, 0);
        }
    }

    /// Steps the shift register. Returns its new bit.
    fn step(&mut self) -> bool {
        let bit = !(self.shift >> 3 ^ self.shift >> 14) & 1;
        self.flip ^= bit == 1 && self.shift & 1 == 0;
        self.shift = (self.shift << 1 | bit) & 0x7FFF;
        bit == 1
    }
}

/// The chip.
#[derive(Clone, Debug)]
pub struct Namco54xx {
    a: Noise,
    b: Noise,
    tone: [u8; 5],
    volume: u8,
    /// Turns of the loop until type C's level falls, 0 for never.
    fall: u16,
    /// The command whose parameters come, and how many came.
    command: u8,
    got: u8,
    /// Turns of this tick, and half cycles to the end of the loop's turn.
    turns: u8,
    turn: i32,
    phase: u8,
    /// Cycles not run yet, in parts of a cycle of the output's rate.
    part: u32,
    bit_a: bool,
}

forge_state::state_struct!(Namco54xx {
    a,
    b,
    tone,
    volume,
    fall,
    command,
    got,
    turns,
    turn,
    phase,
    part,
    bit_a
});

impl Default for Namco54xx {
    fn default() -> Self {
        Self::new()
    }
}

impl Namco54xx {
    /// The chip after a reset.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            a: Noise::new(1),
            b: Noise::new(0x2AA5),
            tone: [0; 5],
            volume: 0,
            fall: 0,
            command: 0,
            got: 0,
            turns: 0,
            turn: 0,
            phase: 0,
            part: 0,
            bit_a: false,
        }
    }

    /// A byte from the CPU.
    pub fn write(&mut self, data: u8) {
        let at = usize::from(self.got);
        let count = match self.command {
            3 => {
                self.a.params[at] = data;
                4
            }
            4 => {
                self.b.params[at] = data;
                4
            }
            6 => {
                self.tone[at] = data;
                5
            }
            _ => {
                match data >> 4 {
                    1 => self.a.play(),
                    2 => self.b.play(),
                    command @ (3 | 4 | 6) => (self.command, self.got) = (command, 0),
                    5 => {
                        let [_, _, decay, hold, level] = self.tone;
                        let hold = u16::from(hold.rotate_left(4) & 0xF0 | hold >> 4) << 4
                            | u16::from(level & 15);
                        self.volume = level >> 4;
                        self.fall = if hold & 0xFFF == 0 { 256 } else { hold & 0xFFF }
                            + u16::from(decay.rotate_left(4)) * u16::from(TICK);
                    }
                    7 => (self.volume, self.fall) = (data & 15, 0),
                    _ => {}
                }
                return;
            }
        };
        self.got += 1;
        if self.got == count {
            self.command = 0;
        }
    }

    /// Whether every output is 0 and stays so without a command.
    #[must_use]
    pub fn silent(&self) -> bool {
        self.a.phase == Phase::Off && self.b.phase == Phase::Off && self.volume == 0
    }

    /// Runs for one output sample of `hz`. Returns the three outputs: pins 4 to 7 (type A), 8 to 11
    /// (type B) and 17 to 20 (type C).
    pub fn sample(&mut self, hz: u32) -> [u8; 3] {
        self.part += HZ;
        let cycles = (self.part / hz) as i32;
        self.part %= hz;
        if self.command == 0 {
            self.turn -= 2 * cycles;
        }
        while self.turn <= 0 {
            self.turns += 1;
            if self.turns == TICK {
                self.turns = 0;
                self.a.tick();
                self.b.tick();
            }
            self.bit_a = self.a.step();
            let bit_b = self.b.step();
            self.turn += 181;
            self.turn += match (self.a.phase == Phase::Off, self.bit_a) {
                (true, _) => 13,
                (false, true) => 44,
                _ => 0,
            };
            self.turn += match (self.b.phase == Phase::Off, bit_b) {
                (true, _) => 7,
                (false, true) => 30,
                _ => 0,
            };
            self.phase = self.phase.wrapping_add(self.tone[0].rotate_left(4));
            if self.bit_a {
                self.phase = self.phase.wrapping_add(self.tone[1].rotate_left(4));
            }
            if self.fall > 0 {
                self.turn += 9;
                self.fall -= 1;
                if self.fall == 0 {
                    let decay = u16::from(self.tone[2].rotate_left(4));
                    self.volume -= if decay == 0 { self.volume } else { self.volume.div_ceil(4) };
                    self.fall = if self.volume == 0 { 0 } else { decay * u16::from(TICK) };
                }
            }
        }
        [
            if self.bit_a { self.a.level } else { 0 },
            if self.b.flip { self.b.level } else { 0 },
            if self.phase & 0x80 != 0 { self.volume } else { 0 },
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The highest level of type B in each 6.5 ms after `20`.
    fn levels(params: [u8; 4], periods: usize) -> Vec<u8> {
        let mut n = Namco54xx::new();
        for b in [0x40, params[0], params[1], params[2], params[3], 0x20] {
            n.write(b);
        }
        (0..periods).map(|_| (0..208).map(|_| n.sample(32_000)[1]).max().unwrap()).collect()
    }

    #[test]
    fn a_noise_attacks_pauses_and_loses_a_quarter_at_a_time() {
        let l = levels([0x40, 0x20, 0x10, 0xF6], 30);
        // About 5 ticks of 6.5 ms, then 3 silent ones.
        assert_eq!(l[..4], [15; 4]);
        assert_eq!(l[6], 0);
        let mut decay = l[8..].to_vec();
        decay.dedup();
        assert_eq!(decay, [6, 4, 3, 2, 1, 0]);
    }

    #[test]
    fn everything_waits_for_a_command_s_parameters() {
        let mut n = Namco54xx::new();
        for b in [0x73, 0x60, 0x80, 0, 0, 0, 0x73, 0x60] {
            n.write(b);
        }
        assert!((0..4000).all(|_| n.sample(32_000) == [0; 3]));
    }

    #[test]
    fn type_c_played_holds_and_loses_a_quarter_at_a_time() {
        let mut n = Namco54xx::new();
        for b in [0x60, 0x08, 0x04, 0x21, 0x00, 0xF1, 0x50] {
            n.write(b);
        }
        // One turn and 18 ticks for the first level, 18 ticks for each other one: 118 ms.
        let mut seen: Vec<(usize, u8)> = Vec::new();
        for ms in 0..1000 {
            let level = (0..32).map(|_| n.sample(32_000)[2]).max().unwrap();
            if level > 0 && seen.last().is_none_or(|l| l.1 != level) {
                seen.push((ms, level));
            }
        }
        assert_eq!(seen.iter().map(|s| s.1).collect::<Vec<_>>(), [15, 11, 8, 6, 4, 3, 2, 1]);
        assert!(seen.windows(2).all(|w| (115..122).contains(&(w[1].0 - w[0].0))), "{seen:?}");
        assert!(n.silent());
    }

    #[test]
    fn type_c_is_a_tone_as_loud_as_its_volume() {
        let mut n = Namco54xx::new();
        assert!(n.silent());
        for b in [0x79, 0x60, 0x06, 0, 0, 0, 0] {
            n.write(b);
        }
        let mut out: Vec<u8> = (0..4000).map(|_| n.sample(32_000)[2]).collect();
        assert!(!n.silent());
        out.dedup();
        assert!(out.iter().all(|&v| v == 9 || v == 0) && out.len() > 100);
    }
}
