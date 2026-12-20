//! Kaneko 16, Snow Bros / SemiCom, EXPRO-02 / Comad, and Kaneko sibling arcade drivers.
//!
//! Covers all 129 sets across 9 MAME `kaneko/` drivers:
//! - `kaneko16`: Kaneko 16 (`berlwall`, `packbang`, `mgcrystl`, `bakubrkr`, `blazeon`, `wingforc`,
//!   `gtmr`, `gtmr2`, `bloodwar`, `bonkadv`, `shogwarr`, `brapboys`)
//! - `snowbros`: Snow Bros. / SemiCom / Barko / Syrmex / Nunal
//! - `expro02`: EXPRO-02 (`galsnew`) / Comad (`fantasia`, `supmodel`, `newfant`, `missw96`, etc.)
//! - `airbustr`, `djboy`, `galpanic`, `galpani3`, `hvyunit`, `sandscrp`

#![forbid(unsafe_code)]

mod chips;
mod expro02;
mod kaneko16;
mod kaneko_roms;
mod siblings;
mod snowbros;
mod tables;

pub use chips::{KanekoRleSprites, KanekoToybox, KanekoView2};

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

static KANEKO_DRIVERS: &[DriverFactory] = &[
    DriverFactory {
        driver_id: kaneko16::DRIVER_ID,
        family_name: "Kaneko 16-Bit 68000",
        create: kaneko16::create_driver,
    },
    DriverFactory {
        driver_id: snowbros::DRIVER_ID,
        family_name: "Snow Bros. / SemiCom 68000",
        create: snowbros::create_driver,
    },
    DriverFactory {
        driver_id: expro02::DRIVER_ID,
        family_name: "Kaneko EXPRO-02 / Comad 68000",
        create: expro02::create_driver,
    },
    DriverFactory {
        driver_id: siblings::DRIVER_ID_AIRBUSTR,
        family_name: "Kaneko Air Buster Z80",
        create: siblings::create_airbustr,
    },
    DriverFactory {
        driver_id: siblings::DRIVER_ID_DJBOY,
        family_name: "Kaneko DJ Boy Z80 + BEAST",
        create: siblings::create_djboy,
    },
    DriverFactory {
        driver_id: siblings::DRIVER_ID_GALPANIC,
        family_name: "Kaneko Gals Panic (Pandora)",
        create: siblings::create_galpanic,
    },
    DriverFactory {
        driver_id: siblings::DRIVER_ID_GALPANI3,
        family_name: "Kaneko Gals Panic 3 68000",
        create: siblings::create_galpani3,
    },
    DriverFactory {
        driver_id: siblings::DRIVER_ID_HVYUNIT,
        family_name: "Kaneko Heavy Unit Z80 + MERMAID",
        create: siblings::create_hvyunit,
    },
    DriverFactory {
        driver_id: siblings::DRIVER_ID_SANDSCRP,
        family_name: "Face / Kaneko Sand Scorpion 68000",
        create: siblings::create_sandscrp,
    },
];

/// Returns all Kaneko family driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    KANEKO_DRIVERS
}

/// Returns all 129 Kaneko family ROM set manifests.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    kaneko_roms::KANEKO_ROM_SETS.iter().collect()
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use forge_state::StateIo;

    use crate::{ArcadeDriver, FrameInput};

    use super::*;

    #[test]
    fn kaneko_manifests_unique_and_valid() {
        let sets = rom_sets();
        assert_eq!(sets.len(), 129, "expected 129 Kaneko ROM sets");
        let driver_ids: HashSet<&str> = drivers().iter().map(|d| d.driver_id).collect();
        let mut seen = HashSet::new();
        for s in sets {
            assert!(seen.insert(s.shortname), "duplicate Kaneko shortname: {}", s.shortname);
            assert!(
                driver_ids.contains(s.driver_id),
                "unknown driver_id {} on {}",
                s.driver_id,
                s.shortname
            );
        }
    }

    #[test]
    fn snowbros_synthetic_savestate_roundtrip() {
        let mut board = snowbros::synthetic_board();
        let inp = FrameInput::default();
        for _ in 0..4 {
            board.step_frame(&inp, true, true);
        }
        let mut save = StateIo::save();
        board.state(&mut save);
        let saved = save.into_bytes();

        board.step_frame(&inp, true, true);
        let expected_px = board.video_frame().rgba.to_vec();
        let expected_aud = board.audio_samples().to_vec();

        let mut load = StateIo::load(saved);
        board.state(&mut load);
        assert!(load.failed().is_none());

        board.step_frame(&inp, true, true);
        assert_eq!(board.video_frame().rgba, expected_px.as_slice());
        assert_eq!(board.audio_samples(), expected_aud.as_slice());
    }

    #[test]
    fn expro02_synthetic_savestate_roundtrip() {
        let mut board = expro02::synthetic_board();
        let inp = FrameInput::default();
        for _ in 0..4 {
            board.step_frame(&inp, true, true);
        }
        let mut save = StateIo::save();
        board.state(&mut save);
        let saved = save.into_bytes();

        board.step_frame(&inp, true, true);
        let expected_px = board.video_frame().rgba.to_vec();
        let expected_aud = board.audio_samples().to_vec();

        let mut load = StateIo::load(saved);
        board.state(&mut load);
        assert!(load.failed().is_none());

        board.step_frame(&inp, true, true);
        assert_eq!(board.video_frame().rgba, expected_px.as_slice());
        assert_eq!(board.audio_samples(), expected_aud.as_slice());
    }
}
