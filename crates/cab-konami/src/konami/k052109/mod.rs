//! Konami `K052109` generation arcade board drivers (TMNT, TMNT2, Sunset Riders,
//! Simpsons, X-Men, Vendetta, Aliens, Parodius, Crime Fighters, Main Event,
//! Super Contra / Thunder Cross, Ajax, '88 Games, Block Hole, Bottom of the Ninth,
//! Chequered Flag, Rollergames, S.P.Y., Surprise Attack, Gradius III, Ultraman).
#![forbid(unsafe_code)]

pub mod ajax;
pub mod aliens;
pub mod blockhl;
pub mod bottom9;
pub mod chqflag;
pub mod common;
pub mod crimfght;
pub mod games88;
pub mod gradius3;
pub mod mainevt;
pub mod parodius;
pub mod rollerg;
pub mod roms_k2;
pub mod roms_m68k;
pub mod simpsons;
pub mod spy;
pub mod surpratk;
pub mod thunderx;
pub mod tmnt;
pub mod tmnt2;
pub mod ultraman;
pub mod vendetta;
pub mod xmen;

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

static K052109_DRIVERS: &[DriverFactory] = &[
    DriverFactory {
        driver_id: tmnt::DRIVER_ID,
        family_name: "Konami TMNT / M.I.A. / Cue Brick (M68000 + K052109 + K051960)",
        create: tmnt::create_driver,
    },
    DriverFactory {
        driver_id: tmnt2::DRIVER_ID,
        family_name: "Konami TMNT2 / Sunset Riders / Punk Shot / Trigon (M68000 + K052109)",
        create: tmnt2::create_driver,
    },
    DriverFactory {
        driver_id: xmen::DRIVER_ID,
        family_name: "Konami X-Men (M68000 + K052109 + K053247 + K054539)",
        create: xmen::create_driver,
    },
    DriverFactory {
        driver_id: gradius3::DRIVER_ID,
        family_name: "Konami Gradius III (Dual M68000 + K052109 RAM + K051960)",
        create: gradius3::create_driver,
    },
    DriverFactory {
        driver_id: ultraman::DRIVER_ID,
        family_name: "Konami / Banpresto Ultraman (M68000 + 3x K051316 + K051960)",
        create: ultraman::create_driver,
    },
    DriverFactory {
        driver_id: simpsons::DRIVER_ID,
        family_name: "Konami The Simpsons (Konami 052001 + K052109 + K053246 + K053260)",
        create: simpsons::create_driver,
    },
    DriverFactory {
        driver_id: vendetta::DRIVER_ID,
        family_name: "Konami Vendetta / Escape Kids (Konami 052001 + K052109 + K053246 + K053260)",
        create: vendetta::create_driver,
    },
    DriverFactory {
        driver_id: aliens::DRIVER_ID,
        family_name: "Konami Aliens (Konami 052001 + K052109 + K051960 + K007232)",
        create: aliens::create_driver,
    },
    DriverFactory {
        driver_id: parodius::DRIVER_ID,
        family_name: "Konami Parodius Da! (Konami 052001 + K052109 + K053244 + K053260)",
        create: parodius::create_driver,
    },
    DriverFactory {
        driver_id: surpratk::DRIVER_ID,
        family_name: "Konami Surprise Attack (Konami 052001 + K052109 + K053244 + YM2151)",
        create: surpratk::create_driver,
    },
    DriverFactory {
        driver_id: crimfght::DRIVER_ID,
        family_name: "Konami Crime Fighters (Konami 052001 + K052109 + K051960 + K007232)",
        create: crimfght::create_driver,
    },
    DriverFactory {
        driver_id: thunderx::DRIVER_ID,
        family_name: "Konami Super Contra / Thunder Cross (Konami 052001 + K052109 + K051960)",
        create: thunderx::create_driver,
    },
    DriverFactory {
        driver_id: mainevt::DRIVER_ID,
        family_name: "Konami The Main Event / Devastators (HD6309 + K052109 + K051960)",
        create: mainevt::create_driver,
    },
    DriverFactory {
        driver_id: ajax::DRIVER_ID,
        family_name: "Konami Ajax / Typhoon (Konami 052001 + M6809 + K052109 + K051960 + K051316)",
        create: ajax::create_driver,
    },
    DriverFactory {
        driver_id: games88::DRIVER_ID,
        family_name: "Konami '88 Games (Konami 052001 + K052109 + K051960 + K051316)",
        create: games88::create_driver,
    },
    DriverFactory {
        driver_id: blockhl::DRIVER_ID,
        family_name: "Konami Block Hole / Quarth (Konami 052001 + K052109 + K051960)",
        create: blockhl::create_driver,
    },
    DriverFactory {
        driver_id: bottom9::DRIVER_ID,
        family_name: "Konami Bottom of the Ninth (Konami 052001 + K052109 + K051960 + K051316)",
        create: bottom9::create_driver,
    },
    DriverFactory {
        driver_id: chqflag::DRIVER_ID,
        family_name: "Konami Chequered Flag (Konami 052001 + K051960 + 2x K051316)",
        create: chqflag::create_driver,
    },
    DriverFactory {
        driver_id: rollerg::DRIVER_ID,
        family_name: "Konami Rollergames (Konami 052001 + K053244 + K051316)",
        create: rollerg::create_driver,
    },
    DriverFactory {
        driver_id: spy::DRIVER_ID,
        family_name: "Konami S.P.Y. - Special Project Y (Konami 052001 + K052109 + K051960)",
        create: spy::create_driver,
    },
];

/// Returns all `K052109`-generation Konami driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    K052109_DRIVERS
}

/// Returns all static ROM set descriptors for `K052109`-generation Konami boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    let mut sets = roms_m68k::m68k_rom_sets();
    sets.extend(roms_k2::k2_rom_sets());
    sets
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use forge_state::{StateIo, Stateful};

    use super::common::{
        Er5911, PMASK_1, PMASK_2, PMASK_4, interleave_load64_word, k053251_sort_3,
        k053251_sprite_mask, pack_konami_player,
    };
    use super::{drivers, rom_sets};
    use crate::ArcadePad;

    fn er5911_clock_bits(ee: &mut Er5911, bits: &[bool]) {
        for &b in bits {
            ee.write_lines(true, false, b);
            ee.write_lines(true, true, b);
            ee.write_lines(true, false, b);
        }
    }

    fn er5911_read_bits(ee: &mut Er5911, count: usize) -> u32 {
        let mut out = 0u32;
        for _ in 0..count {
            ee.write_lines(true, true, false);
            out = (out << 1) | u32::from(ee.do_read());
            ee.write_lines(true, false, false);
        }
        out
    }

    #[test]
    fn manifest_counts_and_integrity() {
        let drvs = drivers();
        let sets = rom_sets();
        assert_eq!(drvs.len(), 20);
        assert_eq!(sets.len(), 150);

        let drv_ids: HashSet<&str> = drvs.iter().map(|d| d.driver_id).collect();
        assert_eq!(drv_ids.len(), 20);

        let mut shortnames = HashSet::new();
        let mut parents = 0usize;
        for desc in &sets {
            assert!(shortnames.insert(desc.shortname), "duplicate shortname {}", desc.shortname);
            assert!(
                drv_ids.contains(desc.driver_id),
                "unregistered driver_id {} on {}",
                desc.driver_id,
                desc.shortname
            );
            if desc.parent.is_none() {
                parents += 1;
            }
        }
        assert_eq!(parents, 32);
    }

    #[test]
    fn er5911_write_read_stream_and_savestate() {
        let mut ee = Er5911::new();
        // Simultaneous CS+CLK rising edge must be ignored per MAME eepromser.cpp.
        ee.write_lines(false, false, false);
        ee.write_lines(true, true, true);
        ee.write_lines(true, false, false);

        // EWEN: start=1, op=00, addr=110000000 (9 bits)
        er5911_clock_bits(
            &mut ee,
            &[true, false, false, true, true, false, false, false, false, false, false, false],
        );
        ee.write_lines(false, false, false);

        // WRITE addr 0x05 = 0xA5: start=1, op=11, 9-bit addr 0x005, 8-bit data 0xA5
        ee.write_lines(true, false, false);
        er5911_clock_bits(
            &mut ee,
            &[
                true, true, true, // start + WRITE (11)
                false, false, false, false, false, false, true, false, true, // addr 5
                true, false, true, false, false, true, false, true, // 0xA5
            ],
        );
        ee.write_lines(false, false, false);
        assert_eq!(ee.data[5], 0xA5);

        // Write addr 0x06 directly to test sequential streaming read.
        ee.data[6] = 0x3C;

        // READ addr 0x05: start=1, op=10, 9-bit addr 0x005
        ee.write_lines(true, false, false);
        er5911_clock_bits(
            &mut ee,
            &[
                true, true, false, // start + READ (10)
                false, false, false, false, false, false, true, false, true, // addr 5
            ],
        );
        // Dummy 0 bit is on DO right before clocking out 8 bits of addr 5 + 8 bits of addr 6.
        assert!(!ee.do_read());
        let b5 = er5911_read_bits(&mut ee, 8) as u8;
        let b6 = er5911_read_bits(&mut ee, 8) as u8;
        ee.write_lines(false, false, false);
        assert_eq!(b5, 0xA5);
        assert_eq!(b6, 0x3C);

        // Savestate roundtrip.
        let mut saver = StateIo::save();
        ee.state(&mut saver);
        assert!(saver.failed().is_none());
        let buf = saver.into_bytes();
        let mut ee2 = Er5911::new();
        let mut loader = StateIo::load(buf);
        ee2.state(&mut loader);
        assert!(loader.failed().is_none());
        assert_eq!(ee2.data, ee.data);
    }

    #[test]
    fn interleave_load64_word_matches_4_chip_layout() {
        let raw = [
            0x00, 0x01, 0x02, 0x03, // chip 0
            0x10, 0x11, 0x12, 0x13, // chip 1
            0x20, 0x21, 0x22, 0x23, // chip 2
            0x30, 0x31, 0x32, 0x33, // chip 3
        ];
        let out = interleave_load64_word(&raw);
        assert_eq!(
            out,
            vec![
                0x00, 0x01, 0x10, 0x11, 0x20, 0x21, 0x30, 0x31, 0x02, 0x03, 0x12, 0x13, 0x22, 0x23,
                0x32, 0x33,
            ]
        );
    }

    #[test]
    fn k053251_priority_sort_and_mask() {
        let (order, sorted) = k053251_sort_3([10, 30, 20]);
        assert_eq!(order, [1, 2, 0]);
        assert_eq!(sorted, [30, 20, 10]);
        assert_eq!(k053251_sprite_mask(5, sorted, true), 0);
        assert_eq!(k053251_sprite_mask(15, sorted, true), PMASK_4);
        assert_eq!(k053251_sprite_mask(25, sorted, true), PMASK_2 | PMASK_4);
        assert_eq!(k053251_sprite_mask(35, sorted, true), PMASK_1 | PMASK_2 | PMASK_4);
    }

    #[test]
    fn konami_player_packing() {
        let pad = ArcadePad(ArcadePad::LEFT | ArcadePad::BTN1 | ArcadePad::START);
        let packed = pack_konami_player(pad, false, true);
        assert_eq!(packed, 0xFF ^ (0x01 | 0x10 | 0x80));
    }
}
