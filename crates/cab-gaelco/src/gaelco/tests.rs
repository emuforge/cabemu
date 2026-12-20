//! Every set's board with a made-up program: it runs, and a savestate brings it back.

use cab_rom::{
    EmptyRomSource, LoadedRomSet, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, build_stored_zip,
    load_rom_set,
};
use forge_state::StateIo;

use super::{drivers, rom_sets};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput};

/// Counts, and writes the count below the stack and into the colours.
const PROGRAM: [u16; 14] = [
    0x41F9, 0x0020, 0x0000, // lea $200000,a0
    0x5240, // addq.w #1,d0
    0x3F00, // move.w d0,-(a7)
    0x544F, // addq.w #2,a7
    0x3200, // move.w d0,d1
    0x0241, 0x07FE, // andi.w #$7fe,d1
    0x3180, 0x1000, // move.w d0,(a0,d1.w)
    0x60EE, // bra to the addq
    0x4E71, 0x4E71,
];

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
        match region.name {
            "maincpu" => {
                data.fill(0);
                let stack = if desc.driver_id == "esd16" { 0x0010_8000u32 } else { 0x00FE_F000 };
                data[..4].copy_from_slice(&stack.to_be_bytes());
                data[4..8].copy_from_slice(&0x100u32.to_be_bytes());
                for (to, word) in data[0x100..].as_chunks_mut::<2>().0.iter_mut().zip(PROGRAM) {
                    *to = word.to_be_bytes();
                }
            }
            "audiocpu" => data[..2].copy_from_slice(&[0x18, 0xFE]),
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
