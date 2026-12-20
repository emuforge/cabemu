//! What differs between Gottlieb's games: memory, sound board, switches and controls. From the
//! machine configurations and input ports of MAME 0.289's `src/mame/gottlieb/gottlieb.cpp`
//! (BSD-3-Clause).

use super::video::TileSource;
use crate::{ArcadePad, ControlHint};

/// Where the program has RAM or ROM at 0x1000..0x3000.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Low {
    /// RAM in both pages.
    RamRam,
    /// RAM at 0x1000, ROM at 0x2000.
    RamRom,
    /// ROM in both pages.
    RomRom,
}

/// The sound board.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SoundBoard {
    /// The first one, without speech.
    One,
    /// The first one with its Votrax SC-01.
    OneSpeech,
    /// The second one.
    Two,
}

/// What bits 4 to 7 of the output latch drive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Latch {
    /// The coin counter.
    Plain,
    /// Bit 5 is Q*bert's knocker.
    Knocker,
    /// Bit 4 chooses the sprite ROM half.
    SpriteBank,
    /// Bits 5 and 6 choose whose joystick is read.
    Sticks,
}

/// What holds an input bit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum By {
    /// A button of a player's pad (from 0).
    Pad(u8, u16),
    /// The same button of any pad, for cabinets whose players take turns at one panel.
    Any(u16),
    /// The second stick of the first player: up, down, left, right.
    Second(u8),
    /// The test switch.
    Test,
    /// The button that goes through the test menu.
    TestSelect,
}

/// How the joystick port is read besides the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Special {
    /// Nothing more.
    None,
    /// A stick turned by 45 degrees in the low four bits: the bits of down-right, up-left,
    /// up-right and down-left, and whether the face buttons are hops too.
    Hop([u8; 4], bool),
    /// A knob at 0x5803 beside a stick, with its counts a frame at full turn.
    Knob(i32),
    /// A knob at 0x5803 that the left stick turns, with its counts a frame at full turn.
    Wall(i32),
    /// A ball at 0x5802 and 0x5803, with its counts a frame at full push.
    Ball(i32),
    /// The joystick that the latch chooses, in the low four bits.
    Stooges,
}

/// One input bit: port 0x5801 (1) or 0x5804 (4), its mask, whether it rests at 1, what holds it.
pub type Input = (u8, u8, bool, By);

/// A switch setting: the mask and value in the DIP switch byte.
pub type Switch = (u8, u8);

/// One game.
#[derive(Clone, Copy, Debug)]
pub struct Game {
    /// MAME's name.
    pub name: &'static str,
    /// Memory at 0x1000..0x3000.
    pub low: Low,
    /// Where the tiles come from.
    pub tiles: TileSource,
    /// The sound board.
    pub sound: SoundBoard,
    /// The output latch.
    pub latch: Latch,
    /// The DIP switches as the factory sets them.
    pub switches: u8,
    /// Free play, where the game has it.
    pub free_play: Option<Switch>,
    /// Easiest to hardest, where the game has a setting for it.
    pub difficulty: &'static [Switch],
    /// Ports 0x5801 and 0x5804 with nothing held, but for the inputs of the table.
    pub idle: [u8; 2],
    /// The inputs.
    pub inputs: &'static [Input],
    /// The rest of the controls.
    pub special: Special,
    /// The controls for the menu.
    pub hints: &'static [ControlHint],
}

const UP: u16 = ArcadePad::UP;
const DOWN: u16 = ArcadePad::DOWN;
const LEFT: u16 = ArcadePad::LEFT;
const RIGHT: u16 = ArcadePad::RIGHT;
const B1: u16 = ArcadePad::BTN1;
const B2: u16 = ArcadePad::BTN2;
const START: u16 = ArcadePad::START;
const COIN: u16 = ArcadePad::COIN;

const fn high(port: u8, mask: u8, by: By) -> Input {
    (port, mask, false, by)
}

const fn pad(port: u8, mask: u8, player: u8, button: u16) -> Input {
    high(port, mask, By::Pad(player, button))
}

const fn any(port: u8, mask: u8, button: u16) -> Input {
    high(port, mask, By::Any(button))
}

const HOP_HINTS: &[ControlHint] = &[
    ("Left stick, D-pad", "hop along a diagonal (push to a corner)"),
    ("L1, R1, L2, R2", "hop up-left, up-right, down-left, down-right"),
];

const TEST_1_LOW: Input = (1, 0x01, true, By::Test);
const TEST_40_LOW: Input = (1, 0x40, true, By::Test);
const SELECT_2: Input = high(1, 0x02, By::TestSelect);
const SELECT_80: Input = high(1, 0x80, By::TestSelect);

const QBERT_INPUTS: &[Input] = &[
    pad(1, 0x01, 0, START),
    pad(1, 0x02, 1, START),
    pad(1, 0x04, 0, COIN),
    pad(1, 0x08, 1, COIN),
    TEST_40_LOW,
    SELECT_80,
];

const QBERT: Game = Game {
    name: "qbert",
    low: Low::RamRam,
    tiles: TileSource::Rom,
    sound: SoundBoard::OneSpeech,
    latch: Latch::Knocker,
    switches: 0x02,
    free_play: Some((0x10, 0x10)),
    difficulty: &[],
    idle: [0, 0],
    inputs: QBERT_INPUTS,
    special: Special::Hop([1, 2, 4, 8], true),
    hints: HOP_HINTS,
};

/// Every game.
pub static GAMES: &[Game] = &[
    QBERT,
    Game { name: "sqbert", ..QBERT },
    Game {
        name: "qbertqub",
        latch: Latch::SpriteBank,
        switches: 0x00,
        free_play: Some((0x35, 0x35)),
        difficulty: &[(0x80, 0x00), (0x80, 0x80)],
        inputs: &[
            pad(1, 0x01, 0, START),
            pad(1, 0x02, 1, START),
            pad(1, 0x08, 0, COIN),
            pad(1, 0x04, 1, COIN),
            TEST_40_LOW,
            SELECT_80,
        ],
        ..QBERT
    },
    Game {
        name: "mplanets",
        sound: SoundBoard::One,
        latch: Latch::Plain,
        switches: 0x00,
        free_play: Some((0x14, 0x14)),
        difficulty: &[(0xC0, 0x40), (0xC0, 0x00), (0xC0, 0x80), (0xC0, 0xC0)],
        inputs: &[
            pad(1, 0x01, 0, COIN),
            pad(1, 0x02, 1, COIN),
            high(1, 0x40, By::TestSelect),
            (1, 0x80, true, By::Test),
            any(4, 0x01, UP),
            any(4, 0x02, RIGHT),
            any(4, 0x04, DOWN),
            any(4, 0x08, LEFT),
            any(4, 0x10, B1),
            pad(4, 0x20, 0, START),
            pad(4, 0x40, 1, START),
            any(4, 0x80, B2),
        ],
        special: Special::Knob(12),
        hints: &[
            ("Left stick, D-pad", "fly"),
            ("Right stick left and right, L1, R1", "turn the ship (the knob)"),
            ("R2 or A", "fire"),
            ("B", "second button"),
        ],
        ..QBERT
    },
    Game {
        name: "krull",
        low: Low::RomRom,
        tiles: TileSource::Ram,
        sound: SoundBoard::One,
        latch: Latch::Plain,
        switches: 0x00,
        free_play: Some((0x14, 0x14)),
        difficulty: &[(0x02, 0x00), (0x02, 0x02)],
        inputs: &[
            TEST_1_LOW,
            SELECT_2,
            pad(1, 0x04, 0, COIN),
            pad(1, 0x08, 1, COIN),
            pad(1, 0x40, 0, START),
            pad(1, 0x80, 1, START),
            high(4, 0x01, By::Second(0)),
            high(4, 0x02, By::Second(3)),
            high(4, 0x04, By::Second(1)),
            high(4, 0x08, By::Second(2)),
            pad(4, 0x10, 0, UP),
            pad(4, 0x20, 0, RIGHT),
            pad(4, 0x40, 0, DOWN),
            pad(4, 0x80, 0, LEFT),
        ],
        special: Special::None,
        hints: &[
            ("Left stick, D-pad", "move"),
            ("Right stick, or Y, A, X, B", "throw up, down, left, right"),
        ],
        ..QBERT
    },
    Game {
        name: "curvebal",
        sound: SoundBoard::One,
        latch: Latch::Plain,
        switches: 0x04,
        free_play: Some((0xC2, 0xC2)),
        difficulty: &[(0x11, 0x00), (0x11, 0x10), (0x11, 0x01), (0x11, 0x11)],
        inputs: &[
            TEST_1_LOW,
            SELECT_2,
            pad(1, 0x04, 0, COIN),
            pad(1, 0x08, 1, COIN),
            pad(4, 0x02, 0, B1),
            // The panel has no start buttons: a batter's starts a game for one, a pitcher's for two.
            pad(4, 0x02, 0, START),
            pad(4, 0x04, 1, START),
            pad(4, 0x40, 0, B2),
            // Alone, the player also pitches; a second player has the pitching side.
            pad(4, 0x04, 0, ArcadePad::BTN3),
            pad(4, 0x04, 0, ArcadePad::BTN5),
            pad(4, 0x10, 0, ArcadePad::BTN4),
            pad(4, 0x10, 0, ArcadePad::BTN6),
            pad(4, 0x04, 1, B1),
            pad(4, 0x10, 1, B2),
        ],
        special: Special::None,
        hints: &[
            ("A", "swing"),
            ("B", "bunt"),
            ("X or L1", "pitch left"),
            ("Y or R1", "pitch right"),
            ("Player 2's A, B", "pitch left, pitch right"),
        ],
        ..QBERT
    },
    Game {
        name: "insector",
        sound: SoundBoard::One,
        latch: Latch::Plain,
        switches: 0x08,
        free_play: Some((0x20, 0x20)),
        inputs: &[
            pad(1, 0x01, 0, B1),
            pad(1, 0x01, 0, START),
            pad(1, 0x02, 0, B2),
            pad(1, 0x02, 1, START),
            pad(1, 0x04, 0, COIN),
            pad(1, 0x08, 1, COIN),
            pad(1, 0x10, 1, B1),
            pad(1, 0x20, 1, B2),
            TEST_40_LOW,
            any(4, 0x01, UP),
            any(4, 0x02, RIGHT),
            any(4, 0x04, DOWN),
            any(4, 0x08, LEFT),
        ],
        special: Special::None,
        hints: &[("Left stick, D-pad", "move"), ("A or B", "spray")],
        ..QBERT
    },
    Game {
        name: "tylz",
        latch: Latch::Plain,
        switches: 0x08,
        free_play: Some((0x11, 0x11)),
        difficulty: &[(0xC0, 0x00), (0xC0, 0x40), (0xC0, 0x80), (0xC0, 0xC0)],
        idle: [0, 0x80],
        inputs: &[
            TEST_1_LOW,
            SELECT_2,
            pad(1, 0x08, 0, COIN),
            pad(1, 0x04, 1, COIN),
            any(4, 0x10, B1),
            pad(4, 0x20, 0, START),
            pad(4, 0x40, 1, START),
        ],
        // Its stick's directions are the board's diagonals, as on Q*bert.
        special: Special::Hop([2, 8, 4, 1], false),
        hints: &[HOP_HINTS[0], HOP_HINTS[1], ("A", "fire")],
        ..QBERT
    },
    Game {
        name: "argusg",
        low: Low::RomRom,
        tiles: TileSource::Ram,
        sound: SoundBoard::One,
        latch: Latch::Plain,
        switches: 0x12,
        free_play: Some((0x08, 0x08)),
        difficulty: &[(0x40, 0x00), (0x40, 0x40)],
        inputs: &[
            TEST_1_LOW,
            SELECT_2,
            pad(1, 0x04, 0, COIN),
            pad(1, 0x08, 1, COIN),
            any(4, 0x01, B2),
            any(4, 0x02, B1),
            pad(4, 0x02, 0, START),
            pad(4, 0x04, 1, START),
        ],
        special: Special::Ball(8),
        hints: &[("Left stick, D-pad", "the ball"), ("A, B", "buttons 1 and 2")],
        ..QBERT
    },
    Game {
        name: "screwloo",
        tiles: TileSource::RamBelow40,
        sound: SoundBoard::Two,
        latch: Latch::Plain,
        switches: 0x40,
        free_play: Some((0x08, 0x08)),
        inputs: &[
            TEST_1_LOW,
            SELECT_2,
            pad(1, 0x04, 0, COIN),
            pad(1, 0x08, 1, COIN),
            pad(1, 0x10, 0, RIGHT),
            pad(1, 0x20, 0, LEFT),
            pad(1, 0x40, 0, DOWN),
            pad(1, 0x80, 0, UP),
            high(4, 0x01, By::Second(3)),
            high(4, 0x02, By::Second(2)),
            high(4, 0x04, By::Second(1)),
            high(4, 0x08, By::Second(0)),
            // The start button is the supercharge in play.
            pad(4, 0x20, 0, START),
            pad(4, 0x20, 0, ArcadePad::BTN5),
            pad(4, 0x20, 0, ArcadePad::BTN6),
            pad(4, 0x10, 1, START),
        ],
        special: Special::None,
        hints: &[
            ("Left stick, D-pad", "move"),
            ("Right stick, or Y, A, X, B", "throw up, down, left, right"),
            ("L1, R1, Start", "supercharge"),
        ],
        ..QBERT
    },
    Game {
        name: "3stooges",
        low: Low::RamRom,
        tiles: TileSource::Ram,
        sound: SoundBoard::Two,
        latch: Latch::Sticks,
        switches: 0xC0,
        free_play: Some((0x14, 0x14)),
        difficulty: &[(0x02, 0x00), (0x02, 0x02)],
        idle: [0x10, 0],
        inputs: &[
            TEST_1_LOW,
            SELECT_2,
            pad(1, 0x08, 0, COIN),
            pad(1, 0x04, 1, COIN),
            pad(4, 0x20, 0, B1),
            pad(4, 0x20, 0, START),
            pad(4, 0x10, 1, B1),
            pad(4, 0x10, 1, START),
            pad(4, 0x40, 2, B1),
            pad(4, 0x40, 2, START),
        ],
        special: Special::Stooges,
        hints: &[("Left stick, D-pad", "move"), ("A", "throw, slap, pick up; start")],
    },
    Game {
        name: "vidvince",
        low: Low::RamRom,
        tiles: TileSource::RamFrom80,
        sound: SoundBoard::Two,
        latch: Latch::Plain,
        switches: 0x45,
        free_play: Some((0x09, 0x00)),
        difficulty: &[(0x20, 0x00), (0x20, 0x20)],
        idle: [0xF0, 0],
        inputs: &[
            high(1, 0x01, By::Test),
            SELECT_2,
            pad(1, 0x08, 0, COIN),
            pad(1, 0x04, 1, COIN),
            any(4, 0x01, UP),
            any(4, 0x02, DOWN),
            any(4, 0x04, LEFT),
            any(4, 0x08, RIGHT),
            any(4, 0x20, B1),
            pad(4, 0x20, 0, START),
            any(4, 0x40, B2),
            pad(4, 0x40, 1, START),
        ],
        special: Special::None,
        hints: &[("Left stick, D-pad", "move"), ("A or B", "pick up or drop a cage")],
    },
    Game {
        name: "wizwarz",
        sound: SoundBoard::Two,
        latch: Latch::Plain,
        switches: 0x00,
        free_play: Some((0xC0, 0xC0)),
        difficulty: &[(0x04, 0x00), (0x04, 0x04)],
        inputs: &[
            TEST_1_LOW,
            SELECT_2,
            pad(1, 0x04, 0, COIN),
            pad(1, 0x08, 1, COIN),
            high(4, 0x01, By::Second(2)),
            high(4, 0x02, By::Second(0)),
            high(4, 0x04, By::Second(3)),
            high(4, 0x08, By::Second(1)),
            any(4, 0x20, ArcadePad::BTN5),
            any(4, 0x20, ArcadePad::BTN6),
            pad(4, 0x40, 0, START),
            pad(4, 0x80, 1, START),
        ],
        special: Special::Wall(12),
        hints: &[
            ("Left stick or D-pad, left and right", "walk along the wall (the knob)"),
            ("Right stick, or Y, A, X, B", "hurl bolts up, down, left, right"),
            ("L1, R1", "electrify the wall"),
        ],
        ..QBERT
    },
];

/// The game called `name`, or the one its parent set is.
#[must_use]
pub fn find(name: &str, parent: Option<&str>) -> Option<&'static Game> {
    let by = |n: &str| GAMES.iter().find(|g| g.name == n);
    by(name).or_else(|| parent.and_then(by))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_set_has_its_game_and_every_game_its_controls() {
        for set in super::super::ROM_SETS {
            let g = find(set.shortname, set.parent).expect(set.shortname);
            assert!(!g.hints.is_empty() && g.hints.iter().all(|h| !h.0.is_empty()));
            let has = |b: u16| g.inputs.iter().any(|i| i.3 == By::Pad(0, b) || i.3 == By::Any(b));
            assert!(has(COIN), "{}", g.name);
            assert!(has(START) || has(B1), "{}", g.name);
            assert!(g.inputs.iter().all(|i| matches!(i.0, 1 | 4) && i.1.is_power_of_two()));
        }
    }
}
