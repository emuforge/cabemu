//! 720 Degrees' stick, which turns in a circle: a disc of 72 teeth counts how far, and one of 2
//! teeth where the top is.

use forge_state::{StateIo, Stateful};

/// Counts of the fine disc in a full turn.
const TURN: i32 = 144;
/// The most counts the stick turns in a frame: a turn takes a tenth of a second.
const FASTEST: i32 = 24;
/// The stick's push that counts as none.
const DEAD: i64 = 10_000;

/// The sine of a quarter turn, a count at a time, in 1/16384ths.
const SINE: [i32; 37] = [
    0, 715, 1428, 2139, 2845, 3546, 4240, 4927, 5604, 6270, 6924, 7565, 8192, 8803, 9397, 9974,
    10531, 11069, 11585, 12080, 12551, 12998, 13421, 13818, 14189, 14533, 14849, 15137, 15396,
    15626, 15826, 15996, 16135, 16244, 16322, 16368, 16384,
];

/// The direction of count `n`, clockwise from the top: right and up.
fn direction(n: i32) -> (i32, i32) {
    let sine = |n: i32| {
        let n = n.rem_euclid(TURN);
        let (n, sign) = if n >= 72 { (n - 72, -1) } else { (n, 1) };
        sign * SINE[if n > 36 { 72 - n } else { n } as usize]
    };
    (sine(n), sine(n + 36))
}

/// The stick, and the counters its two discs turn.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Skate {
    /// Where it points, in counts clockwise from the top.
    place: u8,
    /// The counters: the top's and the fine one.
    pub counters: [u8; 2],
    /// What the mouse turned and is no whole count yet.
    part: i32,
}

impl Skate {
    /// Turns the stick towards where a gamepad's points (`x` right, `y` down), and by the
    /// mouse's part of the picture.
    pub fn follow(&mut self, x: i16, y: i16, mouse: f32) {
        let (x, y) = (i64::from(x), -i64::from(y));
        let mut turn = 0;
        if x * x + y * y > DEAD * DEAD {
            let along = |n: i32| {
                let (r, u) = direction(n);
                x * i64::from(r) + y * i64::from(u)
            };
            let wanted = (0..TURN).max_by_key(|&n| along(n)).unwrap_or(0);
            turn = (wanted - i32::from(self.place) + TURN / 2).rem_euclid(TURN) - TURN / 2;
            self.part = 0;
        } else if mouse != 0.0 {
            self.part += (mouse * (2 * TURN) as f32 * 256.0) as i32;
            turn = self.part / 256;
            self.part -= turn * 256;
        }
        for _ in 0..turn.abs().min(FASTEST) {
            self.step(turn > 0);
        }
    }

    fn step(&mut self, clockwise: bool) {
        let place = i32::from(self.place) + if clockwise { 1 } else { -1 };
        self.place = place.rem_euclid(TURN) as u8;
        let by = if clockwise { 1 } else { 0xFF };
        self.counters[1] = self.counters[1].wrapping_add(by);
        // The two teeth of the top's disc, on both sides of it.
        if matches!(self.place, 2 | 3 | 141 | 142) {
            self.counters[0] = self.counters[0].wrapping_add(by);
        }
    }
}

impl Stateful for Skate {
    fn state(&mut self, io: &mut StateIo) {
        self.place.state(io);
        self.counters.state(io);
        self.part.state(io);
        if io.loading() {
            self.place %= TURN as u8;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pointed(frames: &[(i16, i16)]) -> Skate {
        let mut s = Skate::default();
        for &(x, y) in frames {
            for _ in 0..8 {
                s.follow(x, y, 0.0);
            }
        }
        s
    }

    #[test]
    fn the_stick_turns_to_where_the_gamepad_points_by_the_shorter_way() {
        assert_eq!(pointed(&[(32767, 0)]).place, 36);
        assert_eq!(pointed(&[(32767, 0)]).counters, [2, 36]);
        assert_eq!(pointed(&[(-32767, 0)]).counters, [0xFE, 0x100u16.wrapping_sub(36) as u8]);
        assert_eq!(pointed(&[(0, 32767)]).place, 72);
        assert_eq!(pointed(&[(23170, 23170), (0, 100)]).place, 54);
    }

    #[test]
    fn a_whole_turn_counts_the_top_twice_on_each_side() {
        let s = pointed(&[(32767, 0), (0, 32767), (-32767, 0), (0, -32767)]);
        assert_eq!((s.place, s.counters), (0, [4, 144]));
        let s = pointed(&[(32767, 0), (0, -32767)]);
        assert_eq!((s.place, s.counters), (0, [0, 0]));
    }
}
