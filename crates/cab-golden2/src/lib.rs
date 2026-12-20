//! cabemu's golden-age boards (Exidy, 8080, Universal, CVS, Atari 6502 and others). `cab-drivers` lists every family's.
#![forbid(unsafe_code)]

pub use cab_board::*;

pub mod golden2;
pub mod kit;

/// This family's sets and drivers with the self-test board's, for its own tests.
pub mod registry {
    pub use cab_board::registry::*;
    use cab_rom::{LoadedRomSet, RomSetDesc};

    use crate::{ArcadeDriver, DriverConfig, test_board};

    /// The self-test board's sets and this family's.
    #[must_use]
    pub fn all_rom_sets() -> Vec<&'static RomSetDesc> {
        let mut out = test_board::ROM_SETS.to_vec();
        out.extend(crate::golden2::rom_sets());
        out
    }

    /// The self-test board's driver and this family's.
    #[must_use]
    pub fn all_drivers() -> Vec<DriverFactory> {
        let mut out = BUILTIN_DRIVERS.to_vec();
        out.extend_from_slice(crate::golden2::drivers());
        out
    }

    /// The driver for `rom_set` among [`all_drivers`].
    ///
    /// # Errors
    /// Returns an error if no driver here runs the set, or it fails to start.
    pub fn create_driver(
        rom_set: &LoadedRomSet,
        config: &DriverConfig,
    ) -> Result<Box<dyn ArcadeDriver>, String> {
        let factory = all_drivers()
            .into_iter()
            .find(|d| d.driver_id == rom_set.desc.driver_id)
            .ok_or_else(|| format!("no driver here for '{}'", rom_set.desc.driver_id))?;
        (factory.create)(rom_set, config)
    }
}
