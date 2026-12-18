//! Complete Capcom CPS-3 (`cps3.cpp`) ROM set catalog and per-set hardware metadata.
//!
//! ROM checksums, SIMM flash layouts, Feistel encryption keys, and hardware
//! configurations are derived from audited MAME `mame0289`
//! (`src/mame/capcom/cps3.cpp`, BSD-3-Clause).
//!
//! Includes all 61 audited sets (7 parents + 54 clones): all 18 NO-CD SIMM flash
//! sets (`redearthn`, `redearthnr1`, `sfiiin`, `sfiiina`, `sfiii2n`, `jojon`,
//! `jojonr1`, `jojonr2`, `sfiii3n`, `sfiii3na`, `sfiii3nr1`, `sfiii3nar1`,
//! `jojoba`, `jojoban`, `jojobanr1`, `jojobaner1`, `jojobanr2`, `jojobaner2`)
//! plus all 43 CD sets (marked `is_cd_set: true`), whose SIMM chips are optional: a zip
//! that holds SIMM dumps runs from them, otherwise the game is installed from the CD.
//!
//! No set lists the cart's boot flash (`*.29f400.u2`): the board's boot program is ours
//! (`cps3_bios`), and a zip that still holds that file is identified by its name and the
//! file is never read.

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

/// Driver identifier registered in `cab_drivers::registry`.
pub const DRIVER_ID: &str = "cps3";

/// Human-readable family name.
pub const FAMILY_NAME: &str = "Capcom CPS-3 (SH-2)";

/// Native CPS-3 384x224 @ 59.59 Hz screen specification (`42.954545 MHz / 6 / 455 / 264`).
pub const CPS3_SCREEN: ScreenSpec = ScreenSpec {
    width: 384,
    height: 224,
    refresh_hz: 42_954_545.0 / (6.0 * 455.0 * 264.0),
    orientation: Orientation::Horizontal,
};

/// SIMM slot flash configuration per CPS-3 game board.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SimmLayout {
    /// Number of 2 MiB flash chips in each of the 6 SIMM slots (`simm1`..=`simm6`).
    pub chips: [u8; 6],
}

/// Red Earth / SFIII NG: SIMM1(4), SIMM3(8), SIMM4(8), SIMM5(2).
pub const SIMM_REDEARTH: SimmLayout = SimmLayout { chips: [4, 0, 8, 8, 2, 0] };
/// SFIII 2nd Impact / JoJo's Bizarre Adventure: SIMM1(4), SIMM2(4), SIMM3(8), SIMM4(8), SIMM5(8).
pub const SIMM_SFIII2: SimmLayout = SimmLayout { chips: [4, 4, 8, 8, 8, 0] };
/// JoJo's Venture: SIMM1(4), SIMM2(4), SIMM3(8), SIMM4(8), SIMM5(2).
pub const SIMM_JOJO: SimmLayout = SimmLayout { chips: [4, 4, 8, 8, 2, 0] };
/// SFIII 3rd Strike / CPS-3 Multi-boot: SIMM1(4), SIMM2(4), SIMM3(8), SIMM4(8), SIMM5(8), SIMM6(8).
pub const SIMM_SFIII3: SimmLayout = SimmLayout { chips: [4, 4, 8, 8, 8, 8] };

/// Per-set CPS-3 hardware metadata (encryption keys, SIMM layout, CD flag).
#[derive(Clone, Copy, Debug)]
pub struct Cps3Meta {
    /// Primary 32-bit Feistel key (`key1`).
    pub key1: u32,
    /// Secondary 32-bit Feistel key (`key2`).
    pub key2: u32,
    /// Encryption mode: `0` = standard, `1` = dead cart (`sfiii2` / `cps3boota`), `2` = unencrypted.
    pub alt_encryption: u8,
    /// Installed flash chip counts per SIMM slot (`simm1`..=`simm6`).
    pub simms: SimmLayout,
    /// True for sets sold with a CD: the cart tells the boot program to check for the CD.
    pub is_cd_set: bool,
}

/// Returns CPS-3 hardware metadata for `shortname`.
#[must_use]
pub fn meta_for(shortname: &str) -> Cps3Meta {
    match shortname {
        "redearth" | "warzard" | "redearthr1" | "warzardr1" => Cps3Meta {
            key1: 0x9e30_0ab1,
            key2: 0xa175_b82c,
            alt_encryption: 0,
            simms: SIMM_REDEARTH,
            is_cd_set: true,
        },
        "redearthn" | "redearthnr1" => Cps3Meta {
            key1: 0x9e30_0ab1,
            key2: 0xa175_b82c,
            alt_encryption: 0,
            simms: SIMM_REDEARTH,
            is_cd_set: false,
        },
        "sfiii" | "sfiiiu" | "sfiiia" | "sfiiij" | "sfiiih" => Cps3Meta {
            key1: 0xb5fe_053e,
            key2: 0xfc03_925a,
            alt_encryption: 0,
            simms: SIMM_REDEARTH,
            is_cd_set: true,
        },
        "sfiiin" | "sfiiina" => Cps3Meta {
            key1: 0xb5fe_053e,
            key2: 0xfc03_925a,
            alt_encryption: 0,
            simms: SIMM_REDEARTH,
            is_cd_set: false,
        },
        "sfiii2" | "sfiii2j" | "sfiii2h" | "sfiii2a" => Cps3Meta {
            key1: 0x0000_0000,
            key2: 0x0000_0000,
            alt_encryption: 1,
            simms: SIMM_SFIII2,
            is_cd_set: true,
        },
        "sfiii2n" => Cps3Meta {
            key1: 0x0000_0000,
            key2: 0x0000_0000,
            alt_encryption: 1,
            simms: SIMM_SFIII2,
            is_cd_set: false,
        },
        "jojo" | "jojou" | "jojoa" | "jojoj" | "jojor1" | "jojour1" | "jojoar1" | "jojojr1"
        | "jojor2" | "jojour2" | "jojoar2" | "jojojr2" => Cps3Meta {
            key1: 0x0220_3ee3,
            key2: 0x0130_1972,
            alt_encryption: 0,
            simms: SIMM_JOJO,
            is_cd_set: true,
        },
        "jojon" | "jojonr1" | "jojonr2" => Cps3Meta {
            key1: 0x0220_3ee3,
            key2: 0x0130_1972,
            alt_encryption: 0,
            simms: SIMM_JOJO,
            is_cd_set: false,
        },
        "sfiii3" | "sfiii3u" | "sfiii3j" | "sfiii3r1" | "sfiii3ur1" | "sfiii3jr1" => Cps3Meta {
            key1: 0xa554_32b4,
            key2: 0x0c12_9981,
            alt_encryption: 0,
            simms: SIMM_SFIII3,
            is_cd_set: true,
        },
        "sfiii3n" | "sfiii3na" | "sfiii3nr1" | "sfiii3nar1" => Cps3Meta {
            key1: 0xa554_32b4,
            key2: 0x0c12_9981,
            alt_encryption: 0,
            simms: SIMM_SFIII3,
            is_cd_set: false,
        },
        "jojobar1" | "jojobajr1" | "jojobar2" | "jojobajr2" => Cps3Meta {
            key1: 0x2332_3ee3,
            key2: 0x0302_1972,
            alt_encryption: 0,
            simms: SIMM_SFIII2,
            is_cd_set: true,
        },
        "jojoba" | "jojoban" | "jojobanr1" | "jojobaner1" | "jojobanr2" | "jojobaner2" => {
            Cps3Meta {
                key1: 0x2332_3ee3,
                key2: 0x0302_1972,
                alt_encryption: 0,
                simms: SIMM_SFIII2,
                is_cd_set: false,
            }
        }
        "cps3boota" | "cps3bootao" | "cps3bootao2" => Cps3Meta {
            key1: 0x0000_0000,
            key2: 0x0000_0000,
            alt_encryption: 1,
            simms: SIMM_SFIII3,
            is_cd_set: true,
        },
        "cps3boot" | "cps3booto" | "cps3booto2" | "cps3bs32" | "cps3bs32a" => Cps3Meta {
            key1: 0xFFFF_FFFF,
            key2: 0xFFFF_FFFF,
            alt_encryption: 2,
            simms: SIMM_SFIII3,
            is_cd_set: true,
        },
        _ => Cps3Meta {
            key1: 0xFFFF_FFFF,
            key2: 0xFFFF_FFFF,
            alt_encryption: 2,
            simms: SIMM_SFIII3,
            is_cd_set: false,
        },
    }
}

/// SIMM chips a NO-CD set needs: the game is already in its SIMMs.
const PLAIN: RomFlags = RomFlags::NONE;
/// SIMM chips of a CD set: taken when the zip holds dumps of them, otherwise the SIMMs
/// start erased and the boot program installs the game from the CD.
const CD_SIMM: RomFlags = RomFlags::OPTIONAL;

/// One 2 MiB Fujitsu 29F016A chip of a SIMM, erased (`0xFF`) where no dump is loaded.
macro_rules! simm_region {
    ($region:expr, $file:expr, $crc:expr) => {
        simm_region!($region, $file, $crc, PLAIN)
    };
    ($region:expr, $file:expr, $crc:expr, $flags:expr) => {
        RomRegionDesc {
            name: $region,
            total_size: 0x20_0000,
            fill_byte: 0xFF,
            entries: &[RomEntry {
                name: $file,
                size: 0x20_0000,
                crc32: $crc,
                offset: 0x00_0000,
                flags: $flags,
            }],
        }
    };
}

/// A CD set: its game comes from the CD, or from SIMM dumps when the zip has them.
macro_rules! cd_set {
    ($id:ident, $short:expr, $parent:expr, $desc:expr, $year:expr, $mfg:expr, $regions:expr) => {
        static $id: RomSetDesc = RomSetDesc {
            shortname: $short,
            parent: $parent,
            bios: None,
            description: $desc,
            year: $year,
            manufacturer: $mfg,
            driver_id: DRIVER_ID,
            screen: CPS3_SCREEN,
            players: 2,
            buttons: 6,
            uses_pointer: false,
            uses_analog: false,
            regions: $regions,
        };
    };
}

macro_rules! redearth_regions {
    ($f:expr, $s10:expr, $s11:expr, $s12:expr, $s13:expr) => {
        &[
            simm_region!("simm1.0", "redearth-simm1.0", $s10, $f),
            simm_region!("simm1.1", "redearth-simm1.1", $s11, $f),
            simm_region!("simm1.2", "redearth-simm1.2", $s12, $f),
            simm_region!("simm1.3", "redearth-simm1.3", $s13, $f),
            simm_region!("simm3.0", "redearth-simm3.0", 0x8335_0cc5, $f),
            simm_region!("simm3.1", "redearth-simm3.1", 0x5673_4de6, $f),
            simm_region!("simm3.2", "redearth-simm3.2", 0x800e_a0f1, $f),
            simm_region!("simm3.3", "redearth-simm3.3", 0x97e9_146c, $f),
            simm_region!("simm3.4", "redearth-simm3.4", 0x0cb1_d648, $f),
            simm_region!("simm3.5", "redearth-simm3.5", 0x7a10_99f0, $f),
            simm_region!("simm3.6", "redearth-simm3.6", 0xaeff_8f54, $f),
            simm_region!("simm3.7", "redearth-simm3.7", 0xf770_acd0, $f),
            simm_region!("simm4.0", "redearth-simm4.0", 0x301e_56f2, $f),
            simm_region!("simm4.1", "redearth-simm4.1", 0x2048_e103, $f),
            simm_region!("simm4.2", "redearth-simm4.2", 0xc943_3455, $f),
            simm_region!("simm4.3", "redearth-simm4.3", 0xc021_71a8, $f),
            simm_region!("simm4.4", "redearth-simm4.4", 0x2ddb_f276, $f),
            simm_region!("simm4.5", "redearth-simm4.5", 0xfea8_20a6, $f),
            simm_region!("simm4.6", "redearth-simm4.6", 0xc752_8df1, $f),
            simm_region!("simm4.7", "redearth-simm4.7", 0x2449_cf3b, $f),
            simm_region!("simm5.0", "redearth-simm5.0", 0x4244_51b9, $f),
            simm_region!("simm5.1", "redearth-simm5.1", 0x9b8c_b56b, $f),
        ]
    };
}

macro_rules! sfiii_regions {
    ($f:expr) => {
        &[
            simm_region!("simm1.0", "sfiii-simm1.0", 0xcfc9_e45a, $f),
            simm_region!("simm1.1", "sfiii-simm1.1", 0x5792_0546, $f),
            simm_region!("simm1.2", "sfiii-simm1.2", 0x0d8f_2680, $f),
            simm_region!("simm1.3", "sfiii-simm1.3", 0xea4c_a054, $f),
            simm_region!("simm3.0", "sfiii-simm3.0", 0x080b_3bd3, $f),
            simm_region!("simm3.1", "sfiii-simm3.1", 0x5c35_6f2f, $f),
            simm_region!("simm3.2", "sfiii-simm3.2", 0xf9c9_7a45, $f),
            simm_region!("simm3.3", "sfiii-simm3.3", 0x09de_3ead, $f),
            simm_region!("simm3.4", "sfiii-simm3.4", 0x7dd7_e1f3, $f),
            simm_region!("simm3.5", "sfiii-simm3.5", 0x47a0_3a3a, $f),
            simm_region!("simm3.6", "sfiii-simm3.6", 0xe9eb_7a26, $f),
            simm_region!("simm3.7", "sfiii-simm3.7", 0x7f44_395c, $f),
            simm_region!("simm4.0", "sfiii-simm4.0", 0x9ac0_80fc, $f),
            simm_region!("simm4.1", "sfiii-simm4.1", 0x6e2c_4c94, $f),
            simm_region!("simm4.2", "sfiii-simm4.2", 0x8afc_22d4, $f),
            simm_region!("simm4.3", "sfiii-simm4.3", 0x9f38_73b8, $f),
            simm_region!("simm4.4", "sfiii-simm4.4", 0x166b_3c97, $f),
            simm_region!("simm4.5", "sfiii-simm4.5", 0xe5ea_2547, $f),
            simm_region!("simm4.6", "sfiii-simm4.6", 0xe85b_9fdd, $f),
            simm_region!("simm4.7", "sfiii-simm4.7", 0x362c_01b7, $f),
            simm_region!("simm5.0", "sfiii-simm5.0", 0x9bc1_08b2, $f),
            simm_region!("simm5.1", "sfiii-simm5.1", 0xc6f1_c066, $f),
        ]
    };
}

macro_rules! sfiii2_regions {
    ($f:expr) => {
        &[
            simm_region!("simm1.0", "sfiii2-simm1.0", 0x2d66_6f0b, $f),
            simm_region!("simm1.1", "sfiii2-simm1.1", 0x2a3a_8ef6, $f),
            simm_region!("simm1.2", "sfiii2-simm1.2", 0x161d_2206, $f),
            simm_region!("simm1.3", "sfiii2-simm1.3", 0x87de_d8a3, $f),
            simm_region!("simm2.0", "sfiii2-simm2.0", 0x94a4_ce0f, $f),
            simm_region!("simm2.1", "sfiii2-simm2.1", 0x6758_5033, $f),
            simm_region!("simm2.2", "sfiii2-simm2.2", 0xfabf_fcd5, $f),
            simm_region!("simm2.3", "sfiii2-simm2.3", 0x623c_09ca, $f),
            simm_region!("simm3.0", "sfiii2-simm3.0", 0xdab2_d766, $f),
            simm_region!("simm3.1", "sfiii2-simm3.1", 0x1f2a_a34b, $f),
            simm_region!("simm3.2", "sfiii2-simm3.2", 0x6f1a_04eb, $f),
            simm_region!("simm3.3", "sfiii2-simm3.3", 0xe05e_f205, $f),
            simm_region!("simm3.4", "sfiii2-simm3.4", 0xaffb_074f, $f),
            simm_region!("simm3.5", "sfiii2-simm3.5", 0x6962_872e, $f),
            simm_region!("simm3.6", "sfiii2-simm3.6", 0x6eed_87de, $f),
            simm_region!("simm3.7", "sfiii2-simm3.7", 0xe18f_479e, $f),
            simm_region!("simm4.0", "sfiii2-simm4.0", 0x764c_2503, $f),
            simm_region!("simm4.1", "sfiii2-simm4.1", 0x3e16_af6e, $f),
            simm_region!("simm4.2", "sfiii2-simm4.2", 0x2157_05e6, $f),
            simm_region!("simm4.3", "sfiii2-simm4.3", 0xe30c_bd9c, $f),
            simm_region!("simm4.4", "sfiii2-simm4.4", 0x4185_ded9, $f),
            simm_region!("simm4.5", "sfiii2-simm4.5", 0x4e8d_b013, $f),
            simm_region!("simm4.6", "sfiii2-simm4.6", 0x08df_48ce, $f),
            simm_region!("simm4.7", "sfiii2-simm4.7", 0xbb8f_80a5, $f),
            simm_region!("simm5.0", "sfiii2-simm5.0", 0xebdc_4787, $f),
            simm_region!("simm5.1", "sfiii2-simm5.1", 0x6b7c_550e, $f),
            simm_region!("simm5.2", "sfiii2-simm5.2", 0x56ff_8c50, $f),
            simm_region!("simm5.3", "sfiii2-simm5.3", 0x3f2a_c3e9, $f),
            simm_region!("simm5.4", "sfiii2-simm5.4", 0x48cd_a50e, $f),
            simm_region!("simm5.5", "sfiii2-simm5.5", 0x520c_0af6, $f),
            simm_region!("simm5.6", "sfiii2-simm5.6", 0x2edc_5986, $f),
            simm_region!("simm5.7", "sfiii2-simm5.7", 0x93ff_a199, $f),
        ]
    };
}

macro_rules! jojo_regions {
    ($f:expr, $s10:expr, $s11:expr, $s12:expr, $s13:expr, $s20:expr, $s21:expr, $s22:expr, $s23:expr) => {
        &[
            simm_region!("simm1.0", "jojo-simm1.0", $s10, $f),
            simm_region!("simm1.1", "jojo-simm1.1", $s11, $f),
            simm_region!("simm1.2", "jojo-simm1.2", $s12, $f),
            simm_region!("simm1.3", "jojo-simm1.3", $s13, $f),
            simm_region!("simm2.0", "jojo-simm2.0", $s20, $f),
            simm_region!("simm2.1", "jojo-simm2.1", $s21, $f),
            simm_region!("simm2.2", "jojo-simm2.2", $s22, $f),
            simm_region!("simm2.3", "jojo-simm2.3", $s23, $f),
            simm_region!("simm3.0", "jojo-simm3.0", 0xde7f_c9c1, $f),
            simm_region!("simm3.1", "jojo-simm3.1", 0x43d0_53d3, $f),
            simm_region!("simm3.2", "jojo-simm3.2", 0x2ffd_7fa5, $f),
            simm_region!("simm3.3", "jojo-simm3.3", 0x4da4_985b, $f),
            simm_region!("simm3.4", "jojo-simm3.4", 0xfde9_8d72, $f),
            simm_region!("simm3.5", "jojo-simm3.5", 0xedb2_a266, $f),
            simm_region!("simm3.6", "jojo-simm3.6", 0xbe7c_f319, $f),
            simm_region!("simm3.7", "jojo-simm3.7", 0x56fe_1a9f, $f),
            simm_region!("simm4.0", "jojo-simm4.0", 0xc4e7_bf68, $f),
            simm_region!("simm4.1", "jojo-simm4.1", 0xb62b_2719, $f),
            simm_region!("simm4.2", "jojo-simm4.2", 0x18d1_5809, $f),
            simm_region!("simm4.3", "jojo-simm4.3", 0x9af0_ad79, $f),
            simm_region!("simm4.4", "jojo-simm4.4", 0x4124_c1f0, $f),
            simm_region!("simm4.5", "jojo-simm4.5", 0x5e00_1fd1, $f),
            simm_region!("simm4.6", "jojo-simm4.6", 0x9aff_a23b, $f),
            simm_region!("simm4.7", "jojo-simm4.7", 0x2511_572a, $f),
            simm_region!("simm5.0", "jojo-simm5.0", 0x7976_15fc, $f),
            simm_region!("simm5.1", "jojo-simm5.1", 0x734f_d162, $f),
        ]
    };
}

macro_rules! sfiii3_regions {
    ($f:expr, $s10:expr, $s11:expr, $s12:expr, $s13:expr) => {
        &[
            simm_region!("simm1.0", "sfiii3-simm1.0", $s10, $f),
            simm_region!("simm1.1", "sfiii3-simm1.1", $s11, $f),
            simm_region!("simm1.2", "sfiii3-simm1.2", $s12, $f),
            simm_region!("simm1.3", "sfiii3-simm1.3", $s13, $f),
            simm_region!("simm2.0", "sfiii3-simm2.0", 0x06eb_969e, $f),
            simm_region!("simm2.1", "sfiii3-simm2.1", 0xe703_9f82, $f),
            simm_region!("simm2.2", "sfiii3-simm2.2", 0x645c_96f7, $f),
            simm_region!("simm2.3", "sfiii3-simm2.3", 0x610e_fab1, $f),
            simm_region!("simm3.0", "sfiii3-simm3.0", 0x7baa_1f79, $f),
            simm_region!("simm3.1", "sfiii3-simm3.1", 0x234b_f8fe, $f),
            simm_region!("simm3.2", "sfiii3-simm3.2", 0xd9eb_c308, $f),
            simm_region!("simm3.3", "sfiii3-simm3.3", 0x293c_ba77, $f),
            simm_region!("simm3.4", "sfiii3-simm3.4", 0x6055_e747, $f),
            simm_region!("simm3.5", "sfiii3-simm3.5", 0x499a_a6fc, $f),
            simm_region!("simm3.6", "sfiii3-simm3.6", 0x6c13_879e, $f),
            simm_region!("simm3.7", "sfiii3-simm3.7", 0xcf4f_8ede, $f),
            simm_region!("simm4.0", "sfiii3-simm4.0", 0x091f_d5ba, $f),
            simm_region!("simm4.1", "sfiii3-simm4.1", 0x0bca_8917, $f),
            simm_region!("simm4.2", "sfiii3-simm4.2", 0xa0fd_578b, $f),
            simm_region!("simm4.3", "sfiii3-simm4.3", 0x4bf8_c699, $f),
            simm_region!("simm4.4", "sfiii3-simm4.4", 0x137b_8785, $f),
            simm_region!("simm4.5", "sfiii3-simm4.5", 0x4fb7_0671, $f),
            simm_region!("simm4.6", "sfiii3-simm4.6", 0x8323_74a4, $f),
            simm_region!("simm4.7", "sfiii3-simm4.7", 0x1c88_576d, $f),
            simm_region!("simm5.0", "sfiii3-simm5.0", 0xc67d_9190, $f),
            simm_region!("simm5.1", "sfiii3-simm5.1", 0x6cb7_9868, $f),
            simm_region!("simm5.2", "sfiii3-simm5.2", 0xdf69_930e, $f),
            simm_region!("simm5.3", "sfiii3-simm5.3", 0x3337_54e0, $f),
            simm_region!("simm5.4", "sfiii3-simm5.4", 0x78f6_d417, $f),
            simm_region!("simm5.5", "sfiii3-simm5.5", 0x8cca_d9b1, $f),
            simm_region!("simm5.6", "sfiii3-simm5.6", 0x85de_59e5, $f),
            simm_region!("simm5.7", "sfiii3-simm5.7", 0xee7e_29b3, $f),
            simm_region!("simm6.0", "sfiii3-simm6.0", 0x8da6_9042, $f),
            simm_region!("simm6.1", "sfiii3-simm6.1", 0x1c8c_7ac4, $f),
            simm_region!("simm6.2", "sfiii3-simm6.2", 0xa671_341d, $f),
            simm_region!("simm6.3", "sfiii3-simm6.3", 0x1a99_0249, $f),
            simm_region!("simm6.4", "sfiii3-simm6.4", 0x20cb_39ac, $f),
            simm_region!("simm6.5", "sfiii3-simm6.5", 0x5f84_4b2f, $f),
            simm_region!("simm6.6", "sfiii3-simm6.6", 0x450e_8d28, $f),
            simm_region!("simm6.7", "sfiii3-simm6.7", 0xcc5f_4187, $f),
        ]
    };
}

macro_rules! jojoba_regions {
    ($f:expr, $s10:expr, $s11:expr, $s12:expr, $s13:expr, $s20:expr, $s21:expr, $s22:expr, $s23:expr) => {
        &[
            simm_region!("simm1.0", "jojoba-simm1.0", $s10, $f),
            simm_region!("simm1.1", "jojoba-simm1.1", $s11, $f),
            simm_region!("simm1.2", "jojoba-simm1.2", $s12, $f),
            simm_region!("simm1.3", "jojoba-simm1.3", $s13, $f),
            simm_region!("simm2.0", "jojoba-simm2.0", $s20, $f),
            simm_region!("simm2.1", "jojoba-simm2.1", $s21, $f),
            simm_region!("simm2.2", "jojoba-simm2.2", $s22, $f),
            simm_region!("simm2.3", "jojoba-simm2.3", $s23, $f),
            simm_region!("simm3.0", "jojoba-simm3.0", 0x4d16_e111, $f),
            simm_region!("simm3.1", "jojoba-simm3.1", 0x9b34_06d3, $f),
            simm_region!("simm3.2", "jojoba-simm3.2", 0xf241_4997, $f),
            simm_region!("simm3.3", "jojoba-simm3.3", 0x954b_9c7d, $f),
            simm_region!("simm3.4", "jojoba-simm3.4", 0x625a_dc1d, $f),
            simm_region!("simm3.5", "jojoba-simm3.5", 0x20a7_0bb4, $f),
            simm_region!("simm3.6", "jojoba-simm3.6", 0xa10e_c5af, $f),
            simm_region!("simm3.7", "jojoba-simm3.7", 0x0bd0_de7a, $f),
            simm_region!("simm4.0", "jojoba-simm4.0", 0x6ea1_4adc, $f),
            simm_region!("simm4.1", "jojoba-simm4.1", 0x8f4c_42fb, $f),
            simm_region!("simm4.2", "jojoba-simm4.2", 0xef05_86d1, $f),
            simm_region!("simm4.3", "jojoba-simm4.3", 0x93cc_c470, $f),
            simm_region!("simm4.4", "jojoba-simm4.4", 0x3d9e_c7d2, $f),
            simm_region!("simm4.5", "jojoba-simm4.5", 0x03e6_6850, $f),
            simm_region!("simm4.6", "jojoba-simm4.6", 0x0160_6ac3, $f),
            simm_region!("simm4.7", "jojoba-simm4.7", 0x3639_2b87, $f),
            simm_region!("simm5.0", "jojoba-simm5.0", 0x2ef8_c60c, $f),
            simm_region!("simm5.1", "jojoba-simm5.1", 0xcf7d_7ca6, $f),
            simm_region!("simm5.2", "jojoba-simm5.2", 0xb781_5bfa, $f),
            simm_region!("simm5.3", "jojoba-simm5.3", 0x9bfe_c049, $f),
            simm_region!("simm5.4", "jojoba-simm5.4", 0xd167_536b, $f),
            simm_region!("simm5.5", "jojoba-simm5.5", 0x55e7_a042, $f),
            simm_region!("simm5.6", "jojoba-simm5.6", 0x4fb3_2906, $f),
            simm_region!("simm5.7", "jojoba-simm5.7", 0x8c8b_e520, $f),
        ]
    };
}

// =========================================================================
// 1. Red Earth / Warzard (6 sets: 4 CD + 2 NO-CD)
// =========================================================================

cd_set!(
    REDEARTH_SET,
    "redearth",
    None,
    "Red Earth (Europe 961121)",
    "1996",
    "Capcom",
    redearth_regions!(CD_SIMM, 0xcad4_68f8, 0xe972_1d89, 0x2889_ec98, 0x5a6c_d148)
);
cd_set!(
    WARZARD_SET,
    "warzard",
    Some("redearth"),
    "Warzard (Japan 961121)",
    "1996",
    "Capcom",
    redearth_regions!(CD_SIMM, 0xcad4_68f8, 0xe972_1d89, 0x2889_ec98, 0x5a6c_d148)
);
cd_set!(
    REDEARTHR1_SET,
    "redearthr1",
    Some("redearth"),
    "Red Earth (Europe 961023)",
    "1996",
    "Capcom",
    redearth_regions!(CD_SIMM, 0x65ba_c346, 0xa8ec_4aae, 0x2caf_8995, 0x13eb_c21d)
);
cd_set!(
    WARZARDR1_SET,
    "warzardr1",
    Some("redearth"),
    "Warzard (Japan 961023)",
    "1996",
    "Capcom",
    redearth_regions!(CD_SIMM, 0x65ba_c346, 0xa8ec_4aae, 0x2caf_8995, 0x13eb_c21d)
);

static REDEARTHN_SET: RomSetDesc = RomSetDesc {
    shortname: "redearthn",
    parent: Some("redearth"),
    bios: None,
    description: "Red Earth (Asia 961121, NO CD)",
    year: "1996",
    manufacturer: "Capcom",
    driver_id: DRIVER_ID,
    screen: CPS3_SCREEN,
    players: 2,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: redearth_regions!(PLAIN, 0xcad4_68f8, 0xe972_1d89, 0x2889_ec98, 0x5a6c_d148),
};

static REDEARTHNR1_SET: RomSetDesc = RomSetDesc {
    shortname: "redearthnr1",
    parent: Some("redearth"),
    bios: None,
    description: "Red Earth (Asia 961023, NO CD)",
    year: "1996",
    manufacturer: "Capcom",
    driver_id: DRIVER_ID,
    screen: CPS3_SCREEN,
    players: 2,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: redearth_regions!(PLAIN, 0x65ba_c346, 0xa8ec_4aae, 0x2caf_8995, 0x13eb_c21d),
};

// =========================================================================
// 2. Street Fighter III: New Generation (7 sets: 5 CD + 2 NO-CD)
// =========================================================================

cd_set!(
    SFIII_SET,
    "sfiii",
    None,
    "Street Fighter III: New Generation (Europe 970204)",
    "1997",
    "Capcom",
    sfiii_regions!(CD_SIMM)
);
cd_set!(
    SFIIIU_SET,
    "sfiiiu",
    Some("sfiii"),
    "Street Fighter III: New Generation (USA 970204)",
    "1997",
    "Capcom",
    sfiii_regions!(CD_SIMM)
);
cd_set!(
    SFIIIA_SET,
    "sfiiia",
    Some("sfiii"),
    "Street Fighter III: New Generation (Asia 970204)",
    "1997",
    "Capcom",
    sfiii_regions!(CD_SIMM)
);
cd_set!(
    SFIIIJ_SET,
    "sfiiij",
    Some("sfiii"),
    "Street Fighter III: New Generation (Japan 970204)",
    "1997",
    "Capcom",
    sfiii_regions!(CD_SIMM)
);
cd_set!(
    SFIIIH_SET,
    "sfiiih",
    Some("sfiii"),
    "Street Fighter III: New Generation (Hispanic 970204)",
    "1997",
    "Capcom",
    sfiii_regions!(CD_SIMM)
);

static SFIIIN_SET: RomSetDesc = RomSetDesc {
    shortname: "sfiiin",
    parent: Some("sfiii"),
    bios: None,
    description: "Street Fighter III: New Generation (Asia 970204, NO CD, BIOS set 1)",
    year: "1997",
    manufacturer: "Capcom",
    driver_id: DRIVER_ID,
    screen: CPS3_SCREEN,
    players: 2,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: sfiii_regions!(PLAIN),
};

static SFIIINA_SET: RomSetDesc = RomSetDesc {
    shortname: "sfiiina",
    parent: Some("sfiii"),
    bios: None,
    description: "Street Fighter III: New Generation (Asia 970204, NO CD, BIOS set 2)",
    year: "1997",
    manufacturer: "Capcom",
    driver_id: DRIVER_ID,
    screen: CPS3_SCREEN,
    players: 2,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: sfiii_regions!(PLAIN),
};

// =========================================================================
// 3. Street Fighter III 2nd Impact: Giant Attack (5 sets: 4 CD + 1 NO-CD)
// =========================================================================

cd_set!(
    SFIII2_SET,
    "sfiii2",
    None,
    "Street Fighter III 2nd Impact: Giant Attack (USA 970930)",
    "1997",
    "Capcom",
    sfiii2_regions!(CD_SIMM)
);
cd_set!(
    SFIII2J_SET,
    "sfiii2j",
    Some("sfiii2"),
    "Street Fighter III 2nd Impact: Giant Attack (Japan 970930)",
    "1997",
    "Capcom",
    sfiii2_regions!(CD_SIMM)
);
cd_set!(
    SFIII2H_SET,
    "sfiii2h",
    Some("sfiii2"),
    "Street Fighter III 2nd Impact: Giant Attack (Hispanic 970930)",
    "1997",
    "Capcom",
    sfiii2_regions!(CD_SIMM)
);
cd_set!(
    SFIII2A_SET,
    "sfiii2a",
    Some("sfiii2"),
    "Street Fighter III 2nd Impact: Giant Attack (Asia 970930)",
    "1997",
    "Capcom",
    sfiii2_regions!(CD_SIMM)
);

static SFIII2N_SET: RomSetDesc = RomSetDesc {
    shortname: "sfiii2n",
    parent: Some("sfiii2"),
    bios: None,
    description: "Street Fighter III 2nd Impact: Giant Attack (Asia 970930, NO CD)",
    year: "1997",
    manufacturer: "Capcom",
    driver_id: DRIVER_ID,
    screen: CPS3_SCREEN,
    players: 2,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: sfiii2_regions!(PLAIN),
};

// =========================================================================
// 4. JoJo's Venture (15 sets: 12 CD + 3 NO-CD)
// =========================================================================

cd_set!(
    JOJO_SET,
    "jojo",
    None,
    "JoJo's Venture (Europe 990128)",
    "1998",
    "Capcom",
    jojo_regions!(
        CD_SIMM,
        0x9516_948b,
        0xa847_848d,
        0x853e_8846,
        0xc04f_e00e,
        0xe1a4_b3c8,
        0x189c_ef95,
        0x47db_5ec6,
        0xe3d3_a155
    )
);
cd_set!(
    JOJOU_SET,
    "jojou",
    Some("jojo"),
    "JoJo's Venture (USA 990128)",
    "1998",
    "Capcom",
    jojo_regions!(
        CD_SIMM,
        0x9516_948b,
        0xa847_848d,
        0x853e_8846,
        0xc04f_e00e,
        0xe1a4_b3c8,
        0x189c_ef95,
        0x47db_5ec6,
        0xe3d3_a155
    )
);
cd_set!(
    JOJOA_SET,
    "jojoa",
    Some("jojo"),
    "JoJo's Venture (Asia 990128)",
    "1998",
    "Capcom",
    jojo_regions!(
        CD_SIMM,
        0x9516_948b,
        0xa847_848d,
        0x853e_8846,
        0xc04f_e00e,
        0xe1a4_b3c8,
        0x189c_ef95,
        0x47db_5ec6,
        0xe3d3_a155
    )
);
cd_set!(
    JOJOJ_SET,
    "jojoj",
    Some("jojo"),
    "JoJo no Kimyou na Bouken (Japan 990128)",
    "1998",
    "Capcom",
    jojo_regions!(
        CD_SIMM,
        0x9516_948b,
        0xa847_848d,
        0x853e_8846,
        0xc04f_e00e,
        0xe1a4_b3c8,
        0x189c_ef95,
        0x47db_5ec6,
        0xe3d3_a155
    )
);
cd_set!(
    JOJOR1_SET,
    "jojor1",
    Some("jojo"),
    "JoJo's Venture (Europe 990108)",
    "1998",
    "Capcom",
    jojo_regions!(
        CD_SIMM,
        0xcfbc_38d6,
        0x4257_8d94,
        0x1b40_c566,
        0xbba7_09b4,
        0x417e_5dc1,
        0xd3b3_267d,
        0xc66d_96b1,
        0xaa34_cc85
    )
);
cd_set!(
    JOJOUR1_SET,
    "jojour1",
    Some("jojo"),
    "JoJo's Venture (USA 990108)",
    "1998",
    "Capcom",
    jojo_regions!(
        CD_SIMM,
        0xcfbc_38d6,
        0x4257_8d94,
        0x1b40_c566,
        0xbba7_09b4,
        0x417e_5dc1,
        0xd3b3_267d,
        0xc66d_96b1,
        0xaa34_cc85
    )
);
cd_set!(
    JOJOAR1_SET,
    "jojoar1",
    Some("jojo"),
    "JoJo's Venture (Asia 990108)",
    "1998",
    "Capcom",
    jojo_regions!(
        CD_SIMM,
        0xcfbc_38d6,
        0x4257_8d94,
        0x1b40_c566,
        0xbba7_09b4,
        0x417e_5dc1,
        0xd3b3_267d,
        0xc66d_96b1,
        0xaa34_cc85
    )
);
cd_set!(
    JOJOJR1_SET,
    "jojojr1",
    Some("jojo"),
    "JoJo no Kimyou na Bouken (Japan 990108)",
    "1998",
    "Capcom",
    jojo_regions!(
        CD_SIMM,
        0xcfbc_38d6,
        0x4257_8d94,
        0x1b40_c566,
        0xbba7_09b4,
        0x417e_5dc1,
        0xd3b3_267d,
        0xc66d_96b1,
        0xaa34_cc85
    )
);
cd_set!(
    JOJOR2_SET,
    "jojor2",
    Some("jojo"),
    "JoJo's Venture (Europe 981202)",
    "1998",
    "Capcom",
    jojo_regions!(
        CD_SIMM,
        0xe06b_a886,
        0x6dd1_77c8,
        0xd35a_15e0,
        0x66d8_65ac,
        0x417e_5dc1,
        0xc891_c887,
        0x1e10_1f30,
        0x1fd1_d3e4
    )
);
cd_set!(
    JOJOUR2_SET,
    "jojour2",
    Some("jojo"),
    "JoJo's Venture (USA 981202)",
    "1998",
    "Capcom",
    jojo_regions!(
        CD_SIMM,
        0xe06b_a886,
        0x6dd1_77c8,
        0xd35a_15e0,
        0x66d8_65ac,
        0x417e_5dc1,
        0xc891_c887,
        0x1e10_1f30,
        0x1fd1_d3e4
    )
);
cd_set!(
    JOJOAR2_SET,
    "jojoar2",
    Some("jojo"),
    "JoJo's Venture (Asia 981202)",
    "1998",
    "Capcom",
    jojo_regions!(
        CD_SIMM,
        0xe06b_a886,
        0x6dd1_77c8,
        0xd35a_15e0,
        0x66d8_65ac,
        0x417e_5dc1,
        0xc891_c887,
        0x1e10_1f30,
        0x1fd1_d3e4
    )
);
cd_set!(
    JOJOJR2_SET,
    "jojojr2",
    Some("jojo"),
    "JoJo no Kimyou na Bouken (Japan 981202)",
    "1998",
    "Capcom",
    jojo_regions!(
        CD_SIMM,
        0xe06b_a886,
        0x6dd1_77c8,
        0xd35a_15e0,
        0x66d8_65ac,
        0x417e_5dc1,
        0xc891_c887,
        0x1e10_1f30,
        0x1fd1_d3e4
    )
);

static JOJON_SET: RomSetDesc = RomSetDesc {
    shortname: "jojon",
    parent: Some("jojo"),
    bios: None,
    description: "JoJo's Venture (Asia 990128, NO CD)",
    year: "1998",
    manufacturer: "Capcom",
    driver_id: DRIVER_ID,
    screen: CPS3_SCREEN,
    players: 2,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: jojo_regions!(
        PLAIN,
        0x9516_948b,
        0xa847_848d,
        0x853e_8846,
        0xc04f_e00e,
        0xe1a4_b3c8,
        0x189c_ef95,
        0x47db_5ec6,
        0xe3d3_a155
    ),
};

static JOJONR1_SET: RomSetDesc = RomSetDesc {
    shortname: "jojonr1",
    parent: Some("jojo"),
    bios: None,
    description: "JoJo's Venture (Asia 990108, NO CD)",
    year: "1998",
    manufacturer: "Capcom",
    driver_id: DRIVER_ID,
    screen: CPS3_SCREEN,
    players: 2,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: jojo_regions!(
        PLAIN,
        0xcfbc_38d6,
        0x4257_8d94,
        0x1b40_c566,
        0xbba7_09b4,
        0x417e_5dc1,
        0xd3b3_267d,
        0xc66d_96b1,
        0xaa34_cc85
    ),
};

static JOJONR2_SET: RomSetDesc = RomSetDesc {
    shortname: "jojonr2",
    parent: Some("jojo"),
    bios: None,
    description: "JoJo's Venture (Asia 981202, NO CD)",
    year: "1998",
    manufacturer: "Capcom",
    driver_id: DRIVER_ID,
    screen: CPS3_SCREEN,
    players: 2,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: jojo_regions!(
        PLAIN,
        0xe06b_a886,
        0x6dd1_77c8,
        0xd35a_15e0,
        0x66d8_65ac,
        0x417e_5dc1,
        0xc891_c887,
        0x1e10_1f30,
        0x1fd1_d3e4
    ),
};

// =========================================================================
// 5. Street Fighter III 3rd Strike (10 sets: 6 CD + 4 NO-CD)
// =========================================================================

cd_set!(
    SFIII3_SET,
    "sfiii3",
    None,
    "Street Fighter III 3rd Strike: Fight for the Future (Europe 990608)",
    "1999",
    "Capcom",
    sfiii3_regions!(CD_SIMM, 0x11df_d3cd, 0xc505_85e6, 0x8e01_1d9b, 0xdca8_d92f)
);
cd_set!(
    SFIII3U_SET,
    "sfiii3u",
    Some("sfiii3"),
    "Street Fighter III 3rd Strike: Fight for the Future (USA 990608)",
    "1999",
    "Capcom",
    sfiii3_regions!(CD_SIMM, 0x11df_d3cd, 0xc505_85e6, 0x8e01_1d9b, 0xdca8_d92f)
);
cd_set!(
    SFIII3J_SET,
    "sfiii3j",
    Some("sfiii3"),
    "Street Fighter III 3rd Strike: Fight for the Future (Japan 990608)",
    "1999",
    "Capcom",
    sfiii3_regions!(CD_SIMM, 0x11df_d3cd, 0xc505_85e6, 0x8e01_1d9b, 0xdca8_d92f)
);
cd_set!(
    SFIII3R1_SET,
    "sfiii3r1",
    Some("sfiii3"),
    "Street Fighter III 3rd Strike: Fight for the Future (Europe 990512)",
    "1999",
    "Capcom",
    sfiii3_regions!(CD_SIMM, 0x66e6_6235, 0x186e_8c5f, 0xbce1_8cab, 0x129d_c2c9)
);
cd_set!(
    SFIII3UR1_SET,
    "sfiii3ur1",
    Some("sfiii3"),
    "Street Fighter III 3rd Strike: Fight for the Future (USA 990512)",
    "1999",
    "Capcom",
    sfiii3_regions!(CD_SIMM, 0x66e6_6235, 0x186e_8c5f, 0xbce1_8cab, 0x129d_c2c9)
);
cd_set!(
    SFIII3JR1_SET,
    "sfiii3jr1",
    Some("sfiii3"),
    "Street Fighter III 3rd Strike: Fight for the Future (Japan 990512)",
    "1999",
    "Capcom",
    sfiii3_regions!(CD_SIMM, 0x66e6_6235, 0x186e_8c5f, 0xbce1_8cab, 0x129d_c2c9)
);

static SFIII3N_SET: RomSetDesc = RomSetDesc {
    shortname: "sfiii3n",
    parent: Some("sfiii3"),
    bios: None,
    description: "Street Fighter III 3rd Strike: Fight for the Future (Japan 990608, NO CD)",
    year: "1999",
    manufacturer: "Capcom",
    driver_id: DRIVER_ID,
    screen: CPS3_SCREEN,
    players: 2,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: sfiii3_regions!(PLAIN, 0x11df_d3cd, 0xc505_85e6, 0x8e01_1d9b, 0xdca8_d92f),
};

static SFIII3NA_SET: RomSetDesc = RomSetDesc {
    shortname: "sfiii3na",
    parent: Some("sfiii3"),
    bios: None,
    description: "Street Fighter III 3rd Strike: Fight for the Future (Asia 990608, NO CD)",
    year: "1999",
    manufacturer: "Capcom",
    driver_id: DRIVER_ID,
    screen: CPS3_SCREEN,
    players: 2,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: sfiii3_regions!(PLAIN, 0x11df_d3cd, 0xc505_85e6, 0x8e01_1d9b, 0xdca8_d92f),
};

static SFIII3NR1_SET: RomSetDesc = RomSetDesc {
    shortname: "sfiii3nr1",
    parent: Some("sfiii3"),
    bios: None,
    description: "Street Fighter III 3rd Strike: Fight for the Future (Japan 990512, NO CD)",
    year: "1999",
    manufacturer: "Capcom",
    driver_id: DRIVER_ID,
    screen: CPS3_SCREEN,
    players: 2,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: sfiii3_regions!(PLAIN, 0x66e6_6235, 0x186e_8c5f, 0xbce1_8cab, 0x129d_c2c9),
};

static SFIII3NAR1_SET: RomSetDesc = RomSetDesc {
    shortname: "sfiii3nar1",
    parent: Some("sfiii3"),
    bios: None,
    description: "Street Fighter III 3rd Strike: Fight for the Future (Asia 990512, NO CD)",
    year: "1999",
    manufacturer: "Capcom",
    driver_id: DRIVER_ID,
    screen: CPS3_SCREEN,
    players: 2,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: sfiii3_regions!(PLAIN, 0x66e6_6235, 0x186e_8c5f, 0xbce1_8cab, 0x129d_c2c9),
};

// =========================================================================
// 6. JoJo's Bizarre Adventure (10 sets: 4 CD + 6 NO-CD)
// =========================================================================

static JOJOBA_SET: RomSetDesc = RomSetDesc {
    shortname: "jojoba",
    parent: None,
    bios: None,
    description: "JoJo's Bizarre Adventure (Europe 991015, NO CD)",
    year: "1999",
    manufacturer: "Capcom",
    driver_id: DRIVER_ID,
    screen: CPS3_SCREEN,
    players: 2,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: jojoba_regions!(
        PLAIN,
        0xb3cc_516d,
        0xdab4_bdc7,
        0xa6a4_bf48,
        0x7312_29ee,
        0x535f_2eba,
        0x01dd_3a01,
        0x6143_2672,
        0xacdc_9aca
    ),
};

static JOJOBAN_SET: RomSetDesc = RomSetDesc {
    shortname: "jojoban",
    parent: Some("jojoba"),
    bios: None,
    description: "JoJo no Kimyou na Bouken: Mirai e no Isan (Japan 991015, NO CD)",
    year: "1999",
    manufacturer: "Capcom",
    driver_id: DRIVER_ID,
    screen: CPS3_SCREEN,
    players: 2,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: jojoba_regions!(
        PLAIN,
        0xb3cc_516d,
        0xdab4_bdc7,
        0xa6a4_bf48,
        0x7312_29ee,
        0x535f_2eba,
        0x01dd_3a01,
        0x6143_2672,
        0xacdc_9aca
    ),
};

cd_set!(
    JOJOBAR1_SET,
    "jojobar1",
    Some("jojoba"),
    "JoJo's Bizarre Adventure (Europe 990927)",
    "1999",
    "Capcom",
    jojoba_regions!(
        CD_SIMM,
        0xadcd_8377,
        0xd759_0b59,
        0xe62e_240b,
        0xc954_50c3,
        0x535f_2eba,
        0x01dd_3a01,
        0x6143_2672,
        0xacdc_9aca
    )
);
cd_set!(
    JOJOBAJR1_SET,
    "jojobajr1",
    Some("jojoba"),
    "JoJo no Kimyou na Bouken: Mirai e no Isan (Japan 990927)",
    "1999",
    "Capcom",
    jojoba_regions!(
        CD_SIMM,
        0xadcd_8377,
        0xd759_0b59,
        0xe62e_240b,
        0xc954_50c3,
        0x535f_2eba,
        0x01dd_3a01,
        0x6143_2672,
        0xacdc_9aca
    )
);

static JOJOBANR1_SET: RomSetDesc = RomSetDesc {
    shortname: "jojobanr1",
    parent: Some("jojoba"),
    bios: None,
    description: "JoJo no Kimyou na Bouken: Mirai e no Isan (Japan 990927, NO CD)",
    year: "1999",
    manufacturer: "Capcom",
    driver_id: DRIVER_ID,
    screen: CPS3_SCREEN,
    players: 2,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: jojoba_regions!(
        PLAIN,
        0xadcd_8377,
        0xd759_0b59,
        0xe62e_240b,
        0xc954_50c3,
        0x535f_2eba,
        0x01dd_3a01,
        0x6143_2672,
        0xacdc_9aca
    ),
};

static JOJOBANER1_SET: RomSetDesc = RomSetDesc {
    shortname: "jojobaner1",
    parent: Some("jojoba"),
    bios: None,
    description: "JoJo's Bizarre Adventure (Europe 990927, NO CD)",
    year: "1999",
    manufacturer: "Capcom",
    driver_id: DRIVER_ID,
    screen: CPS3_SCREEN,
    players: 2,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: jojoba_regions!(
        PLAIN,
        0xadcd_8377,
        0xd759_0b59,
        0xe62e_240b,
        0xc954_50c3,
        0x535f_2eba,
        0x01dd_3a01,
        0x6143_2672,
        0xacdc_9aca
    ),
};

cd_set!(
    JOJOBAR2_SET,
    "jojobar2",
    Some("jojoba"),
    "JoJo's Bizarre Adventure (Europe 990913)",
    "1999",
    "Capcom",
    jojoba_regions!(
        CD_SIMM,
        0x7697_6231,
        0xcedd_78e7,
        0x2955_b77f,
        0x2801_39d7,
        0x305c_4914,
        0x18af_4f3b,
        0x397e_5c9e,
        0xa9d0_a7d7
    )
);
cd_set!(
    JOJOBAJR2_SET,
    "jojobajr2",
    Some("jojoba"),
    "JoJo no Kimyou na Bouken: Mirai e no Isan (Japan 990913)",
    "1999",
    "Capcom",
    jojoba_regions!(
        CD_SIMM,
        0x7697_6231,
        0xcedd_78e7,
        0x2955_b77f,
        0x2801_39d7,
        0x305c_4914,
        0x18af_4f3b,
        0x397e_5c9e,
        0xa9d0_a7d7
    )
);

static JOJOBANR2_SET: RomSetDesc = RomSetDesc {
    shortname: "jojobanr2",
    parent: Some("jojoba"),
    bios: None,
    description: "JoJo no Kimyou na Bouken: Mirai e no Isan (Japan 990913, NO CD)",
    year: "1999",
    manufacturer: "Capcom",
    driver_id: DRIVER_ID,
    screen: CPS3_SCREEN,
    players: 2,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: jojoba_regions!(
        PLAIN,
        0x7697_6231,
        0xcedd_78e7,
        0x2955_b77f,
        0x2801_39d7,
        0x305c_4914,
        0x18af_4f3b,
        0x397e_5c9e,
        0xa9d0_a7d7
    ),
};

static JOJOBANER2_SET: RomSetDesc = RomSetDesc {
    shortname: "jojobaner2",
    parent: Some("jojoba"),
    bios: None,
    description: "JoJo's Bizarre Adventure (Europe 990913, NO CD)",
    year: "1999",
    manufacturer: "Capcom",
    driver_id: DRIVER_ID,
    screen: CPS3_SCREEN,
    players: 2,
    buttons: 6,
    uses_pointer: false,
    uses_analog: false,
    regions: jojoba_regions!(
        PLAIN,
        0x7697_6231,
        0xcedd_78e7,
        0x2955_b77f,
        0x2801_39d7,
        0x305c_4914,
        0x18af_4f3b,
        0x397e_5c9e,
        0xa9d0_a7d7
    ),
};

// =========================================================================
// 7. CPS-3 Multi-game / Bootleg CD sets (8 sets)
// =========================================================================

cd_set!(
    CPS3BOOT_SET,
    "cps3boot",
    None,
    "CPS3 Multi-game bootleg for HD6417095 type SH2 (V4)",
    "1999",
    "bootleg",
    &[]
);
cd_set!(
    CPS3BOOTA_SET,
    "cps3boota",
    Some("cps3boot"),
    "CPS3 Multi-game bootleg for dead security cart (V5)",
    "1999",
    "bootleg",
    &[]
);
cd_set!(
    CPS3BOOTO_SET,
    "cps3booto",
    Some("cps3boot"),
    "CPS3 Multi-game bootleg for HD6417095 type SH2 (older)",
    "1999",
    "bootleg",
    &[]
);
cd_set!(
    CPS3BOOTAO_SET,
    "cps3bootao",
    Some("cps3boot"),
    "CPS3 Multi-game bootleg for dead security cart (older)",
    "1999",
    "bootleg",
    &[]
);
cd_set!(
    CPS3BOOTO2_SET,
    "cps3booto2",
    Some("cps3boot"),
    "CPS3 Multi-game bootleg for HD6417095 type SH2 (oldest)",
    "1999",
    "bootleg",
    &[]
);
cd_set!(
    CPS3BOOTAO2_SET,
    "cps3bootao2",
    Some("cps3boot"),
    "CPS3 Multi-game bootleg for dead security cart (oldest)",
    "1999",
    "bootleg",
    &[]
);
cd_set!(
    CPS3BS32_SET,
    "cps3bs32",
    Some("cps3boot"),
    "Street Fighter III 2nd Impact: Giant Attack (USA 970930, bootleg for HD6417095 type SH2, V3)",
    "1999",
    "bootleg",
    &[]
);
cd_set!(
    CPS3BS32A_SET,
    "cps3bs32a",
    Some("cps3boot"),
    "Street Fighter III 2nd Impact: Giant Attack (USA 970930, bootleg for HD6417095 type SH2, older)",
    "1999",
    "bootleg",
    &[]
);

/// Complete audited MAME 0.289 ROM set catalog for `cps3` (61 sets: 7 parents, 54 clones).
pub static ROM_SETS: &[&RomSetDesc] = &[
    &REDEARTH_SET,
    &WARZARD_SET,
    &REDEARTHN_SET,
    &REDEARTHR1_SET,
    &WARZARDR1_SET,
    &REDEARTHNR1_SET,
    &SFIII_SET,
    &SFIIIU_SET,
    &SFIIIA_SET,
    &SFIIIJ_SET,
    &SFIIIH_SET,
    &SFIIIN_SET,
    &SFIIINA_SET,
    &SFIII2_SET,
    &SFIII2J_SET,
    &SFIII2H_SET,
    &SFIII2A_SET,
    &SFIII2N_SET,
    &JOJO_SET,
    &JOJOU_SET,
    &JOJOA_SET,
    &JOJOJ_SET,
    &JOJON_SET,
    &JOJOR1_SET,
    &JOJOUR1_SET,
    &JOJOAR1_SET,
    &JOJOJR1_SET,
    &JOJONR1_SET,
    &JOJOR2_SET,
    &JOJOUR2_SET,
    &JOJOAR2_SET,
    &JOJOJR2_SET,
    &JOJONR2_SET,
    &SFIII3_SET,
    &SFIII3U_SET,
    &SFIII3J_SET,
    &SFIII3N_SET,
    &SFIII3NA_SET,
    &SFIII3R1_SET,
    &SFIII3UR1_SET,
    &SFIII3JR1_SET,
    &SFIII3NR1_SET,
    &SFIII3NAR1_SET,
    &JOJOBA_SET,
    &JOJOBAN_SET,
    &JOJOBAR1_SET,
    &JOJOBAJR1_SET,
    &JOJOBANR1_SET,
    &JOJOBANER1_SET,
    &JOJOBAR2_SET,
    &JOJOBAJR2_SET,
    &JOJOBANR2_SET,
    &JOJOBANER2_SET,
    &CPS3BOOT_SET,
    &CPS3BOOTA_SET,
    &CPS3BOOTO_SET,
    &CPS3BOOTAO_SET,
    &CPS3BOOTO2_SET,
    &CPS3BOOTAO2_SET,
    &CPS3BS32_SET,
    &CPS3BS32A_SET,
];

/// Region code a cart of `desc` holds at `0x0001_FEDB` (`cps3_bios::CartConfig`), from the
/// region its MAME name gives: 1 Japan, 2 Asia, 3 Europe, 4 USA, 5 Hispanic. Red Earth's
/// own screens show 1..=8 as Japan, Asia, Euro, USA, Hispanic, Brazil, Oceania, "Asia NCD".
#[must_use]
pub fn region_code(desc: &RomSetDesc) -> u8 {
    let d = desc.description;
    [("Japan", 1), ("Asia", 2), ("Europe", 3), ("USA", 4), ("Hispanic", 5)]
        .iter()
        .find(|(name, _)| d.contains(name))
        .map_or(1, |&(_, code)| code)
}

/// What the cart of `desc` holds at the addresses games read, with the region setting
/// `region` (`Auto` keeps the set's own).
///
/// A NO CD cart says so in two ways that games are seen to read: Red Earth's NO CD sets
/// hold region code 8 ("ASIA NCD" on its title, and it then never selects the CD drive);
/// the JoJo games skip the drive when bit 0 of `0x0001_FECC` is set. Street Fighter III
/// keeps that bit and never selects the drive either way.
#[must_use]
pub fn cart_for(desc: &RomSetDesc, region: cab_board::Region) -> super::cps3_bios::CartConfig {
    use cab_board::Region;
    let meta = meta_for(desc.shortname);
    let red_earth = desc.shortname.starts_with("redearth") || desc.shortname.starts_with("warzard");
    let mut code = match region {
        Region::Auto => region_code(desc),
        Region::Japan => 1,
        Region::World => 2,
        Region::Europe => 3,
        Region::Usa => 4,
    };
    let fecb = code;
    if red_earth && !meta.is_cd_set {
        code = 8;
    }
    let erased = if meta.alt_encryption == 0 {
        !super::cps3::cps3_mask(0x0600_0000, meta.key1, meta.key2, 0)
    } else {
        !0
    };
    super::cps3_bios::CartConfig { region: code, fecb, fecc: u8::from(!meta.is_cd_set), erased }
}

#[cfg(test)]
mod cart_tests {
    use super::*;
    use cab_board::Region;

    fn set(name: &str) -> &'static RomSetDesc {
        ROM_SETS.iter().find(|s| s.shortname == name).expect("set exists")
    }

    #[test]
    fn cart_bytes_follow_the_set_and_the_region_setting() {
        let c = cart_for(set("redearthn"), Region::Auto);
        assert_eq!((c.region, c.fecb, c.fecc), (8, 2, 1));
        let c = cart_for(set("sfiii3"), Region::Auto);
        assert_eq!((c.region, c.fecb, c.fecc), (3, 3, 0));
        let c = cart_for(set("jojoban"), Region::Auto);
        assert_eq!((c.region, c.fecb, c.fecc), (1, 1, 1));
        let c = cart_for(set("sfiii3n"), Region::Usa);
        assert_eq!((c.region, c.fecb, c.fecc), (4, 4, 1));
        // A NO CD Red Earth cart keeps code 8 whatever the setting.
        assert_eq!(cart_for(set("redearthn"), Region::Usa).region, 8);
    }
}
