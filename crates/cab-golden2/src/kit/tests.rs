//! What holds for every set of the crate: none needs a game file, as the ROMs are noise.

use std::collections::HashSet;

use cab_rom::{
    EmptyRomSource, LoadedRomSet, RomEntry, RomRegionDesc, RomSetDesc, build_stored_zip,
    load_rom_set,
};
use forge_state::StateIo;

use crate::golden2::rom_sets;
use crate::registry::create_driver;
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput};

/// A xorshift of 32 bits.
fn next(seed: &mut u32) -> u32 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 17;
    *seed ^= *seed << 5;
    *seed
}

/// `desc` with noise in all its ROMs.
fn noise(desc: &'static RomSetDesc, mut seed: u32) -> LoadedRomSet {
    let mut names = HashSet::new();
    let mut files = Vec::new();
    let mut regions = Vec::new();
    for r in desc.regions {
        let mut entries = Vec::new();
        for e in r.entries {
            if names.insert(e.name) {
                let bytes: Vec<u8> = (0..e.size).map(|_| next(&mut seed) as u8).collect();
                files.push((e.name, bytes));
            }
            entries.push(RomEntry { crc32: 0, ..*e });
        }
        regions.push(RomRegionDesc { entries: Box::leak(entries.into_boxed_slice()), ..*r });
    }
    let desc: &'static RomSetDesc =
        Box::leak(Box::new(RomSetDesc { regions: Box::leak(regions.into_boxed_slice()), ..*desc }));
    let files: Vec<(&str, &[u8])> = files.iter().map(|(n, b)| (*n, b.as_slice())).collect();
    load_rom_set(desc, &build_stored_zip(&files), &EmptyRomSource).unwrap()
}

fn input(seed: &mut u32) -> FrameInput {
    let mut i = FrameInput::default();
    for p in 0..2 {
        i.pads[p] = ArcadePad(next(seed) as u16 & 0x0FFF);
        i.axes[p] = std::array::from_fn(|_| next(seed) as i16);
    }
    i.pointer.dx = (next(seed) % 100) as f32 / 100.0 - 0.5;
    i.pointer.dy = (next(seed) % 100) as f32 / 100.0 - 0.5;
    i
}

/// A board that ran noise for some frames, the state it saved there, and what came after.
fn after(g: &mut dyn ArcadeDriver, seed: &mut u32) -> Vec<(Vec<u8>, Vec<i16>, Vec<u8>)> {
    (0..20)
        .map(|_| {
            g.step_frame(&input(seed), true, true);
            let ram = g.system_ram().map(|r| r.to_vec()).unwrap_or_default();
            (g.video_frame().rgba.to_vec(), g.audio_samples().to_vec(), ram)
        })
        .collect()
}

#[test]
fn every_set_names_a_driver_here_and_appears_once() {
    let mut seen = HashSet::new();
    for s in rom_sets() {
        assert!(seen.insert(s.shortname), "{} twice", s.shortname);
        assert!(crate::golden2::drivers().iter().any(|d| d.driver_id == s.driver_id));
    }
}

#[test]
fn every_board_survives_noise_for_a_program_and_goes_on_the_same_from_a_savestate() {
    for desc in rom_sets() {
        for round in 1..=3u32 {
            let set = noise(desc, round.wrapping_mul(0x9E37_79B1) | 1);
            let config = DriverConfig::default();
            let mut a = create_driver(&set, &config).unwrap();
            let mut seed = 0x1234_5678;
            let _ = after(&mut *a, &mut seed);
            let mut io = StateIo::save();
            a.state(&mut io);
            assert_eq!(io.failed(), None, "{}", desc.shortname);
            let saved = io.into_bytes();
            let mut b = create_driver(&set, &config).unwrap();
            let mut io = StateIo::load(saved);
            b.state(&mut io);
            assert_eq!(io.failed(), None, "{}", desc.shortname);
            let mut again = seed;
            let one = after(&mut *a, &mut seed);
            let two = after(&mut *b, &mut again);
            for (n, (x, y)) in one.iter().zip(&two).enumerate() {
                assert!(x.2 == y.2, "{} round {round}: RAM in frame {n}", desc.shortname);
                assert!(x.0 == y.0, "{} round {round}: picture {n}", desc.shortname);
                assert!(x.1 == y.1, "{} round {round}: sound {n}", desc.shortname);
            }
        }
    }
}
