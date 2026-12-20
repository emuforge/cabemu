//! Short forms for the ROM set tables.

use cab_rom::{LoadedRomSet, RomSetDesc};

/// One set: name, parent, title, year, maker, board, `[width, height, Hz, orientation]`, players,
/// buttons, whether it reads a pointer and analog controls, then each region's name, size, fill
/// and ROMs (name, size, CRC-32, offset, [`cab_rom::RomFlags`]).
macro_rules! romset {
    ($ident:ident, $name:literal, $parent:expr, $title:literal, $year:literal, $maker:literal,
     $driver:expr, [$w:literal, $h:literal, $hz:literal, $orient:ident], $players:literal,
     $buttons:literal, $pointer:literal, $analog:literal,
     { $($region:literal, $size:literal, $fill:literal,
        [$([$rom:literal, $len:literal, $crc:literal, $at:literal, $flags:ident])*];)* }) => {
        #[doc = $title]
        pub static $ident: cab_rom::RomSetDesc = cab_rom::RomSetDesc {
            shortname: $name,
            parent: $parent,
            bios: None,
            description: $title,
            year: $year,
            manufacturer: $maker,
            driver_id: $driver,
            screen: cab_rom::ScreenSpec {
                width: $w,
                height: $h,
                refresh_hz: $hz,
                orientation: cab_rom::Orientation::$orient,
            },
            players: $players,
            buttons: $buttons,
            uses_pointer: $pointer,
            uses_analog: $analog,
            regions: &[$(cab_rom::RomRegionDesc {
                name: $region,
                total_size: $size,
                fill_byte: $fill,
                entries: &[$(cab_rom::RomEntry {
                    name: $rom,
                    size: $len,
                    crc32: $crc,
                    offset: $at,
                    flags: cab_rom::RomFlags::$flags,
                }),*],
            }),*],
        };
    };
}
pub(super) use romset;

/// A region of a loaded set, which its manifest lists.
///
/// # Errors
/// When the set has no such region.
pub fn take(set: &LoadedRomSet, name: &str) -> Result<Vec<u8>, String> {
    set.region(name)
        .map(<[u8]>::to_vec)
        .ok_or_else(|| format!("set '{}' has no region '{name}'", set.desc.shortname))
}

/// A region of a loaded set as big-endian words.
///
/// # Errors
/// When the set has no such region.
pub fn words(set: &LoadedRomSet, name: &str) -> Result<Vec<u16>, String> {
    Ok(take(set, name)?.as_chunks::<2>().0.iter().map(|w| u16::from_be_bytes(*w)).collect())
}

/// The name of the one of the board's `sets` that `set` is or, for a revision that the catalogue
/// lists by its ROMs alone, is made from: what a board knows its games by.
#[must_use]
pub fn name_in(set: &LoadedRomSet, sets: &[&'static RomSetDesc]) -> &'static str {
    let own = set.desc.shortname;
    if sets.iter().any(|d| d.shortname == own) { own } else { set.desc.canonical_parent() }
}
