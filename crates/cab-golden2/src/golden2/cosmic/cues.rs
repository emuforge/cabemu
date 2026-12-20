//! The effects of Space Panic's and Cosmic Alien's analog boards, whose circuits nobody has
//! published and for which MAME has recordings: they are approximations.

use crate::kit::cues::{Cue, Wave};

const SQUARE: Cue = Cue { low_pass: 5_000.0, level: 9_000.0, ..Cue::BASE };
const NOISE: Cue = Cue { tone: (0.0, 0.0), noise: 1.0, level: 12_000.0, ..Cue::BASE };

/// Space Panic's: a step, the stairs, a blow of the shovel, a monster falling, one climbing out,
/// one that dies, the player's death, the laugh, the extra life, the oxygen alarm and a coin.
pub static PANIC: [Cue; 11] = [
    Cue {
        tone: (190.0, 150.0),
        wave: Wave::Triangle,
        envelope: (0.001, 0.012, 0.015),
        length: 0.06,
        level: 12_000.0,
        ..SQUARE
    },
    Cue {
        tone: (290.0, 240.0),
        wave: Wave::Triangle,
        envelope: (0.001, 0.012, 0.015),
        length: 0.06,
        level: 12_000.0,
        ..SQUARE
    },
    Cue { tone: (620.0, 620.0), wobble: (11.0, 0.3), length: 0.35, ..SQUARE },
    Cue { tone: (1_500.0, 260.0), envelope: (0.002, 0.75, 0.05), length: 0.8, ..SQUARE },
    Cue {
        tone: (420.0, 900.0),
        wobble: (16.0, 0.2),
        envelope: (0.002, 0.4, 0.05),
        length: 0.5,
        ..SQUARE
    },
    Cue {
        tone: (900.0, 140.0),
        noise: 0.3,
        hiss: (4_000.0, 900.0),
        envelope: (0.001, 0.12, 0.08),
        length: 0.4,
        ..SQUARE
    },
    Cue {
        tone: (880.0, 110.0),
        wobble: (9.0, 0.35),
        envelope: (0.002, 1.1, 0.15),
        length: 1.5,
        ..SQUARE
    },
    Cue {
        tone: (520.0, 380.0),
        wobble: (7.0, 0.4),
        envelope: (0.004, 0.9, 0.1),
        length: 1.1,
        ..SQUARE
    },
    Cue {
        tone: (700.0, 1_400.0),
        wobble: (12.0, 0.25),
        envelope: (0.002, 0.8, 0.08),
        length: 1.0,
        ..SQUARE
    },
    Cue { tone: (980.0, 980.0), envelope: (0.002, 0.16, 0.02), length: 0.4, ..SQUARE },
    Cue {
        tone: (1_200.0, 1_800.0),
        wobble: (20.0, 0.2),
        envelope: (0.001, 0.2, 0.04),
        length: 0.3,
        ..SQUARE
    },
];

/// Cosmic Alien's, as MAME numbers its recordings: the ship, the extra life, two kinds of dives, a
/// shot, the explosions and a coin.
pub static ALIEN: [Cue; 13] = [
    Cue {
        tone: (55.0, 55.0),
        wave: Wave::Triangle,
        noise: 0.4,
        hiss: (900.0, 900.0),
        low_pass: 400.0,
        envelope: (0.0, 2.0, 1.0),
        length: 1.0,
        level: 5_000.0,
        ..Cue::BASE
    },
    Cue { tone: (800.0, 1_600.0), envelope: (0.002, 0.2, 0.03), length: 0.25, ..SQUARE },
    Cue {
        tone: (1_600.0, 300.0),
        wobble: (10.0, 0.1),
        envelope: (0.005, 1.3, 0.1),
        length: 1.5,
        ..SQUARE
    },
    dive(1_400.0),
    dive(1_250.0),
    dive(1_100.0),
    dive(950.0),
    dive(800.0),
    dive(650.0),
    Cue {
        tone: (2_200.0, 500.0),
        noise: 0.25,
        envelope: (0.001, 0.08, 0.05),
        length: 0.25,
        ..SQUARE
    },
    Cue {
        hiss: (3_500.0, 600.0),
        low_pass: 1_800.0,
        envelope: (0.002, 0.3, 0.35),
        length: 1.4,
        level: 20_000.0,
        ..NOISE
    },
    Cue {
        hiss: (6_000.0, 2_000.0),
        low_pass: 3_500.0,
        envelope: (0.001, 0.04, 0.08),
        length: 0.35,
        ..NOISE
    },
    Cue {
        tone: (1_200.0, 1_800.0),
        wobble: (20.0, 0.2),
        envelope: (0.001, 0.2, 0.04),
        length: 0.3,
        ..SQUARE
    },
];

const fn dive(hz: f32) -> Cue {
    Cue { tone: (hz, hz * 0.55), envelope: (0.002, 0.16, 0.04), length: 0.28, ..SQUARE }
}
