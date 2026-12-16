//! CPS-1 ROM unpacking and 64-bit GFX interleaving helpers.
//!
//! `cab-rom` loads each ROM chip linearly with exact CRC-32 and uncompressed
//! file-size verification across split parent/clone archives. At board startup,
//! [`unpack_region`] reconstructs each logical memory region (`maincpu`, `gfx`,
//! `audiocpu`, `oki`, `qsound`, `stars`, `audiorom_raw`) with exact MAME-compatible
//! 16-bit/32-bit/64-bit interleaving, `ROM_CONTINUE`, `ROM_RELOAD`, `ROM_FILL`,
//! and `ROM_COPY` semantics.

use cab_rom::LoadedRomSet;

/// Placement mode for one chunk read from a packed raw ROM region.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChunkMode {
    /// Contiguous byte copy.
    Linear,
    /// Interleave bytes with stride 2 (`dst + i * 2`).
    Byte16,
    /// Copy 16-bit big-endian words linearly (same byte order as Linear).
    Word16,
    /// Copy 16-bit words with adjacent bytes swapped.
    Word16Swap,
    /// Interleave bytes with stride 4 (`dst + i * 4`).
    Byte32,
    /// Interleave bytes with stride 8 (`dst + i * 8`).
    Byte64,
    /// Interleave 16-bit words with stride 8 (`dst + i * 8`, unswapped).
    Word64,
    /// Interleave 16-bit words with stride 8 (`dst + i * 8`, byte-swapped).
    Word64Swap,
}

/// One reconstruction operation producing bytes in a logical CPS-1 ROM region.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegionOp {
    /// Unpack `len` bytes from `src[src_off..src_off+len]` into `dst` at `dst_off`.
    Chunk {
        /// Byte offset inside the packed raw region.
        src_off: u32,
        /// Destination byte offset inside the unpacked region.
        dst_off: u32,
        /// Source byte count to consume.
        len: u32,
        /// Stride / word-swap placement mode.
        mode: ChunkMode,
    },
    /// Fill `len` bytes at `dst_off` with `val`.
    Fill {
        /// Destination byte offset.
        dst_off: u32,
        /// Number of bytes to fill.
        len: u32,
        /// Fill byte value.
        val: u8,
    },
    /// Copy `len` bytes from another already-unpacked region `src_region`.
    Copy {
        /// Source region name (for example `"gfx"` or `"patch"`).
        src_region: &'static str,
        /// Byte offset in the unpacked source region.
        src_off: u32,
        /// Byte offset in this destination region.
        dst_off: u32,
        /// Number of bytes to copy.
        len: u32,
    },
}

/// Complete logical unpacking recipe for one named region.
#[derive(Clone, Copy, Debug)]
pub struct RegionLayout {
    /// Region name matching `RomRegionDesc::name` (or synthesized copy-only region).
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
/// `lookup_unpacked` resolves cross-region `RegionOp::Copy` sources (for example
/// `"stars"` copying from unpacked `"gfx"`).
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

/// Unpacked logical CPS-1 ROM images ready for runtime execution.
#[derive(Clone, Debug)]
pub struct UnpackedCps1Roms {
    /// 68000 program ROM (big-endian bytes, up to 4 MiB).
    pub maincpu: Vec<u8>,
    /// Assembled 64-bit interleaved CPS-1 GFX ROM.
    pub gfx: Vec<u8>,
    /// Optional 32 KiB starfield ROM (copied from `gfx` for `forgottn` / `strider`).
    pub stars: Option<Vec<u8>>,
    /// Audio Z80 ROM (with bank 0 at `0x10000`, matching MAME's layout).
    pub audiocpu: Vec<u8>,
    /// Optional raw copy of un-decrypted `audiocpu[0..0x8000]` for Slam Masters 68k protection reads.
    pub audiorom_raw: Option<Vec<u8>>,
    /// OKI MSM6295 256 KiB ADPCM sample ROM (standard CPS-1).
    pub oki: Vec<u8>,
    /// QSound PCM/ADPCM sample ROM (up to 4 MiB on CPS-1.5).
    pub qsound: Vec<u8>,
    /// Optional `user2` region for SF2 M8 GFX unscrambling.
    pub user2: Option<Vec<u8>>,
}

/// Unpacks all regions for a loaded CPS-1 ROM set using `layout`.
///
/// # Errors
/// Returns an error if `"maincpu"` or `"gfx"` cannot be unpacked.
pub fn unpack_set_roms(
    rom_set: &LoadedRomSet,
    layout: &SetRomLayout,
) -> Result<UnpackedCps1Roms, String> {
    let find = |name: &str| layout.regions.iter().find(|r| r.name == name);
    let empty_lookup = |_name: &str| -> Option<&[u8]> { None };

    let patch = find("patch").map(|rl| {
        let raw = rom_set.region("patch").unwrap_or(&[]);
        unpack_region(rl, raw, empty_lookup)
    });

    let maincpu = if let Some(rl) = find("maincpu") {
        let raw = rom_set.require_region("maincpu")?;
        unpack_region(rl, raw, |name| if name == "patch" { patch.as_deref() } else { None })
    } else {
        rom_set.require_region("maincpu")?.to_vec()
    };

    let gfx = if let Some(rl) = find("gfx") {
        let raw = rom_set.require_region("gfx")?;
        unpack_region(rl, raw, empty_lookup)
    } else {
        rom_set.require_region("gfx")?.to_vec()
    };

    let stars = find("stars").map(|rl| {
        let raw = rom_set.region("stars").unwrap_or(&[]);
        unpack_region(rl, raw, |name| if name == "gfx" { Some(gfx.as_slice()) } else { None })
    });

    let audiocpu = if let Some(rl) = find("audiocpu") {
        let raw = rom_set.region("audiocpu").unwrap_or(&[]);
        unpack_region(rl, raw, empty_lookup)
    } else {
        rom_set.region("audiocpu").unwrap_or(&[]).to_vec()
    };

    let audiorom_raw =
        find("audiorom_raw").map(|rl| {
            let raw = rom_set.region("audiorom_raw").unwrap_or(&[]);
            unpack_region(rl, raw, |name| {
                if name == "audiocpu" { Some(audiocpu.as_slice()) } else { None }
            })
        });

    let oki = if let Some(rl) = find("oki") {
        let raw = rom_set.region("oki").unwrap_or(&[]);
        unpack_region(rl, raw, empty_lookup)
    } else {
        rom_set.region("oki").unwrap_or(&[]).to_vec()
    };

    let qsound = if let Some(rl) = find("qsound") {
        let raw = rom_set.region("qsound").unwrap_or(&[]);
        unpack_region(rl, raw, empty_lookup)
    } else {
        rom_set.region("qsound").unwrap_or(&[]).to_vec()
    };

    let user2 = find("user2").map(|rl| {
        let raw = rom_set.region("user2").unwrap_or(&[]);
        unpack_region(rl, raw, empty_lookup)
    });

    Ok(UnpackedCps1Roms { maincpu, gfx, stars, audiocpu, audiorom_raw, oki, qsound, user2 })
}
