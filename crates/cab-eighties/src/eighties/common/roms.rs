//! Short forms for the ROM manifests.

pub use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, ScreenSpec};

/// A chip at `offset`.
#[must_use]
pub const fn rom(name: &'static str, offset: usize, size: usize, crc32: u32) -> RomEntry {
    RomEntry { name, size, crc32, offset, flags: RomFlags::NONE }
}

/// A region.
#[must_use]
pub const fn region(
    name: &'static str,
    total_size: usize,
    fill_byte: u8,
    entries: &'static [RomEntry],
) -> RomRegionDesc {
    RomRegionDesc { name, total_size, fill_byte, entries }
}

/// Where the halves of chips go whose address lines a board does not wire in order. The region
/// holds the chips one after another.
#[derive(Clone, Copy, Debug)]
pub struct Parts {
    /// The size of the result.
    pub size: usize,
    /// What unmapped addresses read.
    pub fill: u8,
    /// Each part: to, from, length.
    pub parts: &'static [(usize, usize, usize)],
}

impl Parts {
    /// The chips of `region` in their places.
    #[must_use]
    pub fn place(&self, region: &[u8]) -> Vec<u8> {
        let mut out = vec![self.fill; self.size];
        for &(to, from, n) in self.parts {
            let n = n.min(region.len().saturating_sub(from)).min(self.size.saturating_sub(to));
            out[to..to + n].copy_from_slice(&region[from..from + n]);
        }
        out
    }
}

/// `rom` in an array of `N` bytes; what it does not fill reads `$FF`.
#[must_use]
pub fn fixed<const N: usize>(rom: &[u8]) -> Box<[u8; N]> {
    let mut out = Box::new([0xFF; N]);
    let n = rom.len().min(N);
    out[..n].copy_from_slice(&rom[..n]);
    out
}

/// `value` with its bits in the order of `lines`, the highest first.
#[must_use]
pub fn wired(value: usize, lines: &[u32]) -> usize {
    lines.iter().fold(0, |out, line| out << 1 | value >> line & 1)
}
