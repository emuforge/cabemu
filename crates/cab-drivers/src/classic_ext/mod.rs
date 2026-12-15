//! Wave 2E-2 extended classic arcade board drivers (remaining Galaxian,
//! Pac-Man, Donkey Kong, Williams, Galaga, 8080bw, and Centipede sets;
//! Vic Dual, Phoenix / Naughty Boy, Crazy Climber, Bally MCR 1/2/3/68k /
//! Astrocade, Mario Bros / Popeye, Zaxxon / Turbo, and Scramble /
//! Super Cobra / Fast Freddie / Space Firebird).

pub mod bally;
pub mod nintendo_ext;
pub mod nintendo_ext_roms;
pub mod phoenix_audio;
pub mod phoenix_cclimber;
pub mod phoenix_cclimber_roms;
pub mod sega_classic;
pub mod sega_classic_roms;
pub mod wave1;

use std::sync::OnceLock;

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

static SLICE_C_DRIVERS: &[DriverFactory] = &[
    DriverFactory {
        driver_id: nintendo_ext::DKONG_EXT_DRIVER_ID,
        family_name: "Nintendo Donkey Kong Jr. / DK3 / Radar Scope",
        create: nintendo_ext::create_dkong_ext,
    },
    DriverFactory {
        driver_id: nintendo_ext::MARIO_DRIVER_ID,
        family_name: "Nintendo Mario Bros. / Masao",
        create: nintendo_ext::create_mario,
    },
    DriverFactory {
        driver_id: nintendo_ext::POPEYE_DRIVER_ID,
        family_name: "Nintendo Popeye / Sky Skipper",
        create: nintendo_ext::create_popeye,
    },
    DriverFactory {
        driver_id: nintendo_ext::SPACEFB_DRIVER_ID,
        family_name: "Nintendo Space Firebird",
        create: nintendo_ext::create_spacefb,
    },
    DriverFactory {
        driver_id: phoenix_cclimber::PHOENIX_DRIVER_ID,
        family_name: "Amstar Phoenix / Tehkan Pleiads",
        create: phoenix_cclimber::create_phoenix,
    },
    DriverFactory {
        driver_id: phoenix_cclimber::NAUGHTYB_DRIVER_ID,
        family_name: "Jaleco Naughty Boy / Pop Flamer",
        create: phoenix_cclimber::create_naughtyb,
    },
    DriverFactory {
        driver_id: phoenix_cclimber::CCLIMBER_DRIVER_ID,
        family_name: "Nichibutsu Crazy Climber / Crazy Kong",
        create: phoenix_cclimber::create_cclimber,
    },
    DriverFactory {
        driver_id: sega_classic::VICDUAL_DRIVER_ID,
        family_name: "Sega Vic Dual (Carnival / Head On)",
        create: sega_classic::create_vicdual,
    },
    DriverFactory {
        driver_id: sega_classic::ZAXXON_DRIVER_ID,
        family_name: "Sega Zaxxon / Congo Bongo",
        create: sega_classic::create_zaxxon,
    },
    DriverFactory {
        driver_id: sega_classic::TURBO_DRIVER_ID,
        family_name: "Sega Turbo / SubRoc-3D / Buck Rogers",
        create: sega_classic::create_turbo,
    },
];

/// Returns all registered Wave 2E-2 extended classic board driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    static DRIVERS: OnceLock<Vec<DriverFactory>> = OnceLock::new();
    DRIVERS
        .get_or_init(|| {
            let mut out = Vec::new();
            out.extend_from_slice(wave1::drivers());
            out.extend_from_slice(bally::drivers());
            out.extend_from_slice(SLICE_C_DRIVERS);
            out
        })
        .as_slice()
}

/// Returns all static ROM set descriptors for Wave 2E-2 extended classic boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    let mut out = Vec::new();
    out.extend(wave1::rom_sets());
    out.extend(bally::rom_sets());
    out.extend_from_slice(nintendo_ext_roms::ROM_SETS);
    out.extend_from_slice(phoenix_cclimber_roms::ROM_SETS);
    out.extend_from_slice(sega_classic_roms::ROM_SETS);
    out
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use crate::registry::{all_drivers, all_rom_sets};

    #[test]
    fn classic_ext_has_zero_duplicate_shortnames_across_entire_registry() {
        let mut seen = HashSet::new();
        for set in all_rom_sets() {
            assert!(
                seen.insert(set.shortname),
                "duplicate ROM shortname '{}' detected in cab-drivers registry",
                set.shortname
            );
        }
    }

    #[test]
    fn classic_ext_driver_ids_and_parents_are_valid() {
        let drv_ids: HashSet<&str> = all_drivers().iter().map(|d| d.driver_id).collect();
        let all_names: HashSet<&str> = all_rom_sets().iter().map(|s| s.shortname).collect();
        for set in super::rom_sets() {
            assert!(
                drv_ids.contains(set.driver_id),
                "ROM set '{}' references unregistered driver_id '{}'",
                set.shortname,
                set.driver_id
            );
            assert!(!set.regions.is_empty(), "ROM set '{}' has zero regions", set.shortname);
            if let Some(parent) = set.parent {
                assert!(
                    all_names.contains(parent),
                    "clone '{}' references missing parent '{}'",
                    set.shortname,
                    parent
                );
            }
        }
    }
}
