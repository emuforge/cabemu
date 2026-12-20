//! Potentiometer sticks on an ADC0809.

use cab_board::{ArcadePad, FrameInput};
use forge_state::{StateIo, Stateful};

/// Player `p`'s stick as two voltages from `$10` to `$F0`, higher to the right and to the
/// bottom, and `$80` at rest. The D-pad pushes it fully.
#[must_use]
pub fn volts(input: &FrameInput, p: usize) -> (u8, u8) {
    let way = |less, more, axis: i16| match (input.pads[p].has(less), input.pads[p].has(more)) {
        (true, false) => 0x10,
        (false, true) => 0xF0,
        // A stick that rests a little off its centre is at rest.
        _ if axis.unsigned_abs() < 2_500 => 0x80,
        _ => (0x80 + i32::from(axis) * 0x70 / 32767) as u8,
    };
    let [x, y, ..] = input.axes[p];
    // An axis is above zero when the stick is pushed up.
    let down = y.saturating_neg();
    (way(ArcadePad::LEFT, ArcadePad::RIGHT, x), way(ArcadePad::UP, ArcadePad::DOWN, down))
}

/// The converter: a read takes the last result, and starts the conversion of an input.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Converter {
    /// What is on its inputs.
    pub inputs: [u8; 4],
    /// Cycles of the processor in a conversion.
    time: u64,
    given: u8,
    coming: u8,
    ready_at: u64,
}

impl Converter {
    /// A converter that takes `time` of the processor's cycles, with nothing on its inputs.
    #[must_use]
    pub const fn new(time: u64) -> Self {
        Self { inputs: [0xFF; 4], time, given: 0, coming: 0, ready_at: 0 }
    }

    /// Whether it is done at cycle `at`.
    #[must_use]
    pub const fn done(&self, at: u64) -> bool {
        at >= self.ready_at
    }

    /// The last result at cycle `at`; the conversion of input `next` starts.
    pub fn read(&mut self, next: usize, at: u64) -> u8 {
        let v = self.result(at);
        self.start(next, at);
        v
    }

    /// The last result at cycle `at`.
    pub fn result(&mut self, at: u64) -> u8 {
        if self.done(at) {
            self.given = self.coming;
        }
        self.given
    }

    /// Starts the conversion of input `next`.
    pub fn start(&mut self, next: usize, at: u64) {
        self.result(at);
        self.coming = self.inputs.get(next).copied().unwrap_or(0xFF);
        self.ready_at = at + self.time;
    }
}

impl Stateful for Converter {
    fn state(&mut self, io: &mut StateIo) {
        self.inputs.state(io);
        self.given.state(io);
        self.coming.state(io);
        self.ready_at.state(io);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stick_rests_in_the_middle_and_the_d_pad_pushes_it_fully() {
        let mut input = FrameInput::default();
        assert_eq!(volts(&input, 0), (0x80, 0x80));
        input.axes[0] = [2_000, 32767, 0, 0];
        assert_eq!(volts(&input, 0), (0x80, 0x10));
        input.pads[0] = ArcadePad(ArcadePad::RIGHT);
        assert_eq!(volts(&input, 0), (0xF0, 0x10));
        input.axes[0] = [0; 4];
        input.pads[0] = ArcadePad(ArcadePad::UP);
        assert_eq!(volts(&input, 0), (0x80, 0x10), "the D-pad goes the same way");
    }

    #[test]
    fn a_conversion_is_read_when_the_next_one_starts() {
        let mut c = Converter::new(100);
        c.inputs = [1, 2, 3, 4];
        c.read(1, 0);
        assert!(!c.done(99));
        assert_eq!(c.read(2, 100), 2);
        assert_eq!(c.read(3, 150), 2, "too early");
    }
}
