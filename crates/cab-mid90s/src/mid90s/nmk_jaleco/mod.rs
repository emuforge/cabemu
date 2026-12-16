//! NMK16 and Jaleco arcade board drivers (Wave 3B Track 3E).
//!
//! - [`nmk`]: NMK16 (`macross`, `gunnail`, `bjtwin`, etc.), `cultures`, `ddealer`, `quizdna`,
//!   and `quizpani`
//! - [`megasys1`]: Jaleco MegaSystem 1 (`p47`, `rodland`, `avspirit`, `astyanax`, `64street`, etc.)
//! - [`tetrisp2_cischeat`]: Jaleco Tetris Plus 2 (`tetrisp2`, `nndmseal`, `rockn`, etc.) and
//!   Cisco Heat / Scud Hammer racing & sports boards (`f1gpstar`, `bigrun`, `cischeat`, etc.)
//! - [`jaleco_classic`]: Classic Jaleco Z80/68k boards (`exerion`, `citycon`, `argus`, `psychic5`,
//!   `ginganin`, `momoko`, `aeroboto`, `blueprnt`, `homerun`, `ddayjlc`, `fcombat`, `skyfox`)
#![forbid(unsafe_code)]

pub mod jaleco_classic;
pub mod megasys1;
pub mod nmk;
pub mod tetrisp2_cischeat;

use std::sync::OnceLock;

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

static ALL_DRIVERS: OnceLock<Vec<DriverFactory>> = OnceLock::new();

/// Returns all registered NMK and Jaleco driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    ALL_DRIVERS
        .get_or_init(|| {
            let mut out = Vec::new();
            out.extend_from_slice(nmk::drivers());
            out.extend_from_slice(megasys1::drivers());
            out.extend_from_slice(tetrisp2_cischeat::drivers());
            out.extend_from_slice(jaleco_classic::drivers());
            out
        })
        .as_slice()
}

/// Returns all static ROM set descriptors for NMK and Jaleco boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    let mut out = Vec::new();
    out.extend(nmk::rom_sets());
    out.extend(megasys1::rom_sets());
    out.extend(tetrisp2_cischeat::rom_sets());
    out.extend(jaleco_classic::rom_sets());
    out
}
