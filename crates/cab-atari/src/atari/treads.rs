//! Vindicators' two sticks, each a tank's tread, on a gamepad: the two sticks' up and down, or
//! the D-pad alone, which moves both treads for the way it points.

use cab_board::drive::PEDAL_DOWN;
use cab_board::{ArcadePad, ControlHint, FrameInput};

/// How far a stick has to be pushed to close a switch.
const PUSHED: i16 = 12_000;

/// Both sticks of one player. Each pair is the left one's, then the right one's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Treads {
    /// Pushed forward.
    pub up: [bool; 2],
    /// Pulled back.
    pub down: [bool; 2],
    /// The triggers: special shots, and normal ones.
    pub fire: [bool; 2],
    /// The thumb buttons, which turn the gun to their side.
    pub thumb: [bool; 2],
}

/// Reads player `p`'s sticks.
#[must_use]
pub fn read(input: &FrameInput, p: usize) -> Treads {
    let has = |b| input.pads[p].has(b);
    let (up, down) = sticks(input, p);
    Treads {
        up,
        down,
        fire: [
            has(ArcadePad::BTN4) || input.triggers[p][0] >= PEDAL_DOWN,
            has(ArcadePad::BTN1) || input.triggers[p][1] >= PEDAL_DOWN,
        ],
        thumb: [
            has(ArcadePad::BTN3) || has(ArcadePad::BTN5),
            has(ArcadePad::BTN2) || has(ArcadePad::BTN6),
        ],
    }
}

/// Which of player `p`'s two sticks are pushed forward, and which are pulled back, the left one
/// first. The D-pad is one stick for both: ahead, back, a turn on the spot, or a curve on one.
#[must_use]
pub fn sticks(input: &FrameInput, p: usize) -> ([bool; 2], [bool; 2]) {
    let has = |b| input.pads[p].has(b);
    let [_, left, _, right] = input.axes[p];
    let mut up = [left > PUSHED, right > PUSHED];
    let mut down = [left < -PUSHED, right < -PUSHED];
    let ways =
        (has(ArcadePad::UP), has(ArcadePad::DOWN), has(ArcadePad::LEFT), has(ArcadePad::RIGHT));
    let both = match ways {
        (true, _, true, _) => [0, 1],
        (true, _, _, true) => [1, 0],
        (true, ..) => [1, 1],
        (_, true, true, _) => [0, -1],
        (_, true, _, true) => [-1, 0],
        (_, true, ..) => [-1, -1],
        (_, _, true, _) => [-1, 1],
        (_, _, _, true) => [1, -1],
        _ => [0, 0],
    };
    for (i, way) in both.into_iter().enumerate() {
        up[i] |= way > 0;
        down[i] |= way < 0;
    }
    (up, down)
}

impl Treads {
    /// The player's port, a bit for each switch that is closed.
    #[must_use]
    pub fn port(self) -> u16 {
        [self.fire, self.thumb, self.up, self.down]
            .iter()
            .flatten()
            .enumerate()
            .fold(0, |v, (bit, &on)| v | u16::from(on) << bit)
    }
}

/// How the sticks are played, for the menu.
#[must_use]
pub fn hints() -> Vec<ControlHint> {
    vec![
        ("Left and right stick", "one tread each"),
        ("D-pad", "drive with both treads"),
        ("A or R2", "fire"),
        ("Y or L2", "special shot"),
        ("X or L1, B or R1", "turn the gun left, right"),
        ("Select", "coin"),
        ("Start", "start"),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_stick_moves_its_tread_and_the_d_pad_both() {
        let mut input = FrameInput::default();
        assert_eq!(read(&input, 0), Treads::default());
        input.axes[0] = [0, 32_767, 0, -32_767];
        let t = read(&input, 0);
        assert_eq!((t.up, t.down), ([true, false], [false, true]));
        assert_eq!(t.port(), 0x10 | 0x80);
        input.axes[0] = [0; 4];
        input.pads[0] = ArcadePad(ArcadePad::LEFT);
        let t = read(&input, 0);
        assert_eq!((t.up, t.down), ([false, true], [true, false]));
        input.pads[0] = ArcadePad(ArcadePad::UP | ArcadePad::BTN1 | ArcadePad::BTN3);
        assert_eq!(read(&input, 0).port(), 0x30 | 0x02 | 0x04);
    }
}
