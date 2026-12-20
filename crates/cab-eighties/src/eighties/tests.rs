//! What is true of every board here, shown on sets whose ROMs are made up.

use cab_rom::{LoadedRomSet, MemoryRomSource, RomSetDesc, build_stored_zip, load_rom_set};
use forge_state::StateIo;

use crate::registry::create_driver;
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput};

/// `desc` with every ROM made up of bytes that repeat late.
fn made_up(desc: &RomSetDesc) -> LoadedRomSet {
    let mut desc = *desc;
    let regions: Vec<_> = desc
        .regions
        .iter()
        .map(|r| {
            let mut entries = r.entries.to_vec();
            for e in &mut entries {
                e.crc32 = 0;
            }
            cab_rom::RomRegionDesc { entries: Box::leak(entries.into_boxed_slice()), ..*r }
        })
        .collect();
    desc.regions = Box::leak(regions.into_boxed_slice());
    let desc: &'static RomSetDesc = Box::leak(Box::new(desc));
    let mut files: Vec<(&str, Vec<u8>)> = Vec::new();
    for e in desc.regions.iter().flat_map(|r| r.entries) {
        if files.iter().all(|(name, _)| *name != e.name) {
            let salt = e.name.len() + e.offset / 7;
            files.push((e.name, (0..e.size).map(|i| (i * 31 + i / 251 + salt) as u8).collect()));
        }
    }
    let files: Vec<(&str, &[u8])> = files.iter().map(|(n, b)| (*n, &b[..])).collect();
    let zip = build_stored_zip(&files);
    load_rom_set(desc, &zip, &MemoryRomSource::default()).unwrap_or_else(|e| panic!("{e}"))
}

fn start(set: &LoadedRomSet) -> Box<dyn ArcadeDriver> {
    create_driver(set, &DriverConfig::default()).unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn a_saved_board_goes_on_the_same() {
    for desc in crate::eighties::rom_sets() {
        let set = made_up(desc);
        let name = desc.shortname;
        let mut a = start(&set);
        let mut input = FrameInput::default();
        for k in 0..12 {
            input.pads[0] = ArcadePad(if k % 5 == 0 { ArcadePad::COIN } else { ArcadePad::LEFT });
            a.step_frame(&input, true, true);
        }
        let mut io = StateIo::save();
        a.state(&mut io);
        let bytes = io.into_bytes();
        let mut b = start(&set);
        let mut io = StateIo::load(bytes);
        b.state(&mut io);
        assert_eq!(io.failed(), None, "{name}");
        for _ in 0..6 {
            a.step_frame(&input, true, true);
            b.step_frame(&input, true, true);
            assert_eq!(a.system_ram(), b.system_ram(), "{name}: RAM");
            assert!(a.video_frame().rgba == b.video_frame().rgba, "{name}: picture");
            assert!(a.audio_samples() == b.audio_samples(), "{name}: sound");
        }
    }
}

#[test]
fn a_picture_is_as_large_as_its_set_says_and_the_sound_as_long_as_its_frame() {
    for desc in crate::eighties::rom_sets() {
        let mut a = start(&made_up(desc));
        let mut samples = 0;
        for _ in 0..60 {
            a.step_frame(&FrameInput::default(), true, true);
            samples += a.audio_samples().len() / 2;
        }
        let (v, s) = (a.video_frame(), &desc.screen);
        assert_eq!((v.width, v.height), (s.width, s.height), "{}", desc.shortname);
        assert_eq!(v.rgba.len(), (s.width * s.height * 4) as usize);
        let due = 60.0 * 44_100.0 / s.refresh_hz;
        assert!((samples as f64 - due).abs() < 2.0, "{}: {samples} of {due}", desc.shortname);
    }
}
