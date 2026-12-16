//! The types of the driver registry; `cab-drivers` has the registry of every family.

use cab_rom::LoadedRomSet;

use crate::{ArcadeDriver, DriverConfig, test_board};

/// Constructor function signature for an arcade board driver family.
pub type DriverConstructor =
    fn(&LoadedRomSet, &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String>;

/// Factory entry binding a `driver_id` to its hardware family constructor.
#[derive(Clone, Copy)]
pub struct DriverFactory {
    /// Unique lowercase board family identifier (matches [`cab_rom::RomSetDesc::driver_id`]).
    pub driver_id: &'static str,
    /// Human-readable hardware family name.
    pub family_name: &'static str,
    /// Constructs a board driver instance from a loaded ROM set and configuration.
    pub create: DriverConstructor,
}

/// Built-in self-test driver factory.
pub static BUILTIN_DRIVERS: &[DriverFactory] = &[DriverFactory {
    driver_id: test_board::DRIVER_ID,
    family_name: "Built-in Synthetic Self-Test Board",
    create: test_board::create_driver,
}];
