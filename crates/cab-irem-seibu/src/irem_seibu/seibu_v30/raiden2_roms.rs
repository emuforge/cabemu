//! Static ROM set descriptors for Raiden II / Raiden DX / Zero Team / X Se Dae (`raiden2.cpp`).
//!
//! Reference: MAME `seibu/raiden2.cpp` (LGPL-2.1+).

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

/// Driver identifier for `raiden2` hardware.
pub const DRIVER_ID: &str = "raiden2";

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
    rom("prg0.u0211", 0x80000, 0x09475EC4, 0x0, RomFlags::SKIP_1),
    rom("prg1.u0212", 0x80000, 0x4609B5F2, 0x1, RomFlags::SKIP_1),
];
static E_1: &[RomEntry] = &[rom("snd.u1110", 0x10000, 0xF51A28F9, 0x0, RomFlags::NONE)];
static E_2: &[RomEntry] = &[rom("seibu7.u0724", 0x20000, 0xC9EC9469, 0x0, RomFlags::NONE)];
static E_3: &[RomEntry] = &[rom("seibu6.u1017", 0x40000, 0xFB0FCA23, 0x0, RomFlags::NONE)];
static E_4: &[RomEntry] = &[
    rom("raiden_2_seibu_bg-1.u075", 0x200000, 0xE61AD38E, 0x0, RomFlags::NONE),
    rom("raiden_2_seibu_bg-2.u0714", 0x200000, 0xA694A4BB, 0x200000, RomFlags::NONE),
];
static E_5: &[RomEntry] = &[
    rom("raiden_2_seibu_obj-1.u0811", 0x200000, 0xFF08EF0B, 0x0, RomFlags::GROUP_2_SKIP_2),
    rom("raiden_2_seibu_obj-2.u082", 0x200000, 0x638EB771, 0x2, RomFlags::GROUP_2_SKIP_2),
    rom("raiden_2_seibu_obj-3.u0837", 0x200000, 0x897A0322, 0x400000, RomFlags::GROUP_2_SKIP_2),
    rom("raiden_2_seibu_obj-4.u0836", 0x200000, 0xB676E188, 0x400002, RomFlags::GROUP_2_SKIP_2),
];
static E_6: &[RomEntry] = &[rom("raiden_2_pcm.u1018", 0x40000, 0x8CF0D17E, 0x0, RomFlags::NONE)];
static E_7: &[RomEntry] = &[
    rom("prg0.u0211", 0x80000, 0x09475EC4, 0x0, RomFlags::SKIP_1),
    rom("prg1g.u0212", 0x80000, 0x41001D2E, 0x1, RomFlags::SKIP_1),
];
static E_8: &[RomEntry] = &[
    rom("prg0.u0211", 0x80000, 0x09475EC4, 0x0, RomFlags::SKIP_1),
    rom("prg1.u0212", 0x80000, 0x4B9E3024, 0x1, RomFlags::SKIP_1),
];
static E_9: &[RomEntry] = &[
    rom("prg0.u0211", 0x80000, 0x09475EC4, 0x0, RomFlags::SKIP_1),
    rom("rom2e.u0212", 0x80000, 0x458D619C, 0x1, RomFlags::SKIP_1),
];
static E_10: &[RomEntry] = &[rom("seibu5.u1110", 0x10000, 0x8F130589, 0x0, RomFlags::NONE)];
static E_11: &[RomEntry] = &[
    rom("prg0.u0211", 0x80000, 0x09475EC4, 0x0, RomFlags::SKIP_1),
    rom("rom2j.u0212", 0x80000, 0xE4E4FB4C, 0x1, RomFlags::SKIP_1),
];
static E_12: &[RomEntry] = &[
    rom("seibu_1.u0211", 0x80000, 0x09475EC4, 0x0, RomFlags::SKIP_1),
    rom("seibu_2.u0212", 0x80000, 0x59ABC2EC, 0x1, RomFlags::SKIP_1),
];
static E_13: &[RomEntry] = &[rom("seibu_5.u1110", 0x10000, 0xC2028BA2, 0x0, RomFlags::NONE)];
static E_14: &[RomEntry] = &[rom("seibu_7.u0724", 0x20000, 0xC9EC9469, 0x0, RomFlags::NONE)];
static E_15: &[RomEntry] = &[rom("seibu_6.u1017", 0x40000, 0xFB0FCA23, 0x0, RomFlags::NONE)];
static E_16: &[RomEntry] = &[
    rom("1.u0211", 0x80000, 0xB16DF955, 0x0, RomFlags::SKIP_1),
    rom("2.u0212", 0x80000, 0x2A14B112, 0x1, RomFlags::SKIP_1),
];
static E_17: &[RomEntry] = &[rom("seibu5.u1110", 0x10000, 0x6D362472, 0x0, RomFlags::NONE)];
static E_18: &[RomEntry] = &[rom("seibu7.u0724", 0x20000, 0xC7AA4D00, 0x0, RomFlags::NONE)];
static E_19: &[RomEntry] = &[rom("seibu6.u1017", 0x40000, 0xFAB9F8E4, 0x0, RomFlags::NONE)];
static E_20: &[RomEntry] = &[
    rom("1_u0211.bin", 0x80000, 0x53BE3DD0, 0x0, RomFlags::SKIP_1),
    rom("seibu2_u0212.bin", 0x80000, 0x8DCD8A8D, 0x1, RomFlags::SKIP_1),
];
static E_21: &[RomEntry] = &[rom("seibu5_u1110.bin", 0x10000, 0xF51A28F9, 0x0, RomFlags::NONE)];
static E_22: &[RomEntry] = &[rom("7_u0724.bin", 0x20000, 0xC9EC9469, 0x0, RomFlags::NONE)];
static E_23: &[RomEntry] = &[rom("6_u1017.bin", 0x40000, 0xFB0FCA23, 0x0, RomFlags::NONE)];
static E_24: &[RomEntry] = &[
    rom("1_u0211.bin", 0x80000, 0x53BE3DD0, 0x0, RomFlags::SKIP_1),
    rom("2_u0212.bin", 0x80000, 0x88829C08, 0x1, RomFlags::SKIP_1),
];
static E_25: &[RomEntry] = &[rom("5_u1110.bin", 0x10000, 0x8F130589, 0x0, RomFlags::NONE)];
static E_26: &[RomEntry] = &[
    rom("1_u0211.bin", 0x80000, 0x53BE3DD0, 0x0, RomFlags::SKIP_1),
    rom("2_u0212.rom", 0x80000, 0x9DBEC61C, 0x1, RomFlags::SKIP_1),
];
static E_27: &[RomEntry] = &[
    rom("seibu1.u0211", 0x80000, 0xC1FC70F5, 0x0, RomFlags::SKIP_1),
    rom("seibu2.u0212", 0x80000, 0x28D5365F, 0x1, RomFlags::SKIP_1),
];
static E_28: &[RomEntry] = &[rom("seibu5.c.u1110", 0x10000, 0x5DB9F922, 0x0, RomFlags::NONE)];
static E_29: &[RomEntry] = &[
    rom("1.u0211", 0x80000, 0xC1FC70F5, 0x0, RomFlags::SKIP_1),
    rom("2.u0212", 0x80000, 0x396410F9, 0x1, RomFlags::SKIP_1),
];
static E_30: &[RomEntry] = &[rom("5.u1110", 0x10000, 0xC2028BA2, 0x0, RomFlags::NONE)];
static E_31: &[RomEntry] = &[rom("7.u0724", 0x20000, 0xC9EC9469, 0x0, RomFlags::NONE)];
static E_32: &[RomEntry] = &[rom("6.u1017", 0x40000, 0xFB0FCA23, 0x0, RomFlags::NONE)];
static E_33: &[RomEntry] = &[rom("voice_2.u1018", 0x40000, 0x8CF0D17E, 0x0, RomFlags::NONE)];
static E_34: &[RomEntry] = &[
    rom("r2_prg_0.u0211", 0x80000, 0x2ABC848C, 0x0, RomFlags::SKIP_1),
    rom("r2_prg_1.u0212", 0x80000, 0x509ADE43, 0x1, RomFlags::SKIP_1),
];
static E_35: &[RomEntry] = &[rom("r2_snd.u1110", 0x10000, 0x6BAD0A3E, 0x0, RomFlags::NONE)];
static E_36: &[RomEntry] = &[rom("r2_fx0.u0724", 0x20000, 0xC709BDF6, 0x0, RomFlags::NONE)];
static E_37: &[RomEntry] = &[rom("r2_voi1.u1017", 0x40000, 0x488D050F, 0x0, RomFlags::NONE)];
static E_38: &[RomEntry] = &[
    rom("r2_prg_0.u0211", 0x80000, 0x2ABC848C, 0x0, RomFlags::SKIP_1),
    rom("r2_prg_1.u0212", 0x80000, 0x56511CA8, 0x1, RomFlags::SKIP_1),
];
static E_39: &[RomEntry] = &[rom("r2_snd.u1110", 0x10000, 0x6D362472, 0x0, RomFlags::NONE)];
static E_40: &[RomEntry] = &[rom("r2.7.u0724", 0x20000, 0xC7AA4D00, 0x0, RomFlags::NONE)];
static E_41: &[RomEntry] = &[rom("r2.6.u1017", 0x40000, 0xFAB9F8E4, 0x0, RomFlags::NONE)];
static E_42: &[RomEntry] = &[
    rom("seibu__1.27c020j.u1210", 0x40000, 0xED1514E3, 0x0, RomFlags::SKIP_3),
    rom("seibu__2.27c2001.u1211", 0x40000, 0xBB6ECF2A, 0x1, RomFlags::SKIP_3),
    rom("seibu__3.27c2001.u129", 0x40000, 0x6A01D52C, 0x2, RomFlags::SKIP_3),
    rom("seibu__4.27c2001.u1212", 0x40000, 0xE54BFA37, 0x3, RomFlags::SKIP_3),
];
static E_43: &[RomEntry] =
    &[rom("seibu__5.27c512.u1110", 0x10000, 0x6D362472, 0x0, RomFlags::NONE)];
static E_44: &[RomEntry] =
    &[rom("seibu__7.fx0.27c210.u0724", 0x20000, 0xC7AA4D00, 0x0, RomFlags::NONE)];
static E_45: &[RomEntry] =
    &[rom("seibu__6.voice1.23c020.u1017", 0x40000, 0xFAB9F8E4, 0x0, RomFlags::NONE)];
static E_46: &[RomEntry] = &[
    rom("raiden_2_1.u1210", 0x40000, 0xED1514E3, 0x0, RomFlags::SKIP_3),
    rom("raiden_2_2.u1211", 0x40000, 0xBB6ECF2A, 0x1, RomFlags::SKIP_3),
    rom("raiden_2_3.u129", 0x40000, 0x6A01D52C, 0x2, RomFlags::SKIP_3),
    rom("raiden_2_4.u1212", 0x40000, 0x81273F33, 0x3, RomFlags::SKIP_3),
];
static E_47: &[RomEntry] = &[rom("raiden_2_5.bin", 0x10000, 0x6D362472, 0x0, RomFlags::NONE)];
static E_48: &[RomEntry] = &[rom("raiden_2_7.bin", 0x20000, 0xC7AA4D00, 0x0, RomFlags::NONE)];
static E_49: &[RomEntry] = &[rom("raiden_2_6.bin", 0x40000, 0xFAB9F8E4, 0x0, RomFlags::NONE)];
static E_50: &[RomEntry] = &[
    rom("prg0 11-16.u1210", 0x40000, 0x0A68A400, 0x0, RomFlags::SKIP_3),
    rom("prg1 11-16.u1211", 0x40000, 0x45A01EBE, 0x1, RomFlags::SKIP_3),
    rom("prg2 11-16.u129", 0x40000, 0x9A6E33D7, 0x2, RomFlags::SKIP_3),
    rom("prg3a 11-16.u1212", 0x40000, 0x42CE511B, 0x3, RomFlags::SKIP_3),
];
static E_51: &[RomEntry] = &[rom("sound 11-12.bin", 0x10000, 0x4FAC206C, 0x0, RomFlags::NONE)];
static E_52: &[RomEntry] = &[rom("fix.bin", 0x20000, 0x6A6FA0DE, 0x0, RomFlags::NONE)];
static E_53: &[RomEntry] = &[rom("pcm 11-11.bin", 0x40000, 0xC541C729, 0x0, RomFlags::NONE)];
static E_54: &[RomEntry] = &[
    rom("r2.1.u0211", 0x80000, 0xD7041BE4, 0x0, RomFlags::SKIP_1),
    rom("r2.2.u0212", 0x80000, 0xBF7577EC, 0x1, RomFlags::SKIP_1),
];
static E_55: &[RomEntry] = &[rom("r2.5.u1110", 0x10000, 0xF5F835AF, 0x0, RomFlags::NONE)];
static E_56: &[RomEntry] = &[
    rom("seibu_1.u0211", 0x80000, 0xD7041BE4, 0x0, RomFlags::SKIP_1),
    rom("seibu_2.u0212", 0x80000, 0xBEB71DDB, 0x1, RomFlags::SKIP_1),
];
static E_57: &[RomEntry] = &[
    rom("k1.u0211", 0x80000, 0x1FCC08CF, 0x0, RomFlags::SKIP_1),
    rom("k2.u0212", 0x80000, 0x59A744CA, 0x1, RomFlags::SKIP_1),
];
static E_58: &[RomEntry] = &[
    rom("u1210.bin", 0x80000, 0x413241E0, 0x0, RomFlags::SKIP_3),
    rom("prg1_u1211.bin", 0x80000, 0x93491F56, 0x1, RomFlags::SKIP_3),
    rom("u129.bin", 0x80000, 0xE0932B6C, 0x2, RomFlags::SKIP_3),
    rom("u1212.bin", 0x80000, 0x505423F4, 0x3, RomFlags::SKIP_3),
];
static E_59: &[RomEntry] = &[rom("u1110.bin", 0x10000, 0xB8AD8FE7, 0x0, RomFlags::NONE)];
static E_60: &[RomEntry] = &[rom("dx_6.3b", 0x40000, 0x9A9196DA, 0x0, RomFlags::NONE)];
static E_61: &[RomEntry] = &[
    rom("dx_back1.1s", 0x200000, 0x90970355, 0x0, RomFlags::NONE),
    rom("dx_back2.2s", 0x200000, 0x5799AF3E, 0x200000, RomFlags::NONE),
];
static E_62: &[RomEntry] = &[
    rom("obj1", 0x200000, 0xFF08EF0B, 0x0, RomFlags::GROUP_2_SKIP_2),
    rom("obj2", 0x200000, 0x638EB771, 0x2, RomFlags::GROUP_2_SKIP_2),
    rom("dx_obj3.4k", 0x200000, 0xBA381227, 0x400000, RomFlags::GROUP_2_SKIP_2),
    rom("dx_obj4.6k", 0x200000, 0x65E50D19, 0x400002, RomFlags::GROUP_2_SKIP_2),
];
static E_63: &[RomEntry] = &[rom("dx_pcm.3a", 0x40000, 0x8CF0D17E, 0x0, RomFlags::NONE)];
static E_64: &[RomEntry] = &[
    rom("1d.4n", 0x80000, 0x14D725FC, 0x0, RomFlags::SKIP_3),
    rom("2d.4p", 0x80000, 0x5E7E45CB, 0x1, RomFlags::SKIP_3),
    rom("3d.6n", 0x80000, 0xF0A47E67, 0x2, RomFlags::SKIP_3),
    rom("4d.6p", 0x80000, 0x2A2003E8, 0x3, RomFlags::SKIP_3),
];
static E_65: &[RomEntry] = &[rom("seibu_5.u1110", 0x10000, 0x8C46857A, 0x0, RomFlags::NONE)];
static E_66: &[RomEntry] = &[rom("seibu_7.u0724", 0x20000, 0xC73986D4, 0x0, RomFlags::NONE)];
static E_67: &[RomEntry] = &[rom("seibu_6.u1017", 0x40000, 0x9A9196DA, 0x0, RomFlags::NONE)];
static E_68: &[RomEntry] = &[
    rom("dx_back-1.u075", 0x200000, 0x90970355, 0x0, RomFlags::NONE),
    rom("dx_back-2.u0714", 0x200000, 0x5799AF3E, 0x200000, RomFlags::NONE),
];
static E_69: &[RomEntry] = &[
    rom("raiden_2_obj-1.u0811", 0x200000, 0xFF08EF0B, 0x0, RomFlags::GROUP_2_SKIP_2),
    rom("raiden_2_obj-2.u082", 0x200000, 0x638EB771, 0x2, RomFlags::GROUP_2_SKIP_2),
    rom("dx_obj-3.u0837", 0x200000, 0xBA381227, 0x400000, RomFlags::GROUP_2_SKIP_2),
    rom("dx_obj-4.u0836", 0x200000, 0x65E50D19, 0x400002, RomFlags::GROUP_2_SKIP_2),
];
static E_70: &[RomEntry] = &[
    rom("1d.u1210", 0x80000, 0x14D725FC, 0x0, RomFlags::SKIP_3),
    rom("2d.u1211", 0x80000, 0x5E7E45CB, 0x1, RomFlags::SKIP_3),
    rom("3d.u129", 0x80000, 0xF0A47E67, 0x2, RomFlags::SKIP_3),
    rom("4d.u1212", 0x80000, 0x6BDE6EDC, 0x3, RomFlags::SKIP_3),
];
static E_71: &[RomEntry] = &[
    rom("seibu_1d.u1210", 0x80000, 0x14D725FC, 0x0, RomFlags::SKIP_3),
    rom("seibu_2d.u1211", 0x80000, 0x5E7E45CB, 0x1, RomFlags::SKIP_3),
    rom("seibu_3d.u129", 0x80000, 0xF0A47E67, 0x2, RomFlags::SKIP_3),
    rom("seibu_4d.u1212", 0x80000, 0xE4FA53AC, 0x3, RomFlags::SKIP_3),
];
static E_72: &[RomEntry] = &[
    rom("dx_1h.4n", 0x80000, 0x7624C36B, 0x0, RomFlags::SKIP_3),
    rom("dx_2h.4p", 0x80000, 0x4940FDF3, 0x1, RomFlags::SKIP_3),
    rom("dx_3h.6n", 0x80000, 0x6C495BCF, 0x2, RomFlags::SKIP_3),
    rom("dx_4h.6k", 0x80000, 0x9ED6335F, 0x3, RomFlags::SKIP_3),
];
static E_73: &[RomEntry] = &[
    rom("1d.bin", 0x80000, 0x22B155AE, 0x0, RomFlags::SKIP_3),
    rom("2d.bin", 0x80000, 0x2BE98CA8, 0x1, RomFlags::SKIP_3),
    rom("3d.bin", 0x80000, 0xB4785576, 0x2, RomFlags::SKIP_3),
    rom("4d.bin", 0x80000, 0x5A77F7B4, 0x3, RomFlags::SKIP_3),
];
static E_74: &[RomEntry] = &[
    rom("rdxj_1.bin", 0x80000, 0xB5B32885, 0x0, RomFlags::SKIP_3),
    rom("rdxj_2.bin", 0x80000, 0x7EFD581D, 0x1, RomFlags::SKIP_3),
    rom("rdxj_3.bin", 0x80000, 0x55EC0E1D, 0x2, RomFlags::SKIP_3),
    rom("rdxj_4.bin", 0x80000, 0xF8FB31B4, 0x3, RomFlags::SKIP_3),
];
static E_75: &[RomEntry] = &[
    rom("1a.u1210", 0x80000, 0x53E63194, 0x0, RomFlags::SKIP_3),
    rom("2a.u1211", 0x80000, 0xEC8D1647, 0x1, RomFlags::SKIP_3),
    rom("3a.u129", 0x80000, 0x7DBFD73D, 0x2, RomFlags::SKIP_3),
    rom("4a.u1212", 0x80000, 0xCB41A459, 0x3, RomFlags::SKIP_3),
];
static E_76: &[RomEntry] = &[
    rom("u1210_4n.bin", 0x80000, 0xC589019A, 0x0, RomFlags::SKIP_3),
    rom("u1211_4p.bin", 0x80000, 0xB2222254, 0x1, RomFlags::SKIP_3),
    rom("u129_6n.bin", 0x80000, 0x60F04634, 0x2, RomFlags::SKIP_3),
    rom("u1212_6p.bin", 0x80000, 0x21EC37CC, 0x3, RomFlags::SKIP_3),
];
static E_77: &[RomEntry] = &[
    rom("rdxj_1.u1211", 0x80000, 0x5AF382E1, 0x0, RomFlags::SKIP_3),
    rom("rdxj_2.u0212", 0x80000, 0x899966FC, 0x1, RomFlags::SKIP_3),
    rom("rdxj_3.u129", 0x80000, 0xE7F08013, 0x2, RomFlags::SKIP_3),
    rom("rdxj_4.u1212", 0x80000, 0x78037E1F, 0x3, RomFlags::SKIP_3),
];
static E_78: &[RomEntry] = &[rom("rdxj_7.u0724", 0x20000, 0xEC31FA10, 0x0, RomFlags::NONE)];
static E_79: &[RomEntry] = &[
    rom("1.bin", 0x80000, 0x247E21C7, 0x0, RomFlags::SKIP_3),
    rom("2.bin", 0x80000, 0xF2E9855A, 0x1, RomFlags::SKIP_3),
    rom("3.bin", 0x80000, 0xFBAB727F, 0x2, RomFlags::SKIP_3),
    rom("4.bin", 0x80000, 0xA08D5838, 0x3, RomFlags::SKIP_3),
];
static E_80: &[RomEntry] = &[
    rom("rdxc_1.u1210", 0x80000, 0x2154C6AE, 0x0, RomFlags::SKIP_3),
    rom("rdxc_2.u1211", 0x80000, 0x73BB74B7, 0x1, RomFlags::SKIP_3),
    rom("rdxc_3.u129", 0x80000, 0x50F0A6AA, 0x2, RomFlags::SKIP_3),
    rom("rdxc_4.u1212", 0x80000, 0x00071E70, 0x3, RomFlags::SKIP_3),
];
static E_81: &[RomEntry] = &[
    rom("seibu__1.u024.5k", 0x40000, 0x25AA5BA4, 0x0, RomFlags::SKIP_3),
    rom("seibu__3.u023.6k", 0x40000, 0xEC79A12B, 0x2, RomFlags::SKIP_3),
    rom("seibu__2.u025.6l", 0x40000, 0x54F3D359, 0x1, RomFlags::SKIP_3),
    rom("seibu__4.u026.5l", 0x40000, 0xA017B8D0, 0x3, RomFlags::SKIP_3),
];
static E_82: &[RomEntry] = &[rom("seibu__5.u1110.5b", 0x10000, 0x7EC1FBC3, 0x0, RomFlags::NONE)];
static E_83: &[RomEntry] = &[
    rom("seibu__7.u072.5s", 0x10000, 0x9F6AA0F0, 0x0, RomFlags::SKIP_1),
    rom("seibu__8.u077.5r", 0x10000, 0x68F7DDDC, 0x1, RomFlags::SKIP_1),
];
static E_84: &[RomEntry] = &[
    rom("musha_back-1.u075.4s", 0x100000, 0x8B7F9219, 0x0, RomFlags::NONE),
    rom("musha_back-2.u0714.2s", 0x80000, 0xCE61C952, 0x100000, RomFlags::NONE),
];
static E_85: &[RomEntry] = &[
    rom("musha_obj-1.u0811.6f", 0x200000, 0x45BE8029, 0x0, RomFlags::GROUP_2_SKIP_2),
    rom("musha_obj-2.u082.5f", 0x200000, 0xCB61C19D, 0x2, RomFlags::GROUP_2_SKIP_2),
];
static E_86: &[RomEntry] = &[rom("seibu__6.u105.4a", 0x40000, 0x48BE32B1, 0x0, RomFlags::NONE)];
static E_87: &[RomEntry] = &[
    rom("1.u024.5k", 0x40000, 0xBD7B3F3A, 0x0, RomFlags::SKIP_3),
    rom("3.u023.6k", 0x40000, 0x19E02822, 0x2, RomFlags::SKIP_3),
    rom("2.u025.6l", 0x40000, 0x0580B7E8, 0x1, RomFlags::SKIP_3),
    rom("4.u026.5l", 0x40000, 0xCC666385, 0x3, RomFlags::SKIP_3),
];
static E_88: &[RomEntry] = &[rom("5.a.u1110.5b", 0x10000, 0xEFC484CA, 0x0, RomFlags::NONE)];
static E_89: &[RomEntry] = &[
    rom("7.a.u072.5s", 0x10000, 0xEB10467F, 0x0, RomFlags::SKIP_1),
    rom("8.a.u077.5r", 0x10000, 0xA0B2A09A, 0x1, RomFlags::SKIP_1),
];
static E_90: &[RomEntry] = &[rom("6.u105.4a", 0x40000, 0x48BE32B1, 0x0, RomFlags::NONE)];
static E_91: &[RomEntry] = &[
    rom("1b.u024.5k", 0x40000, 0x157743D0, 0x0, RomFlags::SKIP_3),
    rom("3b.u023.6k", 0x40000, 0xFEA7E4E8, 0x2, RomFlags::SKIP_3),
    rom("2b.u025.6l", 0x40000, 0x21D68F62, 0x1, RomFlags::SKIP_3),
    rom("4b.u026.5l", 0x40000, 0xCE8FE6C2, 0x3, RomFlags::SKIP_3),
];
static E_92: &[RomEntry] = &[rom("5.u1110.5b", 0x10000, 0x7EC1FBC3, 0x0, RomFlags::NONE)];
static E_93: &[RomEntry] = &[
    rom("7.u072.5s", 0x10000, 0x9F6AA0F0, 0x0, RomFlags::SKIP_1),
    rom("8.u077.5r", 0x10000, 0x68F7DDDC, 0x1, RomFlags::SKIP_1),
];
static E_94: &[RomEntry] = &[
    rom("b1.u024.5k", 0x40000, 0x528DE3B9, 0x0, RomFlags::SKIP_3),
    rom("b3.u023.6k", 0x40000, 0x3688739A, 0x2, RomFlags::SKIP_3),
    rom("b2.u025.6l", 0x40000, 0x5176015E, 0x1, RomFlags::SKIP_3),
    rom("b4.u026.5l", 0x40000, 0xC79925CB, 0x3, RomFlags::SKIP_3),
];
static E_95: &[RomEntry] = &[rom("5.c.u1110.5b", 0x10000, 0xEFC484CA, 0x0, RomFlags::NONE)];
static E_96: &[RomEntry] = &[
    rom("b7.u072.5s", 0x10000, 0x30EC0241, 0x0, RomFlags::SKIP_1),
    rom("b8.u077.5r", 0x10000, 0xE18B3A75, 0x1, RomFlags::SKIP_1),
];
static E_97: &[RomEntry] = &[rom("6.c.u105.4a", 0x40000, 0xB4A6E899, 0x0, RomFlags::NONE)];
static E_98: &[RomEntry] = &[
    rom("1.d.u024.5k", 0x40000, 0x6CC279BE, 0x0, RomFlags::SKIP_3),
    rom("3.d.u023.6k", 0x40000, 0x0212400D, 0x2, RomFlags::SKIP_3),
    rom("4.d.u025.6l", 0x40000, 0x08813EBB, 0x1, RomFlags::SKIP_3),
    rom("2.d.u026.5l", 0x40000, 0x9236129D, 0x3, RomFlags::SKIP_3),
];
static E_99: &[RomEntry] = &[rom("512kb.u1110.5b", 0x10000, 0xEFC484CA, 0x0, RomFlags::NONE)];
static E_100: &[RomEntry] = &[
    rom("512kb.u072.5s", 0x10000, 0x30EC0241, 0x0, RomFlags::SKIP_1),
    rom("512kb.u077.5r", 0x10000, 0xE18B3A75, 0x1, RomFlags::SKIP_1),
];
static E_101: &[RomEntry] = &[rom("8.u105.4a", 0x40000, 0xB4A6E899, 0x0, RomFlags::NONE)];
static E_102: &[RomEntry] = &[
    rom("seibu_1_u024.5k", 0x40000, 0x76E69AF5, 0x0, RomFlags::SKIP_3),
    rom("seibu_3_u023.6k", 0x40000, 0x4A904880, 0x2, RomFlags::SKIP_3),
    rom("seibu_2_u025.6l", 0x40000, 0xB97AB448, 0x1, RomFlags::SKIP_3),
    rom("seibu_4_u026.5l", 0x40000, 0x1D43B9C1, 0x3, RomFlags::SKIP_3),
];
static E_103: &[RomEntry] = &[rom("seibu_5_u1110.5b", 0x10000, 0xEFC484CA, 0x0, RomFlags::NONE)];
static E_104: &[RomEntry] = &[
    rom("seibu_7_u072.5s", 0x10000, 0xEB10467F, 0x0, RomFlags::SKIP_1),
    rom("seibu_8_u077.5r", 0x10000, 0xA0B2A09A, 0x1, RomFlags::SKIP_1),
];
static E_105: &[RomEntry] = &[rom("seibu_6_u105.4a", 0x40000, 0x48BE32B1, 0x0, RomFlags::NONE)];
static E_106: &[RomEntry] = &[
    rom("1_sel.bin", 0x40000, 0xD99D6273, 0x0, RomFlags::SKIP_3),
    rom("3_sel.bin", 0x40000, 0x0A9FE0B1, 0x2, RomFlags::SKIP_3),
    rom("2_sel.bin", 0x40000, 0x4E114E74, 0x1, RomFlags::SKIP_3),
    rom("4_sel.bin", 0x40000, 0x0DF8BA94, 0x3, RomFlags::SKIP_3),
];
static E_107: &[RomEntry] = &[rom("5_sel.bin", 0x10000, 0xED91046C, 0x0, RomFlags::NONE)];
static E_108: &[RomEntry] = &[
    rom("zteam1.u24", 0x40000, 0xC531E009, 0x0, RomFlags::SKIP_3),
    rom("zteam3.u23", 0x40000, 0x1F988808, 0x2, RomFlags::SKIP_3),
    rom("zteam2.u25", 0x40000, 0xB7234B93, 0x1, RomFlags::SKIP_3),
    rom("zteam4.u26", 0x40000, 0xC2D26708, 0x3, RomFlags::SKIP_3),
];
static E_109: &[RomEntry] = &[rom("5.5c", 0x10000, 0x7EC1FBC3, 0x0, RomFlags::NONE)];
static E_110: &[RomEntry] = &[
    rom("1.u024", 0x40000, 0x185437F9, 0x0, RomFlags::SKIP_3),
    rom("2.u025", 0x40000, 0xA2B052DF, 0x1, RomFlags::SKIP_3),
    rom("3.u023", 0x40000, 0x293FD6C1, 0x2, RomFlags::SKIP_3),
    rom("4.u026", 0x40000, 0x5ADF20BF, 0x3, RomFlags::SKIP_3),
];
static E_111: &[RomEntry] = &[rom("8.u1110", 0x20000, 0x2DC2F81A, 0x0, RomFlags::NONE)];
static E_112: &[RomEntry] = &[
    rom("6.u072.5s", 0x10000, 0xA788402D, 0x0, RomFlags::SKIP_1),
    rom("5.u077.5r", 0x10000, 0x478DECED, 0x1, RomFlags::SKIP_1),
];
static E_113: &[RomEntry] = &[
    rom("bg-1.u075", 0x100000, 0xAC087560, 0x0, RomFlags::NONE),
    rom("7.u0714", 0x80000, 0x296105DC, 0x100000, RomFlags::NONE),
];
static E_114: &[RomEntry] = &[
    rom("obj-1.u0811", 0x200000, 0x6AE993EB, 0x0, RomFlags::GROUP_2_SKIP_2),
    rom("obj-2.u082", 0x200000, 0x26C806EE, 0x2, RomFlags::GROUP_2_SKIP_2),
];
static E_115: &[RomEntry] = &[rom("9.u105.4a", 0x40000, 0xA7A0C5F9, 0x0, RomFlags::NONE)];

static REG_RAIDEN2: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E_0 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0xFF, entries: E_1 },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: E_2 },
    RomRegionDesc { name: "oki1", total_size: 0x100000, fill_byte: 0x00, entries: E_3 },
    RomRegionDesc { name: "tiles", total_size: 0x400000, fill_byte: 0x00, entries: E_4 },
    RomRegionDesc { name: "sprites", total_size: 0x800000, fill_byte: 0x00, entries: E_5 },
    RomRegionDesc { name: "oki2", total_size: 0x100000, fill_byte: 0x00, entries: E_6 },
];
static REG_RAIDEN2G: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E_7 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0xFF, entries: E_1 },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: E_2 },
    RomRegionDesc { name: "oki1", total_size: 0x100000, fill_byte: 0x00, entries: E_3 },
    RomRegionDesc { name: "tiles", total_size: 0x400000, fill_byte: 0x00, entries: E_4 },
    RomRegionDesc { name: "sprites", total_size: 0x800000, fill_byte: 0x00, entries: E_5 },
    RomRegionDesc { name: "oki2", total_size: 0x100000, fill_byte: 0x00, entries: E_6 },
];
static REG_RAIDEN2GB: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E_8 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0xFF, entries: E_1 },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: E_2 },
    RomRegionDesc { name: "oki1", total_size: 0x100000, fill_byte: 0x00, entries: E_3 },
    RomRegionDesc { name: "tiles", total_size: 0x400000, fill_byte: 0x00, entries: E_4 },
    RomRegionDesc { name: "sprites", total_size: 0x800000, fill_byte: 0x00, entries: E_5 },
    RomRegionDesc { name: "oki2", total_size: 0x100000, fill_byte: 0x00, entries: E_6 },
];
static REG_RAIDEN2HK: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E_9 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0xFF, entries: E_10 },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: E_2 },
    RomRegionDesc { name: "oki1", total_size: 0x100000, fill_byte: 0x00, entries: E_3 },
    RomRegionDesc { name: "tiles", total_size: 0x400000, fill_byte: 0x00, entries: E_4 },
    RomRegionDesc { name: "sprites", total_size: 0x800000, fill_byte: 0x00, entries: E_5 },
    RomRegionDesc { name: "oki2", total_size: 0x100000, fill_byte: 0x00, entries: E_6 },
];
static REG_RAIDEN2J: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E_11 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0xFF, entries: E_10 },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: E_2 },
    RomRegionDesc { name: "oki1", total_size: 0x100000, fill_byte: 0x00, entries: E_3 },
    RomRegionDesc { name: "tiles", total_size: 0x400000, fill_byte: 0x00, entries: E_4 },
    RomRegionDesc { name: "sprites", total_size: 0x800000, fill_byte: 0x00, entries: E_5 },
    RomRegionDesc { name: "oki2", total_size: 0x100000, fill_byte: 0x00, entries: E_6 },
];
static REG_RAIDEN2SW: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E_12 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0xFF, entries: E_13 },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: E_14 },
    RomRegionDesc { name: "oki1", total_size: 0x100000, fill_byte: 0x00, entries: E_15 },
    RomRegionDesc { name: "tiles", total_size: 0x400000, fill_byte: 0x00, entries: E_4 },
    RomRegionDesc { name: "sprites", total_size: 0x800000, fill_byte: 0x00, entries: E_5 },
    RomRegionDesc { name: "oki2", total_size: 0x100000, fill_byte: 0x00, entries: E_6 },
];
static REG_RAIDEN2U: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E_16 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0x00, entries: E_17 },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: E_18 },
    RomRegionDesc { name: "oki1", total_size: 0x100000, fill_byte: 0x00, entries: E_19 },
    RomRegionDesc { name: "tiles", total_size: 0x400000, fill_byte: 0x00, entries: E_4 },
    RomRegionDesc { name: "sprites", total_size: 0x800000, fill_byte: 0x00, entries: E_5 },
    RomRegionDesc { name: "oki2", total_size: 0x100000, fill_byte: 0x00, entries: E_6 },
];
static REG_RAIDEN2F: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E_20 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0xFF, entries: E_21 },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: E_22 },
    RomRegionDesc { name: "oki1", total_size: 0x100000, fill_byte: 0x00, entries: E_23 },
    RomRegionDesc { name: "tiles", total_size: 0x400000, fill_byte: 0x00, entries: E_4 },
    RomRegionDesc { name: "sprites", total_size: 0x800000, fill_byte: 0x00, entries: E_5 },
    RomRegionDesc { name: "oki2", total_size: 0x100000, fill_byte: 0x00, entries: E_6 },
];
static REG_RAIDEN2NL: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E_24 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0xFF, entries: E_25 },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: E_22 },
    RomRegionDesc { name: "oki1", total_size: 0x100000, fill_byte: 0x00, entries: E_23 },
    RomRegionDesc { name: "tiles", total_size: 0x400000, fill_byte: 0x00, entries: E_4 },
    RomRegionDesc { name: "sprites", total_size: 0x800000, fill_byte: 0x00, entries: E_5 },
    RomRegionDesc { name: "oki2", total_size: 0x100000, fill_byte: 0x00, entries: E_6 },
];
static REG_RAIDEN2ES: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E_26 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0xFF, entries: E_25 },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: E_22 },
    RomRegionDesc { name: "oki1", total_size: 0x100000, fill_byte: 0x00, entries: E_23 },
    RomRegionDesc { name: "tiles", total_size: 0x400000, fill_byte: 0x00, entries: E_4 },
    RomRegionDesc { name: "sprites", total_size: 0x800000, fill_byte: 0x00, entries: E_5 },
    RomRegionDesc { name: "oki2", total_size: 0x100000, fill_byte: 0x00, entries: E_6 },
];
static REG_RAIDEN2I: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E_27 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0xFF, entries: E_28 },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: E_2 },
    RomRegionDesc { name: "oki1", total_size: 0x100000, fill_byte: 0x00, entries: E_3 },
    RomRegionDesc { name: "tiles", total_size: 0x400000, fill_byte: 0x00, entries: E_4 },
    RomRegionDesc { name: "sprites", total_size: 0x800000, fill_byte: 0x00, entries: E_5 },
    RomRegionDesc { name: "oki2", total_size: 0x100000, fill_byte: 0x00, entries: E_6 },
];
static REG_RAIDEN2AU: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E_29 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0xFF, entries: E_30 },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: E_31 },
    RomRegionDesc { name: "oki1", total_size: 0x100000, fill_byte: 0x00, entries: E_32 },
    RomRegionDesc { name: "tiles", total_size: 0x400000, fill_byte: 0x00, entries: E_4 },
    RomRegionDesc { name: "sprites", total_size: 0x800000, fill_byte: 0x00, entries: E_5 },
    RomRegionDesc { name: "oki2", total_size: 0x100000, fill_byte: 0x00, entries: E_33 },
];
static REG_RAIDEN2E: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E_34 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0xFF, entries: E_35 },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: E_36 },
    RomRegionDesc { name: "oki1", total_size: 0x100000, fill_byte: 0x00, entries: E_37 },
    RomRegionDesc { name: "tiles", total_size: 0x400000, fill_byte: 0x00, entries: E_4 },
    RomRegionDesc { name: "sprites", total_size: 0x800000, fill_byte: 0x00, entries: E_5 },
    RomRegionDesc { name: "oki2", total_size: 0x100000, fill_byte: 0x00, entries: E_6 },
];
static REG_RAIDEN2EUB: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E_38 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0xFF, entries: E_39 },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: E_40 },
    RomRegionDesc { name: "oki1", total_size: 0x100000, fill_byte: 0x00, entries: E_41 },
    RomRegionDesc { name: "tiles", total_size: 0x400000, fill_byte: 0x00, entries: E_4 },
    RomRegionDesc { name: "sprites", total_size: 0x800000, fill_byte: 0x00, entries: E_5 },
    RomRegionDesc { name: "oki2", total_size: 0x100000, fill_byte: 0x00, entries: E_6 },
];
static REG_RAIDEN2EUA: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E_42 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0x00, entries: E_43 },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: E_44 },
    RomRegionDesc { name: "oki1", total_size: 0x100000, fill_byte: 0x00, entries: E_45 },
    RomRegionDesc { name: "tiles", total_size: 0x400000, fill_byte: 0x00, entries: E_4 },
    RomRegionDesc { name: "sprites", total_size: 0x800000, fill_byte: 0x00, entries: E_5 },
    RomRegionDesc { name: "oki2", total_size: 0x100000, fill_byte: 0x00, entries: E_6 },
];
static REG_RAIDEN2EG: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E_46 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0x00, entries: E_47 },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: E_48 },
    RomRegionDesc { name: "oki1", total_size: 0x100000, fill_byte: 0x00, entries: E_49 },
    RomRegionDesc { name: "tiles", total_size: 0x400000, fill_byte: 0x00, entries: E_4 },
    RomRegionDesc { name: "sprites", total_size: 0x800000, fill_byte: 0x00, entries: E_5 },
    RomRegionDesc { name: "oki2", total_size: 0x100000, fill_byte: 0x00, entries: E_6 },
];
static REG_RAIDEN2EUP: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E_50 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0x00, entries: E_51 },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: E_52 },
    RomRegionDesc { name: "oki1", total_size: 0x100000, fill_byte: 0x00, entries: E_53 },
    RomRegionDesc { name: "tiles", total_size: 0x400000, fill_byte: 0x00, entries: E_4 },
    RomRegionDesc { name: "sprites", total_size: 0x800000, fill_byte: 0x00, entries: E_5 },
    RomRegionDesc { name: "oki2", total_size: 0x100000, fill_byte: 0x00, entries: E_6 },
];
static REG_RAIDEN2EA: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E_54 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0x00, entries: E_55 },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: E_40 },
    RomRegionDesc { name: "oki1", total_size: 0x100000, fill_byte: 0x00, entries: E_41 },
    RomRegionDesc { name: "tiles", total_size: 0x400000, fill_byte: 0x00, entries: E_4 },
    RomRegionDesc { name: "sprites", total_size: 0x800000, fill_byte: 0x00, entries: E_5 },
    RomRegionDesc { name: "oki2", total_size: 0x100000, fill_byte: 0x00, entries: E_6 },
];
static REG_RAIDEN2EU: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E_56 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0x00, entries: E_55 },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: E_40 },
    RomRegionDesc { name: "oki1", total_size: 0x100000, fill_byte: 0x00, entries: E_41 },
    RomRegionDesc { name: "tiles", total_size: 0x400000, fill_byte: 0x00, entries: E_4 },
    RomRegionDesc { name: "sprites", total_size: 0x800000, fill_byte: 0x00, entries: E_5 },
    RomRegionDesc { name: "oki2", total_size: 0x100000, fill_byte: 0x00, entries: E_6 },
];
static REG_RAIDEN2K: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E_57 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0xFF, entries: E_1 },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: E_2 },
    RomRegionDesc { name: "oki1", total_size: 0x100000, fill_byte: 0x00, entries: E_3 },
    RomRegionDesc { name: "tiles", total_size: 0x400000, fill_byte: 0x00, entries: E_4 },
    RomRegionDesc { name: "sprites", total_size: 0x800000, fill_byte: 0x00, entries: E_5 },
    RomRegionDesc { name: "oki2", total_size: 0x100000, fill_byte: 0x00, entries: E_6 },
];
static REG_RAIDEN2DX: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x200000, fill_byte: 0x00, entries: E_58 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0xFF, entries: E_59 },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: E_22 },
    RomRegionDesc { name: "oki1", total_size: 0x100000, fill_byte: 0x00, entries: E_60 },
    RomRegionDesc { name: "tiles", total_size: 0x400000, fill_byte: 0x00, entries: E_61 },
    RomRegionDesc { name: "sprites", total_size: 0x800000, fill_byte: 0x00, entries: E_62 },
    RomRegionDesc { name: "oki2", total_size: 0x100000, fill_byte: 0x00, entries: E_63 },
];
static REG_RAIDENDX: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x200000, fill_byte: 0x00, entries: E_64 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0xFF, entries: E_65 },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: E_66 },
    RomRegionDesc { name: "oki1", total_size: 0x100000, fill_byte: 0x00, entries: E_67 },
    RomRegionDesc { name: "tiles", total_size: 0x400000, fill_byte: 0x00, entries: E_68 },
    RomRegionDesc { name: "sprites", total_size: 0x800000, fill_byte: 0x00, entries: E_69 },
    RomRegionDesc { name: "oki2", total_size: 0x100000, fill_byte: 0x00, entries: E_6 },
];
static REG_RAIDENDXG: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x200000, fill_byte: 0x00, entries: E_70 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0xFF, entries: E_65 },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: E_66 },
    RomRegionDesc { name: "oki1", total_size: 0x100000, fill_byte: 0x00, entries: E_67 },
    RomRegionDesc { name: "tiles", total_size: 0x400000, fill_byte: 0x00, entries: E_68 },
    RomRegionDesc { name: "sprites", total_size: 0x800000, fill_byte: 0x00, entries: E_69 },
    RomRegionDesc { name: "oki2", total_size: 0x100000, fill_byte: 0x00, entries: E_6 },
];
static REG_RAIDENDXPT: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x200000, fill_byte: 0x00, entries: E_71 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0xFF, entries: E_65 },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: E_66 },
    RomRegionDesc { name: "oki1", total_size: 0x100000, fill_byte: 0x00, entries: E_67 },
    RomRegionDesc { name: "tiles", total_size: 0x400000, fill_byte: 0x00, entries: E_68 },
    RomRegionDesc { name: "sprites", total_size: 0x800000, fill_byte: 0x00, entries: E_69 },
    RomRegionDesc { name: "oki2", total_size: 0x100000, fill_byte: 0x00, entries: E_6 },
];
static REG_RAIDENDXA1: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x200000, fill_byte: 0x00, entries: E_72 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0xFF, entries: E_65 },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: E_66 },
    RomRegionDesc { name: "oki1", total_size: 0x100000, fill_byte: 0x00, entries: E_67 },
    RomRegionDesc { name: "tiles", total_size: 0x400000, fill_byte: 0x00, entries: E_68 },
    RomRegionDesc { name: "sprites", total_size: 0x800000, fill_byte: 0x00, entries: E_69 },
    RomRegionDesc { name: "oki2", total_size: 0x100000, fill_byte: 0x00, entries: E_6 },
];
static REG_RAIDENDXA2: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x200000, fill_byte: 0x00, entries: E_73 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0xFF, entries: E_65 },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: E_66 },
    RomRegionDesc { name: "oki1", total_size: 0x100000, fill_byte: 0x00, entries: E_67 },
    RomRegionDesc { name: "tiles", total_size: 0x400000, fill_byte: 0x00, entries: E_68 },
    RomRegionDesc { name: "sprites", total_size: 0x800000, fill_byte: 0x00, entries: E_69 },
    RomRegionDesc { name: "oki2", total_size: 0x100000, fill_byte: 0x00, entries: E_6 },
];
static REG_RAIDENDXK: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x200000, fill_byte: 0x00, entries: E_74 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0xFF, entries: E_65 },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: E_66 },
    RomRegionDesc { name: "oki1", total_size: 0x100000, fill_byte: 0x00, entries: E_67 },
    RomRegionDesc { name: "tiles", total_size: 0x400000, fill_byte: 0x00, entries: E_68 },
    RomRegionDesc { name: "sprites", total_size: 0x800000, fill_byte: 0x00, entries: E_69 },
    RomRegionDesc { name: "oki2", total_size: 0x100000, fill_byte: 0x00, entries: E_6 },
];
static REG_RAIDENDXU: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x200000, fill_byte: 0x00, entries: E_75 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0xFF, entries: E_65 },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: E_66 },
    RomRegionDesc { name: "oki1", total_size: 0x100000, fill_byte: 0x00, entries: E_67 },
    RomRegionDesc { name: "tiles", total_size: 0x400000, fill_byte: 0x00, entries: E_68 },
    RomRegionDesc { name: "sprites", total_size: 0x800000, fill_byte: 0x00, entries: E_69 },
    RomRegionDesc { name: "oki2", total_size: 0x100000, fill_byte: 0x00, entries: E_6 },
];
static REG_RAIDENDXNL: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x200000, fill_byte: 0x00, entries: E_76 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0xFF, entries: E_65 },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: E_66 },
    RomRegionDesc { name: "oki1", total_size: 0x100000, fill_byte: 0x00, entries: E_67 },
    RomRegionDesc { name: "tiles", total_size: 0x400000, fill_byte: 0x00, entries: E_68 },
    RomRegionDesc { name: "sprites", total_size: 0x800000, fill_byte: 0x00, entries: E_69 },
    RomRegionDesc { name: "oki2", total_size: 0x100000, fill_byte: 0x00, entries: E_6 },
];
static REG_RAIDENDXJ: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x200000, fill_byte: 0x00, entries: E_77 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0xFF, entries: E_65 },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: E_78 },
    RomRegionDesc { name: "oki1", total_size: 0x100000, fill_byte: 0x00, entries: E_67 },
    RomRegionDesc { name: "tiles", total_size: 0x400000, fill_byte: 0x00, entries: E_68 },
    RomRegionDesc { name: "sprites", total_size: 0x800000, fill_byte: 0x00, entries: E_69 },
    RomRegionDesc { name: "oki2", total_size: 0x100000, fill_byte: 0x00, entries: E_6 },
];
static REG_RAIDENDXJA: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x200000, fill_byte: 0x00, entries: E_79 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0xFF, entries: E_65 },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: E_78 },
    RomRegionDesc { name: "oki1", total_size: 0x100000, fill_byte: 0x00, entries: E_67 },
    RomRegionDesc { name: "tiles", total_size: 0x400000, fill_byte: 0x00, entries: E_68 },
    RomRegionDesc { name: "sprites", total_size: 0x800000, fill_byte: 0x00, entries: E_69 },
    RomRegionDesc { name: "oki2", total_size: 0x100000, fill_byte: 0x00, entries: E_6 },
];
static REG_RAIDENDXCH: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x200000, fill_byte: 0x00, entries: E_80 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0xFF, entries: E_65 },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: E_66 },
    RomRegionDesc { name: "oki1", total_size: 0x100000, fill_byte: 0x00, entries: E_67 },
    RomRegionDesc { name: "tiles", total_size: 0x400000, fill_byte: 0x00, entries: E_68 },
    RomRegionDesc { name: "sprites", total_size: 0x800000, fill_byte: 0x00, entries: E_69 },
    RomRegionDesc { name: "oki2", total_size: 0x100000, fill_byte: 0x00, entries: E_6 },
];
static REG_ZEROTEAM: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E_81 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0xFF, entries: E_82 },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: E_83 },
    RomRegionDesc { name: "tiles", total_size: 0x400000, fill_byte: 0x00, entries: E_84 },
    RomRegionDesc { name: "sprites", total_size: 0x800000, fill_byte: 0xFF, entries: E_85 },
    RomRegionDesc { name: "oki", total_size: 0x100000, fill_byte: 0x00, entries: E_86 },
];
static REG_ZEROTEAMA: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E_87 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0xFF, entries: E_88 },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: E_89 },
    RomRegionDesc { name: "tiles", total_size: 0x400000, fill_byte: 0x00, entries: E_84 },
    RomRegionDesc { name: "sprites", total_size: 0x800000, fill_byte: 0xFF, entries: E_85 },
    RomRegionDesc { name: "oki", total_size: 0x100000, fill_byte: 0x00, entries: E_90 },
];
static REG_ZEROTEAMB: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E_91 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0xFF, entries: E_92 },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: E_93 },
    RomRegionDesc { name: "tiles", total_size: 0x400000, fill_byte: 0x00, entries: E_84 },
    RomRegionDesc { name: "sprites", total_size: 0x800000, fill_byte: 0xFF, entries: E_85 },
    RomRegionDesc { name: "oki", total_size: 0x100000, fill_byte: 0x00, entries: E_90 },
];
static REG_ZEROTEAMC: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E_94 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0xFF, entries: E_95 },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: E_96 },
    RomRegionDesc { name: "tiles", total_size: 0x400000, fill_byte: 0x00, entries: E_84 },
    RomRegionDesc { name: "sprites", total_size: 0x800000, fill_byte: 0xFF, entries: E_85 },
    RomRegionDesc { name: "oki", total_size: 0x100000, fill_byte: 0x00, entries: E_97 },
];
static REG_ZEROTEAMD: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E_98 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0xFF, entries: E_99 },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: E_100 },
    RomRegionDesc { name: "tiles", total_size: 0x400000, fill_byte: 0x00, entries: E_84 },
    RomRegionDesc { name: "sprites", total_size: 0x800000, fill_byte: 0xFF, entries: E_85 },
    RomRegionDesc { name: "oki", total_size: 0x100000, fill_byte: 0x00, entries: E_101 },
];
static REG_ZEROTEAME: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E_102 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0xFF, entries: E_103 },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: E_104 },
    RomRegionDesc { name: "tiles", total_size: 0x400000, fill_byte: 0x00, entries: E_84 },
    RomRegionDesc { name: "sprites", total_size: 0x800000, fill_byte: 0xFF, entries: E_85 },
    RomRegionDesc { name: "oki", total_size: 0x100000, fill_byte: 0x00, entries: E_105 },
];
static REG_ZEROTEAMS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E_106 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0xFF, entries: E_107 },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: E_93 },
    RomRegionDesc { name: "tiles", total_size: 0x400000, fill_byte: 0x00, entries: E_84 },
    RomRegionDesc { name: "sprites", total_size: 0x800000, fill_byte: 0xFF, entries: E_85 },
    RomRegionDesc { name: "oki", total_size: 0x100000, fill_byte: 0x00, entries: E_90 },
];
static REG_ZEROTEAMSR: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E_108 },
    RomRegionDesc { name: "audiocpu", total_size: 0x20000, fill_byte: 0xFF, entries: E_109 },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: E_93 },
    RomRegionDesc { name: "tiles", total_size: 0x400000, fill_byte: 0x00, entries: E_84 },
    RomRegionDesc { name: "sprites", total_size: 0x800000, fill_byte: 0xFF, entries: E_85 },
    RomRegionDesc { name: "oki", total_size: 0x100000, fill_byte: 0x00, entries: E_90 },
];
static REG_XSEDAE: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x100000, fill_byte: 0x00, entries: E_110 },
    RomRegionDesc { name: "audiocpu", total_size: 0x30000, fill_byte: 0xFF, entries: E_111 },
    RomRegionDesc { name: "chars", total_size: 0x20000, fill_byte: 0x00, entries: E_112 },
    RomRegionDesc { name: "tiles", total_size: 0x400000, fill_byte: 0x00, entries: E_113 },
    RomRegionDesc { name: "sprites", total_size: 0x800000, fill_byte: 0xFF, entries: E_114 },
    RomRegionDesc { name: "oki", total_size: 0x100000, fill_byte: 0x00, entries: E_115 },
];

/// All `raiden2` ROM set descriptors (41 sets).
pub static ROM_SETS: &[RomSetDesc] = &[
    RomSetDesc {
        shortname: "raiden2",
        parent: None,
        bios: None,
        description: "Raiden II (US, set 1)",
        year: "1993",
        manufacturer: "Seibu Kaihatsu (Fabtek license)",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 240,
            refresh_hz: 55.47,
            orientation: Orientation::Rotate270,
        },
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_RAIDEN2,
    },
    RomSetDesc {
        shortname: "raiden2g",
        parent: Some("raiden2"),
        bios: None,
        description: "Raiden II (Germany)",
        year: "1993",
        manufacturer: "Seibu Kaihatsu (Tuning license)",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 240,
            refresh_hz: 55.47,
            orientation: Orientation::Rotate270,
        },
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_RAIDEN2G,
    },
    RomSetDesc {
        shortname: "raiden2gb",
        parent: Some("raiden2"),
        bios: None,
        description: "Raiden II (Great Britain)",
        year: "1993",
        manufacturer: "Seibu Kaihatsu",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 240,
            refresh_hz: 55.47,
            orientation: Orientation::Rotate270,
        },
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_RAIDEN2GB,
    },
    RomSetDesc {
        shortname: "raiden2hk",
        parent: Some("raiden2"),
        bios: None,
        description: "Raiden II (Hong Kong)",
        year: "1993",
        manufacturer: "Seibu Kaihatsu (Metrotainment license)",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 240,
            refresh_hz: 55.47,
            orientation: Orientation::Rotate270,
        },
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_RAIDEN2HK,
    },
    RomSetDesc {
        shortname: "raiden2j",
        parent: Some("raiden2"),
        bios: None,
        description: "Raiden II (Japan)",
        year: "1993",
        manufacturer: "Seibu Kaihatsu",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 240,
            refresh_hz: 55.47,
            orientation: Orientation::Rotate270,
        },
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_RAIDEN2J,
    },
    RomSetDesc {
        shortname: "raiden2sw",
        parent: Some("raiden2"),
        bios: None,
        description: "Raiden II (Switzerland)",
        year: "1993",
        manufacturer: "Seibu Kaihatsu",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 240,
            refresh_hz: 55.47,
            orientation: Orientation::Rotate270,
        },
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_RAIDEN2SW,
    },
    RomSetDesc {
        shortname: "raiden2u",
        parent: Some("raiden2"),
        bios: None,
        description: "Raiden II (US, set 2)",
        year: "1993",
        manufacturer: "Seibu Kaihatsu (Fabtek license)",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 240,
            refresh_hz: 55.47,
            orientation: Orientation::Rotate270,
        },
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_RAIDEN2U,
    },
    RomSetDesc {
        shortname: "raiden2f",
        parent: Some("raiden2"),
        bios: None,
        description: "Raiden II (France)",
        year: "1993",
        manufacturer: "Seibu Kaihatsu",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 240,
            refresh_hz: 55.47,
            orientation: Orientation::Rotate270,
        },
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_RAIDEN2F,
    },
    RomSetDesc {
        shortname: "raiden2nl",
        parent: Some("raiden2"),
        bios: None,
        description: "Raiden II (Holland)",
        year: "1993",
        manufacturer: "Seibu Kaihatsu",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 240,
            refresh_hz: 55.47,
            orientation: Orientation::Rotate270,
        },
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_RAIDEN2NL,
    },
    RomSetDesc {
        shortname: "raiden2es",
        parent: Some("raiden2"),
        bios: None,
        description: "Raiden II (Spain)",
        year: "1993",
        manufacturer: "Seibu Kaihatsu",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 240,
            refresh_hz: 55.47,
            orientation: Orientation::Rotate270,
        },
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_RAIDEN2ES,
    },
    RomSetDesc {
        shortname: "raiden2i",
        parent: Some("raiden2"),
        bios: None,
        description: "Raiden II (Italy)",
        year: "1993",
        manufacturer: "Seibu Kaihatsu",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 240,
            refresh_hz: 55.47,
            orientation: Orientation::Rotate270,
        },
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_RAIDEN2I,
    },
    RomSetDesc {
        shortname: "raiden2au",
        parent: Some("raiden2"),
        bios: None,
        description: "Raiden II (Australia)",
        year: "1993",
        manufacturer: "Seibu Kaihatsu",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 240,
            refresh_hz: 55.47,
            orientation: Orientation::Rotate270,
        },
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_RAIDEN2AU,
    },
    RomSetDesc {
        shortname: "raiden2e",
        parent: Some("raiden2"),
        bios: None,
        description: "Raiden II (easier, Korea)",
        year: "1993",
        manufacturer: "Seibu Kaihatsu",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 240,
            refresh_hz: 55.47,
            orientation: Orientation::Rotate270,
        },
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_RAIDEN2E,
    },
    RomSetDesc {
        shortname: "raiden2eub",
        parent: Some("raiden2"),
        bios: None,
        description: "Raiden II (easier, US set 3)",
        year: "1993",
        manufacturer: "Seibu Kaihatsu (Fabtek license)",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 240,
            refresh_hz: 55.47,
            orientation: Orientation::Rotate270,
        },
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_RAIDEN2EUB,
    },
    RomSetDesc {
        shortname: "raiden2eua",
        parent: Some("raiden2"),
        bios: None,
        description: "Raiden II (easier, US set 1)",
        year: "1993",
        manufacturer: "Seibu Kaihatsu (Fabtek license)",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 240,
            refresh_hz: 55.47,
            orientation: Orientation::Rotate270,
        },
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_RAIDEN2EUA,
    },
    RomSetDesc {
        shortname: "raiden2eg",
        parent: Some("raiden2"),
        bios: None,
        description: "Raiden II (easier, Germany)",
        year: "1993",
        manufacturer: "Seibu Kaihatsu (Tuning license)",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 240,
            refresh_hz: 55.47,
            orientation: Orientation::Rotate270,
        },
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_RAIDEN2EG,
    },
    RomSetDesc {
        shortname: "raiden2eup",
        parent: Some("raiden2"),
        bios: None,
        description: "Raiden II (easier, US, prototype? 11-16)",
        year: "1993",
        manufacturer: "Seibu Kaihatsu (Fabtek license)",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 240,
            refresh_hz: 55.47,
            orientation: Orientation::Rotate270,
        },
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_RAIDEN2EUP,
    },
    RomSetDesc {
        shortname: "raiden2ea",
        parent: Some("raiden2"),
        bios: None,
        description: "Raiden II (easier, Japan)",
        year: "1993",
        manufacturer: "Seibu Kaihatsu",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 240,
            refresh_hz: 55.47,
            orientation: Orientation::Rotate270,
        },
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_RAIDEN2EA,
    },
    RomSetDesc {
        shortname: "raiden2eu",
        parent: Some("raiden2"),
        bios: None,
        description: "Raiden II (easier, US set 2)",
        year: "1993",
        manufacturer: "Seibu Kaihatsu (Fabtek license)",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 240,
            refresh_hz: 55.47,
            orientation: Orientation::Rotate270,
        },
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_RAIDEN2EU,
    },
    RomSetDesc {
        shortname: "raiden2k",
        parent: Some("raiden2"),
        bios: None,
        description: "Raiden II (harder, Korea)",
        year: "1993",
        manufacturer: "Seibu Kaihatsu",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 240,
            refresh_hz: 55.47,
            orientation: Orientation::Rotate270,
        },
        players: 2,
        buttons: 2,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_RAIDEN2K,
    },
    RomSetDesc {
        shortname: "raiden2dx",
        parent: Some("raiden2"),
        bios: None,
        description: "Raiden II (harder, Raiden DX hardware, Korea)",
        year: "1993",
        manufacturer: "Seibu Kaihatsu",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 240,
            refresh_hz: 55.47,
            orientation: Orientation::Rotate270,
        },
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_RAIDEN2DX,
    },
    RomSetDesc {
        shortname: "raidendx",
        parent: None,
        bios: None,
        description: "Raiden DX (UK)",
        year: "1994",
        manufacturer: "Seibu Kaihatsu",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 240,
            refresh_hz: 55.47,
            orientation: Orientation::Rotate270,
        },
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_RAIDENDX,
    },
    RomSetDesc {
        shortname: "raidendxg",
        parent: Some("raidendx"),
        bios: None,
        description: "Raiden DX (Germany)",
        year: "1994",
        manufacturer: "Seibu Kaihatsu (Tuning license)",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 240,
            refresh_hz: 55.47,
            orientation: Orientation::Rotate270,
        },
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_RAIDENDXG,
    },
    RomSetDesc {
        shortname: "raidendxpt",
        parent: Some("raidendx"),
        bios: None,
        description: "Raiden DX (Portugal)",
        year: "1994",
        manufacturer: "Seibu Kaihatsu",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 240,
            refresh_hz: 55.47,
            orientation: Orientation::Rotate270,
        },
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_RAIDENDXPT,
    },
    RomSetDesc {
        shortname: "raidendxa1",
        parent: Some("raidendx"),
        bios: None,
        description: "Raiden DX (Hong Kong, set 1)",
        year: "1994",
        manufacturer: "Seibu Kaihatsu (Metrotainment license)",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 240,
            refresh_hz: 55.47,
            orientation: Orientation::Rotate270,
        },
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_RAIDENDXA1,
    },
    RomSetDesc {
        shortname: "raidendxa2",
        parent: Some("raidendx"),
        bios: None,
        description: "Raiden DX (Hong Kong, set 2)",
        year: "1994",
        manufacturer: "Seibu Kaihatsu (Metrotainment license)",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 240,
            refresh_hz: 55.47,
            orientation: Orientation::Rotate270,
        },
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_RAIDENDXA2,
    },
    RomSetDesc {
        shortname: "raidendxk",
        parent: Some("raidendx"),
        bios: None,
        description: "Raiden DX (Korea)",
        year: "1994",
        manufacturer: "Seibu Kaihatsu",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 240,
            refresh_hz: 55.47,
            orientation: Orientation::Rotate270,
        },
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_RAIDENDXK,
    },
    RomSetDesc {
        shortname: "raidendxu",
        parent: Some("raidendx"),
        bios: None,
        description: "Raiden DX (US)",
        year: "1994",
        manufacturer: "Seibu Kaihatsu (Fabtek license)",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 240,
            refresh_hz: 55.47,
            orientation: Orientation::Rotate270,
        },
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_RAIDENDXU,
    },
    RomSetDesc {
        shortname: "raidendxnl",
        parent: Some("raidendx"),
        bios: None,
        description: "Raiden DX (Holland)",
        year: "1994",
        manufacturer: "Seibu Kaihatsu",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 240,
            refresh_hz: 55.47,
            orientation: Orientation::Rotate270,
        },
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_RAIDENDXNL,
    },
    RomSetDesc {
        shortname: "raidendxj",
        parent: Some("raidendx"),
        bios: None,
        description: "Raiden DX (Japan, set 1)",
        year: "1994",
        manufacturer: "Seibu Kaihatsu",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 240,
            refresh_hz: 55.47,
            orientation: Orientation::Rotate270,
        },
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_RAIDENDXJ,
    },
    RomSetDesc {
        shortname: "raidendxja",
        parent: Some("raidendx"),
        bios: None,
        description: "Raiden DX (Japan, set 2)",
        year: "1994",
        manufacturer: "Seibu Kaihatsu",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 240,
            refresh_hz: 55.47,
            orientation: Orientation::Rotate270,
        },
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_RAIDENDXJA,
    },
    RomSetDesc {
        shortname: "raidendxch",
        parent: Some("raidendx"),
        bios: None,
        description: "Raiden DX (China)",
        year: "1994",
        manufacturer: "Seibu Kaihatsu (Ideal International Development Corp license)",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 240,
            refresh_hz: 55.47,
            orientation: Orientation::Rotate270,
        },
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_RAIDENDXCH,
    },
    RomSetDesc {
        shortname: "zeroteam",
        parent: None,
        bios: None,
        description: "Zero Team USA (US)",
        year: "1993",
        manufacturer: "Seibu Kaihatsu (Fabtek license)",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 256,
            refresh_hz: 55.47,
            orientation: Orientation::Horizontal,
        },
        players: 4,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_ZEROTEAM,
    },
    RomSetDesc {
        shortname: "zeroteama",
        parent: Some("zeroteam"),
        bios: None,
        description: "Zero Team (Japan?, earlier?, set 1)",
        year: "1993",
        manufacturer: "Seibu Kaihatsu",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 256,
            refresh_hz: 55.47,
            orientation: Orientation::Horizontal,
        },
        players: 4,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_ZEROTEAMA,
    },
    RomSetDesc {
        shortname: "zeroteamb",
        parent: Some("zeroteam"),
        bios: None,
        description: "Zero Team (Japan?, later batteryless)",
        year: "1993",
        manufacturer: "Seibu Kaihatsu",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 256,
            refresh_hz: 55.47,
            orientation: Orientation::Horizontal,
        },
        players: 4,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_ZEROTEAMB,
    },
    RomSetDesc {
        shortname: "zeroteamc",
        parent: Some("zeroteam"),
        bios: None,
        description: "Zero Team (Taiwan)",
        year: "1993",
        manufacturer: "Seibu Kaihatsu (Liang Hwa license)",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 256,
            refresh_hz: 55.47,
            orientation: Orientation::Horizontal,
        },
        players: 4,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_ZEROTEAMC,
    },
    RomSetDesc {
        shortname: "zeroteamd",
        parent: Some("zeroteam"),
        bios: None,
        description: "Zero Team (Korea)",
        year: "1993",
        manufacturer: "Seibu Kaihatsu (Dream Soft license)",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 256,
            refresh_hz: 55.47,
            orientation: Orientation::Horizontal,
        },
        players: 4,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_ZEROTEAMD,
    },
    RomSetDesc {
        shortname: "zeroteame",
        parent: Some("zeroteam"),
        bios: None,
        description: "Zero Team (Japan?, earlier?, set 2)",
        year: "1993",
        manufacturer: "Seibu Kaihatsu",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 256,
            refresh_hz: 55.47,
            orientation: Orientation::Horizontal,
        },
        players: 4,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_ZEROTEAME,
    },
    RomSetDesc {
        shortname: "zeroteams",
        parent: Some("zeroteam"),
        bios: None,
        description: "Zero Team Selection",
        year: "1993",
        manufacturer: "Seibu Kaihatsu",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 256,
            refresh_hz: 55.47,
            orientation: Orientation::Horizontal,
        },
        players: 4,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_ZEROTEAMS,
    },
    RomSetDesc {
        shortname: "zeroteamsr",
        parent: Some("zeroteam"),
        bios: None,
        description: "Zero Team Suicide Revival Kit",
        year: "1993",
        manufacturer: "Seibu Kaihatsu",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 256,
            refresh_hz: 55.47,
            orientation: Orientation::Horizontal,
        },
        players: 4,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_ZEROTEAMSR,
    },
    RomSetDesc {
        shortname: "xsedae",
        parent: None,
        bios: None,
        description: "X Se Dae Quiz (Korea)",
        year: "1995",
        manufacturer: "Dream Island",
        driver_id: DRIVER_ID,
        screen: ScreenSpec {
            width: 320,
            height: 256,
            refresh_hz: 55.47,
            orientation: Orientation::Horizontal,
        },
        players: 2,
        buttons: 4,
        uses_pointer: false,
        uses_analog: false,
        regions: REG_XSEDAE,
    },
];
