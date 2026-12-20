//! The cartridge's sample chips: where the processor reads them, and what the board's own update
//! writes from them into the sound flash.
//!
//! On the real board a newly fitted cartridge programs the flash on the main board for some minutes
//! ("update"), and every start after that finds it done: the flash then begins with the last
//! four bytes of the program, the region code first. Here the flash starts as that update leaves it.
//! The contents were worked out from what the update wrote and what the chips hold: each chip is
//! copied as it is, or unpacked (the byte pair encoding of Philip Gage, *A New Algorithm for Data
//! Compression*, The C Users Journal, February 1994, over differences between samples).

use cab_rom::LoadedRomSet;

/// Bytes of the flash.
const FLASH: usize = 2 << 20;
/// Where the second chip starts in the `sound01` region.
const SECOND: usize = 0x20_0000;

/// Where samples come from.
#[derive(Clone, Copy)]
enum Source {
    /// A chip copied as it is.
    Chip(usize),
    /// A packed chip.
    PackedChip(usize),
    /// Packed samples in the program ROM: blocks, and bytes unpacked.
    PackedProgram(usize, usize),
}

/// What the update writes, by the CRC-32 of the cartridge's first sample chip: each source, and
/// where it goes (`None`: after the one before).
fn layout(first_chip: u32) -> &'static [(Source, Option<usize>)] {
    use Source::{Chip, PackedChip, PackedProgram};
    match first_chip {
        // Senkyu, Battle Balls
        0x1d83_891c => &[(PackedChip(0), Some(4)), (PackedChip(1), None)],
        // Viper Phase 1
        0xe311_1b60 => &[(PackedChip(0), Some(4)), (PackedProgram(56, 343_143), None)],
        // Raiden Fighters: cartridges with two chips
        0x3125_3ad7 => &[(Chip(0), Some(0)), (Chip(1), Some(0x1a_13b6))],
        // Raiden Fighters 2
        0x2edc_30b5 => &[(Chip(0), Some(0)), (PackedChip(1), Some(0x17_c247))],
        // Raiden Fighters Jet
        0x8ee3_ff45 => &[(Chip(0), Some(0)), (PackedChip(1), Some(0x18_9dd5))],
        // Raiden Fighters: cartridges with one chip
        _ => &[(Chip(0), Some(0))],
    }
}

/// One block of pairs and packed data at `at`, unpacked onto `out` (to [`FLASH`] bytes at most);
/// where the next one starts.
fn block(data: &[u8], mut at: usize, last: &mut u8, out: &mut Vec<u8>) -> Option<usize> {
    let mut next = || {
        let byte = data.get(at).copied();
        at += 1;
        byte.map(usize::from)
    };
    // A code stands for itself or for two others.
    let mut pairs: [[u8; 2]; 256] = std::array::from_fn(|n| [n as u8, 0]);
    let mut code = 0;
    while code < 256 {
        let mut run = next()? + 1;
        if run > 128 {
            // Codes that stand for themselves, and then one entry.
            code += run - 128;
            run = 1;
        }
        if code == 256 {
            break;
        }
        for _ in 0..run {
            let left = next()? as u8;
            let pair = pairs.get_mut(code)?;
            if usize::from(left) != code {
                *pair = [left, next()? as u8];
            }
            code += 1;
        }
    }
    if code > 256 {
        return None;
    }
    let size = next()? << 8 | next()?;
    let mut stack = Vec::with_capacity(256);
    for &byte in data.get(at..at + size)? {
        stack.push(byte);
        while let Some(byte) = stack.pop() {
            let [left, right] = pairs[usize::from(byte)];
            if left == byte {
                *last = last.wrapping_add(byte);
                out.push(*last);
            } else if stack.len() < 256 && out.len() < FLASH {
                stack.extend([right, left]);
            } else {
                return None;
            }
        }
    }
    Some(at + size)
}

/// Unpacks samples: a count of blocks, then the blocks. `None` when it is not such data.
fn unpack(data: &[u8]) -> Option<Vec<u8>> {
    let blocks = u16::from_le_bytes(*data.first_chunk()?);
    let (mut at, mut last, mut out) = (2, 0, Vec::new());
    for _ in 0..blocks {
        at = block(data, at, &mut last, &mut out)?;
    }
    Some(out)
}

/// Finds packed samples of `blocks` blocks and `len` bytes in the program, whose versions have them
/// in different places.
fn find_packed(program: &[u8], blocks: usize, len: usize) -> Option<Vec<u8>> {
    let mark = (blocks as u16).to_le_bytes();
    (0..program.len().saturating_sub(2))
        .filter(|&at| program[at..at + 2] == mark)
        .filter_map(|at| unpack(&program[at..]))
        .find(|out| out.len() == len)
}

/// A cartridge's sample chips on the processor's bus, at A00000h.
pub struct SampleRom {
    data: Vec<u8>,
    /// The first chip is 16 bits wide; the others give one byte of each doubleword.
    wide: bool,
}

impl SampleRom {
    /// The chips of `set`, or nothing for a board without them.
    #[must_use]
    pub fn new(set: &LoadedRomSet) -> Self {
        let data = set.region("sound01").unwrap_or(&[]).to_vec();
        let first = set.desc.regions.iter().find(|r| r.name == "sound01");
        let wide = first.is_some_and(|r| r.entries[0].size == SECOND);
        Self { data, wide }
    }

    /// The byte at an offset into the chips' 10 MiB.
    #[must_use]
    pub fn read(&self, off: u32) -> u8 {
        let (bank, off) = (off >> 21, off as usize & 0x1f_ffff);
        let (word, lane) = (off >> 2, off & 3);
        let at = match (bank, self.wide) {
            (0 | 2, true) if lane < 2 => (bank as usize >> 1) * 0x10_0000 + word * 2 + lane,
            (0 | 2, false) if lane == 0 => (bank as usize >> 1) * 0x8_0000 + word,
            (4, _) if lane == 0 => SECOND + word,
            _ => return 0,
        };
        self.data.get(at).copied().unwrap_or(0)
    }
}

/// The flash as the board's update leaves it.
#[must_use]
pub fn updated_flash(set: &LoadedRomSet, program: &[u8]) -> Vec<u8> {
    let mut out = vec![0xff; FLASH];
    let Some(region) = set.desc.regions.iter().find(|r| r.name == "sound01") else { return out };
    let data = set.region("sound01").unwrap_or(&[]);
    let chip = |n: usize| {
        let size = region.entries.get(n).map_or(0, |e| e.size);
        data.get(n * SECOND..n * SECOND + size).unwrap_or(&[])
    };
    let mut at = 0;
    for &(source, place) in layout(region.entries[0].crc32) {
        let samples = match source {
            Source::Chip(n) => chip(n).to_vec(),
            Source::PackedChip(n) => unpack(chip(n)).unwrap_or_default(),
            Source::PackedProgram(blocks, len) => {
                find_packed(program, blocks, len).unwrap_or_default()
            }
        };
        at = place.unwrap_or(at);
        let n = samples.len().min(FLASH - at);
        out[at..at + n].copy_from_slice(&samples[..n]);
        at += n;
    }
    if let Some(mark) = program.last_chunk::<4>() {
        out[..4].copy_from_slice(mark);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pairs_unpack_to_running_sums() {
        // Code 128 is the pair 1, 2 and code 129 the pair 128, 128; all others are themselves.
        let mut data = vec![2, 0];
        let table = [0xff, 1, 2, 0, 128, 128, 0xfc, 255];
        for packed in [&[129u8, 3][..], &[128]] {
            data.extend(table);
            data.extend([0, packed.len() as u8]);
            data.extend(packed);
        }
        assert_eq!(unpack(&data), Some(vec![1, 3, 4, 6, 9, 10, 12]));
        assert_eq!(unpack(&data[..data.len() - 1]), None, "cut short");
    }

    #[test]
    fn narrow_and_wide_chips_sit_in_their_lanes() {
        let data: Vec<u8> = (0..0x28_0000u32).map(|n| (n >> 16) as u8 ^ n as u8).collect();
        let chip = |at: usize| data[at];
        let wide = SampleRom { data: data.clone(), wide: true };
        assert_eq!([0, 1, 2, 4].map(|n| wide.read(n)), [chip(0), chip(1), 0, chip(2)]);
        assert_eq!(wide.read(0x40_0000), chip(0x10_0000));
        assert_eq!(wide.read(0x80_0004), chip(0x20_0001));
        let narrow = SampleRom { data: data.clone(), wide: false };
        assert_eq!([0, 1, 4].map(|n| narrow.read(n)), [chip(0), 0, chip(1)]);
        assert_eq!(narrow.read(0x40_0000), chip(0x8_0000));
        assert_eq!((narrow.read(0x20_0000), narrow.read(0x60_0000)), (0, 0));
    }
}
