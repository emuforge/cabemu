//! A knob with stops on a gamepad, a mouse and a finger.

use forge_state::{StateIo, Stateful};

use crate::{ArcadePad, FrameInput};

/// A knob between two stops.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Paddle {
    /// The place in 256ths of a step of its converter.
    at: i32,
    low: i32,
    high: i32,
    /// Turning right makes the value smaller.
    reversed: bool,
    /// Steps a frame, in 256ths, with the stick all the way over.
    speed: i32,
}

impl Paddle {
    /// A knob that rests at `start` and goes from `low` to `high`, which the stick turns from one
    /// stop to the other in `frames` frames.
    pub fn new(start: i32, low: i32, high: i32, reversed: bool, frames: i32) -> Self {
        Self { at: start * 256, low, high, reversed, speed: (high - low) * 256 / frames }
    }

    /// Turns the knob by player `p`'s left stick or D-pad. The mouse or a finger on the picture
    /// puts it where they are across it, where `pointed` says so.
    pub fn turn(&mut self, input: &FrameInput, p: usize, pointed: bool) {
        let x = i32::from(input.axes[p][0]);
        let pad = input.pads[p];
        let push = if x.abs() > 3_000 {
            // Finer near the middle.
            let t = i64::from(x.abs() - 3_000);
            let full = i64::from(32_767 - 3_000);
            (256 * t * (t + full) / (2 * full * full)) as i32 * x.signum()
        } else {
            let way = |b: u16| i32::from(pad.has(b));
            160 * (way(ArcadePad::RIGHT) - way(ArcadePad::LEFT))
        };
        let push = if self.reversed { -push } else { push };
        self.at += self.speed * push / 256;
        let moved = input.pointer.dx != 0.0 || input.pointer.dy != 0.0;
        if pointed && moved && input.pointer.on_screen {
            let x = (input.pointer.x.clamp(0.0, 1.0) * 65_536.0) as i64;
            let x = if self.reversed { 65_536 - x } else { x };
            self.at = self.low * 256 + ((i64::from(self.high - self.low) * 256 * x) >> 16) as i32;
        }
        self.at = self.at.clamp(self.low * 256, self.high * 256);
    }

    /// The converter's value.
    pub fn value(&self) -> u8 {
        (self.at >> 8) as u8
    }
}

impl Stateful for Paddle {
    fn state(&mut self, io: &mut StateIo) {
        self.at.state(io);
        if io.loading() {
            self.at = self.at.clamp(self.low * 256, self.high * 256);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_knob_stays_where_it_was_left_and_stops_at_its_ends() {
        let mut p = Paddle::new(115, 64, 167, false, 30);
        let mut i = FrameInput::default();
        p.turn(&i, 0, true);
        assert_eq!(p.value(), 115);
        i.axes[0][0] = 32_767;
        for _ in 0..60 {
            p.turn(&i, 0, true);
        }
        assert_eq!(p.value(), 167);
        i = FrameInput::default();
        p.turn(&i, 0, true);
        assert_eq!(p.value(), 167);
        (i.pointer.x, i.pointer.dx, i.pointer.on_screen) = (0.0, 0.1, true);
        p.turn(&i, 0, true);
        assert_eq!(p.value(), 64);
    }
}
