//! Orca's ROM sets, from MAME 0.289's `src/mame/orca/espial.cpp`, `src/mame/orca/funkybee.cpp`, `src/mame/orca/marineb.cpp`, `src/mame/orca/vastar.cpp`, `src/mame/orca/zodiack.cpp`
//! (BSD-3-Clause).

use cab_rom::{Orientation, RomSetDesc, ScreenSpec};

use crate::kit::rom::{region, rom};

/// Espial (Europe).
pub static ESPIAL: RomSetDesc = RomSetDesc {
    shortname: "espial",
    parent: None,
    bios: None,
    description: "Espial (Europe)",
    year: "1983",
    manufacturer: "Orca / Thunderbolt",
    driver_id: "espial",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 59.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x10000,
            0x00,
            &[
                rom("esp3.4f", 0x0, 0x2000, 0x0973C8A4),
                rom("esp4.4h", 0x2000, 0x2000, 0x6034D7E5),
                rom("esp6.bin", 0x4000, 0x1000, 0x357025B4),
                rom("esp5.bin", 0xc000, 0x1000, 0xD03A2FC4),
            ],
        ),
        region(
            "audiocpu",
            0x10000,
            0x00,
            &[rom("esp1.4n", 0x0, 0x1000, 0xFC7729E9), rom("esp2.4r", 0x1000, 0x1000, 0xE4E256DA)],
        ),
        region(
            "tiles",
            0x3000,
            0x00,
            &[
                rom("espial8.4b", 0x0, 0x2000, 0x2F43036F),
                rom("espial7.4a", 0x2000, 0x1000, 0xEBFEF046),
            ],
        ),
        region(
            "sprites",
            0x2000,
            0x00,
            &[
                rom("espial10.4e", 0x0, 0x1000, 0xDE80FBC1),
                rom("espial9.4d", 0x1000, 0x1000, 0x48C258A0),
            ],
        ),
        region(
            "proms",
            0x200,
            0x00,
            &[
                rom("mmi6301.1f", 0x0, 0x100, 0xD12DE557),
                rom("mmi6301.1h", 0x100, 0x100, 0x4C84FE70),
            ],
        ),
    ],
};

/// Marine Boy.
pub static MARINEB: RomSetDesc = RomSetDesc {
    shortname: "marineb",
    parent: None,
    bios: None,
    description: "Marine Boy",
    year: "1982",
    manufacturer: "Orca",
    driver_id: "marineb",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Horizontal,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x10000,
            0x00,
            &[
                rom("marineb.1", 0x0, 0x1000, 0x661D6540),
                rom("marineb.2", 0x1000, 0x1000, 0x922DA17F),
                rom("marineb.3", 0x2000, 0x1000, 0x820A235B),
                rom("marineb.4", 0x3000, 0x1000, 0xA157A283),
                rom("marineb.5", 0x4000, 0x1000, 0x9FFFF9C0),
            ],
        ),
        region("tiles", 0x2000, 0x00, &[rom("marineb.6", 0x0, 0x2000, 0xEE53EC2E)]),
        region(
            "sprites",
            0x4000,
            0x00,
            &[
                rom("marineb.8", 0x0, 0x2000, 0xDC8BC46C),
                rom("marineb.7", 0x2000, 0x2000, 0x9D2E19AB),
            ],
        ),
        region(
            "proms",
            0x200,
            0x00,
            &[
                rom("marineb.1b", 0x0, 0x100, 0xF32D9472),
                rom("marineb.1c", 0x100, 0x100, 0x93C69D3E),
            ],
        ),
    ],
};

/// Springer.
pub static SPRINGER: RomSetDesc = RomSetDesc {
    shortname: "springer",
    parent: None,
    bios: None,
    description: "Springer",
    year: "1982",
    manufacturer: "Orca",
    driver_id: "marineb",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x10000,
            0x00,
            &[
                rom("springer.1", 0x0, 0x1000, 0x0794103A),
                rom("springer.2", 0x1000, 0x1000, 0xF4AECD9A),
                rom("springer.3", 0x2000, 0x1000, 0x2F452371),
                rom("springer.4", 0x3000, 0x1000, 0x859D1BF5),
                rom("springer.5", 0x4000, 0x1000, 0x72ADBBE3),
            ],
        ),
        region(
            "tiles",
            0x2000,
            0x00,
            &[
                rom("springer.6", 0x0, 0x1000, 0x6A961833),
                rom("springer.7", 0x1000, 0x1000, 0x95AB8FC0),
            ],
        ),
        region(
            "sprites",
            0x4000,
            0x00,
            &[
                rom("springer.9", 0x0, 0x1000, 0xFA302775),
                rom("springer.8", 0x2000, 0x1000, 0xA54BAFDC),
            ],
        ),
        region(
            "proms",
            0x200,
            0x00,
            &[rom("1b.vid", 0x0, 0x100, 0xA2F935AA), rom("1c.vid", 0x100, 0x100, 0xB95421F4)],
        ),
    ],
};

/// Hoccer (newer).
pub static HOCCER: RomSetDesc = RomSetDesc {
    shortname: "hoccer",
    parent: None,
    bios: None,
    description: "Hoccer (newer)",
    year: "1983",
    manufacturer: "Eastern Micro Electronics, Inc.",
    driver_id: "marineb",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x10000,
            0x00,
            &[
                rom("hr1.cpu", 0x0, 0x2000, 0x12E96635),
                rom("hr2.cpu", 0x2000, 0x2000, 0xCF1FC328),
                rom("hr3.cpu", 0x4000, 0x2000, 0x048A0659),
                rom("hr4.cpu", 0x6000, 0x2000, 0x9A788A2C),
            ],
        ),
        region("tiles", 0x2000, 0x00, &[rom("hr.d", 0x0, 0x2000, 0xD33AA980)]),
        region("sprites", 0x2000, 0x00, &[rom("hr.c", 0x0, 0x2000, 0x02808294)]),
        region(
            "proms",
            0x200,
            0x00,
            &[rom("hr.1b", 0x0, 0x100, 0x896521D7), rom("hr.1c", 0x100, 0x100, 0x2EFDD70B)],
        ),
    ],
};

/// Wanted.
pub static WANTED: RomSetDesc = RomSetDesc {
    shortname: "wanted",
    parent: None,
    bios: None,
    description: "Wanted",
    year: "1984",
    manufacturer: "Sigma Enterprises Inc.",
    driver_id: "marineb",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x10000,
            0x00,
            &[
                rom("prg-1", 0x0, 0x2000, 0x2DD90AED),
                rom("prg-2", 0x2000, 0x2000, 0x67AC0210),
                rom("prg-3", 0x4000, 0x2000, 0x373C7D82),
            ],
        ),
        region(
            "tiles",
            0x4000,
            0x00,
            &[rom("vram-1", 0x0, 0x2000, 0xC4226E54), rom("vram-2", 0x2000, 0x2000, 0x2A9B1E36)],
        ),
        region(
            "sprites",
            0x4000,
            0x00,
            &[rom("obj-a", 0x0, 0x2000, 0x90B60771), rom("obj-b", 0x2000, 0x2000, 0xE14EE689)],
        ),
        region(
            "proms",
            0x200,
            0x00,
            &[rom("wanted.k7", 0x0, 0x100, 0x2BA90A00), rom("wanted.k6", 0x100, 0x100, 0xA93D87CC)],
        ),
    ],
};

/// Zodiack.
pub static ZODIACK: RomSetDesc = RomSetDesc {
    shortname: "zodiack",
    parent: None,
    bios: None,
    description: "Zodiack",
    year: "1983",
    manufacturer: "Orca (Esco Trading Co., Inc. license)",
    driver_id: "zodiack",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x10000,
            0x00,
            &[
                rom("ovg30c.2", 0x0, 0x2000, 0xA2125E99),
                rom("ovg30c.3", 0x2000, 0x2000, 0xAEE2B77F),
                rom("ovg30c.6", 0x4000, 0x800, 0x1DEBB278),
            ],
        ),
        region("audiocpu", 0x10000, 0x00, &[rom("ovg20c.1", 0x0, 0x1000, 0x2D3C3BAF)]),
        region(
            "videopcb",
            0x2800,
            0x00,
            &[
                rom("ovg40c.7", 0x0, 0x800, 0xED9D3BE7),
                rom("orca40c.8", 0x800, 0x1000, 0x88269C94),
                rom("orca40c.9", 0x1800, 0x1000, 0xA3BD40C9),
            ],
        ),
        region(
            "videopcb:proms",
            0x40,
            0x00,
            &[rom("ovg40c.2a", 0x0, 0x20, 0x703821B8), rom("ovg40c.2b", 0x20, 0x20, 0x21F77EC7)],
        ),
    ],
};

/// Dog Fight (Thunderbolt).
pub static DOGFIGHT: RomSetDesc = RomSetDesc {
    shortname: "dogfight",
    parent: None,
    bios: None,
    description: "Dog Fight (Thunderbolt)",
    year: "1983",
    manufacturer: "Orca / Thunderbolt",
    driver_id: "zodiack",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.606061,
        orientation: Orientation::Rotate270,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x10000,
            0x00,
            &[
                rom("df-2.4f", 0x0, 0x2000, 0xAD24B28B),
                rom("df-3.4h", 0x2000, 0x2000, 0xCD172707),
                rom("df-5.4n", 0x4000, 0x1000, 0x874DC6BF),
                rom("df-4.4m", 0xc000, 0x1000, 0xD8AA3D6D),
            ],
        ),
        region("audiocpu", 0x10000, 0x00, &[rom("df-1.4n", 0x0, 0x1000, 0xDCBB1C5B)]),
        region(
            "videopcb",
            0x2800,
            0x00,
            &[
                rom("df-6.3s", 0x0, 0x800, 0x3059B515),
                rom("df-7.7n", 0x800, 0x1000, 0xFFE05FEE),
                rom("df-8.7r", 0x1800, 0x1000, 0x2CB51793),
            ],
        ),
        region(
            "videopcb:proms",
            0x40,
            0x00,
            &[rom("mmi6331.2a", 0x0, 0x20, 0x69A35AA5), rom("mmi6331.2b", 0x20, 0x20, 0x596AE457)],
        ),
    ],
};

/// Vastar (set 1).
pub static VASTAR: RomSetDesc = RomSetDesc {
    shortname: "vastar",
    parent: None,
    bios: None,
    description: "Vastar (set 1)",
    year: "1983",
    manufacturer: "Orca (Sesame Japan license)",
    driver_id: "vastar",
    screen: ScreenSpec {
        width: 256,
        height: 224,
        refresh_hz: 60.58,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 2,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x10000,
            0x00,
            &[
                rom("e_f4.rom", 0x0, 0x1000, 0x45FA5075),
                rom("e_k4.rom", 0x1000, 0x1000, 0x84531982),
                rom("e_h4.rom", 0x2000, 0x1000, 0x94A4F778),
                rom("e_l4.rom", 0x3000, 0x1000, 0x40E4D57B),
                rom("e_j4.rom", 0x4000, 0x1000, 0xBD607651),
                rom("e_n4.rom", 0x5000, 0x1000, 0x7A3779A4),
                rom("e_n7.rom", 0x6000, 0x1000, 0x31B6BE39),
                rom("e_n5.rom", 0x7000, 0x1000, 0xF63F0E78),
            ],
        ),
        region(
            "sub",
            0x10000,
            0x00,
            &[
                rom("e_f2.rom", 0x0, 0x1000, 0x713478D8),
                rom("e_j2.rom", 0x1000, 0x1000, 0xE4535442),
            ],
        ),
        region("fgtiles", 0x2000, 0x00, &[rom("c_c9.rom", 0x0, 0x2000, 0x34F067B6)]),
        region(
            "sprites",
            0x4000,
            0x00,
            &[
                rom("c_f7.rom", 0x0, 0x2000, 0xEDBF3B13),
                rom("c_f9.rom", 0x2000, 0x2000, 0x8F309E22),
            ],
        ),
        region("bgtiles0", 0x2000, 0x00, &[rom("c_n4.rom", 0x0, 0x2000, 0xB5F9C866)]),
        region("bgtiles1", 0x2000, 0x00, &[rom("c_s4.rom", 0x0, 0x2000, 0xC9FBBFC9)]),
        region(
            "vasvid:proms",
            0x300,
            0x00,
            &[
                rom("tbp24s10.6p", 0x0, 0x100, 0xA712D73A),
                rom("tbp24s10.6s", 0x100, 0x100, 0x0A7D48EC),
                rom("tbp24s10.6m", 0x200, 0x100, 0x4C3DB907),
            ],
        ),
        region("vasvid:unkprom", 0x100, 0x00, &[rom("tbp24s10.8n", 0x0, 0x100, 0xB5297A3B)]),
    ],
};

/// Funky Bee.
pub static FUNKYBEE: RomSetDesc = RomSetDesc {
    shortname: "funkybee",
    parent: None,
    bios: None,
    description: "Funky Bee",
    year: "1982",
    manufacturer: "Orca",
    driver_id: "funkybee",
    screen: ScreenSpec {
        width: 236,
        height: 224,
        refresh_hz: 60.0,
        orientation: Orientation::Rotate90,
    },
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: &[
        region(
            "maincpu",
            0x10000,
            0x00,
            &[
                rom("funkybee.1", 0x0, 0x1000, 0x3372CB33),
                rom("funkybee.3", 0x1000, 0x1000, 0x7BF7C62F),
                rom("funkybee.2", 0x2000, 0x1000, 0x8CC0FE8E),
                rom("funkybee.4", 0x3000, 0x1000, 0x1E1AAC26),
            ],
        ),
        region("gfxbank1", 0x2000, 0x00, &[rom("funkybee.5", 0x0, 0x2000, 0x86126655)]),
        region("gfxbank2", 0x2000, 0x00, &[rom("funkybee.6", 0x0, 0x2000, 0x5FFFD323)]),
        region("proms", 0x20, 0x00, &[rom("funkybee.clr", 0x0, 0x20, 0xE2CF5FE2)]),
    ],
};

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] =
    &[&ESPIAL, &MARINEB, &SPRINGER, &HOCCER, &WANTED, &ZODIACK, &DOGFIGHT, &VASTAR, &FUNKYBEE];
