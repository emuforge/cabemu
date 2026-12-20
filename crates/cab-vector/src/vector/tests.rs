//! Tests of whole boards. They need no game's files: their ROMs are all zeros, which every processor
//! here runs through.

use cab_board::{ArcadeDriver, DriverConfig, FrameInput};
use cab_rom::{EmptyRomSource, RomEntry, RomFlags, RomRegionDesc, RomSetDesc};
use cab_rom::{build_stored_zip, load_rom_set};
use forge_state::StateIo;

use super::{drivers, rom_sets};

/// Sets whose boards differ, with the fingerprint of what each one's savestate holds.
const BOARDS: [(&str, u64); 28] = [
    ("elim2", 0x7925_57AE_12B3_1D36),
    ("elim4", 0x7925_57AE_12B3_1D36),
    ("spacfury", 0xF4D4_6D5D_9F10_5B23),
    ("zektor", 0xE134_DB6F_5AC8_9B79),
    ("tacscan", 0xBA4C_BCEA_DA5A_0A00),
    ("startrek", 0x8E2C_38CC_6A2F_A694),
    ("astrob", 0x60A2_3B3F_B864_CB25),
    ("005", 0x3699_3EC3_C207_4849),
    ("spaceod", 0x0D4E_6668_ED78_95C7),
    ("monsterb", 0xA759_0C94_31DE_16C3),
    ("pignewt", 0x188E_FAE4_9563_6FC2),
    ("sindbadm", 0x8CCE_293D_B8BC_B2BD),
    ("starcas", 0xE536_7F59_AAC7_DE78),
    ("ripoff", 0xD8B9_4AE5_6C11_8FBC),
    ("armora", 0xB921_8481_7E4A_F3F9),
    ("tailg", 0xF057_7908_3A9F_5030),
    ("spacewar", 0x2AB8_88A8_607A_644D),
    ("starhawk", 0x07BC_A843_72D3_C624),
    ("warrior", 0xDD23_75EC_C544_CE7B),
    ("solarq", 0xF6F7_1901_34AC_C235),
    ("barrier", 0xD49E_A667_BCF8_2C6D),
    ("sundance", 0xCEED_C118_82A3_D670),
    ("speedfrk", 0xE72F_9CC0_CDCC_8FFB),
    ("boxingb", 0x7919_0802_A169_2C28),
    ("wotw", 0xE536_7F59_AAC7_DE78),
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
