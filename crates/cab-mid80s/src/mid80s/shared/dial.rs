//! A cabinet's dial on a gamepad: a stick turns it as far as it is pushed, the D-pad at an even
//! speed, and the mouse by its own movement.

use crate::{ArcadePad, FrameInput};

/// Steps a frame with a stick pushed fully.
const STICK: i32 = 12;
/// Steps a frame with the D-pad, in 1 / 256: MAME's speed for a key.
const PAD: i32 = 4 * 256 + 128;
/// How far a stick may rest from its centre.
const DEAD: i32 = 2_600;
/// Steps for a mouse movement across the whole picture.
const MOUSE: f32 = 256.0;

/// One player's dial.
#[derive(Clone, Copy, Debug, Default)]
pub struct Dial {
    /// Its place in 1 / 256 of a step.
    at: i32,
}

forge_state::state_struct!(Dial { at });

impl Dial {
    /// Turns it for a frame of `player`'s controls, to the right for what points right.
    pub fn turn(&mut self, input: &FrameInput, player: usize) {
        let [left, _, right, _] = input.axes[player].map(i32::from);
        let x = if left.abs() >= right.abs() { left } else { right };
        if x.abs() > DEAD {
            self.at += x * STICK * 256 / 32_767;
        } else {
            let held = |bit| i32::from(input.pads[player].has(bit));
            self.at += (held(ArcadePad::RIGHT) - held(ArcadePad::LEFT)) * PAD;
        }
        if player == 0 {
            self.at += (input.pointer.dx * MOUSE * 256.0) as i32;
        }
        self.at &= 0xFFFF;
    }

    /// Its counter.
    #[must_use]
    pub const fn count(&self) -> u8 {
        (self.at >> 8) as u8
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dial_turns_as_far_as_the_stick_and_stands_when_it_rests() {
        let mut dial = Dial::default();
        let mut input = FrameInput::default();
        input.axes[0][0] = 1_000;
        dial.turn(&input, 0);
        assert_eq!(dial.count(), 0);
        input.axes[0][0] = 32_767;
        dial.turn(&input, 0);
        assert_eq!(dial.count(), 12);
        input.axes[0][0] = -32_767;
        dial.turn(&input, 0);
        dial.turn(&input, 0);
        assert_eq!(dial.count(), 244);
    }
}
