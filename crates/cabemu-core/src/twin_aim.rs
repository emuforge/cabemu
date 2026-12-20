//! Shooting with the right stick in games whose cabinet had one joystick and shot the way the
//! player walked.
//!
//! No joystick can walk one way and shoot another there, so this is not the cabinet's: while the right
//! stick is pushed, the direction that the game keeps for the player is set to the stick's, and the fire
//! button is held. With the stick at rest, or the setting off, the game's memory is never touched and
//! everything is as on the board.

use cab_drivers::{ArcadePad, FrameInput};
use cab_rom::RomSetDesc;

/// Where a game keeps one player, as offsets in the board's work RAM.
struct Walker {
    /// A byte that has this value while the player is in the game.
    alive: (usize, u8),
    /// The byte with the direction that the player faces, clockwise from up.
    facing: usize,
}

/// A game, by its parent set, or one of its sets that keeps the players elsewhere.
struct Game {
    set: &'static str,
    /// How many directions a turn has.
    turn: u8,
    players: &'static [Walker],
}

/// Found by comparing the work RAM after walking each way.
static GAMES: [Game; 2] = [
    Game {
        set: "outzonec",
        turn: 64,
        players: &[
            Walker { alive: (0x1E6E, 1), facing: 0x1E8D },
            Walker { alive: (0x1EEE, 1), facing: 0x1F0D },
        ],
    },
    Game {
        set: "outzone",
        turn: 64,
        players: &[
            Walker { alive: (0x1E72, 2), facing: 0x1E91 },
            Walker { alive: (0x1EF2, 2), facing: 0x1F11 },
        ],
    },
];

/// How far the stick is pushed before it shoots, of 32,767.
const PUSHED: f32 = 13_107.0;

fn game(set: &RomSetDesc) -> Option<&'static Game> {
    let named = |name: &str| GAMES.iter().find(|game| game.set == name);
    named(set.shortname).or_else(|| named(set.canonical_parent()))
}

/// Whether this game shoots with the right stick.
pub fn has(set: &RomSetDesc) -> bool {
    game(set).is_some()
}

/// Turns each player to the right stick's direction in `ram`, and holds their fire button.
pub fn apply(set: &RomSetDesc, ram: &mut [u8], input: &mut FrameInput) {
    let Some(game) = game(set) else { return };
    for (p, walker) in game.players.iter().enumerate() {
        let [_, _, x, y] = input.axes[p].map(f32::from);
        if x * x + y * y < PUSHED * PUSHED || ram.get(walker.alive.0) != Some(&walker.alive.1) {
            continue;
        }
        let turn = f32::from(game.turn);
        let step = (x.atan2(y) / std::f32::consts::TAU * turn).round().rem_euclid(turn);
        if let Some(facing) = ram.get_mut(walker.facing) {
            *facing = step as u8;
        }
        input.pads[p].0 |= ArcadePad::BTN1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_game_is_a_set_with_its_players_in_their_own_places() {
        for game in &GAMES {
            assert!(cab_drivers::registry::find_rom_set(game.set).is_some(), "{}", game.set);
            assert!(game.players.iter().all(|p| p.alive.0 < p.facing && p.facing - p.alive.0 < 64));
        }
    }

    #[test]
    fn the_right_stick_turns_a_living_player_and_fires_and_at_rest_changes_nothing() {
        let shoot = |x, y, alive| {
            let mut ram = vec![0xEE; 0x4000];
            ram[0x1EF2] = alive;
            let mut input = FrameInput::default();
            input.axes[1] = [0, 0, x, y];
            let set = cab_drivers::registry::find_rom_set("outzone").unwrap();
            apply(set, &mut ram, &mut input);
            (ram[0x1F11], input.pads[1].has(ArcadePad::BTN1), ram[0x1E91])
        };
        assert_eq!(shoot(32_767, 0, 2), (16, true, 0xEE), "right, and only player 2");
        assert_eq!(shoot(-23_000, -23_000, 2).0, 40, "down and left");
        assert_eq!(shoot(-300, 32_767, 2).0, 0, "a hair left of up is up");
        assert_eq!(shoot(3_000, 3_000, 2), (0xEE, false, 0xEE), "at rest");
        assert_eq!(shoot(32_767, 0, 0), (0xEE, false, 0xEE), "not in the game");
    }
}
