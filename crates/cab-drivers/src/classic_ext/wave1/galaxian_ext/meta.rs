//! Shared per-set MAME hardware metadata and post-load ROM patch helper for the
//! extended Galaxian, Scramble, Super Cobra, and Fast Freddie drivers.

use cab_rom::LoadedRomSet;

/// Post-load ROM patch operation for split `ROM_CONTINUE`, `ROM_COPY`, or `ROM_FILL` sets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RomPatchOp {
    /// Copy `len` bytes from `(src_region, src_offset)` into `(dst_region, dst_offset)`.
    Copy {
        /// Source region name.
        src_region: &'static str,
        /// Byte offset inside source region.
        src_offset: usize,
        /// Destination region name.
        dst_region: &'static str,
        /// Byte offset inside destination region.
        dst_offset: usize,
        /// Number of bytes to copy.
        len: usize,
    },
    /// Fill `len` bytes of `dst_region` starting at `dst_offset` with `value`.
    Fill {
        /// Destination region name.
        dst_region: &'static str,
        /// Byte offset inside destination region.
        dst_offset: usize,
        /// Number of bytes to fill.
        len: usize,
        /// Byte value to fill.
        value: u8,
    },
}

/// Per-set hardware configuration metadata extracted from audited MAME definitions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GameMeta {
    /// Short archive name.
    pub shortname: &'static str,
    /// MAME machine configuration tag.
    pub machine: &'static str,
    /// MAME input port layout tag.
    pub input: &'static str,
    /// MAME driver init tag.
    pub init: &'static str,
    /// Post-load ROM copy/fill patches for split ROM layouts.
    pub patches: &'static [RomPatchOp],
}

/// Loads a ROM region into an owned byte buffer and applies any matching `RomPatchOp` entries.
#[must_use]
pub fn load_patched_region(
    rom_set: &LoadedRomSet,
    patches: &[RomPatchOp],
    region_name: &str,
) -> Vec<u8> {
    let mut buf = rom_set.region(region_name).map(ToOwned::to_owned).unwrap_or_default();
    for patch in patches {
        match *patch {
            RomPatchOp::Copy { src_region, src_offset, dst_region, dst_offset, len }
                if dst_region == region_name =>
            {
                if dst_offset + len > buf.len() {
                    buf.resize(dst_offset + len, 0);
                }
                if src_region == region_name {
                    if src_offset + len <= buf.len() {
                        let tmp = buf[src_offset..src_offset + len].to_vec();
                        buf[dst_offset..dst_offset + len].copy_from_slice(&tmp);
                    }
                } else if let Some(src) = rom_set.region(src_region)
                    && src_offset + len <= src.len()
                {
                    buf[dst_offset..dst_offset + len]
                        .copy_from_slice(&src[src_offset..src_offset + len]);
                }
            }
            RomPatchOp::Fill { dst_region, dst_offset, len, value }
                if dst_region == region_name =>
            {
                if dst_offset + len > buf.len() {
                    buf.resize(dst_offset + len, 0);
                }
                buf[dst_offset..dst_offset + len].fill(value);
            }
            _ => {}
        }
    }
    buf
}

/// Swaps bits `b7..b0` of a byte, matching MAME `bitswap<8>(v, b7, b6, b5, b4, b3, b2, b1, b0)`.
#[inline]
#[must_use]
#[allow(clippy::too_many_arguments)]
pub const fn bitswap8(v: u8, b7: u8, b6: u8, b5: u8, b4: u8, b3: u8, b2: u8, b1: u8, b0: u8) -> u8 {
    (((v >> b7) & 1) << 7)
        | (((v >> b6) & 1) << 6)
        | (((v >> b5) & 1) << 5)
        | (((v >> b4) & 1) << 4)
        | (((v >> b3) & 1) << 3)
        | (((v >> b2) & 1) << 2)
        | (((v >> b1) & 1) << 1)
        | ((v >> b0) & 1)
}
