//! Seibu Kaihatsu 68000 / V30 / Z80 non-SPI classic arcade board drivers:
//!
//! 1. [`toki`] (`seibu_toki`): *Toki* / *JuJu Densetsu* (including Datsu/Playmark bootlegs)
//! 2. [`bloodbro`] (`seibu_bloodbro`): *Blood Bros.* and *Sky Smasher*
//! 3. [`cabal`] (`seibu_cabal`): *Cabal* (Joystick and Trackball variants)
//! 4. [`dynduke`] (`seibu_dynduke`): *Dynamite Duke* and *The Double Dynamites*
//! 5. [`dcon`] (`seibu_dcon`): *D-Con* and *SD Gundam Psycho Salamander no Kyoui*
//! 6. [`deadang`] (`seibu_deadang`): *Dead Angle*, *Lead Angle*, *Ghoul Hunter*, *Pop 'n Run*
//! 7. [`goodejan`] (`seibu_goodejan`): *Good E Jong* and *Tottemo E Jong*
//! 8. [`stfight`] (`seibu_stfight`): *Empire City: 1931*, *Street Fight*, *Cross Shooter (Taito)*
//! 9. [`airraid`] (`seibu_airraid`): *Air Raid*, *Cross Shooter*, *Fail Gate*
//! 10. [`panicr`] (`seibu_panicr`): *Panic Road*
//! 11. [`wiz`] (`seibu_wiz`): *Wiz*, *Kung-Fu Taikun*, *Stinger*, *Scion*
//! 12. [`kncljoe`] (`seibu_kncljoe`): *Knuckle Joe* and *Bone Crusher*
//! 13. [`mustache`] (`seibu_mustache`): *Mustache Boy*
//! 14. [`darkmist`] (`seibu_darkmist`): *Dark Mist*
//! 15. [`metlfrzr`] (`seibu_metlfrzr`): *Metal Freezer*

pub mod airraid;
pub mod bloodbro;
pub mod cabal;
pub(crate) mod common;
pub mod darkmist;
pub mod dcon;
pub mod deadang;
pub mod dynduke;
pub mod goodejan;
pub mod kncljoe;
pub mod metlfrzr;
pub mod mustache;
pub mod panicr;
pub(crate) mod seibu_sound;
pub mod stfight;
pub(crate) mod t5182;
pub mod toki;
pub mod wiz;

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

static DRIVERS: &[DriverFactory] = &[
    toki::DRIVER_FACTORY,
    bloodbro::DRIVER_FACTORY,
    cabal::DRIVER_FACTORY,
    dynduke::DRIVER_FACTORY,
    dcon::DRIVER_FACTORY,
    deadang::DRIVER_FACTORY,
    goodejan::DRIVER_FACTORY,
    stfight::DRIVER_FACTORY,
    airraid::DRIVER_FACTORY,
    panicr::DRIVER_FACTORY,
    wiz::DRIVER_FACTORY,
    kncljoe::DRIVER_FACTORY,
    mustache::DRIVER_FACTORY,
    darkmist::DRIVER_FACTORY,
    metlfrzr::DRIVER_FACTORY,
];

/// Returns all registered Seibu 68000/V30/Z80 classic arcade board driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    DRIVERS
}

/// Returns all static ROM set descriptors for Seibu 68000/V30/Z80 classic arcade boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    let mut out = Vec::new();
    out.extend_from_slice(toki::ROM_SETS);
    out.extend_from_slice(bloodbro::ROM_SETS);
    out.extend_from_slice(cabal::ROM_SETS);
    out.extend_from_slice(dynduke::ROM_SETS);
    out.extend_from_slice(dcon::ROM_SETS);
    out.extend_from_slice(deadang::ROM_SETS);
    out.extend_from_slice(goodejan::ROM_SETS);
    out.extend_from_slice(stfight::ROM_SETS);
    out.extend_from_slice(airraid::ROM_SETS);
    out.extend_from_slice(panicr::ROM_SETS);
    out.extend_from_slice(wiz::ROM_SETS);
    out.extend_from_slice(kncljoe::ROM_SETS);
    out.extend_from_slice(mustache::ROM_SETS);
    out.extend_from_slice(darkmist::ROM_SETS);
    out.extend_from_slice(metlfrzr::ROM_SETS);
    out
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn seibu_classic_catalog_integrity() {
        let drvs = drivers();
        assert_eq!(drvs.len(), 15, "expected 15 classic Seibu board drivers");

        let drv_ids: HashSet<&str> = drvs.iter().map(|d| d.driver_id).collect();
        assert_eq!(drv_ids.len(), drvs.len(), "duplicate driver_id in seibu_classic");

        let sets = rom_sets();
        let mut seen = HashSet::new();
        for s in &sets {
            assert!(
                seen.insert(s.shortname),
                "duplicate seibu_classic shortname '{}'",
                s.shortname
            );
            assert!(
                drv_ids.contains(s.driver_id),
                "ROM set '{}' references unknown driver '{}'",
                s.shortname,
                s.driver_id
            );
            assert!(s.screen.width > 0 && s.screen.height > 0);
            assert!(s.screen.refresh_hz > 30.0);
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
    fn seibu_classic_trackball_sets_mark_uses_pointer() {
        let sets = rom_sets();
        for name in ["cabalus", "cabalus2", "cabaluk"] {
            let desc = sets.iter().find(|s| s.shortname == name).expect("cabal trackball set");
            assert!(desc.uses_pointer, "{name} must have uses_pointer = true");
        }
    }

    #[test]
    fn sei80bu_and_coin_impulse_basics() {
        let rom = seibu_sound::Sei80buRom::new(&[0x00, 0xFF, 0xA5, 0x5A], 4);
        // Deterministic round-check: offset 0 has all address bits 0, so data_r == raw, opcode_r == raw.
        assert_eq!(rom.data_r(0), 0x00);
        assert_eq!(rom.opcode_r(0), 0x00);

        let mut imp = common::CoinImpulse::default();
        assert!(!imp.update(false, 4));
        assert!(imp.update(true, 4));
        assert!(imp.update(true, 4));
        assert!(imp.update(true, 4));
        assert!(imp.update(true, 4));
        assert!(!imp.update(true, 4));
        assert!(!imp.update(false, 4));
        assert!(imp.update(true, 2));
    }
}
