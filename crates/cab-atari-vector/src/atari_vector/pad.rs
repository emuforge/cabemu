//! What the boards' cabinets have that a gamepad does not: switches read from a stick, and dials.

use cab_board::{ArcadePad, FrameInput};
use forge_state::{StateIo, Stateful};

/// How far a stick has to be pushed to close a switch.
const PUSHED: i16 = 12_000;

/// Whether player `p` holds `button`.
#[must_use]
pub fn held(input: &FrameInput, p: usize, button: u16) -> bool {
    input.pads[p].has(button)
}

/// Whether player `p` holds the left stick or the D-pad to the left.
#[must_use]
pub fn left(input: &FrameInput, p: usize) -> bool {
    held(input, p, ArcadePad::LEFT) || input.axes[p][0] < -PUSHED
}

/// Whether player `p` holds the left stick or the D-pad to the right.
#[must_use]
pub fn right(input: &FrameInput, p: usize) -> bool {
    held(input, p, ArcadePad::RIGHT) || input.axes[p][0] > PUSHED
}

/// Which ways a stick's two axes are pushed, as up, down, left and right.
#[must_use]
pub fn ways(x: i16, y: i16) -> [bool; 4] {
    [y > PUSHED, y < -PUSHED, x < -PUSHED, x > PUSHED]
}

/// `value` with the bits of `mask` set when `on`.
#[must_use]
pub fn bit(mask: u8, on: bool) -> u8 {
    if on { mask } else { 0 }
}

/// A dial that turns without end, played with a stick, the D-pad or the mouse.
///
/// The stick gives the speed: a little push turns it a step at a time, a full push spins it. A
/// mouse turns it as far as it moves.
#[derive(Clone, Debug, Default)]
pub struct Dial {
    /// Steps not given yet, in 1/256.
    part: i32,
    /// Frames that the D-pad has been held, which turns faster the longer it is.
    held: u8,
}

/// How a board's dial answers.
#[derive(Clone, Copy, Debug)]
pub struct DialFeel {
    /// Steps a frame at a full push, in 1/256.
    pub full: i32,
    /// Steps a frame when the stick has just left its dead zone, in 1/256.
    pub least: i32,
    /// Steps a frame when the D-pad has just been pressed, in 1/256.
    pub tap: i32,
    /// Steps that the mouse gives across the whole picture.
    pub mouse: i32,
}

/// Where the stick starts to turn a dial.
const DEAD: i32 = 4_000;

impl Dial {
    /// The whole steps it turns this frame, to the right above zero.
    pub fn turn(&mut self, input: &FrameInput, p: usize, feel: DialFeel) -> i32 {
        let x = i32::from(input.axes[p][0]);
        let y = i32::from(input.axes[p][2]);
        let x = if x.abs() >= y.abs() { x } else { y };
        let mut speed = 0;
        if x.abs() > DEAD {
            // The square of the push: fine near the middle, fast at the edge.
            let push = (((x.abs() - DEAD) * 1024) / (32_767 - DEAD)).min(1024);
            speed = (feel.least + (((feel.full - feel.least) * ((push * push) >> 10)) >> 10))
                * x.signum();
            self.held = 0;
        } else {
            let way = i32::from(held(input, p, ArcadePad::RIGHT))
                - i32::from(held(input, p, ArcadePad::LEFT));
            if way == 0 {
                self.held = 0;
            } else {
                let grown = i32::from(self.held.min(12));
                speed = (feel.tap + (feel.full * 3 / 4 - feel.tap) * grown / 12) * way;
                self.held = self.held.saturating_add(1);
            }
        }
        if p == 0 {
            speed += (input.pointer.dx * feel.mouse as f32 * 256.0) as i32;
        }
        if speed == 0 {
            // A dial let go stands still.
            self.part = 0;
            return 0;
        }
        self.part += speed;
        let whole = self.part / 256;
        self.part -= whole * 256;
        whole
    }
}

impl Stateful for Dial {
    fn state(&mut self, io: &mut StateIo) {
        self.part.state(io);
        self.held.state(io);
    }
}

/// A potentiometer where the stick is, or at rest. The D-pad moves it at a hand's speed.
pub fn follow(at: u8, stick: i16, pad: i32, rest: i32, reach: i32) -> u8 {
    let dead = i32::from(stick.unsigned_abs()) < 2_500;
    if !dead {
        let push = (i32::from(stick).abs() - 2_500) * reach / (32_767 - 2_500);
        return (rest + push * i32::from(stick.signum())) as u8;
    }
    if pad == 0 {
        return rest as u8;
    }
    let goal = rest + pad * reach;
    (i32::from(at) + (goal - i32::from(at)).clamp(-10, 10)) as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    const FEEL: DialFeel = DialFeel { full: 1024, least: 32, tap: 128, mouse: 100 };

    fn turned(x: i16, pad: u16, frames: usize) -> i32 {
        let mut d = Dial::default();
        let mut input = FrameInput::default();
        input.axes[0][0] = x;
        input.pads[0] = ArcadePad(pad);
        (0..frames).map(|_| d.turn(&input, 0, FEEL)).sum()
    }

    #[test]
    fn a_dial_turns_with_the_push_and_stands_still_without_one() {
        assert_eq!(turned(0, 0, 600), 0);
        assert_eq!(turned(2_000, 0, 600), 0);
        assert_eq!(turned(32_767, 0, 60), 240);
        assert_eq!(turned(-32_767, 0, 60), -240);
        let (slow, half) = (turned(5_000, 0, 60), turned(16_000, 0, 60));
        assert!(slow > 0 && slow * 4 < half && half * 3 < 240, "{slow} {half}");
        assert!(turned(0, ArcadePad::LEFT, 2) < 0);
        assert!(turned(0, ArcadePad::RIGHT, 60) > 120);
    }

    #[test]
    fn the_mouse_turns_it_as_far_as_it_moves() {
        let mut d = Dial::default();
        let mut input = FrameInput::default();
        input.pointer.dx = 0.005;
        let steps: i32 = (0..100).map(|_| d.turn(&input, 0, FEEL)).sum();
        assert!((49..=50).contains(&steps), "{steps}");
    }
}
