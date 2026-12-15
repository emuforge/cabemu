//! Capcom Wave 2A arcade board drivers:
//!
//! - [`cps2`]: Capcom CPS-2 (68000 with 64-bit Feistel opcode decryption + Z80 + QSound)
//! - [`precps_8bit`]: Pre-CPS 8-bit Capcom & Mitchell boards (Pang/Mitchell, GnG, 1942, 1943,
//!   Commando, Legendary Wings, Side Arms, Gun.Smoke, Black Tiger, Vulgus, SonSon, Higemaru,
//!   Exed Exes, Speed Rumbler, Egg Hunt, Super Duck)
//! - [`precps_16bit`]: Pre-CPS 16-bit 68000 Capcom & CPS-1 bootlegs/remaining boards (Tiger Road,
//!   F-1 Dream, Last Duel, Bionic Commando, Street Fighter 1, CPS-1 MSM5205/fcrash bootlegs,
//!   Kensei, and remaining CPS-1 sets)

pub mod cps2;
pub mod precps_16bit;
pub mod precps_8bit;

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

/// Returns all registered Capcom Wave 2A board driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    static DRIVERS: std::sync::OnceLock<Vec<DriverFactory>> = std::sync::OnceLock::new();
    DRIVERS.get_or_init(|| {
        let mut out = Vec::new();
        out.extend_from_slice(cps2::drivers());
        out.extend_from_slice(precps_8bit::drivers());
        out.extend_from_slice(precps_16bit::drivers());
        out
    })
}

/// Returns all static ROM set descriptors for Capcom Wave 2A boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    let mut out = Vec::new();
    out.extend(cps2::rom_sets());
    out.extend(precps_8bit::rom_sets());
    out.extend(precps_16bit::rom_sets());
    out
}
