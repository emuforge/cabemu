//! Every set's board with a made-up program: it runs, and a savestate brings it back.

use cab_rom::{
    EmptyRomSource, LoadedRomSet, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, build_stored_zip,
    load_rom_set,
};
use forge_state::StateIo;

use super::{drivers, rom_sets};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput};

/// Counts, and writes the count below the stack and into the memory at `A0`.
fn program(colours: u32) -> [u16; 14] {
    [
        0x41F9,
        (colours >> 16) as u16,
        colours as u16, // lea colours,a0
        0x5240,         // addq.w #1,d0
        0x3F00,         // move.w d0,-(a7)
        0x544F,         // addq.w #2,a7
        0x3200,         // move.w d0,d1
        0x0241,
        0x07FE, // andi.w #$7fe,d1
        0x3180,
        0x1000, // move.w d0,(a0,d1.w)
        0x60EE, // bra to the addq
        0x4E71,
        0x4E71,
    ]
}

/// The top of the stack and the colour RAM of a 68000 or 68020 board.
fn places(driver: &str) -> Option<(u32, u32)> {
    Some(match driver {
        "fuukifg2" | "fuukifg3" => (0x41_0000, 0x70_0000),
        "rungun" => (0x3A_0000, 0x30_0000),
        "prmrsocr" => (0x10_4000, 0x10_8000),
        "mcatadv" => (0x11_0000, 0x60_0000),
        "unico" => (0xFF_FFFE, 0x94_0000),
        "silkroad" => (0xFF_FFFE, 0x60_0000),
        "drgnmst" => (0xFF_FFFE, 0x90_0000),
        "suna16" => (0x20_4000, 0x40_0000),
        "shangha3" => (0x31_0000, 0x10_0000),
        "gunbustr" => (0x22_0000, 0x90_0000),
        "slapshot" => (0x51_0000, 0x90_0000),
        _ => return None,
    })
}

/// A set with `desc`'s regions: the program above, idle sound processors and noise.
fn made_up(desc: &'static RomSetDesc) -> LoadedRomSet {
    let mut noise = 0x1234_5678u32;
    let mut files = Vec::new();
    let mut regions = Vec::new();
    for (n, region) in desc.regions.iter().enumerate() {
        let mut data = vec![0u8; region.total_size.min(0x1_0000)];
        for byte in &mut data {
            noise = noise.wrapping_mul(0x0019_660D).wrapping_add(0x3C6E_F35F);
            *byte = (noise >> 24) as u8;
        }
        match (region.name, places(desc.driver_id)) {
            ("maincpu", Some((stack, colours))) => {
                data.fill(0);
                data[..4].copy_from_slice(&stack.to_be_bytes());
                data[4..8].copy_from_slice(&0x100u32.to_be_bytes());
                let words = data[0x100..].as_chunks_mut::<2>().0.iter_mut();
                for (to, word) in words.zip(program(colours)) {
                    *to = word.to_be_bytes();
                }
            }
            ("audiocpu" | "soundcpu", _) => data[..2].copy_from_slice(&[0x18, 0xFE]),
            _ => {}
        }
        let name: &'static str = Box::leak(format!("r{n}.bin").into_boxed_str());
        let entry = RomEntry { name, size: data.len(), crc32: 0, offset: 0, flags: RomFlags::NONE };
        regions.push(RomRegionDesc { entries: Box::leak(Box::new([entry])), ..*region });
        files.push((name, data));
    }
    let desc =
        Box::leak(Box::new(RomSetDesc { regions: Box::leak(regions.into_boxed_slice()), ..*desc }));
    let files: Vec<(&str, &[u8])> = files.iter().map(|(n, d)| (*n, d.as_slice())).collect();
    load_rom_set(desc, &build_stored_zip(&files), &EmptyRomSource).expect("a made-up set loads")
}

fn save(driver: &mut dyn ArcadeDriver) -> Vec<u8> {
    let mut io = StateIo::save();
    driver.state(&mut io);
    assert!(io.failed().is_none());
    io.into_bytes()
}

/// A number for a layout's whole description, which changes with any part of it (FNV-1a).
fn print_of(shape: &str) -> u32 {
    shape.bytes().fold(0x811C_9DC5, |h, b| (h ^ u32::from(b)).wrapping_mul(0x0100_0193))
}

#[test]
fn each_board_saves_the_layout_that_its_version_says() {
    let mut other = String::new();
    for (name, print) in LAYOUTS {
        let desc = rom_sets().into_iter().find(|d| d.shortname == *name).expect("a set");
        let factory = drivers().iter().find(|d| d.driver_id == desc.driver_id).expect("a driver");
        let mut board = (factory.create)(&made_up(desc), &DriverConfig::default()).expect("starts");
        let mut probe = StateIo::probe();
        board.state(&mut probe);
        let now = print_of(probe.shape());
        if now != *print {
            other += &format!("(\"{name}\", 0x{now:08X}) ");
        }
    }
    assert!(other.is_empty(), "these save something else, so raise their version: {other}");
    for driver in drivers() {
        let tested = rom_sets()
            .iter()
            .any(|d| d.driver_id == driver.driver_id && LAYOUTS.iter().any(|l| l.0 == d.shortname));
        assert!(tested, "{} has no layout here", driver.driver_id);
    }
}

/// A set of each board and the number of its savestate's layout.
const LAYOUTS: &[(&str, u32)] = &[
    ("btoads", 0x693B_502B),
    ("asurabld", 0x4B0D_0818),
    ("gogomile", 0x3F2C_8A35),
    ("rungun", 0xF3A1_E881),
    ("prmrsocr", 0x4F0E_49C8),
    ("exterm", 0x5AE0_E680),
    ("mcatadv", 0xDC55_13A9),
    ("nost", 0xDC55_13A9),
    ("burglarx", 0x71E2_C22A),
    ("zeropnt", 0x71E2_C22A),
    ("silkroad", 0x466C_849B),
    ("drgnmst", 0x9136_F18A),
    ("mastfury", 0xD33B_E83E),
    ("bssoccer", 0x2AFE_FF5A),
    ("uballoon", 0x919E_8DE6),
    ("bestbest", 0x80DF_2459),
    ("shangha3", 0xE938_2C85),
    ("heberpop", 0x91F5_CBF0),
    ("blocken", 0x91F5_CBF0),
    ("aquarium", 0x9DF9_214F),
    ("hrdtimes", 0x2497_890E),
    ("wbeachvl", 0x2497_890E),
    ("policetr", 0x1431_CEBA),
    ("sshooter", 0x1431_CEBA),
    ("stlforce", 0x16FE_5A44),
    ("twinbrat", 0x16FE_5A44),
    ("silvmil", 0x31D9_B49B),
    ("sslam", 0x961E_A415),
    ("jchan", 0xA4D0_0A9D),
    ("jchan2", 0xA4D0_0A9D),
    ("gcpinbal", 0x6336_2287),
    ("pwrflip", 0x6336_2287),
    ("battlera", 0xDB35_3C70),
    ("cbasebal", 0xEC18_2FF4),
    ("gunbustr", 0x678E_8DA2),
    ("slapshot", 0x18FB_F449),
    ("opwolf3", 0x18FB_F449),
    ("rungund", 0xB0E3_B496),
];

#[test]
fn every_board_goes_on_from_its_savestate_as_if_it_had_not_stopped() {
    let mut input = FrameInput::default();
    input.pads[0] = ArcadePad(ArcadePad::RIGHT | ArcadePad::BTN1);
    for desc in rom_sets() {
        let set = made_up(desc);
        let factory = drivers().iter().find(|d| d.driver_id == desc.driver_id).expect("a driver");
        let new = || (factory.create)(&set, &DriverConfig::default()).expect("the board starts");
        let mut first = new();
        for _ in 0..3 {
            first.step_frame(&input, true, true);
        }
        let saved = save(&mut *first);
        let mut second = new();
        let mut io = StateIo::load(saved.clone());
        second.state(&mut io);
        assert!(io.failed().is_none(), "{}: {:?}", desc.shortname, io.failed());
        assert!(save(&mut *second) == saved, "{}: something is not loaded", desc.shortname);
        for _ in 0..2 {
            first.step_frame(&input, true, true);
            second.step_frame(&input, true, true);
        }
        assert!(
            first.video_frame().rgba == second.video_frame().rgba
                && first.audio_samples() == second.audio_samples()
                && save(&mut *first) == save(&mut *second),
            "{}: it goes on in another way",
            desc.shortname
        );
        let mut io = StateIo::load(saved[..saved.len() / 2].to_vec());
        second.state(&mut io);
        assert!(io.failed().is_some(), "{}: half a savestate loads", desc.shortname);
    }
}
