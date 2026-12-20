//! Each board put together from ROMs of zeros: what it saves, and that it goes on from it.

use cab_board::{ArcadeDriver, DriverConfig, FrameInput};
use cab_rom::{EmptyRomSource, LoadedRomSet, RomSetDesc, build_stored_zip, load_rom_set};
use forge_state::StateIo;

/// `desc` with every file zeros.
fn blank(desc: &'static RomSetDesc) -> LoadedRomSet {
    let entries = desc.regions.iter().flat_map(|r| r.entries);
    let files: Vec<(&str, Vec<u8>)> = entries.map(|e| (e.name, vec![0; e.size])).collect();
    let files: Vec<(&str, &[u8])> = files.iter().map(|(n, d)| (*n, d.as_slice())).collect();
    load_rom_set(desc, &build_stored_zip(&files), &EmptyRomSource).expect("the set loads")
}

fn board(name: &str) -> Box<dyn ArcadeDriver> {
    let desc = super::rom_sets().into_iter().find(|s| s.shortname == name).expect("a set");
    let driver = super::drivers().iter().find(|d| d.driver_id == desc.driver_id).expect("a board");
    (driver.create)(&blank(desc), &DriverConfig::default()).expect("the board is put together")
}

/// A number for a layout's whole description, which changes with any part of it (FNV-1a).
fn print_of(shape: &str) -> u32 {
    shape.bytes().fold(0x811C_9DC5, |h, b| (h ^ u32::from(b)).wrapping_mul(0x0100_0193))
}

#[test]
fn each_board_saves_this_layout_and_goes_on_from_it() {
    for (name, section, print) in [
        ("captaven", "CAVN", 0xB24C_B445),
        ("fghthist", "FGHH", 0x0042_0778),
        ("nslasher", "FGHH", 0x474F_B1F3),
        ("tattass", "FGHH", 0xC41C_ACEA),
        ("osman", "D156", 0x77FD_522B),
        ("hvysmsh", "D156", 0x3DAF_76FA),
        ("wcvol95", "D156", 0xE918_FBA0),
        ("backfire", "BKFR", 0xF357_C09D),
        ("dragngun", "DRGN", 0xC480_F318),
        ("lockload", "DRGN", 0xF7C4_E5D1),
        ("avengrgs", "DMLC", 0x3705_D585),
        ("hoops96", "DMLC", 0x5ACD_CDF2),
    ] {
        let input = FrameInput::default();
        let mut board = board(name);
        let mut probe = StateIo::probe();
        board.state(&mut probe);
        let shape = probe.shape();
        assert!(shape.starts_with(&format!("{section}v1")), "{name}: {shape:.40}");
        assert_eq!(print_of(shape), print, "{name} saves something else: raise the version");

        let frames = |board: &mut dyn ArcadeDriver| {
            board.step_frame(&input, true, true);
            board.step_frame(&input, true, true);
            let mut io = StateIo::save();
            board.state(&mut io);
            let sound = board.audio_samples().to_vec();
            (board.video_frame().rgba.to_vec(), sound, io.into_bytes())
        };
        let (_, _, saved) = frames(&mut *board);
        let went_on = frames(&mut *board);
        let mut io = StateIo::load(saved);
        board.state(&mut io);
        assert_eq!(io.failed(), None, "{name}");
        assert!(frames(&mut *board) == went_on, "{name} goes on otherwise");
    }
}
