//! Toaplan 1, Toaplan 2 / Raizing (GP9001), and Early Toaplan Z80/68k arcade board drivers.

pub mod early;
pub mod raizing;
pub mod toaplan1;

use std::sync::OnceLock;

use cab_rom::RomSetDesc;
use forge_state::{StateIo, Stateful};

use crate::registry::DriverFactory;

static ALL_DRIVERS: OnceLock<Vec<DriverFactory>> = OnceLock::new();

/// Returns all registered Toaplan / Raizing driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    ALL_DRIVERS
        .get_or_init(|| {
            let mut out = Vec::new();
            out.extend_from_slice(toaplan1::drivers());
            out.extend_from_slice(raizing::drivers());
            out.extend_from_slice(early::drivers());
            out
        })
        .as_slice()
}

/// Returns all static ROM set descriptors for Toaplan / Raizing boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    let mut out = Vec::new();
    out.extend(toaplan1::rom_sets());
    out.extend(raizing::rom_sets());
    out.extend(early::rom_sets());
    out
}

/// Expands a 5-bit RGB channel (`0..=31`) into an 8-bit channel (`0..=255`).
#[inline]
#[must_use]
pub const fn pal5bit(v: u8) -> u8 {
    let v = v & 0x1F;
    (v << 3) | (v >> 2)
}

/// Expands a 4-bit RGB channel (`0..=15`) into an 8-bit channel (`0..=255`).
#[inline]
#[must_use]
pub const fn pal4bit(v: u8) -> u8 {
    let v = v & 0x0F;
    (v << 4) | v
}

/// Serializes or restores a `u16` slice through `forge-state`.
pub fn state_u16_slice(io: &mut StateIo, data: &mut [u16]) {
    for word in data.iter_mut() {
        word.state(io);
    }
}

/// Serializes or restores a fixed-size `Vec<u8>` buffer through `forge-state`.
pub fn state_vec_u8(io: &mut StateIo, data: &mut [u8]) {
    io.bytes(data);
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn toaplan_manifests_have_unique_shortnames_and_valid_drivers() {
        let drvs = drivers();
        let drv_ids: HashSet<&str> = drvs.iter().map(|d| d.driver_id).collect();
        assert_eq!(drv_ids.len(), drvs.len(), "duplicate driver_id in toaplan");

        let sets = rom_sets();
        let mut seen = HashSet::new();
        for s in &sets {
            assert!(seen.insert(s.shortname), "duplicate toaplan shortname '{}'", s.shortname);
            assert!(
                drv_ids.contains(s.driver_id),
                "ROM set '{}' references unknown toaplan driver '{}'",
                s.shortname,
                s.driver_id
            );
        }
        for s in &sets {
            if let Some(parent) = s.parent {
                assert!(
                    seen.contains(parent),
                    "clone '{}' references unknown parent '{}'",
                    s.shortname,
                    parent
                );
            }
        }
    }
}
