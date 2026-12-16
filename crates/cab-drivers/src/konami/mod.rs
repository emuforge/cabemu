//! Wave 3B Track 3B Konami classic, 6809/HD6309/052001, and 68000 arcade board drivers.
//!
//! Organized into five disjoint submodules:
//! - [`chips`]: shared Konami custom video, priority, ROZ, math, and sound-comm ASICs
//!   (`K007121`, `K007342`, `K007420`, `K007452`, `K051733`, `K052109`, `K051960`,
//!   `K053244`/`K053245`, `K053246`/`K053247`/`K055673`, `K056832`/`K054156`/`K054157`,
//!   `K053251`, `K055555`, `K054338`, `K051316`, `K053936`, `K053250`, `K053252`,
//!   `K054000`, `K054321`, `K052591`, `Konami1` opcode decryption, and reusable palette/audio helpers).
//! - [`kearly`]: early 8-bit Konami boards (1982-1986: `timeplt`, `pooyan`, `tutankhm`, `junofrst`,
//!   `rocnrope`, `gyruss`, `megazone`, `pandoras`, `tp84`, `trackfld`, `hyperspt`, `circusc`,
//!   `yiear`, `mikie`, `sbasketb`, `pingpong`, `shaolins`, `gberet`, `jailbrek`, `finalizr`,
//!   `ironhors`, `scotrsht`, `kontest`, `mogura`).
//! - [`kmid8`]: mid-80s Konami custom-ASIC 8-bit and 68000 boards (`contra`, `combatsc`, `flkatck`,
//!   `hcastle`, `fastlane`, `labyrunr`, `battlnts`, `bladestl`, `rockrage`, `jackal`, `ddribble`,
//!   `hexion`, `divebomb`, `nemesis` + Bubble System HLE, `twin16`, `wecleman`).
//! - [`k052109`]: Konami `K052109` generation boards (`tmnt`, `tmnt2`, `simpsons`, `xmen`,
//!   `vendetta`, `aliens`, `parodius`, `crimfght`, `mainevt`, `thunderx`, `ajax`, `88games`,
//!   `blockhl`, `bottom9`, `chqflag`, `rollerg`, `spy`, `surpratk`, `gradius3`, `ultraman`).
//! - [`k056832`]: Konami `K056832` / `K054156` late-16-bit boards (`moo`, `mystwarr`, `xexex`,
//!   `asterix`, `gijoe`, `lethal`, `dbz`, `bishi`).

pub mod chips;
pub mod k052109;
pub mod k056832;
pub mod kearly;
pub mod kmid8;

use std::sync::OnceLock;

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

static ALL_DRIVERS: OnceLock<Vec<DriverFactory>> = OnceLock::new();

/// Returns all registered Konami arcade board driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    ALL_DRIVERS
        .get_or_init(|| {
            let mut out = Vec::new();
            out.extend_from_slice(kearly::drivers());
            out.extend_from_slice(kmid8::drivers());
            out.extend_from_slice(k052109::drivers());
            out.extend_from_slice(k056832::drivers());
            out
        })
        .as_slice()
}

/// Returns all static ROM set descriptors for Konami arcade boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    let mut out = Vec::new();
    out.extend(kearly::rom_sets());
    out.extend(kmid8::rom_sets());
    out.extend(k052109::rom_sets());
    out.extend(k056832::rom_sets());
    out
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn konami_manifests_have_no_duplicate_shortnames_and_valid_drivers() {
        let drvs = drivers();
        let drv_ids: HashSet<&str> = drvs.iter().map(|d| d.driver_id).collect();
        assert_eq!(drv_ids.len(), drvs.len(), "duplicate driver_id in konami");

        let sets = rom_sets();
        let mut seen = HashSet::new();
        for s in &sets {
            assert!(seen.insert(s.shortname), "duplicate konami shortname '{}'", s.shortname);
            assert!(
                drv_ids.contains(s.driver_id),
                "ROM set '{}' references unknown konami driver '{}'",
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

    #[test]
    fn konami_has_no_global_shortname_or_driver_collisions() {
        let mut all_seen = HashSet::new();
        for s in crate::registry::all_rom_sets() {
            assert!(all_seen.insert(s.shortname), "global duplicate shortname '{}'", s.shortname);
        }
        let mut drv_seen = HashSet::new();
        for d in crate::registry::all_drivers() {
            assert!(drv_seen.insert(d.driver_id), "global duplicate driver_id '{}'", d.driver_id);
        }
    }
}
