//! Jaleco Tetris Plus 2 (`tetrisp2`) and Cisco Heat / Scud Hammer (`cischeat`, `scudhamm`)
//! 2D arcade board drivers.
//!
//! Hardware models, memory maps, video chips, and ROM manifests derived from audited
//! MAME `mame0289` (`BSD-3-Clause`):
//! - `src/mame/jaleco/tetrisp2.cpp`, `tetrisp2.h`, `tetrisp2_v.cpp`
//! - `src/mame/jaleco/jalblend.cpp`, `jalblend.h`
//! - `src/mame/jaleco/cischeat.cpp`, `scudhamm.cpp`
//! - `src/mame/jaleco/jaleco_road.cpp`, `jaleco_road.h`
//! - `src/mame/jaleco/jaleco_zoomspr.cpp`, `jaleco_zoomspr.h`
//! - `src/mame/jaleco/ms1_tmap.cpp`, `ms1_tmap.h`
//! - `src/mame/jaleco/ms1_gatearray.cpp`, `ms1_gatearray.h`
#![forbid(unsafe_code)]

pub mod cischeat;
pub mod cischeat_roms;
pub mod cischeat_video;
pub mod jalblend;
pub mod scudhamm;
pub mod tetrisp2;
pub mod tetrisp2_roms;

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

static DRIVERS: &[DriverFactory] = &[
    DriverFactory {
        driver_id: tetrisp2_roms::DRIVER_ID,
        family_name: "Jaleco Tetris Plus 2 / Rock'n Tread",
        create: tetrisp2::create_driver,
    },
    DriverFactory {
        driver_id: cischeat_roms::CISCHEAT_DRIVER_ID,
        family_name: "Jaleco Cisco Heat / Big Run / F1 GP Star",
        create: cischeat::create_driver,
    },
    DriverFactory {
        driver_id: cischeat_roms::SCUDHAMM_DRIVER_ID,
        family_name: "Jaleco Scud Hammer / Arm Champs II / Captain Flag",
        create: scudhamm::create_driver,
    },
];

/// Returns all registered Tetris Plus 2, Cisco Heat, and Scud Hammer driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    DRIVERS
}

/// Returns all static ROM set descriptors for Tetris Plus 2, Cisco Heat, and Scud Hammer boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    let mut out = Vec::with_capacity(
        tetrisp2_roms::ROM_SETS.len()
            + cischeat_roms::CISCHEAT_ROM_SETS.len()
            + cischeat_roms::SCUDHAMM_ROM_SETS.len(),
    );
    out.extend(tetrisp2_roms::ROM_SETS.iter());
    out.extend(cischeat_roms::CISCHEAT_ROM_SETS.iter());
    out.extend(cischeat_roms::SCUDHAMM_ROM_SETS.iter());
    out
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::mid90s::nmk_jaleco::tetrisp2_cischeat::cischeat_video::{
        GateArrayKind, Ms1GateArray, rrrrggggbbbbrgbx_to_rgba, untangle_sprites_16x16x4,
    };
    use crate::mid90s::nmk_jaleco::tetrisp2_cischeat::jalblend::{
        ALPHA_ENABLE_BIT, ALPHA_SUB_BLUE, ALPHA_SUB_GREEN, ALPHA_SUB_RED, JalecoBlend,
    };

    #[test]
    fn manifest_counts_and_uniqueness() {
        let sets = rom_sets();
        assert_eq!(sets.len(), 32);
        assert_eq!(drivers().len(), 3);

        let mut names = HashSet::new();
        let mut parents = 0usize;
        let mut clones = 0usize;
        for s in &sets {
            assert!(names.insert(s.shortname), "duplicate shortname: {}", s.shortname);
            if s.parent.is_some() {
                clones += 1;
            } else {
                parents += 1;
            }
        }
        assert_eq!(parents, 16);
        assert_eq!(clones, 16);
    }

    #[test]
    fn jalblend_add_sub_and_passthrough() {
        let dest = [100, 150, 200, 0xFF];
        // Blend disabled (bit 3 clear) -> direct replacement.
        assert_eq!(JalecoBlend::blend_rgba(dest, [10, 20, 30, 0x00]), [10, 20, 30, 0xFF]);
        // Blend enabled, all add with saturation clamp.
        assert_eq!(
            JalecoBlend::blend_rgba(dest, [200, 50, 100, ALPHA_ENABLE_BIT]),
            [255, 200, 255, 0xFF]
        );
        // Blend enabled, R subtract, G add, B subtract with floor clamp.
        assert_eq!(
            JalecoBlend::blend_rgba(
                dest,
                [120, 10, 50, ALPHA_ENABLE_BIT | ALPHA_SUB_RED | ALPHA_SUB_BLUE]
            ),
            [0, 160, 150, 0xFF]
        );
        // All subtract.
        assert_eq!(
            JalecoBlend::blend_with_alpha(
                dest,
                [40, 200, 200, 0],
                ALPHA_ENABLE_BIT | ALPHA_SUB_RED | ALPHA_SUB_GREEN | ALPHA_SUB_BLUE
            ),
            [60, 0, 0, 0xFF]
        );
    }

    #[test]
    fn palette_rrrrggggbbbbrgbx_decoding() {
        assert_eq!(rrrrggggbbbbrgbx_to_rgba(0x0000), [0, 0, 0, 0xFF]);
        assert_eq!(rrrrggggbbbbrgbx_to_rgba(0xFFFE), [255, 255, 255, 0xFF]);
        // Pure red (R4..R1 = 0xF, R0 = 1) -> 0xF008
        assert_eq!(rrrrggggbbbbrgbx_to_rgba(0xF008), [255, 0, 0, 0xFF]);
        // Pure green (G4..G1 = 0xF, G0 = 1) -> 0x0F04
        assert_eq!(rrrrggggbbbbrgbx_to_rgba(0x0F04), [0, 255, 0, 0xFF]);
        // Pure blue (B4..B1 = 0xF, B0 = 1) -> 0x00F2
        assert_eq!(rrrrggggbbbbrgbx_to_rgba(0x00F2), [0, 0, 255, 0xFF]);
    }

    #[test]
    fn untangle_sprites_preserves_halves() {
        let mut raw = vec![0u8; 128];
        for row in 0..16u8 {
            for col in 0..4u8 {
                raw[usize::from(row) * 4 + usize::from(col)] = row * 16 + col;
                raw[64 + usize::from(row) * 4 + usize::from(col)] = 0x80 + row * 4 + col;
            }
        }
        let untangled = untangle_sprites_16x16x4(&raw);
        for row in 0..16u8 {
            for col in 0..4u8 {
                assert_eq!(untangled[usize::from(row) * 8 + usize::from(col)], row * 16 + col);
                assert_eq!(
                    untangled[usize::from(row) * 8 + 4 + usize::from(col)],
                    0x80 + row * 4 + col
                );
            }
        }
    }

    #[test]
    fn gatearray_handshake_overlay_d65006_and_gs88000() {
        let rom = vec![0x12u8; 0x40000];
        let mut d65 = Ms1GateArray::new(GateArrayKind::D65006);
        d65.write_overlay(0, 0x0000, 0xFFFF);
        d65.write_overlay(1, 0x0055, 0xFFFF);
        d65.write_overlay(2, 0x00AA, 0xFFFF);
        d65.write_overlay(3, 0x00FF, 0xFFFF);
        d65.write_overlay(4, 0x033E, 0xFFFF); // overlays 0xCF80..0xCFBF
        assert_eq!(d65.read_rom_word(&rom, 0xCF80), 0x835D);
        assert_eq!(d65.read_rom_word(&rom, 0xCFBE), 0x835D);
        assert_eq!(d65.read_rom_word(&rom, 0xCFC0), 0x1212);

        let mut gs = Ms1GateArray::new(GateArrayKind::Gs88000);
        gs.write_overlay(0, 0x00FF, 0xFFFF);
        gs.write_overlay(1, 0x0055, 0xFFFF);
        gs.write_overlay(2, 0x00AA, 0xFFFF);
        gs.write_overlay(3, 0x0000, 0xFFFF);
        gs.write_overlay(4, 0x0100, 0xFFFF); // overlays 0x4000..0x403F
        assert_eq!(gs.read_rom_word(&rom, 0x4000), 0x889E);
        assert_eq!(gs.read_rom_word(&rom, 0x4040), 0x1212);
    }
}
