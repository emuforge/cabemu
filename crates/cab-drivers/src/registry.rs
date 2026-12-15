//! Static board driver registry and ROM set catalog.
//!
//! New hardware family workers register their `RomSetDesc` slice and factory
//! entry here without modifying other drivers.

use cab_rom::{LoadedRomSet, RomSetDesc};

use crate::{ArcadeDriver, DriverConfig, test_board};

/// Constructor function signature for an arcade board driver family.
pub type DriverConstructor =
    fn(&LoadedRomSet, &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String>;

/// Factory entry binding a `driver_id` to its hardware family constructor.
#[derive(Clone, Copy)]
pub struct DriverFactory {
    /// Unique lowercase board family identifier (matches [`RomSetDesc::driver_id`]).
    pub driver_id: &'static str,
    /// Human-readable hardware family name.
    pub family_name: &'static str,
    /// Constructs a board driver instance from a loaded ROM set and configuration.
    pub create: DriverConstructor,
}

/// All registered arcade board driver families.
pub static DRIVERS: &[DriverFactory] = &[DriverFactory {
    driver_id: test_board::DRIVER_ID,
    family_name: "Built-in Synthetic Self-Test Board",
    create: test_board::create_driver,
}];

/// All static ROM set manifests across every registered driver family.
#[must_use]
pub fn all_rom_sets() -> Vec<&'static RomSetDesc> {
    let mut out = Vec::new();
    out.extend_from_slice(test_board::ROM_SETS);
    out
}

/// Looks up a registered ROM set descriptor by shortname (case-insensitive).
#[must_use]
pub fn find_rom_set(shortname: &str) -> Option<&'static RomSetDesc> {
    all_rom_sets().into_iter().find(|d| d.shortname.eq_ignore_ascii_case(shortname))
}

/// Looks up a registered board family factory by `driver_id`.
#[must_use]
pub fn find_driver(driver_id: &str) -> Option<&'static DriverFactory> {
    DRIVERS.iter().find(|d| d.driver_id == driver_id)
}

/// Instantiates the appropriate [`ArcadeDriver`] for `rom_set`.
///
/// # Errors
/// Returns an error if `rom_set.desc.driver_id` is not registered or driver
/// initialization fails.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let factory = find_driver(rom_set.desc.driver_id).ok_or_else(|| {
        format!(
            "no arcade driver registered for '{}' (set '{}')",
            rom_set.desc.driver_id, rom_set.desc.shortname
        )
    })?;
    (factory.create)(rom_set, config)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_contains_builtin_test_driver_and_sets() {
        assert!(find_driver(test_board::DRIVER_ID).is_some());
        assert!(find_rom_set("cabtest").is_some());
        assert!(find_rom_set("cabtest_v").is_some());
        assert!(!all_rom_sets().is_empty());
    }
}
