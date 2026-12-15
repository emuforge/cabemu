//! Wave 1 board family completers: remaining Galaxian / Scramble / Super Cobra /
//! Fast Freddie, Pac-Man / Pengo / Jr. Pac-Man, Namco Galaga-family (Dig Dug,
//! Xevious, Bosconian), Midway 8080 B&W, Atari Centipede-family (Millipede,
//! Warlords), and Williams 1st-Gen (Sinistar, Splat, Blaster, etc.).

pub mod galaxian_ext;
pub mod namco_bw_atari;
pub mod pacman_ext;
pub mod williams_ext;

use std::sync::OnceLock;

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

/// Returns all board driver factories provided by the Wave 1 completers module.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    static DRIVERS: OnceLock<Vec<DriverFactory>> = OnceLock::new();
    DRIVERS
        .get_or_init(|| {
            let mut out = Vec::new();
            out.extend_from_slice(galaxian_ext::drivers());
            out.extend_from_slice(pacman_ext::drivers());
            out.extend_from_slice(namco_bw_atari::drivers());
            out.extend_from_slice(williams_ext::drivers());
            out
        })
        .as_slice()
}

/// Returns all static ROM set descriptors provided by the Wave 1 completers module.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    let mut out = Vec::new();
    out.extend(galaxian_ext::rom_sets());
    out.extend(pacman_ext::rom_sets());
    out.extend(namco_bw_atari::rom_sets());
    out.extend(williams_ext::rom_sets());
    out
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn wave1_has_no_duplicate_shortnames_or_driver_id_collisions() {
        let wave1_drvs = drivers();
        let mut wave1_drv_ids = HashSet::new();
        for d in wave1_drvs {
            assert!(
                wave1_drv_ids.insert(d.driver_id),
                "duplicate wave1 driver_id '{}'",
                d.driver_id
            );
        }

        let existing_drv_ids: HashSet<&str> = crate::golden::drivers()
            .iter()
            .chain(crate::classic::drivers().iter())
            .map(|d| d.driver_id)
            .collect();
        for id in &wave1_drv_ids {
            assert!(
                !existing_drv_ids.contains(id),
                "wave1 driver_id '{id}' collides with golden/classic"
            );
        }

        let existing_sets: HashSet<&str> = crate::golden::rom_sets()
            .into_iter()
            .chain(crate::classic::rom_sets())
            .map(|s| s.shortname)
            .collect();

        let mut seen = HashSet::new();
        for s in rom_sets() {
            assert!(seen.insert(s.shortname), "duplicate wave1 shortname '{}'", s.shortname);
            assert!(
                !existing_sets.contains(s.shortname),
                "wave1 shortname '{}' duplicates golden/classic",
                s.shortname
            );
            assert!(
                wave1_drv_ids.contains(s.driver_id),
                "wave1 set '{}' references unregistered driver_id '{}'",
                s.shortname,
                s.driver_id
            );
            assert!(!s.regions.is_empty(), "empty regions on '{}'", s.shortname);
        }
    }
}
