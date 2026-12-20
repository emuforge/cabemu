//! Universal, Valadon, UPL, Nihon System, Kyugo, Sun and SNK 6502 boards.

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

pub mod bagman;
mod bagman_roms;
pub mod docastle;
mod docastle_roms;
pub mod freekick;
mod freekick_roms;
pub mod jack;
mod jack_roms;
pub mod kyugo;
mod kyugo_roms;
pub mod ladybug;
mod ladybug_roms;
pub mod mrdo;
mod mrdo_roms;
pub mod ninjakd2;
mod ninjakd2_roms;
pub mod nova2001;
mod nova2001_roms;
pub mod route16;
mod route16_roms;
mod shared;
pub mod snk6502;
mod snk6502_roms;
mod snk6502_sound;
pub mod xxmissio;
mod xxmissio_roms;

static DRIVERS: &[DriverFactory] = &[
    mrdo::DRIVER,
    ladybug::DRIVER,
    docastle::DRIVER,
    snk6502::DRIVER,
    ninjakd2::DRIVER,
    kyugo::DRIVER,
    route16::DRIVER,
    freekick::DRIVER,
    jack::DRIVER,
    bagman::DRIVER,
    nova2001::DRIVER,
    xxmissio::DRIVER,
];

/// This family's board drivers.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    DRIVERS
}

/// This family's ROM sets.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    [
        mrdo::SETS,
        ladybug::SETS,
        docastle::SETS,
        snk6502::SETS,
        ninjakd2::SETS,
        kyugo::SETS,
        route16::SETS,
        freekick::SETS,
        jack::SETS,
        bagman::SETS,
        nova2001::SETS,
        xxmissio::SETS,
    ]
    .concat()
}

#[cfg(test)]
mod tests {
    use cab_rom::{
        EmptyRomSource, LoadedRomSet, RomEntry, RomRegionDesc, RomSetDesc, build_stored_zip,
        load_rom_set,
    };
    use forge_state::StateIo;

    use crate::registry::create_driver;
    use crate::{ArcadeDriver, DriverConfig, FrameInput};

    /// `desc` with ROMs of zeros, whose checksums are not looked at.
    fn blank(desc: &RomSetDesc) -> LoadedRomSet {
        let regions: Vec<RomRegionDesc> = desc
            .regions
            .iter()
            .map(|r| {
                let entries: Vec<RomEntry> =
                    r.entries.iter().map(|e| RomEntry { crc32: 0, ..*e }).collect();
                RomRegionDesc { entries: Box::leak(entries.into_boxed_slice()), ..*r }
            })
            .collect();
        let desc = Box::leak(Box::new(RomSetDesc {
            parent: None,
            regions: Box::leak(regions.into_boxed_slice()),
            ..*desc
        }));
        let files: Vec<(&str, Vec<u8>)> = desc
            .regions
            .iter()
            .flat_map(|r| r.entries)
            .map(|e| (e.name, vec![0; e.size]))
            .collect();
        let files: Vec<(&str, &[u8])> = files.iter().map(|(n, d)| (*n, &d[..])).collect();
        load_rom_set(desc, &build_stored_zip(&files), &EmptyRomSource).expect("blank ROMs load")
    }

    fn boards() -> impl Iterator<Item = (&'static str, Box<dyn ArcadeDriver>, LoadedRomSet)> {
        super::rom_sets().into_iter().map(|desc| {
            let set = blank(desc);
            let board = create_driver(&set, &DriverConfig::default()).expect(desc.shortname);
            (desc.shortname, board, set)
        })
    }

    fn step(board: &mut dyn ArcadeDriver) {
        board.step_frame(&FrameInput::default(), true, true);
    }

    #[test]
    fn every_board_goes_on_the_same_from_a_savestate() {
        for (name, mut board, set) in boards() {
            (0..5).for_each(|_| step(&mut *board));
            let mut io = StateIo::save_into(Vec::new());
            board.state(&mut io);
            let mut other = create_driver(&set, &DriverConfig::default()).expect(name);
            let mut load = StateIo::load(io.into_bytes());
            other.state(&mut load);
            for _ in 0..3 {
                step(&mut *board);
                step(&mut *other);
                assert_eq!(board.video_frame().rgba, other.video_frame().rgba, "{name}");
                assert_eq!(board.audio_samples(), other.audio_samples(), "{name}");
            }
        }
    }

    /// A change here needs a new section version.
    #[test]
    fn savestate_layouts_are_pinned() {
        let mut seen = String::new();
        for (name, mut board, _) in boards() {
            let mut io = StateIo::probe();
            board.state(&mut io);
            seen += &format!("{name} {:016x}\n", io.shape_hash());
        }
        assert_eq!(seen, include_str!("layouts.txt"));
    }
}
