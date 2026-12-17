//! Static ROM set manifests for Namco System 2 (`namcos2`, 28 parents + 33 clones = 61 sets).
//!
//! Generated verbatim from audited MAME `mame0289` (`BSD-3-Clause`):
//! - `src/mame/namco/namcos2.cpp`
//!
//! Zero BIOS ROMs (`namcoc65` / `namcoc68`) are required: `cab-namco32` provides a
//! clean-room built-in C65/C68 I/O MCU HLE. External MCU and default NVRAM files are
//! marked `RomFlags::OPTIONAL` when present in standard MAME archives.

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

/// Native vertical refresh rate (`(49.152 MHz / 8) / (384 * 264) = 60.6061 Hz`).
pub const REFRESH_HZ: f64 = (49_152_000.0 / 8.0) / (384.0 * 264.0);

const SCREEN_H: ScreenSpec = ScreenSpec {
    width: 288,
    height: 224,
    refresh_hz: REFRESH_HZ,
    orientation: Orientation::Horizontal,
};

const SCREEN_V: ScreenSpec = ScreenSpec {
    width: 288,
    height: 224,
    refresh_hz: REFRESH_HZ,
    orientation: Orientation::Rotate90,
};

const SCREEN_180: ScreenSpec = ScreenSpec {
    width: 288,
    height: 224,
    refresh_hz: REFRESH_HZ,
    orientation: Orientation::Rotate180,
};

const fn plain(name: &'static str, offset: usize, size: usize, crc32: u32) -> RomEntry {
    RomEntry { name, size, crc32, offset, flags: RomFlags::NONE }
}

const fn opt(name: &'static str, offset: usize, size: usize, crc32: u32) -> RomEntry {
    RomEntry { name, size, crc32, offset, flags: RomFlags::OPTIONAL }
}

const fn b16(name: &'static str, offset: usize, size: usize, crc32: u32) -> RomEntry {
    RomEntry { name, size, crc32, offset, flags: RomFlags::SKIP_1 }
}

const fn b32(name: &'static str, offset: usize, size: usize, crc32: u32) -> RomEntry {
    RomEntry { name, size, crc32, offset, flags: RomFlags::SKIP_3 }
}

/// Expands MAME `NAMCOS2_*_LOAD_*` reload macros into flat `&[RomEntry]` arrays.
macro_rules! s2_entries {
    (@acc [$($out:expr,)*]) => { &[$($out),*] };
    (@acc [$($out:expr,)*] plain($n:expr, $o:expr, $s:expr, $c:expr); $($rest:tt)*) => {
        s2_entries!(@acc [$($out,)* plain($n, $o, $s, $c),] $($rest)*)
    };
    (@acc [$($out:expr,)*] opt($n:expr, $o:expr, $s:expr, $c:expr); $($rest:tt)*) => {
        s2_entries!(@acc [$($out,)* opt($n, $o, $s, $c),] $($rest)*)
    };
    (@acc [$($out:expr,)*] b16($n:expr, $o:expr, $s:expr, $c:expr); $($rest:tt)*) => {
        s2_entries!(@acc [$($out,)* b16($n, $o, $s, $c),] $($rest)*)
    };
    (@acc [$($out:expr,)*] b32($n:expr, $o:expr, $s:expr, $c:expr); $($rest:tt)*) => {
        s2_entries!(@acc [$($out,)* b32($n, $o, $s, $c),] $($rest)*)
    };
    (@acc [$($out:expr,)*] gfx128($n:expr, $o:expr, $c:expr); $($rest:tt)*) => {
        s2_entries!(@acc [$($out,)*
            plain($n, $o, 0x20000, $c),
            plain($n, $o + 0x20000, 0x20000, $c),
            plain($n, $o + 0x40000, 0x20000, $c),
            plain($n, $o + 0x60000, 0x20000, $c),
        ] $($rest)*)
    };
    (@acc [$($out:expr,)*] gfx256($n:expr, $o:expr, $c:expr); $($rest:tt)*) => {
        s2_entries!(@acc [$($out,)*
            plain($n, $o, 0x40000, $c),
            plain($n, $o + 0x40000, 0x40000, $c),
        ] $($rest)*)
    };
    (@acc [$($out:expr,)*] spr128($n:expr, $o:expr, $c:expr); $($rest:tt)*) => {
        s2_entries!(@acc [$($out,)*
            b32($n, $o, 0x20000, $c),
            b32($n, $o + 0x80000, 0x20000, $c),
            b32($n, $o + 0x100000, 0x20000, $c),
            b32($n, $o + 0x180000, 0x20000, $c),
        ] $($rest)*)
    };
    (@acc [$($out:expr,)*] spr256($n:expr, $o:expr, $c:expr); $($rest:tt)*) => {
        s2_entries!(@acc [$($out,)*
            b32($n, $o, 0x40000, $c),
            b32($n, $o + 0x100000, 0x40000, $c),
        ] $($rest)*)
    };
    (@acc [$($out:expr,)*] date128($n:expr, $o:expr, $c:expr); $($rest:tt)*) => {
        s2_entries!(@acc [$($out,)*
            b16($n, $o, 0x20000, $c),
            b16($n, $o + 0x40000, 0x20000, $c),
            b16($n, $o + 0x80000, 0x20000, $c),
            b16($n, $o + 0xC0000, 0x20000, $c),
        ] $($rest)*)
    };
    (@acc [$($out:expr,)*] dato128($n:expr, $o:expr, $c:expr); $($rest:tt)*) => {
        s2_entries!(@acc [$($out,)*
            b16($n, $o + 1, 0x20000, $c),
            b16($n, $o + 0x40001, 0x20000, $c),
            b16($n, $o + 0x80001, 0x20000, $c),
            b16($n, $o + 0xC0001, 0x20000, $c),
        ] $($rest)*)
    };
    (@acc [$($out:expr,)*] date256($n:expr, $o:expr, $c:expr); $($rest:tt)*) => {
        s2_entries!(@acc [$($out,)*
            b16($n, $o, 0x40000, $c),
            b16($n, $o + 0x80000, 0x40000, $c),
        ] $($rest)*)
    };
    (@acc [$($out:expr,)*] dato256($n:expr, $o:expr, $c:expr); $($rest:tt)*) => {
        s2_entries!(@acc [$($out,)*
            b16($n, $o + 1, 0x40000, $c),
            b16($n, $o + 0x80001, 0x40000, $c),
        ] $($rest)*)
    };
    ($($tt:tt)*) => { s2_entries!(@acc [] $($tt)*) };
}

const fn reg(
    name: &'static str,
    total_size: usize,
    fill_byte: u8,
    entries: &'static [RomEntry],
) -> RomRegionDesc {
    RomRegionDesc { name, total_size, fill_byte, entries }
}

// =========================================================================
// Shared ROM region constants for parent + clone groups
// =========================================================================

// --- Assault ---
const ASSAULT_SLAVE: RomRegionDesc = reg(
    "slave",
    0x40000,
    0x00,
    s2_entries!(
        b16("at1sp0.bin", 0x0, 0x10000, 0x0DE2_A0DA);
        b16("at1sp1.bin", 0x1, 0x10000, 0x02D1_5FBE);
    ),
);
const ASSAULT_AUDIO: RomRegionDesc = reg(
    "audiocpu",
    0x20000,
    0x00,
    s2_entries!(
        plain("at1snd0.bin", 0x0, 0x20000, 0x1D1F_FE12);
    ),
);
const ASSAULT_SPR: RomRegionDesc = reg(
    "sprite",
    0x400000,
    0x00,
    s2_entries!(
        spr128("atobj0.bin", 0x000003, 0x2224_0076);
        spr128("atobj1.bin", 0x000002, 0x2284_A8E8);
        spr128("atobj2.bin", 0x000001, 0x5142_5476);
        spr128("atobj3.bin", 0x000000, 0x791F_42CE);
        spr128("atobj4.bin", 0x200003, 0x4782_E1B0);
        spr128("atobj5.bin", 0x200002, 0xF5D1_58CF);
        spr128("atobj6.bin", 0x200001, 0x12F6_A569);
        spr128("atobj7.bin", 0x200000, 0x06A9_29F2);
    ),
);
const ASSAULT_TMAP: RomRegionDesc = reg(
    "c123tmap",
    0x400000,
    0x00,
    s2_entries!(
        gfx128("atchr0.bin", 0x000000, 0x6F8E_968A);
        gfx128("atchr1.bin", 0x080000, 0x88CF_7CBE);
    ),
);
const ASSAULT_ROZ: RomRegionDesc = reg(
    "s2roz",
    0x400000,
    0x00,
    s2_entries!(
        gfx128("atroz0.bin", 0x000000, 0x8C24_7A97);
        gfx128("atroz1.bin", 0x080000, 0xE44C_475B);
        gfx128("atroz2.bin", 0x100000, 0x770F_377F);
        gfx128("atroz3.bin", 0x180000, 0x01D9_3D0B);
        gfx128("atroz4.bin", 0x200000, 0xF96F_EAB5);
        gfx128("atroz5.bin", 0x280000, 0xDA2F_0D9E);
        gfx128("atroz6.bin", 0x300000, 0x9089_E477);
        gfx128("atroz7.bin", 0x380000, 0x62B2_783A);
    ),
);
const ASSAULT_MASK: RomRegionDesc = reg(
    "c123tmap:mask",
    0x80000,
    0x00,
    s2_entries!(
        gfx128("atshape.bin", 0x0, 0xDFCA_D82B);
    ),
);
const ASSAULT_DATA: RomRegionDesc = reg(
    "data_rom",
    0x200000,
    0x00,
    s2_entries!(
        date128("at1dat0.13s", 0x0, 0x8448_90F4);
        dato128("at1dat1.13p", 0x0, 0x2171_5313);
    ),
);
const ASSAULT_C140: RomRegionDesc = reg(
    "c140",
    0x200000,
    0x00,
    s2_entries!(
        b16("atvoi1.bin", 0x0, 0x80000, 0xD36A_649E);
    ),
);

// --- Burning Force ---
const BURNFORC_SLAVE: RomRegionDesc = reg(
    "slave",
    0x40000,
    0x00,
    s2_entries!(
        b16("bu1_spr0.bin", 0x0, 0x10000, 0x1702_2A21);
        b16("bu1_spr1.bin", 0x1, 0x10000, 0x5255_F8A5);
    ),
);
const BURNFORC_AUDIO: RomRegionDesc = reg(
    "audiocpu",
    0x20000,
    0x00,
    s2_entries!(
        plain("bu1_snd0.bin", 0x0, 0x20000, 0xFABB_1150);
    ),
);
const BURNFORC_SPR: RomRegionDesc = reg(
    "sprite",
    0x400000,
    0x00,
    s2_entries!(
        b32("bu_obj-0.bin", 0x3, 0x80000, 0x24C9_19A1);
        b32("bu_obj-1.bin", 0x2, 0x80000, 0x5BCB_519B);
        b32("bu_obj-2.bin", 0x1, 0x80000, 0x509D_D5D0);
        b32("bu_obj-3.bin", 0x0, 0x80000, 0x270A_161E);
    ),
);
const BURNFORC_TMAP: RomRegionDesc = reg(
    "c123tmap",
    0x400000,
    0x00,
    s2_entries!(
        gfx128("bu_chr-0.bin", 0x000000, 0xC210_9F73);
        gfx128("bu_chr-1.bin", 0x080000, 0x67D6_AA67);
        gfx128("bu_chr-2.bin", 0x100000, 0x5284_6EFF);
        gfx128("bu_chr-3.bin", 0x180000, 0xD132_6D7F);
        gfx128("bu_chr-4.bin", 0x200000, 0x81A6_6286);
        gfx128("bu_chr-5.bin", 0x280000, 0x629A_A67F);
    ),
);
const BURNFORC_ROZ: RomRegionDesc = reg(
    "s2roz",
    0x400000,
    0x00,
    s2_entries!(
        gfx128("bu_roz-0.bin", 0x000000, 0x65FE_FC83);
        gfx128("bu_roz-1.bin", 0x080000, 0x9795_80C2);
        gfx128("bu_roz-2.bin", 0x100000, 0x548B_6AD8);
        gfx128("bu_roz-3.bin", 0x180000, 0xA633_CEA0);
        gfx128("bu_roz-4.bin", 0x200000, 0x1B1F_56A6);
        gfx128("bu_roz-5.bin", 0x280000, 0x4B86_4B0E);
        gfx128("bu_roz-6.bin", 0x300000, 0x38BD_25BA);
    ),
);
const BURNFORC_MASK: RomRegionDesc = reg(
    "c123tmap:mask",
    0x80000,
    0x00,
    s2_entries!(
        gfx128("bu_shape.bin", 0x0, 0x80A6_B722);
    ),
);
const BURNFORC_DATA: RomRegionDesc = reg(
    "data_rom",
    0x200000,
    0x00,
    s2_entries!(
        date128("bu1_dat0.13s", 0x0, 0xE0A9_D92F);
        dato128("bu1_dat1.13p", 0x0, 0x5FE5_4B73);
    ),
);
const BURNFORC_C140: RomRegionDesc = reg(
    "c140",
    0x200000,
    0x00,
    s2_entries!(
        b16("bu_voi-1.bin", 0x0, 0x80000, 0x99D8_A239);
    ),
);

// --- Cosmo Gang the Video ---
const COSMOGNG_SLAVE: RomRegionDesc = reg(
    "slave",
    0x40000,
    0x00,
    s2_entries!(
        b16("co1spr0.bin", 0x0, 0x20000, 0xBBA2_C28F);
        b16("co1spr1.bin", 0x1, 0x20000, 0xC029_B459);
    ),
);
const COSMOGNG_SPR: RomRegionDesc = reg(
    "sprite",
    0x400000,
    0x00,
    s2_entries!(
        b32("co1obj0.bin", 0x3, 0x80000, 0x5DF8_CE0C);
        b32("co1obj1.bin", 0x2, 0x80000, 0x3D15_2497);
        b32("co1obj2.bin", 0x1, 0x80000, 0x4E50_B6EE);
        b32("co1obj3.bin", 0x0, 0x80000, 0x7BEE_D669);
    ),
);
const COSMOGNG_TMAP: RomRegionDesc = reg(
    "c123tmap",
    0x400000,
    0x00,
    s2_entries!(
        plain("co1chr0.bin", 0x000000, 0x80000, 0xEE37_5B3E);
        plain("co1chr1.bin", 0x080000, 0x80000, 0x0149_DE65);
        plain("co1chr2.bin", 0x100000, 0x80000, 0x93D5_65A0);
        plain("co1chr3.bin", 0x180000, 0x80000, 0x4D97_1364);
    ),
);
const COSMOGNG_ROZ: RomRegionDesc = reg(
    "s2roz",
    0x400000,
    0x00,
    s2_entries!(
        plain("co1roz0.bin", 0x0, 0x80000, 0x2BEA_6951);
    ),
);
const COSMOGNG_MASK: RomRegionDesc = reg(
    "c123tmap:mask",
    0x80000,
    0x00,
    s2_entries!(
        plain("co1sha0.bin", 0x0, 0x80000, 0x063A_70CC);
    ),
);
const COSMOGNG_DATA: RomRegionDesc = reg(
    "data_rom",
    0x200000,
    0x00,
    s2_entries!(
        date128("co1dat0.13s", 0x0, 0xB53D_A2AE);
        dato128("co1dat1.13p", 0x0, 0xD21A_D10B);
    ),
);

// --- Dragon Saber ---
const DSABER_SLAVE: RomRegionDesc = reg(
    "slave",
    0x40000,
    0x00,
    s2_entries!(
        b16("do1 spr0.spr0", 0x0, 0x10000, 0x013F_AF80);
        b16("do1 spr1.spr1", 0x1, 0x10000, 0xC362_42BB);
    ),
);
const DSABER_AUDIO: RomRegionDesc = reg(
    "audiocpu",
    0x40000,
    0x00,
    s2_entries!(
        plain("do1 snd0.snd0", 0x00000, 0x20000, 0xAF5B_1FF8);
        plain("do1 snd1.snd1", 0x20000, 0x20000, 0xC4CA_6F3F);
    ),
);
const DSABER_SPR: RomRegionDesc = reg(
    "sprite",
    0x400000,
    0x00,
    s2_entries!(
        b32("do obj-0a.obj0", 0x3, 0x80000, 0xF08C_6648);
        b32("do obj-1a.obj1", 0x2, 0x80000, 0x34E0_810D);
        b32("do obj-2a.obj2", 0x1, 0x80000, 0xBCCD_ABF3);
        b32("do obj-3a.obj3", 0x0, 0x80000, 0x2A60_A4B8);
    ),
);
const DSABER_TMAP: RomRegionDesc = reg(
    "c123tmap",
    0x400000,
    0x00,
    s2_entries!(
        plain("do chr-0a.chr0", 0x000000, 0x80000, 0xC605_8DF6);
        plain("do chr-1a.chr1", 0x080000, 0x80000, 0x67AA_AB36);
    ),
);
const DSABER_ROZ: RomRegionDesc = reg(
    "s2roz",
    0x400000,
    0x00,
    s2_entries!(
        plain("roz0.bin", 0x0, 0x80000, 0x32AA_B758);
    ),
);
const DSABER_MASK: RomRegionDesc = reg(
    "c123tmap:mask",
    0x80000,
    0x00,
    s2_entries!(
        plain("shape.bin", 0x0, 0x80000, 0x698E_7A3E);
    ),
);
const DSABER_DATA: RomRegionDesc = reg(
    "data_rom",
    0x200000,
    0x00,
    s2_entries!(
        date128("do1 dat0.13s", 0x0, 0x3E53_331F);
        dato128("do1 dat1.13p", 0x0, 0xD542_7F11);
    ),
);
const DSABER_C140: RomRegionDesc = reg(
    "c140",
    0x200000,
    0x00,
    s2_entries!(
        b16("do voi-1a.voice1", 0x000000, 0x80000, 0xDADF_6A57);
        b16("do voi-2a.voice2", 0x100000, 0x80000, 0x8107_8E01);
    ),
);

// --- Final Lap ---
const FINALLAP_SLAVE: RomRegionDesc = reg(
    "slave",
    0x40000,
    0x00,
    s2_entries!(
        b16("fl1-sp0", 0x0, 0x10000, 0x2C5F_F15D);
        b16("fl1-sp1", 0x1, 0x10000, 0xEA9D_1A2E);
    ),
);
const FINALLAP_AUDIO_B: RomRegionDesc = reg(
    "audiocpu",
    0x20000,
    0x00,
    s2_entries!(
        plain("fl1-s0b", 0x0, 0x20000, 0xF5D7_6989);
    ),
);
const FINALLAP_AUDIO_A: RomRegionDesc = reg(
    "audiocpu",
    0x20000,
    0x00,
    s2_entries!(
        plain("fl1-s0", 0x0, 0x20000, 0x1F8F_F494);
    ),
);
const FINALLAP_SPR: RomRegionDesc = reg(
    "sprite",
    0x200000,
    0x00,
    s2_entries!(
        b32("obj-0b", 0x3, 0x80000, 0xC698_6523);
        b32("obj-1b", 0x2, 0x80000, 0x6AF7_D284);
        b32("obj-2b", 0x1, 0x80000, 0xDE45_CA8D);
        b32("obj-3b", 0x0, 0x80000, 0xDBA8_30A2);
    ),
);
const FINALLAP_TMAP_W: RomRegionDesc = reg(
    "c123tmap",
    0x400000,
    0x00,
    s2_entries!(
        gfx128("fl1-c0", 0x000000, 0xCD9D_2966);
        gfx128("fl1-c1", 0x080000, 0xB0EF_EC87);
        gfx128("fl1-c2", 0x100000, 0x263B_8E31);
        gfx128("fl1-c3", 0x180000, 0xC2C5_6743);
        gfx128("fl2-c4", 0x200000, 0x83C7_7A50);
        gfx128("fl1-c5", 0x280000, 0xAB89_DA77);
        gfx128("fl2-c6", 0x300000, 0x239B_D9A0);
    ),
);
const FINALLAP_TMAP_J: RomRegionDesc = reg(
    "c123tmap",
    0x400000,
    0x00,
    s2_entries!(
        gfx128("fl1-c0", 0x000000, 0xCD9D_2966);
        gfx128("fl1-c1", 0x080000, 0xB0EF_EC87);
        gfx128("fl1-c2", 0x100000, 0x263B_8E31);
        gfx128("fl1-c3", 0x180000, 0xC2C5_6743);
        gfx128("fl1-c4", 0x200000, 0xCDC1_DE2E);
        gfx128("fl1-c5", 0x280000, 0xAB89_DA77);
        gfx128("fl1-c6", 0x300000, 0x8E78_A3C3);
    ),
);
const FINALLAP_MASK_W: RomRegionDesc = reg(
    "c123tmap:mask",
    0x80000,
    0x00,
    s2_entries!(
        gfx128("fl2-sha", 0x0, 0x5FDA_0B6D);
    ),
);
const FINALLAP_MASK_J: RomRegionDesc = reg(
    "c123tmap:mask",
    0x80000,
    0x00,
    s2_entries!(
        gfx128("fl1_sha.bin", 0x0, 0xB7E1_C7A3);
    ),
);
const FINALLAP_CLUT: RomRegionDesc = reg(
    "c45_road:clut",
    0x100,
    0x00,
    s2_entries!(
        plain("fl1-3.5b", 0x0, 0x100, 0xD179_D99A);
    ),
);
const FINALLAP_C140: RomRegionDesc = reg(
    "c140",
    0x200000,
    0x00,
    s2_entries!(
        date128("fl1-v1", 0x000000, 0x86B2_1996);
        date128("fl1-v2", 0x100000, 0x6A16_4647);
    ),
);
const EMPTY_DATA_FF: RomRegionDesc = reg("data_rom", 0x200000, 0xFF, &[]);

// --- Final Lap 2 ---
const FINALAP2_SLAVE: RomRegionDesc = reg(
    "slave",
    0x40000,
    0x00,
    s2_entries!(
        b16("fls1_sp0b.11k", 0x0, 0x20000, 0x8BF1_5D9C);
        b16("fls1_sp1b.13k", 0x1, 0x20000, 0xC1A3_1086);
    ),
);
const FINALAP2_AUDIO: RomRegionDesc = reg(
    "audiocpu",
    0x20000,
    0x00,
    s2_entries!(
        plain("fls1_s0.7j", 0x0, 0x20000, 0xC07C_C10A);
    ),
);
const FINALAP2_SPR: RomRegionDesc = reg(
    "sprite",
    0x400000,
    0x00,
    s2_entries!(
        b32("fls_obj-0.4c", 0x000003, 0x80000, 0x3657_DD7A);
        b32("fls_obj-2.4a", 0x000002, 0x80000, 0x8AC9_33FD);
        b32("fls_obj-4.8c", 0x000001, 0x80000, 0xE7B9_89E6);
        b32("fls_obj-6.8a", 0x000000, 0x80000, 0x4936_583D);
        b32("fls_obj-1.2c", 0x200003, 0x80000, 0x3CEB_F419);
        b32("fls_obj-3.2a", 0x200002, 0x80000, 0x0959_ED55);
        b32("fls_obj-5.5c", 0x200001, 0x80000, 0xD74A_E0D3);
        b32("fls_obj-7.6a", 0x200000, 0x80000, 0x5CA6_8C93);
    ),
);
const FINALAP2_TMAP_W: RomRegionDesc = reg(
    "c123tmap",
    0x200000,
    0x00,
    s2_entries!(
        plain("fls2_chr-0.11n", 0x000000, 0x40000, 0x7BBD_A499);
        plain("fls2_chr-1.11p", 0x040000, 0x40000, 0xAC89_40E5);
        plain("fls_chr-2.11r",  0x080000, 0x40000, 0x1756_173D);
        plain("fls_chr-3.11s",  0x0C0000, 0x40000, 0x6903_2785);
        plain("fls_chr-4.9n",   0x100000, 0x40000, 0x8216_CF42);
        plain("fls2_chr-5.9p",  0x140000, 0x40000, 0xDC3E_8E1C);
        plain("fls2_chr-6.9r",  0x180000, 0x40000, 0x1EF4_BDDE);
        plain("fls2_chr-7.9s",  0x1C0000, 0x40000, 0x53DA_FCDE);
    ),
);
const FINALAP2_TMAP_J: RomRegionDesc = reg(
    "c123tmap",
    0x200000,
    0x00,
    s2_entries!(
        plain("fls_chr-0.11n", 0x000000, 0x40000, 0xFDC8_F3B6);
        plain("fls_chr-1.11p", 0x040000, 0x40000, 0xDD59_17D9);
        plain("fls_chr-2.11r", 0x080000, 0x40000, 0x1756_173D);
        plain("fls_chr-3.11s", 0x0C0000, 0x40000, 0x6903_2785);
        plain("fls_chr-4.9n",  0x100000, 0x40000, 0x8216_CF42);
        plain("fls_chr-5.9p",  0x140000, 0x40000, 0x099E_704C);
        plain("fls_chr-6.9r",  0x180000, 0x40000, 0xD97F_E308);
        plain("fls_chr-7.9s",  0x1C0000, 0x40000, 0xCC43_DEA8);
    ),
);
const FINALAP2_MASK_W: RomRegionDesc = reg(
    "c123tmap:mask",
    0x80000,
    0x00,
    s2_entries!(
        gfx256("fls2_sha.7n", 0x0, 0xF7B4_0A85);
    ),
);
const FINALAP2_MASK_J: RomRegionDesc = reg(
    "c123tmap:mask",
    0x80000,
    0x00,
    s2_entries!(
        gfx256("fls_sha.7n", 0x0, 0xF9CA_8962);
    ),
);
const FINALAP2_DATA_W: RomRegionDesc = reg(
    "data_rom",
    0x200000,
    0x00,
    s2_entries!(
        date256("fls2dat0.13s", 0x0, 0xF1AF_432C);
        dato256("fls2dat1.13p", 0x0, 0x8719_533E);
    ),
);
const FINALAP2_DATA_J: RomRegionDesc = reg(
    "data_rom",
    0x200000,
    0x00,
    s2_entries!(
        date256("fls1_dat0.13s", 0x0, 0x2F99_3682);
        dato256("fls1_dat1.13p", 0x0, 0x8719_533E);
    ),
);
const FINALAP2_C140: RomRegionDesc = reg(
    "c140",
    0x200000,
    0x00,
    s2_entries!(
        b16("fls_voi-1.3m", 0x000000, 0x80000, 0x590B_E52F);
        b16("fls_voi-2.3l", 0x100000, 0x80000, 0x204B_3C27);
    ),
);
const FINALAP2_NV: RomRegionDesc = reg(
    "nvram",
    0x2000,
    0xFF,
    s2_entries!(
        opt("finalap2.nv", 0x0, 0x2000, 0xC7AE_5D0A);
    ),
);

// --- Final Lap 3 ---
const FINALAP3_SLAVE: RomRegionDesc = reg(
    "slave",
    0x40000,
    0x00,
    s2_entries!(
        b16("flt1_sp0.11k", 0x0, 0x20000, 0xE804_CED1);
        b16("flt1_sp1.13k", 0x1, 0x20000, 0x3A2B_24EE);
    ),
);
const FINALAP3_AUDIO: RomRegionDesc = reg(
    "audiocpu",
    0x20000,
    0x00,
    s2_entries!(
        plain("flt1_snd0.7j", 0x0, 0x20000, 0x60B7_2AED);
    ),
);
const FINALAP3_SPR: RomRegionDesc = reg(
    "sprite",
    0x400000,
    0x00,
    s2_entries!(
        b32("flt_obj-0.4c", 0x000003, 0x80000, 0xEAB1_9EC6);
        b32("flt_obj-2.4a", 0x000002, 0x80000, 0x2A3B_7DED);
        b32("flt_obj-4.8c", 0x000001, 0x80000, 0x84AA_500C);
        b32("flt_obj-6.8a", 0x000000, 0x80000, 0x3311_8E63);
        b32("flt_obj-1.2c", 0x200003, 0x80000, 0x4EF3_7A51);
        b32("flt_obj-3.2a", 0x200002, 0x80000, 0xB86D_C7CD);
        b32("flt_obj-5.5c", 0x200001, 0x80000, 0x6A53_E603);
        b32("flt_obj-7.6a", 0x200000, 0x80000, 0xB52A_85E2);
    ),
);
const FINALAP3_TMAP_W: RomRegionDesc = reg(
    "c123tmap",
    0x200000,
    0x00,
    s2_entries!(
        plain("flt2_chr-0.11n", 0x000000, 0x40000, 0x5954_F270);
        plain("fltchr-1.11p",   0x040000, 0x40000, 0x2E68_D13C);
        plain("flt2_chr-2.11r", 0x080000, 0x40000, 0x98F3_B190);
        plain("fltchr-3.11s",   0x0C0000, 0x40000, 0xE9B0_5A1F);
        plain("fltchr-4.9n",    0x100000, 0x40000, 0x5AE4_3767);
        plain("fltchr-5.9p",    0x140000, 0x40000, 0xB5F4_E780);
        plain("fltchr-6.9r",    0x180000, 0x40000, 0x4B0B_AEA2);
        plain("fltchr-7.9s",    0x1C0000, 0x40000, 0x85DB_9E94);
    ),
);
const FINALAP3_TMAP_J: RomRegionDesc = reg(
    "c123tmap",
    0x200000,
    0x00,
    s2_entries!(
        plain("fltchr-0.11n", 0x000000, 0x40000, 0x97ED_5B62);
        plain("fltchr-1.11p", 0x040000, 0x40000, 0x2E68_D13C);
        plain("fltchr-2.11r", 0x080000, 0x40000, 0x43C3_ABF8);
        plain("fltchr-3.11s", 0x0C0000, 0x40000, 0xE9B0_5A1F);
        plain("fltchr-4.9n",  0x100000, 0x40000, 0x5AE4_3767);
        plain("fltchr-5.9p",  0x140000, 0x40000, 0xB5F4_E780);
        plain("fltchr-6.9r",  0x180000, 0x40000, 0x4B0B_AEA2);
        plain("fltchr-7.9s",  0x1C0000, 0x40000, 0x85DB_9E94);
    ),
);
const FINALAP3_MASK_W: RomRegionDesc = reg(
    "c123tmap:mask",
    0x80000,
    0x00,
    s2_entries!(
        gfx256("flt2_sha.7n", 0x0, 0x6986_565B);
    ),
);
const FINALAP3_MASK_J: RomRegionDesc = reg(
    "c123tmap:mask",
    0x80000,
    0x00,
    s2_entries!(
        gfx256("flt_sha.7n", 0x0, 0x211B_BD83);
    ),
);
const FINALAP3_DATA: RomRegionDesc = reg(
    "data_rom",
    0x200000,
    0x00,
    s2_entries!(
        date128("flt1_d0.13s", 0x0, 0x8000_4966);
        dato128("flt1_d1.13p", 0x0, 0xA2E9_3E8C);
    ),
);
const FINALAP3_CLUT: RomRegionDesc = reg(
    "c45_road:clut",
    0x100,
    0x00,
    s2_entries!(
        plain("fl1_3.5b", 0x0, 0x100, 0xD179_D99A);
    ),
);
const FINALAP3_C140: RomRegionDesc = reg(
    "c140",
    0x200000,
    0x00,
    s2_entries!(
        b16("flt_voi-1.3m", 0x000000, 0x80000, 0x4FC7_C0BA);
        b16("flt_voi-2.3l", 0x100000, 0x80000, 0x409C_62DF);
    ),
);
const FINALAP3_NV: RomRegionDesc = reg(
    "nvram",
    0x2000,
    0xFF,
    s2_entries!(
        opt("finalap3.nv", 0x0, 0x2000, 0xEFBC_6274);
    ),
);

// --- Four Trax ---
const FOURTRAX_SLAVE: RomRegionDesc = reg(
    "slave",
    0x40000,
    0x00,
    s2_entries!(
        b16("fx2_sp0.11k", 0x0, 0x20000, 0x4854_8E78);
        b16("fx2_sp1.13k", 0x1, 0x20000, 0xD286_1383);
    ),
);
const FOURTRAX_AUDIO: RomRegionDesc = reg(
    "audiocpu",
    0x20000,
    0x00,
    s2_entries!(
        plain("fx1_sd0.7j", 0x0, 0x20000, 0xACCC_C934);
    ),
);
const FOURTRAX_SPR: RomRegionDesc = reg(
    "sprite",
    0x400000,
    0x00,
    s2_entries!(
        b32("fx_obj-0.4c",  0x000003, 0x40000, 0x1AA6_0FFA);
        b32("fx_obj-1.3c",  0x100003, 0x40000, 0x7509_BC09);
        b32("fx_obj-2.2c",  0x200003, 0x40000, 0x243A_FFC7);
        b32("fx_obj-3.1c",  0x300003, 0x40000, 0xB7E5_D17D);
        b32("fx_obj-4.4a",  0x000002, 0x40000, 0x30AD_D52A);
        b32("fx_obj-5.3a",  0x100002, 0x40000, 0xE3CD_2776);
        b32("fx_obj-6.2a",  0x200002, 0x40000, 0xA2D5_CE4A);
        b32("fx_obj-7.1a",  0x300002, 0x40000, 0x4D91_C929);
        b32("fx_obj-8.8c",  0x000001, 0x40000, 0xB165_ACAB);
        b32("fx_obj-9.7c",  0x100001, 0x40000, 0x90F0_735B);
        b32("fx_obj-10.6c", 0x200001, 0x40000, 0x7A01_E86F);
        b32("fx_obj-11.5c", 0x300001, 0x40000, 0x514B_3FE5);
        b32("fx_obj-12.8a", 0x000000, 0x40000, 0xF5E2_3B78);
        b32("fx_obj-13.7a", 0x100000, 0x40000, 0x04A2_5007);
        b32("fx_obj-14.6a", 0x200000, 0x40000, 0xC165_8C77);
        b32("fx_obj-15.5a", 0x300000, 0x40000, 0x2BC9_09B3);
    ),
);
const FOURTRAX_MASK: RomRegionDesc = reg(
    "c123tmap:mask",
    0x80000,
    0x00,
    s2_entries!(
        gfx128("fx_sha.7n", 0x0, 0xF7AA_4AF7);
    ),
);
const FOURTRAX_DATA: RomRegionDesc = reg(
    "data_rom",
    0x200000,
    0x00,
    s2_entries!(
        date256("fx_dat0.13s", 0x000000, 0x63AB_F69B);
        dato256("fx_dat1.13p", 0x000000, 0x725B_ED14);
        date256("fx_dat2.13r", 0x100000, 0x71E4_A5A0);
        dato256("fx_dat3.13n", 0x100000, 0x6057_25F7);
    ),
);
const FOURTRAX_CLUT: RomRegionDesc = reg(
    "c45_road:clut",
    0x100,
    0x00,
    s2_entries!(
        plain("fx1_1.5b", 0x0, 0x100, 0x85FF_D753);
    ),
);
const FOURTRAX_C140: RomRegionDesc = reg(
    "c140",
    0x200000,
    0x00,
    s2_entries!(
        b16("fx_voi-1.3m", 0x0, 0x80000, 0x6173_364F);
    ),
);

// --- Marvel Land ---
const MARVLAND_SPR: RomRegionDesc = reg(
    "sprite",
    0x400000,
    0x00,
    s2_entries!(
        spr256("mv1-obj0.bin", 0x3, 0x73A2_9361);
        spr256("mv1-obj1.bin", 0x2, 0xABBE_4A99);
        spr256("mv1-obj2.bin", 0x1, 0x7536_59E0);
        spr256("mv1-obj3.bin", 0x0, 0xD1CE_7339);
    ),
);
const MARVLAND_TMAP: RomRegionDesc = reg(
    "c123tmap",
    0x400000,
    0x00,
    s2_entries!(
        gfx256("mv1-chr0.bin", 0x000000, 0x1C7E_8B4F);
        gfx256("mv1-chr1.bin", 0x080000, 0x01E4_CAFD);
        gfx256("mv1-chr2.bin", 0x100000, 0x198F_CC6F);
        gfx256("mv1-chr3.bin", 0x180000, 0xED6F_22A5);
    ),
);
const MARVLAND_ROZ: RomRegionDesc = reg(
    "s2roz",
    0x400000,
    0x00,
    s2_entries!(
        gfx128("mv1-roz0.bin", 0x000000, 0x7381_A5A9);
        gfx128("mv1-roz1.bin", 0x080000, 0xE899_482E);
        gfx128("mv1-roz2.bin", 0x100000, 0xDE14_1290);
        gfx128("mv1-roz3.bin", 0x180000, 0xE310_324D);
        gfx128("mv1-roz4.bin", 0x200000, 0x48DD_C5A9);
    ),
);
const MARVLAND_MASK: RomRegionDesc = reg(
    "c123tmap:mask",
    0x80000,
    0x00,
    s2_entries!(
        gfx256("mv1-sha.bin", 0x0, 0xA47D_B5D3);
    ),
);
const MARVLAND_C140: RomRegionDesc = reg(
    "c140",
    0x200000,
    0x00,
    s2_entries!(
        b16("mv1-voi1.bin", 0x0, 0x80000, 0xDE5C_AC09);
    ),
);

// --- Metal Hawk ---
const METLHAWK_SLAVE: RomRegionDesc = reg(
    "slave",
    0x40000,
    0x00,
    s2_entries!(
        b16("mh1sp0f.11k", 0x0, 0x10000, 0x2C14_1FEA);
        b16("mh1sp1f.13k", 0x1, 0x10000, 0x8CCF_98E0);
    ),
);
const METLHAWK_AUDIO: RomRegionDesc = reg(
    "audiocpu",
    0x20000,
    0x00,
    s2_entries!(
        plain("mh1s0.7j", 0x0, 0x20000, 0x79E0_54CF);
    ),
);
const METLHAWK_SPR: RomRegionDesc = reg(
    "sprite",
    0x400000,
    0x00,
    s2_entries!(
        spr256("mhobj-0.5d", 0x000000, 0x52AE_6620);
        spr256("mhobj-1.5b", 0x000001, 0x2C2A_1291);
        spr256("mhobj-2.6d", 0x000002, 0x6221_B927);
        spr256("mhobj-3.6b", 0x000003, 0xFD09_F2F1);
        spr256("mhobj-4.5c", 0x200000, 0xE359_0E1A);
        spr256("mhobj-5.5a", 0x200001, 0xB85C_0D07);
        spr256("mhobj-6.6c", 0x200002, 0x90C4_523D);
        spr256("mhobj-7.6a", 0x200003, 0xF00E_DB39);
    ),
);
const METLHAWK_TMAP: RomRegionDesc = reg(
    "c123tmap",
    0x400000,
    0x00,
    s2_entries!(
        gfx128("mhchr-0.11n", 0x000000, 0xE2DA_1B14);
        gfx128("mhchr-1.11p", 0x080000, 0x023C_78F9);
        gfx128("mhchr-2.11r", 0x100000, 0xECE4_7E91);
        gfx128("mh1c3.11s",   0x180000, 0x9303_AA7F);
    ),
);
const METLHAWK_ROZ: RomRegionDesc = reg(
    "c169roz",
    0x200000,
    0x00,
    s2_entries!(
        plain("mhr0z-0.2d", 0x000000, 0x40000, 0x30AD_E98F);
        plain("mhr0z-1.2c", 0x040000, 0x40000, 0xA7FF_F42A);
        plain("mhr0z-2.2b", 0x080000, 0x40000, 0x6ABE_C820);
        plain("mhr0z-3.2a", 0x0C0000, 0x40000, 0xD53C_EC6D);
        plain("mhr0z-4.3d", 0x100000, 0x40000, 0x9222_13E2);
        plain("mhr0z-5.3c", 0x140000, 0x40000, 0x7841_8A54);
        plain("mhr0z-6.3b", 0x180000, 0x40000, 0x6C74_977E);
        plain("mhr0z-7.3a", 0x1C0000, 0x40000, 0x68A1_9CBD);
    ),
);
const METLHAWK_MASK: RomRegionDesc = reg(
    "c123tmap:mask",
    0x80000,
    0x00,
    s2_entries!(
        gfx128("mh1sha.7n", 0x0, 0x6AC2_2294);
    ),
);
const METLHAWK_ROZMASK: RomRegionDesc = reg(
    "c169roz:mask",
    0x80000,
    0x00,
    s2_entries!(
        plain("mh-rzsh.bin", 0x0, 0x40000, 0x5090_B1CF);
    ),
);
const METLHAWK_DATA: RomRegionDesc = reg(
    "data_rom",
    0x200000,
    0x00,
    s2_entries!(
        date128("mh1d0.13s", 0x0, 0x8B17_8AC7);
        dato128("mh1d1.13p", 0x0, 0x1068_4FD6);
    ),
);
const METLHAWK_C140: RomRegionDesc = reg(
    "c140",
    0x200000,
    0x00,
    s2_entries!(
        b16("mhvoi-1.bin", 0x000000, 0x80000, 0x2723_D137);
        b16("mhvoi-2.bin", 0x100000, 0x80000, 0xDBC9_2D91);
    ),
);
const METLHAWK_NV: RomRegionDesc = reg(
    "nvram",
    0x2000,
    0xFF,
    s2_entries!(
        opt("metlhawk.nv", 0x0, 0x2000, 0x547C_B0DC);
    ),
);

// --- Mirai Ninja ---
const MIRNINJA_SLAVE: RomRegionDesc = reg(
    "slave",
    0x40000,
    0x00,
    s2_entries!(
        b16("mn1_spr0.bin", 0x0, 0x10000, 0x3F1A_17BE);
        b16("mn1_spr1.bin", 0x1, 0x10000, 0x2BC6_6F60);
    ),
);
const MIRNINJA_AUDIO: RomRegionDesc = reg(
    "audiocpu",
    0x20000,
    0x00,
    s2_entries!(
        plain("mn_snd0.bin", 0x0, 0x20000, 0x6AA1_AE84);
    ),
);
const MIRNINJA_SPR: RomRegionDesc = reg(
    "sprite",
    0x400000,
    0x00,
    s2_entries!(
        spr128("mn_obj0.bin", 0x000003, 0x6BD1_E290);
        spr128("mn_obj1.bin", 0x000002, 0x5E85_03BE);
        spr128("mn_obj2.bin", 0x000001, 0xA96D_9B45);
        spr128("mn_obj3.bin", 0x000000, 0x0086_EF8B);
        spr128("mn_obj4.bin", 0x200003, 0xB3F4_8755);
        spr128("mn_obj5.bin", 0x200002, 0xC21E_995B);
        spr128("mn_obj6.bin", 0x200001, 0xA052_C582);
        spr128("mn_obj7.bin", 0x200000, 0x1854_C6F5);
    ),
);
const MIRNINJA_TMAP: RomRegionDesc = reg(
    "c123tmap",
    0x400000,
    0x00,
    s2_entries!(
        gfx128("mn_chr0.bin", 0x000000, 0x4F66_DF26);
        gfx128("mn_chr1.bin", 0x080000, 0xF5DE_5EA7);
        gfx128("mn_chr2.bin", 0x100000, 0x9FF6_1924);
        gfx128("mn_chr3.bin", 0x180000, 0xBA20_8BF5);
        gfx128("mn_chr4.bin", 0x200000, 0x0EF0_0AFF);
        gfx128("mn_chr5.bin", 0x280000, 0x4CD9_D377);
        gfx128("mn_chr6.bin", 0x300000, 0x114A_CA76);
        gfx128("mn_chr7.bin", 0x380000, 0x2D57_05D3);
    ),
);
const MIRNINJA_ROZ: RomRegionDesc = reg(
    "s2roz",
    0x400000,
    0x00,
    s2_entries!(
        gfx128("mn_roz0.bin", 0x000000, 0x677A_4F25);
        gfx128("mn_roz1.bin", 0x080000, 0xF00A_E572);
    ),
);
const MIRNINJA_MASK: RomRegionDesc = reg(
    "c123tmap:mask",
    0x80000,
    0x00,
    s2_entries!(
        gfx128("mn_sha.bin", 0x0, 0xC28A_F90F);
    ),
);
const MIRNINJA_DATA: RomRegionDesc = reg(
    "data_rom",
    0x200000,
    0x00,
    s2_entries!(
        date128("mn1_dat0.13s", 0x0, 0x104B_CCA8);
        dato128("mn1_dat1.13p", 0x0, 0xD2A9_18FB);
    ),
);
const MIRNINJA_C140: RomRegionDesc = reg(
    "c140",
    0x200000,
    0x00,
    s2_entries!(
        b16("mn_voi1.bin", 0x000000, 0x80000, 0x2CA3_573C);
        b16("mn_voi2.bin", 0x100000, 0x80000, 0x466C_3B47);
    ),
);

// --- Ordyne ---
const ORDYNE_SLAVE: RomRegionDesc = reg(
    "slave",
    0x40000,
    0x00,
    s2_entries!(
        b16("or1_sp0.spr0", 0x0, 0x10000, 0x01EF_6638);
        b16("or1_sp1.spr1", 0x1, 0x10000, 0xB632_ADC3);
    ),
);
const ORDYNE_AUDIO: RomRegionDesc = reg(
    "audiocpu",
    0x20000,
    0x00,
    s2_entries!(
        plain("or1_sd.snd0", 0x0, 0x20000, 0xC41E_5D22);
    ),
);
const ORDYNE_SPR: RomRegionDesc = reg(
    "sprite",
    0x400000,
    0x00,
    s2_entries!(
        spr128("or_obj-0.obj0", 0x000003, 0x67B2_B9E4);
        spr128("or_obj-1.obj1", 0x000002, 0x8A54_FA5E);
        spr128("or_obj-2.obj2", 0x000001, 0xA2C1_CCA0);
        spr128("or_obj-3.obj3", 0x000000, 0xE0AD_292C);
        spr128("or_obj-4.obj4", 0x200003, 0x7AEF_BA59);
        spr128("or_obj-5.obj5", 0x200002, 0xE402_5BE9);
        spr128("or_obj-6.obj6", 0x200001, 0xE284_C30C);
        spr128("or_obj-7.obj7", 0x200000, 0x262B_7112);
    ),
);
const ORDYNE_TMAP_E: RomRegionDesc = reg(
    "c123tmap",
    0x400000,
    0x00,
    s2_entries!(
        gfx128("or_chr-0.chr0", 0x000000, 0xE7C4_7934);
        gfx128("or_chr-1.chr1", 0x080000, 0x874B_332D);
        gfx128("or_chr-3.chr3", 0x180000, 0x5471_A834);
        gfx128("or_chr-5.chr5", 0x280000, 0xA7D3_A296);
        gfx128("or_chr-6.chr6", 0x300000, 0x3ADC_09C8);
        gfx128("or2_chr7.chr7", 0x380000, 0x8C0D_2AB7);
    ),
);
const ORDYNE_TMAP_J: RomRegionDesc = reg(
    "c123tmap",
    0x400000,
    0x00,
    s2_entries!(
        gfx128("or_chr-0.chr0", 0x000000, 0xE7C4_7934);
        gfx128("or_chr-1.chr1", 0x080000, 0x874B_332D);
        gfx128("or_chr-3.chr3", 0x180000, 0x5471_A834);
        gfx128("or_chr-5.chr5", 0x280000, 0xA7D3_A296);
        gfx128("or_chr-6.chr6", 0x300000, 0x3ADC_09C8);
        gfx128("or_chr-7.chr7", 0x380000, 0xF050_A152);
    ),
);
const ORDYNE_ROZ: RomRegionDesc = reg(
    "s2roz",
    0x400000,
    0x00,
    s2_entries!(
        gfx128("or_roz-0.roz0", 0x000000, 0xC88A_9E6B);
        gfx128("or_roz-1.roz1", 0x080000, 0xC20C_C749);
        gfx128("or_roz-2.roz2", 0x100000, 0x148C_9866);
        gfx128("or_roz-3.roz3", 0x180000, 0x4E72_7B7E);
        gfx128("or_roz-4.roz4", 0x200000, 0x17B0_4396);
    ),
);
const ORDYNE_MASK: RomRegionDesc = reg(
    "c123tmap:mask",
    0x80000,
    0x00,
    s2_entries!(
        gfx128("or_shape.shape", 0x0, 0x7AEC_9DEE);
    ),
);
const ORDYNE_DATA: RomRegionDesc = reg(
    "data_rom",
    0x200000,
    0x00,
    s2_entries!(
        date128("or1_d0.13s", 0x0, 0xDE21_4F7A);
        dato128("or1_d1.13p", 0x0, 0x25E3_E6C8);
    ),
);
const ORDYNE_C140: RomRegionDesc = reg(
    "c140",
    0x200000,
    0x00,
    s2_entries!(
        b16("or_voi1.voice1", 0x000000, 0x80000, 0x369E_0BCA);
        b16("or_voi2.voice2", 0x100000, 0x80000, 0x9F4C_D7B5);
    ),
);

// --- Phelios ---
const PHELIOS_SLAVE: RomRegionDesc = reg(
    "slave",
    0x40000,
    0x00,
    s2_entries!(
        b16("ps2_spr0.spr0", 0x0, 0x10000, 0xE9C6_987E);
        b16("ps2_spr1.spr1", 0x1, 0x10000, 0x02B0_74FB);
    ),
);
const PHELIOS_AUDIO: RomRegionDesc = reg(
    "audiocpu",
    0x20000,
    0x00,
    s2_entries!(
        plain("ps2_snd0.snd0", 0x0, 0x20000, 0xDA69_4838);
    ),
);
const PHELIOS_SPR: RomRegionDesc = reg(
    "sprite",
    0x400000,
    0x00,
    s2_entries!(
        spr256("ps_obj-0.obj0", 0x000003, 0xF323_DB2B);
        spr256("ps_obj-1.obj1", 0x000002, 0xFAF7_C2F5);
        spr256("ps_obj-2.obj2", 0x000001, 0x8281_78BA);
        spr256("ps_obj-3.obj3", 0x000000, 0xE847_71C8);
        spr256("ps_obj-4.obj4", 0x200003, 0x81EA_86C6);
        spr256("ps_obj-5.obj5", 0x200002, 0xAAEB_D51A);
        spr256("ps_obj-6.obj6", 0x200001, 0x032E_A497);
        spr256("ps_obj-7.obj7", 0x200000, 0xF618_3B36);
    ),
);
const PHELIOS_TMAP: RomRegionDesc = reg(
    "c123tmap",
    0x400000,
    0x00,
    s2_entries!(
        gfx128("ps_chr-0.chr0", 0x000000, 0x668B_6670);
        gfx128("ps_chr-1.chr1", 0x080000, 0x80C3_0742);
        gfx128("ps_chr-2.chr2", 0x100000, 0xF4E1_1BF7);
        gfx128("ps_chr-3.chr3", 0x180000, 0x97A9_3DC5);
        gfx128("ps_chr-4.chr4", 0x200000, 0x81D9_65BF);
        gfx128("ps_chr-5.chr5", 0x280000, 0x8CA7_2D35);
        gfx128("ps_chr-6.chr6", 0x300000, 0xDA35_43A9);
    ),
);
const PHELIOS_ROZ: RomRegionDesc = reg(
    "s2roz",
    0x400000,
    0x00,
    s2_entries!(
        gfx128("ps_roz-0.roz0", 0x000000, 0x6804_3D7E);
        gfx128("ps_roz-1.roz1", 0x080000, 0x0298_02B4);
        gfx128("ps_roz-2.roz2", 0x100000, 0xBF0B_76DC);
        gfx128("ps_roz-3.roz3", 0x180000, 0x9C82_1455);
        gfx128("ps_roz-4.roz4", 0x200000, 0x63A3_9B7A);
        gfx128("ps_roz-5.roz5", 0x280000, 0xFC5A_99D0);
        gfx128("ps_roz-6.roz6", 0x300000, 0xA2A1_7587);
    ),
);
const PHELIOS_MASK: RomRegionDesc = reg(
    "c123tmap:mask",
    0x80000,
    0x00,
    s2_entries!(
        gfx128("ps_shape.shape", 0x0, 0x58E2_6FCF);
    ),
);
const PHELIOS_DATA: RomRegionDesc = reg(
    "data_rom",
    0x200000,
    0x00,
    s2_entries!(
        date128("ps2_dat0.13s", 0x0, 0xEE41_94B0);
        dato128("ps2_dat1.13p", 0x0, 0x5B22_D714);
    ),
);
const PHELIOS_C140: RomRegionDesc = reg(
    "c140",
    0x200000,
    0x00,
    s2_entries!(
        b16("ps_voi-1.voice1", 0x0, 0x80000, 0xF673_76ED);
    ),
);

// --- Rolling Thunder 2 ---
const RTHUN2_AUDIO: RomRegionDesc = reg(
    "audiocpu",
    0x40000,
    0x00,
    s2_entries!(
        plain("rts1_snd0.7j", 0x00000, 0x20000, 0x55B7_562A);
        plain("rts1_snd1.7g", 0x20000, 0x20000, 0x0044_5A4F);
    ),
);
const RTHUN2_SPR: RomRegionDesc = reg(
    "sprite",
    0x400000,
    0x00,
    s2_entries!(
        b32("rts_obj0.5b", 0x3, 0x80000, 0xE5CB_82C1);
        b32("rts_obj1.4b", 0x2, 0x80000, 0x19EB_E9FD);
        b32("rts_obj2.5d", 0x1, 0x80000, 0x455C_4A2F);
        b32("rts_obj3.4d", 0x0, 0x80000, 0xFDCA_E8A9);
    ),
);
const RTHUN2_TMAP: RomRegionDesc = reg(
    "c123tmap",
    0x400000,
    0x00,
    s2_entries!(
        plain("rts_chr0.11n", 0x000000, 0x80000, 0x6F0E_9A68);
        plain("rts_chr1.11p", 0x080000, 0x80000, 0x15E4_4ADC);
    ),
);
const RTHUN2_ROZ: RomRegionDesc = reg(
    "s2roz",
    0x400000,
    0x00,
    s2_entries!(
        plain("rts_roz0.1a", 0x0, 0x80000, 0x482D_0554);
    ),
);
const RTHUN2_MASK: RomRegionDesc = reg(
    "c123tmap:mask",
    0x80000,
    0x00,
    s2_entries!(
        plain("rts_sha0.7n", 0x0, 0x80000, 0xCF58_FBBE);
    ),
);
const RTHUN2_DATA: RomRegionDesc = reg(
    "data_rom",
    0x200000,
    0x00,
    s2_entries!(
        date128("rts1_data0.13s", 0x000000, 0x0BAF_44EE);
        dato128("rts1_data1.13p", 0x000000, 0x58A8_DAAC);
        date128("rts1_data2.13r", 0x100000, 0x8E85_0A2A);
    ),
);
const RTHUN2_C140: RomRegionDesc = reg(
    "c140",
    0x200000,
    0x00,
    s2_entries!(
        b16("rts_voi1.3m", 0x000000, 0x80000, 0xE420_27CD);
        b16("rts_voi2.3l", 0x100000, 0x80000, 0x0C4C_2B66);
    ),
);

// --- Steel Gunner ---
const SGUNNER_SLAVE: RomRegionDesc = reg(
    "slave",
    0x40000,
    0x00,
    s2_entries!(
        b16("sn1spr0.11k", 0x0, 0x10000, 0x4638_B512);
        b16("sn1spr1.13k", 0x1, 0x10000, 0xE8B1_EE73);
    ),
);
const SGUNNER_AUDIO: RomRegionDesc = reg(
    "audiocpu",
    0x20000,
    0x00,
    s2_entries!(
        plain("sn1_snd0.8j", 0x0, 0x20000, 0xBDF3_6D44);
    ),
);
const SGUNNER_SPR: RomRegionDesc = reg(
    "c355spr",
    0x400000,
    0x00,
    s2_entries!(
        b32("sn_obj0.8c",  0x000000, 0x80000, 0xBBAE_38F7);
        b32("sn_obj1.12c", 0x000001, 0x80000, 0x4DFA_CB51);
        b32("sn_obj2.10c", 0x000002, 0x80000, 0x313A_308F);
        b32("sn_obj3.14c", 0x000003, 0x80000, 0xD7C3_40F6);
        b32("sn_obj4.9c",  0x200000, 0x80000, 0x82FD_AA06);
        b32("sn_obj5.13c", 0x200001, 0x80000, 0x8700_A8A4);
        b32("sn_obj6.11c", 0x200002, 0x80000, 0x9C65_04F7);
        b32("sn_obj7.15c", 0x200003, 0x80000, 0xCD13_56C0);
    ),
);
const SGUNNER_TMAP: RomRegionDesc = reg(
    "c123tmap",
    0x200000,
    0x00,
    s2_entries!(
        plain("sn_chr0.11n", 0x000000, 0x80000, 0xB433_C37B);
        plain("sn_chr1.11p", 0x080000, 0x80000, 0xB7DD_41F9);
    ),
);
const SGUNNER_MASK: RomRegionDesc = reg(
    "c123tmap:mask",
    0x80000,
    0x00,
    s2_entries!(
        plain("sn_sha0.8n", 0x0, 0x80000, 0x01E2_0999);
    ),
);
const SGUNNER_DATA: RomRegionDesc = reg(
    "data_rom",
    0x200000,
    0x00,
    s2_entries!(
        date128("sn1_dat0.13s", 0x0, 0x72BF_ECA8);
        dato128("sn1_dat1.13p", 0x0, 0x99B3_E653);
    ),
);
const SGUNNER_C140: RomRegionDesc = reg(
    "c140",
    0x200000,
    0x00,
    s2_entries!(
        b16("sn_voi1.3m", 0x000000, 0x80000, 0x464E_616D);
        b16("sn_voi2.3l", 0x100000, 0x80000, 0x8C32_51B5);
    ),
);
const SGUNNER_NV: RomRegionDesc = reg(
    "nvram",
    0x2000,
    0xFF,
    s2_entries!(
        opt("sgunner.nv", 0x0, 0x2000, 0x1060_26F8);
    ),
);

// --- Steel Gunner 2 ---
const SGUNNER2_SLAVE: RomRegionDesc = reg(
    "slave",
    0x40000,
    0x00,
    s2_entries!(
        b16("sns_spr0.bin", 0x0, 0x10000, 0xE5E4_0ED0);
        b16("sns_spr1.bin", 0x1, 0x10000, 0x3A85_A5E9);
    ),
);
const SGUNNER2_AUDIO: RomRegionDesc = reg(
    "audiocpu",
    0x20000,
    0x00,
    s2_entries!(
        plain("sns_snd0.bin", 0x0, 0x20000, 0xF079_CD32);
    ),
);
const SGUNNER2_SPR: RomRegionDesc = reg(
    "c355spr",
    0x400000,
    0x00,
    s2_entries!(
        b32("sns_obj0.bin", 0x000000, 0x80000, 0xC762_445C);
        b32("sns_obj1.bin", 0x000001, 0x80000, 0xE9E3_79D8);
        b32("sns_obj2.bin", 0x000002, 0x80000, 0x0D07_6F6C);
        b32("sns_obj3.bin", 0x000003, 0x80000, 0x0FB0_1E8B);
        b32("sns_obj4.bin", 0x200000, 0x80000, 0x0B1B_E894);
        b32("sns_obj5.bin", 0x200001, 0x80000, 0x416B_14E1);
        b32("sns_obj6.bin", 0x200002, 0x80000, 0xC2E9_4ED2);
        b32("sns_obj7.bin", 0x200003, 0x80000, 0xFC1F_26AF);
    ),
);
const SGUNNER2_TMAP: RomRegionDesc = reg(
    "c123tmap",
    0x400000,
    0x00,
    s2_entries!(
        plain("sns_chr0.bin", 0x000000, 0x80000, 0xCDC4_2B61);
        plain("sns_chr1.bin", 0x080000, 0x80000, 0x42D4_CBB7);
        plain("sns_chr2.bin", 0x100000, 0x80000, 0x7DBA_A14E);
        plain("sns_chr3.bin", 0x180000, 0x80000, 0xB562_FF72);
    ),
);
const SGUNNER2_MASK: RomRegionDesc = reg(
    "c123tmap:mask",
    0x80000,
    0x00,
    s2_entries!(
        plain("sns_sha0.bin", 0x0, 0x80000, 0x0374_FD67);
    ),
);
const SGUNNER2_DATA: RomRegionDesc = reg(
    "data_rom",
    0x200000,
    0x00,
    s2_entries!(
        date128("sns_dat0.13s", 0x000000, 0x4829_5D93);
        dato128("sns_dat1.13p", 0x000000, 0xB44C_C656);
        date128("sns_dat2.13r", 0x100000, 0xCA2A_E645);
        dato128("sns_dat3.13n", 0x100000, 0x203B_B018);
    ),
);
const SGUNNER2_C140: RomRegionDesc = reg(
    "c140",
    0x200000,
    0x00,
    s2_entries!(
        b16("sns_voi1.bin", 0x000000, 0x80000, 0x219C_97F7);
        b16("sns_voi2.bin", 0x100000, 0x80000, 0x562E_C86B);
    ),
);

// --- Super World Stadium series ---
const SWS_SLAVE: RomRegionDesc = reg(
    "slave",
    0x40000,
    0x00,
    s2_entries!(
        b16("sst1spr0.bin", 0x0, 0x20000, 0x9777_EE2F);
        b16("sst1spr1.bin", 0x1, 0x20000, 0x27A3_5C69);
    ),
);
const SWS_AUDIO: RomRegionDesc = reg(
    "audiocpu",
    0x20000,
    0x00,
    s2_entries!(
        plain("sst1snd0.bin", 0x0, 0x20000, 0x8FC4_5114);
    ),
);
const SWS_C140: RomRegionDesc = reg(
    "c140",
    0x200000,
    0x00,
    s2_entries!(
        b16("ss_voi1.bin", 0x0, 0x80000, 0x503E_51B7);
    ),
);
const SWS92_SPR: RomRegionDesc = reg(
    "sprite",
    0x400000,
    0x00,
    s2_entries!(
        b32("sss_obj0.bin", 0x3, 0x80000, 0x375E_8F1F);
        b32("sss_obj1.bin", 0x2, 0x80000, 0x675C_1014);
        b32("sss_obj2.bin", 0x1, 0x80000, 0xBDC5_5F1C);
        b32("sss_obj3.bin", 0x0, 0x80000, 0xE32A_C432);
    ),
);
const SWS92_TMAP: RomRegionDesc = reg(
    "c123tmap",
    0x400000,
    0x00,
    s2_entries!(
        plain("sss_chr0.bin", 0x000000, 0x80000, 0x1D28_76F2);
        plain("sss_chr6.bin", 0x300000, 0x80000, 0x354F_0ED2);
        plain("sss_chr7.bin", 0x380000, 0x80000, 0x4032_F4C1);
    ),
);
const SWS92_ROZ: RomRegionDesc = reg(
    "s2roz",
    0x400000,
    0x00,
    s2_entries!(
        plain("ss_roz0.bin",  0x000000, 0x80000, 0x40CE_9A58);
        plain("ss_roz1.bin",  0x080000, 0x80000, 0xC989_02FF);
        plain("sss_roz2.bin", 0x100000, 0x80000, 0xC985_5C10);
    ),
);
const SWS92_MASK: RomRegionDesc = reg(
    "c123tmap:mask",
    0x80000,
    0x00,
    s2_entries!(
        plain("sss_sha0.bin", 0x0, 0x80000, 0xB71A_731A);
    ),
);

// --- Suzuka 8 Hours ---
const SUZUKA_SLAVE: RomRegionDesc = reg(
    "slave",
    0x40000,
    0x00,
    s2_entries!(
        b16("eh1-sp0.bin", 0x0, 0x20000, 0x4A8C_4709);
        b16("eh1-sp1.bin", 0x1, 0x20000, 0x2256_B14E);
    ),
);
const SUZUKA_AUDIO: RomRegionDesc = reg(
    "audiocpu",
    0x20000,
    0x00,
    s2_entries!(
        plain("eh1-snd0.bin", 0x0, 0x20000, 0x3674_8D3C);
    ),
);
const SUZUKA_SPR: RomRegionDesc = reg(
    "c355spr",
    0x400000,
    0x00,
    s2_entries!(
        b32("eh1-obj0.bin", 0x000000, 0x80000, 0x864B_6816);
        b32("eh1-obj1.bin", 0x000001, 0x80000, 0xD492_1C35);
        b32("eh1-obj2.bin", 0x000002, 0x80000, 0x966D_3F19);
        b32("eh1-obj3.bin", 0x000003, 0x80000, 0x7D25_3CBE);
        b32("eh1-obj4.bin", 0x200000, 0x80000, 0xCDE1_3867);
        b32("eh1-obj5.bin", 0x200001, 0x80000, 0x9F21_0546);
        b32("eh1-obj6.bin", 0x200002, 0x80000, 0x6019_FC8C);
        b32("eh1-obj7.bin", 0x200003, 0x80000, 0x0BD9_66B8);
    ),
);
const SUZUKA_DATA: RomRegionDesc = reg(
    "data_rom",
    0x200000,
    0x00,
    s2_entries!(
        date256("eh1-d0.13s", 0x000000, 0xB43E_5DFA);
        dato256("eh1-d1.13p", 0x000000, 0x9825_D5BF);
        dato256("eh1-d3.13n", 0x100000, 0xF46D_301F);
    ),
);
const SUZUKA_CLUT: RomRegionDesc = reg(
    "c45_road:clut",
    0x100,
    0x00,
    s2_entries!(
        plain("ehs1_landdt.10w", 0x0, 0x100, 0xCDE7_E8A6);
    ),
);
const SUZUKA_C140: RomRegionDesc = reg(
    "c140",
    0x200000,
    0x00,
    s2_entries!(
        b16("eh1-voi1.bin", 0x000000, 0x80000, 0x71E5_34D3);
        b16("eh1-voi2.bin", 0x100000, 0x80000, 0x3E20_DF8E);
    ),
);

// --- Suzuka 8 Hours 2 ---
const SUZUKA2_SLAVE: RomRegionDesc = reg(
    "slave",
    0x40000,
    0x00,
    s2_entries!(
        b16("ehs1-sp0.11k", 0x0, 0x20000, 0x9CA9_67BC);
        b16("ehs1-sp1.13k", 0x1, 0x20000, 0xF25B_FAAA);
    ),
);
const SUZUKA2_AUDIO: RomRegionDesc = reg(
    "audiocpu",
    0x20000,
    0x00,
    s2_entries!(
        plain("ehs1-snd0.7j", 0x0, 0x20000, 0xFC95_993B);
    ),
);
const SUZUKA2_SPR: RomRegionDesc = reg(
    "c355spr",
    0x400000,
    0x00,
    s2_entries!(
        b32("ehs1-obj0.3p", 0x000000, 0x80000, 0xA0AC_F307);
        b32("ehs1-obj1.3w", 0x000001, 0x80000, 0xCA78_0B44);
        b32("ehs1-obj2.3t", 0x000002, 0x80000, 0x83B4_5AFE);
        b32("ehs1-obj3.3y", 0x000003, 0x80000, 0x360C_03A8);
        b32("ehs1-obj4.3s", 0x200000, 0x80000, 0x4E50_3CA5);
        b32("ehs1-obj5.3x", 0x200001, 0x80000, 0x5405_F2D9);
        b32("ehs1-obj6.3j", 0x200002, 0x80000, 0xF5FC_8B23);
        b32("ehs1-obj7.3z", 0x200003, 0x80000, 0xDA6B_F51B);
    ),
);
const SUZUKA2_TMAP: RomRegionDesc = reg(
    "c123tmap",
    0x400000,
    0x00,
    s2_entries!(
        plain("ehs1-chr0.11n", 0x000000, 0x80000, 0x844E_FE0D);
        plain("ehs1-chr1.11p", 0x080000, 0x80000, 0xE848_0A6D);
        plain("ehs1-chr2.11r", 0x100000, 0x80000, 0xACE2_D871);
        plain("ehs1-chr3.11s", 0x180000, 0x80000, 0xC168_0818);
        plain("ehs1-chr4.9n",  0x200000, 0x80000, 0x82E8_C1D5);
        plain("ehs1-chr5.9p",  0x280000, 0x80000, 0x9448_537C);
        plain("ehs1-chr6.9r",  0x300000, 0x80000, 0x2D1C_01AD);
        plain("ehs1-chr7.9s",  0x380000, 0x80000, 0x18DD_8676);
    ),
);
const SUZUKA2_MASK: RomRegionDesc = reg(
    "c123tmap:mask",
    0x80000,
    0x00,
    s2_entries!(
        plain("ehs1-sha0.7n", 0x0, 0x80000, 0x0F0E_2DBF);
    ),
);
const SUZUKA2_DATA: RomRegionDesc = reg(
    "data_rom",
    0x200000,
    0x00,
    s2_entries!(
        b16("ehs1-dat0.13s", 0x000000, 0x80000, 0x12A2_02FB);
        b16("ehs1-dat1.13p", 0x000001, 0x80000, 0x9179_0905);
        b16("ehs1-dat2.13r", 0x100000, 0x80000, 0x087D_A1F3);
        b16("ehs1-dat3.13n", 0x100001, 0x80000, 0x85AE_CB3F);
    ),
);
const SUZUKA2_CLUT: RomRegionDesc = reg(
    "c45_road:clut",
    0x100,
    0x00,
    s2_entries!(
        plain("ehs1-landdt.10w", 0x0, 0x100, 0xCDE7_E8A6);
    ),
);
const SUZUKA2_C140: RomRegionDesc = reg(
    "c140",
    0x200000,
    0x00,
    s2_entries!(
        b16("ehs1-voi1.3m", 0x000000, 0x80000, 0xBF94_EB42);
        b16("ehs1-voi2.3l", 0x100000, 0x80000, 0x0E42_7604);
    ),
);

// --- Kyuukai Douchuuki ---
const KYUKAIDK_SLAVE: RomRegionDesc = reg(
    "slave",
    0x40000,
    0x00,
    s2_entries!(
        b16("ky1_sp0.bin", 0x0, 0x10000, 0x4B4D_2385);
        b16("ky1_sp1.bin", 0x1, 0x10000, 0xBD33_68CD);
    ),
);
const KYUKAIDK_AUDIO: RomRegionDesc = reg(
    "audiocpu",
    0x20000,
    0x00,
    s2_entries!(
        plain("ky1_s0.bin", 0x0, 0x20000, 0x27AE_A3E9);
    ),
);
const KYUKAIDK_SPR: RomRegionDesc = reg(
    "sprite",
    0x400000,
    0x00,
    s2_entries!(
        b32("ky1_o0.bin", 0x3, 0x80000, 0xEBEC_5132);
        b32("ky1_o1.bin", 0x2, 0x80000, 0xFDE7_E5AE);
        b32("ky1_o2.bin", 0x1, 0x80000, 0x2A18_1698);
        b32("ky1_o3.bin", 0x0, 0x80000, 0x71FC_D3A6);
    ),
);
const KYUKAIDK_TMAP: RomRegionDesc = reg(
    "c123tmap",
    0x400000,
    0x00,
    s2_entries!(
        gfx128("ky1_c0.bin", 0x000000, 0x7BD6_9A2D);
        gfx128("ky1_c1.bin", 0x080000, 0x66A6_23FE);
        gfx128("ky1_c2.bin", 0x100000, 0xE84B_3DFD);
        gfx128("ky1_c3.bin", 0x180000, 0x69E6_7C86);
    ),
);
const KYUKAIDK_ROZ: RomRegionDesc = reg(
    "s2roz",
    0x400000,
    0x00,
    s2_entries!(
        gfx256("ky1_r0.bin", 0x000000, 0x9213_E8C4);
        gfx256("ky1_r1.bin", 0x080000, 0x97D1_A641);
        gfx256("ky1_r2.bin", 0x100000, 0x39B5_8792);
        gfx256("ky1_r3.bin", 0x180000, 0x90C6_0D92);
    ),
);
const KYUKAIDK_MASK: RomRegionDesc = reg(
    "c123tmap:mask",
    0x80000,
    0x00,
    s2_entries!(
        gfx128("ky1_sha.bin", 0x0, 0x380A_20D7);
    ),
);
const KYUKAIDK_DATA: RomRegionDesc = reg(
    "data_rom",
    0x200000,
    0x00,
    s2_entries!(
        date128("ky1_d0.13s", 0x000000, 0xC9CF_399D);
        dato128("ky1_d1.13p", 0x000000, 0x6D4F_21B9);
        date128("ky1_d2.13r", 0x100000, 0xEB6D_19C8);
        dato128("ky1_d3.13n", 0x100000, 0x9567_4701);
    ),
);
const KYUKAIDK_C140: RomRegionDesc = reg(
    "c140",
    0x200000,
    0x00,
    s2_entries!(
        b16("ky1_v1.bin", 0x0, 0x80000, 0x5FF8_1AEC);
    ),
);

// --- Bubble Trouble ---
const BUBBLETR_SLAVE: RomRegionDesc = reg(
    "slave",
    0x40000,
    0x00,
    s2_entries!(
        b16("bt1-spr0.11k", 0x0, 0x10000, 0xB507_B00A);
        b16("bt1-spr1.13k", 0x1, 0x10000, 0x4F35_540F);
    ),
);
const BUBBLETR_AUDIO: RomRegionDesc = reg(
    "audiocpu",
    0x20000,
    0x00,
    s2_entries!(
        plain("bt1-snd0.7j", 0x0, 0x20000, 0x46A5_C625);
    ),
);
const BUBBLETR_SPR: RomRegionDesc = reg(
    "sprite",
    0x400000,
    0x00,
    s2_entries!(
        b32("bt1-obj0.5b", 0x3, 0x80000, 0x16B5_DC04);
        b32("bt1-obj1.4b", 0x2, 0x80000, 0xAE37_A969);
        b32("bt1-obj2.5d", 0x1, 0x80000, 0x75F7_4871);
        b32("bt1-obj3.4d", 0x0, 0x80000, 0x7FB2_3C05);
    ),
);
const BUBBLETR_TMAP: RomRegionDesc = reg(
    "c123tmap",
    0x200000,
    0x00,
    s2_entries!(
        plain("bt1-chr0.11n", 0x0, 0x80000, 0x1157_4C30);
    ),
);
const BUBBLETR_MASK: RomRegionDesc = reg(
    "c123tmap:mask",
    0x80000,
    0x00,
    s2_entries!(
        plain("bt1-sha0.7n", 0x0, 0x80000, 0xDC46_64DF);
    ),
);
const BUBBLETR_DATA: RomRegionDesc = reg(
    "data_rom",
    0x200000,
    0xFF,
    s2_entries!(
        date128("bt1_dat0.13s", 0x0, 0x1001_A14E);
        dato128("bt1_dat1.13p", 0x0, 0x7DE6_A839);
    ),
);
const BUBBLETR_C140: RomRegionDesc = reg(
    "c140",
    0x200000,
    0x00,
    s2_entries!(
        b16("bt1-voi1.3m", 0x0, 0x80000, 0x08B3_A089);
    ),
);
const BUBBLETR_NV: RomRegionDesc = reg(
    "nvram",
    0x2000,
    0xFF,
    s2_entries!(
        opt("bubbletr.nv", 0x0, 0x2000, 0x75AC_E624);
    ),
);

// --- Lucky & Wild ---
const LUCKYWLD_SLAVE: RomRegionDesc = reg(
    "slave",
    0x40000,
    0x00,
    s2_entries!(
        b16("lw1sp0.11k", 0x0, 0x20000, 0x1EED_12CB);
        b16("lw1sp1.13k", 0x1, 0x20000, 0x5350_33BC);
    ),
);
const LUCKYWLD_AUDIO: RomRegionDesc = reg(
    "audiocpu",
    0x20000,
    0x00,
    s2_entries!(
        plain("lw1snd0.7j", 0x0, 0x20000, 0xCC83_C6B6);
    ),
);
const LUCKYWLD_SPR: RomRegionDesc = reg(
    "c355spr",
    0x400000,
    0x00,
    s2_entries!(
        b32("lw1obj0.3p", 0x000000, 0x80000, 0x2148_5830);
        b32("lw1obj1.3w", 0x000001, 0x80000, 0xD643_7A82);
        b32("lw1obj2.3t", 0x000002, 0x80000, 0xCEB6_F516);
        b32("lw1obj3.3y", 0x000003, 0x80000, 0x5D32_C7E9);
        b32("lw1obj4.3s", 0x200000, 0x80000, 0x0050_458A);
        b32("lw1obj5.3x", 0x200001, 0x80000, 0xCBC0_8F46);
        b32("lw1obj6.3u", 0x200002, 0x80000, 0x2974_0C88);
        b32("lw1obj7.3z", 0x200003, 0x80000, 0x8CBD_62B4);
    ),
);
const LUCKYWLD_TMAP: RomRegionDesc = reg(
    "c123tmap",
    0x400000,
    0x00,
    s2_entries!(
        plain("lw1chr0.11n", 0x000000, 0x80000, 0xA0DA_15FD);
        plain("lw1chr1.11p", 0x080000, 0x80000, 0x8910_2445);
        plain("lw1chr2.11r", 0x100000, 0x80000, 0xC749_B778);
        plain("lw1chr3.11s", 0x180000, 0x80000, 0xD76F_9578);
        plain("lw1chr4.9n",  0x200000, 0x80000, 0x2F8A_B45E);
        plain("lw1chr5.9p",  0x280000, 0x80000, 0xC9AC_BE61);
    ),
);
const LUCKYWLD_ROZ: RomRegionDesc = reg(
    "c169roz",
    0x400000,
    0x00,
    s2_entries!(
        plain("lw1roz1.23c", 0x080000, 0x80000, 0x74E9_8793);
        plain("lw1roz2.23e", 0x000000, 0x80000, 0x1EF4_6D82);
        plain("lw1roz0.23b", 0x1C0000, 0x80000, 0xA140_79C9);
    ),
);
const LUCKYWLD_MASK: RomRegionDesc = reg(
    "c123tmap:mask",
    0x80000,
    0x00,
    s2_entries!(
        plain("lw1sha0.7n", 0x0, 0x80000, 0xE3A6_5196);
    ),
);
const LUCKYWLD_ROZMASK: RomRegionDesc = reg(
    "c169roz:mask",
    0x80000,
    0x00,
    s2_entries!(
        plain("lw1rzs0.20z", 0x0, 0x80000, 0xA107_1537);
    ),
);
const LUCKYWLD_DATA: RomRegionDesc = reg(
    "data_rom",
    0x200000,
    0x00,
    s2_entries!(
        b16("lw1dat0.13s", 0x000000, 0x80000, 0x5D38_7D47);
        b16("lw1dat1.13p", 0x000001, 0x80000, 0x7BA9_4476);
        b16("lw1dat2.13r", 0x100000, 0x80000, 0xEEBA_7C62);
        b16("lw1dat3.13n", 0x100001, 0x80000, 0xEC3B_36EA);
    ),
);
const LUCKYWLD_C140: RomRegionDesc = reg(
    "c140",
    0x200000,
    0x00,
    s2_entries!(
        b16("lw1voi1.3m", 0x000000, 0x80000, 0xB3E5_7993);
        b16("lw1voi2.3l", 0x100000, 0x80000, 0xCD8B_86A2);
    ),
);
const LUCKYWLD_CLUT: RomRegionDesc = reg(
    "c45_road:clut",
    0x100,
    0x00,
    s2_entries!(
        plain("lw1ld8.10w", 0x0, 0x100, 0x2905_8C73);
    ),
);
const LUCKYWLD_NV: RomRegionDesc = reg(
    "nvram",
    0x2000,
    0xFF,
    s2_entries!(
        opt("luckywld.nv", 0x0, 0x2000, 0x0C18_5D2A);
    ),
);

// =========================================================================
// Complete audited MAME 0.289 Namco System 2 ROM set catalog (61 sets)
// =========================================================================

/// All 61 audited MAME 0.289 Namco System 2 parent and clone ROM sets.
pub const NAMCOS2_ROM_SETS: &[RomSetDesc] = &[
    // --- 1. Final Lap (5 sets) ---
    RomSetDesc {
        shortname: "finallap",
        parent: None,
        bios: None,
        description: "Final Lap (Rev E)",
        year: "1987",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_H,
        players: 1,
        buttons: 2,
        uses_pointer: false,
        uses_analog: true,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("fl2mp0e", 0x0, 0x10000, 0xED80_5674);
                    b16("fl2mp1e", 0x1, 0x10000, 0x4C1D_523B);
                ),
            ),
            FINALLAP_SLAVE,
            FINALLAP_AUDIO_B,
            FINALLAP_SPR,
            FINALLAP_TMAP_W,
            FINALLAP_MASK_W,
            EMPTY_DATA_FF,
            FINALLAP_CLUT,
            FINALLAP_C140,
        ],
    },
    RomSetDesc {
        shortname: "finallapd",
        parent: Some("finallap"),
        bios: None,
        description: "Final Lap (Rev D)",
        year: "1987",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_H,
        players: 1,
        buttons: 2,
        uses_pointer: false,
        uses_analog: true,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("fl2-mp0d", 0x0, 0x10000, 0x3576_D3AA);
                    b16("fl2-mp1d", 0x1, 0x10000, 0x22D3_906D);
                ),
            ),
            FINALLAP_SLAVE,
            FINALLAP_AUDIO_B,
            FINALLAP_SPR,
            FINALLAP_TMAP_W,
            FINALLAP_MASK_W,
            EMPTY_DATA_FF,
            FINALLAP_CLUT,
            FINALLAP_C140,
        ],
    },
    RomSetDesc {
        shortname: "finallapc",
        parent: Some("finallap"),
        bios: None,
        description: "Final Lap (Rev C)",
        year: "1987",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_H,
        players: 1,
        buttons: 2,
        uses_pointer: false,
        uses_analog: true,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("fl2-mp0c", 0x0, 0x10000, 0xF667_F2C9);
                    b16("fl2-mp1c", 0x1, 0x10000, 0xB861_5D33);
                ),
            ),
            FINALLAP_SLAVE,
            FINALLAP_AUDIO_A,
            FINALLAP_SPR,
            FINALLAP_TMAP_W,
            FINALLAP_MASK_W,
            EMPTY_DATA_FF,
            FINALLAP_CLUT,
            FINALLAP_C140,
        ],
    },
    RomSetDesc {
        shortname: "finallapjc",
        parent: Some("finallap"),
        bios: None,
        description: "Final Lap (Japan, Rev C)",
        year: "1987",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_H,
        players: 1,
        buttons: 2,
        uses_pointer: false,
        uses_analog: true,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("fl1_mp0c.bin", 0x0, 0x10000, 0x63CD_7304);
                    b16("fl1_mp1c.bin", 0x1, 0x10000, 0xCC9C_5FB6);
                ),
            ),
            FINALLAP_SLAVE,
            FINALLAP_AUDIO_B,
            FINALLAP_SPR,
            FINALLAP_TMAP_J,
            FINALLAP_MASK_J,
            EMPTY_DATA_FF,
            FINALLAP_CLUT,
            FINALLAP_C140,
        ],
    },
    RomSetDesc {
        shortname: "finallapjb",
        parent: Some("finallap"),
        bios: None,
        description: "Final Lap (Japan, Rev B)",
        year: "1987",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_H,
        players: 1,
        buttons: 2,
        uses_pointer: false,
        uses_analog: true,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("fl1_mp0b.bin", 0x0, 0x10000, 0x870A_482A);
                    b16("fl1_mp1b.bin", 0x1, 0x10000, 0xAF52_C991);
                ),
            ),
            FINALLAP_SLAVE,
            FINALLAP_AUDIO_A,
            FINALLAP_SPR,
            FINALLAP_TMAP_J,
            FINALLAP_MASK_J,
            EMPTY_DATA_FF,
            FINALLAP_CLUT,
            FINALLAP_C140,
        ],
    },
    // --- 2. Assault (3 sets) ---
    RomSetDesc {
        shortname: "assault",
        parent: None,
        bios: None,
        description: "Assault (Rev B)",
        year: "1988",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_V,
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: true,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("at2mp0b.bin", 0x0, 0x10000, 0x801F_71C5);
                    b16("at2mp1b.bin", 0x1, 0x10000, 0x7231_2D4F);
                ),
            ),
            ASSAULT_SLAVE,
            ASSAULT_AUDIO,
            ASSAULT_SPR,
            ASSAULT_TMAP,
            ASSAULT_ROZ,
            ASSAULT_MASK,
            ASSAULT_DATA,
            ASSAULT_C140,
        ],
    },
    RomSetDesc {
        shortname: "assaultj",
        parent: Some("assault"),
        bios: None,
        description: "Assault (Japan)",
        year: "1988",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_V,
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: true,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("at1_mp0.bin", 0x0, 0x10000, 0x2D3E_5C8C);
                    b16("at1_mp1.bin", 0x1, 0x10000, 0x851C_EC3A);
                ),
            ),
            ASSAULT_SLAVE,
            ASSAULT_AUDIO,
            ASSAULT_SPR,
            ASSAULT_TMAP,
            ASSAULT_ROZ,
            ASSAULT_MASK,
            ASSAULT_DATA,
            ASSAULT_C140,
        ],
    },
    RomSetDesc {
        shortname: "assaultp",
        parent: Some("assault"),
        bios: None,
        description: "Assault Plus (Japan)",
        year: "1988",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_V,
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: true,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("mpr0.bin", 0x0, 0x10000, 0x9751_9F9F);
                    b16("mpr1.bin", 0x1, 0x10000, 0xC7F4_37C7);
                ),
            ),
            ASSAULT_SLAVE,
            ASSAULT_AUDIO,
            ASSAULT_SPR,
            ASSAULT_TMAP,
            ASSAULT_ROZ,
            ASSAULT_MASK,
            ASSAULT_DATA,
            ASSAULT_C140,
        ],
    },
    // --- 3. Metal Hawk (2 sets) ---
    RomSetDesc {
        shortname: "metlhawk",
        parent: None,
        bios: None,
        description: "Metal Hawk (Rev C)",
        year: "1988",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_V,
        players: 1,
        buttons: 2,
        uses_pointer: false,
        uses_analog: true,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("mh2mp0c.11d", 0x0, 0x20000, 0xCD7D_AE6E);
                    b16("mh2mp1c.13d", 0x1, 0x20000, 0xE521_99FD);
                ),
            ),
            METLHAWK_SLAVE,
            METLHAWK_AUDIO,
            METLHAWK_SPR,
            METLHAWK_TMAP,
            METLHAWK_ROZ,
            METLHAWK_MASK,
            METLHAWK_ROZMASK,
            METLHAWK_DATA,
            METLHAWK_C140,
            METLHAWK_NV,
        ],
    },
    RomSetDesc {
        shortname: "metlhawkj",
        parent: Some("metlhawk"),
        bios: None,
        description: "Metal Hawk (Japan, Rev F)",
        year: "1988",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_V,
        players: 1,
        buttons: 2,
        uses_pointer: false,
        uses_analog: true,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("mh1mpr0f.11d", 0x0, 0x20000, 0xE22D_FB6E);
                    b16("mh1mpr1f.13d", 0x1, 0x20000, 0xD139_A7B7);
                ),
            ),
            METLHAWK_SLAVE,
            METLHAWK_AUDIO,
            METLHAWK_SPR,
            METLHAWK_TMAP,
            METLHAWK_ROZ,
            METLHAWK_MASK,
            METLHAWK_ROZMASK,
            METLHAWK_DATA,
            METLHAWK_C140,
            METLHAWK_NV,
        ],
    },
    // --- 4. Ordyne (3 sets) ---
    RomSetDesc {
        shortname: "ordyne",
        parent: None,
        bios: None,
        description: "Ordyne (World)",
        year: "1988",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_180,
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("or2_mp0.mpr0", 0x0, 0x20000, 0x31A1_742B);
                    b16("or2_mp1.mpr1", 0x1, 0x20000, 0xC80C_6B73);
                ),
            ),
            ORDYNE_SLAVE,
            ORDYNE_AUDIO,
            ORDYNE_SPR,
            ORDYNE_TMAP_E,
            ORDYNE_ROZ,
            ORDYNE_MASK,
            ORDYNE_DATA,
            ORDYNE_C140,
        ],
    },
    RomSetDesc {
        shortname: "ordyneje",
        parent: Some("ordyne"),
        bios: None,
        description: "Ordyne (Japan, English Version)",
        year: "1988",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_180,
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("or1_mp0e.mpr0", 0x0, 0x20000, 0x5E2F_9052);
                    b16("or1_mp1e.mpr1", 0x1, 0x20000, 0x367A_8FCF);
                ),
            ),
            ORDYNE_SLAVE,
            ORDYNE_AUDIO,
            ORDYNE_SPR,
            ORDYNE_TMAP_E,
            ORDYNE_ROZ,
            ORDYNE_MASK,
            ORDYNE_DATA,
            ORDYNE_C140,
        ],
    },
    RomSetDesc {
        shortname: "ordynej",
        parent: Some("ordyne"),
        bios: None,
        description: "Ordyne (Japan)",
        year: "1988",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_180,
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("or1_mp0.mpr0", 0x0, 0x20000, 0xF592_9ED3);
                    b16("or1_mp1.mpr1", 0x1, 0x20000, 0xC1C8_C1E2);
                ),
            ),
            ORDYNE_SLAVE,
            ORDYNE_AUDIO,
            ORDYNE_SPR,
            ORDYNE_TMAP_J,
            ORDYNE_ROZ,
            ORDYNE_MASK,
            ORDYNE_DATA,
            ORDYNE_C140,
        ],
    },
    // --- 5. Mirai Ninja (2 sets) ---
    RomSetDesc {
        shortname: "mirninja",
        parent: None,
        bios: None,
        description: "Mirai Ninja (Japan, set 1)",
        year: "1988",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_H,
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("mn_mpr0e.bin", 0x0, 0x10000, 0xFA75_F977);
                    b16("mn_mpr1e.bin", 0x1, 0x10000, 0x58DD_D464);
                ),
            ),
            MIRNINJA_SLAVE,
            MIRNINJA_AUDIO,
            MIRNINJA_SPR,
            MIRNINJA_TMAP,
            MIRNINJA_ROZ,
            MIRNINJA_MASK,
            MIRNINJA_DATA,
            MIRNINJA_C140,
        ],
    },
    RomSetDesc {
        shortname: "mirninjaa",
        parent: Some("mirninja"),
        bios: None,
        description: "Mirai Ninja (Japan, set 2)",
        year: "1988",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_H,
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("mn1_mpr0", 0x0, 0x10000, 0x6D06_1FD6);
                    b16("mn1_mpr1", 0x1, 0x10000, 0x2ECE_6323);
                ),
            ),
            MIRNINJA_SLAVE,
            MIRNINJA_AUDIO,
            MIRNINJA_SPR,
            MIRNINJA_TMAP,
            MIRNINJA_ROZ,
            MIRNINJA_MASK,
            MIRNINJA_DATA,
            MIRNINJA_C140,
        ],
    },
    // --- 6. Phelios (2 sets) ---
    RomSetDesc {
        shortname: "phelios",
        parent: None,
        bios: None,
        description: "Phelios",
        year: "1988",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_V,
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("ps2_mpr0.mpr0", 0x0, 0x20000, 0x28F0_4E1A);
                    b16("ps2_mpr1.mpr1", 0x1, 0x20000, 0x2546_501A);
                ),
            ),
            PHELIOS_SLAVE,
            PHELIOS_AUDIO,
            PHELIOS_SPR,
            PHELIOS_TMAP,
            PHELIOS_ROZ,
            PHELIOS_MASK,
            PHELIOS_DATA,
            PHELIOS_C140,
        ],
    },
    RomSetDesc {
        shortname: "pheliosj",
        parent: Some("phelios"),
        bios: None,
        description: "Phelios (Japan)",
        year: "1988",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_V,
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("ps1_mpr0.mpr0", 0x0, 0x20000, 0xBFBE_96C6);
                    b16("ps1_mpr1.mpr1", 0x1, 0x20000, 0xF5C0_F883);
                ),
            ),
            PHELIOS_SLAVE,
            PHELIOS_AUDIO,
            PHELIOS_SPR,
            PHELIOS_TMAP,
            PHELIOS_ROZ,
            PHELIOS_MASK,
            PHELIOS_DATA,
            PHELIOS_C140,
        ],
    },
    // --- 7. Dirt Fox (1 set) ---
    RomSetDesc {
        shortname: "dirtfoxj",
        parent: None,
        bios: None,
        description: "Dirt Fox (Japan)",
        year: "1989",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_V,
        players: 1,
        buttons: 2,
        uses_pointer: false,
        uses_analog: true,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("df1_mpr0.bin", 0x0, 0x20000, 0x8386_C820);
                    b16("df1_mpr1.bin", 0x1, 0x20000, 0x5108_5728);
                ),
            ),
            reg(
                "slave",
                0x40000,
                0x00,
                s2_entries!(
                    b16("df1_spr0.bin", 0x0, 0x20000, 0xD490_6585);
                    b16("df1_spr1.bin", 0x1, 0x20000, 0x7D76_CF57);
                ),
            ),
            reg(
                "audiocpu",
                0x20000,
                0x00,
                s2_entries!(
                    plain("df1_snd0.bin", 0x0, 0x20000, 0x66B4_F3AB);
                ),
            ),
            reg(
                "sprite",
                0x400000,
                0x00,
                s2_entries!(
                    b32("df1_obj0.bin", 0x3, 0x80000, 0xB6BD_1A68);
                    b32("df1_obj1.bin", 0x2, 0x80000, 0x0542_1DC1);
                    b32("df1_obj2.bin", 0x1, 0x80000, 0x9390_633E);
                    b32("df1_obj3.bin", 0x0, 0x80000, 0xC844_7B33);
                ),
            ),
            reg(
                "c123tmap",
                0x400000,
                0x00,
                s2_entries!(
                    gfx128("df1_chr0.bin", 0x000000, 0x4B10_E4ED);
                    gfx128("df1_chr1.bin", 0x080000, 0x8F63_F3D6);
                    gfx128("df1_chr2.bin", 0x100000, 0x5A1B_852A);
                    gfx128("df1_chr3.bin", 0x180000, 0x2857_0676);
                ),
            ),
            reg(
                "s2roz",
                0x400000,
                0x00,
                s2_entries!(
                    gfx256("df1_roz0.bin", 0x000000, 0xA612_9F94);
                    gfx256("df1_roz1.bin", 0x080000, 0xC8E7_CE73);
                    gfx256("df1_roz2.bin", 0x100000, 0xC598_E923);
                    gfx256("df1_roz3.bin", 0x180000, 0x5A38_B062);
                    gfx256("df1_roz4.bin", 0x200000, 0xE196_D2E8);
                    gfx256("df1_roz5.bin", 0x280000, 0x1F8A_1A3C);
                    gfx256("df1_roz6.bin", 0x300000, 0x7F3A_1ED9);
                    gfx256("df1_roz7.bin", 0x380000, 0xDD54_6AE8);
                ),
            ),
            reg(
                "c123tmap:mask",
                0x80000,
                0x00,
                s2_entries!(
                    gfx128("df1_sha.bin", 0x0, 0x9A7C_9A9B);
                ),
            ),
            reg(
                "data_rom",
                0x200000,
                0x00,
                s2_entries!(
                    date256("df1_dat0.13s", 0x0, 0xF585_1C85);
                    dato256("df1_dat1.13p", 0x0, 0x1A31_E46B);
                ),
            ),
            reg(
                "c140",
                0x200000,
                0x00,
                s2_entries!(
                    b16("df1_voi1.bin", 0x0, 0x80000, 0x1505_3904);
                ),
            ),
            reg(
                "nvram",
                0x2000,
                0xFF,
                s2_entries!(
                    opt("nvram", 0x0, 0x2000, 0x4B9F_7B06);
                ),
            ),
        ],
    },
    // --- 8. Four Trax (3 sets) ---
    RomSetDesc {
        shortname: "fourtrax",
        parent: None,
        bios: None,
        description: "Four Trax (World)",
        year: "1989",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_H,
        players: 1,
        buttons: 2,
        uses_pointer: false,
        uses_analog: true,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("fx2_mp0.11d", 0x0, 0x20000, 0xF147_CD6B);
                    b16("fx2_mp1.13d", 0x1, 0x20000, 0x8AF4_A309);
                ),
            ),
            FOURTRAX_SLAVE,
            FOURTRAX_AUDIO,
            FOURTRAX_SPR,
            reg(
                "c123tmap",
                0x400000,
                0x00,
                s2_entries!(
                    gfx128("fx_chr-0.11n",  0x000000, 0x6658_C1C3);
                    gfx128("fx_chr-1.11p",  0x080000, 0x3A88_8943);
                    gfx128("fx2_chr-2.11r", 0x100000, 0xFDF1_E86B);
                    gfx128("fx_chr-3.11s",  0x180000, 0x47FA_7E61);
                    gfx128("fx_chr-4.9n",   0x200000, 0xC720_C5F5);
                    gfx128("fx_chr-5.9p",   0x280000, 0x9EAC_DBC8);
                    gfx128("fx_chr-6.9r",   0x300000, 0xC3DB_A42E);
                    gfx128("fx_chr-7.9s",   0x380000, 0xC009_F3AE);
                ),
            ),
            FOURTRAX_MASK,
            FOURTRAX_DATA,
            FOURTRAX_CLUT,
            FOURTRAX_C140,
        ],
    },
    RomSetDesc {
        shortname: "fourtraxj",
        parent: Some("fourtrax"),
        bios: None,
        description: "Four Trax (Japan)",
        year: "1989",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_H,
        players: 1,
        buttons: 2,
        uses_pointer: false,
        uses_analog: true,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("fx1_mp0.11d", 0x0, 0x20000, 0x35A6_90B1);
                    b16("fx1_mp1.13d", 0x1, 0x20000, 0x005B_DA8B);
                ),
            ),
            FOURTRAX_SLAVE,
            FOURTRAX_AUDIO,
            FOURTRAX_SPR,
            reg(
                "c123tmap",
                0x400000,
                0x00,
                s2_entries!(
                    gfx128("fx_chr-0.11n", 0x000000, 0x6658_C1C3);
                    gfx128("fx_chr-1.11p", 0x080000, 0x3A88_8943);
                    gfx128("fx_chr-2.11r", 0x100000, 0x179E_4EC6);
                    gfx128("fx_chr-3.11s", 0x180000, 0x47FA_7E61);
                    gfx128("fx_chr-4.9n",  0x200000, 0xC720_C5F5);
                    gfx128("fx_chr-5.9p",  0x280000, 0x9EAC_DBC8);
                    gfx128("fx_chr-6.9r",  0x300000, 0xC3DB_A42E);
                    gfx128("fx_chr-7.9s",  0x380000, 0xC009_F3AE);
                ),
            ),
            FOURTRAX_MASK,
            FOURTRAX_DATA,
            FOURTRAX_CLUT,
            FOURTRAX_C140,
        ],
    },
    RomSetDesc {
        shortname: "fourtraxa",
        parent: Some("fourtrax"),
        bios: None,
        description: "Four Trax (US?, censored banners)",
        year: "1989",
        manufacturer: "Namco (Atari license?)",
        driver_id: "namcos2",
        screen: SCREEN_H,
        players: 1,
        buttons: 2,
        uses_pointer: false,
        uses_analog: true,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("fx4_mpr-0a.11d", 0x0, 0x20000, 0xF147_CD6B);
                    b16("fx4_mpr-1a.13d", 0x1, 0x20000, 0xD113_8C85);
                ),
            ),
            FOURTRAX_SLAVE,
            FOURTRAX_AUDIO,
            FOURTRAX_SPR,
            reg(
                "c123tmap",
                0x400000,
                0x00,
                s2_entries!(
                    gfx128("fx_chr-0.11n",   0x000000, 0x6658_C1C3);
                    gfx128("fx_chr-1.11p",   0x080000, 0x3A88_8943);
                    gfx128("fx4_chr-2a.11r", 0x100000, 0xA5D1_AB10);
                    gfx128("fx_chr-3.11s",   0x180000, 0x47FA_7E61);
                    gfx128("fx_chr-4.9n",    0x200000, 0xC720_C5F5);
                    gfx128("fx_chr-5.9p",    0x280000, 0x9EAC_DBC8);
                    gfx128("fx_chr-6.9r",    0x300000, 0xC3DB_A42E);
                    gfx128("fx_chr-7.9s",    0x380000, 0xC009_F3AE);
                ),
            ),
            FOURTRAX_MASK,
            FOURTRAX_DATA,
            FOURTRAX_CLUT,
            FOURTRAX_C140,
        ],
    },
    // --- 9. Valkyrie no Densetsu (1 set) ---
    RomSetDesc {
        shortname: "valkyrie",
        parent: None,
        bios: None,
        description: "Valkyrie no Densetsu (Japan)",
        year: "1989",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_V,
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("wd1mpr0.bin", 0x0, 0x20000, 0x9411_1A2E);
                    b16("wd1mpr1.bin", 0x1, 0x20000, 0x57B5_051C);
                ),
            ),
            reg(
                "slave",
                0x40000,
                0x00,
                s2_entries!(
                    b16("wd1spr0.bin", 0x0, 0x10000, 0xB239_8321);
                    b16("wd1spr1.bin", 0x1, 0x10000, 0x38DB_A897);
                ),
            ),
            reg(
                "audiocpu",
                0x20000,
                0x00,
                s2_entries!(
                    plain("wd1snd0.bin", 0x0, 0x20000, 0xD0FB_F58B);
                ),
            ),
            reg(
                "sprite",
                0x400000,
                0x00,
                s2_entries!(
                    spr256("wdobj0.bin", 0x000003, 0xE808_9451);
                    spr256("wdobj1.bin", 0x000002, 0x7CA6_5666);
                    spr256("wdobj2.bin", 0x000001, 0x7C15_9407);
                    spr256("wdobj3.bin", 0x000000, 0x649F_8760);
                    spr256("wdobj4.bin", 0x200003, 0x7CA3_9AE7);
                    spr256("wdobj5.bin", 0x200002, 0x9EAD_2444);
                    spr256("wdobj6.bin", 0x200001, 0x9FA2_EA21);
                    spr256("wdobj7.bin", 0x200000, 0x66E0_7A36);
                ),
            ),
            reg(
                "c123tmap",
                0x400000,
                0x00,
                s2_entries!(
                    gfx128("wdchr0.bin", 0x000000, 0xDEBB_0116);
                    gfx128("wdchr1.bin", 0x080000, 0x8A14_31E8);
                    gfx128("wdchr2.bin", 0x100000, 0x62F7_5F69);
                    gfx128("wdchr3.bin", 0x180000, 0xCC43_BBE7);
                    gfx128("wdchr4.bin", 0x200000, 0x2F73_D05E);
                    gfx128("wdchr5.bin", 0x280000, 0xB632_B2EC);
                ),
            ),
            reg(
                "s2roz",
                0x400000,
                0x00,
                s2_entries!(
                    gfx128("wdroz0.bin", 0x000000, 0xF776_BF66);
                    gfx128("wdroz1.bin", 0x080000, 0xC1A3_45C3);
                    gfx128("wdroz2.bin", 0x100000, 0x28FF_B44A);
                    gfx128("wdroz3.bin", 0x180000, 0x7E77_B46D);
                ),
            ),
            reg(
                "c123tmap:mask",
                0x80000,
                0x00,
                s2_entries!(
                    gfx128("wdshape.bin", 0x0, 0x3B5E_0249);
                ),
            ),
            reg(
                "data_rom",
                0x200000,
                0x00,
                s2_entries!(
                    date128("wd1dat0.13s", 0x0, 0xEA20_9F48);
                    dato128("wd1dat1.13p", 0x0, 0x04B4_8ADA);
                ),
            ),
            reg(
                "c140",
                0x200000,
                0x00,
                s2_entries!(
                    date256("wd1voi1.bin", 0x000000, 0xF1AC_E193);
                    date128("wd1voi2.bin", 0x100000, 0xE95C_5CF3);
                ),
            ),
            reg(
                "nvram",
                0x2000,
                0xFF,
                s2_entries!(
                    opt("valkyrie.nv", 0x0, 0x2000, 0xD5CE_4069);
                ),
            ),
        ],
    },
    // --- 10. Finest Hour (1 set) ---
    RomSetDesc {
        shortname: "finehour",
        parent: None,
        bios: None,
        description: "Finest Hour (Japan)",
        year: "1989",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_H,
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("fh1_mp0.bin", 0x0, 0x20000, 0x355D_9119);
                    b16("fh1_mp1.bin", 0x1, 0x20000, 0x647E_B621);
                ),
            ),
            reg(
                "slave",
                0x40000,
                0x00,
                s2_entries!(
                    b16("fh1_sp0.bin", 0x0, 0x20000, 0xAA62_89E9);
                    b16("fh1_sp1.bin", 0x1, 0x20000, 0x8532_D5C7);
                ),
            ),
            reg(
                "audiocpu",
                0x20000,
                0x00,
                s2_entries!(
                    plain("fh1_sd0.bin", 0x0, 0x20000, 0x059A_9CFD);
                ),
            ),
            reg(
                "sprite",
                0x400000,
                0x00,
                s2_entries!(
                    b32("fh1_ob0.bin", 0x3, 0x80000, 0xB1FD_86F1);
                    b32("fh1_ob1.bin", 0x2, 0x80000, 0x519C_44CE);
                    b32("fh1_ob2.bin", 0x1, 0x80000, 0x9C5D_E4FA);
                    b32("fh1_ob3.bin", 0x0, 0x80000, 0x54D4_EDCE);
                ),
            ),
            reg(
                "c123tmap",
                0x400000,
                0x00,
                s2_entries!(
                    gfx256("fh1_ch0.bin", 0x000000, 0x5169_00D1);
                    gfx256("fh1_ch1.bin", 0x080000, 0x964D_06BD);
                    gfx256("fh1_ch2.bin", 0x100000, 0xFBB9_449E);
                    gfx256("fh1_ch3.bin", 0x180000, 0xC18E_DA8A);
                    gfx256("fh1_ch4.bin", 0x200000, 0x80DD_188A);
                    gfx256("fh1_ch5.bin", 0x280000, 0x4096_9876);
                ),
            ),
            reg(
                "s2roz",
                0x400000,
                0x00,
                s2_entries!(
                    gfx128("fh1_rz0.bin", 0x000000, 0x6C96_C5C1);
                    gfx128("fh1_rz1.bin", 0x080000, 0x4469_9EB9);
                    gfx128("fh1_rz2.bin", 0x100000, 0x5EC1_4ABF);
                    gfx128("fh1_rz3.bin", 0x180000, 0x9F5A_91B2);
                    gfx128("fh1_rz4.bin", 0x200000, 0x0B43_79E6);
                    gfx128("fh1_rz5.bin", 0x280000, 0xE034_E560);
                ),
            ),
            reg(
                "c123tmap:mask",
                0x80000,
                0x00,
                s2_entries!(
                    gfx256("fh1_sha.bin", 0x0, 0x1587_5EB0);
                ),
            ),
            reg(
                "data_rom",
                0x200000,
                0x00,
                s2_entries!(
                    date128("fh1_dt0.13s", 0x000000, 0x2441_C26F);
                    dato128("fh1_dt1.13p", 0x000000, 0x4815_4DEB);
                    date128("fh1_dt2.13r", 0x100000, 0x1245_3BA4);
                    dato128("fh1_dt3.13n", 0x100000, 0x50BA_B9DA);
                ),
            ),
            reg(
                "c140",
                0x200000,
                0x00,
                s2_entries!(
                    b16("fh1_vo1.bin", 0x0, 0x80000, 0x0756_0FC7);
                ),
            ),
        ],
    },
    // --- 11. Burning Force (2 sets) ---
    RomSetDesc {
        shortname: "burnforc",
        parent: None,
        bios: None,
        description: "Burning Force (Japan, new version (Rev C))",
        year: "1989",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_H,
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("bu1_mpr0c.bin", 0x0, 0x20000, 0xCC58_64C6);
                    b16("bu1_mpr1c.bin", 0x1, 0x20000, 0x3E6B_4B1B);
                ),
            ),
            BURNFORC_SLAVE,
            BURNFORC_AUDIO,
            BURNFORC_SPR,
            BURNFORC_TMAP,
            BURNFORC_ROZ,
            BURNFORC_MASK,
            BURNFORC_DATA,
            BURNFORC_C140,
        ],
    },
    RomSetDesc {
        shortname: "burnforco",
        parent: Some("burnforc"),
        bios: None,
        description: "Burning Force (Japan, old version)",
        year: "1989",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_H,
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("bu1_mpr0.bin", 0x0, 0x20000, 0x096B_73E2);
                    b16("bu1_mpr1.bin", 0x1, 0x20000, 0x7EAD_4CBF);
                ),
            ),
            BURNFORC_SLAVE,
            BURNFORC_AUDIO,
            BURNFORC_SPR,
            BURNFORC_TMAP,
            BURNFORC_ROZ,
            BURNFORC_MASK,
            BURNFORC_DATA,
            BURNFORC_C140,
        ],
    },
    // --- 12. Marvel Land (2 sets) ---
    RomSetDesc {
        shortname: "marvland",
        parent: None,
        bios: None,
        description: "Marvel Land (Japan)",
        year: "1989",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_H,
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("mv1-mpr0.bin", 0x0, 0x10000, 0x8369_120F);
                    b16("mv1-mpr1.bin", 0x1, 0x10000, 0x6D54_42CC);
                ),
            ),
            reg(
                "slave",
                0x40000,
                0x00,
                s2_entries!(
                    b16("mv1-spr0.bin", 0x0, 0x10000, 0xC390_9925);
                    b16("mv1-spr1.bin", 0x1, 0x10000, 0x1C55_99F5);
                ),
            ),
            reg(
                "audiocpu",
                0x20000,
                0x00,
                s2_entries!(
                    plain("mv1-snd0.bin", 0x0, 0x20000, 0x51B8_CCD7);
                ),
            ),
            MARVLAND_SPR,
            MARVLAND_TMAP,
            MARVLAND_ROZ,
            MARVLAND_MASK,
            reg(
                "data_rom",
                0x200000,
                0x00,
                s2_entries!(
                    date128("mv1-dat0.13s", 0x0, 0xE15F_412E);
                    dato128("mv1-dat1.13p", 0x0, 0x73E1_545A);
                ),
            ),
            MARVLAND_C140,
        ],
    },
    RomSetDesc {
        shortname: "marvlandup",
        parent: Some("marvland"),
        bios: None,
        description: "Marvel Land (US, prototype)",
        year: "1989",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_H,
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("mv2_mpr0", 0x0, 0x20000, 0xD8B1_4FEE);
                    b16("mv2_mpr1", 0x1, 0x20000, 0x29FF_2738);
                ),
            ),
            reg(
                "slave",
                0x40000,
                0x00,
                s2_entries!(
                    b16("mv2_spr0", 0x0, 0x10000, 0xAA41_8F29);
                    b16("mv2_spr1", 0x1, 0x10000, 0xDBD9_4DEF);
                ),
            ),
            reg(
                "audiocpu",
                0x20000,
                0x00,
                s2_entries!(
                    plain("mv2_snd0", 0x0, 0x20000, 0xA5B9_9162);
                ),
            ),
            MARVLAND_SPR,
            MARVLAND_TMAP,
            MARVLAND_ROZ,
            MARVLAND_MASK,
            reg(
                "data_rom",
                0x200000,
                0x00,
                s2_entries!(
                    date128("mv2_dat0.13s", 0x000000, 0x62E6_318B);
                    dato128("mv2_dat1.13p", 0x000000, 0x8A69_02CA);
                    date128("mv2_dat2.13r", 0x100000, 0xF5C6_408C);
                    dato128("mv2_dat3.13n", 0x100000, 0x6DF7_6955);
                ),
            ),
            MARVLAND_C140,
        ],
    },
    // --- 13. Kyuukai Douchuuki (2 sets) ---
    RomSetDesc {
        shortname: "kyukaidk",
        parent: None,
        bios: None,
        description: "Kyuukai Douchuuki (Japan, new version (Rev B))",
        year: "1990",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_H,
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("ky1_mp0b.bin", 0x0, 0x10000, 0xD1C9_92C8);
                    b16("ky1_mp1b.bin", 0x1, 0x10000, 0x7235_53AF);
                ),
            ),
            KYUKAIDK_SLAVE,
            KYUKAIDK_AUDIO,
            KYUKAIDK_SPR,
            KYUKAIDK_TMAP,
            KYUKAIDK_ROZ,
            KYUKAIDK_MASK,
            KYUKAIDK_DATA,
            KYUKAIDK_C140,
        ],
    },
    RomSetDesc {
        shortname: "kyukaidko",
        parent: Some("kyukaidk"),
        bios: None,
        description: "Kyuukai Douchuuki (Japan, old version)",
        year: "1990",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_H,
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("ky1_mp0.bin", 0x0, 0x10000, 0x0197_8A19);
                    b16("ky1_mp1.bin", 0x1, 0x10000, 0xB407_17A7);
                ),
            ),
            KYUKAIDK_SLAVE,
            KYUKAIDK_AUDIO,
            KYUKAIDK_SPR,
            KYUKAIDK_TMAP,
            KYUKAIDK_ROZ,
            KYUKAIDK_MASK,
            KYUKAIDK_DATA,
            KYUKAIDK_C140,
        ],
    },
    // --- 14. Dragon Saber (3 sets) ---
    RomSetDesc {
        shortname: "dsaber",
        parent: None,
        bios: None,
        description: "Dragon Saber (World, DO2)",
        year: "1990",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_V,
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("do2 mpr0.mpr0", 0x0, 0x20000, 0xA4C9_FF34);
                    b16("do2 mpr1.mpr1", 0x1, 0x20000, 0x2A89_E794);
                ),
            ),
            DSABER_SLAVE,
            DSABER_AUDIO,
            DSABER_SPR,
            DSABER_TMAP,
            DSABER_ROZ,
            DSABER_MASK,
            DSABER_DATA,
            DSABER_C140,
        ],
    },
    RomSetDesc {
        shortname: "dsabera",
        parent: Some("dsaber"),
        bios: None,
        description: "Dragon Saber (World, older?)",
        year: "1990",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_V,
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("mpr0.bin", 0x0, 0x20000, 0x4530_9DDC);
                    b16("mpr1.bin", 0x1, 0x20000, 0xCBFC_4CBA);
                ),
            ),
            DSABER_SLAVE,
            DSABER_AUDIO,
            DSABER_SPR,
            DSABER_TMAP,
            DSABER_ROZ,
            DSABER_MASK,
            DSABER_DATA,
            DSABER_C140,
        ],
    },
    RomSetDesc {
        shortname: "dsaberj",
        parent: Some("dsaber"),
        bios: None,
        description: "Dragon Saber (Japan, Rev B)",
        year: "1990",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_V,
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("do1 mpr0b.mor0", 0x0, 0x20000, 0x2898_E791);
                    b16("do1 mpr1b.mpr1", 0x1, 0x20000, 0x5FA9_778E);
                ),
            ),
            DSABER_SLAVE,
            DSABER_AUDIO,
            DSABER_SPR,
            DSABER_TMAP,
            DSABER_ROZ,
            DSABER_MASK,
            DSABER_DATA,
            DSABER_C140,
        ],
    },
    // --- 15. Final Lap 2 (3 sets) ---
    RomSetDesc {
        shortname: "finalap2",
        parent: None,
        bios: None,
        description: "Final Lap 2 (World, Rev B)",
        year: "1990",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_H,
        players: 1,
        buttons: 2,
        uses_pointer: false,
        uses_analog: true,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("fls2_mp0b.11d", 0x0, 0x20000, 0x97B4_8AAE);
                    b16("fls2_mp1b.13d", 0x1, 0x20000, 0xC9F3_E0E7);
                ),
            ),
            FINALAP2_SLAVE,
            FINALAP2_AUDIO,
            FINALAP2_SPR,
            FINALAP2_TMAP_W,
            FINALAP2_MASK_W,
            FINALAP2_DATA_W,
            FINALLAP_CLUT,
            FINALAP2_C140,
            FINALAP2_NV,
        ],
    },
    RomSetDesc {
        shortname: "finalap2j",
        parent: Some("finalap2"),
        bios: None,
        description: "Final Lap 2 (Japan)",
        year: "1990",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_H,
        players: 1,
        buttons: 2,
        uses_pointer: false,
        uses_analog: true,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("fls1_mp0.11d", 0x0, 0x20000, 0x05EA_8090);
                    b16("fls1_mp1.13d", 0x1, 0x20000, 0xFB18_9F50);
                ),
            ),
            FINALAP2_SLAVE,
            FINALAP2_AUDIO,
            FINALAP2_SPR,
            FINALAP2_TMAP_J,
            FINALAP2_MASK_J,
            FINALAP2_DATA_J,
            FINALLAP_CLUT,
            FINALAP2_C140,
            FINALAP2_NV,
        ],
    },
    RomSetDesc {
        shortname: "finalap2jb",
        parent: Some("finalap2"),
        bios: None,
        description: "Final Lap 2 (Japan, Rev B)",
        year: "1990",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_H,
        players: 1,
        buttons: 2,
        uses_pointer: false,
        uses_analog: true,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("fls1_mp0b.11d", 0x0, 0x20000, 0xEA09_D01B);
                    b16("fls_mp1b.13d",  0x1, 0x20000, 0x5E20_B03A);
                ),
            ),
            FINALAP2_SLAVE,
            FINALAP2_AUDIO,
            FINALAP2_SPR,
            FINALAP2_TMAP_J,
            FINALAP2_MASK_J,
            FINALAP2_DATA_J,
            FINALLAP_CLUT,
            FINALAP2_C140,
            FINALAP2_NV,
        ],
    },
    // --- 16. Golly! Ghost! (1 set) ---
    RomSetDesc {
        shortname: "gollygho",
        parent: None,
        bios: None,
        description: "Golly! Ghost!",
        year: "1990",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_180,
        players: 2,
        buttons: 2,
        uses_pointer: true,
        uses_analog: false,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("gl2mpr0.11d", 0x0, 0x10000, 0xE5D4_8BB9);
                    b16("gl2mpr1.13d", 0x1, 0x10000, 0x584E_F971);
                ),
            ),
            reg(
                "slave",
                0x40000,
                0x00,
                s2_entries!(
                    b16("gl1spr0.11k", 0x0, 0x10000, 0xA108_136F);
                    b16("gl1spr1.13k", 0x1, 0x10000, 0xDA84_43B7);
                ),
            ),
            reg(
                "audiocpu",
                0x20000,
                0x00,
                s2_entries!(
                    plain("gl1snd0.7j", 0x0, 0x20000, 0x008B_CE72);
                ),
            ),
            reg(
                "sprite",
                0x400000,
                0x00,
                s2_entries!(
                    b32("gl1obj0.5b", 0x3, 0x40000, 0x6809_D267);
                    b32("gl1obj1.4b", 0x2, 0x40000, 0xAE43_04D4);
                    b32("gl1obj2.5d", 0x1, 0x40000, 0x9F2E_9EB0);
                    b32("gl1obj3.4d", 0x0, 0x40000, 0x3A85_F3C2);
                ),
            ),
            reg(
                "c123tmap",
                0x60000,
                0x00,
                s2_entries!(
                    plain("gl1chr0.11n", 0x00000, 0x20000, 0x1A7C_8ABD);
                    plain("gl1chr1.11p", 0x20000, 0x20000, 0x36AA_0FBC);
                    plain("gl1chr2.11r", 0x40000, 0x10000, 0x6C19_64BA);
                ),
            ),
            reg(
                "c123tmap:mask",
                0x80000,
                0x00,
                s2_entries!(
                    gfx128("gl1sha0.7n", 0x0, 0x8886_F6F5);
                ),
            ),
            EMPTY_DATA_FF,
            reg(
                "c140",
                0x200000,
                0x00,
                s2_entries!(
                    b16("gl1voi1.3m", 0x0, 0x80000, 0x0ECA_0EFB);
                ),
            ),
            reg(
                "nvram",
                0x2000,
                0xFF,
                s2_entries!(
                    opt("gollygho.nv", 0x0, 0x2000, 0xB7E6_7B9D);
                ),
            ),
        ],
    },
    // --- 17. Rolling Thunder 2 (2 sets) ---
    RomSetDesc {
        shortname: "rthun2",
        parent: None,
        bios: None,
        description: "Rolling Thunder 2",
        year: "1990",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_H,
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("rts2_mpr0.11d", 0x0, 0x20000, 0xE09A_3549);
                    b16("rts2_mpr1.13d", 0x1, 0x20000, 0x0957_3BFF);
                ),
            ),
            reg(
                "slave",
                0x40000,
                0x00,
                s2_entries!(
                    b16("rts2_spr0.11k", 0x0, 0x10000, 0x54C2_2AC5);
                    b16("rts2_spr1.13k", 0x1, 0x10000, 0x060E_B393);
                ),
            ),
            RTHUN2_AUDIO,
            RTHUN2_SPR,
            RTHUN2_TMAP,
            RTHUN2_ROZ,
            RTHUN2_MASK,
            RTHUN2_DATA,
            RTHUN2_C140,
        ],
    },
    RomSetDesc {
        shortname: "rthun2j",
        parent: Some("rthun2"),
        bios: None,
        description: "Rolling Thunder 2 (Japan)",
        year: "1990",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_H,
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("rts1_mpr0.11d", 0x0, 0x20000, 0x2563_B9EE);
                    b16("rts1_mpr1.13d", 0x1, 0x20000, 0x14C4_C564);
                ),
            ),
            reg(
                "slave",
                0x40000,
                0x00,
                s2_entries!(
                    b16("rts1_spr0.11k", 0x0, 0x10000, 0xF8EF_5150);
                    b16("rts1_spr1.13k", 0x1, 0x10000, 0x52ED_3A48);
                ),
            ),
            RTHUN2_AUDIO,
            RTHUN2_SPR,
            RTHUN2_TMAP,
            RTHUN2_ROZ,
            RTHUN2_MASK,
            RTHUN2_DATA,
            RTHUN2_C140,
        ],
    },
    // --- 18. Steel Gunner (2 sets) ---
    RomSetDesc {
        shortname: "sgunner",
        parent: None,
        bios: None,
        description: "Steel Gunner (Rev B)",
        year: "1990",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_H,
        players: 2,
        buttons: 2,
        uses_pointer: true,
        uses_analog: false,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("sn2mpr0b.11d", 0x0, 0x20000, 0x4BB3_3394);
                    b16("sn2mpr1b.13d", 0x1, 0x20000, 0xD8B4_7334);
                ),
            ),
            SGUNNER_SLAVE,
            SGUNNER_AUDIO,
            SGUNNER_SPR,
            SGUNNER_TMAP,
            SGUNNER_MASK,
            SGUNNER_DATA,
            SGUNNER_C140,
            SGUNNER_NV,
        ],
    },
    RomSetDesc {
        shortname: "sgunnerj",
        parent: Some("sgunner"),
        bios: None,
        description: "Steel Gunner (Japan)",
        year: "1990",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_H,
        players: 2,
        buttons: 2,
        uses_pointer: true,
        uses_analog: false,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("sn1mpr0.11d", 0x0, 0x20000, 0xF601_16D7);
                    b16("sn1mpr1.13d", 0x1, 0x20000, 0x2394_2FC9);
                ),
            ),
            SGUNNER_SLAVE,
            SGUNNER_AUDIO,
            SGUNNER_SPR,
            SGUNNER_TMAP,
            SGUNNER_MASK,
            SGUNNER_DATA,
            SGUNNER_C140,
            SGUNNER_NV,
        ],
    },
    // --- 19. Steel Gunner 2 (2 sets) ---
    RomSetDesc {
        shortname: "sgunner2",
        parent: None,
        bios: None,
        description: "Steel Gunner 2 (US)",
        year: "1991",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_H,
        players: 2,
        buttons: 2,
        uses_pointer: true,
        uses_analog: false,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("sns2mpr0.bin", 0x0, 0x20000, 0xF1A4_4039);
                    b16("sns2mpr1.bin", 0x1, 0x20000, 0x9184_C4DB);
                ),
            ),
            SGUNNER2_SLAVE,
            SGUNNER2_AUDIO,
            SGUNNER2_SPR,
            SGUNNER2_TMAP,
            SGUNNER2_MASK,
            SGUNNER2_DATA,
            SGUNNER2_C140,
            reg(
                "nvram",
                0x2000,
                0xFF,
                s2_entries!(
                    opt("sgunner2.nv", 0x0, 0x2000, 0x57A5_21C6);
                ),
            ),
        ],
    },
    RomSetDesc {
        shortname: "sgunner2j",
        parent: Some("sgunner2"),
        bios: None,
        description: "Steel Gunner 2 (Japan, Rev A)",
        year: "1991",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_H,
        players: 2,
        buttons: 2,
        uses_pointer: true,
        uses_analog: false,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("sns1mpr0a.bin", 0x0, 0x20000, 0xE721_6AD7);
                    b16("sns1mpr1a.bin", 0x1, 0x20000, 0x6CAE_F2EE);
                ),
            ),
            SGUNNER2_SLAVE,
            SGUNNER2_AUDIO,
            SGUNNER2_SPR,
            SGUNNER2_TMAP,
            SGUNNER2_MASK,
            SGUNNER2_DATA,
            SGUNNER2_C140,
            reg(
                "nvram",
                0x2000,
                0xFF,
                s2_entries!(
                    opt("sgunner2j.nv", 0x0, 0x2000, 0x014B_CCF9);
                ),
            ),
        ],
    },
    // --- 20. Cosmo Gang the Video (2 sets) ---
    RomSetDesc {
        shortname: "cosmogng",
        parent: None,
        bios: None,
        description: "Cosmo Gang the Video (US)",
        year: "1991",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_V,
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("co2mpr0.bin", 0x0, 0x20000, 0x2632_C209);
                    b16("co2mpr1.bin", 0x1, 0x20000, 0x6584_0104);
                ),
            ),
            COSMOGNG_SLAVE,
            reg(
                "audiocpu",
                0x20000,
                0x00,
                s2_entries!(
                    plain("co2_s0", 0x0, 0x20000, 0x4CA5_9338);
                ),
            ),
            COSMOGNG_SPR,
            COSMOGNG_TMAP,
            COSMOGNG_ROZ,
            COSMOGNG_MASK,
            COSMOGNG_DATA,
            reg(
                "c140",
                0x200000,
                0x00,
                s2_entries!(
                    b16("co2voi1.bin", 0x000000, 0x80000, 0x5A30_1349);
                    b16("co2voi2.bin", 0x100000, 0x80000, 0xA27C_B45A);
                ),
            ),
        ],
    },
    RomSetDesc {
        shortname: "cosmogngj",
        parent: Some("cosmogng"),
        bios: None,
        description: "Cosmo Gang the Video (Japan)",
        year: "1991",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_V,
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("co1mpr0.bin", 0x0, 0x20000, 0xD1B4_C8DB);
                    b16("co1mpr1.bin", 0x1, 0x20000, 0x2F39_1906);
                ),
            ),
            COSMOGNG_SLAVE,
            reg(
                "audiocpu",
                0x20000,
                0x00,
                s2_entries!(
                    plain("co1snd0.bin", 0x0, 0x20000, 0x6BFA_619F);
                ),
            ),
            COSMOGNG_SPR,
            COSMOGNG_TMAP,
            COSMOGNG_ROZ,
            COSMOGNG_MASK,
            COSMOGNG_DATA,
            reg(
                "c140",
                0x200000,
                0x00,
                s2_entries!(
                    b16("co1voi1.bin", 0x000000, 0x80000, 0xB5BA_8F15);
                    b16("co1voi2.bin", 0x100000, 0x80000, 0xB566_B105);
                ),
            ),
        ],
    },
    // --- 21. Bubble Trouble (2 sets) ---
    RomSetDesc {
        shortname: "bubbletr",
        parent: None,
        bios: None,
        description: "Bubble Trouble - Golly! Ghost! 2 (World, Rev B)",
        year: "1992",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_180,
        players: 2,
        buttons: 2,
        uses_pointer: true,
        uses_analog: false,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("bt2-mpr0b.bin", 0x0, 0x20000, 0x26FB_FCE3);
                    b16("bt2-mpr1b.bin", 0x1, 0x20000, 0x21F4_2AB2);
                ),
            ),
            BUBBLETR_SLAVE,
            BUBBLETR_AUDIO,
            BUBBLETR_SPR,
            BUBBLETR_TMAP,
            BUBBLETR_MASK,
            BUBBLETR_DATA,
            BUBBLETR_C140,
            BUBBLETR_NV,
        ],
    },
    RomSetDesc {
        shortname: "bubbletrj",
        parent: Some("bubbletr"),
        bios: None,
        description: "Bubble Trouble - Golly! Ghost! 2 (Japan, Rev C)",
        year: "1992",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_180,
        players: 2,
        buttons: 2,
        uses_pointer: true,
        uses_analog: false,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("bt1-mpr0c.11d", 0x0, 0x20000, 0x64EB_3496);
                    b16("bt1-mpr1c.13d", 0x1, 0x20000, 0x2678_5BCE);
                ),
            ),
            BUBBLETR_SLAVE,
            BUBBLETR_AUDIO,
            BUBBLETR_SPR,
            BUBBLETR_TMAP,
            BUBBLETR_MASK,
            BUBBLETR_DATA,
            BUBBLETR_C140,
            BUBBLETR_NV,
        ],
    },
    // --- 22. Final Lap 3 (5 sets) ---
    RomSetDesc {
        shortname: "finalap3",
        parent: None,
        bios: None,
        description: "Final Lap 3 (World, Rev C)",
        year: "1992",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_H,
        players: 1,
        buttons: 2,
        uses_pointer: false,
        uses_analog: true,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("flt2_mpr0c.11d", 0x0, 0x20000, 0x9FF3_61FF);
                    b16("flt2_mpr1c.13d", 0x1, 0x20000, 0x17EF_B7F2);
                ),
            ),
            FINALAP3_SLAVE,
            FINALAP3_AUDIO,
            FINALAP3_SPR,
            FINALAP3_TMAP_W,
            FINALAP3_MASK_W,
            FINALAP3_DATA,
            FINALAP3_CLUT,
            FINALAP3_C140,
            FINALAP3_NV,
        ],
    },
    RomSetDesc {
        shortname: "finalap3a",
        parent: Some("finalap3"),
        bios: None,
        description: "Final Lap 3 (World)",
        year: "1992",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_H,
        players: 1,
        buttons: 2,
        uses_pointer: false,
        uses_analog: true,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("flt2-mp0.11d", 0x0, 0x20000, 0x2208_2168);
                    b16("flt2-mp1.13d", 0x1, 0x20000, 0x2EC2_1977);
                ),
            ),
            FINALAP3_SLAVE,
            FINALAP3_AUDIO,
            FINALAP3_SPR,
            FINALAP3_TMAP_W,
            FINALAP3_MASK_W,
            FINALAP3_DATA,
            FINALAP3_CLUT,
            FINALAP3_C140,
            FINALAP3_NV,
        ],
    },
    RomSetDesc {
        shortname: "finalap3j",
        parent: Some("finalap3"),
        bios: None,
        description: "Final Lap 3 (Japan)",
        year: "1992",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_H,
        players: 1,
        buttons: 2,
        uses_pointer: false,
        uses_analog: true,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("flt_mp0.11d", 0x0, 0x20000, 0x2F2A_997A);
                    b16("flt_mp1.13d", 0x1, 0x20000, 0xB505_CA0B);
                ),
            ),
            FINALAP3_SLAVE,
            FINALAP3_AUDIO,
            FINALAP3_SPR,
            FINALAP3_TMAP_J,
            FINALAP3_MASK_J,
            FINALAP3_DATA,
            FINALAP3_CLUT,
            FINALAP3_C140,
            FINALAP3_NV,
        ],
    },
    RomSetDesc {
        shortname: "finalap3jc",
        parent: Some("finalap3"),
        bios: None,
        description: "Final Lap 3 (Japan, Rev C)",
        year: "1992",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_H,
        players: 1,
        buttons: 2,
        uses_pointer: false,
        uses_analog: true,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("flt1_mp0c.11d", 0x0, 0x20000, 0xEBE1_BFF8);
                    b16("flt1_mp1c.13d", 0x1, 0x20000, 0x6109_9BB8);
                ),
            ),
            FINALAP3_SLAVE,
            FINALAP3_AUDIO,
            FINALAP3_SPR,
            FINALAP3_TMAP_J,
            FINALAP3_MASK_J,
            FINALAP3_DATA,
            FINALAP3_CLUT,
            FINALAP3_C140,
            FINALAP3_NV,
        ],
    },
    RomSetDesc {
        shortname: "finalap3bl",
        parent: Some("finalap3"),
        bios: None,
        description: "Final Lap 3 (bootleg)",
        year: "1992",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_H,
        players: 1,
        buttons: 2,
        uses_pointer: false,
        uses_analog: true,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("fl3-mp0.11d", 0x0, 0x20000, 0xAF11_F52E);
                    b16("fl3-mp1.13d", 0x1, 0x20000, 0xDA9B_1B48);
                ),
            ),
            FINALAP3_SLAVE,
            FINALAP3_AUDIO,
            FINALAP3_SPR,
            FINALAP3_TMAP_W,
            FINALAP3_MASK_W,
            FINALAP3_DATA,
            FINALAP3_CLUT,
            FINALAP3_C140,
            reg(
                "nvram",
                0x2000,
                0xFF,
                s2_entries!(
                    opt("finalap3bl.nv", 0x0, 0x2000, 0x6022_6586);
                ),
            ),
        ],
    },
    // --- 23. Lucky & Wild (2 sets) ---
    RomSetDesc {
        shortname: "luckywld",
        parent: None,
        bios: None,
        description: "Lucky & Wild",
        year: "1992",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_H,
        players: 2,
        buttons: 2,
        uses_pointer: true,
        uses_analog: true,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("lw2mp0.11d", 0x0, 0x20000, 0x3683_06BB);
                    b16("lw2mp1.13d", 0x1, 0x20000, 0x9BE3_A4B8);
                ),
            ),
            LUCKYWLD_SLAVE,
            LUCKYWLD_AUDIO,
            LUCKYWLD_SPR,
            LUCKYWLD_TMAP,
            LUCKYWLD_ROZ,
            LUCKYWLD_MASK,
            LUCKYWLD_ROZMASK,
            LUCKYWLD_DATA,
            LUCKYWLD_C140,
            LUCKYWLD_CLUT,
            LUCKYWLD_NV,
        ],
    },
    RomSetDesc {
        shortname: "luckywldj",
        parent: Some("luckywld"),
        bios: None,
        description: "Lucky & Wild (Japan)",
        year: "1992",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_H,
        players: 2,
        buttons: 2,
        uses_pointer: true,
        uses_analog: true,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("lw1mpr0.11d", 0x0, 0x20000, 0x7DCE_8BA6);
                    b16("lw1mpr1.13d", 0x1, 0x20000, 0xCE3B_0F37);
                ),
            ),
            LUCKYWLD_SLAVE,
            LUCKYWLD_AUDIO,
            LUCKYWLD_SPR,
            LUCKYWLD_TMAP,
            LUCKYWLD_ROZ,
            LUCKYWLD_MASK,
            LUCKYWLD_ROZMASK,
            LUCKYWLD_DATA,
            LUCKYWLD_C140,
            LUCKYWLD_CLUT,
            LUCKYWLD_NV,
        ],
    },
    // --- 24. Suzuka 8 Hours (2 sets) ---
    RomSetDesc {
        shortname: "suzuka8h",
        parent: None,
        bios: None,
        description: "Suzuka 8 Hours (World, Rev C)",
        year: "1992",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_H,
        players: 1,
        buttons: 2,
        uses_pointer: false,
        uses_analog: true,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("eh2-mp0c.bin", 0x0, 0x20000, 0x9B92_71AC);
                    b16("eh2-mp1c.bin", 0x1, 0x20000, 0x24FD_D4BC);
                ),
            ),
            SUZUKA_SLAVE,
            SUZUKA_AUDIO,
            SUZUKA_SPR,
            reg(
                "c123tmap",
                0x400000,
                0x00,
                s2_entries!(
                    plain("eh2-chr0.bin", 0x000000, 0x80000, 0xB245_0FD2);
                    plain("eh2-chr1.bin", 0x080000, 0x80000, 0x5720_4651);
                    plain("eh1-chr2.bin", 0x100000, 0x80000, 0x8150_F644);
                ),
            ),
            reg(
                "c123tmap:mask",
                0x80000,
                0x00,
                s2_entries!(
                    plain("eh2-sha0.bin", 0x0, 0x80000, 0x7F24_619C);
                ),
            ),
            SUZUKA_DATA,
            SUZUKA_CLUT,
            SUZUKA_C140,
        ],
    },
    RomSetDesc {
        shortname: "suzuka8hj",
        parent: Some("suzuka8h"),
        bios: None,
        description: "Suzuka 8 Hours (Japan, Rev B)",
        year: "1992",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_H,
        players: 1,
        buttons: 2,
        uses_pointer: false,
        uses_analog: true,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("eh1-mp0b.bin", 0x0, 0x20000, 0x2850_F469);
                    b16("eh1-mp1b.bin", 0x1, 0x20000, 0xBE83_EB2C);
                ),
            ),
            SUZUKA_SLAVE,
            SUZUKA_AUDIO,
            SUZUKA_SPR,
            reg(
                "c123tmap",
                0x400000,
                0x00,
                s2_entries!(
                    plain("eh1-chr0.bin", 0x000000, 0x80000, 0xBC90_EBEF);
                    plain("eh1-chr1.bin", 0x080000, 0x80000, 0x6139_5018);
                    plain("eh1-chr2.bin", 0x100000, 0x80000, 0x8150_F644);
                ),
            ),
            reg(
                "c123tmap:mask",
                0x80000,
                0x00,
                s2_entries!(
                    plain("eh1-sha0.bin", 0x0, 0x80000, 0x3958_5CF9);
                ),
            ),
            SUZUKA_DATA,
            SUZUKA_CLUT,
            SUZUKA_C140,
        ],
    },
    // --- 25. Super World Stadium (1 set) ---
    RomSetDesc {
        shortname: "sws",
        parent: None,
        bios: None,
        description: "Super World Stadium (Japan)",
        year: "1992",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_H,
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("ss1_mpr0.11d", 0x0, 0x20000, 0xD12B_D020);
                    b16("ss1_mpr1.13d", 0x1, 0x20000, 0xE9AE_14CE);
                ),
            ),
            SWS_SLAVE,
            SWS_AUDIO,
            reg(
                "sprite",
                0x400000,
                0x00,
                s2_entries!(
                    b32("ss1_obj0.5b", 0x3, 0x80000, 0x9BD6_ADD1);
                    b32("ss1_obj1.4b", 0x2, 0x80000, 0xA9DB_3D02);
                    b32("ss1_obj2.5d", 0x1, 0x80000, 0xB4A7_3CED);
                    b32("ss1_obj3.4d", 0x0, 0x80000, 0x0A83_2B36);
                ),
            ),
            reg(
                "c123tmap",
                0x400000,
                0x00,
                s2_entries!(
                    plain("ss1_chr0.11n", 0x0, 0x80000, 0xAB01_41DE);
                ),
            ),
            reg(
                "s2roz",
                0x400000,
                0x00,
                s2_entries!(
                    plain("ss_roz0.bin",  0x000000, 0x80000, 0x40CE_9A58);
                    plain("ss_roz1.bin",  0x080000, 0x80000, 0xC989_02FF);
                    plain("ss1_roz2.1c",  0x100000, 0x80000, 0xB603_E1A1);
                ),
            ),
            reg(
                "c123tmap:mask",
                0x80000,
                0x00,
                s2_entries!(
                    plain("ss1_sha0.7n", 0x0, 0x80000, 0xFEA6_952C);
                ),
            ),
            reg(
                "data_rom",
                0x200000,
                0x00,
                s2_entries!(
                    date256("ss1_dat0.13s", 0x0, 0x6A36_0F91);
                    dato256("ss1_dat1.13p", 0x0, 0xAB1E_487D);
                ),
            ),
            SWS_C140,
        ],
    },
    // --- 26. Super World Stadium '92 (2 sets) ---
    RomSetDesc {
        shortname: "sws92",
        parent: None,
        bios: None,
        description: "Super World Stadium '92 (Japan)",
        year: "1992",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_H,
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("sss1mpr0.bin", 0x0, 0x20000, 0xDBEA_0210);
                    b16("sss1mpr1.bin", 0x1, 0x20000, 0xB5E6_469A);
                ),
            ),
            SWS_SLAVE,
            SWS_AUDIO,
            SWS92_SPR,
            SWS92_TMAP,
            SWS92_ROZ,
            SWS92_MASK,
            reg(
                "data_rom",
                0x200000,
                0x00,
                s2_entries!(
                    date256("sss1dat0.13s", 0x0, 0xDB3E_6AEC);
                    dato256("sss1dat1.13p", 0x0, 0x463B_5BA8);
                ),
            ),
            SWS_C140,
        ],
    },
    RomSetDesc {
        shortname: "sws92g",
        parent: Some("sws92"),
        bios: None,
        description: "Super World Stadium '92 Gekitouban (Japan)",
        year: "1992",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_H,
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("ssg1mpr0.bin", 0x0, 0x20000, 0x5596_C535);
                    b16("ssg1mpr1.bin", 0x1, 0x20000, 0x3289_EF0C);
                ),
            ),
            SWS_SLAVE,
            SWS_AUDIO,
            SWS92_SPR,
            SWS92_TMAP,
            SWS92_ROZ,
            SWS92_MASK,
            reg(
                "data_rom",
                0x200000,
                0x00,
                s2_entries!(
                    date256("sss1dat0.13s", 0x000000, 0xDB3E_6AEC);
                    dato256("sss1dat1.13p", 0x000000, 0x463B_5BA8);
                    date256("ssg1dat2.13r", 0x080000, 0x7541_28AA);
                    dato256("ssg1dat3.13n", 0x080000, 0xCB3F_ED01);
                ),
            ),
            SWS_C140,
        ],
    },
    // --- 27. Suzuka 8 Hours 2 (2 sets) ---
    RomSetDesc {
        shortname: "suzuk8h2",
        parent: None,
        bios: None,
        description: "Suzuka 8 Hours 2 (World, Rev B)",
        year: "1993",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_H,
        players: 1,
        buttons: 2,
        uses_pointer: false,
        uses_analog: true,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("ehs2_mp0b.11d", 0x0, 0x20000, 0xADE9_7F90);
                    b16("ehs2_mp1b.13d", 0x1, 0x20000, 0x1974_4A66);
                ),
            ),
            SUZUKA2_SLAVE,
            SUZUKA2_AUDIO,
            SUZUKA2_SPR,
            SUZUKA2_TMAP,
            SUZUKA2_MASK,
            SUZUKA2_DATA,
            SUZUKA2_CLUT,
            SUZUKA2_C140,
        ],
    },
    RomSetDesc {
        shortname: "suzuk8h2j",
        parent: Some("suzuk8h2"),
        bios: None,
        description: "Suzuka 8 Hours 2 (Japan, Rev B)",
        year: "1993",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_H,
        players: 1,
        buttons: 2,
        uses_pointer: false,
        uses_analog: true,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("ehs1_mp0b.11d", 0x0, 0x20000, 0xAE40_D445);
                    b16("ehs1_mp1b.13d", 0x1, 0x20000, 0x9D5B_0D43);
                ),
            ),
            SUZUKA2_SLAVE,
            SUZUKA2_AUDIO,
            SUZUKA2_SPR,
            SUZUKA2_TMAP,
            SUZUKA2_MASK,
            SUZUKA2_DATA,
            SUZUKA2_CLUT,
            SUZUKA2_C140,
        ],
    },
    // --- 28. Super World Stadium '93 (1 set) ---
    RomSetDesc {
        shortname: "sws93",
        parent: None,
        bios: None,
        description: "Super World Stadium '93 (Japan)",
        year: "1993",
        manufacturer: "Namco",
        driver_id: "namcos2",
        screen: SCREEN_H,
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: &[
            reg(
                "maincpu",
                0x40000,
                0x00,
                s2_entries!(
                    b16("sst1mpr0.bin", 0x0, 0x20000, 0xBD26_79BC);
                    b16("sst1mpr1.bin", 0x1, 0x20000, 0x9132_E220);
                ),
            ),
            SWS_SLAVE,
            SWS_AUDIO,
            reg(
                "sprite",
                0x400000,
                0x00,
                s2_entries!(
                    b32("sst_obj0.bin", 0x3, 0x80000, 0x4089_DFD7);
                    b32("sst_obj1.bin", 0x2, 0x80000, 0xCFBC_25C7);
                    b32("sst_obj2.bin", 0x1, 0x80000, 0x61ED_3558);
                    b32("sst_obj3.bin", 0x0, 0x80000, 0x0E3B_C05D);
                ),
            ),
            reg(
                "c123tmap",
                0x400000,
                0x00,
                s2_entries!(
                    plain("sst_chr0.bin", 0x000000, 0x80000, 0x3397_850D);
                    plain("sss_chr6.bin", 0x300000, 0x80000, 0x354F_0ED2);
                    plain("sst_chr7.bin", 0x380000, 0x80000, 0xE0AB_B763);
                ),
            ),
            SWS92_ROZ,
            reg(
                "c123tmap:mask",
                0x80000,
                0x00,
                s2_entries!(
                    plain("sst_sha0.bin", 0x0, 0x80000, 0x4F64_D4BD);
                ),
            ),
            reg(
                "data_rom",
                0x200000,
                0x00,
                s2_entries!(
                    b16("sst1dat0.13s", 0x0, 0x80000, 0xB99C_9656);
                    b16("sst1dat1.13p", 0x1, 0x80000, 0x60CF_6281);
                ),
            ),
            SWS_C140,
        ],
    },
];
