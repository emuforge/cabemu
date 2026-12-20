//! The CV1000 games' ROM sets.
//!
//! Checksums, layouts, titles and orientations from MAME 0.289 `src/mame/cave/cv1k.cpp` (David
//! Haywood, Luca Elia and MetalliC, BSD-3-Clause).

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

/// Driver identifier registered in `cab_drivers::registry`.
pub const DRIVER_ID: &str = "cv1k";

const fn screen(orientation: Orientation) -> ScreenSpec {
    ScreenSpec { width: 320, height: 240, refresh_hz: 60.024, orientation }
}

/// A flash chip that the CPU reads by words, low byte first in the dump.
const fn words(name: &'static str, size: usize, crc32: u32, offset: usize) -> RomEntry {
    RomEntry { name, size, crc32, offset, flags: RomFlags::SWAP_16 }
}

const fn region(
    name: &'static str,
    total_size: usize,
    entries: &'static [RomEntry],
) -> RomRegionDesc {
    RomRegionDesc { name, total_size, fill_byte: 0xFF, entries }
}

const fn nand(name: &'static str, crc32: u32) -> RomEntry {
    RomEntry { name, size: 0x840_0000, crc32, offset: 0, flags: RomFlags::NONE }
}

const fn set(
    shortname: &'static str,
    description: &'static str,
    year: &'static str,
    manufacturer: &'static str,
    orientation: Orientation,
    buttons: u8,
    regions: &'static [RomRegionDesc],
) -> RomSetDesc {
    RomSetDesc {
        shortname,
        parent: None,
        bios: None,
        description,
        year,
        manufacturer,
        driver_id: DRIVER_ID,
        screen: screen(orientation),
        players: 2,
        buttons,
        uses_pointer: false,
        uses_analog: false,
        regions,
    }
}

/// Whether `shortname` runs on a CV1000-D, which has twice the main RAM and program flash.
#[must_use]
pub fn is_type_d(shortname: &str) -> bool {
    matches!(shortname, "dsmbl" | "ddpdfk" | "ddpdfk10" | "dfkbl" | "akatana" | "ddpsdoj")
}

/// Whether switch S2:1 is the game's test switch.
#[must_use]
pub fn has_test_switch(shortname: &str) -> bool {
    matches!(
        shortname,
        "ibara"
            | "ibarao"
            | "ibarablk"
            | "ibarablka"
            | "pinkswts"
            | "pinkswtsa"
            | "pinkswtsb"
            | "pinkswtsx"
            | "pinkswtssc"
            | "mmpork"
    )
}

static MUSHISAM: RomSetDesc = set(
    "mushisam",
    "Mushihime-Sama (Japan, 2004/10/12.MASTER VER.)",
    "2004",
    "Cave (AMI license)",
    Orientation::Rotate270,
    4,
    &[
        region(
            "maincpu",
            0x0040_0000,
            &[
                words("mushisam_u4", 0x0020_0000, 0x1532_1B30, 0x0000_0000),
                words("mushisam_u4", 0x0020_0000, 0x1532_1B30, 0x0020_0000),
            ],
        ),
        region("nand", 0x0840_0000, &[nand("mushisam_u2", 0x4F0A_842A)]),
        region(
            "ymz770",
            0x0080_0000,
            &[
                words("u23", 0x0040_0000, 0x138E_2050, 0x0000_0000),
                words("u24", 0x0040_0000, 0xE3D0_5C9F, 0x0040_0000),
            ],
        ),
    ],
);

static ESPGAL2: RomSetDesc = set(
    "espgal2",
    "Espgaluda II (Japan, 2005/11/14.MASTER VER.)",
    "2005",
    "Cave (AMI license)",
    Orientation::Rotate270,
    4,
    &[
        region(
            "maincpu",
            0x0040_0000,
            &[
                words("espgal2_u4", 0x0020_0000, 0x2CB3_7C03, 0x0000_0000),
                words("espgal2_u4", 0x0020_0000, 0x2CB3_7C03, 0x0020_0000),
            ],
        ),
        region("nand", 0x0840_0000, &[nand("u2", 0x222F_58C7)]),
        region(
            "ymz770",
            0x0080_0000,
            &[
                words("u23", 0x0040_0000, 0xB9A1_0C22, 0x0000_0000),
                words("u24", 0x0040_0000, 0xC76B_1EC4, 0x0040_0000),
            ],
        ),
    ],
);

static IBARA: RomSetDesc = set(
    "ibara",
    "Ibara (Japan, 2005/03/22 MASTER VER.., '06. 3. 7 ver.)",
    "2005",
    "Cave (AMI license)",
    Orientation::Rotate270,
    4,
    &[
        region(
            "maincpu",
            0x0040_0000,
            &[
                words("ibara_u4", 0x0020_0000, 0xD5FB_6657, 0x0000_0000),
                words("ibara_u4", 0x0020_0000, 0xD5FB_6657, 0x0020_0000),
            ],
        ),
        region("nand", 0x0840_0000, &[nand("u2", 0x5584_0976)]),
        region(
            "ymz770",
            0x0080_0000,
            &[
                words("u23", 0x0040_0000, 0xEE5E_585D, 0x0000_0000),
                words("u24", 0x0040_0000, 0xF0AA_3CB6, 0x0040_0000),
            ],
        ),
    ],
);

static IBARABLK: RomSetDesc = set(
    "ibarablk",
    "Ibara Kuro Black Label (Japan, 2006/02/06. MASTER VER.)",
    "2006",
    "Cave (AMI license)",
    Orientation::Rotate270,
    4,
    &[
        region(
            "maincpu",
            0x0040_0000,
            &[
                words("ibarablk_u4", 0x0020_0000, 0xEE1F_1F77, 0x0000_0000),
                words("ibarablk_u4", 0x0020_0000, 0xEE1F_1F77, 0x0020_0000),
            ],
        ),
        region("nand", 0x0840_0000, &[nand("ibarablk_u2", 0x5E46_BE44)]),
        region(
            "ymz770",
            0x0080_0000,
            &[
                words("u23", 0x0040_0000, 0xA436_BB22, 0x0000_0000),
                words("u24", 0x0040_0000, 0xD11A_B6B6, 0x0040_0000),
            ],
        ),
    ],
);

static PINKSWTS: RomSetDesc = set(
    "pinkswts",
    "Pink Sweets: Ibara Sorekara (Japan, 2006/04/06 MASTER VER....)",
    "2006",
    "Cave (AMI license)",
    Orientation::Rotate270,
    4,
    &[
        region(
            "maincpu",
            0x0040_0000,
            &[
                words("pinkswts_u4", 0x0020_0000, 0x5D81_2C9E, 0x0000_0000),
                words("pinkswts_u4", 0x0020_0000, 0x5D81_2C9E, 0x0020_0000),
            ],
        ),
        region("nand", 0x0840_0000, &[nand("pinkswts_u2", 0xA2FA_5363)]),
        region(
            "ymz770",
            0x0080_0000,
            &[
                words("u23", 0x0040_0000, 0x4B82_D250, 0x0000_0000),
                words("u24", 0x0040_0000, 0xE93F_0627, 0x0040_0000),
            ],
        ),
    ],
);

static MUSHITAM: RomSetDesc = set(
    "mushitam",
    "Puzzle! Mushihime-Tama (Japan, 2005/09/09.MASTER VER)",
    "2005",
    "Cave (AMI license)",
    Orientation::Horizontal,
    4,
    &[
        region(
            "maincpu",
            0x0040_0000,
            &[
                words("mushitam_u4", 0x0020_0000, 0xC49E_B6B1, 0x0000_0000),
                words("mushitam_u4", 0x0020_0000, 0xC49E_B6B1, 0x0020_0000),
            ],
        ),
        region("nand", 0x0840_0000, &[nand("mushitam_u2", 0x8BA4_98AB)]),
        region(
            "ymz770",
            0x0080_0000,
            &[
                words("u23", 0x0040_0000, 0x701A_912A, 0x0000_0000),
                words("u24", 0x0040_0000, 0x6FEE_B9A1, 0x0040_0000),
            ],
        ),
    ],
);

static FUTARI15: RomSetDesc = set(
    "futari15",
    "Mushihime-Sama Futari Ver 1.5 (Japan, 2006/12/8.MASTER VER. 1.54.)",
    "2006",
    "Cave (AMI license)",
    Orientation::Rotate270,
    4,
    &[
        region(
            "maincpu",
            0x0040_0000,
            &[
                words("futari15_u4", 0x0020_0000, 0xE8C5_F128, 0x0000_0000),
                words("futari15_u4", 0x0020_0000, 0xE8C5_F128, 0x0020_0000),
            ],
        ),
        region("nand", 0x0840_0000, &[nand("futari15_u2", 0xB9EA_E1FC)]),
        region(
            "ymz770",
            0x0080_0000,
            &[
                words("u23", 0x0040_0000, 0x39F1_E1F4, 0x0000_0000),
                words("u24", 0x0040_0000, 0xC631_A766, 0x0040_0000),
            ],
        ),
    ],
);

static FUTARIBL: RomSetDesc = set(
    "futaribl",
    "Mushihime-Sama Futari Black Label - Another Ver (World, 2009/11/27 INTERNATIONAL BL)",
    "2007",
    "Cave (AMI license)",
    Orientation::Rotate270,
    4,
    &[
        region(
            "maincpu",
            0x0040_0000,
            &[
                words("futaribli_u4", 0x0020_0000, 0x1971_DD16, 0x0000_0000),
                words("futaribli_u4", 0x0020_0000, 0x1971_DD16, 0x0020_0000),
            ],
        ),
        region("nand", 0x0840_0000, &[nand("futariblk_u2", 0x08C6_FD62)]),
        region(
            "ymz770",
            0x0080_0000,
            &[
                words("u23", 0x0040_0000, 0x39F1_E1F4, 0x0000_0000),
                words("u24", 0x0040_0000, 0xC631_A766, 0x0040_0000),
            ],
        ),
    ],
);

static MMPORK: RomSetDesc = set(
    "mmpork",
    "Muchi Muchi Pork! (Japan, 2007/ 4/17 MASTER VER.)",
    "2007",
    "Cave (AMI license)",
    Orientation::Rotate270,
    4,
    &[
        region(
            "maincpu",
            0x0040_0000,
            &[
                words("u4", 0x0020_0000, 0xD06C_FA42, 0x0000_0000),
                words("u4", 0x0020_0000, 0xD06C_FA42, 0x0020_0000),
            ],
        ),
        region("nand", 0x0840_0000, &[nand("u2", 0x1EE9_61B8)]),
        region(
            "ymz770",
            0x0080_0000,
            &[
                words("u23", 0x0040_0000, 0x4A4B_36DF, 0x0000_0000),
                words("u24", 0x0040_0000, 0xCE83_D07B, 0x0040_0000),
            ],
        ),
    ],
);

static DEATHSML: RomSetDesc = set(
    "deathsml",
    "Deathsmiles (Japan, 2007/10/09 MASTER VER)",
    "2007",
    "Cave (AMI license)",
    Orientation::Horizontal,
    4,
    &[
        region(
            "maincpu",
            0x0040_0000,
            &[
                words("u4", 0x0020_0000, 0x1A7B_98BF, 0x0000_0000),
                words("u4", 0x0020_0000, 0x1A7B_98BF, 0x0020_0000),
            ],
        ),
        region("nand", 0x0840_0000, &[nand("u2", 0x59EF_5D78)]),
        region(
            "ymz770",
            0x0080_0000,
            &[
                words("u23", 0x0040_0000, 0xAAB7_18C8, 0x0000_0000),
                words("u24", 0x0040_0000, 0x8388_1D84, 0x0040_0000),
            ],
        ),
    ],
);

static DSMBL: RomSetDesc = set(
    "dsmbl",
    "Deathsmiles MegaBlack Label (Japan, 2008/10/06 MEGABLACK LABEL VER)",
    "2008",
    "Cave (AMI license)",
    Orientation::Horizontal,
    4,
    &[
        region("maincpu", 0x0040_0000, &[words("u4", 0x0040_0000, 0x77FC_5AD1, 0x0000_0000)]),
        region("nand", 0x0840_0000, &[nand("u2", 0xD6B8_5B7A)]),
        region(
            "ymz770",
            0x0080_0000,
            &[
                words("u23", 0x0040_0000, 0xA953_6A6A, 0x0000_0000),
                words("u24", 0x0040_0000, 0x3B67_3326, 0x0040_0000),
            ],
        ),
    ],
);

static DDPDFK: RomSetDesc = set(
    "ddpdfk",
    "DoDonPachi Dai-Fukkatsu Ver 1.5 (Japan, 2008/06/23 MASTER VER 1.5)",
    "2008",
    "Cave (AMI license)",
    Orientation::Rotate270,
    4,
    &[
        region(
            "maincpu",
            0x0040_0000,
            &[words("ddpdfk_u4", 0x0040_0000, 0x9976_D699, 0x0000_0000)],
        ),
        region("nand", 0x0840_0000, &[nand("ddpdfk_u2", 0x84A5_1A4F)]),
        region(
            "ymz770",
            0x0080_0000,
            &[
                words("u23", 0x0040_0000, 0x2703_2CDE, 0x0000_0000),
                words("u24", 0x0040_0000, 0xA617_8C2C, 0x0040_0000),
            ],
        ),
    ],
);

static DFKBL: RomSetDesc = set(
    "dfkbl",
    "DoDonPachi Dai-Fukkatsu Black Label (Japan, 2010/1/18 BLACK LABEL)",
    "2010",
    "Cave",
    Orientation::Rotate270,
    4,
    &[
        region("maincpu", 0x0040_0000, &[words("u4", 0x0040_0000, 0x8092_CA9D, 0x0000_0000)]),
        region("nand", 0x0840_0000, &[nand("u2", 0x29F9_D73A)]),
        region(
            "ymz770",
            0x0080_0000,
            &[
                words("u23", 0x0040_0000, 0x36D4_093B, 0x0000_0000),
                words("u24", 0x0040_0000, 0x31F9_EB0A, 0x0040_0000),
            ],
        ),
    ],
);

static AKATANA: RomSetDesc = set(
    "akatana",
    "Akai Katana (Japan, 2010/ 8/13 MASTER VER.)",
    "2010",
    "Cave",
    Orientation::Horizontal,
    4,
    &[
        region("maincpu", 0x0040_0000, &[words("u4", 0x0040_0000, 0x613F_D380, 0x0000_0000)]),
        region("nand", 0x0840_0000, &[nand("u2", 0x89A2_E1A5)]),
        region(
            "ymz770",
            0x0080_0000,
            &[
                words("u23", 0x0040_0000, 0x34A6_7E24, 0x0000_0000),
                words("u24", 0x0040_0000, 0x1076_0FED, 0x0040_0000),
            ],
        ),
    ],
);

/// The dumps of this set's word-wide chips have 256 bytes more than the chips map: the regions have
/// room for them, and the board leaves them out.
static DDPSDOJ: RomSetDesc = set(
    "ddpsdoj",
    "DoDonPachi SaiDaiOuJou (Japan, 2012/ 4/20)",
    "2012",
    "Cave",
    Orientation::Rotate270,
    4,
    &[
        region("maincpu", 0x0040_0100, &[words("u4", 0x0040_0100, 0xE2A4_411C, 0x0000_0000)]),
        region("nand", 0x0840_0000, &[nand("u2", 0x668E_4CD6)]),
        region(
            "ymz770",
            0x0080_0100,
            &[
                words("u23", 0x0040_0100, 0xAC94_801C, 0x0000_0000),
                words("u24", 0x0040_0100, 0xF593_045B, 0x0040_0000),
            ],
        ),
    ],
);

/// Every set, the best known first.
pub static ROM_SETS: &[&RomSetDesc] = &[
    &MUSHISAM, &ESPGAL2, &IBARA, &IBARABLK, &PINKSWTS, &MUSHITAM, &FUTARI15, &FUTARIBL, &MMPORK,
    &DEATHSML, &DSMBL, &DDPDFK, &DFKBL, &AKATANA, &DDPSDOJ,
];
