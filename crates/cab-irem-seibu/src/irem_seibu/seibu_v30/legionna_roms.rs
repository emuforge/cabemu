//! Static ROM set descriptors for Legionnaire / Heated Barrel / Godzilla / Denjin Makai / SD Gundam / Cup Soccer (`legionna.cpp`).
//!
//! Reference: MAME `seibu/legionna.cpp` (BSD-3-Clause).

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

/// Driver identifier for `legionna` hardware.
pub const DRIVER_ID: &str = "legionna";

const fn rom(
    name: &'static str,
    size: usize,
    crc32: u32,
    offset: usize,
    flags: RomFlags,
) -> RomEntry {
    RomEntry { name, size, crc32, offset, flags }
}

static E_0: &[RomEntry] = &[
    rom("1.u025", 0x20000, 0x9E2D3EC8, 0x0, RomFlags::SKIP_3),
    rom("2.u024", 0x20000, 0x35C8A28F, 0x1, RomFlags::SKIP_3),
    rom("3.u026", 0x20000, 0x553FC7C0, 0x2, RomFlags::SKIP_3),
    rom("4a.u023", 0x20000, 0x2CC36C98, 0x3, RomFlags::SKIP_3),
];
static E_1: &[RomEntry] = &[rom("6.u1110", 0x10000, 0xFE7B8D06, 0x0, RomFlags::NONE)];
static E_2: &[RomEntry] = &[
    rom("7.u077", 0x10000, 0x88E26809, 0x0, RomFlags::SKIP_1),
    rom("8.u072", 0x10000, 0x06E35407, 0x1, RomFlags::SKIP_1),
];
static E_3: &[RomEntry] = &[
    rom("legionnire_obj1.u0815", 0x100000, 0xD35602F5, 0x0, RomFlags::SWAP_16),
    rom("legionnire_obj2.u0814", 0x100000, 0x351D3917, 0x100000, RomFlags::SWAP_16),
];
static E_4: &[RomEntry] =
    &[rom("legionnire_back.u075", 0x100000, 0x58280989, 0x0, RomFlags::SWAP_16)];
static E_5: &[RomEntry] = &[rom("5.u106", 0x20000, 0x21D09BDE, 0x0, RomFlags::NONE)];
static E_6: &[RomEntry] = &[
    rom("1.u025", 0x20000, 0x9E2D3EC8, 0x0, RomFlags::SKIP_3),
    rom("2.u024", 0x20000, 0x35C8A28F, 0x1, RomFlags::SKIP_3),
    rom("3.u026", 0x20000, 0x553FC7C0, 0x2, RomFlags::SKIP_3),
    rom("4.u023", 0x20000, 0x91FD4648, 0x3, RomFlags::SKIP_3),
];
static E_7: &[RomEntry] = &[
    rom("1.u025", 0x20000, 0x9E2D3EC8, 0x0, RomFlags::SKIP_3),
    rom("2.u024", 0x20000, 0x35C8A28F, 0x1, RomFlags::SKIP_3),
    rom("3.u026", 0x20000, 0x553FC7C0, 0x2, RomFlags::SKIP_3),
    rom("4.u023", 0x20000, 0x4C385DC7, 0x3, RomFlags::SKIP_3),
];
static E_8: &[RomEntry] = &[
    rom("1e_ver3.9k", 0x20000, 0x6B41FBAC, 0x0, RomFlags::SKIP_3),
    rom("2e_ver3.9m", 0x20000, 0xDD21969B, 0x1, RomFlags::SKIP_3),
    rom("3e_ver3.9f", 0x20000, 0x09544A91, 0x2, RomFlags::SKIP_3),
    rom("4e_ver3.9h", 0x20000, 0xEBD34559, 0x3, RomFlags::SKIP_3),
];
static E_9: &[RomEntry] = &[rom("barrel_7.u1110", 0x10000, 0x0784DBD8, 0x0, RomFlags::NONE)];
static E_10: &[RomEntry] = &[
    rom("barrel_6.u077", 0x10000, 0xBEA3C581, 0x0, RomFlags::SKIP_1),
    rom("barrel_5.u072", 0x10000, 0x5604D155, 0x1, RomFlags::SKIP_1),
];
static E_11: &[RomEntry] = &[
    rom("heated-barrel_obj1.u085", 0x100000, 0xF7A7C31C, 0x0, RomFlags::SWAP_16),
    rom("heated-barrel_obj2.u0814", 0x100000, 0x24236116, 0x100000, RomFlags::SWAP_16),
];
static E_12: &[RomEntry] =
    &[rom("heated-barrel_bg-1.u075", 0x100000, 0x2F5D8BAA, 0x0, RomFlags::SWAP_16)];
static E_13: &[RomEntry] =
    &[rom("heated-barrel_bg-2.u074", 0x80000, 0x77EE4C6F, 0x0, RomFlags::SWAP_16)];
static E_14: &[RomEntry] =
    &[rom("heated-barrel_bg-3.u076", 0x80000, 0x83850E2D, 0x0, RomFlags::SWAP_16)];
static E_15: &[RomEntry] = &[rom("barrel_8.u106", 0x20000, 0x489E5B1D, 0x0, RomFlags::NONE)];
static E_16: &[RomEntry] = &[
    rom("1e_ver2.9k", 0x20000, 0xB30BD632, 0x0, RomFlags::SKIP_3),
    rom("2e_ver2.9m", 0x20000, 0xF3A23056, 0x1, RomFlags::SKIP_3),
    rom("3e_ver2.9f", 0x20000, 0xA2C41715, 0x2, RomFlags::SKIP_3),
    rom("4e_ver2.9h", 0x20000, 0xA50F4F08, 0x3, RomFlags::SKIP_3),
];
static E_17: &[RomEntry] = &[
    rom("barrel_1.u025.9k", 0x20000, 0xB360C9CD, 0x0, RomFlags::SKIP_3),
    rom("barrel_2.u024.9m", 0x20000, 0x06730AAC, 0x1, RomFlags::SKIP_3),
    rom("barrel_3.u026.9f", 0x20000, 0x63FFF651, 0x2, RomFlags::SKIP_3),
    rom("barrel_4.u023.9h", 0x20000, 0x7A119FD5, 0x3, RomFlags::SKIP_3),
];
static E_18: &[RomEntry] = &[rom("u1110.a6", 0x10000, 0x790BDBA4, 0x0, RomFlags::NONE)];
static E_19: &[RomEntry] = &[
    rom("barrel_6.u077.5t", 0x10000, 0xBEA3C581, 0x0, RomFlags::SKIP_1),
    rom("barrel_5.u072.5v", 0x10000, 0x5604D155, 0x1, RomFlags::SKIP_1),
];
static E_20: &[RomEntry] = &[
    rom("barrel.1h", 0x20000, 0xD5A85C36, 0x0, RomFlags::SKIP_3),
    rom("barrel.2h", 0x20000, 0x5104D463, 0x1, RomFlags::SKIP_3),
    rom("barrel.3h", 0x20000, 0x823373A0, 0x2, RomFlags::SKIP_3),
    rom("barrel.4h", 0x20000, 0x19A8606B, 0x3, RomFlags::SKIP_3),
];
static E_21: &[RomEntry] = &[
    rom("1e_ver2.9k", 0x20000, 0xB30BD632, 0x0, RomFlags::SKIP_3),
    rom("2u", 0x20000, 0x289DD629, 0x1, RomFlags::SKIP_3),
    rom("3e_ver2.9f", 0x20000, 0xA2C41715, 0x2, RomFlags::SKIP_3),
    rom("4e_ver2.9h", 0x20000, 0xA50F4F08, 0x3, RomFlags::SKIP_3),
];
static E_22: &[RomEntry] = &[
    rom("2.u025", 0x40000, 0xB34DC60C, 0x0, RomFlags::SKIP_3),
    rom("1.u024", 0x40000, 0x16A3754F, 0x1, RomFlags::SKIP_3),
    rom("4.u026", 0x40000, 0xFAE85C88, 0x2, RomFlags::SKIP_3),
    rom("3.u023", 0x40000, 0x3B035081, 0x3, RomFlags::SKIP_3),
];
static E_23: &[RomEntry] = &[
    rom("2.025", 0x20000, 0xBE9C6E5A, 0x0, RomFlags::SKIP_3),
    rom("1.024", 0x20000, 0x0D6B663D, 0x1, RomFlags::SKIP_3),
    rom("4.026", 0x20000, 0xBB8C0132, 0x2, RomFlags::SKIP_3),
    rom("3.023", 0x20000, 0xBB16E5D0, 0x3, RomFlags::SKIP_3),
];
static E_24: &[RomEntry] = &[rom("8.016", 0x10000, 0x4AB76E43, 0x0, RomFlags::NONE)];
static E_25: &[RomEntry] = &[
    rom("11.620", 0x10000, 0x58E0E41F, 0x0, RomFlags::SKIP_1),
    rom("10.615", 0x10000, 0x9C22BC13, 0x1, RomFlags::SKIP_1),
];
static E_26: &[RomEntry] = &[
    rom("obj1.748", 0x200000, 0x0DFAF26D, 0x0, RomFlags::SWAP_16),
    rom("obj2.756", 0x200000, 0x32B1516A, 0x200000, RomFlags::SWAP_16),
    rom("obj3.743", 0x100000, 0x5AF0114E, 0x400000, RomFlags::SWAP_16),
    rom("obj4.757", 0x100000, 0x7448B054, 0x500000, RomFlags::SWAP_16),
];
static E_27: &[RomEntry] = &[rom("bg1.618", 0x100000, 0x78FBBB84, 0x0, RomFlags::SWAP_16)];
static E_28: &[RomEntry] = &[rom("bg2.619", 0x100000, 0x8AC192A5, 0x0, RomFlags::SWAP_16)];
static E_29: &[RomEntry] = &[rom("pcm.922", 0x80000, 0x59CBEF10, 0x0, RomFlags::NONE)];
static E_30: &[RomEntry] = &[
    rom("rb-p1.25", 0x40000, 0x0995C511, 0x0, RomFlags::SKIP_3),
    rom("rb-p2.24", 0x40000, 0xC9EB756F, 0x1, RomFlags::SKIP_3),
    rom("rb-p3.26", 0x40000, 0xFE2F08A8, 0x2, RomFlags::SKIP_3),
    rom("rb-p4.23", 0x40000, 0xF558962A, 0x3, RomFlags::SKIP_3),
];
static E_31: &[RomEntry] = &[rom("rb-s.016", 0x10000, 0x8439BF5B, 0x0, RomFlags::NONE)];
static E_32: &[RomEntry] = &[
    rom("rb-f1.620", 0x10000, 0x792C403D, 0x0, RomFlags::SKIP_1),
    rom("rb-f2.615", 0x10000, 0xA30E0903, 0x1, RomFlags::SKIP_1),
];
static E_33: &[RomEntry] = &[
    rom("rb-spr01.748", 0x100000, 0x11A3479D, 0x0, RomFlags::SWAP_16),
    rom("rb-spr23.756", 0x100000, 0xFD08A761, 0x100000, RomFlags::SWAP_16),
];
static E_34: &[RomEntry] = &[rom("rb-bg-01.618", 0x100000, 0x6A4CA7E7, 0x0, RomFlags::SWAP_16)];
static E_35: &[RomEntry] = &[rom("rb-bg-2.619", 0x100000, 0xA9B5C85E, 0x0, RomFlags::SWAP_16)];
static E_36: &[RomEntry] = &[rom("rb-ad.922", 0x20000, 0xA364CB42, 0x0, RomFlags::NONE)];
static E_37: &[RomEntry] = &[rom("copx-d2.313", 0x40000, 0xA6732FF9, 0x0, RomFlags::NONE)];
static E_38: &[RomEntry] = &[
    rom("rom1.u025", 0x40000, 0x686C25EA, 0x0, RomFlags::SKIP_3),
    rom("rom2.u024", 0x40000, 0x2400662E, 0x1, RomFlags::SKIP_3),
    rom("rom3.u026", 0x40000, 0x22857489, 0x2, RomFlags::SKIP_3),
    rom("rom4.u023", 0x40000, 0xAD8DE15B, 0x3, RomFlags::SKIP_3),
];
static E_39: &[RomEntry] = &[
    rom("denjin_1.u025", 0x40000, 0xB23A6E6F, 0x0, RomFlags::SKIP_3),
    rom("denjin_2.u024", 0x40000, 0x4FDE59E7, 0x1, RomFlags::SKIP_3),
    rom("denjin_3.u026", 0x40000, 0x4F10292B, 0x2, RomFlags::SKIP_3),
    rom("denjin_4.u023", 0x40000, 0x209F1F6B, 0x3, RomFlags::SKIP_3),
];
static E_40: &[RomEntry] = &[rom("denjin_7.u1016", 0x10000, 0x970F36DD, 0x0, RomFlags::NONE)];
static E_41: &[RomEntry] = &[
    rom("denjin_6.u0620", 0x10000, 0xE1F759B1, 0x0, RomFlags::SKIP_1),
    rom("denjin_5.u0615", 0x10000, 0xCC36AF0D, 0x1, RomFlags::SKIP_1),
];
static E_42: &[RomEntry] = &[
    rom("obj-0-3.748", 0x200000, 0x67C26A67, 0x0, RomFlags::SWAP_16),
    rom("obj-4-5.756", 0x100000, 0x01F8D4E6, 0x200000, RomFlags::SWAP_16),
    rom("obj-6-7.743", 0x100000, 0xE5805757, 0x300000, RomFlags::SWAP_16),
    rom("obj-8-9.757", 0x100000, 0xC8F7E1C9, 0x400000, RomFlags::SWAP_16),
];
static E_43: &[RomEntry] = &[rom("bg-1-ab.618", 0x100000, 0xEAAD151A, 0x0, RomFlags::SWAP_16)];
static E_44: &[RomEntry] = &[rom("bg-2-ab.617", 0x100000, 0x40938F74, 0x0, RomFlags::SWAP_16)];
static E_45: &[RomEntry] = &[rom("bg-3-ab.619", 0x100000, 0xDE7366EE, 0x0, RomFlags::SWAP_16)];
static E_46: &[RomEntry] = &[rom("denjin_8.u0922", 0x40000, 0xA11ADB8F, 0x0, RomFlags::NONE)];
static E_47: &[RomEntry] = &[
    rom("rom1.025", 0x40000, 0x44A648E8, 0x0, RomFlags::SKIP_3),
    rom("rom2.024", 0x40000, 0xE5EE8FE0, 0x1, RomFlags::SKIP_3),
    rom("rom3.026", 0x40000, 0x781B942E, 0x2, RomFlags::SKIP_3),
    rom("rom4.023", 0x40000, 0x502A588B, 0x3, RomFlags::SKIP_3),
];
static E_48: &[RomEntry] = &[rom("rom5.016", 0x10000, 0x7FE7E352, 0x0, RomFlags::NONE)];
static E_49: &[RomEntry] = &[
    rom("rom7.620", 0x10000, 0xE1F759B1, 0x0, RomFlags::SKIP_1),
    rom("rom8.615", 0x10000, 0xCC36AF0D, 0x1, RomFlags::SKIP_1),
];
static E_50: &[RomEntry] = &[rom("rom6.922", 0x40000, 0x09E13213, 0x0, RomFlags::NONE)];
static E_51: &[RomEntry] = &[
    rom("scc_01.bin", 0x40000, 0xC122203C, 0x0, RomFlags::SKIP_3),
    rom("scc_02.bin", 0x40000, 0x105511B4, 0x1, RomFlags::SKIP_3),
    rom("scc_03.bin", 0x40000, 0x2D23D78F, 0x2, RomFlags::SKIP_3),
    rom("scc_04.bin", 0x40000, 0xE8877461, 0x3, RomFlags::SKIP_3),
];
static E_52: &[RomEntry] = &[rom("seibu7.8a", 0x10000, 0xF63329F9, 0x0, RomFlags::NONE)];
static E_53: &[RomEntry] = &[
    rom("scc_06.bin", 0x10000, 0xF1A18EC6, 0x0, RomFlags::SKIP_1),
    rom("scc_05.bin", 0x10000, 0xC0358503, 0x1, RomFlags::SKIP_1),
];
static E_54: &[RomEntry] = &[rom("obj.8c", 0x100000, 0xE2377895, 0x0, RomFlags::SWAP_16)];
static E_55: &[RomEntry] = &[rom("back-1.4y", 0x100000, 0x3DFEA0EC, 0x0, RomFlags::SWAP_16)];
static E_56: &[RomEntry] = &[rom("back-2.6y", 0x80000, 0xE07712AF, 0x0, RomFlags::SWAP_16)];
static E_57: &[RomEntry] = &[rom("seibu8.7a", 0x40000, 0x6F594808, 0x0, RomFlags::NONE)];
static E_58: &[RomEntry] = &[
    rom("soca_1.bin", 0x40000, 0xD5F76BD6, 0x0, RomFlags::SKIP_3),
    rom("soca_2.bin", 0x40000, 0x34966AA1, 0x1, RomFlags::SKIP_3),
    rom("soca_3.bin", 0x40000, 0x2B7934EC, 0x2, RomFlags::SKIP_3),
    rom("soca_4.bin", 0x40000, 0xF4AA1D90, 0x3, RomFlags::SKIP_3),
];
static E_59: &[RomEntry] = &[
    rom("soca_6.bin", 0x10000, 0xA9E15910, 0x0, RomFlags::SKIP_1),
    rom("soca_5.bin", 0x10000, 0x73A3E024, 0x1, RomFlags::SKIP_1),
];
static E_60: &[RomEntry] = &[
    rom("1-10n.bin", 0x40000, 0xD4F37BF2, 0x0, RomFlags::SKIP_3),
    rom("2-10q.bin", 0x40000, 0xF06E8743, 0x1, RomFlags::SKIP_3),
    rom("3-10f.bin", 0x40000, 0x226F65F9, 0x2, RomFlags::SKIP_3),
    rom("4-10k.bin", 0x40000, 0x8FF16A9E, 0x3, RomFlags::SKIP_3),
];
static E_61: &[RomEntry] = &[
    rom("1_10n.bin", 0x40000, 0xB67835C5, 0x0, RomFlags::SKIP_3),
    rom("2_10q.bin", 0x40000, 0xDE65509C, 0x1, RomFlags::SKIP_3),
    rom("3_10f.bin", 0x40000, 0xC0333F0C, 0x2, RomFlags::SKIP_3),
    rom("4_10k.bin", 0x40000, 0x288F11D4, 0x3, RomFlags::SKIP_3),
];
static E_62: &[RomEntry] = &[
    rom("6_7x.bin", 0x10000, 0x7981366E, 0x0, RomFlags::SKIP_1),
    rom("5_7y.bin", 0x10000, 0x26CBFAF0, 0x1, RomFlags::SKIP_1),
];
static E_63: &[RomEntry] = &[rom("8_7a.bin", 0x40000, 0x6F594808, 0x0, RomFlags::NONE)];
static E_64: &[RomEntry] = &[
    rom("seibu1.10n", 0x40000, 0xE91FDC95, 0x0, RomFlags::SKIP_3),
    rom("seibu2.10q", 0x40000, 0x7816DF3C, 0x1, RomFlags::SKIP_3),
    rom("seibu3.10f", 0x40000, 0x3BE8A330, 0x2, RomFlags::SKIP_3),
    rom("seibu4.10k", 0x40000, 0xF30167EA, 0x3, RomFlags::SKIP_3),
];
static E_65: &[RomEntry] = &[
    rom("seibu6.7x", 0x10000, 0x21C1E1B8, 0x0, RomFlags::SKIP_1),
    rom("seibu5.7y", 0x10000, 0x955D9FD7, 0x1, RomFlags::SKIP_1),
];
static E_66: &[RomEntry] = &[
    rom("u025.1", 0x40000, 0xA94E7780, 0x0, RomFlags::SKIP_3),
    rom("u024.2", 0x40000, 0xCB5F0748, 0x1, RomFlags::SKIP_3),
    rom("u026.3", 0x40000, 0xF71CC626, 0x2, RomFlags::SKIP_3),
    rom("u023.4", 0x40000, 0x2BA10E6C, 0x3, RomFlags::SKIP_3),
];
static E_67: &[RomEntry] = &[
    rom("1.u025", 0x40000, 0x5191E895, 0x0, RomFlags::SKIP_3),
    rom("2.u024", 0x40000, 0x6C566F43, 0x1, RomFlags::SKIP_3),
    rom("3.u026", 0x40000, 0xE75BC773, 0x2, RomFlags::SKIP_3),
    rom("4.u023", 0x40000, 0x6C2B037E, 0x3, RomFlags::SKIP_3),
];
static E_68: &[RomEntry] = &[
    rom("1", 0x40000, 0xD4F37BF2, 0x0, RomFlags::SKIP_3),
    rom("2", 0x40000, 0x6967D6F9, 0x1, RomFlags::SKIP_3),
    rom("3", 0x40000, 0x226F65F9, 0x2, RomFlags::SKIP_3),
    rom("4", 0x40000, 0x8FF16A9E, 0x3, RomFlags::SKIP_3),
];
static E_69: &[RomEntry] = &[rom("7", 0x10000, 0xF63329F9, 0x0, RomFlags::NONE)];
static E_70: &[RomEntry] = &[
    rom("6", 0x10000, 0x7EDB1700, 0x0, RomFlags::SKIP_1),
    rom("5", 0x10000, 0xEC21C8DC, 0x1, RomFlags::SKIP_1),
];
static E_71: &[RomEntry] = &[rom("8", 0x40000, 0x6F594808, 0x0, RomFlags::NONE)];

static REG_LEGIONNA: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E_0 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0x00, entries: E_1 },
    RomRegionDesc { name: "user1", total_size: 0x20000, fill_byte: 0x00, entries: E_2 },
    RomRegionDesc { name: "sprite", total_size: 0x200000, fill_byte: 0x00, entries: E_3 },
    RomRegionDesc { name: "back", total_size: 0x100000, fill_byte: 0x00, entries: E_4 },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: E_5 },
];
static REG_LEGIONNAU: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E_6 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0x00, entries: E_1 },
    RomRegionDesc { name: "user1", total_size: 0x20000, fill_byte: 0x00, entries: E_2 },
    RomRegionDesc { name: "sprite", total_size: 0x200000, fill_byte: 0x00, entries: E_3 },
    RomRegionDesc { name: "back", total_size: 0x100000, fill_byte: 0x00, entries: E_4 },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: E_5 },
];
static REG_LEGIONNAJ: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E_7 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0x00, entries: E_1 },
    RomRegionDesc { name: "user1", total_size: 0x20000, fill_byte: 0x00, entries: E_2 },
    RomRegionDesc { name: "sprite", total_size: 0x200000, fill_byte: 0x00, entries: E_3 },
    RomRegionDesc { name: "back", total_size: 0x100000, fill_byte: 0x00, entries: E_4 },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: E_5 },
];
static REG_HEATBRL: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E_8 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0x00, entries: E_9 },
    RomRegionDesc { name: "char", total_size: 0x20000, fill_byte: 0x00, entries: E_10 },
    RomRegionDesc { name: "sprite", total_size: 0x200000, fill_byte: 0x00, entries: E_11 },
    RomRegionDesc { name: "back", total_size: 0x100000, fill_byte: 0x00, entries: E_12 },
    RomRegionDesc { name: "mid", total_size: 0x80000, fill_byte: 0x00, entries: E_13 },
    RomRegionDesc { name: "fore", total_size: 0x80000, fill_byte: 0x00, entries: E_14 },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: E_15 },
];
static REG_HEATBRL2: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E_16 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0x00, entries: E_9 },
    RomRegionDesc { name: "char", total_size: 0x20000, fill_byte: 0x00, entries: E_10 },
    RomRegionDesc { name: "sprite", total_size: 0x200000, fill_byte: 0x00, entries: E_11 },
    RomRegionDesc { name: "back", total_size: 0x100000, fill_byte: 0x00, entries: E_12 },
    RomRegionDesc { name: "mid", total_size: 0x80000, fill_byte: 0x00, entries: E_13 },
    RomRegionDesc { name: "fore", total_size: 0x80000, fill_byte: 0x00, entries: E_14 },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: E_15 },
];
static REG_HEATBRL3: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E_17 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0x00, entries: E_18 },
    RomRegionDesc { name: "char", total_size: 0x20000, fill_byte: 0x00, entries: E_19 },
    RomRegionDesc { name: "sprite", total_size: 0x200000, fill_byte: 0x00, entries: E_11 },
    RomRegionDesc { name: "back", total_size: 0x100000, fill_byte: 0x00, entries: E_12 },
    RomRegionDesc { name: "mid", total_size: 0x80000, fill_byte: 0x00, entries: E_13 },
    RomRegionDesc { name: "fore", total_size: 0x80000, fill_byte: 0x00, entries: E_14 },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: E_15 },
];
static REG_HEATBRLO: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E_20 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0x00, entries: E_9 },
    RomRegionDesc { name: "char", total_size: 0x20000, fill_byte: 0x00, entries: E_10 },
    RomRegionDesc { name: "sprite", total_size: 0x200000, fill_byte: 0x00, entries: E_11 },
    RomRegionDesc { name: "back", total_size: 0x100000, fill_byte: 0x00, entries: E_12 },
    RomRegionDesc { name: "mid", total_size: 0x80000, fill_byte: 0x00, entries: E_13 },
    RomRegionDesc { name: "fore", total_size: 0x80000, fill_byte: 0x00, entries: E_14 },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: E_15 },
];
static REG_HEATBRLU: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x80000, fill_byte: 0x00, entries: E_21 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0x00, entries: E_9 },
    RomRegionDesc { name: "char", total_size: 0x20000, fill_byte: 0x00, entries: E_10 },
    RomRegionDesc { name: "sprite", total_size: 0x200000, fill_byte: 0x00, entries: E_11 },
    RomRegionDesc { name: "back", total_size: 0x100000, fill_byte: 0x00, entries: E_12 },
    RomRegionDesc { name: "mid", total_size: 0x80000, fill_byte: 0x00, entries: E_13 },
    RomRegionDesc { name: "fore", total_size: 0x80000, fill_byte: 0x00, entries: E_14 },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: E_15 },
];
static REG_HEATBRLE: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E_22 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0x00, entries: E_9 },
    RomRegionDesc { name: "char", total_size: 0x20000, fill_byte: 0x00, entries: E_10 },
    RomRegionDesc { name: "sprite", total_size: 0x200000, fill_byte: 0x00, entries: E_11 },
    RomRegionDesc { name: "back", total_size: 0x100000, fill_byte: 0x00, entries: E_12 },
    RomRegionDesc { name: "mid", total_size: 0x80000, fill_byte: 0x00, entries: E_13 },
    RomRegionDesc { name: "fore", total_size: 0x80000, fill_byte: 0x00, entries: E_14 },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: E_15 },
];
static REG_GODZILLA: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E_23 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0x00, entries: E_24 },
    RomRegionDesc { name: "char", total_size: 0x20000, fill_byte: 0x00, entries: E_25 },
    RomRegionDesc { name: "sprite", total_size: 0x800000, fill_byte: 0x00, entries: E_26 },
    RomRegionDesc { name: "back", total_size: 0x100000, fill_byte: 0x00, entries: E_27 },
    RomRegionDesc { name: "fore", total_size: 0x100000, fill_byte: 0x00, entries: E_28 },
    RomRegionDesc { name: "oki", total_size: 0x80000, fill_byte: 0x00, entries: E_29 },
];
static REG_GRAINBOW: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E_30 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0x00, entries: E_31 },
    RomRegionDesc { name: "char", total_size: 0x20000, fill_byte: 0x00, entries: E_32 },
    RomRegionDesc { name: "sprite", total_size: 0x200000, fill_byte: 0x00, entries: E_33 },
    RomRegionDesc { name: "back", total_size: 0x100000, fill_byte: 0x00, entries: E_34 },
    RomRegionDesc { name: "fore", total_size: 0x100000, fill_byte: 0x00, entries: E_35 },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: E_36 },
    RomRegionDesc { name: "user1", total_size: 0x40000, fill_byte: 0x00, entries: E_37 },
];
static REG_GRAINBOWK: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E_38 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0x00, entries: E_31 },
    RomRegionDesc { name: "char", total_size: 0x20000, fill_byte: 0x00, entries: E_32 },
    RomRegionDesc { name: "sprite", total_size: 0x200000, fill_byte: 0x00, entries: E_33 },
    RomRegionDesc { name: "back", total_size: 0x100000, fill_byte: 0x00, entries: E_34 },
    RomRegionDesc { name: "fore", total_size: 0x100000, fill_byte: 0x00, entries: E_35 },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: E_36 },
    RomRegionDesc { name: "user1", total_size: 0x40000, fill_byte: 0x00, entries: E_37 },
];
static REG_DENJINMK: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E_39 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0x00, entries: E_40 },
    RomRegionDesc { name: "char", total_size: 0x20000, fill_byte: 0x00, entries: E_41 },
    RomRegionDesc { name: "sprite", total_size: 0x500000, fill_byte: 0x00, entries: E_42 },
    RomRegionDesc { name: "back", total_size: 0x100000, fill_byte: 0x00, entries: E_43 },
    RomRegionDesc { name: "mid", total_size: 0x100000, fill_byte: 0x00, entries: E_44 },
    RomRegionDesc { name: "fore", total_size: 0x100000, fill_byte: 0x00, entries: E_45 },
    RomRegionDesc { name: "oki", total_size: 0x80000, fill_byte: 0x00, entries: E_46 },
];
static REG_DENJINMKA: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E_47 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0x00, entries: E_48 },
    RomRegionDesc { name: "char", total_size: 0x20000, fill_byte: 0x00, entries: E_49 },
    RomRegionDesc { name: "sprite", total_size: 0x500000, fill_byte: 0x00, entries: E_42 },
    RomRegionDesc { name: "back", total_size: 0x100000, fill_byte: 0x00, entries: E_43 },
    RomRegionDesc { name: "mid", total_size: 0x100000, fill_byte: 0x00, entries: E_44 },
    RomRegionDesc { name: "fore", total_size: 0x100000, fill_byte: 0x00, entries: E_45 },
    RomRegionDesc { name: "oki", total_size: 0x80000, fill_byte: 0x00, entries: E_50 },
];
static REG_CUPSOC: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E_51 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0x00, entries: E_52 },
    RomRegionDesc { name: "char", total_size: 0x20000, fill_byte: 0x00, entries: E_53 },
    RomRegionDesc { name: "sprite", total_size: 0x200000, fill_byte: 0x00, entries: E_54 },
    RomRegionDesc { name: "back", total_size: 0x100000, fill_byte: 0x00, entries: E_55 },
    RomRegionDesc { name: "fore", total_size: 0x80000, fill_byte: 0x00, entries: E_56 },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: E_57 },
];
static REG_CUPSOCA: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E_58 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0x00, entries: E_52 },
    RomRegionDesc { name: "char", total_size: 0x20000, fill_byte: 0x00, entries: E_59 },
    RomRegionDesc { name: "sprite", total_size: 0x200000, fill_byte: 0x00, entries: E_54 },
    RomRegionDesc { name: "back", total_size: 0x100000, fill_byte: 0x00, entries: E_55 },
    RomRegionDesc { name: "fore", total_size: 0x80000, fill_byte: 0x00, entries: E_56 },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: E_57 },
];
static REG_CUPSOCB: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E_60 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0x00, entries: E_52 },
    RomRegionDesc { name: "char", total_size: 0x20000, fill_byte: 0x00, entries: E_59 },
    RomRegionDesc { name: "sprite", total_size: 0x200000, fill_byte: 0x00, entries: E_54 },
    RomRegionDesc { name: "back", total_size: 0x100000, fill_byte: 0x00, entries: E_55 },
    RomRegionDesc { name: "fore", total_size: 0x80000, fill_byte: 0x00, entries: E_56 },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: E_57 },
];
static REG_CUPSOCS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E_61 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0x00, entries: E_52 },
    RomRegionDesc { name: "char", total_size: 0x20000, fill_byte: 0x00, entries: E_62 },
    RomRegionDesc { name: "sprite", total_size: 0x200000, fill_byte: 0x00, entries: E_54 },
    RomRegionDesc { name: "back", total_size: 0x100000, fill_byte: 0x00, entries: E_55 },
    RomRegionDesc { name: "fore", total_size: 0x80000, fill_byte: 0x00, entries: E_56 },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: E_63 },
];
static REG_CUPSOCS2: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E_64 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0x00, entries: E_52 },
    RomRegionDesc { name: "char", total_size: 0x20000, fill_byte: 0x00, entries: E_65 },
    RomRegionDesc { name: "sprite", total_size: 0x200000, fill_byte: 0x00, entries: E_54 },
    RomRegionDesc { name: "back", total_size: 0x100000, fill_byte: 0x00, entries: E_55 },
    RomRegionDesc { name: "fore", total_size: 0x80000, fill_byte: 0x00, entries: E_56 },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: E_57 },
];
static REG_OLYSOC92: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E_66 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0x00, entries: E_52 },
    RomRegionDesc { name: "char", total_size: 0x20000, fill_byte: 0x00, entries: E_65 },
    RomRegionDesc { name: "sprite", total_size: 0x200000, fill_byte: 0x00, entries: E_54 },
    RomRegionDesc { name: "back", total_size: 0x100000, fill_byte: 0x00, entries: E_55 },
    RomRegionDesc { name: "fore", total_size: 0x80000, fill_byte: 0x00, entries: E_56 },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: E_57 },
];
static REG_OLYSOC92A: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E_67 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0x00, entries: E_52 },
    RomRegionDesc { name: "char", total_size: 0x20000, fill_byte: 0x00, entries: E_62 },
    RomRegionDesc { name: "sprite", total_size: 0x200000, fill_byte: 0x00, entries: E_54 },
    RomRegionDesc { name: "back", total_size: 0x100000, fill_byte: 0x00, entries: E_55 },
    RomRegionDesc { name: "fore", total_size: 0x80000, fill_byte: 0x00, entries: E_56 },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: E_57 },
];
static REG_OLYSOC92B: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E_68 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0x00, entries: E_69 },
    RomRegionDesc { name: "char", total_size: 0x20000, fill_byte: 0x00, entries: E_70 },
    RomRegionDesc { name: "sprite", total_size: 0x200000, fill_byte: 0x00, entries: E_54 },
    RomRegionDesc { name: "back", total_size: 0x100000, fill_byte: 0x00, entries: E_55 },
    RomRegionDesc { name: "fore", total_size: 0x80000, fill_byte: 0x00, entries: E_56 },
    RomRegionDesc { name: "oki", total_size: 0x40000, fill_byte: 0x00, entries: E_71 },
];

/// All `legionna` ROM set descriptors (22 sets).
pub static ROM_SETS: &[RomSetDesc] = &[
    RomSetDesc {
        shortname: "legionna",
        parent: None,
        bios: None,
        description: "Legionnaire (World)",
        year: "1992",
        manufacturer: "TAD Corporation",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 256,
            height: 224,
            refresh_hz: 60.0,
            orientation: Orientation::Horizontal,
        },
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_LEGIONNA,
    },
    RomSetDesc {
        shortname: "legionnau",
        parent: Some("legionna"),
        bios: None,
        description: "Legionnaire (US)",
        year: "1992",
        manufacturer: "TAD Corporation (Fabtek license)",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 256,
            height: 224,
            refresh_hz: 60.0,
            orientation: Orientation::Horizontal,
        },
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_LEGIONNAU,
    },
    RomSetDesc {
        shortname: "legionnaj",
        parent: Some("legionna"),
        bios: None,
        description: "Legionnaire (Japan)",
        year: "1992",
        manufacturer: "TAD Corporation",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 256,
            height: 224,
            refresh_hz: 60.0,
            orientation: Orientation::Horizontal,
        },
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_LEGIONNAJ,
    },
    RomSetDesc {
        shortname: "heatbrl",
        parent: None,
        bios: None,
        description: "Heated Barrel (World version 3)",
        year: "1992",
        manufacturer: "TAD Corporation",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 256,
            height: 256,
            refresh_hz: 60.0,
            orientation: Orientation::Horizontal,
        },
        players: 4,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_HEATBRL,
    },
    RomSetDesc {
        shortname: "heatbrl2",
        parent: Some("heatbrl"),
        bios: None,
        description: "Heated Barrel (World version 2)",
        year: "1992",
        manufacturer: "TAD Corporation",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 256,
            height: 256,
            refresh_hz: 60.0,
            orientation: Orientation::Horizontal,
        },
        players: 4,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_HEATBRL2,
    },
    RomSetDesc {
        shortname: "heatbrl3",
        parent: Some("heatbrl"),
        bios: None,
        description: "Heated Barrel (World version ?)",
        year: "1992",
        manufacturer: "TAD Corporation",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 256,
            height: 256,
            refresh_hz: 60.0,
            orientation: Orientation::Horizontal,
        },
        players: 4,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_HEATBRL3,
    },
    RomSetDesc {
        shortname: "heatbrlo",
        parent: Some("heatbrl"),
        bios: None,
        description: "Heated Barrel (World old version)",
        year: "1992",
        manufacturer: "TAD Corporation",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 256,
            height: 256,
            refresh_hz: 60.0,
            orientation: Orientation::Horizontal,
        },
        players: 4,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_HEATBRLO,
    },
    RomSetDesc {
        shortname: "heatbrlu",
        parent: Some("heatbrl"),
        bios: None,
        description: "Heated Barrel (US)",
        year: "1992",
        manufacturer: "TAD Corporation",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 256,
            height: 256,
            refresh_hz: 60.0,
            orientation: Orientation::Horizontal,
        },
        players: 4,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_HEATBRLU,
    },
    RomSetDesc {
        shortname: "heatbrle",
        parent: Some("heatbrl"),
        bios: None,
        description: "Heated Barrel (Electronic Devices license)",
        year: "1992",
        manufacturer: "TAD Corporation (Electronic Devices license)",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 256,
            height: 256,
            refresh_hz: 60.0,
            orientation: Orientation::Horizontal,
        },
        players: 4,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_HEATBRLE,
    },
    RomSetDesc {
        shortname: "godzilla",
        parent: None,
        bios: None,
        description: "Godzilla (Japan)",
        year: "1993",
        manufacturer: "Banpresto",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 224,
            refresh_hz: 7_159_090.0 / (455.0 * 258.0),
            orientation: Orientation::Horizontal,
        },
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_GODZILLA,
    },
    RomSetDesc {
        shortname: "grainbow",
        parent: None,
        bios: None,
        description: "SD Gundam Sangokushi Rainbow Tairiku Senki (Japan)",
        year: "1993",
        manufacturer: "Banpresto",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 224,
            refresh_hz: 60.0,
            orientation: Orientation::Horizontal,
        },
        players: 4,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_GRAINBOW,
    },
    RomSetDesc {
        shortname: "grainbowk",
        parent: Some("grainbow"),
        bios: None,
        description: "SD Gundam Sangokushi Rainbow Tairiku Senki (Korea)",
        year: "1993",
        manufacturer: "Banpresto",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 224,
            refresh_hz: 60.0,
            orientation: Orientation::Horizontal,
        },
        players: 4,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_GRAINBOWK,
    },
    RomSetDesc {
        shortname: "denjinmk",
        parent: None,
        bios: None,
        description: "Denjin Makai (set 1)",
        year: "1994",
        manufacturer: "Winkysoft (Banpresto license)",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 256,
            refresh_hz: 56.0,
            orientation: Orientation::Horizontal,
        },
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_DENJINMK,
    },
    RomSetDesc {
        shortname: "denjinmka",
        parent: Some("denjinmk"),
        bios: None,
        description: "Denjin Makai (set 2)",
        year: "1994",
        manufacturer: "Winkysoft (Banpresto license)",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 256,
            refresh_hz: 56.0,
            orientation: Orientation::Horizontal,
        },
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_DENJINMKA,
    },
    RomSetDesc {
        shortname: "cupsoc",
        parent: None,
        bios: None,
        description: "Seibu Cup Soccer (set 1)",
        year: "1992",
        manufacturer: "Seibu Kaihatsu",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 240,
            refresh_hz: 60.0,
            orientation: Orientation::Horizontal,
        },
        players: 4,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_CUPSOC,
    },
    RomSetDesc {
        shortname: "cupsoca",
        parent: Some("cupsoc"),
        bios: None,
        description: "Seibu Cup Soccer (set 2)",
        year: "1992",
        manufacturer: "Seibu Kaihatsu",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 240,
            refresh_hz: 60.0,
            orientation: Orientation::Horizontal,
        },
        players: 4,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_CUPSOCA,
    },
    RomSetDesc {
        shortname: "cupsocb",
        parent: Some("cupsoc"),
        bios: None,
        description: "Seibu Cup Soccer (set 3)",
        year: "1992",
        manufacturer: "Seibu Kaihatsu",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 240,
            refresh_hz: 60.0,
            orientation: Orientation::Horizontal,
        },
        players: 4,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_CUPSOCB,
    },
    RomSetDesc {
        shortname: "cupsocs",
        parent: Some("cupsoc"),
        bios: None,
        description: "Seibu Cup Soccer :Selection: (set 1)",
        year: "1992",
        manufacturer: "Seibu Kaihatsu",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 240,
            refresh_hz: 60.0,
            orientation: Orientation::Horizontal,
        },
        players: 4,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_CUPSOCS,
    },
    RomSetDesc {
        shortname: "cupsocs2",
        parent: Some("cupsoc"),
        bios: None,
        description: "Seibu Cup Soccer :Selection: (set 2)",
        year: "1992",
        manufacturer: "Seibu Kaihatsu",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 240,
            refresh_hz: 60.0,
            orientation: Orientation::Horizontal,
        },
        players: 4,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_CUPSOCS2,
    },
    RomSetDesc {
        shortname: "olysoc92",
        parent: Some("cupsoc"),
        bios: None,
        description: "Olympic Soccer '92 (set 1)",
        year: "1992",
        manufacturer: "Seibu Kaihatsu",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 240,
            refresh_hz: 60.0,
            orientation: Orientation::Horizontal,
        },
        players: 4,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_OLYSOC92,
    },
    RomSetDesc {
        shortname: "olysoc92a",
        parent: Some("cupsoc"),
        bios: None,
        description: "Olympic Soccer '92 (set 2)",
        year: "1992",
        manufacturer: "Seibu Kaihatsu",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 240,
            refresh_hz: 60.0,
            orientation: Orientation::Horizontal,
        },
        players: 4,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_OLYSOC92A,
    },
    RomSetDesc {
        shortname: "olysoc92b",
        parent: Some("cupsoc"),
        bios: None,
        description: "Olympic Soccer '92 (set 3)",
        year: "1992",
        manufacturer: "Seibu Kaihatsu",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 240,
            refresh_hz: 60.0,
            orientation: Orientation::Horizontal,
        },
        players: 4,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_OLYSOC92B,
    },
];
