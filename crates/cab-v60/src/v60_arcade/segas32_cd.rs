//! Sega System 32's CD board (the CD versions of Soreike Kokology), as MAME's
//! `sega/segas32.cpp` (`segas32_cd_state`, BSD-3-Clause) describes it.
//!
//! The disks of its sets, as that file lists them (`DISK_REGION("mainpcb:cdrom")`,
//! `DISK_IMAGE_READONLY`). The board's CD-ROM drive is the region `"cdrom"`.

use cab_rom::{DiskDesc, DiskFlags, SetDisks};

/// The disks of the System 32 sets that have a CD.
pub static DISK_SETS: &[SetDisks] = &[
    SetDisks {
        shortname: "kokoroj",
        disks: &[DiskDesc {
            region: "cdrom",
            name: "kokoroj",
            sha1: "",
            flags: DiskFlags::READONLY.with(DiskFlags::NO_DUMP),
        }],
    },
    SetDisks {
        shortname: "kokoroj2",
        disks: &[DiskDesc {
            region: "cdrom",
            name: "cdp-00146",
            sha1: "0b37e0ea2380ecd9abef2ccd6a8096d76d2ba344",
            flags: DiskFlags::READONLY,
        }],
    },
];
