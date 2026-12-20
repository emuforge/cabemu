//! How the ROM tables of these boards are written.

use cab_rom::{LoadedRomSet, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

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

/// Copies `len` bytes from one place of `data` to another, for each of `copies`
/// (`(from, to, len)`): chips that are seen at more than one address.
pub fn repeat(data: &mut [u8], copies: &[(usize, usize, usize)]) {
    for &(from, to, len) in copies {
        data.copy_within(from..from + len, to);
    }
}

/// Puts 32 KiB pieces in their places: piece `i` of `rom` goes to place `order[i]`.
#[must_use]
pub fn scatter(rom: &[u8], order: &[u8]) -> Vec<u8> {
    const PIECE: usize = 0x8000;
    let mut out = vec![0; rom.len()];
    for (piece, &to) in rom.as_chunks::<PIECE>().0.iter().zip(order) {
        out[usize::from(to) * PIECE..][..PIECE].copy_from_slice(piece);
    }
    out
}

/// A set that is no clone and needs no BIOS, made by Atari Games.
pub struct Title {
    /// The set's name.
    pub shortname: &'static str,
    /// The game's.
    pub description: &'static str,
    /// The year.
    pub year: &'static str,
    /// Players.
    pub players: u8,
    /// Buttons for each.
    pub buttons: u8,
    /// Whether it reads the sticks themselves.
    pub analog: bool,
}

impl Title {
    /// The set's whole description.
    pub const fn on(
        self,
        driver_id: &'static str,
        screen: ScreenSpec,
        regions: &'static [RomRegionDesc],
    ) -> RomSetDesc {
        RomSetDesc {
            shortname: self.shortname,
            parent: None,
            bios: None,
            description: self.description,
            year: self.year,
            manufacturer: "Atari Games",
            driver_id,
            screen,
            players: self.players,
            buttons: self.buttons,
            uses_pointer: false,
            uses_analog: self.analog,
            regions,
        }
    }
}
