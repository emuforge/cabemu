//! Tests of whole boards. They need no game's files: their ROMs are all no-operations.

use cab_board::{ArcadeDriver, DriverConfig, FrameInput};
use cab_rom::{EmptyRomSource, RomEntry, RomFlags, RomRegionDesc, RomSetDesc};
use cab_rom::{build_stored_zip, load_rom_set};
use forge_state::StateIo;

use super::{DRIVERS, roms};

/// One set of each board, with the fingerprint of what its savestate holds.
const BOARDS: [(&str, u64); 12] = [
    ("asteroid", 0xE3EB_C0F3_AD41_71B9),
    ("astdelux", 0x48D9_9FC7_3F2F_396B),
    ("llander", 0x4CDC_D1FB_325F_D715),
    ("tempest", 0x2E1A_402C_E0C3_74C4),
    ("bzone", 0xC967_52DB_CC3C_3672),
    ("redbaron", 0x9A62_8AA5_CD86_38E3),
    ("bwidow", 0xB6A7_73A1_6F7A_3DA0),
    ("gravitar", 0xB6A7_73A1_6F7A_3DA0),
    ("spacduel", 0xB6A7_73A1_6F7A_3DA0),
    ("mhavoc", 0x928C_0819_A48C_F91F),
    ("starwars", 0xB6F7_6A1E_1DD6_63A3),
    ("esb", 0x5A7E_1E25_C5CF_5DB0),
];

fn board(name: &str) -> Box<dyn ArcadeDriver> {
    let desc = roms::SETS.iter().copied().find(|s| s.shortname == name).expect("a set");
    let nop = if desc.driver_id == super::starwars::DRIVER_ID { 0x12 } else { 0xEA };
    let mut files = Vec::new();
    let regions: Vec<_> = desc
        .regions
        .iter()
        .map(|r| {
            let size = r.total_size;
            files.push((r.name, vec![nop; size]));
            let file = RomEntry { name: r.name, size, crc32: 0, offset: 0, flags: RomFlags::NONE };
            RomRegionDesc { entries: Box::leak(Box::new([file])), ..*r }
        })
        .collect();
    let desc = Box::leak(Box::new(RomSetDesc { regions: regions.leak(), ..*desc }));
    let files: Vec<_> = files.iter().map(|(n, d)| (*n, d.as_slice())).collect();
    let set = load_rom_set(desc, &build_stored_zip(&files), &EmptyRomSource).expect("the set");
    let driver = DRIVERS.iter().find(|d| d.driver_id == desc.driver_id).expect("a driver");
    (driver.create)(&set, &DriverConfig::default()).expect("a board")
}

#[test]
fn a_loaded_board_goes_on_as_the_saved_one_does() {
    for (name, _) in BOARDS {
        let mut a = board(name);
        let input = FrameInput::default();
        for _ in 0..5 {
            a.step_frame(&input, true, true);
        }
        let mut io = StateIo::save();
        a.state(&mut io);
        let mut io = StateIo::load(io.into_bytes());
        let mut b = board(name);
        b.state(&mut io);
        assert!(io.failed().is_none(), "{name}");
        for _ in 0..5 {
            a.step_frame(&input, true, true);
            b.step_frame(&input, true, true);
            assert!(a.audio_samples() == b.audio_samples(), "{name}");
        }
        assert!(a.video_frame().rgba == b.video_frame().rgba, "{name}");
        assert!(a.system_ram() == b.system_ram(), "{name}");
    }
}

#[test]
fn the_savestate_layouts_are_those_of_their_versions() {
    let now = BOARDS.map(|(name, _)| {
        let mut probe = StateIo::probe();
        board(name).state(&mut probe);
        (name, probe.shape_hash())
    });
    assert_eq!(now, BOARDS, "a changed layout needs a new version");
}
