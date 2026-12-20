//! The sound boards of discrete circuits that Space Fury, Eliminator and Zektor have, with Zektor's
//! AY-3-8912.
//!
//! Ported from MAME 0.289's `src/mame/sega/segag80.cpp` (`BSD-3-Clause`, Aaron Giles); the
//! circuits are `nl_spacfury.cpp` and `nl_elim.cpp` (`CC0-1.0`, Aaron Giles).

use forge_state::{StateIo, Stateful};
use forge_ym2149::Ym2149;

use crate::circuit::{Circuit, RATE};

/// The PSG's clock, the processor's divided by 2.
const PSG_CLOCK: u64 = super::CLOCK / 2;

/// What each of the AY-3-8912's sixteen levels is as a resistance to its supply, in ohms, as
/// MAME's `src/devices/sound/ay8910.cpp` (`BSD-3-Clause`, Couriersud) measured them.
const LEVELS: [f64; 16] = [
    15950.0, 15350.0, 15090.0, 14760.0, 14275.0, 13620.0, 12890.0, 11370.0, 10600.0, 8590.0,
    7190.0, 5985.0, 4820.0, 3945.0, 3017.0, 2345.0,
];

/// An AY-3-8912, and the voltage that its three outputs make together over 680 ohms.
struct Psg {
    chip: Ym2149,
    address: u8,
    /// Its clocks so far.
    at: u64,
    input: usize,
}

impl Psg {
    fn volts(&self) -> f64 {
        let g: f64 = (0..3).map(|c| 1.0 / LEVELS[usize::from(self.chip.channel(c) & 15)]).sum();
        5.0 * g / (g + 1.0 / 680.0)
    }
}

/// A board.
pub struct Effects {
    circuit: Circuit,
    /// The circuit at power on.
    fresh: Circuit,
    /// The inputs that each bit of its two ports sets.
    inputs: [[Option<usize>; 8]; 2],
    ports: [u8; 2],
    psg: Option<Psg>,
    /// What a volt is in the samples.
    gain: f64,
    /// Samples so far.
    at: u64,
    out: Vec<i16>,
}

impl Effects {
    /// The board that the circuit in `netlist` is, a volt of which is `gain` of full scale.
    pub fn new(netlist: &str, gain: f64) -> Self {
        let circuit = Circuit::new(netlist, RATE, &[]).expect("the board's netlist is read");
        let port =
            |name: &str| std::array::from_fn(|bit| circuit.input(&format!("I_{name}_D{bit}")));
        let inputs = [port("LO"), port("HI")];
        let psg = circuit.voltage("AY").map(|input| Psg {
            chip: Ym2149::ay38910(),
            address: 0,
            at: 0,
            input,
        });
        Self {
            fresh: circuit.clone(),
            circuit,
            inputs,
            ports: [0; 2],
            psg,
            gain: gain * 32_767.0,
            at: 0,
            out: Vec::with_capacity(2048),
        }
    }

    /// Power on again.
    pub fn reset(&mut self) {
        self.circuit = self.fresh.clone();
        self.ports = [0; 2];
        self.at = 0;
        if let Some(p) = &mut self.psg {
            (p.chip, p.address, p.at) = (Ym2149::ay38910(), 0, 0);
        }
    }

    /// Starts a frame of sound.
    pub fn begin_frame(&mut self) {
        self.out.clear();
    }

    /// Runs up to the processor's clock `at`.
    pub fn run_to(&mut self, at: u64) {
        let due = at * u64::from(RATE) / super::CLOCK;
        while self.at < due {
            if let Some(p) = &mut self.psg {
                let to = self.at * PSG_CLOCK / u64::from(RATE);
                // The mean over the sample, of as many parts as its tones need.
                let mut sum = 0.0;
                let from = p.at;
                for part in 1..=4 {
                    let until = from + (to - from) * part / 4;
                    p.chip.clock_many((until - p.at) as u32);
                    p.at = until;
                    sum += p.volts();
                }
                self.circuit.set_volts(p.input, sum / 4.0);
            }
            self.at += 1;
            let v = self.circuit.step() * self.gain;
            self.out.push(v.clamp(-32_768.0, 32_767.0) as i16);
        }
    }

    /// Writes port 0 or 1 at the processor's clock `at`.
    pub fn write(&mut self, port: usize, value: u8, at: u64) {
        self.run_to(at);
        let changed = std::mem::replace(&mut self.ports[port], value) ^ value;
        for bit in 0..8 {
            if changed >> bit & 1 != 0
                && let Some(input) = self.inputs[port][bit]
            {
                self.circuit.set(input, value >> bit & 1 != 0);
            }
        }
    }

    /// Writes the PSG's address (0) or data (1).
    pub fn write_psg(&mut self, data: bool, value: u8, at: u64) {
        self.run_to(at);
        if let Some(p) = &mut self.psg {
            if data {
                p.chip.write(p.address & 15, value);
            } else {
                p.address = value;
            }
        }
    }

    /// The frame's samples so far.
    pub fn samples(&self) -> &[i16] {
        &self.out
    }
}

impl Stateful for Effects {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SGFX", 1, |io, _| {
            self.circuit.state(io);
            self.ports.state(io);
            if let Some(p) = &mut self.psg {
                p.chip.state(io);
                p.address.state(io);
                p.at.state(io);
            }
            self.at.state(io);
        });
    }
}
