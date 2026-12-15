//! MAME-compatible ROM region unpacking for Pre-CPS 16-bit Capcom and CPS-1 bootleg boards.
//!
//! `cab-rom` verifies every ROM chip linearly by exact CRC-32 and uncompressed file size across
//! split, merged, and non-merged parent/clone `.zip` archives. At driver startup,
//! [`unpack_region`] reconstructs each logical memory region with exact MAME semantics for
//! 16-bit/32-bit/64-bit interleaving, `ROM_CONTINUE`, `ROM_RELOAD`, `ROM_FILL`, `ROM_COPY`, and
//! `ROM_IGNORE`.

use cab_rom::LoadedRomSet;

/// Placement mode for one chunk read from a linearly packed raw ROM region.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChunkMode {
    /// Contiguous byte copy (`ROM_LOAD`, `ROM_LOAD16_WORD`).
    Linear,
    /// Copy 16-bit words with adjacent bytes swapped (`ROM_LOAD16_WORD_SWAP`).
    Word16Swap,
    /// Interleave bytes with stride 2 (`ROM_LOAD16_BYTE`, `dst + i * 2`).
    Byte16,
    /// Interleave bytes with stride 4 (`ROM_LOAD32_BYTE`, `dst + i * 4`).
    Byte32,
    /// Interleave 16-bit words with stride 4 (`ROM_LOAD32_WORD`, `dst + i * 4`).
    Word32,
    /// Interleave 16-bit byte-swapped words with stride 4 (`ROM_LOAD32_WORD_SWAP`).
    Word32Swap,
    /// Interleave bytes with stride 8 (`ROM_LOAD64_BYTE`, `dst + i * 8`).
    Byte64,
    /// Interleave 16-bit words with stride 8 (`ROM_LOAD64_WORD`, `dst + i * 8`).
    Word64,
    /// Interleave 16-bit byte-swapped words with stride 8 (`ROM_LOAD64_WORD_SWAP`).
    Word64Swap,
}

/// One reconstruction operation producing bytes in a logical ROM region.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegionOp {
    /// Unpack `len` source bytes from `raw[src_off..src_off + len]` into `dst` starting at `dst_off`.
    Chunk {
        /// Byte offset inside the linearly packed raw region.
        src_off: u32,
        /// Destination byte offset inside the logical unpacked region.
        dst_off: u32,
        /// Number of source bytes to consume.
        len: u32,
        /// Stride / word-swap placement mode.
        mode: ChunkMode,
    },
    /// Fill `len` bytes at `dst_off` with `val` (`ROM_FILL`).
    Fill {
        /// Destination byte offset.
        dst_off: u32,
        /// Number of bytes to fill.
        len: u32,
        /// Fill byte value.
        val: u8,
    },
    /// Copy `len` bytes from another already-unpacked region `src_region` (`ROM_COPY`).
    Copy {
        /// Source region name (for example `"gfx"`).
        src_region: &'static str,
        /// Byte offset in the unpacked source region.
        src_off: u32,
        /// Byte offset in this destination region.
        dst_off: u32,
        /// Number of bytes to copy.
        len: u32,
    },
}

/// Logical unpacking recipe for one named ROM region.
#[derive(Clone, Copy, Debug)]
pub struct RegionLayout {
    /// Region name matching `RomRegionDesc::name` (or copy-only region such as `"stars"`/`"gfx2"`).
    pub name: &'static str,
    /// Logical unpacked buffer size in bytes.
    pub logical_size: u32,
    /// Default pre-fill byte before running `ops`.
    pub fill_byte: u8,
    /// Ordered unpacking operations.
    pub ops: &'static [RegionOp],
}

/// Per-set collection of region unpacking recipes.
#[derive(Clone, Copy, Debug)]
pub struct SetRomLayout {
    /// Shortname matching `RomSetDesc::shortname`.
    pub shortname: &'static str,
    /// All logical region layouts for this set.
    pub regions: &'static [RegionLayout],
}

/// Unpacks one logical region buffer from `raw` according to `layout`.
///
/// `lookup_unpacked` resolves cross-region [`RegionOp::Copy`] sources.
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
                    ChunkMode::Linear => {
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
                    ChunkMode::Word32 => {
                        let pairs = n / 2;
                        for i in 0..pairs {
                            let pos = d0 + i * 4;
                            if pos + 1 < dst.len() {
                                dst[pos] = src[i * 2];
                                dst[pos + 1] = src[i * 2 + 1];
                            }
                        }
                    }
                    ChunkMode::Word32Swap => {
                        let pairs = n / 2;
                        for i in 0..pairs {
                            let pos = d0 + i * 4;
                            if pos + 1 < dst.len() {
                                dst[pos] = src[i * 2 + 1];
                                dst[pos + 1] = src[i * 2];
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
                    ChunkMode::Word64 => {
                        let pairs = n / 2;
                        for i in 0..pairs {
                            let pos = d0 + i * 8;
                            if pos + 1 < dst.len() {
                                dst[pos] = src[i * 2];
                                dst[pos + 1] = src[i * 2 + 1];
                            }
                        }
                    }
                    ChunkMode::Word64Swap => {
                        let pairs = n / 2;
                        for i in 0..pairs {
                            let pos = d0 + i * 8;
                            if pos + 1 < dst.len() {
                                dst[pos] = src[i * 2 + 1];
                                dst[pos + 1] = src[i * 2];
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

/// Unpacks a named region from `rom_set`, applying `layout` if present (otherwise returning raw bytes).
#[must_use]
pub fn unpack_named(
    rom_set: &LoadedRomSet,
    layout: Option<&SetRomLayout>,
    name: &str,
) -> Option<Vec<u8>> {
    if let Some(sl) = layout
        && let Some(rl) = sl.regions.iter().find(|r| r.name == name)
    {
        let raw = rom_set.region(name).unwrap_or(&[]);
        return Some(unpack_region(rl, raw, |_| None));
    }
    rom_set.region(name).map(<[u8]>::to_vec)
}

/// Unpacks a named region with cross-region copy resolution against already-unpacked buffers.
pub fn unpack_named_with<'a, F>(
    rom_set: &LoadedRomSet,
    layout: Option<&SetRomLayout>,
    name: &str,
    lookup_unpacked: F,
) -> Option<Vec<u8>>
where
    F: Fn(&str) -> Option<&'a [u8]>,
{
    if let Some(sl) = layout
        && let Some(rl) = sl.regions.iter().find(|r| r.name == name)
    {
        let raw = rom_set.region(name).unwrap_or(&[]);
        return Some(unpack_region(rl, raw, lookup_unpacked));
    }
    rom_set.region(name).map(<[u8]>::to_vec)
}

/// Requires and unpacks a named region, returning an error if absent.
///
/// # Errors
/// Returns an error if the region is missing from both `rom_set` and `layout`.
pub fn require_unpacked(
    rom_set: &LoadedRomSet,
    layout: Option<&SetRomLayout>,
    name: &str,
) -> Result<Vec<u8>, String> {
    if let Some(sl) = layout
        && let Some(rl) = sl.regions.iter().find(|r| r.name == name)
    {
        let raw = rom_set.require_region(name)?;
        return Ok(unpack_region(rl, raw, |_| None));
    }
    Ok(rom_set.require_region(name)?.to_vec())
}
