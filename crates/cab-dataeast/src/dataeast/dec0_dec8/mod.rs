//! Data East DEC0, DEC8, Karnov, and mid-1980s arcade board drivers.

pub mod actfancr;
pub mod brkthru;
pub mod bwing;
pub mod chanbara;
pub mod compgolf;
pub mod dec0;
mod dec0_roms;
pub mod dec8;
mod dec8_roms;
pub mod exprraid;
pub mod firetrap;
pub mod karnov;
pub mod kchamp;
pub mod kingofb;
pub mod metlclsh;
pub mod pcktgal;
pub mod shootout;
pub mod sidepckt;
pub mod stadhero;
pub mod thedeep;

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

/// Returns all registered DEC0, DEC8, and mid-1980s Data East driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    static DRIVERS: &[DriverFactory] = &[
        dec0::FACTORY,
        dec8::FACTORY,
        karnov::FACTORY,
        stadhero::FACTORY,
        actfancr::FACTORY,
        thedeep::FACTORY,
        brkthru::FACTORY,
        shootout::FACTORY,
        sidepckt::FACTORY,
        pcktgal::FACTORY,
        exprraid::FACTORY,
        kchamp::FACTORY,
        metlclsh::FACTORY,
        compgolf::FACTORY,
        firetrap::FACTORY,
        kingofb::FACTORY,
        chanbara::FACTORY,
        bwing::FACTORY,
    ];
    DRIVERS
}

/// Returns all static ROM set descriptors for DEC0, DEC8, and mid-1980s Data East boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    let mut out = Vec::new();
    out.extend_from_slice(dec0::rom_sets());
    out.extend_from_slice(dec8::rom_sets());
    out.extend_from_slice(karnov::ROM_SETS);
    out.extend_from_slice(stadhero::ROM_SETS);
    out.extend_from_slice(actfancr::ROM_SETS);
    out.extend_from_slice(thedeep::ROM_SETS);
    out.extend_from_slice(brkthru::ROM_SETS);
    out.extend_from_slice(shootout::ROM_SETS);
    out.extend_from_slice(sidepckt::ROM_SETS);
    out.extend_from_slice(pcktgal::ROM_SETS);
    out.extend_from_slice(exprraid::ROM_SETS);
    out.extend_from_slice(kchamp::ROM_SETS);
    out.extend_from_slice(metlclsh::ROM_SETS);
    out.extend_from_slice(compgolf::ROM_SETS);
    out.extend_from_slice(firetrap::ROM_SETS);
    out.extend_from_slice(kingofb::ROM_SETS);
    out.extend_from_slice(chanbara::ROM_SETS);
    out.extend_from_slice(bwing::ROM_SETS);
    out
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn dec0_dec8_catalog_counts_and_uniqueness() {
        let drvs = drivers();
        assert_eq!(drvs.len(), 18, "expected 18 DEC0/DEC8/mid-1980s drivers");
        let mut drv_ids = HashSet::new();
        for d in drvs {
            assert!(drv_ids.insert(d.driver_id), "duplicate driver_id: {}", d.driver_id);
        }

        let sets = rom_sets();
        assert_eq!(sets.len(), 132, "expected 132 ROM sets across 18 families");
        let mut names = HashSet::new();
        for s in sets {
            assert!(
                drv_ids.contains(s.driver_id),
                "set '{}' references unregistered driver '{}'",
                s.shortname,
                s.driver_id
            );
            assert!(
                names.insert(s.shortname.to_ascii_lowercase()),
                "duplicate ROM shortname: {}",
                s.shortname
            );
        }
    }
}
