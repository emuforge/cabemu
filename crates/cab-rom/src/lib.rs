//! Arcade ROM set descriptors, the loader of split, merged and non-merged `.zip` sets in any
//! mix (sets found by their ROMs' checksums, whatever the archives are named), byte-swap and
//! interleave helpers, canonical set identification, and the set's disks (CHDs found next to
//! the `.zip`, [`disks`]).
//!
//! Built directly on `forge-zip` with zero host-import dependencies so it runs
//! identically on native desktop/mobile targets and `wasm32-unknown-unknown`.
#![forbid(unsafe_code)]

pub mod disks;
mod hash;
mod index;
mod loader;
mod resolve;
mod transform;

pub use disks::{
    DiskCheck, DiskDesc, DiskFlags, DiskSource, LoadedDisk, SetDisks, attach_disks, check_disks,
    disk_paths, disks_for, missing_disk_message,
};
pub use forge_zip::{
    Entry as ZipEntry, read_directory as read_zip_directory_from,
    read_entry_from as read_zip_entry_from,
};
pub use hash::{Sha1, canonical_parent_id, crc32, hex20, sha1, sha1_hex};
pub use index::RomIndex;
#[cfg(not(target_family = "wasm"))]
pub use index::folder_index;
#[cfg(not(target_family = "wasm"))]
pub use loader::{DirRomSource, identify_path, read_zip_directory};
pub use loader::{
    EmptyRomSource, FnRomSource, LoadedRomSet, MemoryRomSource, RomIdentity, RomSource,
    build_stored_zip, identify_bytes, identify_in, is_pld_region, load_rom_set,
};
pub use resolve::{
    Catalog, ListedCrc, Plan, Revision, RomSwap, load_best, rank_entries, rank_sets, refusal,
};
pub use transform::{
    deinterleave_bytes, interleave_bytes, interleave_words_16, reverse_bytes, swap_bytes_16,
    swap_bytes_32,
};

/// Native CRT monitor orientation of an arcade board.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Orientation {
    /// Standard horizontal landscape monitor (`0` degrees).
    #[default]
    Horizontal,
    /// Vertical monitor rotated `90` degrees clockwise.
    Rotate90,
    /// Inverted horizontal monitor rotated `180` degrees.
    Rotate180,
    /// Vertical monitor rotated `270` degrees clockwise (`90` degrees counter-clockwise).
    Rotate270,
}

impl Orientation {
    /// Returns `true` when the board's native CRT is mounted vertically.
    #[inline]
    #[must_use]
    pub const fn is_vertical(self) -> bool {
        matches!(self, Self::Rotate90 | Self::Rotate270)
    }

    /// Returns the clockwise rotation angle in degrees (`0`, `90`, `180`, or `270`).
    #[inline]
    #[must_use]
    pub const fn degrees(self) -> u16 {
        match self {
            Self::Horizontal => 0,
            Self::Rotate90 => 90,
            Self::Rotate180 => 180,
            Self::Rotate270 => 270,
        }
    }
}

/// Native display geometry and timing for an arcade board.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScreenSpec {
    /// Native unrotated framebuffer width in pixels.
    pub width: u32,
    /// Native unrotated framebuffer height in pixels.
    pub height: u32,
    /// Exact vertical refresh rate in Hz (for example `59.6374` or `60.6061`).
    pub refresh_hz: f64,
    /// Native cabinet monitor mounting orientation.
    pub orientation: Orientation,
}

/// Loader flags controlling ROM placement, byte ordering, and fallback behavior.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct RomFlags(pub u32);

impl RomFlags {
    /// Plain contiguous copy into the region at `offset`.
    pub const NONE: Self = Self(0);
    /// Missing ROM does not abort loading (region bytes keep `fill_byte`).
    pub const OPTIONAL: Self = Self(1 << 0);
    /// Known undumped ROM in hardware preservation databases.
    pub const NO_DUMP: Self = Self(1 << 1);
    /// Known bad dump marker.
    pub const BAD_DUMP: Self = Self(1 << 2);
    /// Byte-swap every 16-bit word after loading.
    pub const SWAP_16: Self = Self(1 << 3);
    /// Interleave single bytes with stride 2 (`offset + i * 2`).
    pub const SKIP_1: Self = Self(1 << 4);
    /// Interleave single bytes with stride 4 (`offset + i * 4`).
    pub const SKIP_3: Self = Self(1 << 5);
    /// Interleave 16-bit words with stride 4 (`offset + i * 4` for 2-byte groups).
    pub const GROUP_2_SKIP_2: Self = Self(1 << 6);
    /// Fill `size` bytes at `offset` with `region.fill_byte` instead of reading a file.
    pub const FILL: Self = Self(1 << 7);
    /// ROM belongs to a shared system BIOS archive and may fall back to `desc.bios`.
    pub const BIOS: Self = Self(1 << 8);
    /// Reverse byte order across the loaded ROM slice.
    pub const REVERSE: Self = Self(1 << 9);
    /// Optional BIOS ROM that may be omitted when a built-in HLE/BIOS replacement exists.
    pub const BIOS_OPTIONAL: Self = Self(Self::BIOS.0 | Self::OPTIONAL.0);

    /// Combines two flag bitmasks.
    #[inline]
    #[must_use]
    pub const fn with(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    /// Returns `true` when all bits in `other` are set.
    #[inline]
    #[must_use]
    pub const fn contains(self, other: Self) -> bool {
        (self.0 & other.0) == other.0
    }
}

/// One ROM chip entry inside a [`RomRegionDesc`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RomEntry {
    /// Expected filename inside the `.zip` archive (matched by CRC-32 first, then name).
    pub name: &'static str,
    /// Expected uncompressed size in bytes.
    pub size: usize,
    /// Expected IEEE CRC-32 (`0` disables strict CRC matching for synthetic/unchecked entries).
    pub crc32: u32,
    /// Destination byte offset inside the parent [`RomRegionDesc`].
    pub offset: usize,
    /// Placement, byte-swap, interleave, and optionality flags.
    pub flags: RomFlags,
}

/// A named memory region populated from one or more ROM chips (such as `"maincpu"` or `"gfx1"`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RomRegionDesc {
    /// Region identifier (for example `"maincpu"`, `"audiocpu"`, `"gfx1"`, `"proms"`).
    pub name: &'static str,
    /// Total allocated size of the region in bytes.
    pub total_size: usize,
    /// Initial byte value used to pre-fill the region before loading entries.
    pub fill_byte: u8,
    /// Ordered ROM chip entries loaded into this region.
    pub entries: &'static [RomEntry],
}

/// Complete static manifest for an arcade game or clone set.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RomSetDesc {
    /// Short archive name without `.zip` (for example `"pacman"`, `"sf2ce"`, `"mslug"`).
    pub shortname: &'static str,
    /// Parent set shortname when this descriptor is a clone (`None` for parent sets).
    pub parent: Option<&'static str>,
    /// Optional shared BIOS archive shortname (for example `Some("neogeo")`).
    pub bios: Option<&'static str>,
    /// Player-facing title string.
    pub description: &'static str,
    /// Release year string.
    pub year: &'static str,
    /// Hardware or game manufacturer.
    pub manufacturer: &'static str,
    /// Board driver family identifier registered in `cab-drivers`.
    pub driver_id: &'static str,
    /// Native screen dimensions, refresh rate, and orientation.
    pub screen: ScreenSpec,
    /// Number of supported players (`1..=4`).
    pub players: u8,
    /// Number of primary action buttons per player (`0..=6`).
    pub buttons: u8,
    /// Whether the board reads pointer/trackball/spinner/light-gun input.
    pub uses_pointer: bool,
    /// Whether the board reads analog joystick/wheel/pedal axes.
    pub uses_analog: bool,
    /// All ROM regions loaded for this board.
    pub regions: &'static [RomRegionDesc],
}

impl RomSetDesc {
    /// Returns the canonical parent shortname (`parent` for clones, `shortname` for parents).
    #[inline]
    #[must_use]
    pub const fn canonical_parent(&self) -> &'static str {
        match self.parent {
            Some(p) => p,
            None => self.shortname,
        }
    }

    /// Returns `true` when this descriptor represents a clone of a parent set.
    #[inline]
    #[must_use]
    pub const fn is_clone(&self) -> bool {
        self.parent.is_some()
    }
}
