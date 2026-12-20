//! A dial that turns without end, played with a stick, the D-pad or the mouse.

use cab_board::{ArcadePad, FrameInput};
use forge_state::{StateIo, Stateful};

/// How a board's dial answers. Steps are in 1/256ths a frame.
#[derive(Clone, Copy, Debug)]
pub struct Feel {
    /// With the stick pushed fully.
    pub full: i32,
    /// With the stick just out of its dead zone.
    pub least: i32,
    /// With the D-pad just pressed; held, it goes up to `full` within a quarter of a second.
    pub tap: i32,
    /// Whole steps for the mouse's way across the picture.
    pub mouse: i32,
}

/// One dial.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Dial {
    /// What was turned and is no whole step yet.
    part: i32,
    /// Frames the D-pad has been held.
    held: u8,
}

/// The stick's push that counts as none.
const DEAD: i32 = 3_000;

impl Dial {
    /// The whole steps that player `p` turns it by this frame, to the right above zero.
    pub fn turn(&mut self, input: &FrameInput, p: usize, feel: Feel) -> i32 {
        let pad = input.pads[p];
        let way = i32::from(pad.has(ArcadePad::RIGHT)) - i32::from(pad.has(ArcadePad::LEFT));
        let mouse = if p == 0 { input.pointer.dx } else { 0.0 };
        self.roll(i32::from(input.axes[p][0]), way, mouse, feel)
    }

    /// The whole steps for a stick's push `x`, a way that is held (-1, 0 or 1), and the mouse's
    /// part of the picture: a dial, or one axis of a trackball.
    pub fn roll(&mut self, x: i32, way: i32, mouse: f32, feel: Feel) -> i32 {
        let mut speed = 0;
        let push = (x.abs() - DEAD).max(0);
        if push > 0 {
            // The square of the push: fine near the middle, fast at the edge.
            let q = i64::from(push) * 256 / i64::from(32_767 - DEAD);
            let more = (i64::from(feel.full - feel.least) * q * q) >> 16;
            speed = (feel.least + more as i32) * x.signum();
        }
        if way == 0 {
            self.held = 0;
        } else {
            let more = (feel.full - feel.tap) * i32::from(self.held.min(15)) / 15;
            speed = (feel.tap + more) * way;
            self.held = self.held.saturating_add(1);
        }
        speed += (mouse * feel.mouse as f32 * 256.0) as i32;
        if speed == 0 {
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

#[cfg(test)]
mod tests {
    use super::*;

    const FEEL: Feel = Feel { full: 1024, least: 64, tap: 256, mouse: 100 };

    fn turned(x: i16, pad: u16, frames: usize) -> i32 {
        let mut input = FrameInput::default();
        input.axes[0][0] = x;
        input.pads[0] = ArcadePad(pad);
        let mut d = Dial::default();
        (0..frames).map(|_| d.turn(&input, 0, FEEL)).sum()
    }

    #[test]
    fn a_dial_follows_the_push_and_stands_still_without_one() {
        assert_eq!(turned(0, 0, 100), 0);
        assert_eq!(turned(2_900, 0, 100), 0);
        assert!((399..=400).contains(&turned(32_767, 0, 100)));
        assert!((-400..=-399).contains(&turned(-32_767, 0, 100)));
        let half = turned(17_000, 0, 100);
        assert!((90..160).contains(&half), "{half}");
    }

    #[test]
    fn the_d_pad_taps_a_step_and_speeds_up_when_held() {
        assert_eq!(turned(0, ArcadePad::LEFT, 1), -1);
        assert!(turned(0, ArcadePad::RIGHT, 30) > 60);
    }
}
