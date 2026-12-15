//! Shared Sega ROM region unpacking and per-set metadata types.
//!
//! `cab-rom` verifies every ROM file linearly with exact CRC-32 and byte-size
//! checks across split parent, clone, and BIOS archives. At driver startup,
//! [`unpack_set_roms`] reconstructs each logical memory region (`maincpu`,
//! `subcpu`, `soundcpu`, `tiles`, `sprites`, `gfx1`, `pcm`, `upd`, `mcu`,
//! `maincpu:key`, `floppy`, etc.) with exact MAME-compatible 16/32/64-bit
//! interleaving, word-swapping, `ROM_CONTINUE`, `ROM_RELOAD`, `ROM_IGNORE`,
//! `ROM_FILL`, and `ROM_COPY` semantics.

use std::collections::BTreeMap;

use cab_rom::LoadedRomSet;

/// Byte placement mode for one chunk read from a packed linear raw ROM region.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChunkMode {
    /// Contiguous byte copy.
    Linear,
    /// Interleave single bytes with stride 2 (`dst_off + i * 2`).
    Byte16,
    /// Copy 16-bit big-endian words contiguously.
    Word16,
    /// Copy 16-bit words with adjacent bytes swapped (`src[1], src[0]`).
    Word16Swap,
    /// Interleave single bytes with stride 4 (`dst_off + i * 4`).
    Byte32,
    /// Interleave single bytes with stride 8 (`dst_off + i * 8`).
    Byte64,
}

/// One reconstruction operation populating a logical Sega ROM region.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegionOp {
    /// Unpack `len` bytes from `raw[src_off..src_off + len]` into `dst` at `dst_off`.
    Chunk {
        /// Byte offset inside the packed linear raw region.
        src_off: u32,
        /// Destination byte offset inside the logical unpacked region.
        dst_off: u32,
        /// Number of source bytes to consume.
        len: u32,
        /// Placement / interleaving mode.
        mode: ChunkMode,
    },
    /// Fill `len` bytes at `dst_off` with `val`.
    Fill {
        /// Destination byte offset.
        dst_off: u32,
        /// Byte count to fill.
        len: u32,
        /// Fill byte value.
        val: u8,
    },
    /// Copy `len` bytes from another already-unpacked region `src_region`.
    Copy {
        /// Source region name.
        src_region: &'static str,
        /// Byte offset in the unpacked source region.
        src_off: u32,
        /// Destination byte offset in this region.
        dst_off: u32,
        /// Byte count to copy.
        len: u32,
    },
}

/// Logical unpacking recipe for one named ROM region.
#[derive(Clone, Copy, Debug)]
pub struct RegionLayout {
    /// Region identifier (for example `"maincpu"`, `"tiles"`, `"sprites"`).
    pub name: &'static str,
    /// Logical unpacked size in bytes.
    pub logical_size: u32,
    /// Initial pre-fill byte value before executing `ops`.
    pub fill_byte: u8,
    /// Ordered unpacking operations.
    pub ops: &'static [RegionOp],
}

/// Per-set collection of logical ROM region unpacking recipes.
#[derive(Clone, Copy, Debug)]
pub struct SetRomLayout {
    /// Shortname matching `RomSetDesc::shortname`.
    pub shortname: &'static str,
    /// All logical region recipes for this set.
    pub regions: &'static [RegionLayout],
}

/// Per-set MAME hardware configuration tags extracted from `GAME(...)` declarations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SegaGameMeta {
    /// Set shortname matching `RomSetDesc::shortname`.
    pub shortname: &'static str,
    /// MAME machine configuration name (for example `"system16b_fd1094"`).
    pub machine: &'static str,
    /// MAME input port table name (for example `"shinobi"`).
    pub input: &'static str,
    /// MAME driver init hook name (for example `"init_generic_5358"`).
    pub init: &'static str,
    /// Source MAME driver stem (for example `"segas16b"`).
    pub source_driver: &'static str,
}

/// Unpacks one logical region buffer from `raw` according to `layout`.
#[must_use]
pub fn unpack_region<'a, F>(layout: &RegionLayout, raw: &[u8], lookup_unpacked: F) -> Vec<u8>
where
    F: Fn(&str) -> Option<&'a [u8]>,
{
    let mut dst = vec![layout.fill_byte; layout.logical_size as usize];
    for op in layout.ops {
        match *op {
            RegionOp::Chunk { src_off, dst_off, len, mode } => {
                let s0 = src_off as usize;
                let n = (len as usize).min(raw.len().saturating_sub(s0));
                let src = &raw[s0..s0 + n];
                let d0 = dst_off as usize;
                match mode {
                    ChunkMode::Linear | ChunkMode::Word16 => {
                        let copy_n = n.min(dst.len().saturating_sub(d0));
                        dst[d0..d0 + copy_n].copy_from_slice(&src[..copy_n]);
                    }
                    ChunkMode::Word16Swap => {
                        let pairs = (n / 2).min(dst.len().saturating_sub(d0) / 2);
                        for i in 0..pairs {
                            dst[d0 + i * 2] = src[i * 2 + 1];
                            dst[d0 + i * 2 + 1] = src[i * 2];
                        }
                    }
                    ChunkMode::Byte16 => {
                        for (i, &b) in src.iter().enumerate() {
                            let pos = d0 + i * 2;
                            if pos < dst.len() {
                                dst[pos] = b;
                            }
                        }
                    }
                    ChunkMode::Byte32 => {
                        for (i, &b) in src.iter().enumerate() {
                            let pos = d0 + i * 4;
                            if pos < dst.len() {
                                dst[pos] = b;
                            }
                        }
                    }
                    ChunkMode::Byte64 => {
                        for (i, &b) in src.iter().enumerate() {
                            let pos = d0 + i * 8;
                            if pos < dst.len() {
                                dst[pos] = b;
                            }
                        }
                    }
                }
            }
            RegionOp::Fill { dst_off, len, val } => {
                let d0 = dst_off as usize;
                let end = d0.saturating_add(len as usize).min(dst.len());
                if d0 < end {
                    dst[d0..end].fill(val);
                }
            }
            RegionOp::Copy { src_region, src_off, dst_off, len } => {
                if let Some(src_buf) = lookup_unpacked(src_region) {
                    let s0 = src_off as usize;
                    let d0 = dst_off as usize;
                    let n = (len as usize)
                        .min(src_buf.len().saturating_sub(s0))
                        .min(dst.len().saturating_sub(d0));
                    if n > 0 {
                        dst[d0..d0 + n].copy_from_slice(&src_buf[s0..s0 + n]);
                    }
                }
            }
        }
    }
    dst
}

/// Unpacks all logical ROM regions for `rom_set` using `layout`.
///
/// If a region in `rom_set` has no explicit [`RegionLayout`] entry (for example
/// in synthetic unit tests), its raw bytes are copied directly.
#[must_use]
pub fn unpack_set_roms(
    rom_set: &LoadedRomSet,
    layout: Option<&SetRomLayout>,
) -> BTreeMap<String, Vec<u8>> {
    let mut unpacked: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    let Some(layout) = layout else {
        for (name, bytes) in rom_set.regions() {
            unpacked.insert(name.clone(), bytes.clone());
        }
        return unpacked;
    };

    // Pass 1: unpack all non-copy operations (and any copies whose source is already unpacked).
    for reg in layout.regions {
        let raw = rom_set.region(reg.name).unwrap_or(&[]);
        let buf = unpack_region(reg, raw, |src_name| unpacked.get(src_name).map(Vec::as_slice));
        unpacked.insert(reg.name.to_string(), buf);
    }

    // Pass 2: resolve any forward cross-region RegionOp::Copy references.
    for reg in layout.regions {
        if reg.ops.iter().any(|op| matches!(op, RegionOp::Copy { .. })) {
            let raw = rom_set.region(reg.name).unwrap_or(&[]);
            let buf = unpack_region(reg, raw, |src_name| unpacked.get(src_name).map(Vec::as_slice));
            unpacked.insert(reg.name.to_string(), buf);
        }
    }

    unpacked
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unpack_interleave_and_word_swap() {
        let raw = [0x11, 0x22, 0x33, 0x44, 0xAA, 0xBB, 0xCC, 0xDD];
        let layout = RegionLayout {
            name: "test",
            logical_size: 8,
            fill_byte: 0,
            ops: &[
                RegionOp::Chunk { src_off: 0, dst_off: 0, len: 4, mode: ChunkMode::Byte16 },
                RegionOp::Chunk { src_off: 4, dst_off: 1, len: 4, mode: ChunkMode::Byte16 },
            ],
        };
        let out = unpack_region(&layout, &raw, |_| None);
        assert_eq!(out, [0x11, 0xAA, 0x22, 0xBB, 0x33, 0xCC, 0x44, 0xDD]);

        let swap_layout = RegionLayout {
            name: "swap",
            logical_size: 4,
            fill_byte: 0,
            ops: &[RegionOp::Chunk { src_off: 0, dst_off: 0, len: 4, mode: ChunkMode::Word16Swap }],
        };
        assert_eq!(unpack_region(&swap_layout, &raw, |_| None), [0x22, 0x11, 0x44, 0x33]);
    }
}
