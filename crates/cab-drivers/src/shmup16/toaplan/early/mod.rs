//! Early Toaplan Z80 / 68k arcade board drivers (`slapfght`, `twincobr`, `wardner`).

pub mod slapfght;
pub mod slapfght_roms;
pub mod tms32010;
pub mod twincobr;
pub mod twincobr_roms;
pub mod wardner_roms;

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

/// Static Early Toaplan board driver factories.
static DRIVERS: &[DriverFactory] = &[
    DriverFactory {
        driver_id: slapfght::DRIVER_ID,
        family_name: "Toaplan Slap Fight / Tiger-Heli / Performan / Guardian",
        create: slapfght::create_driver,
    },
    DriverFactory {
        driver_id: twincobr::TWINCOBR_DRIVER_ID,
        family_name: "Toaplan Twin Cobra / Flying Shark / Gulf War II",
        create: twincobr::create_twincobr_driver,
    },
    DriverFactory {
        driver_id: twincobr::WARDNER_DRIVER_ID,
        family_name: "Toaplan Wardner / Pyros",
        create: twincobr::create_wardner_driver,
    },
];

/// Returns all registered Early Toaplan driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    DRIVERS
}

/// Returns all static ROM set descriptors for Early Toaplan boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    let mut out = Vec::with_capacity(
        slapfght_roms::ROM_SETS.len()
            + twincobr_roms::ROM_SETS.len()
            + wardner_roms::ROM_SETS.len(),
    );
    out.extend_from_slice(slapfght_roms::ROM_SETS);
    out.extend_from_slice(twincobr_roms::ROM_SETS);
    out.extend_from_slice(wardner_roms::ROM_SETS);
    out
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use cab_rom::{
        EmptyRomSource, LoadedRomSet, RomEntry, RomFlags, RomRegionDesc, RomSetDesc,
        build_stored_zip, load_rom_set,
    };
    use forge_state::StateIo;

    use super::*;
    use crate::{DriverConfig, FrameInput};

    fn synthetic_rom_set(base: &'static RomSetDesc) -> LoadedRomSet {
        // Build a minimal synthetic descriptor with crc32=0 matching every region of `base`.
        let mut zip_files: Vec<(String, Vec<u8>)> = Vec::new();
        for reg in base.regions {
            let mut buf = vec![reg.fill_byte; reg.total_size];
            if reg.name == "maincpu" && base.driver_id == twincobr::TWINCOBR_DRIVER_ID {
                buf[0..4].copy_from_slice(&0x0003_3FF0u32.to_be_bytes());
                buf[4..8].copy_from_slice(&0x0000_0100u32.to_be_bytes());
                buf[0x100] = 0x60;
                buf[0x101] = 0xFE;
            } else if reg.name == "maincpu" || reg.name == "audiocpu" {
                buf[0] = 0x18;
                buf[1] = 0xFE;
            } else if reg.name == "bmcu:mcu" && buf.len() >= 0x800 {
                buf[0x7FE] = 0x01;
                buf[0x7FF] = 0x00;
                buf[0x100] = 0x20;
                buf[0x101] = 0xFE;
            }
            zip_files.push((format!("{}.bin", reg.name.replace(':', "_")), buf));
        }

        let entries: Vec<RomEntry> = base
            .regions
            .iter()
            .zip(zip_files.iter())
            .map(|(reg, (name, _))| RomEntry {
                name: Box::leak(name.clone().into_boxed_str()),
                size: reg.total_size,
                crc32: 0,
                offset: 0,
                flags: RomFlags::NONE,
            })
            .collect();
        let leaked_entries: &'static [RomEntry] = Box::leak(entries.into_boxed_slice());

        let synth_regions: Vec<RomRegionDesc> = base
            .regions
            .iter()
            .enumerate()
            .map(|(i, reg)| RomRegionDesc {
                name: reg.name,
                total_size: reg.total_size,
                fill_byte: reg.fill_byte,
                entries: &leaked_entries[i..=i],
            })
            .collect();
        let synth_desc: &'static RomSetDesc = Box::leak(Box::new(RomSetDesc {
            regions: Box::leak(synth_regions.into_boxed_slice()),
            ..*base
        }));

        let file_refs: Vec<(&str, &[u8])> =
            zip_files.iter().map(|(n, b)| (n.as_str(), b.as_slice())).collect();
        let zip_bytes = build_stored_zip(&file_refs);
        load_rom_set(synth_desc, &zip_bytes, &EmptyRomSource).expect("synthetic rom set loads")
    }

    fn verify_savestate_roundtrip(desc: &'static RomSetDesc) {
        let loaded = synthetic_rom_set(desc);
        let cfg = DriverConfig::default();
        let factory =
            drivers().iter().find(|d| d.driver_id == desc.driver_id).expect("driver registered");

        let mut drv_a = (factory.create)(&loaded, &cfg).expect("driver a builds");
        let mut drv_b = (factory.create)(&loaded, &cfg).expect("driver b builds");
        let input = FrameInput::default();

        for _ in 0..3 {
            drv_a.step_frame(&input, true, true);
        }

        let mut save_io = StateIo::save();
        drv_a.state(&mut save_io);
        assert!(save_io.failed().is_none(), "save failed: {:?}", save_io.failed());
        let snap1 = save_io.into_bytes();

        let mut load_io = StateIo::load(snap1);
        drv_b.state(&mut load_io);
        assert!(load_io.failed().is_none(), "load failed: {:?}", load_io.failed());

        for _ in 0..3 {
            drv_a.step_frame(&input, true, true);
            drv_b.step_frame(&input, true, true);
        }

        assert_eq!(drv_a.video_frame().rgba, drv_b.video_frame().rgba);
        assert_eq!(drv_a.audio_samples(), drv_b.audio_samples());

        let mut io_a = StateIo::save();
        drv_a.state(&mut io_a);
        let mut io_b = StateIo::save();
        drv_b.state(&mut io_b);
        assert_eq!(io_a.into_bytes(), io_b.into_bytes());
    }

    #[test]
    fn early_manifests_are_unique_and_consistent() {
        let drvs = drivers();
        let drv_ids: HashSet<&str> = drvs.iter().map(|d| d.driver_id).collect();
        assert_eq!(drvs.len(), 3);
        assert_eq!(drv_ids.len(), 3);

        let sets = rom_sets();
        assert_eq!(sets.len(), 37);

        let mut seen = HashSet::new();
        let mut parents = 0usize;
        for s in &sets {
            assert!(seen.insert(s.shortname), "duplicate shortname '{}'", s.shortname);
            assert!(drv_ids.contains(s.driver_id), "unknown driver '{}'", s.driver_id);
            if s.parent.is_none() {
                parents += 1;
            }
        }
        assert_eq!(parents, 8);
        for s in &sets {
            if let Some(p) = s.parent {
                assert!(seen.contains(p), "clone '{}' missing parent '{}'", s.shortname, p);
            }
        }
    }

    #[test]
    fn tms320c10_basic_alu_and_io_roundtrip() {
        use tms32010::{Tms320c10, Tms320c10Bus};

        struct DummyBus {
            out0: u16,
            in1: u16,
        }
        impl Tms320c10Bus for DummyBus {
            fn io_read(&mut self, port: u8) -> u16 {
                if port == 1 { self.in1 } else { 0 }
            }
            fn io_write(&mut self, port: u8, value: u16) {
                if port == 0 {
                    self.out0 = value;
                }
            }
            fn bio_asserted(&self) -> bool {
                false
            }
        }

        // LACK 0x25; SACL 0x10; IN 0x11, PA1; ADD 0x11, 0; SACL 0x12; OUT 0x12, PA0
        let program: [u16; 6] = [0x7E25, 0x5010, 0x4111, 0x0011, 0x5012, 0x4812];
        let mut bytes = Vec::new();
        for w in program {
            bytes.extend_from_slice(&w.to_be_bytes());
        }
        let mut dsp = Tms320c10::new(&bytes);
        let mut bus = DummyBus { out0: 0, in1: 0x0010 };
        for _ in 0..6 {
            dsp.step(&mut bus);
        }
        assert_eq!(dsp.acc(), 0x35);
        assert_eq!(bus.out0, 0x35);
    }

    #[test]
    fn slapfght_synthetic_savestate_roundtrip() {
        verify_savestate_roundtrip(&slapfght_roms::ALCON);
        verify_savestate_roundtrip(&slapfght_roms::PERFRMAN);
    }

    #[test]
    fn twincobr_synthetic_savestate_roundtrip() {
        verify_savestate_roundtrip(&twincobr_roms::TWINCOBR);
        verify_savestate_roundtrip(&twincobr_roms::FSHARK);
    }

    #[test]
    fn wardner_synthetic_savestate_roundtrip() {
        verify_savestate_roundtrip(&wardner_roms::WARDNER);
    }
}
