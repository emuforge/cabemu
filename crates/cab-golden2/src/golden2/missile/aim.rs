//! Puts the sight where the player points, by turning the ball.
//!
//! The sight goes to the place of a stick, the mouse or a finger. The board turns the way that is
//! left into counts of the ball, at most what its 4-bit counters carry between two reads, so the
//! program moves the sight as it always does: its RAM is read to know where the sight is, and never
//! written.

use forge_state::{StateIo, Stateful};

use super::Main;
use crate::gun::{AIM_ONE, GunInput};
use crate::{ArcadePad, FrameInput, state_all};

/// Where the program keeps the sight (across and up, with 256ths of the first at 0xA3), the ball's
/// counts that it has not used yet, the missiles of each base, and whether somebody plays.
const SIGHT: usize = 0xA5;
const PARTS: usize = 0xA3;
const WAITING: usize = 0x94;
const MISSILES: usize = 0xA0;
const PLAYS: usize = 0x93;
/// How far the program lets the sight go.
const LOW: [i32; 2] = [0x08, 0x2D];
const HIGH: [i32; 2] = [0xF7, 0xCE];
/// Where the bases are across the picture.
const BASES: [i32; 3] = [0x14, 0x7B, 0xF0];
/// The most counts between two reads of a 4-bit counter.
const MOST: i32 = 7;
/// Clicks that wait for the sight.
const CLICKS: usize = 4;

/// Frames that a click holds its button, and then leaves it: the program wants to see it several
/// times both ways.
const HELD: u8 = 2;
const LEFT: u8 = 2;

/// The aim.
#[derive(Default)]
pub struct Aim {
    /// Where the sight should be, once the player has pointed.
    to: [i32; 2],
    pointed: bool,
    /// How far each player's stick was pushed in the last frame.
    pushed: [f32; 2],
    /// Counts to give in this frame.
    turn: [i32; 2],
    /// Places to fire at, how many, whether the mouse was pressed, and the frames left of a shot
    /// with its button.
    clicks: [[i32; 2]; CLICKS],
    waiting: usize,
    was_down: bool,
    shot: u8,
    base: u8,
}

/// The place that a stick points to: its way to the edge is the sight's way to its limit.
fn stick_place(gun: &GunInput) -> [i32; 2] {
    let at = |v: i32, n: usize| LOW[n] + ((HIGH[n] - LOW[n]) * v + AIM_ONE / 2) / AIM_ONE;
    [at(gun.x, 0), at(AIM_ONE - gun.y, 1)]
}

/// The place under the mouse or a finger.
fn place(gun: &GunInput) -> [i32; 2] {
    let x = gun.x * 256 / AIM_ONE;
    let y = 255 - 25 - gun.y * 231 / AIM_ONE;
    [x.clamp(LOW[0], HIGH[0]), y.clamp(LOW[1], HIGH[1])]
}

/// How far a stick is pushed, of 1.
fn push(a: &[i16; 4]) -> f32 {
    let r = |x: i16, y: i16| f32::from(x).hypot(f32::from(y)) / 32_767.0;
    r(a[0], a[1]).max(r(a[2], a[3]))
}

impl Aim {
    /// A frame's input.
    pub fn frame(&mut self, i: &FrameInput, m: &mut Main) {
        let playing = m.ram[PLAYS] != 0 && m.ram[SIGHT + 1] != 0;
        for p in 0..2 {
            let now = push(&i.axes[p]);
            // A stick that is let go flies back: that is not aiming.
            let falls = now < self.pushed[p] * 0.85 - 0.02;
            self.pushed[p] = now;
            let gun = &i.guns[p];
            let rests = now < 0.12 || (gun.x, gun.y) == (AIM_ONE / 2, AIM_ONE / 2);
            if !rests && !falls {
                (self.to, self.pointed) = (stick_place(gun), true);
            }
        }
        let p = &i.pointer;
        if p.on_screen && (p.dx != 0.0 || p.dy != 0.0 || p.left || p.right) {
            (self.to, self.pointed) = (place(&i.guns[0]), true);
        }
        let down = p.on_screen && (p.left || p.right);
        if down && !self.was_down && playing && self.waiting < CLICKS {
            self.clicks[self.waiting] = place(&i.guns[0]);
            self.waiting += 1;
        }
        self.was_down = down;
        let pad = i.pads[0];
        let way = |less: u16, more: u16| i32::from(pad.has(more)) - i32::from(pad.has(less));
        let ways = [way(ArcadePad::LEFT, ArcadePad::RIGHT), way(ArcadePad::DOWN, ArcadePad::UP)];
        let sight = [0, 1].map(|n| i32::from(m.ram[SIGHT + n]));
        if ways != [0, 0] {
            if !self.pointed {
                (self.to, self.pointed) = (sight, true);
            }
            for n in 0..2 {
                self.to[n] = (self.to[n] + ways[n] * 4).clamp(LOW[n], HIGH[n]);
            }
        }
        if !playing {
            (self.waiting, self.shot, self.turn) = (0, 0, [0; 2]);
            return;
        }
        self.buttons(i, sight, m);
        let to = if self.waiting > 0 { self.clicks[0] } else { self.to };
        // A small ball moves the sight a dot for each count, a large one half a dot.
        let unit = if m.ports[3] & 8 == 0 { 256 } else { 128 };
        for n in 0..2 {
            let at = sight[n] * 256 + i32::from(m.ram[PARTS + n]);
            let coming = i32::from(m.ram[WAITING + n] as i8);
            let left = (to[n] * 256 + 128 - at).div_euclid(unit) - coming;
            self.turn[n] = if self.pointed || self.waiting > 0 {
                left.clamp(-4 * MOST, 4 * MOST).clamp(-112 - coming, 112 - coming)
            } else {
                0
            };
        }
    }

    /// The three buttons, and the shots of clicks.
    fn buttons(&mut self, i: &FrameInput, sight: [i32; 2], m: &mut Main) {
        let (pad, pull) = (i.pads[0], i.triggers[0].map(|t| t >= 64));
        let mut fire = [
            pad.has(ArcadePad::BTN3) || pull[0],
            pad.has(ArcadePad::BTN1) || pad.has(ArcadePad::BTN6),
            pad.has(ArcadePad::BTN2) || pull[1],
        ];
        if self.shot == 0 && self.waiting > 0 {
            let near = (0..2).all(|n| (self.clicks[0][n] - sight[n]).abs() <= 1);
            if near {
                let full = (0..3).filter(|&b| m.ram[MISSILES + b] != 0);
                if let Some(b) = full.min_by_key(|&b| (BASES[b] - sight[0]).abs()) {
                    (self.base, self.shot) = (b as u8, HELD + LEFT);
                } else {
                    self.waiting = 0;
                }
            }
        }
        if self.shot > 0 {
            fire[usize::from(self.base)] |= self.shot > LEFT;
            self.shot -= 1;
            if self.shot == 0 && self.waiting > 0 {
                self.clicks.copy_within(1.., 0);
                self.waiting -= 1;
            }
        }
        for (on, bit) in fire.into_iter().zip([4, 2, 1]) {
            m.ports[1] &= if on { !bit } else { 0xFF };
        }
    }

    /// An interrupt that reads the ball comes: gives it a part of the counts, unless the last one
    /// was not read.
    pub fn part(&mut self, m: &mut Main) {
        if !m.due || !std::mem::take(&mut m.ball_seen) {
            return;
        }
        for (ball, left) in m.ball.iter_mut().zip(&mut self.turn) {
            let now = (*left).clamp(-MOST, MOST);
            *left -= now;
            *ball = ((i32::from(*ball) + now) & 15) as u8;
        }
    }
}

impl Stateful for Aim {
    fn state(&mut self, io: &mut StateIo) {
        state_all!(io, self.to, self.pointed, self.pushed, self.turn, self.clicks);
        state_all!(io, self.waiting, self.was_down, self.shot, self.base);
        self.waiting = self.waiting.min(CLICKS);
        self.base = self.base.min(2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stick_at_its_ends_puts_the_sight_at_its_limits() {
        let at = |x, y| stick_place(&GunInput { x, y, ..GunInput::default() });
        assert_eq!(at(0, AIM_ONE), LOW);
        assert_eq!(at(AIM_ONE, 0), HIGH);
        let middle = at(AIM_ONE / 2, AIM_ONE / 2);
        assert!((0..2).all(|n| (middle[n] * 2 - LOW[n] - HIGH[n]).abs() <= 1));
    }
}
