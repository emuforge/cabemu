//! Gamepad readings for Gottlieb's cabinets: Q*bert's stick, which stands turned by 45
//! degrees, the second stick of the two-stick games, and the knobs.

use forge_state::{StateIo, Stateful};

use crate::{ArcadePad, FrameInput};

/// How far a stick must be pushed to count, of 32767.
const PUSHED: f32 = 11_000.0;
/// Frames for which a single direction is held before it counts by itself: rolling a thumb onto a
/// D-pad's corner presses one of its two directions first.
const ALONE: u8 = 3;

/// The four hops, in the order of Q*bert's port bits: down-right, up-left, up-right, down-left.
const DOWN_RIGHT: u8 = 1;
const UP_LEFT: u8 = 2;
const UP_RIGHT: u8 = 4;
const DOWN_LEFT: u8 = 8;

/// Q*bert's joystick. The cabinet has an ordinary four-way stick mounted turned by 45 degrees, so
/// that it only moves along the diagonals of the pyramid.
///
/// A stick or a D-pad pushed to a corner is that hop, at once. A straight direction has no
/// meaning on the cabinet; after a moment it is read as the stick turned back by 45 degrees gives
/// it (up is up-right, right is down-right, down is down-left, left is up-left), unless it is what
/// is left of a corner that was held, which then goes on. L1, R1, L2 and R2 are the four hops by
/// their place on the pad, and so is the diamond of face buttons, turned like the stick.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HopStick {
    last: u8,
    /// The lone direction held and for how many frames.
    alone: u8,
    frames: u8,
}

impl HopStick {
    /// The hop for player `p`'s pad this frame; `face` says whether the face buttons are hops.
    pub fn read(&mut self, input: &FrameInput, p: usize, face: bool) -> u8 {
        let pad = input.pads[p];
        let [l2, r2] = input.triggers[p];
        for (held, hop) in [
            (pad.has(ArcadePad::BTN5) || face && pad.has(ArcadePad::BTN3), UP_LEFT),
            (pad.has(ArcadePad::BTN6) || face && pad.has(ArcadePad::BTN4), UP_RIGHT),
            (l2 >= 64 || face && pad.has(ArcadePad::BTN1), DOWN_LEFT),
            (r2 >= 64 || face && pad.has(ArcadePad::BTN2), DOWN_RIGHT),
        ] {
            if held {
                (self.last, self.alone, self.frames) = (hop, 0, 0);
                return hop;
            }
        }
        let held = directions(input, p);
        let corner = match held {
            h if h == ArcadePad::UP | ArcadePad::RIGHT => UP_RIGHT,
            h if h == ArcadePad::UP | ArcadePad::LEFT => UP_LEFT,
            h if h == ArcadePad::DOWN | ArcadePad::RIGHT => DOWN_RIGHT,
            h if h == ArcadePad::DOWN | ArcadePad::LEFT => DOWN_LEFT,
            _ => 0,
        };
        if corner != 0 {
            (self.last, self.alone, self.frames) = (corner, 0, 0);
            return corner;
        }
        // Whether the last hop's corner has this direction in it, and the hop it stands for alone.
        let (with, turned) = match held {
            ArcadePad::UP => (UP_LEFT | UP_RIGHT, UP_RIGHT),
            ArcadePad::RIGHT => (UP_RIGHT | DOWN_RIGHT, DOWN_RIGHT),
            ArcadePad::DOWN => (DOWN_LEFT | DOWN_RIGHT, DOWN_LEFT),
            ArcadePad::LEFT => (UP_LEFT | DOWN_LEFT, UP_LEFT),
            _ => {
                *self = Self::default();
                return 0;
            }
        };
        if self.last & with != 0 {
            return self.last;
        }
        if self.alone != turned {
            (self.last, self.alone, self.frames) = (0, turned, 0);
        }
        self.frames += 1;
        if self.frames > ALONE {
            self.last = turned;
            return turned;
        }
        0
    }
}

impl Stateful for HopStick {
    fn state(&mut self, io: &mut StateIo) {
        self.last.state(io);
        self.alone.state(io);
        self.frames.state(io);
    }
}

/// Player `p`'s stick or D-pad as direction bits. A stick's corners are 60 degrees wide and its
/// straight directions 30, as the corners are what the cabinet has.
fn directions(input: &FrameInput, p: usize) -> u16 {
    const TAN_15: f32 = 0.268;
    let [x, y] = [input.axes[p][0], input.axes[p][1]].map(f32::from);
    if x * x + y * y < PUSHED * PUSHED {
        let all = ArcadePad::UP | ArcadePad::DOWN | ArcadePad::LEFT | ArcadePad::RIGHT;
        return input.pads[p].0 & all;
    }
    let mut held = 0;
    if x.abs() > TAN_15 * y.abs() {
        held |= if x > 0.0 { ArcadePad::RIGHT } else { ArcadePad::LEFT };
    }
    if y.abs() > TAN_15 * x.abs() {
        held |= if y > 0.0 { ArcadePad::UP } else { ArcadePad::DOWN };
    }
    held
}

/// The left stick of player `p` as D-pad buttons, in eight equal ways.
#[must_use]
pub fn left_stick(input: &FrameInput, p: usize) -> u16 {
    const TAN_22: f32 = 0.414;
    let [x, y] = [input.axes[p][0], input.axes[p][1]].map(f32::from);
    if x * x + y * y < PUSHED * PUSHED {
        return 0;
    }
    let way = |v: f32, other: f32, less: u16, more: u16| match v.abs() > TAN_22 * other.abs() {
        true if v > 0.0 => more,
        true => less,
        false => 0,
    };
    way(x, y, ArcadePad::LEFT, ArcadePad::RIGHT) | way(y, x, ArcadePad::DOWN, ArcadePad::UP)
}

/// The right stick of player `p`, or the diamond of face buttons, as `[up, down, left, right]`.
#[must_use]
pub fn second_stick(input: &FrameInput, p: usize) -> [bool; 4] {
    const TAN_22: f32 = 0.414;
    let pad = input.pads[p];
    let [x, y] = [input.axes[p][2], input.axes[p][3]].map(f32::from);
    let far = x * x + y * y >= PUSHED * PUSHED;
    let (across, along) = (far && x.abs() > TAN_22 * y.abs(), far && y.abs() > TAN_22 * x.abs());
    [
        pad.has(ArcadePad::BTN4) || along && y > 0.0,
        pad.has(ArcadePad::BTN1) || along && y < 0.0,
        pad.has(ArcadePad::BTN3) || across && x < 0.0,
        pad.has(ArcadePad::BTN2) || across && x > 0.0,
    ]
}

/// A knob's 8-bit counter, turned by the right stick, the shoulder buttons or a mouse.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Knob {
    /// The counter in 256ths, and its value when the game last cleared it.
    count: i32,
    zero: i32,
}

impl Knob {
    /// Turns by a frame's right stick and shoulder buttons; `speed` is the counts a frame at full
    /// turn.
    pub fn turn(&mut self, input: &FrameInput, speed: i32) {
        self.turn_by(input, 2, [ArcadePad::BTN5, ArcadePad::BTN6], speed);
    }

    /// As [`Self::turn`], by the left stick and the D-pad.
    pub fn walk(&mut self, input: &FrameInput, speed: i32) {
        self.turn_by(input, 0, [ArcadePad::LEFT, ArcadePad::RIGHT], speed);
    }

    fn turn_by(&mut self, input: &FrameInput, axis: usize, buttons: [u16; 2], speed: i32) {
        let x = i32::from(input.axes[0][axis]);
        let dead = 3_500;
        let mut by = if x.abs() > dead {
            // Finer near the middle.
            let t = (x.abs() - dead) as i64;
            let full = i64::from(32_767 - dead);
            (i64::from(speed * 256) * t * (t + full) / (2 * full * full)) as i32 * x.signum()
        } else {
            0
        };
        let pad = input.pads[0];
        for (bit, way) in buttons.into_iter().zip([-1, 1]) {
            if pad.has(bit) {
                by += way * speed * 256 * 3 / 5;
            }
        }
        // A mouse across the whole picture is about a turn and a half.
        by += (input.pointer.dx.clamp(-1.0, 1.0) * 192.0 * 256.0) as i32;
        self.count = self.count.wrapping_add(by);
    }

    /// Rolls a ball's `axis` (0 across, 1 down) by the left stick, the D-pad or a mouse.
    pub fn roll(&mut self, input: &FrameInput, axis: usize, speed: i32) {
        let pad = input.pads[0];
        let (stick, less, more, mouse) = if axis == 0 {
            (input.axes[0][0], ArcadePad::LEFT, ArcadePad::RIGHT, input.pointer.dx)
        } else {
            (input.axes[0][1].saturating_neg(), ArcadePad::UP, ArcadePad::DOWN, input.pointer.dy)
        };
        let push = match i32::from(stick) {
            s if s.abs() > 3_500 => s * 256 / 32_767,
            _ => 256 * (i32::from(pad.has(more)) - i32::from(pad.has(less))),
        };
        self.count = self.count.wrapping_add(push * speed);
        let by = (mouse.clamp(-1.0, 1.0) * 192.0 * 256.0) as i32;
        self.count = self.count.wrapping_add(by);
    }

    /// What the counter shows.
    #[must_use]
    pub fn value(&self) -> u8 {
        (self.count.wrapping_sub(self.zero) >> 8) as u8
    }

    /// The game clears the counter.
    pub fn clear(&mut self) {
        self.zero = self.count & !0xFF;
    }
}

impl Stateful for Knob {
    fn state(&mut self, io: &mut StateIo) {
        self.count.state(io);
        self.zero.state(io);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pad(bits: u16) -> FrameInput {
        let mut i = FrameInput::default();
        i.pads[0] = ArcadePad(bits);
        i
    }

    fn stick(x: i16, y: i16) -> FrameInput {
        let mut i = FrameInput::default();
        i.axes[0] = [x, y, 0, 0];
        i
    }

    #[test]
    fn a_corner_is_its_hop_at_once_on_the_stick_and_on_the_d_pad() {
        for (input, hop) in [
            (pad(ArcadePad::UP | ArcadePad::RIGHT), UP_RIGHT),
            (pad(ArcadePad::UP | ArcadePad::LEFT), UP_LEFT),
            (pad(ArcadePad::DOWN | ArcadePad::RIGHT), DOWN_RIGHT),
            (pad(ArcadePad::DOWN | ArcadePad::LEFT), DOWN_LEFT),
            (stick(20_000, 20_000), UP_RIGHT),
            (stick(-30_000, 12_000), UP_LEFT),
            (stick(12_000, -30_000), DOWN_RIGHT),
            (pad(ArcadePad::BTN5), UP_LEFT),
            (pad(ArcadePad::BTN4), UP_RIGHT),
        ] {
            assert_eq!(HopStick::default().read(&input, 0, true), hop);
        }
    }

    #[test]
    fn rolling_onto_a_corner_gives_only_that_corner() {
        let mut s = HopStick::default();
        assert_eq!(s.read(&pad(ArcadePad::RIGHT), 0, true), 0);
        assert_eq!(s.read(&pad(ArcadePad::RIGHT), 0, true), 0);
        assert_eq!(s.read(&pad(ArcadePad::RIGHT | ArcadePad::UP), 0, true), UP_RIGHT);
        // And off it again.
        for _ in 0..10 {
            assert_eq!(s.read(&pad(ArcadePad::UP), 0, true), UP_RIGHT);
        }
        assert_eq!(s.read(&pad(0), 0, true), 0);
    }

    #[test]
    fn a_straight_direction_held_is_the_turned_sticks() {
        for (bit, hop) in [
            (ArcadePad::UP, UP_RIGHT),
            (ArcadePad::RIGHT, DOWN_RIGHT),
            (ArcadePad::DOWN, DOWN_LEFT),
            (ArcadePad::LEFT, UP_LEFT),
        ] {
            let mut s = HopStick::default();
            let got: Vec<u8> = (0..5).map(|_| s.read(&pad(bit), 0, true)).collect();
            assert_eq!(got, [0, 0, 0, hop, hop]);
        }
    }

    #[test]
    fn nothing_held_never_moves_a_knob_and_a_full_turn_is_its_speed() {
        let mut k = Knob::default();
        k.turn(&stick(0, 0), 6);
        assert_eq!(k.value(), 0);
        let mut right = FrameInput::default();
        right.axes[0][2] = 32_767;
        k.turn(&right, 6);
        assert_eq!(k.value(), 6);
        k.clear();
        assert_eq!(k.value(), 0);
        right.axes[0][2] = -32_767;
        k.turn(&right, 6);
        assert_eq!(k.value(), 250);
    }

    #[test]
    fn the_left_stick_is_a_d_pad_in_eight_equal_ways() {
        for (x, y, way) in [
            (9_000, 0, 0),
            (-20_000, 0, ArcadePad::LEFT),
            (6_000, 30_000, ArcadePad::UP),
            (14_000, 30_000, ArcadePad::UP | ArcadePad::RIGHT),
            (-20_000, -20_000, ArcadePad::DOWN | ArcadePad::LEFT),
        ] {
            assert_eq!(left_stick(&stick(x, y), 0), way, "{x} {y}");
        }
    }

    #[test]
    fn a_fire_button_is_no_hop_where_the_game_has_one() {
        assert_eq!(HopStick::default().read(&pad(ArcadePad::BTN1), 0, false), 0);
        assert_eq!(HopStick::default().read(&pad(ArcadePad::BTN6), 0, false), UP_RIGHT);
    }

    #[test]
    fn a_wall_is_walked_by_the_left_stick_and_a_ship_turned_by_the_right_one() {
        let (mut wall, mut ship) = (Knob::default(), Knob::default());
        wall.walk(&stick(32_767, 0), 12);
        ship.turn(&stick(32_767, 0), 12);
        assert_eq!((wall.value(), ship.value()), (12, 0));
        wall.walk(&pad(ArcadePad::LEFT), 10);
        ship.turn(&pad(ArcadePad::BTN5), 10);
        assert_eq!((wall.value(), ship.value()), (6, 250));
    }
}
