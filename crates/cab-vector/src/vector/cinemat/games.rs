//! What sets the Cinematronics games apart: their switches, sound boards and screens.
//!
//! From MAME 0.289's `src/mame/cinematronics/cinemat.cpp` and `cinemat_a.cpp` (`BSD-3-Clause`,
//! Aaron Giles).

use super::sheets;
use crate::vector::overlay::{CLEAR, Sheet};

/// What on a pad closes a switch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Left,
    Right,
    Up,
    Down,
    /// A face button, 1 to 4.
    Button(u8),
    /// The second button, or the right trigger, or up: thrust in the games that turn.
    Thrust,
    Start,
}

use Key::{Button, Down, Left, Right, Start, Thrust, Up};

/// A switch: its bit among the 16 inputs or (from 16 on) the 8 switches, the player and the key.
pub type Switch = (u8, usize, Key);

/// How the lines' brightness or colour is chosen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Beam {
    /// Bright or dim.
    Two,
    /// 16 levels.
    Sixteen,
    /// 64 levels.
    SixtyFour,
    /// 4096 colours.
    Colour,
}

/// What is not a plain switch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Extra {
    None,
    /// Space Wars' row of ten option buttons and the one that clears the field.
    Options,
    /// Barrier's three buttons for the skill.
    Skill,
    /// Speed Freak's wheel, gears and pedal.
    Wheel,
    /// Sundance's two pads of nine keys.
    Pads,
    /// Star Hawk's buttons for the speed of the sight.
    Speeds,
    /// Tail Gunner's stick.
    Stick,
    /// Boxing Bugs' dial.
    Dial,
}

/// A game.
#[derive(Clone, Copy, Debug)]
pub struct Game {
    pub name: &'static str,
    /// The jumper that gives `JMI` the sign.
    pub jumper: bool,
    /// The bits of the program address that are decoded.
    pub mask: u16,
    /// Address bit 12 is not: the program is in two halves by bit 13.
    pub halves: bool,
    pub beam: Beam,
    /// The sound board, what a volt of it is of full scale, and which outputs it hears.
    pub sound: (&'static str, f64, u8),
    pub switches: &'static [Switch],
    /// The option switches, with the coin's bit.
    pub options: u8,
    pub extra: Extra,
    pub sheet: Sheet,
    /// Units that the screen shows.
    pub screen: (i32, i32),
    /// Left and right change places.
    pub mirrored: bool,
    /// What the keys do, for the menu.
    pub hints: &'static [(&'static str, &'static str)],
}

const BASE: Game = Game {
    name: "",
    jumper: true,
    mask: 0x3FFF,
    halves: true,
    beam: Beam::Two,
    sound: ("", 0.0, 0x9F),
    switches: &[],
    options: 0xFF,
    extra: Extra::None,
    sheet: CLEAR,
    screen: (1024, 768),
    mirrored: false,
    hints: &[],
};

/// Star Castle's and War of the Worlds' one set of buttons, which the second player's pad works too.
const CASTLE: &[Switch] = &[
    (0, 0, Start),
    (2, 1, Start),
    (6, 0, Left),
    (6, 1, Left),
    (8, 0, Right),
    (8, 1, Right),
    (10, 0, Thrust),
    (10, 1, Thrust),
    (12, 0, Button(1)),
    (12, 1, Button(1)),
];

/// Rip Off's and Armor Attack's two.
const PAIR: &[Switch] = &[
    (0, 1, Left),
    (1, 0, Start),
    (2, 1, Right),
    (3, 1, Start),
    (4, 1, Thrust),
    (5, 1, Button(1)),
    (12, 0, Left),
    (13, 0, Button(1)),
    (14, 0, Right),
    (15, 0, Thrust),
];

const TURN: &[(&str, &str)] =
    &[("Left stick, D-pad", "turn"), ("A", "fire"), ("B, R2 or up", "thrust")];

/// Every game.
pub static GAMES: &[Game] = &[
    Game {
        name: "starcas",
        sound: (include_str!("../../netlists/starcas.net"), 0.15, 0x9F),
        switches: CASTLE,
        options: 0xBF,
        sheet: sheets::STARCAS,
        hints: TURN,
        ..BASE
    },
    Game {
        name: "ripoff",
        sound: (include_str!("../../netlists/ripoff.net"), 0.61, 0x9F),
        switches: PAIR,
        options: 0xD3,
        hints: TURN,
        ..BASE
    },
    Game {
        name: "armora",
        halves: false,
        sound: (include_str!("../../netlists/armora.net"), 0.15, 0x9F),
        switches: PAIR,
        options: 0xAF,
        sheet: sheets::ARMORA,
        hints: TURN,
        ..BASE
    },
    Game {
        name: "tailg",
        jumper: false,
        sound: (include_str!("../../netlists/tailg.net"), 2.2, 0x1F),
        switches: &[(5, 0, Button(1)), (6, 0, Button(2)), (7, 0, Start)],
        extra: Extra::Stick,
        sheet: sheets::TAILG,
        hints: &[
            ("Left stick, D-pad, mouse", "aim (where it points)"),
            ("A or R2", "fire"),
            ("B or L2", "shield"),
        ],
        ..BASE
    },
    Game {
        name: "spacewar",
        jumper: false,
        mask: 0xFFF,
        halves: false,
        sound: (include_str!("../../netlists/spacewar.net"), 4.5, 0x1F),
        switches: &[
            (8, 0, Left),
            (9, 1, Thrust),
            (12, 1, Right),
            (13, 0, Right),
            (14, 1, Left),
            (15, 0, Thrust),
            (18, 1, Button(1)),
            (19, 1, Button(3)),
            (20, 0, Button(1)),
            (21, 0, Button(3)),
        ],
        options: 0xFC,
        extra: Extra::Options,
        hints: &[
            ("Left stick, D-pad", "turn"),
            ("A", "fire"),
            ("B, R2 or up", "thrust"),
            ("X", "hyperspace"),
            ("L1, R1", "choose a game"),
            ("Y", "clear the field"),
        ],
        ..BASE
    },
    Game {
        name: "starhawk",
        mask: 0xFFF,
        halves: false,
        sound: (include_str!("../../netlists/starhawk.net"), 1.5, 0x9F),
        switches: &[
            (0, 0, Up),
            (1, 0, Left),
            (2, 0, Right),
            (3, 0, Down),
            (4, 1, Right),
            (5, 1, Down),
            (8, 1, Button(2)),
            (9, 0, Button(4)),
            (10, 1, Left),
            (11, 1, Up),
            (12, 0, Button(3)),
            (13, 1, Button(3)),
            (14, 0, Button(2)),
            (15, 1, Button(4)),
            (18, 0, Start),
            (19, 0, Button(1)),
            (20, 1, Start),
            (21, 1, Button(1)),
        ],
        extra: Extra::Speeds,
        hints: &[
            ("Left stick, D-pad", "aim, the faster the further"),
            ("A", "fire"),
            ("B, X, Y", "aim slowly, as usual, fast"),
        ],
        ..BASE
    },
    Game {
        name: "warrior",
        sound: (include_str!("../../netlists/warrior.net"), 1.5, 0x1F),
        switches: &[
            (0, 1, Right),
            (1, 1, Left),
            (2, 1, Up),
            (3, 1, Down),
            (4, 1, Button(1)),
            (8, 0, Right),
            (9, 0, Left),
            (10, 0, Up),
            (11, 0, Down),
            (12, 0, Button(1)),
        ],
        options: 0x8A,
        sheet: sheets::WARRIOR,
        hints: &[
            ("Left stick, D-pad", "walk and turn"),
            ("A, held", "move the sword with the stick"),
        ],
        ..BASE
    },
    Game {
        name: "solarq",
        halves: false,
        beam: Beam::SixtyFour,
        sound: (include_str!("../../netlists/solarq.net"), 0.15, 0x9F),
        switches: &[
            (0, 0, Button(4)),
            (1, 0, Button(1)),
            (2, 0, Thrust),
            (3, 0, Button(3)),
            // The game starts with it.
            (3, 0, Start),
            (4, 0, Right),
            (5, 0, Left),
        ],
        options: 0xB7,
        sheet: sheets::SOLARQ,
        mirrored: true,
        hints: &[
            ("Left stick, D-pad", "turn"),
            ("A", "fire"),
            ("B, R2 or up", "thrust"),
            ("X", "hyperspace"),
            ("Y", "nova"),
        ],
        ..BASE
    },
    Game {
        name: "barrier",
        mask: 0xFFF,
        halves: false,
        sound: (include_str!("../../netlists/barrier.net"), 6.1, 0x07),
        switches: &[
            (3, 0, Down),
            (4, 1, Start),
            (8, 1, Left),
            (9, 0, Right),
            (10, 1, Down),
            (11, 0, Start),
            (12, 0, Up),
            (13, 1, Up),
            (14, 0, Left),
            (15, 1, Right),
        ],
        options: 0xFE,
        extra: Extra::Skill,
        sheet: sheets::BARRIER,
        hints: &[("Left stick, D-pad", "move"), ("A, B, X", "choose the skill")],
        ..BASE
    },
    Game {
        name: "sundance",
        beam: Beam::Sixteen,
        sound: (include_str!("../../netlists/sundance.net"), 6.5, 0x9F),
        switches: &[(1, 0, Button(1)), (2, 0, Start), (3, 1, Start), (7, 1, Button(1))],
        options: 0xFA,
        extra: Extra::Pads,
        sheet: sheets::SUNDANCE,
        hints: &[
            ("Left stick, D-pad, B", "open a hatch, B the middle one"),
            ("A", "nova"),
            ("L1, R1, X", "2, 3 or 4 suns"),
            ("Y", "the grid"),
        ],
        ..BASE
    },
    Game {
        name: "speedfrk",
        jumper: false,
        sound: (include_str!("../../netlists/speedfrk.net"), 0.35, 0x9F),
        switches: &[(7, 0, Start)],
        options: 0xFE,
        extra: Extra::Wheel,
        ..BASE
    },
    Game {
        name: "boxingb",
        mask: 0x7FFF,
        halves: false,
        beam: Beam::Colour,
        sound: (include_str!("../../netlists/boxingb.net"), 0.15, 0x9F),
        switches: &[
            (0, 1, Button(1)),
            (1, 1, Button(2)),
            (2, 1, Button(3)),
            (2, 1, Start),
            (3, 0, Button(3)),
            (3, 0, Start),
            (4, 0, Button(2)),
            (5, 0, Button(1)),
        ],
        options: 0xE3,
        extra: Extra::Dial,
        screen: (1025, 789),
        hints: &[
            ("Stick, D-pad, mouse", "turn"),
            ("A", "button 1"),
            ("B", "button 2"),
            ("X", "button 3"),
        ],
        ..BASE
    },
    Game {
        name: "wotw",
        halves: false,
        sound: (include_str!("../../netlists/wotw.net"), 0.15, 0x9F),
        switches: CASTLE,
        options: 0xFD,
        sheet: sheets::WOTW,
        screen: (1121, 768),
        hints: TURN,
        ..BASE
    },
];
