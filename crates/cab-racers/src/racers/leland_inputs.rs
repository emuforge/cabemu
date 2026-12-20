//! The controls of Leland's games: which port each game has them on, from MAME 0.289's
//! `cinematronics/leland.cpp` and `leland_m.cpp` (BSD-3-Clause, Aaron Giles and Paul Leaman).

use cab_board::drive::{self, Drive, Shifter};
use cab_board::{ArcadePad, ControlHint, FrameInput, gun};
use forge_state::{StateIo, Stateful};

/// A game's set of controls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Controls {
    /// Three wheels, pedals and nitro buttons.
    Offroad,
    /// The same on the later board, with a brake.
    IndyHeat,
    /// Two wheels and pedals of eight steps.
    Redline,
    /// Two dials that turn a ship, and two buttons.
    Cerberus,
    /// Two joysticks and three buttons each.
    Mayhem,
    /// A stick that bats and throws, another that pitches, and up to six buttons.
    Baseball,
    /// A stick that aims the ball, and two buttons.
    Bowling,
    /// A sight that a ball moves, and two buttons.
    Sight,
    /// Two joysticks, of which one player alone has both, and a sprung stick that throws the ball.
    Quarterback,
    /// Four joysticks, and a sprung stick for each team.
    Football,
    /// Three joysticks.
    PigOut,
    /// Two balls.
    Ataxx,
    /// Four joysticks.
    Soccer,
    /// Three joysticks on the later board.
    Brawl,
}

/// What the ports read, all inputs low while nothing is pressed but the analog ones.
#[derive(Clone, Copy, Debug)]
pub struct Ports {
    /// The six switch ports.
    pub switches: [u8; 6],
    /// The six analog ones: places of dials and balls, or levels of sticks and pedals.
    pub analog: [u8; 6],
    /// The sight of Danger Zone and Viper, 0 to 1023 from the left and the top.
    pub sight: [u16; 2],
    /// What the dials read last and gave.
    last: [(u8, u8); 4],
    coins: u8,
    /// The game is for two: the second player's start button came last.
    two: bool,
}

impl Default for Ports {
    fn default() -> Self {
        Self {
            switches: [0xFF; 6],
            analog: [0; 6],
            sight: [512; 2],
            last: [(0, 0); 4],
            coins: 0,
            two: false,
        }
    }
}

impl Stateful for Ports {
    fn state(&mut self, io: &mut StateIo) {
        self.switches.state(io);
        self.analog.state(io);
        self.sight.state(io);
        for l in &mut self.last {
            l.0.state(io);
            l.1.state(io);
        }
        self.coins.state(io);
        self.two.state(io);
    }
}

/// Steps that a wheel and a ball turn in a frame at the stick's end.
const WHEEL: i32 = 8;
const BALL: i32 = 6;

/// Bits of `bits` whose buttons player `p` holds.
fn held(input: &FrameInput, p: usize, bits: &[(u8, u16)]) -> u8 {
    bits.iter().filter(|b| input.pads[p].has(b.1)).fold(0, |v, b| v | b.0)
}

const RIGHT: u16 = ArcadePad::RIGHT;
const LEFT: u16 = ArcadePad::LEFT;
const DOWN: u16 = ArcadePad::DOWN;
const UP: u16 = ArcadePad::UP;
const B1: u16 = ArcadePad::BTN1;
const B2: u16 = ArcadePad::BTN2;
const START: u16 = ArcadePad::START;
const COIN: u16 = ArcadePad::COIN;
const SERVICE: u16 = ArcadePad::SERVICE;
const WAYS: [(u8, u16); 4] = [(1, RIGHT), (2, LEFT), (4, DOWN), (8, UP)];

impl Ports {
    /// A dial's or ball's port: the steps since the last look added up in five bits, and whether they went
    /// backwards.
    pub fn dial(&mut self, n: usize, analog: usize) -> u8 {
        let now = self.analog[analog];
        let (was, gave) = self.last[n];
        let delta = now.wrapping_sub(was) as i8;
        let back = match delta {
            0 => gave & 0x80,
            d if d < 0 => 0x80,
            _ => 0,
        };
        let steps = delta.unsigned_abs().min(0x1F);
        let gives = back | gave.wrapping_add(steps) & 0x1F;
        self.last[n] = (now, gives);
        gives
    }

    /// Redline Racer's pedal, in eight steps of a Gray code.
    pub fn pedal(&self, player: usize) -> u8 {
        const CODE: [u8; 8] = [0xF0, 0xE0, 0xC0, 0xD0, 0x90, 0xB0, 0x30, 0x70];
        CODE[usize::from(self.analog[2 + player] >> 5)] | 0x0F
    }

    fn turn(&mut self, n: usize, by: i32) {
        self.analog[n] = self.analog[n].wrapping_add(by as u8);
    }

    /// The controls of this frame.
    pub fn read(&mut self, controls: Controls, input: &FrameInput) {
        let test = input.service_active || input.pads[0].has(ArcadePad::TEST);
        // Axis `a` of player `p` from 0 to 255, the pad's directions being its ends.
        let level = |p: usize, a: usize, less: u16, more: u16| {
            let pad = input.pads[p];
            let v = match (a < 2 && pad.has(less), a < 2 && pad.has(more)) {
                (true, false) => -32_767,
                (false, true) => 32_767,
                _ => i32::from(input.axes[p][a]),
            };
            ((v + 32_768) >> 8) as u8
        };
        // The other way round, with the middle still at 128.
        let flip = |v: u8| 255 - v.saturating_sub(1);
        // The common ports of the first board: the coins, and the starts.
        let mut low = [0u8; 6];
        low[1] = held(input, 0, &[(8, COIN), (2, SERVICE)]) | held(input, 1, &[(4, COIN)]);
        low[3] = held(input, 0, &[(8, START)]) | held(input, 1, &[(4, START)]);
        match controls {
            Controls::Offroad | Controls::IndyHeat => {
                let mut pressed = [0u8; 3];
                for (p, pressed) in pressed.iter_mut().enumerate() {
                    let d = Drive::read(input, p);
                    let (wheel, gas) =
                        if controls == Controls::Offroad { (3 + p, p) } else { (p, 3 + p) };
                    self.turn(wheel, i32::from(d.steer) * WHEEL / 32_767);
                    self.analog[gas] = d.gas_in(0, 255);
                    *pressed = u8::from(d.extra[0]);
                }
                let coin = |p: usize| u8::from(input.pads[p].has(COIN));
                if controls == Controls::Offroad {
                    low[0] = pressed[0] << 4 | pressed[1] << 5 | pressed[2] << 6;
                    low[1] = coin(0) << 3 | coin(1) << 2 | coin(2) << 1;
                    low[3] = u8::from(test) << 3;
                } else {
                    // Its coins are pulses of a frame, and high.
                    let coins = coin(0) << 1 | coin(1) << 2 | coin(2) << 3;
                    low[0] = !(coins & !self.coins) & 0x0E;
                    self.coins = coins;
                    low[3..].copy_from_slice(&pressed);
                    low[5] |= u8::from(test) << 7;
                }
            }
            Controls::Redline => {
                for p in 0..2 {
                    let d = Drive::read(input, p);
                    self.turn(p, i32::from(d.steer) * WHEEL / 32_767);
                    self.analog[2 + p] = d.gas_in(0, 0xE0);
                }
            }
            Controls::Cerberus => {
                for p in 0..2 {
                    let pad =
                        i32::from(input.pads[p].has(RIGHT)) - i32::from(input.pads[p].has(LEFT));
                    self.turn(p, if pad == 0 { input.axis_turn(p, 0, BALL) } else { pad * BALL });
                    low[p * 2] = held(input, p, &[(0x40, B1), (0x80, B2)]);
                }
            }
            Controls::Mayhem => {
                let buttons = [(2, B1), (8, B2), (4, ArcadePad::BTN3)];
                low[0] = held(input, 0, &buttons) << 4 | held(input, 1, &buttons);
                low[2] = held(input, 0, &WAYS) << 4 | held(input, 1, &WAYS);
            }
            Controls::Baseball => {
                low[0] = held(input, 0, &[(0x80, B1), (0x40, B2)]);
                low[2] = held(
                    input,
                    0,
                    &[
                        (0x20, ArcadePad::BTN5),
                        (0x10, ArcadePad::BTN6),
                        (0x80, ArcadePad::BTN3),
                        (0x40, ArcadePad::BTN4),
                    ],
                );
                self.analog[0] = flip(level(0, 1, DOWN, UP));
                self.analog[1] = level(0, 0, LEFT, RIGHT);
                // The second stick is the first player's right one, or the second player's.
                let [x, y] = [2, 3].map(|a| level(0, a, 0, 0));
                let other = [level(1, 0, LEFT, RIGHT), level(1, 1, DOWN, UP)];
                let pick = |a: u8, b: u8| if b.abs_diff(0x80) > a.abs_diff(0x80) { b } else { a };
                self.analog[4] = pick(x, other[0]);
                self.analog[5] = flip(pick(y, other[1]));
            }
            Controls::Bowling => {
                low[0] = held(input, 0, &[(0x80, B1), (0x40, B2)]);
                self.analog[0] = flip(level(0, 1, DOWN, UP));
                // Its right end is at 224, and its middle at 128.
                self.analog[1] = match u32::from(level(0, 0, LEFT, RIGHT)) {
                    x @ 0..=128 => x as u8,
                    x => (128 + (x - 128) * 96 / 127) as u8,
                };
            }
            Controls::Sight => {
                let g = &input.guns[0];
                low[0] = u8::from(g.fire) << 5 | u8::from(g.second) << 6;
                self.sight = [g.x, g.y].map(|v| (v * 1023 / gun::AIM_ONE).clamp(0, 1023) as u16);
            }
            Controls::Quarterback => {
                if input.pads[1].has(START) {
                    self.two = true;
                } else if input.pads[0].has(START) {
                    self.two = false;
                }
                low[0] = held(input, 1, &[(0x10, B1)]) | held(input, 0, &[(1, B1)]);
                low[2] = held(input, 1, &WAYS) << 4 | held(input, 0, &WAYS);
                if !self.two {
                    // The offense plays on the left and the defense on the right, so a player who is
                    // alone has both.
                    low[0] |= low[0] << 4;
                    low[2] |= low[2] << 4;
                }
                for (a, at) in self.analog[..2].iter_mut().enumerate() {
                    let [one, two] = [0, 1].map(|p| level(p, 2 + a, 0, 0));
                    let v = if two.abs_diff(128) > one.abs_diff(128) { two } else { one };
                    *at = if a == 0 { v } else { flip(v) };
                }
            }
            Controls::Football => {
                low[0] = held(input, 0, &[(0x10, B1)]) | held(input, 1, &[(1, B1)]);
                low[2] = held(input, 0, &WAYS) << 4 | held(input, 1, &WAYS);
                low[4] = held(input, 2, &[(0x10, B1), (0x40, START)])
                    | held(input, 3, &[(1, B1), (0x80, START)]);
                low[5] = held(input, 2, &WAYS) << 4 | held(input, 3, &WAYS);
                for (p, [x, y]) in [(0, [0, 1]), (2, [5, 4])] {
                    self.analog[x] = level(p, 2, 0, 0);
                    self.analog[y] = flip(level(p, 3, 0, 0));
                }
            }
            Controls::PigOut => {
                let coins = held(input, 0, &[(2, COIN)]) | held(input, 1, &[(8, COIN)]);
                low[1] = coins | held(input, 2, &[(2, COIN)]);
                low[0] = held(input, 2, &[(2, B2), (4, RIGHT), (8, DOWN)])
                    | held(input, 1, &[(0x20, B2), (0x40, LEFT), (0x80, UP)]);
                low[2] = held(input, 2, &[(1, START), (2, B1), (4, LEFT), (8, UP)])
                    | held(input, 1, &[(0x10, START), (0x20, B1), (0x40, RIGHT), (0x80, DOWN)]);
                low[3] = u8::from(test) << 2;
                low[4] = held(
                    input,
                    0,
                    &[(2, UP), (4, DOWN), (8, LEFT), (16, RIGHT), (32, B1), (64, B2), (128, START)],
                );
            }
            Controls::Ataxx => {
                low = [0; 6];
                low[0] = held(input, 0, &[(1, COIN), (0x10, START), (0x20, B1)])
                    | held(input, 1, &[(2, COIN), (0x40, START), (0x80, B1)])
                    | u8::from(test) << 3;
                for p in 0..2 {
                    let has = |b| i32::from(input.pads[p].has(b));
                    let pad = [has(RIGHT) - has(LEFT), has(UP) - has(DOWN)];
                    for (a, pad) in pad.into_iter().enumerate() {
                        let by = if pad == 0 { input.axis_turn(p, a, BALL) } else { pad * BALL };
                        self.turn(p * 2 + a, if a == 0 { by } else { -by });
                    }
                }
            }
            Controls::Soccer => {
                low = [0; 6];
                for p in 0..4 {
                    low[0] |= held(input, p, &[(1 << p, COIN), (0x10 << p, B2)]);
                    low[3 + p / 2] |= held(input, p, &WAYS) << (4 - p % 2 * 4);
                }
                low[2] = u8::from(test) << 2;
                low[5] = held(input, 0, &[(4, B1), (8, START)])
                    | held(input, 1, &[(1, B1), (2, START)])
                    | held(input, 2, &[(0x10, B1), (0x20, START)])
                    | held(input, 3, &[(0x40, B1), (0x80, START)]);
            }
            Controls::Brawl => {
                low = [0; 6];
                let coin = |p: usize| u8::from(input.pads[p].has(COIN));
                let coins = coin(1) << 1 | coin(0) << 2 | coin(2) << 3;
                low[0] = !(coins & !self.coins) & 0x0E | u8::from(test) << 7;
                self.coins = coins;
                for (p, port) in [(0, 4), (1, 3), (2, 5)] {
                    low[port] = held(input, p, &WAYS)
                        | held(input, p, &[(0x10, B1), (0x20, B2), (0x40, START)]);
                }
            }
        }
        self.switches = low.map(|v| !v);
    }
}

impl Controls {
    /// Whether the left stick is a joystick that the game reads as switches.
    #[must_use]
    pub const fn stick_is_pad(self) -> bool {
        matches!(self, Self::Quarterback | Self::Football)
    }

    /// The menu's hints.
    #[must_use]
    pub fn hints(self) -> Vec<ControlHint> {
        match self {
            Self::Offroad => drive::hints(Shifter::None, true, &["nitro"])
                .into_iter()
                .filter(|h| h.1 != "brake")
                .collect(),
            Self::IndyHeat => drive::hints(Shifter::None, true, &["turbo"])
                .into_iter()
                .filter(|h| h.1 != "brake")
                .collect(),
            Self::Redline => drive::hints(Shifter::None, false, &[]),
            Self::Cerberus => vec![("Left stick", "turn"), ("A", "fire"), ("B", "thrust")],
            Self::Mayhem | Self::PigOut | Self::Soccer | Self::Brawl => Vec::new(),
            Self::Baseball => vec![
                ("Left stick", "bat, aim the throw"),
                ("Right stick", "pitch"),
                ("A", "go back"),
                ("B", "extra base"),
                ("X", "run / cut off"),
                ("Y", "run / aim"),
                ("L1 / R1", "run and steal left / right"),
            ],
            Self::Bowling => vec![("Left stick", "aim, and throw"), ("A", "left"), ("B", "right")],
            Self::Sight => {
                vec![("Either stick", "aim"), ("R2 or A", "shoot"), ("L2 or B", "second weapon")]
            }
            Self::Quarterback | Self::Football => vec![
                ("Left stick", "run"),
                ("Right stick", "pull back and let go: pass, kick"),
                ("A", "choose"),
            ],
            Self::Ataxx => vec![("Left stick", "move"), ("A", "choose")],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dial_adds_up_its_steps_both_ways_and_says_which_way_it_went() {
        let mut p = Ports::default();
        p.turn(3, 5);
        assert_eq!(p.dial(0, 3), 5);
        assert_eq!(p.dial(0, 3), 5);
        p.turn(3, -3);
        assert_eq!(p.dial(0, 3), 0x80 | 8);
        p.turn(3, 100);
        assert_eq!(p.dial(0, 3), (8 + 0x1F) & 0x1F);
    }

    #[test]
    fn nothing_pressed_leaves_every_switch_open_and_every_stick_in_its_middle() {
        for c in [Controls::Baseball, Controls::Quarterback, Controls::Football, Controls::Bowling]
        {
            let mut p = Ports::default();
            p.read(c, &FrameInput::default());
            assert_eq!(p.switches, [0xFF; 6], "{c:?}");
            assert_eq!(p.analog[..2], [0x80; 2], "{c:?}");
        }
    }

    #[test]
    fn one_player_has_both_sides_of_quarterback_until_a_second_one_starts() {
        let mut p = Ports::default();
        let mut input = FrameInput::default();
        input.pads[0] = ArcadePad(B1 | UP);
        p.read(Controls::Quarterback, &input);
        assert_eq!((p.switches[0], p.switches[2]), (!0x11, !0x88));
        input.pads[1] = ArcadePad(START);
        p.read(Controls::Quarterback, &input);
        assert_eq!((p.switches[0], p.switches[2]), (!0x01, !0x08));
    }
}
