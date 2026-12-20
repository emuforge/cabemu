//! Short forms for ROM set tables.

use cab_rom::{
    LoadedRomSet, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec,
};

/// A ROM of `size` bytes at `offset` of its region.
#[must_use]
pub const fn rom(name: &'static str, size: usize, crc32: u32, offset: usize) -> RomEntry {
    RomEntry { name, size, crc32, offset, flags: RomFlags::NONE }
}

/// As [`rom`], for a part the board runs without here (a PAL, a timing PROM).
#[must_use]
pub const fn opt(name: &'static str, size: usize, crc32: u32, offset: usize) -> RomEntry {
    RomEntry { name, size, crc32, offset, flags: RomFlags::OPTIONAL }
}

/// As [`rom`], for a ROM on every other byte from `offset`.
#[must_use]
pub const fn half(name: &'static str, size: usize, crc32: u32, offset: usize) -> RomEntry {
    RomEntry { name, size, crc32, offset, flags: RomFlags::SKIP_1 }
}

/// A region filled with zeros where no ROM is.
#[must_use]
pub const fn region(
    name: &'static str,
    total_size: usize,
    entries: &'static [RomEntry],
) -> RomRegionDesc {
    RomRegionDesc { name, total_size, fill_byte: 0, entries }
}

/// A region filled with `FF` where no ROM is.
#[must_use]
pub const fn region_ff(
    name: &'static str,
    total_size: usize,
    entries: &'static [RomEntry],
) -> RomRegionDesc {
    RomRegionDesc { name, total_size, fill_byte: 0xFF, entries }
}

/// A screen of `width` by `height` visible pixels at `num / den` Hz.
#[must_use]
pub const fn screen(
    width: u32,
    height: u32,
    (num, den): (u64, u64),
    orientation: Orientation,
) -> ScreenSpec {
    ScreenSpec { width, height, refresh_hz: num as f64 / den as f64, orientation }
}

/// A region of a loaded set, which its manifest lists.
///
/// # Errors
/// When the set has no such region.
pub fn take(set: &LoadedRomSet, name: &str) -> Result<Vec<u8>, String> {
    set.region(name)
        .map(<[u8]>::to_vec)
        .ok_or_else(|| format!("set '{}' has no region '{name}'", set.desc.shortname))
}

/// The name of the one of the board's `sets` that `set` is or, for a revision that the catalogue
/// lists by its ROMs alone, is made from: what a board knows its games by.
#[must_use]
pub fn name_in(set: &LoadedRomSet, sets: &[&'static RomSetDesc]) -> &'static str {
    let own = set.desc.shortname;
    if sets.iter().any(|d| d.shortname == own) { own } else { set.desc.canonical_parent() }
}
