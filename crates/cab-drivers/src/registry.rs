//! Static board driver registry and ROM set catalog.
//!
//! Each Wave 1 hardware family (`golden`, `classic`, `cps1`, `neogeo`) exposes
//! `pub fn drivers() -> &'static [DriverFactory]` and
//! `pub fn rom_sets() -> Vec<&'static RomSetDesc>` in its own `mod.rs` and is
//! aggregated here automatically with zero shared-file edits.

use cab_rom::{LoadedRomSet, RomSetDesc};

use crate::{
    ArcadeDriver, DriverConfig, capcom, classic, classic_ext, cps1, dataeast, golden, igs,
    irem_seibu, konami, mid90s, namco_snk, neogeo, sega16, shmup16, taito, test_board,
};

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

/// Built-in self-test driver factory.
static BUILTIN_DRIVERS: &[DriverFactory] = &[DriverFactory {
    driver_id: test_board::DRIVER_ID,
    family_name: "Built-in Synthetic Self-Test Board",
    create: test_board::create_driver,
}];

/// Returns all registered arcade board driver families across built-in and family modules.
#[must_use]
pub fn all_drivers() -> Vec<DriverFactory> {
    let mut out = Vec::new();
    out.extend_from_slice(BUILTIN_DRIVERS);
    out.extend_from_slice(golden::drivers());
    out.extend_from_slice(classic::drivers());
    out.extend_from_slice(cps1::drivers());
    out.extend_from_slice(neogeo::drivers());
    out.extend_from_slice(capcom::drivers());
    out.extend_from_slice(sega16::drivers());
    out.extend_from_slice(taito::drivers());
    out.extend_from_slice(shmup16::drivers());
    out.extend_from_slice(namco_snk::drivers());
    out.extend_from_slice(classic_ext::drivers());
    out.extend_from_slice(igs::drivers());
    out.extend_from_slice(konami::drivers());
    out.extend_from_slice(irem_seibu::drivers());
    out.extend_from_slice(dataeast::drivers());
    out.extend_from_slice(mid90s::drivers());
    out
}

/// All static ROM set manifests across every registered driver family (parents and clones).
#[must_use]
pub fn all_rom_sets() -> Vec<&'static RomSetDesc> {
    let mut out = Vec::new();
    out.extend_from_slice(test_board::ROM_SETS);
    out.extend(golden::rom_sets());
    out.extend(classic::rom_sets());
    out.extend(cps1::rom_sets());
    out.extend(neogeo::rom_sets());
    out.extend(capcom::rom_sets());
    out.extend(sega16::rom_sets());
    out.extend(taito::rom_sets());
    out.extend(shmup16::rom_sets());
    out.extend(namco_snk::rom_sets());
    out.extend(classic_ext::rom_sets());
    out.extend(igs::rom_sets());
    out.extend(konami::rom_sets());
    out.extend(irem_seibu::rom_sets());
    out.extend(dataeast::rom_sets());
    out.extend(mid90s::rom_sets());
    out
}

/// Looks up a registered ROM set descriptor by shortname (case-insensitive).
#[must_use]
pub fn find_rom_set(shortname: &str) -> Option<&'static RomSetDesc> {
    all_rom_sets().into_iter().find(|d| d.shortname.eq_ignore_ascii_case(shortname))
}

/// Looks up a registered board family factory by `driver_id`.
#[must_use]
pub fn find_driver(driver_id: &str) -> Option<DriverFactory> {
    all_drivers().into_iter().find(|d| d.driver_id == driver_id)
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
        assert!(!all_drivers().is_empty());
        assert!(!all_rom_sets().is_empty());
    }
}
