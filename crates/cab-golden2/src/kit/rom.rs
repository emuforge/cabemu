//! Short names for the ROM tables.

use cab_rom::{RomEntry, RomFlags, RomRegionDesc};

/// A ROM at `offset`.
pub const fn rom(name: &'static str, offset: usize, size: usize, crc32: u32) -> RomEntry {
    RomEntry { name, size, crc32, offset, flags: RomFlags::NONE }
}

/// A ROM that the emulation does not need.
pub const fn extra(name: &'static str, offset: usize, size: usize, crc32: u32) -> RomEntry {
    RomEntry { flags: RomFlags::OPTIONAL, ..rom(name, offset, size, crc32) }
}

/// A ROM that nobody has dumped.
pub const fn nodump(name: &'static str, offset: usize, size: usize, crc32: u32) -> RomEntry {
    RomEntry { flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL), ..rom(name, offset, size, crc32) }
}

/// A ROM with every second byte of a 16-bit bus.
pub const fn odd(name: &'static str, offset: usize, size: usize, crc32: u32) -> RomEntry {
    RomEntry { flags: RomFlags::SKIP_1, ..rom(name, offset, size, crc32) }
}

/// A region.
pub const fn region(
    name: &'static str,
    total_size: usize,
    fill_byte: u8,
    entries: &'static [RomEntry],
) -> RomRegionDesc {
    RomRegionDesc { name, total_size, fill_byte, entries }
}
