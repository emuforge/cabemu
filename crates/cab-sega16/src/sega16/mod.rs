//! Sega Wave 2B arcade board drivers (System 1/2, 16A/B, 18, 24, C/C2, Hang-On, OutRun,
//! X-Board, Y-Board, and System E).

pub mod crypt315;
pub mod crypt315_tables;
pub mod fd1089;
pub mod fd1094;
pub mod manifests_s16;
pub mod manifests_s1c2;
pub mod manifests_scaler;
pub mod rom_layout;
pub mod segaic16;
pub mod superscaler;
pub mod sys1;
pub mod sys16;
pub mod sys24;
pub mod sysc2;
pub mod syse;
pub mod upd7751;
pub mod vdp315_5313;

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

static SEGA16_DRIVERS: &[DriverFactory] = &[
    DriverFactory {
        driver_id: "sega_s16a",
        family_name: "Sega System 16A",
        create: sys16::create_s16a,
    },
    DriverFactory {
        driver_id: "sega_s16b",
        family_name: "Sega System 16B / ISGSM",
        create: sys16::create_s16b,
    },
    DriverFactory {
        driver_id: "sega_s18",
        family_name: "Sega System 18",
        create: sys16::create_s18,
    },
    DriverFactory {
        driver_id: "sega_hangon",
        family_name: "Sega Hang-On / Space Harrier",
        create: superscaler::create_hangon,
    },
    DriverFactory {
        driver_id: "sega_outrun",
        family_name: "Sega OutRun / Super Hang-On",
        create: superscaler::create_outrun,
    },
    DriverFactory {
        driver_id: "sega_xboard",
        family_name: "Sega X-Board",
        create: superscaler::create_xboard,
    },
    DriverFactory {
        driver_id: "sega_yboard",
        family_name: "Sega Y-Board",
        create: superscaler::create_yboard,
    },
    DriverFactory {
        driver_id: "sega_s24",
        family_name: "Sega System 24",
        create: sys24::create_s24,
    },
    DriverFactory {
        driver_id: "sega_sys1",
        family_name: "Sega System 1 / System 2",
        create: sys1::create_sys1,
    },
    DriverFactory {
        driver_id: "sega_c2",
        family_name: "Sega System C / C2",
        create: sysc2::create_c2,
    },
    DriverFactory {
        driver_id: "sega_syse",
        family_name: "Sega System E",
        create: syse::create_syse,
    },
];

/// Returns all registered Sega Wave 2B board driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    SEGA16_DRIVERS
}

/// Returns all static ROM set descriptors for Sega Wave 2B boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    let mut out = Vec::new();
    out.extend_from_slice(manifests_s16::ROM_SETS);
    out.extend_from_slice(manifests_scaler::ROM_SETS);
    out.extend_from_slice(manifests_s1c2::ROM_SETS);
    out
}
