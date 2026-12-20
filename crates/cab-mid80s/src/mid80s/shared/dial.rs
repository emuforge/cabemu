//! A cabinet's dial on a gamepad: a stick turns it as far as it is pushed, the D-pad at an even
//! speed, and the mouse by its own movement.

use crate::{ArcadePad, FrameInput};

/// How far a stick may rest from its centre.
const DEAD: i32 = 2_600;

/// How fast a dial turns, in 1 / 256 of a step.
#[derive(Clone, Copy, Debug)]
pub struct Gear {
    /// A frame, with a stick pushed fully.
    pub stick: i32,
    /// A frame, with the D-pad.
    pub pad: i32,
    /// For a mouse movement across the whole picture.
    pub mouse: f32,
}

/// One player's dial.
#[derive(Clone, Copy, Debug, Default)]
pub struct Dial {
    /// Its place in 1 / 256 of a step.
    at: i32,
}

forge_state::state_struct!(Dial { at });

impl Dial {
    /// Turns it for a frame of `player`'s controls, to the right for what points right; `x` is the
    /// stick's place.
    pub fn turn(&mut self, input: &FrameInput, player: usize, x: i16, gear: Gear) {
        let x = i32::from(x);
        if x.abs() > DEAD {
            self.at += x * gear.stick / 32_767;
        } else {
            let held = |bit| i32::from(input.pads[player].has(bit));
            self.at += (held(ArcadePad::RIGHT) - held(ArcadePad::LEFT)) * gear.pad;
        }
        if player == 0 {
            self.at += (input.pointer.dx * gear.mouse) as i32;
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
        let gear = Gear { stick: 12 * 256, pad: 256, mouse: 0.0 };
        let mut dial = Dial::default();
        let input = FrameInput::default();
        dial.turn(&input, 0, 1_000, gear);
        assert_eq!(dial.count(), 0);
        dial.turn(&input, 0, 32_767, gear);
        assert_eq!(dial.count(), 12);
        dial.turn(&input, 0, -32_767, gear);
        dial.turn(&input, 0, -32_767, gear);
        assert_eq!(dial.count(), 244);
    }
}
