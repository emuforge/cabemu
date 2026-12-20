//! What the tables of sets share.

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, ScreenSpec};

/// The picture's size on a 4:3 screen: a full HD screen's height.
pub const WIDTH: usize = 1440;
/// Pixels down.
pub const HEIGHT: usize = 1080;

/// A horizontal screen.
pub const fn wide(refresh_hz: f64) -> ScreenSpec {
    ScreenSpec {
        width: WIDTH as u32,
        height: HEIGHT as u32,
        refresh_hz,
        orientation: Orientation::Horizontal,
    }
}

/// A tube on its side.
pub const fn tall(refresh_hz: f64) -> ScreenSpec {
    ScreenSpec {
        width: HEIGHT as u32,
        height: HEIGHT as u32 * 3 / 4,
        refresh_hz,
        orientation: Orientation::Rotate270,
    }
}

/// A ROM.
pub const fn rom(name: &'static str, size: usize, crc32: u32, offset: usize) -> RomEntry {
    RomEntry { name, size, crc32, offset, flags: RomFlags::NONE }
}

/// A ROM whose bytes go into every other place.
pub const fn even(name: &'static str, size: usize, crc32: u32, offset: usize) -> RomEntry {
    RomEntry { name, size, crc32, offset, flags: RomFlags::SKIP_1 }
}

/// A PROM that nothing here reads.
pub const fn unread(name: &'static str, size: usize, crc32: u32, offset: usize) -> RomEntry {
    RomEntry { name, size, crc32, offset, flags: RomFlags::OPTIONAL }
}

/// A region filled with zeros where no ROM is.
pub const fn region(
    name: &'static str,
    total_size: usize,
    entries: &'static [RomEntry],
) -> RomRegionDesc {
    RomRegionDesc { name, total_size, fill_byte: 0, entries }
}
