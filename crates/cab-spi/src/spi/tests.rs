//! Boards with a program of a few instructions, and the sets' tables.

use std::collections::{BTreeMap, HashSet};

use cab_rom::{EmptyRomSource, LoadedRomSet, RomEntry, RomSetDesc, build_stored_zip, load_rom_set};
use forge_state::StateIo;

use super::{board, drivers, rom_sets};
use crate::{ArcadeDriver, ArcadePad, CpuMode, DriverConfig, FrameInput};

/// Counts vertical blanks in the doubleword at 2000h. Its handler and its wait are in RAM, where
/// `IRET` can go back to: in real mode the ROM is out of reach after the first far jump.
const PROGRAM: [u8; 52] = [
    0xfa, // CLI
    0x31, 0xc0, 0x8e, 0xd8, 0x8e, 0xd0, // DS = SS = 0
    0xbc, 0x00, 0x80, // MOV SP,8000h
    0xc7, 0x06, 0x80, 0x00, 0x00, 0x10, // vector 20h is 0000:1000
    0xc7, 0x06, 0x82, 0x00, 0x00, 0x00, //
    0xc7, 0x06, 0x00, 0x10, 0x66, 0xff, // INC DWORD [2000h]; IRET
    0xc7, 0x06, 0x02, 0x10, 0x06, 0x00, //
    0xc7, 0x06, 0x04, 0x10, 0x20, 0xcf, //
    0xc7, 0x06, 0x10, 0x10, 0xeb, 0xfe, // JMP to itself, in RAM
    0xfb, // STI
    0xea, 0x10, 0x10, 0x00, 0x00, // JMP 0000:1010
];

/// A set with the regions of `name`, one file each, and [`PROGRAM`].
fn board_like(name: &str) -> LoadedRomSet {
    let desc = rom_sets().into_iter().find(|s| s.shortname == name).expect("a set of this name");
    let mut files = Vec::new();
    let mut regions = Vec::new();
    for (n, region) in desc.regions.iter().enumerate() {
        let file: &'static str = Box::leak(format!("{n}.bin").into_boxed_str());
        let mut data = vec![0; region.total_size];
        if region.name == "maincpu" {
            let top = data.len();
            data[top - 0x1000..][..PROGRAM.len()].copy_from_slice(&PROGRAM);
            data[top - 16..][..3].copy_from_slice(&[0xe9, 0x0d, 0xf0]);
        }
        let entry =
            RomEntry { name: file, size: data.len(), crc32: 0, offset: 0, ..region.entries[0] };
        let entry = RomEntry { flags: cab_rom::RomFlags::NONE, ..entry };
        files.push((file, data));
        let mut region = *region;
        region.entries = Box::leak(Box::new([entry]));
        regions.push(region);
    }
    let desc: &'static RomSetDesc =
        Box::leak(Box::new(RomSetDesc { regions: regions.leak(), ..*desc }));
    let files: Vec<(&str, &[u8])> = files.iter().map(|(n, d)| (*n, d.as_slice())).collect();
    load_rom_set(desc, &build_stored_zip(&files), &EmptyRomSource).expect("the set loads")
}

fn start(set: &LoadedRomSet, cpu: CpuMode) -> Box<dyn ArcadeDriver> {
    board::create(set, &DriverConfig { cpu, ..DriverConfig::default() }).expect("the board starts")
}

fn save(driver: &mut dyn ArcadeDriver) -> Vec<u8> {
    let mut io = StateIo::save();
    driver.state(&mut io);
    io.into_bytes()
}

fn shape(driver: &mut dyn ArcadeDriver) -> u64 {
    let mut io = StateIo::probe();
    driver.state(&mut io);
    io.shape_hash()
}

fn blanks(driver: &mut dyn ArcadeDriver) -> u32 {
    let ram = driver.system_ram().expect("the board shows its RAM");
    u32::from_le_bytes(*ram[0x2000..].first_chunk().expect("inside the RAM"))
}

/// One set for each board.
const BOARDS: [&str; 5] = ["rdft", "rdfts", "rdft2us", "rfjets", "rdft22kc"];

#[test]
fn every_frame_after_the_first_interrupts_the_processor_once() {
    for name in BOARDS {
        let mut driver = start(&board_like(name), CpuMode::default());
        let input = FrameInput::default();
        driver.step_frame(&input, true, true);
        let first = blanks(&mut *driver);
        for _ in 0..10 {
            driver.step_frame(&input, false, false);
        }
        assert_eq!(blanks(&mut *driver), first + 10, "{name}");
    }
}

#[test]
fn a_loaded_state_goes_on_as_the_saved_board_did_with_and_without_the_idle_skip() {
    for name in BOARDS {
        let set = board_like(name);
        let mut one = start(&set, CpuMode::default());
        let mut input = FrameInput::default();
        for _ in 0..7 {
            one.step_frame(&input, true, true);
        }
        let saved = save(&mut *one);
        let mut two = start(&set, CpuMode::Plain);
        let mut io = StateIo::load(saved);
        two.state(&mut io);
        assert_eq!(io.failed(), None, "{name}");
        input.pads[0].0 |= ArcadePad::COIN | ArcadePad::BTN1;
        for _ in 0..5 {
            one.step_frame(&input, true, true);
            two.step_frame(&input, true, true);
            assert!(one.audio_samples() == two.audio_samples(), "{name}");
            assert!(one.video_frame().rgba == two.video_frame().rgba, "{name}");
        }
        assert!(one.system_ram() == two.system_ram(), "{name}");
    }
}

#[test]
fn the_layout_of_each_boards_state_is_that_of_version_1() {
    let shapes: BTreeMap<&str, u64> =
        BOARDS.map(|name| (name, shape(&mut *start(&board_like(name), CpuMode::default())))).into();
    assert_eq!(shapes, BTreeMap::from(SHAPES), "a changed layout needs a new version");
}

const SHAPES: [(&str, u64); 5] = [
    ("rdft", 12_719_340_267_322_355_561),
    ("rdfts", 15_648_169_882_713_927_809),
    ("rdft2us", 14_594_373_475_212_968_474),
    ("rfjets", 14_594_373_475_212_968_474),
    ("rdft22kc", 10_974_271_474_124_727_892),
];

#[test]
fn each_set_is_listed_once_with_a_driver_and_roms_that_fit_their_regions() {
    let known: HashSet<&str> = drivers().iter().map(|d| d.driver_id).collect();
    let mut names = HashSet::new();
    for set in rom_sets() {
        assert!(names.insert(set.shortname), "{} twice", set.shortname);
        assert!(known.contains(set.driver_id), "{}", set.shortname);
        for region in set.regions {
            for rom in region.entries {
                assert!(rom.offset < region.total_size, "{} {}", set.shortname, rom.name);
            }
        }
    }
    for set in rom_sets() {
        if let Some(parent) = set.parent {
            assert!(names.contains(parent), "{}'s parent", set.shortname);
        }
    }
}
