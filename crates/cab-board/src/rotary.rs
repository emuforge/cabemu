//! Rotary joysticks (SNK's LS-30 and its like) on a gamepad.
//!
//! The cabinet's joystick has a grip that turns through 12 notches. The board reads which notch
//! it is in, but most games only look for a step to the next one: the player turns an eighth of
//! a circle for each, from wherever he faced, and a jump of more than one notch is ignored. The
//! notch then says nothing about where the player faces, and each new life starts facing up.
//!
//! So that a gamepad's right stick points where the player shoots, [`Rotary::turn`] compares the
//! stick with the way that the game says the player faces (a byte of its work RAM, [`Facing`],
//! read and never written) and turns one notch at a time, the short way round, until they
//! agree. Where a game does follow the notch itself, [`Rotary::point`] sets it. With the stick let
//! go the aim stays, and two buttons turn the grip by a notch.

use crate::FrameInput;
use forge_state::{StateIo, Stateful};

/// Notches in a turn of the grip.
pub const NOTCHES: u8 = 12;

/// How far the stick is pushed before it aims.
const DEAD_ZONE: f64 = 10_000.0;

/// How far past the middle between two ways (in ways) the stick goes before the aim follows, so
/// that a thumb resting on the line does not shake it.
const HOLD_ON: f64 = 0.1;

/// Frames that a notch is held at least: the games read the grip once a frame or every other one.
const NOTCH_FRAMES: u8 = 2;

/// The most that the grip turns at once, as a part of a turn: one notch, or two of 16 steps.
const AT_ONCE: u8 = 8;

/// Frames to wait for the game to turn the player before the next notch.
const ANSWER_FRAMES: u8 = 8;

/// Frames that a turn button is held before it repeats, and between repeats.
const FIRST_REPEAT: u8 = 12;
const NEXT_REPEAT: u8 = 6;

/// Where a game keeps the way that each player faces: in eighths of a turn from up, or sixteenths.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Facing {
    /// The byte of each player, as an index into the board's work RAM.
    pub at: [usize; 2],
    /// The lowest bit of the value.
    pub shift: u32,
    /// Values in a turn.
    pub ways: u8,
    /// Whether the value counts anticlockwise.
    pub anticlockwise: bool,
}

impl Facing {
    /// Eighths of a turn that count clockwise from bit `shift`.
    #[must_use]
    pub const fn new(at: [usize; 2], shift: u32) -> Self {
        Self { at, shift, ways: 8, anticlockwise: false }
    }

    /// The way clockwise from up that `byte` stands for, or nothing where it holds something else.
    #[must_use]
    pub const fn read(self, byte: u8) -> Option<u8> {
        let way = byte >> self.shift;
        if way >= self.ways || way << self.shift != byte {
            return None;
        }
        Some(if self.anticlockwise { (self.ways - way) % self.ways } else { way })
    }

    /// The way that `player` faces, from work RAM in bytes.
    #[must_use]
    pub fn in_bytes(self, ram: &[u8], player: usize) -> Option<u8> {
        self.read(*ram.get(self.at[player])?)
    }

    /// The same from a 68000's work RAM in words, whose upper byte has the even index.
    #[must_use]
    pub fn in_words(self, ram: &[u16], player: usize) -> Option<u8> {
        let at = self.at[player];
        self.read(ram.get(at / 2)?.to_be_bytes()[at % 2])
    }
}

/// One player's grip, kept from frame to frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rotary {
    /// The notch that the grip is in, clockwise from the board's position 0.
    notch: u8,
    /// Frames that a turn button has been held.
    held: u8,
    /// The way the player faces: as the game showed it last, with the notches since.
    facing: u8,
    /// The way the player faced before the last notch.
    from: u8,
    /// Frames since the last notch.
    since: u8,
}

impl Default for Rotary {
    fn default() -> Self {
        Self { notch: 0, held: 0, facing: 0, from: 0, since: ANSWER_FRAMES }
    }
}

impl Rotary {
    /// The notch that the grip is in, clockwise from the board's position 0.
    #[must_use]
    pub const fn clockwise(self) -> u8 {
        self.notch % NOTCHES
    }

    /// The same, counted anticlockwise, as SNK's and Data East's boards number the switches.
    #[must_use]
    pub const fn anticlockwise(self) -> u8 {
        (NOTCHES - self.notch % NOTCHES) % NOTCHES
    }

    /// Puts the grip in a notch (clockwise from position 0) and forgets the rest.
    pub fn set(&mut self, notch: u8) {
        *self = Self { notch: notch % NOTCHES, ..Self::default() };
    }

    /// One frame of a game that turns the player by one of `ways` for each notch. `facing` is the way that
    /// the game says he faces, clockwise from up; without it the notches are counted. `buttons` are the pad's
    /// bits that turn the grip anticlockwise and clockwise. Returns the steps turned, clockwise above zero: at
    /// most an eighth of a turn.
    pub fn turn(
        &mut self,
        input: &FrameInput,
        player: usize,
        buttons: [u16; 2],
        ways: u8,
        facing: Option<u8>,
    ) -> i8 {
        if let Some(way) = facing {
            self.facing = way % ways;
        }
        self.since = self.since.saturating_add(1);
        let Some(angle) = right_stick_turn(input, player) else {
            let step = self.button_step(input, player, buttons);
            self.step(step, ways);
            return step;
        };
        self.held = 0;
        let answered = facing.is_none() || self.facing != self.from || self.since >= ANSWER_FRAMES;
        let off = offset(angle, self.facing, ways);
        if self.since < NOTCH_FRAMES || !answered || off.abs() <= 0.5 + HOLD_ON {
            return 0;
        }
        let most = f64::from((ways / AT_ONCE).max(1));
        let step = off.clamp(-most, most).round() as i8;
        self.step(step, ways);
        step
    }

    /// One frame of a game where the player faces as the grip does: up in the notch `up`, and a twelfth of a
    /// turn further for each one.
    pub fn point(&mut self, input: &FrameInput, player: usize, buttons: [u16; 2], up: u8) {
        let facing = (self.notch + NOTCHES - up % NOTCHES) % NOTCHES;
        if let Some(way) = stick_way(input, player, NOTCHES, Some(facing)) {
            self.held = 0;
            self.notch = (way + up) % NOTCHES;
        } else {
            let step = self.button_step(input, player, buttons);
            self.step(step, NOTCHES);
        }
    }

    fn step(&mut self, step: i8, ways: u8) {
        if step != 0 {
            self.from = self.facing;
            self.since = 0;
            self.notch = (self.notch % NOTCHES).wrapping_add_signed(NOTCHES as i8 + step) % NOTCHES;
            self.facing = self.facing.wrapping_add_signed(ways as i8 + step) % ways;
        }
    }

    fn button_step(&mut self, input: &FrameInput, player: usize, buttons: [u16; 2]) -> i8 {
        let pad = input.pads[player];
        let [left, right] = buttons.map(|mask| pad.0 & mask != 0);
        if left == right {
            self.held = 0;
            return 0;
        }
        let fires = self.held == 0 || self.held == FIRST_REPEAT;
        self.held = if self.held == FIRST_REPEAT { FIRST_REPEAT - NEXT_REPEAT } else { self.held };
        self.held += 1;
        if !fires {
            0
        } else if right {
            1
        } else {
            -1
        }
    }
}

impl Rotary {
    /// The first three bytes of the state: what boards kept of a grip before it knew the facing had its
    /// notch in the first of three too.
    pub fn grip_state(&mut self, io: &mut StateIo) {
        self.notch.state(io);
        self.held.state(io);
        self.facing.state(io);
    }

    /// The other two: how the game answers.
    pub fn answer_state(&mut self, io: &mut StateIo) {
        self.from.state(io);
        self.since.state(io);
    }
}

impl Stateful for Rotary {
    fn state(&mut self, io: &mut StateIo) {
        self.grip_state(io);
        self.answer_state(io);
    }
}

/// Where the right stick points, as a part of a turn clockwise from up (`0.0..1.0`), if it is pushed.
fn right_stick_turn(input: &FrameInput, player: usize) -> Option<f64> {
    let [_, _, x, y] = input.axes[player].map(f64::from);
    if x * x + y * y < DEAD_ZONE * DEAD_ZONE {
        return None;
    }
    let turn = x.atan2(y) / std::f64::consts::TAU;
    Some(if turn < 0.0 { turn + 1.0 } else { turn })
}

/// Which of `ways`, clockwise from up, the right stick points to, if it is pushed. The stick stays with
/// `facing` a little past the line to the next.
#[must_use]
pub fn stick_way(input: &FrameInput, player: usize, ways: u8, facing: Option<u8>) -> Option<u8> {
    let turn = right_stick_turn(input, player)?;
    match facing {
        Some(way) if offset(turn, way, ways).abs() <= 0.5 + HOLD_ON => Some(way),
        _ => Some((turn * f64::from(ways)).round() as u8 % ways),
    }
}

/// How many of `ways` lie between `way` and the stick, clockwise above zero, the short way round.
fn offset(turn: f64, way: u8, ways: u8) -> f64 {
    let ways = f64::from(ways);
    let off = turn * ways - f64::from(way);
    off - (off / ways).round() * ways
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ArcadePad;

    const TURN: [u16; 2] = [ArcadePad::BTN5, ArcadePad::BTN6];

    fn stick(eighths: u8) -> FrameInput {
        let angle = f64::from(eighths) * std::f64::consts::TAU / 8.0;
        let mut input = FrameInput::default();
        input.axes[0][2] = (angle.sin() * 32_000.0) as i16;
        input.axes[0][3] = (angle.cos() * 32_000.0) as i16;
        input
    }

    /// A game that turns its player by an eighth for a step of one notch, some frames after it.
    struct Game {
        notch: u8,
        facing: u8,
        late: Vec<u8>,
    }

    impl Game {
        fn new(facing: u8, delay: usize) -> Self {
            Self { notch: 0, facing, late: vec![0; delay] }
        }

        fn frame(&mut self, notch: u8) {
            self.late.push(notch);
            let notch = self.late.remove(0);
            match (notch + NOTCHES - self.notch) % NOTCHES {
                1 => self.facing = (self.facing + 1) % 8,
                11 => self.facing = (self.facing + 7) % 8,
                _ => {}
            }
            self.notch = notch;
        }
    }

    #[test]
    fn the_player_faces_where_the_stick_points_from_any_way_and_then_stays() {
        for delay in 0..4 {
            for from in 0..8 {
                for to in 0..8 {
                    let mut grip = Rotary::default();
                    let mut game = Game::new(from, delay);
                    let short = u32::from((to + 8 - from) % 8).min(u32::from((from + 8 - to) % 8));
                    let mut turned = 0;
                    for _ in 0..40 {
                        let step = grip.turn(&stick(to), 0, TURN, 8, Some(game.facing));
                        turned += u32::from(step != 0);
                        game.frame(grip.clockwise());
                    }
                    assert_eq!(game.facing, to, "from {from}, {delay} frames late");
                    assert_eq!(turned, short, "from {from} to {to}, {delay} frames late");
                }
            }
        }
    }

    #[test]
    fn a_half_turn_takes_eight_frames_in_a_game_that_answers_at_once() {
        let mut grip = Rotary::default();
        let mut game = Game::new(0, 0);
        for _ in 0..8 {
            grip.turn(&stick(4), 0, TURN, 8, Some(game.facing));
            game.frame(grip.clockwise());
        }
        assert_eq!(game.facing, 4);
    }

    #[test]
    fn after_a_death_the_aim_comes_back_to_the_stick() {
        let mut grip = Rotary::default();
        let mut game = Game::new(0, 1);
        for frame in 0..200 {
            grip.turn(&stick(6), 0, TURN, 8, Some(game.facing));
            if (60..120).contains(&frame) {
                // Dead: the game does not look at the grip, then the player stands facing up again.
                game.notch = grip.clockwise();
                game.late.fill(grip.clockwise());
                game.facing = 0;
            } else {
                game.frame(grip.clockwise());
            }
        }
        assert_eq!(game.facing, 6);
    }

    #[test]
    fn the_aim_stays_when_the_stick_is_let_go() {
        let mut grip = Rotary::default();
        let mut game = Game::new(0, 1);
        for _ in 0..30 {
            grip.turn(&stick(3), 0, TURN, 8, Some(game.facing));
            game.frame(grip.clockwise());
        }
        for _ in 0..30 {
            assert_eq!(grip.turn(&FrameInput::default(), 0, TURN, 8, Some(game.facing)), 0);
            game.frame(grip.clockwise());
        }
        assert_eq!(game.facing, 3);
    }

    #[test]
    fn without_the_games_word_the_notches_are_counted() {
        let mut grip = Rotary::default();
        let mut game = Game::new(0, 0);
        for to in [2, 7, 4, 0, 5] {
            for _ in 0..12 {
                grip.turn(&stick(to), 0, TURN, 8, None);
                game.frame(grip.clockwise());
            }
            assert_eq!(game.facing, to);
        }
    }

    #[test]
    fn a_turn_button_moves_one_notch_for_a_press_and_goes_on_when_held() {
        let mut held = FrameInput::default();
        held.pads[0].0 = ArcadePad::BTN5;
        let mut grip = Rotary::default();
        grip.turn(&held, 0, TURN, 8, Some(0));
        assert_eq!((grip.clockwise(), grip.anticlockwise()), (11, 1));
        for _ in 0..11 {
            assert_eq!(grip.turn(&held, 0, TURN, 8, Some(7)), 0);
        }
        let turned: i8 = (0..12).map(|_| grip.turn(&held, 0, TURN, 8, Some(7))).sum();
        assert_eq!(turned, -2);
    }

    #[test]
    fn a_thumb_on_the_line_between_two_ways_does_not_shake_the_aim() {
        let line = std::f64::consts::TAU / 16.0;
        let mut grip = Rotary::default();
        for k in 0..40 {
            let angle = line + if k % 2 == 0 { 0.03 } else { -0.03 };
            let mut input = FrameInput::default();
            input.axes[0][2] = (angle.sin() * 32_000.0) as i16;
            input.axes[0][3] = (angle.cos() * 32_000.0) as i16;
            assert_eq!(grip.turn(&input, 0, TURN, 8, Some(0)), 0);
        }
    }

    #[test]
    fn a_game_with_sixteen_ways_turns_as_fast_as_one_with_eight() {
        let mut grip = Rotary::default();
        let mut facing = 0u8;
        for _ in 0..8 {
            facing =
                (facing + 16).wrapping_add_signed(grip.turn(&stick(4), 0, TURN, 16, Some(facing)))
                    % 16;
        }
        assert_eq!(facing, 8);
        for _ in 0..8 {
            facing =
                (facing + 16).wrapping_add_signed(grip.turn(&stick(1), 0, TURN, 16, Some(facing)))
                    % 16;
        }
        assert_eq!(facing, 2);
    }

    #[test]
    fn a_grip_that_is_the_aim_goes_straight_to_the_notch_of_the_stick() {
        let mut grip = Rotary::default();
        for (eighths, notch) in [(2, 4), (4, 7), (6, 10), (0, 1)] {
            grip.point(&stick(eighths), 0, TURN, 1);
            assert_eq!(grip.clockwise(), notch);
        }
    }

    #[test]
    fn a_byte_that_is_no_facing_is_not_taken_for_one() {
        let up_by_two = Facing::new([0, 1], 1);
        assert_eq!(up_by_two.read(0x0E), Some(7));
        assert_eq!(up_by_two.read(0x03), None);
        assert_eq!(up_by_two.read(0x10), None);
        let other_way = Facing { anticlockwise: true, ..Facing::new([0, 1], 0) };
        assert_eq!(other_way.read(7), Some(1));
        assert_eq!(other_way.read(0), Some(0));
        assert_eq!(up_by_two.in_bytes(&[0x02, 0x0E], 1), Some(7));
        assert_eq!(up_by_two.in_words(&[0x020E], 0), Some(1));
        assert_eq!(up_by_two.in_words(&[], 0), None);
    }

    #[test]
    fn a_grip_is_kept_in_a_savestate() {
        let mut grip = Rotary { notch: 5, held: 3, facing: 2, from: 1, since: 4 };
        let mut io = StateIo::save();
        grip.state(&mut io);
        let bytes = io.into_bytes();
        assert_eq!(bytes, [5, 3, 2, 1, 4]);
        let mut other = Rotary::default();
        other.state(&mut StateIo::load(bytes));
        assert_eq!(other, grip);
    }
}
