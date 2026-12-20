//! How the ROM tables of these boards are written.

use cab_rom::{LoadedRomSet, RomEntry, RomFlags, RomRegionDesc};

/// One ROM: its name, size, CRC-32, place and flags.
pub const fn rom(
    name: &'static str,
    size: usize,
    crc32: u32,
    offset: usize,
    flags: RomFlags,
) -> RomEntry {
    RomEntry { name, size, crc32, offset, flags }
}

/// One region.
pub const fn region(
    name: &'static str,
    total_size: usize,
    fill_byte: u8,
    entries: &'static [RomEntry],
) -> RomRegionDesc {
    RomRegionDesc { name, total_size, fill_byte, entries }
}

/// The 68000's program as words, with the halves of some chips in their places: each of
/// `swapped` is the address of a pair of 32 KiB chips whose second halves come first.
///
/// # Errors
/// When the set has no program.
pub fn program(set: &LoadedRomSet, swapped: &[usize]) -> Result<Vec<u16>, String> {
    let rom = set.require_region("maincpu")?;
    let mut words: Vec<u16> =
        rom.as_chunks::<2>().0.iter().map(|b| u16::from_be_bytes(*b)).collect();
    for &at in swapped {
        let (a, b) = words[at / 2..at / 2 + 0x8000].split_at_mut(0x4000);
        a.swap_with_slice(b);
    }
    Ok(words)
}
