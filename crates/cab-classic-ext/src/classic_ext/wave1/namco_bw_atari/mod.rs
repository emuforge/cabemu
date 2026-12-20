//! Extended Namco Galaga-family (Dig Dug, Xevious, Super Xevious, Battles,
//! Bosconian, Gatsbee), Midway / SNK 8080 B&W (Ozma Wars), and Atari
//! Centipede-family (Millipede, Warlords, Maze Invaders, Centipede variants)
//! board drivers.

pub mod bosco;
pub mod centiped_ext;
pub mod centiped_ext_roms;
pub mod digdug;
pub mod mw8080bw_ext;
pub mod mw8080bw_ext_roms;
pub mod namco_common;
pub mod namco_roms;
pub mod xevious;

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

static DRIVERS: &[DriverFactory] = &[
    DriverFactory {
        driver_id: digdug::DRIVER_ID,
        family_name: "Namco Dig Dug",
        create: digdug::create_driver,
    },
    DriverFactory {
        driver_id: xevious::DRIVER_ID,
        family_name: "Namco Xevious / Super Xevious",
        create: xevious::create_driver,
    },
    DriverFactory {
        driver_id: bosco::BOSCO_DRIVER_ID,
        family_name: "Namco Bosconian",
        create: bosco::create_bosco_driver,
    },
    DriverFactory {
        driver_id: bosco::GALAGA_EXT_DRIVER_ID,
        family_name: "Namco Galaga Extended",
        create: bosco::create_galaga_ext_driver,
    },
    DriverFactory {
        driver_id: mw8080bw_ext::DRIVER_ID,
        family_name: "Midway / SNK 8080 B&W Extended",
        create: mw8080bw_ext::create_driver,
    },
    DriverFactory {
        driver_id: centiped_ext::DRIVER_ID,
        family_name: "Atari Centipede-Family Extended (Millipede, Warlords, Maze Invaders)",
        create: centiped_ext::create_driver,
    },
];

/// Returns all board driver factories provided by the Namco / 8080bw / Atari family.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    DRIVERS
}

/// Returns all static ROM set descriptors provided by the Namco / 8080bw / Atari family.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    let mut out = Vec::with_capacity(
        namco_roms::ROM_SETS.len()
            + mw8080bw_ext_roms::ROM_SETS.len()
            + centiped_ext_roms::ROM_SETS.len(),
    );
    out.extend_from_slice(namco_roms::ROM_SETS);
    out.extend_from_slice(mw8080bw_ext_roms::ROM_SETS);
    out.extend_from_slice(centiped_ext_roms::ROM_SETS);
    out
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use cab_rom::{
        EmptyRomSource, LoadedRomSet, Orientation, RomEntry, RomFlags, RomRegionDesc, ScreenSpec,
        build_stored_zip, load_rom_set,
    };
    use forge_state::StateIo;

    use super::*;
    use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput};

    fn make_synthetic_desc_and_zip(
        shortname: &'static str,
        driver_id: &'static str,
        region_specs: &'static [(&'static str, usize)],
    ) -> LoadedRomSet {
        // Build a synthetic static RomSetDesc using Box::leak in tests so every region
        // loads cleanly with CRC=0 bypass from an in-memory stored zip.
        let mut reg_descs = Vec::new();
        let mut files: Vec<(String, Vec<u8>)> = Vec::new();
        for &(rname, rsize) in region_specs {
            let fname = format!("{shortname}_{rname}.bin");
            let mut data = vec![0u8; rsize];
            if rname == "maincpu" && driver_id == "centiped_ext" {
                data.fill(0xEA); // 6502 NOP
                let start: u16 = match shortname {
                    "warlords" => 0x5000,
                    "milliped" | "mazeinv" => 0x4000,
                    _ => 0x2000,
                };
                let lo = (start & 0xFF) as u8;
                let hi = (start >> 8) as u8;
                for vb in [0x3FFAusize, 0x7FFAusize, 0xFFFAusize] {
                    if vb + 5 < data.len() {
                        data[vb] = lo;
                        data[vb + 1] = hi;
                        data[vb + 2] = lo;
                        data[vb + 3] = hi;
                        data[vb + 4] = lo;
                        data[vb + 5] = hi;
                    }
                }
            }
            let fname_static: &'static str = Box::leak(fname.clone().into_boxed_str());
            let entries: &'static [RomEntry] = Box::leak(
                vec![RomEntry {
                    name: fname_static,
                    size: rsize,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }]
                .into_boxed_slice(),
            );
            reg_descs.push(RomRegionDesc { name: rname, total_size: rsize, fill_byte: 0, entries });
            files.push((fname, data));
        }
        let regions: &'static [RomRegionDesc] = Box::leak(reg_descs.into_boxed_slice());
        let desc: &'static RomSetDesc = Box::leak(Box::new(RomSetDesc {
            shortname,
            parent: None,
            bios: None,
            description: "Synthetic test board",
            year: "1982",
            manufacturer: "Test",
            driver_id,
            screen: ScreenSpec {
                width: 288,
                height: 224,
                refresh_hz: 60.0,
                orientation: Orientation::Horizontal,
            },
            players: 2,
            buttons: 2,
            uses_pointer: false,
            uses_analog: false,
            regions,
        }));
        let file_refs: Vec<(&str, &[u8])> =
            files.iter().map(|(n, d)| (n.as_str(), d.as_slice())).collect();
        let zip = build_stored_zip(&file_refs);
        load_rom_set(desc, &zip, &EmptyRomSource).expect("synthetic zip must load")
    }

    type DriverCtor = fn(&LoadedRomSet, &DriverConfig) -> Result<Box<dyn ArcadeDriver>, String>;

    fn assert_savestate_roundtrip(roms: &LoadedRomSet, create: DriverCtor) {
        let cfg = DriverConfig::default();
        let mut a = create(roms, &cfg).expect("driver construction must succeed");
        let mut b = create(roms, &cfg).expect("driver construction must succeed");

        let mut inp = FrameInput::default();
        inp.pads[0] = ArcadePad(ArcadePad::RIGHT | ArcadePad::BTN1);
        inp.axes[0] = [16_000, -12_000, 8_000, 4_000];
        inp.pointer.dx = 3.0;
        inp.pointer.dy = -2.0;

        for _ in 0..4 {
            a.step_frame(&inp, true, true);
        }

        let mut writer = StateIo::save();
        a.state(&mut writer);
        let snap = writer.into_bytes();
        assert!(!snap.is_empty(), "savestate for {} must be non-empty", roms.desc.shortname);

        let mut reader = StateIo::load(snap);
        b.state(&mut reader);
        assert!(reader.failed().is_none(), "savestate load failed for {}", roms.desc.shortname);

        for _ in 0..3 {
            a.step_frame(&inp, true, true);
            b.step_frame(&inp, true, true);
        }

        assert_eq!(
            a.video_frame().rgba,
            b.video_frame().rgba,
            "savestate reload must match video for {}",
            roms.desc.shortname
        );
        assert_eq!(
            a.audio_samples(),
            b.audio_samples(),
            "savestate reload must match audio for {}",
            roms.desc.shortname
        );
    }

    #[test]
    fn namco_bw_atari_has_zero_duplicate_shortnames_and_valid_driver_ids() {
        let local_drv_ids: HashSet<&str> = drivers().iter().map(|d| d.driver_id).collect();
        assert_eq!(local_drv_ids.len(), drivers().len(), "duplicate driver_id in namco_bw_atari");

        let existing_sets: HashSet<&str> = crate::golden::rom_sets()
            .into_iter()
            .chain(crate::classic::rom_sets())
            .map(|s| s.shortname)
            .collect();

        let mut seen = HashSet::new();
        for s in rom_sets() {
            assert!(seen.insert(s.shortname), "duplicate shortname '{}'", s.shortname);
            assert!(
                !existing_sets.contains(s.shortname),
                "shortname '{}' collides with golden/classic",
                s.shortname
            );
            assert!(
                local_drv_ids.contains(s.driver_id),
                "shortname '{}' references unknown driver_id '{}'",
                s.shortname,
                s.driver_id
            );
            assert!(!s.regions.is_empty(), "empty regions on '{}'", s.shortname);
        }

        for flagship in [
            "digdug", "xevious", "sxevious", "bosco", "ozmawars", "milliped", "warlords", "mazeinv",
        ] {
            assert!(seen.contains(flagship), "missing required flagship '{flagship}'");
        }
    }

    #[test]
    fn all_namco_bw_atari_drivers_pass_deterministic_savestate_roundtrip() {
        let dd = make_synthetic_desc_and_zip(
            "digdug",
            digdug::DRIVER_ID,
            &[
                ("maincpu", 0x4000),
                ("sub", 0x2000),
                ("sub2", 0x1000),
                ("gfx1", 0x800),
                ("gfx2", 0x4000),
                ("gfx3", 0x1000),
                ("gfx4", 0x1000),
                ("proms", 0x220),
                ("namco", 0x200),
            ],
        );
        assert_savestate_roundtrip(&dd, digdug::create_driver);

        let xv = make_synthetic_desc_and_zip(
            "xevious",
            xevious::DRIVER_ID,
            &[
                ("maincpu", 0x4000),
                ("sub", 0x2000),
                ("sub2", 0x1000),
                ("gfx1", 0x1000),
                ("gfx2", 0x2000),
                ("gfx3", 0xA000),
                ("gfx4", 0x4000),
                ("proms", 0xB00),
                ("namco", 0x200),
            ],
        );
        assert_savestate_roundtrip(&xv, xevious::create_driver);

        let bs = make_synthetic_desc_and_zip(
            "bosco",
            bosco::BOSCO_DRIVER_ID,
            &[
                ("maincpu", 0x4000),
                ("sub", 0x2000),
                ("sub2", 0x1000),
                ("gfx1", 0x1000),
                ("gfx2", 0x1000),
                ("gfx3", 0x100),
                ("proms", 0x220),
                ("namco", 0x200),
                ("52xx", 0x1000),
            ],
        );
        assert_savestate_roundtrip(&bs, bosco::create_bosco_driver);

        let gb = make_synthetic_desc_and_zip(
            "gatsbee",
            bosco::GALAGA_EXT_DRIVER_ID,
            &[
                ("maincpu", 0x4000),
                ("sub", 0x1000),
                ("sub2", 0x1000),
                ("gfx1", 0x2000),
                ("gfx2", 0x2000),
                ("proms", 0x220),
                ("namco", 0x200),
            ],
        );
        assert_savestate_roundtrip(&gb, bosco::create_galaga_ext_driver);

        let oz = make_synthetic_desc_and_zip(
            "ozmawars",
            mw8080bw_ext::DRIVER_ID,
            &[("maincpu", 0x6000), ("proms", 0x800)],
        );
        assert_savestate_roundtrip(&oz, mw8080bw_ext::create_driver);

        let mp = make_synthetic_desc_and_zip(
            "milliped",
            centiped_ext::DRIVER_ID,
            &[("maincpu", 0x10000), ("gfx1", 0x1000)],
        );
        assert_savestate_roundtrip(&mp, centiped_ext::create_driver);
        let mut board =
            centiped_ext::create_driver(&mp, &DriverConfig::default()).expect("milliped");
        let mut probe = forge_state::StateIo::probe();
        board.state(&mut probe);
        assert!(probe.shape().starts_with("CNTXv2{"), "{}", probe.shape());
        assert_eq!(
            probe.shape_hash(),
            0x530F_D1E2_F11D_EA79,
            "a changed layout needs a new version"
        );

        let wl = make_synthetic_desc_and_zip(
            "warlords",
            centiped_ext::DRIVER_ID,
            &[("maincpu", 0x10000), ("gfx1", 0x800), ("proms", 0x100)],
        );
        assert_savestate_roundtrip(&wl, centiped_ext::create_driver);

        let mz = make_synthetic_desc_and_zip(
            "mazeinv",
            centiped_ext::DRIVER_ID,
            &[("maincpu", 0x10000), ("gfx1", 0x1000), ("proms", 0x20)],
        );
        assert_savestate_roundtrip(&mz, centiped_ext::create_driver);
    }
}
