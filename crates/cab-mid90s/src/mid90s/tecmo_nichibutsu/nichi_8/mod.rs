//! Nichibutsu 8-bit Z80 arcade board drivers (`seicross`, `cop01`, `tubep`, `gomoku`, `wiping`,
//! `clshroad`, `dacholer`).
//!
//! Derived from audited MAME `mame0289` sources:
//! - `nichibutsu/seicross.cpp` (`BSD-3-Clause`)
//! - `nichibutsu/cop01.cpp` (`BSD-3-Clause`) and `nichibutsu/nb1412m2.{cpp,h}` (`LGPL-2.1+`)
//! - `nichibutsu/tubep.{cpp,h}`, `nichibutsu/tubep_v.cpp` (`GPL-2.0+`)
//! - `nichibutsu/gomoku.cpp`, `nichibutsu/gomoku_a.{cpp,h}` (`BSD-3-Clause`)
//! - `nichibutsu/wiping.cpp`, `nichibutsu/wiping_a.{cpp,h}` (`BSD-3-Clause`)
//! - `nichibutsu/clshroad.cpp` (`BSD-3-Clause`)
//! - `nichibutsu/dacholer.cpp` (`BSD-3-Clause`)
//! - `emu/video/resnet.cpp` (`BSD-3-Clause`)
#![forbid(unsafe_code)]

mod clshroad;
mod common;
mod cop01;
mod dacholer;
mod gomoku;
mod roms;
mod seicross;
mod tubep;
mod wiping;

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

static DRIVERS: &[DriverFactory] = &[
    DriverFactory {
        driver_id: roms::SEICROSS_DRIVER_ID,
        family_name: "Nichibutsu Seicross / Frisky Tom / Radical Radial",
        create: seicross::SeicrossBoard::create,
    },
    DriverFactory {
        driver_id: roms::COP01_DRIVER_ID,
        family_name: "Nichibutsu Cop 01 / Mighty Guy",
        create: cop01::Cop01Board::create,
    },
    DriverFactory {
        driver_id: roms::TUBEP_DRIVER_ID,
        family_name: "Nichibutsu Tube Panic / Roller Jammer",
        create: tubep::TubepBoard::create,
    },
    DriverFactory {
        driver_id: roms::GOMOKU_DRIVER_ID,
        family_name: "Nichibutsu Gomoku Narabe Renju",
        create: gomoku::GomokuBoard::create,
    },
    DriverFactory {
        driver_id: roms::WIPING_DRIVER_ID,
        family_name: "Nichibutsu Wiping / Rug Rats",
        create: wiping::WipingBoard::create,
    },
    DriverFactory {
        driver_id: roms::CLSHROAD_DRIVER_ID,
        family_name: "Wood Place Clash-Road / Fire Battle",
        create: clshroad::ClshroadBoard::create,
    },
    DriverFactory {
        driver_id: roms::DACHOLER_DRIVER_ID,
        family_name: "Nichibutsu Dacholer / Kick Boy / Itazura Tenshi",
        create: dacholer::DacholerBoard::create,
    },
];

/// Returns all registered Nichibutsu 8-bit driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    DRIVERS
}

/// Returns all static ROM set descriptors for Nichibutsu 8-bit boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    roms::ROM_SETS.iter().collect()
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use forge_m6800::Bus as M6800Bus;

    use super::common::{GomokuSound, Nb1412m2, Nsc8105Mcu, WipingSound, bitswap8};
    use super::*;

    #[test]
    fn catalog_counts_and_unique_shortnames() {
        assert_eq!(drivers().len(), 7);
        let sets = rom_sets();
        assert_eq!(sets.len(), 26);

        let parents = sets.iter().filter(|s| s.parent.is_none()).count();
        let clones = sets.iter().filter(|s| s.parent.is_some()).count();
        assert_eq!(parents, 14);
        assert_eq!(clones, 12);

        let mut names = HashSet::new();
        let driver_ids: HashSet<&str> = drivers().iter().map(|d| d.driver_id).collect();
        for s in &sets {
            assert!(names.insert(s.shortname), "duplicate shortname {}", s.shortname);
            assert!(driver_ids.contains(s.driver_id), "unknown driver {}", s.driver_id);
        }
        for s in &sets {
            if let Some(p) = s.parent {
                assert!(names.contains(p), "missing parent {p} for clone {}", s.shortname);
            }
        }
    }

    struct DummyBus(Vec<u8>);

    impl M6800Bus for DummyBus {
        fn read(&mut self, addr: u16) -> u8 {
            self.0[usize::from(addr)]
        }

        fn write(&mut self, addr: u16, val: u8) {
            self.0[usize::from(addr)] = val;
        }
    }

    #[test]
    fn nsc8105_swaps_opcodes_and_executes_0xec_and_0xfc() {
        let mut bus = DummyBus(vec![0u8; 0x10000]);
        // Reset vector -> 0xC000
        bus.0[0xFFFE] = 0xC0;
        bus.0[0xFFFF] = 0x00;
        // 0xC000: LDX #$1000 -> M6800 0xCE -> NSC8105 bitswap = 0xCD
        bus.0[0xC000] = bitswap8(0xCE, 6, 7, 5, 4, 3, 2, 0, 1);
        bus.0[0xC001] = 0x10;
        bus.0[0xC002] = 0x00;
        // 0xC003: CLC (0x0C)
        bus.0[0xC003] = 0x0C;
        // 0xC004: ADX #$0A (0xEC 0x0A) -> X = 0x100A
        bus.0[0xC004] = 0xEC;
        bus.0[0xC005] = 0x0A;
        // 0xC006: ADX $0200 (0xFC 0x02 0x00) where [$0200] = 0x0123 -> X = 0x112D
        bus.0[0xC006] = 0xFC;
        bus.0[0xC007] = 0x02;
        bus.0[0xC008] = 0x00;
        bus.0[0x0200] = 0x01;
        bus.0[0x0201] = 0x23;

        let mut mcu = Nsc8105Mcu::new(true, false);
        mcu.reset(&mut bus);
        mcu.step(&mut bus); // LDX
        assert_eq!(mcu.cpu.x, 0x1000);
        mcu.step(&mut bus); // CLC
        mcu.step(&mut bus); // 0xEC
        assert_eq!(mcu.cpu.x, 0x100A);
        mcu.step(&mut bus); // 0xFC
        assert_eq!(mcu.cpu.x, 0x112D);
    }

    #[test]
    fn wiping_and_gomoku_custom_sound_generate_nonzero_audio() {
        let mut rom = vec![0u8; 0x1000];
        for (i, b) in rom.iter_mut().enumerate() {
            *b = if (i & 1) == 0 { 0xF0 } else { 0x0F };
        }
        let mut ws = WipingSound::new(rom.clone(), 48_000);
        ws.write(0x00, 0x00);
        ws.write(0x01, 0x04);
        ws.write(0x02, 0x01);
        ws.write(0x07, 0x0F);
        let mut buf = Vec::new();
        ws.generate(256, &mut buf);
        assert!(buf.iter().any(|&s| s != 0));

        let mut gs = GomokuSound::new(rom);
        gs.sound1_w(0x00, 0x00);
        gs.sound1_w(0x01, 0x04);
        gs.sound1_w(0x02, 0x01);
        gs.sound2_w(0x06, 0x0F);
        buf.clear();
        gs.generate(256, &mut buf);
        assert!(buf.iter().any(|&s| s != 0));
    }

    #[test]
    fn nb1412m2_decrypts_rom_and_ticks_timer() {
        let mut data = vec![0u8; 0x8000];
        data[0x0010] = 0x80;
        data[0x0020] = 0x00; // prot_adj = 0x43 - 0x00 = 0x43 -> 0x80 - 0x43 = 0x3D
        let mut chip = Nb1412m2::new(data, 4_000_000);
        chip.command_w(0x33);
        chip.data_w(0x00);
        chip.command_w(0x34);
        chip.data_w(0x10);
        chip.command_w(0x35);
        chip.data_w(0x00);
        chip.command_w(0x36);
        chip.data_w(0x20);
        chip.command_w(0x37);
        assert_eq!(chip.data_r(), 0x3D);

        chip.command_w(0x40);
        chip.data_w(1);
        chip.step_seconds(0.01);
        chip.command_w(0x41);
        assert_eq!(chip.data_r(), 1);
    }
}
