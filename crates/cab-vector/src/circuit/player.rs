//! A circuit that a processor's writes play: it catches up with the processor at each of them.

use forge_state::{StateIo, Stateful};

use super::{Circuit, RATE};

/// The share of the way to the output that its resting level goes in a sample: 5 Hz.
const COUPLING: f64 = std::f64::consts::TAU * 5.0 / RATE as f64;

/// A circuit on a board.
#[derive(Clone, Debug)]
pub struct Player {
    /// The circuit.
    pub circuit: Circuit,
    /// The same at power on.
    fresh: Circuit,
    /// The processor's clock, as cycles in so many seconds.
    clock: (u64, u64),
    /// What a volt is in the samples.
    gain: f64,
    /// The output's resting level, which no loudspeaker's capacitor lets through.
    rest: f64,
    /// Samples so far.
    at: u64,
    out: Vec<i16>,
}

impl Player {
    /// The circuit in `netlist`, a volt of which is `gain` of full scale, beside a processor that runs
    /// `clock.0` cycles in `clock.1` seconds.
    ///
    /// # Panics
    /// When the netlist cannot be read: it is a part of the program.
    pub fn new(netlist: &str, proms: &[&[u8]], gain: f64, clock: (u64, u64)) -> Self {
        let circuit = Circuit::new(netlist, RATE, proms).expect("the board's netlist is read");
        Self {
            fresh: circuit.clone(),
            circuit,
            clock,
            gain: gain * 32_767.0,
            rest: 0.0,
            at: 0,
            out: Vec::with_capacity(2048),
        }
    }

    /// Power on again.
    pub fn reset(&mut self) {
        self.circuit = self.fresh.clone();
        self.rest = 0.0;
        self.at = 0;
    }

    /// Starts a frame of sound.
    pub fn begin_frame(&mut self) {
        self.out.clear();
    }

    /// Samples so far.
    pub fn at(&self) -> u64 {
        self.at
    }

    /// Samples due by the processor's cycle `cycle`.
    pub fn due(&self, cycle: u64) -> u64 {
        let seconds = u128::from(cycle) * u128::from(self.clock.1);
        (seconds * u128::from(RATE) / u128::from(self.clock.0)) as u64
    }

    /// Plays one sample.
    #[inline(always)]
    pub fn step(&mut self) {
        self.at += 1;
        let v = self.circuit.step() * self.gain;
        self.rest += (v - self.rest) * COUPLING;
        self.out.push((v - self.rest).clamp(-32_768.0, 32_767.0) as i16);
    }

    /// Runs up to the processor's cycle `cycle`.
    pub fn run_to(&mut self, cycle: u64) {
        let due = self.due(cycle);
        while self.at < due {
            self.step();
        }
    }

    /// Sets a logic input at the processor's cycle `cycle`.
    pub fn set(&mut self, input: usize, level: bool, cycle: u64) {
        self.run_to(cycle);
        let (clock, seconds) = (u128::from(self.clock.0), u128::from(self.clock.1));
        let part = (u128::from(cycle) * seconds * u128::from(RATE)) % clock;
        self.circuit.set_at(part as f64 / clock as f64, input, level);
    }

    /// The frame's samples so far.
    pub fn samples(&self) -> &[i16] {
        &self.out
    }
}

impl Stateful for Player {
    fn state(&mut self, io: &mut StateIo) {
        self.circuit.state(io);
        self.rest.state(io);
        self.at.state(io);
    }
}
