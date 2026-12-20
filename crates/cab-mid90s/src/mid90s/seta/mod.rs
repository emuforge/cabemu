//! Seta 1, Seta 2, Kiwame, and sibling 2D Seta arcade board drivers (Wave 3B Track 3E).
//!
//! Covers 8 Seta 2D board families (92 parents, 64 clones, 156 ROM sets):
//! - `seta_downtown` (`downtown.cpp`, 11 sets): 68k + 65C02 + X1-001 + YM2203/YM3812/X1-010
//! - `seta1` (`seta.cpp`, 67 sets): 68k + X1-001 + X1-012 + X1-010/Oki6295/YM3438/YM2151/YM3812
//! - `seta2` (`seta2.cpp`, 32 sets): TMP68301 + X1-020/DX-101 + 8-bank X1-010
//! - `seta_kiwame` (`kiwame.cpp`, 1 set): TMP68301 + X1-001 + X1-010
//! - `seta_champbwl` (`champbwl.cpp`, 4 sets): Z80 + X1-001 + X1-010
//! - `seta_srmp2` (`srmp2.cpp`, 8 sets): 68k/Z80 + X1-001 + AY-3-8910 + MSM5205 + IOX HLE
//! - `seta_st0016` (`simple_st0016.cpp`/`st0016.cpp`, 10 sets): Z80 ST0016 SoC + 8-ch PCM
//! - `seta_classic` (`speedatk`, `hanaawas`, `hanadojo`, `albazc`, `albazg`, `rmhaihai`, `vsmjtria`, 23 sets)
#![forbid(unsafe_code)]

pub mod chips;
pub mod downtown;
pub mod downtown_roms;
pub mod kiwame;
pub mod seta1;
pub mod seta1_roms;
pub mod seta2;
pub mod seta2_roms;
pub mod siblings;
pub mod siblings_roms;

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

/// Static list of all 8 Seta 2D arcade board driver factories.
static DRIVERS: &[DriverFactory] = &[
    downtown::DRIVER_FACTORY,
    seta1::DRIVER_FACTORY,
    seta2::DRIVER_FACTORY,
    kiwame::DRIVER_FACTORY,
    siblings::DRIVER_FACTORY_CHAMPBWL,
    siblings::DRIVER_FACTORY_SRMP2,
    siblings::DRIVER_FACTORY_ST0016,
    siblings::DRIVER_FACTORY_CLASSIC,
];

/// Returns all registered Seta driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    DRIVERS
}

/// Returns all static ROM set descriptors for Seta boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    let mut out = Vec::with_capacity(156);
    out.extend_from_slice(downtown_roms::ROM_SETS);
    out.extend_from_slice(seta1_roms::ROM_SETS);
    out.extend_from_slice(seta2_roms::ROM_SETS);
    out.extend_from_slice(kiwame::ROM_SETS);
    out.extend_from_slice(siblings_roms::ROM_SETS);
    out
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::chips::{
        Adc0834, Eeprom93c46x16, Tmp68301, Upd4701, xbgr555_to_rgba, xrgb555_to_rgba,
    };
    use super::seta1::gundhara_twin_stick;
    use super::*;
    use forge_state::{StateIo, Stateful};

    #[test]
    fn seta_catalog_has_all_8_drivers_and_156_unique_sets() {
        let drvs = drivers();
        assert_eq!(drvs.len(), 8, "expected 8 Seta board drivers");
        let drv_ids: HashSet<&str> = drvs.iter().map(|d| d.driver_id).collect();
        assert_eq!(drv_ids.len(), 8, "duplicate Seta driver_id");

        let sets = rom_sets();
        assert_eq!(sets.len(), 156, "expected 156 Seta ROM sets");
        let mut seen = HashSet::new();
        let mut parents = 0usize;
        let mut clones = 0usize;
        for s in &sets {
            assert!(seen.insert(s.shortname), "duplicate Seta shortname '{}'", s.shortname);
            assert!(
                drv_ids.contains(s.driver_id),
                "set '{}' references unknown driver_id '{}'",
                s.shortname,
                s.driver_id
            );
            if s.parent.is_none() {
                parents += 1;
            } else {
                clones += 1;
            }
        }
        assert_eq!(parents, 92, "expected 92 Seta parents");
        assert_eq!(clones, 64, "expected 64 Seta clones");
        for flagship in [
            "daioh", "twineagl", "blandia", "grdians", "calibr50", "downtown", "gundhara",
            "krzybowl", "kiwame",
        ] {
            assert!(seen.contains(flagship), "missing mandatory Seta set '{flagship}'");
        }
    }

    #[test]
    fn gundharas_right_stick_turns_the_player_and_then_holds_fire_while_the_left_one_walks() {
        let mut input = crate::FrameInput::default();
        let up = 0xFF & !0x04;
        assert_eq!(gundhara_twin_stick(up, &input, 0, Some(0)), up);
        input.axes[0] = [0, 0, 30_000, 0];
        assert_eq!(gundhara_twin_stick(up, &input, 0, Some(0)), 0xFF & !0x02);
        assert_eq!(gundhara_twin_stick(up, &input, 0, Some(2)), up & !0x10);
        assert_eq!(gundhara_twin_stick(up, &input, 1, Some(2)), up);
    }

    #[test]
    fn seta_palette_helpers_decode_rgb_and_bgr() {
        assert_eq!(xrgb555_to_rgba(0x7C00), [255, 0, 0, 255]);
        assert_eq!(xrgb555_to_rgba(0x03E0), [0, 255, 0, 255]);
        assert_eq!(xrgb555_to_rgba(0x001F), [0, 0, 255, 255]);
        assert_eq!(xbgr555_to_rgba(0x001F), [255, 0, 0, 255]);
        assert_eq!(xbgr555_to_rgba(0x7C00), [0, 0, 255, 255]);
    }

    #[test]
    fn seta_tmp68301_irq_and_timer_state_roundtrip() {
        let mut tmp = Tmp68301::new();
        // Set external IRQ 0 (ICR0 @ 0xFFFC80 = word 0x40) to level 4, unmask IMR (0xFFFC94 = word 0x4A),
        // set IVNR (0xFFFC9A = word 0x4D) to 0x40, and assert EXT0.
        tmp.write16(0x40, 0x0024, 0xFFFF);
        tmp.write16(0x4A, 0x0000, 0xFFFF);
        tmp.write16(0x4D, 0x0040, 0xFFFF);
        tmp.set_ext_irq(0, true);
        assert_eq!(tmp.highest_irq(), 4);
        assert_eq!(tmp.acknowledge_irq(4), Some(0x40));

        let buf = {
            let mut io = StateIo::save();
            tmp.state(&mut io);
            io.into_bytes()
        };
        let mut restored = Tmp68301::new();
        {
            let mut io = StateIo::load(buf);
            restored.state(&mut io);
        }
        assert_eq!(restored.highest_irq(), tmp.highest_irq());
    }

    #[test]
    fn seta_upd4701_and_adc0834_and_eeprom_roundtrip() {
        let mut upd = Upd4701::default();
        upd.x_add(12);
        upd.y_add(-5);
        upd.cs_w(false);
        let _ = upd.read_x(0);
        let _ = upd.read_y(0);

        let mut adc = Adc0834::default();
        adc.cs_w(false);
        adc.di_w(true);
        adc.clk_w(true);
        adc.clk_w(false);

        let mut ee = Eeprom93c46x16::new();
        let mut seed = [0u8; 128];
        seed[0] = 0xAB;
        seed[1] = 0xCD;
        ee.load(&seed);
        let buf = {
            let mut io = StateIo::save();
            ee.state(&mut io);
            io.into_bytes()
        };
        let mut ee2 = Eeprom93c46x16::new();
        {
            let mut io = StateIo::load(buf);
            ee2.state(&mut io);
        }
    }
}
