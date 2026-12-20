//! Tests of whole boards. They need no game's files: their ROMs are all zeros, which every processor
//! here runs through.

use cab_board::{ArcadeDriver, DriverConfig, FrameInput};
use cab_rom::{EmptyRomSource, RomEntry, RomFlags, RomRegionDesc, RomSetDesc};
use cab_rom::{build_stored_zip, load_rom_set};
use forge_state::StateIo;

use super::{drivers, rom_sets};

/// Sets whose boards differ, with the fingerprint of what each one's savestate holds.
const BOARDS: [(&str, u64); 28] = [
    ("elim2", 0xE63B_85DA_B775_DB65),
    ("elim4", 0xE63B_85DA_B775_DB65),
    ("spacfury", 0x47B5_0591_9E6A_359E),
    ("zektor", 0x8ADC_2EAE_893F_E338),
    ("tacscan", 0xD827_E671_9F59_888B),
    ("startrek", 0x6BEC_6184_3D83_2119),
    ("astrob", 0xEF45_9847_6160_3DC8),
    ("005", 0xDA3F_F1A6_181E_F58E),
    ("spaceod", 0xB0BE_2828_FF73_6B90),
    ("monsterb", 0xEF0F_D1D7_D5CD_04D4),
    ("pignewt", 0xD592_5DAD_053F_65FB),
    ("sindbadm", 0xABE0_B36D_D988_BBBA),
    ("starcas", 0x76B8_55B6_0895_8591),
    ("ripoff", 0x574D_2697_C616_3B46),
    ("armora", 0x3722_6AAE_081E_D392),
    ("tailg", 0x2A9D_F0A0_6B5E_C36A),
    ("spacewar", 0x27E9_11C6_698E_78F6),
    ("starhawk", 0x31DE_F873_1D24_75C6),
    ("warrior", 0x16EA_8D64_5272_1B26),
    ("solarq", 0x1A4B_E0A3_809B_A8CA),
    ("barrier", 0x5F41_E89B_957C_8386),
    ("sundance", 0xAD0E_490B_F802_81A9),
    ("speedfrk", 0x5052_9D0A_F2DA_EB2D),
    ("boxingb", 0xFA9A_B5F5_83A6_938E),
    ("wotw", 0x76B8_55B6_0895_8591),
    ("omegrace", 0xC644_4D92_C2E7_A2E1),
    ("aztarac", 0xF921_4915_9497_85E8),
    ("cchasm", 0xA4C1_035D_7899_5037),
];

fn board(name: &str) -> Box<dyn ArcadeDriver> {
    let desc = rom_sets().into_iter().find(|s| s.shortname == name).expect("a set");
    let mut files = Vec::new();
    let regions: Vec<_> = desc
        .regions
        .iter()
        .map(|r| {
            let size = r.total_size;
            files.push((r.name, vec![0; size]));
            let file = RomEntry { name: r.name, size, crc32: 0, offset: 0, flags: RomFlags::NONE };
            RomRegionDesc { entries: Box::leak(Box::new([file])), ..*r }
        })
        .collect();
    let desc = Box::leak(Box::new(RomSetDesc { regions: regions.leak(), ..*desc }));
    let files: Vec<_> = files.iter().map(|(n, d)| (*n, d.as_slice())).collect();
    let set = load_rom_set(desc, &build_stored_zip(&files), &EmptyRomSource).expect("the set");
    let driver = drivers().iter().find(|d| d.driver_id == desc.driver_id).expect("a driver");
    (driver.create)(&set, &DriverConfig::default()).expect("a board")
}

#[test]
fn a_loaded_board_goes_on_as_the_saved_one_does() {
    for (name, _) in BOARDS {
        let mut a = board(name);
        let mut input = FrameInput::default();
        for frame in 0..6 {
            // Something to keep in each part that the player moves.
            input.axes[0] = [frame * 4_000, 9_000, -9_000, 0];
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
fn a_reset_board_starts_as_a_new_one_does() {
    for (name, _) in BOARDS {
        let (mut a, mut b) = (board(name), board(name));
        let input = FrameInput::default();
        (0..4).for_each(|_| a.step_frame(&input, true, true));
        a.reset();
        for _ in 0..4 {
            a.step_frame(&input, true, true);
            b.step_frame(&input, true, true);
            assert!(a.audio_samples() == b.audio_samples(), "{name}");
        }
        assert!(a.system_ram() == b.system_ram(), "{name}");
    }
}

#[test]
fn every_game_says_how_it_is_played() {
    for set in rom_sets() {
        assert!(board(set.shortname).control_hints().len() >= 2, "{}", set.shortname);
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
