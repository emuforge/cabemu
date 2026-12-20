//! A game's input ports: its line of the board's table, its sticks, and the settings of the
//! menu as DIP switches.

use cab_board::ports::Ports;
use forge_state::{StateIo, Stateful};

use crate::{ArcadePad, Difficulty, DriverConfig, FrameInput};

/// How far a stick is pushed before it counts as a direction.
const PUSHED: i16 = 12_000;

/// The most ports a board here has.
pub const PORTS: usize = 10;

/// DIP switches that stand for a setting of the menu.
#[derive(Clone, Copy, Debug)]
pub struct Dip {
    /// The port's index.
    pub port: usize,
    /// The switches.
    pub mask: u8,
}

/// Which switches the menu's settings turn.
#[derive(Clone, Copy, Debug, Default)]
pub struct Dips {
    /// The ports of DIP banks A and B.
    pub banks: [Option<usize>; 2],
    /// Free play, and the switches' value for it.
    pub free_play: Option<(Dip, u8)>,
    /// Difficulty, and the switches' values from the easiest to the hardest.
    pub difficulty: Option<(Dip, [u8; 5])>,
}

#[derive(Clone, Copy, Debug, Default)]
struct Stick {
    held: u16,
    chosen: u16,
}

forge_state::state_struct!(Stick { held, chosen });

#[derive(Clone, Copy, Debug, Default)]
struct Coin {
    held: bool,
    left: u8,
}

forge_state::state_struct!(Coin { held, left });

const VERTICAL: u16 = ArcadePad::UP | ArcadePad::DOWN;
const HORIZONTAL: u16 = ArcadePad::LEFT | ArcadePad::RIGHT;

impl Stick {
    /// The one direction a 4-way stick gives. On a diagonal the direction just added wins, so
    /// that rolling from one to the other turns at once; a diagonal from nowhere is horizontal.
    fn four_way(&mut self, now: u16) -> u16 {
        if now != self.held {
            let diagonal = now & VERTICAL != 0 && now & HORIZONTAL != 0;
            let added = now & !self.held;
            self.chosen = if !diagonal {
                now
            } else if added & HORIZONTAL != 0 {
                now & HORIZONTAL
            } else if added & VERTICAL != 0 {
                now & VERTICAL
            } else if self.chosen & now != 0 {
                self.chosen & now
            } else {
                now & HORIZONTAL
            };
            self.held = now;
        }
        self.chosen
    }
}

/// The inputs of one game.
pub struct Inputs {
    ports: Option<Ports>,
    tags: usize,
    dips: Dips,
    four_way: bool,
    /// Frames a coin closes its switch for, whatever the button does (0: as long as it is held).
    coin_frames: u8,
    sticks: [Stick; 2],
    coins: [Coin; 2],
}

impl Inputs {
    /// `game`'s inputs from the board's `table`, whose columns are `tags`.
    #[must_use]
    pub fn new(table: &str, game: &str, tags: &[&str], dips: Dips) -> Self {
        Self {
            ports: Ports::find(table, game, tags),
            tags: tags.len().min(PORTS),
            dips,
            four_way: false,
            coin_frames: 0,
            sticks: [Stick::default(); 2],
            coins: [Coin::default(); 2],
        }
    }

    /// Whether the game's stick has four ways.
    #[must_use]
    pub fn four_way(mut self, yes: bool) -> Self {
        self.four_way = yes;
        self
    }

    /// A coin closes its switch for `frames` frames.
    #[must_use]
    pub fn coin_frames(mut self, frames: u8) -> Self {
        self.coin_frames = frames;
        self
    }

    /// The sticks and coins are let go.
    pub fn reset(&mut self) {
        self.sticks = [Stick::default(); 2];
        self.coins = [Coin::default(); 2];
    }

    /// The pads with the left stick as directions, one at a time on a 4-way stick, and the
    /// coins as the switch sees them.
    pub fn pads(&mut self, input: &FrameInput) -> FrameInput {
        let mut out = *input;
        for p in 0..2 {
            let mut bits = input.pads[p].0;
            let [x, y, ..] = input.axes[p];
            let pushed = [
                (ArcadePad::RIGHT, x > PUSHED),
                (ArcadePad::LEFT, x < -PUSHED),
                (ArcadePad::UP, y > PUSHED),
                (ArcadePad::DOWN, y < -PUSHED),
            ];
            for (bit, on) in pushed {
                if on {
                    bits |= bit;
                }
            }
            if self.four_way {
                let ways = VERTICAL | HORIZONTAL;
                bits = (bits & !ways) | self.sticks[p].four_way(bits & ways);
            }
            if self.coin_frames != 0 {
                let coin = &mut self.coins[p];
                let now = bits & ArcadePad::COIN != 0;
                if now && !coin.held {
                    coin.left = self.coin_frames;
                }
                coin.held = now;
                bits &= !ArcadePad::COIN;
                if coin.left > 0 {
                    coin.left -= 1;
                    bits |= ArcadePad::COIN;
                }
            }
            out.pads[p] = ArcadePad(bits);
        }
        out
    }

    /// Each port's value, with the menu's settings on its DIP switches.
    #[must_use]
    pub fn read(&self, pads: &FrameInput, config: &DriverConfig) -> [u8; PORTS] {
        let mut out = [0xFF; PORTS];
        let Some(ports) = &self.ports else { return out };
        for (o, v) in out.iter_mut().zip(ports.read(pads)).take(self.tags) {
            *o = v;
        }
        let mut set = |dip: Dip, v: u8| out[dip.port] = (out[dip.port] & !dip.mask) | v;
        for (bank, value) in self.dips.banks.iter().zip([config.dip_a, config.dip_b]) {
            if let (Some(port), true) = (*bank, value != 0) {
                set(Dip { port, mask: 0xFF }, value);
            }
        }
        if let (Some((dip, values)), true) =
            (self.dips.difficulty, config.difficulty != Difficulty::Default)
        {
            set(dip, values[config.difficulty.to_index() - 1]);
        }
        if let (Some((dip, v)), true) = (self.dips.free_play, config.free_play) {
            set(dip, v);
        }
        out
    }
}

impl Stateful for Inputs {
    fn state(&mut self, io: &mut StateIo) {
        self.sticks.state(io);
        self.coins.state(io);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TABLE: &str =
        "g\tff\tf8\tP1/8/8/P1_JOYSTICK_UP P1/4/4/P1_JOYSTICK_RIGHT P1/40/40/COIN1\n";

    fn held(bits: u16) -> FrameInput {
        let mut i = FrameInput::default();
        i.pads[0] = ArcadePad(bits);
        i
    }

    #[test]
    fn a_four_way_stick_turns_to_the_direction_just_added() {
        let mut s = Stick::default();
        assert_eq!(s.four_way(ArcadePad::RIGHT), ArcadePad::RIGHT);
        assert_eq!(s.four_way(ArcadePad::RIGHT | ArcadePad::UP), ArcadePad::UP);
        assert_eq!(s.four_way(ArcadePad::RIGHT | ArcadePad::UP), ArcadePad::UP);
        assert_eq!(s.four_way(ArcadePad::RIGHT), ArcadePad::RIGHT);
        assert_eq!(s.four_way(0), 0);
    }

    #[test]
    fn the_left_stick_is_a_joystick_and_a_coin_is_a_pulse() {
        let mut i = Inputs::new(TABLE, "g", &["P1", "DSW"], Dips::default()).coin_frames(2);
        let mut f = held(ArcadePad::COIN);
        f.axes[0] = [0, 20_000, 0, 0];
        let config = DriverConfig::default();
        let mut coin = Vec::new();
        for _ in 0..4 {
            let pads = i.pads(&f);
            let ports = i.read(&pads, &config);
            assert_eq!(ports[0] & 0x08, 0, "up is held");
            coin.push(ports[0] & 0x40 == 0);
        }
        assert_eq!(coin, [true, true, false, false]);
    }

    #[test]
    fn the_menus_settings_turn_the_switches() {
        let dip = |mask| Dip { port: 1, mask };
        let dips = Dips {
            banks: [Some(1), None],
            free_play: Some((dip(0xF0), 0)),
            difficulty: Some((dip(3), [3, 3, 2, 1, 0])),
        };
        let i = Inputs::new(TABLE, "g", &["P1", "DSW"], dips);
        let mut c = DriverConfig::default();
        assert_eq!(i.read(&held(0), &c)[1], 0xF8);
        c.difficulty = Difficulty::Hard;
        assert_eq!(i.read(&held(0), &c)[1], 0xF9);
        c.free_play = true;
        assert_eq!(i.read(&held(0), &c)[1], 0x09);
        c = DriverConfig { dip_a: 0x55, ..DriverConfig::default() };
        assert_eq!(i.read(&held(0), &c)[1], 0x55);
    }
}
