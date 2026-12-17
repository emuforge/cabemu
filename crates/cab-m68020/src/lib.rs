//! cabemu's Wave 4 MC68020 arcade boards. `cab-drivers` lists every family's.
#![forbid(unsafe_code)]

pub use cab_board::*;
pub use cab_cps1::cps1;

pub mod m68020_arcade;

/// This family's sets and drivers with the self-test board's, for its own tests.
pub mod registry {
    pub use cab_board::registry::*;
    use cab_rom::{LoadedRomSet, RomSetDesc};

    use crate::{ArcadeDriver, DriverConfig, test_board};

    /// The self-test board's sets and this family's.
    #[must_use]
    pub fn all_rom_sets() -> Vec<&'static RomSetDesc> {
        let mut out = test_board::ROM_SETS.to_vec();
        out.extend(crate::m68020_arcade::rom_sets());
        out
    }

    /// The self-test board's driver and this family's.
    #[must_use]
    pub fn all_drivers() -> Vec<DriverFactory> {
        let mut out = BUILTIN_DRIVERS.to_vec();
        out.extend_from_slice(crate::m68020_arcade::drivers());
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
