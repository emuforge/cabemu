//! A dial without stops, or one way of a trackball, on a gamepad, a mouse and a finger.

use forge_state::{StateIo, Stateful};

use crate::{ArcadePad, FrameInput};

/// A counter that a dial turns.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Dial {
    /// The place in 256ths of a count.
    at: i32,
    /// Counts a frame, in 256ths, with the stick all the way over.
    speed: i32,
    /// Counts, in 256ths, for a mouse's move across the whole picture.
    mouse: i32,
}

impl Dial {
    /// A dial that the stick turns by `speed` counts a frame at most, and the mouse by `mouse`
    /// counts for the whole picture; below zero they turn it down.
    pub fn new(speed: f32, mouse: f32) -> Self {
        Self { at: 0, speed: (speed * 256.0) as i32, mouse: (mouse * 256.0) as i32 }
    }

    /// Turns by an axis of a stick, by two buttons and by a share of the picture.
    pub fn turn_by(&mut self, axis: i16, less: bool, more: bool, moved: f32) {
        let x = i32::from(axis);
        let push = if x.abs() > 3_000 {
            // Finer near the middle.
            let t = i64::from(x.abs() - 3_000);
            let full = i64::from(32_767 - 3_000);
            (256 * t * (t + full) / (2 * full * full)) as i32 * x.signum()
        } else {
            128 * (i32::from(more) - i32::from(less))
        };
        self.at = self.at.wrapping_add(self.speed * push / 256);
        self.at = self.at.wrapping_add((moved.clamp(-1.0, 1.0) * self.mouse as f32) as i32);
    }

    /// Turns by player `p`'s left stick, D-pad or the mouse, across.
    pub fn turn(&mut self, input: &FrameInput, p: usize, mouse: bool) {
        let pad = input.pads[p];
        let moved = if mouse { input.pointer.dx } else { 0.0 };
        let (less, more) = (pad.has(ArcadePad::LEFT), pad.has(ArcadePad::RIGHT));
        self.turn_by(input.axes[p][0], less, more, moved);
    }

    /// The counter.
    pub fn value(&self) -> i32 {
        self.at >> 8
    }
}

impl Stateful for Dial {
    fn state(&mut self, io: &mut StateIo) {
        self.at.state(io);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dial_turns_with_the_stick_and_stands_still_without_it() {
        let mut d = Dial::new(4.0, 100.0);
        let mut i = FrameInput::default();
        i.axes[0][0] = 32_767;
        d.turn(&i, 0, true);
        assert_eq!(d.value(), 4);
        i.axes[0][0] = 0;
        d.turn(&i, 0, true);
        assert_eq!(d.value(), 4);
        i.pointer.dx = -0.5;
        d.turn(&i, 0, true);
        assert_eq!(d.value(), -46);
    }
}
