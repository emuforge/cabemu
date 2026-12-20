//! The coloured sheets of the Cinematronics games, as in MAME 0.289's layouts
//! (`src/mame/layout/`: `armora`, `barrier`, `solarq`, `starcas`, `sundance`, `tailg`, `warrior` and
//! `wotw`, all `CC0-1.0`).

use crate::vector::overlay::{CLEAR, Form, Shape, Sheet};

const fn all(rgb: [u8; 3]) -> Shape {
    (Form::Rect(-1e9, -1e9, 1e9, 1e9), rgb)
}

/// A sheet of one colour.
const fn plain(shapes: &'static [Shape]) -> Sheet {
    Sheet { shapes, ..CLEAR }
}

/// Barrier.
pub const BARRIER: Sheet = plain(&[all([64, 102, 255])]);
/// Sundance.
pub const SUNDANCE: Sheet = plain(&[all([255, 255, 32])]);
/// Tail Gunner.
pub const TAILG: Sheet = plain(&[all([32, 255, 255])]);

/// Star Castle: blue, and the castle's rings red, orange and yellow.
pub const STARCAS: Sheet = Sheet {
    shapes: &[
        all([0, 64, 255]),
        (Form::Disk(0.5, 0.5, 0.1225, 0.1225), [255, 32, 32]),
        (Form::Disk(0.5, 0.5, 0.095, 0.095), [255, 128, 16]),
        (Form::Disk(0.5, 0.5, 0.0725, 0.0725), [255, 255, 32]),
    ],
    view: (0.0, 0.125, 1.0, 0.75),
    ..CLEAR
};

/// Solar Quest: blue, red over the scores, and the sun yellow.
pub const SOLARQ: Sheet = Sheet {
    shapes: &[
        all([32, 32, 255]),
        (Form::Rect(0.0, 0.0, 1.0, 0.2), [255, 32, 32]),
        (Form::Disk(0.5, 0.5, 0.03, 0.03), [255, 255, 32]),
    ],
    view: (0.0, 0.125, 1.0, 0.75),
    ..CLEAR
};

/// War of the Worlds: from red through yellow to the ground.
pub const WOTW: Sheet = Sheet {
    shapes: &[
        all([255, 38, 38]),
        (Form::Disk(250.0, 151.0, 250.0, 85.0), [255, 74, 38]),
        (Form::Disk(250.0, 153.0, 250.0, 85.0), [255, 110, 38]),
        (Form::Disk(250.0, 155.0, 250.0, 85.0), [255, 145, 38]),
        (Form::Disk(250.0, 157.0, 250.0, 85.0), [255, 181, 38]),
        (Form::Disk(250.0, 159.0, 250.0, 85.0), [255, 217, 38]),
        (Form::Disk(250.0, 161.0, 250.0, 85.0), [255, 255, 38]),
        (Form::Rect(0.0, 166.0, 500.0, 223.0), [255, 255, 38]),
        (Form::Rect(0.0, 223.0, 500.0, 300.0), [255, 77, 128]),
    ],
    view: (50.0, 0.0, 400.0, 300.0),
    ..CLEAR
};

const fn pit(x: f64, y: f64, step: f64, blue: u8) -> Shape {
    let d = step * 10.0;
    (Form::Rect(x + d, y + d, x + 190.0 - d, y + 190.0 - d), [0, 0, blue])
}

/// Warrior: the floor that the two fight on, with its pits and the places they start from.
pub const WARRIOR: Sheet = Sheet {
    lit: &[
        pit(270.0, 330.0, 0.0, 102),
        pit(270.0, 330.0, 1.0, 82),
        pit(270.0, 330.0, 2.0, 61),
        pit(270.0, 330.0, 3.0, 41),
        pit(270.0, 330.0, 4.0, 20),
        pit(270.0, 330.0, 5.0, 0),
        pit(580.0, 270.0, 0.0, 102),
        pit(580.0, 270.0, 1.0, 82),
        pit(580.0, 270.0, 2.0, 61),
        pit(580.0, 270.0, 3.0, 41),
        pit(580.0, 270.0, 4.0, 20),
        pit(580.0, 270.0, 5.0, 0),
        (Form::Disk(140.0, 140.0, 65.0, 65.0), [0, 102, 0]),
        (Form::Rect(825.0, 580.0, 955.0, 710.0), [102, 0, 0]),
        (Form::Rect(830.0, 585.0, 950.0, 705.0), [0, 0, 0]),
    ],
    view: (0.0, 0.0, 1024.0, 768.0),
    ..CLEAR
};

/// Armor Attack's town: the sheet has the streets and the buildings, which the game does not draw.
pub const ARMORA: Sheet = Sheet {
    shapes: &TOWN_COLOURS,
    lit: &TOWN_LIGHT,
    ink: 1.0,
    // The sheet is 1% larger than the screen and a little above its middle.
    view: (1.98, 1.881, 396.04, 297.03),
};

const TOWN_COLOURS: [Shape; 12] = town([160, 255, 192], [240, 240, 136]);
const TOWN_LIGHT: [Shape; 12] = town([23, 82, 28], [149, 148, 20]);

const fn town(street: [u8; 3], house: [u8; 3]) -> [Shape; 12] {
    [
        all(house),
        (Form::Poly(STREETS), street),
        (Form::Poly(BUILDING_1), house),
        (Form::Poly(BUILDING_2), house),
        (Form::Poly(BUILDING_3), house),
        (Form::Poly(BUILDING_4), house),
        (Form::Poly(BUILDING_5), house),
        (Form::Poly(BUILDING_6), house),
        (Form::Poly(BUILDING_7), house),
        (Form::Poly(BUILDING_8), house),
        (Form::Poly(BUILDING_9), house),
        (Form::Poly(BUILDING_10), house),
    ]
}

/// Armor Attack's streets, and its buildings: corners in a drawing of 400 by 300.
static STREETS: &[(f64, f64)] = &[
    (298.0, 15.0),
    (298.0, 52.0),
    (311.0, 52.0),
    (311.0, 64.0),
    (323.0, 64.0),
    (323.0, 76.0),
    (385.0, 76.0),
    (385.0, 137.0),
    (335.0, 137.0),
    (335.0, 163.0),
    (385.0, 163.0),
    (385.0, 224.0),
    (323.0, 224.0),
    (323.0, 236.0),
    (311.0, 236.0),
    (311.0, 248.0),
    (298.0, 248.0),
    (298.0, 285.0),
    (226.0, 285.0),
    (226.0, 236.0),
    (174.0, 236.0),
    (174.0, 285.0),
    (102.0, 285.0),
    (102.0, 248.0),
    (89.0, 248.0),
    (89.0, 236.0),
    (77.0, 236.0),
    (77.0, 224.0),
    (15.0, 224.0),
    (15.0, 163.0),
    (65.0, 163.0),
    (65.0, 137.0),
    (15.0, 137.0),
    (15.0, 76.0),
    (77.0, 76.0),
    (77.0, 64.0),
    (89.0, 64.0),
    (89.0, 52.0),
    (102.0, 52.0),
    (102.0, 15.0),
    (174.0, 15.0),
    (174.0, 64.0),
    (226.0, 64.0),
    (226.0, 15.0),
];
static BUILDING_1: &[(f64, f64)] =
    &[(236.0, 39.0), (274.0, 39.0), (274.0, 77.0), (249.0, 77.0), (249.0, 64.0), (236.0, 64.0)];
static BUILDING_2: &[(f64, f64)] = &[
    (286.0, 100.0),
    (360.0, 100.0),
    (360.0, 125.0),
    (311.0, 125.0),
    (311.0, 138.0),
    (286.0, 138.0),
];
static BUILDING_3: &[(f64, f64)] = &[
    (286.0, 162.0),
    (311.0, 162.0),
    (311.0, 175.0),
    (360.0, 175.0),
    (360.0, 200.0),
    (286.0, 200.0),
];
static BUILDING_4: &[(f64, f64)] = &[
    (274.0, 224.0),
    (274.0, 261.0),
    (236.0, 261.0),
    (236.0, 236.0),
    (249.0, 236.0),
    (249.0, 224.0),
];
static BUILDING_5: &[(f64, f64)] = &[
    (126.0, 224.0),
    (151.0, 224.0),
    (151.0, 236.0),
    (164.0, 236.0),
    (164.0, 261.0),
    (126.0, 261.0),
];
static BUILDING_6: &[(f64, f64)] =
    &[(114.0, 162.0), (114.0, 200.0), (40.0, 200.0), (40.0, 175.0), (89.0, 175.0), (89.0, 162.0)];
static BUILDING_7: &[(f64, f64)] =
    &[(114.0, 100.0), (114.0, 138.0), (89.0, 138.0), (89.0, 125.0), (40.0, 125.0), (40.0, 100.0)];
static BUILDING_8: &[(f64, f64)] =
    &[(126.0, 39.0), (164.0, 39.0), (164.0, 64.0), (151.0, 64.0), (151.0, 77.0), (126.0, 77.0)];
static BUILDING_9: &[(f64, f64)] = &[
    (175.0, 77.0),
    (225.0, 77.0),
    (225.0, 88.0),
    (237.0, 88.0),
    (237.0, 101.0),
    (249.0, 101.0),
    (249.0, 125.0),
    (151.0, 125.0),
    (151.0, 101.0),
    (163.0, 101.0),
    (163.0, 88.0),
    (175.0, 88.0),
];
static BUILDING_10: &[(f64, f64)] = &[
    (151.0, 175.0),
    (249.0, 175.0),
    (249.0, 199.0),
    (237.0, 199.0),
    (237.0, 212.0),
    (225.0, 212.0),
    (225.0, 223.0),
    (175.0, 223.0),
    (175.0, 212.0),
    (163.0, 212.0),
    (163.0, 199.0),
    (151.0, 199.0),
];
