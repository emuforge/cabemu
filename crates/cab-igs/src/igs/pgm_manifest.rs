//! Complete IGS PolyGame Master (PGM) ROM set catalog and per-set hardware metadata.
//!
//! ROM checksums, layouts, and hardware configurations are derived from audited
//! MAME `mame0289` (`src/mame/igs/pgm.cpp`, BSD-3-Clause).
//! All cartridge sets boot using the built-in clean-room `forge-pgm-bios` with
//! optional `pgm.zip` override, so zero external BIOS is required.

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

/// Driver identifier registered in `cab_drivers::registry`.
pub const DRIVER_ID: &str = "pgm";

/// Human-readable family name.
pub const FAMILY_NAME: &str = "IGS PolyGame Master (PGM)";

/// Native PGM horizontal screen specification (`448x224 @ ~59.1856 Hz`).
pub const PGM_SCREEN_H: ScreenSpec = ScreenSpec {
    width: 448,
    height: 224,
    refresh_hz: 10_000_000.0 / (640.0 * 264.0),
    orientation: Orientation::Horizontal,
};

/// Native PGM vertical (270-degree CCW) screen specification (`448x224 @ ~59.1856 Hz`).
pub const PGM_SCREEN_V: ScreenSpec = ScreenSpec {
    width: 448,
    height: 224,
    refresh_hz: 10_000_000.0 / (640.0 * 264.0),
    orientation: Orientation::Rotate270,
};

/// Cartridge ROM decryption scheme applied after loading.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PgmCryptKind {
    /// Unencrypted 68000 / graphics ROMs.
    None,
    /// Dragon World II (`drgw2`).
    Drgw2,
    /// Dragon World 3 / EX (`drgw3`, `dwex`).
    Drgw3,
    /// The Killing Blade (`killbld`).
    Killbld,
    /// Photo Y2K (`photoy2k`).
    Photoy2k,
    /// Knights of Valour Super Heroes (`kovsh`).
    Kovsh,
    /// Knights of Valour Super Heroes Plus (`kovshp`, `kovytzy`).
    Kovshp,
    /// Quanhuang Sanguo / Gaishi Xingxiong bootlegs (`kovqhsgs`, `kovgsyx`).
    Kovqhsgs,
    /// Luanshi Quanhuang / Jie Ba bootlegs (`kovlsqh`, `kovlsqh2`, `kovlsjb`).
    Kovlsqh2,
    /// Knights of Valour / Plus (`kov`, `kovplus`).
    Kov,
    /// Oriental Legend Super Plus (`oldsplus`).
    Oldsplus,
    /// Puzzle Star (`puzlstar`).
    Pstar,
    /// Puzzli 2 / Super (`puzzli2`, `puzzli2s`).
    Puzzli2,
    /// Photo Y2K 2 / DoDonPachi III / Dai-Ou-Jou (`py2k2`, `ddp3`, `ddpdoj`).
    Py2k2,
    /// Flash 3-in-1 (`pgm3in1`).
    Pgm3in1,
    /// Ketsui (`ket`).
    Ket,
    /// Espgaluda (`espgal`).
    Espgal,
    /// Knights of Valour 2 (`kov2`).
    Kov2,
    /// Knights of Valour 2 Plus (`kov2p`).
    Kov2p,
    /// Martial Masters / Dragon World 2001 / DWPC 101J (`martmast`, `dw2001`, `dwpc101j`).
    Martmast,
    /// DoDonPachi II (`ddp2`).
    Ddp2,
    /// Dragon World Pretty Chance CN (`dwpc`).
    Dwpc,
    /// Demon Front (`dmnfrnt`).
    Dmnfrnt,
    /// The Gladiator (`theglad`).
    Theglad,
    /// The Gladiator v100 (`theglad100`) with external ARM jumptable patch.
    Theglada,
    /// Spectral vs Generation cartridge (`svg`).
    Svg,
    /// Spectral vs Generation PCB / HK / TW (`svgpcb`, `svghk`, `svgtw`).
    Svgpcb,
    /// The Killing Blade Plus (`killbldp`).
    Killbldp,
    /// Happy 6-in-1 (`happy6`).
    Happy6,
}

/// Real ARM7 Type 1 (`55857E`) board variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Type1ArmSub {
    /// Photo Y2K (`photoy2k`).
    Photoy2k,
    /// Knights of Valour Super Heroes (`kovsh`, `ddpdojblkbl`).
    Kovsh,
    /// Knights of Valour Super Heroes Plus (`kovshp`, `kovytzy`).
    Kovshp,
    /// Aoshi Sanguo bootleg (`kovshxas`).
    Kovshxas,
    /// Luanshi Quanhuang / Jie Ba bootlegs (`kovlsqh2` family).
    Kovlsqh2,
    /// Quanhuang Sanguo / Gaishi Xingxiong bootlegs (`kovqhsgs`, `kovgsyx`).
    Kovqhsgs,
}

/// Simulated ARM7 Type 1 (`55857E` / Cave single-PCB) board variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Type1SimSub {
    /// Knights of Valour / Plus (`kov`, `kovplus`, `kovbl`).
    Kov,
    /// Sanguo Qunying Zhuan bootleg (`kovsgqyz`).
    KovBoot,
    /// Oriental Legend Super Plus (`oldsplus`).
    Oldsplus,
    /// Puzzle Star (`puzlstar`).
    Pstar,
    /// Puzzli 2 / Super (`puzzli2`, `puzzli2s`).
    Puzzli2,
    /// Photo Y2K 2 (`py2k2`).
    Py2k2,
    /// Flash 3-in-1 (`pgm3in1`).
    Pgm3in1,
    /// DoDonPachi III / Dai-Ou-Jou (`ddp3`, `ddpdoj`, `ddpdojblk`).
    Ddp3,
    /// Ketsui (`ket`).
    Ket,
    /// Espgaluda (`espgal`).
    Espgal,
}

/// Real ARM7 Type 2 (`55857F`) board variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Type2ArmSub {
    /// Knights of Valour 2 (`kov2`).
    Kov2,
    /// Knights of Valour 2 Plus (`kov2p`).
    Kov2p,
    /// Martial Masters (`martmast`).
    Martmast,
    /// DoDonPachi II (`ddp2`, `ketbl`, `espgalbl`).
    Ddp2,
    /// Dragon World 2001 (`dw2001`).
    Dw2001,
    /// Dragon World Pretty Chance CN (`dwpc`).
    Dwpc,
    /// Dragon World Pretty Chance JP (`dwpc101j`).
    Dwpc101j,
}

/// Real ARM7 Type 3 (`55857G`) board variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Type3ArmSub {
    /// Demon Front (`dmnfrnt`).
    Dmnfrnt,
    /// The Gladiator (`theglad`, `thegladpcb`).
    Theglad,
    /// The Gladiator v100 (`theglad100`).
    Theglada,
    /// Spectral vs Generation cartridge (`svg`).
    Svg,
    /// Spectral vs Generation PCB / HK / TW (`svgpcb`, `svghk`, `svgtw`).
    Svgpcb,
    /// The Killing Blade Plus (`killbldp`).
    Killbldp,
    /// Happy 6-in-1 (`happy6`).
    Happy6,
}

/// Protection ASIC / coprocessor architecture for a PGM set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PgmProtKind {
    /// No protection ASIC (`olds103t`, `ddpdojp`).
    None,
    /// Oriental Legend ASIC 3 (`orlegend`).
    Asic3Orlegend {
        /// Region/variant index (`0` = World/CN, `1` = TW, `2` = KR).
        input_variant: u8,
    },
    /// IGS012 + IGS025 (`drgw2`).
    Igs012Igs025Drgw2 {
        /// Variant index (`0`..=`5` matching MAME init variants).
        variant: u8,
    },
    /// IGS022 + IGS025 (`killbld`).
    Igs022Igs025Killbld,
    /// IGS022 + IGS025 (`drgw3`, `dwex`).
    Igs022Igs025Drgw3 {
        /// Whether this revision is Japan-only (`drgw3100`).
        japan_only: bool,
    },
    /// IGS028 + IGS025 (`olds`).
    Igs028Igs025Olds,
    /// Real IGS027A ARM7 Type 1 (`55857E`: `photoy2k`, `kovsh`, `kovshp`).
    ArmType1 {
        /// Specific Type 1 board variant.
        sub: Type1ArmSub,
    },
    /// Simulated IGS027A ARM7 Type 1 (`kov`, `ddp3`, `ket`, `espgal`, `puzzli2`, etc.).
    ArmType1Sim {
        /// Specific simulated Type 1 board variant.
        sub: Type1SimSub,
        /// `true` for Cave single-PCB memory map (`0x000000..=0x3FFFFF` ROM).
        cave_mem: bool,
    },
    /// Real IGS027A ARM7 Type 2 (`55857F`: `kov2`, `kov2p`, `martmast`, `ddp2`, `dw2001`).
    ArmType2 {
        /// Specific Type 2 board variant.
        sub: Type2ArmSub,
        /// ARM7 coprocessor clock frequency in Hz.
        arm_clock_hz: u32,
    },
    /// Real IGS027A ARM7 Type 3 (`55857G`: `dmnfrnt`, `theglad`, `svg`, `killbldp`, `happy6`).
    ArmType3 {
        /// Specific Type 3 board variant.
        sub: Type3ArmSub,
        /// ARM7 coprocessor clock frequency in Hz.
        arm_clock_hz: u32,
    },
}

/// Optional post-load ROM rearrangement matching MAME `ROM_CONTINUE` directives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PgmPostLoadOp {
    /// No post-load adjustment.
    None,
    /// `ketbl`: copy second 2 MiB half of `maincpu` onto `0x000000..0x200000`.
    KetblSecondHalf,
    /// `kovlsqh2`/`kovgsyx`: compact `ics` ROM loaded with `ROM_IGNORE`+`ROM_CONTINUE`.
    Lsqh2AudioContinue,
}

/// Per-set PGM hardware metadata.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PgmMeta {
    /// Shortname matching `RomSetDesc::shortname`.
    pub shortname: &'static str,
    /// ROM decryption algorithm.
    pub crypt: PgmCryptKind,
    /// Protection ASIC / ARM7 coprocessor mode.
    pub prot: PgmProtKind,
    /// Post-load ROM fixup operation.
    pub post_op: PgmPostLoadOp,
    /// Default region override byte (`0xFF` = untouched / native).
    pub region_default: u8,
    /// Whether scanline-0 IRQ4 is disabled (`puzzli2` / `puzzli2s` / `pgm3in1`).
    pub irq4_disabled: bool,
    /// Whether this set is a single-PCB game with its own 68k BIOS at `0x000000`.
    pub has_own_bios: bool,
}

static ROMS_ORLEGEND_0: &[RomEntry] = &[RomEntry {
    name: "p0103.rom",
    size: 0x200000,
    crc32: 0xD5E93543,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_ORLEGEND_1: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t0100.u8",
        size: 0x400000,
        crc32: 0x61425E1E,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_ORLEGEND_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a0100.u5",
        size: 0x400000,
        crc32: 0x8B3BD88A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0101.u6",
        size: 0x400000,
        crc32: 0x3B9E9644,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0102.u7",
        size: 0x400000,
        crc32: 0x069E2C38,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0103.u8",
        size: 0x400000,
        crc32: 0x4460A3FD,
        offset: 0xc00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0104.u11",
        size: 0x400000,
        crc32: 0x5F8ABB56,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0105.u12",
        size: 0x400000,
        crc32: 0xA17A7147,
        offset: 0x1400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_ORLEGEND_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b0100.u9",
        size: 0x400000,
        crc32: 0x69D2E48C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b0101.u10",
        size: 0x400000,
        crc32: 0x0D587BF3,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b0102.u15",
        size: 0x400000,
        crc32: 0x43823C1E,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_ORLEGEND_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m0100.u1",
        size: 0x200000,
        crc32: 0xE5C36C83,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_ORLEGEND_5: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_ORLEGEND: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_ORLEGEND_0,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_ORLEGEND_1,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_ORLEGEND_2,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_ORLEGEND_3,
    },
    RomRegionDesc { name: "ics", total_size: 0x600000, fill_byte: 0x00, entries: ROMS_ORLEGEND_4 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_ORLEGEND_5 },
];
static DESC_ORLEGEND: RomSetDesc = RomSetDesc {
    shortname: "orlegend",
    parent: None,
    bios: Some("pgm"),
    description: "Oriental Legend / Xiyou Shi E Zhuan (ver. 126)",
    year: "1997",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_ORLEGEND,
};
static ROMS_ORLEGENDE_0: &[RomEntry] = &[RomEntry {
    name: "pgm_p0102.u2",
    size: 0x200000,
    crc32: 0x4D0F6CC5,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_ORLEGENDE_1: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t0100.u8",
        size: 0x400000,
        crc32: 0x61425E1E,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_ORLEGENDE_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a0100.u5",
        size: 0x400000,
        crc32: 0x8B3BD88A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0101.u6",
        size: 0x400000,
        crc32: 0x3B9E9644,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0102.u7",
        size: 0x400000,
        crc32: 0x069E2C38,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0103.u8",
        size: 0x400000,
        crc32: 0x4460A3FD,
        offset: 0xc00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0104.u11",
        size: 0x400000,
        crc32: 0x5F8ABB56,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0105.u12",
        size: 0x400000,
        crc32: 0xA17A7147,
        offset: 0x1400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_ORLEGENDE_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b0100.u9",
        size: 0x400000,
        crc32: 0x69D2E48C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b0101.u10",
        size: 0x400000,
        crc32: 0x0D587BF3,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b0102.u15",
        size: 0x400000,
        crc32: 0x43823C1E,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_ORLEGENDE_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m0100.u1",
        size: 0x200000,
        crc32: 0xE5C36C83,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_ORLEGENDE_5: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_ORLEGENDE: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_ORLEGENDE_0,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_ORLEGENDE_1,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_ORLEGENDE_2,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_ORLEGENDE_3,
    },
    RomRegionDesc { name: "ics", total_size: 0x600000, fill_byte: 0x00, entries: ROMS_ORLEGENDE_4 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_ORLEGENDE_5 },
];
static DESC_ORLEGENDE: RomSetDesc = RomSetDesc {
    shortname: "orlegende",
    parent: Some("orlegend"),
    bios: Some("pgm"),
    description: "Oriental Legend / Xiyou Shi E Zhuan (ver. 112)",
    year: "1997",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_ORLEGENDE,
};
static ROMS_ORLEGENDC_0: &[RomEntry] = &[RomEntry {
    name: "pgm_p0101.u2",
    size: 0x200000,
    crc32: 0xB24F0C1E,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_ORLEGENDC_1: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t0100.u8",
        size: 0x400000,
        crc32: 0x61425E1E,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_ORLEGENDC_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a0100-1.u5",
        size: 0x400000,
        crc32: 0x8B3BD88A,
        offset: 0x0,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "pgm_a0101-1.u6",
        size: 0x400000,
        crc32: 0x3B9E9644,
        offset: 0x400000,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "pgm_a0102-1.u7",
        size: 0x400000,
        crc32: 0x069E2C38,
        offset: 0x800000,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "pgm_a0103-1.u8",
        size: 0x400000,
        crc32: 0x4460A3FD,
        offset: 0xc00000,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "pgm_a0104-1.u11",
        size: 0x400000,
        crc32: 0x5F8ABB56,
        offset: 0x1000000,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "pgm_a0105-1.u12",
        size: 0x400000,
        crc32: 0xA17A7147,
        offset: 0x1400000,
        flags: RomFlags::BAD_DUMP,
    },
];
static ROMS_ORLEGENDC_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b0100-1.u9",
        size: 0x400000,
        crc32: 0x69D2E48C,
        offset: 0x0,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "pgm_b0101-1.u10",
        size: 0x400000,
        crc32: 0x0D587BF3,
        offset: 0x400000,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "pgm_b0102.u15",
        size: 0x400000,
        crc32: 0x43823C1E,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_ORLEGENDC_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m0100.u1",
        size: 0x200000,
        crc32: 0xE5C36C83,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_ORLEGENDC_5: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_ORLEGENDC: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_ORLEGENDC_0,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_ORLEGENDC_1,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_ORLEGENDC_2,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_ORLEGENDC_3,
    },
    RomRegionDesc { name: "ics", total_size: 0x600000, fill_byte: 0x00, entries: ROMS_ORLEGENDC_4 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_ORLEGENDC_5 },
];
static DESC_ORLEGENDC: RomSetDesc = RomSetDesc {
    shortname: "orlegendc",
    parent: Some("orlegend"),
    bios: Some("pgm"),
    description: "Oriental Legend / Xiyou Shi E Zhuan (ver. 112, Chinese Board)",
    year: "1997",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_ORLEGENDC,
};
static ROMS_ORLEGENDCA_0: &[RomEntry] = &[RomEntry {
    name: "p0101.102",
    size: 0x200000,
    crc32: 0x7A22E1CB,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_ORLEGENDCA_1: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t0100.u8",
        size: 0x400000,
        crc32: 0x61425E1E,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_ORLEGENDCA_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a0100.u5",
        size: 0x400000,
        crc32: 0x8B3BD88A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0101.u6",
        size: 0x400000,
        crc32: 0x3B9E9644,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0102.u7",
        size: 0x400000,
        crc32: 0x069E2C38,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0103.u8",
        size: 0x400000,
        crc32: 0x4460A3FD,
        offset: 0xc00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0104.u11",
        size: 0x400000,
        crc32: 0x5F8ABB56,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0105.u12",
        size: 0x400000,
        crc32: 0xA17A7147,
        offset: 0x1400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_ORLEGENDCA_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b0100.u9",
        size: 0x400000,
        crc32: 0x69D2E48C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b0101.u10",
        size: 0x400000,
        crc32: 0x0D587BF3,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b0102.u15",
        size: 0x400000,
        crc32: 0x43823C1E,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_ORLEGENDCA_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m0100.u1",
        size: 0x200000,
        crc32: 0xE5C36C83,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_ORLEGENDCA_5: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_ORLEGENDCA: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_ORLEGENDCA_0,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_ORLEGENDCA_1,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_ORLEGENDCA_2,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_ORLEGENDCA_3,
    },
    RomRegionDesc {
        name: "ics",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_ORLEGENDCA_4,
    },
    RomRegionDesc {
        name: "bios",
        total_size: 0x20000,
        fill_byte: 0xFF,
        entries: ROMS_ORLEGENDCA_5,
    },
];
static DESC_ORLEGENDCA: RomSetDesc = RomSetDesc {
    shortname: "orlegendca",
    parent: Some("orlegend"),
    bios: Some("pgm"),
    description: "Oriental Legend / Xiyou Shi E Zhuan (ver. ???, Chinese Board)",
    year: "1997",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_ORLEGENDCA,
};
static ROMS_ORLEGEND111C_0: &[RomEntry] = &[
    RomEntry {
        name: "olv_111_china_u6.u6",
        size: 0x80000,
        crc32: 0x5FB86373,
        offset: 0x100001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "olv_111_china_u9.u9",
        size: 0x80000,
        crc32: 0x83CF09C8,
        offset: 0x100000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "olv_111_china_u7.u7",
        size: 0x80000,
        crc32: 0x6EE79FAF,
        offset: 0x200001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "olv_111_china_u11.u11",
        size: 0x80000,
        crc32: 0xB80DDD3C,
        offset: 0x200000,
        flags: RomFlags::SKIP_1,
    },
];
static ROMS_ORLEGEND111C_1: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t0100.u8",
        size: 0x400000,
        crc32: 0x61425E1E,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_ORLEGEND111C_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a0100.u5",
        size: 0x400000,
        crc32: 0x8B3BD88A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0101.u6",
        size: 0x400000,
        crc32: 0x3B9E9644,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0102.u7",
        size: 0x400000,
        crc32: 0x069E2C38,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0103.u8",
        size: 0x400000,
        crc32: 0x4460A3FD,
        offset: 0xc00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0104.u11",
        size: 0x400000,
        crc32: 0x5F8ABB56,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0105.u12",
        size: 0x400000,
        crc32: 0xA17A7147,
        offset: 0x1400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_ORLEGEND111C_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b0100.u9",
        size: 0x400000,
        crc32: 0x69D2E48C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b0101.u10",
        size: 0x400000,
        crc32: 0x0D587BF3,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b0102.u15",
        size: 0x400000,
        crc32: 0x43823C1E,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_ORLEGEND111C_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m0100.u1",
        size: 0x200000,
        crc32: 0xE5C36C83,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_ORLEGEND111C_5: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_ORLEGEND111C: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_ORLEGEND111C_0,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_ORLEGEND111C_1,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_ORLEGEND111C_2,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_ORLEGEND111C_3,
    },
    RomRegionDesc {
        name: "ics",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_ORLEGEND111C_4,
    },
    RomRegionDesc {
        name: "bios",
        total_size: 0x20000,
        fill_byte: 0xFF,
        entries: ROMS_ORLEGEND111C_5,
    },
];
static DESC_ORLEGEND111C: RomSetDesc = RomSetDesc {
    shortname: "orlegend111c",
    parent: Some("orlegend"),
    bios: Some("pgm"),
    description: "Oriental Legend / Xiyou Shi E Zhuan (ver. 111, Chinese Board)",
    year: "1997",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_ORLEGEND111C,
};
static ROMS_ORLEGEND111T_0: &[RomEntry] = &[
    RomEntry {
        name: "olv_111_taiwan_u6.u6",
        size: 0x80000,
        crc32: 0xB205A733,
        offset: 0x100001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "olv_111_taiwan_u9.u9",
        size: 0x80000,
        crc32: 0x6D9D29B4,
        offset: 0x100000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "olv_111_taiwan_u7.u7",
        size: 0x80000,
        crc32: 0x27628E87,
        offset: 0x200001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "olv_111_taiwan_u11.u11",
        size: 0x80000,
        crc32: 0x23F33BC9,
        offset: 0x200000,
        flags: RomFlags::SKIP_1,
    },
];
static ROMS_ORLEGEND111T_1: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t0100.u8",
        size: 0x400000,
        crc32: 0x61425E1E,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_ORLEGEND111T_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a0100b.u5",
        size: 0x400000,
        crc32: 0x8B3BD88A,
        offset: 0x0,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "pgm_a0101b.u8",
        size: 0x400000,
        crc32: 0x3B9E9644,
        offset: 0x400000,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "pgm_a0102b.u6",
        size: 0x400000,
        crc32: 0x069E2C38,
        offset: 0x800000,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "pgm_a0103b.u9",
        size: 0x400000,
        crc32: 0x4460A3FD,
        offset: 0xc00000,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "pgm_a0104b.u7",
        size: 0x400000,
        crc32: 0x5F8ABB56,
        offset: 0x1000000,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "pgm_a0105b.u10",
        size: 0x400000,
        crc32: 0xA17A7147,
        offset: 0x1400000,
        flags: RomFlags::BAD_DUMP,
    },
];
static ROMS_ORLEGEND111T_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b0100b.u11",
        size: 0x400000,
        crc32: 0x69D2E48C,
        offset: 0x0,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "pgm_b0101b.u12",
        size: 0x400000,
        crc32: 0x0D587BF3,
        offset: 0x400000,
        flags: RomFlags::BAD_DUMP,
    },
    RomEntry {
        name: "pgm_b0102.u2",
        size: 0x400000,
        crc32: 0x43823C1E,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_ORLEGEND111T_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m0100.u1",
        size: 0x200000,
        crc32: 0xE5C36C83,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_ORLEGEND111T_5: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_ORLEGEND111T: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_ORLEGEND111T_0,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_ORLEGEND111T_1,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_ORLEGEND111T_2,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_ORLEGEND111T_3,
    },
    RomRegionDesc {
        name: "ics",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_ORLEGEND111T_4,
    },
    RomRegionDesc {
        name: "bios",
        total_size: 0x20000,
        fill_byte: 0xFF,
        entries: ROMS_ORLEGEND111T_5,
    },
];
static DESC_ORLEGEND111T: RomSetDesc = RomSetDesc {
    shortname: "orlegend111t",
    parent: Some("orlegend"),
    bios: Some("pgm"),
    description: "Oriental Legend / Xiyou Shi E Zhuan (ver. 111, Taiwanese Board)",
    year: "1997",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_ORLEGEND111T,
};
static ROMS_ORLEGEND111K_0: &[RomEntry] = &[
    RomEntry {
        name: "olv_111_korea_u6.u6",
        size: 0x80000,
        crc32: 0x1FF35BAA,
        offset: 0x100001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "olv_111_korea_u9.u9",
        size: 0x80000,
        crc32: 0x87B6D202,
        offset: 0x100000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "olv_111_korea_u7.u7",
        size: 0x80000,
        crc32: 0x27628E87,
        offset: 0x200001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "olv_111_korea_u11.u11",
        size: 0x80000,
        crc32: 0x23F33BC9,
        offset: 0x200000,
        flags: RomFlags::SKIP_1,
    },
];
static ROMS_ORLEGEND111K_1: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t0100.u8",
        size: 0x400000,
        crc32: 0x61425E1E,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_ORLEGEND111K_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a0100.u5",
        size: 0x400000,
        crc32: 0x8B3BD88A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0101.u6",
        size: 0x400000,
        crc32: 0x3B9E9644,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0102.u7",
        size: 0x400000,
        crc32: 0x069E2C38,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0103.u8",
        size: 0x400000,
        crc32: 0x4460A3FD,
        offset: 0xc00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0104.u11",
        size: 0x400000,
        crc32: 0x5F8ABB56,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0105.u12",
        size: 0x400000,
        crc32: 0xA17A7147,
        offset: 0x1400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_ORLEGEND111K_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b0100.u9",
        size: 0x400000,
        crc32: 0x69D2E48C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b0101.u10",
        size: 0x400000,
        crc32: 0x0D587BF3,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b0102.u15",
        size: 0x400000,
        crc32: 0x43823C1E,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_ORLEGEND111K_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m0100.u1",
        size: 0x200000,
        crc32: 0xE5C36C83,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_ORLEGEND111K_5: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_ORLEGEND111K: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_ORLEGEND111K_0,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_ORLEGEND111K_1,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_ORLEGEND111K_2,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_ORLEGEND111K_3,
    },
    RomRegionDesc {
        name: "ics",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_ORLEGEND111K_4,
    },
    RomRegionDesc {
        name: "bios",
        total_size: 0x20000,
        fill_byte: 0xFF,
        entries: ROMS_ORLEGEND111K_5,
    },
];
static DESC_ORLEGEND111K: RomSetDesc = RomSetDesc {
    shortname: "orlegend111k",
    parent: Some("orlegend"),
    bios: Some("pgm"),
    description: "Oriental Legend / Xiyou Shi E Zhuan (ver. 111, Korean Board)",
    year: "1997",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_ORLEGEND111K,
};
static ROMS_ORLEGEND105T_0: &[RomEntry] = &[
    RomEntry {
        name: "olv_105_taiwan_u6.u6",
        size: 0x80000,
        crc32: 0x2B14331F,
        offset: 0x100001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "olv_105_taiwan_u9.u9",
        size: 0x80000,
        crc32: 0xAE9D71E4,
        offset: 0x100000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "olv_105_taiwan_u7.u7",
        size: 0x80000,
        crc32: 0x5712FACC,
        offset: 0x200001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "olv_105_taiwan_u11.u11",
        size: 0x80000,
        crc32: 0x40AE4D9E,
        offset: 0x200000,
        flags: RomFlags::SKIP_1,
    },
];
static ROMS_ORLEGEND105T_1: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t0100.u8",
        size: 0x400000,
        crc32: 0x61425E1E,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_ORLEGEND105T_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a0100.u5",
        size: 0x400000,
        crc32: 0x8B3BD88A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0101.u6",
        size: 0x400000,
        crc32: 0x3B9E9644,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0102.u7",
        size: 0x400000,
        crc32: 0x069E2C38,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0103.u8",
        size: 0x400000,
        crc32: 0x4460A3FD,
        offset: 0xc00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0104.u11",
        size: 0x400000,
        crc32: 0x5F8ABB56,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0105.u12",
        size: 0x400000,
        crc32: 0xA17A7147,
        offset: 0x1400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_ORLEGEND105T_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b0100.u9",
        size: 0x400000,
        crc32: 0x69D2E48C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b0101.u10",
        size: 0x400000,
        crc32: 0x0D587BF3,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b0102.u15",
        size: 0x400000,
        crc32: 0x43823C1E,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_ORLEGEND105T_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m0100.u1",
        size: 0x200000,
        crc32: 0xE5C36C83,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_ORLEGEND105T_5: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_ORLEGEND105T: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_ORLEGEND105T_0,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_ORLEGEND105T_1,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_ORLEGEND105T_2,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_ORLEGEND105T_3,
    },
    RomRegionDesc {
        name: "ics",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_ORLEGEND105T_4,
    },
    RomRegionDesc {
        name: "bios",
        total_size: 0x20000,
        fill_byte: 0xFF,
        entries: ROMS_ORLEGEND105T_5,
    },
];
static DESC_ORLEGEND105T: RomSetDesc = RomSetDesc {
    shortname: "orlegend105t",
    parent: Some("orlegend"),
    bios: Some("pgm"),
    description: "Oriental Legend / Xiyou Shi E Zhuan (ver. 105, Taiwanese Board)",
    year: "1997",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_ORLEGEND105T,
};
static ROMS_ORLEGEND105K_0: &[RomEntry] = &[
    RomEntry {
        name: "olv_105_korea_u6.u6",
        size: 0x80000,
        crc32: 0xB86703FE,
        offset: 0x100001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "olv_105_korea_u9.u9",
        size: 0x80000,
        crc32: 0x5A108E39,
        offset: 0x100000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "olv_105_korea_u7.u7",
        size: 0x80000,
        crc32: 0x5712FACC,
        offset: 0x200001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "olv_105_korea_u11.u11",
        size: 0x80000,
        crc32: 0x40AE4D9E,
        offset: 0x200000,
        flags: RomFlags::SKIP_1,
    },
];
static ROMS_ORLEGEND105K_1: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t0100.u8",
        size: 0x400000,
        crc32: 0x61425E1E,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_ORLEGEND105K_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a0100.u5",
        size: 0x400000,
        crc32: 0x8B3BD88A,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0101.u6",
        size: 0x400000,
        crc32: 0x3B9E9644,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0102.u7",
        size: 0x400000,
        crc32: 0x069E2C38,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0103.u8",
        size: 0x400000,
        crc32: 0x4460A3FD,
        offset: 0xc00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0104.u11",
        size: 0x400000,
        crc32: 0x5F8ABB56,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0105.u12",
        size: 0x400000,
        crc32: 0xA17A7147,
        offset: 0x1400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_ORLEGEND105K_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b0100.u9",
        size: 0x400000,
        crc32: 0x69D2E48C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b0101.u10",
        size: 0x400000,
        crc32: 0x0D587BF3,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b0102.u15",
        size: 0x400000,
        crc32: 0x43823C1E,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_ORLEGEND105K_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m0100.u1",
        size: 0x200000,
        crc32: 0xE5C36C83,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_ORLEGEND105K_5: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_ORLEGEND105K: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_ORLEGEND105K_0,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_ORLEGEND105K_1,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_ORLEGEND105K_2,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_ORLEGEND105K_3,
    },
    RomRegionDesc {
        name: "ics",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_ORLEGEND105K_4,
    },
    RomRegionDesc {
        name: "bios",
        total_size: 0x20000,
        fill_byte: 0xFF,
        entries: ROMS_ORLEGEND105K_5,
    },
];
static DESC_ORLEGEND105K: RomSetDesc = RomSetDesc {
    shortname: "orlegend105k",
    parent: Some("orlegend"),
    bios: Some("pgm"),
    description: "Oriental Legend / Xiyou Shi E Zhuan (ver. 105, Korean Board)",
    year: "1997",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_ORLEGEND105K,
};
static ROMS_KILLBLD_0: &[RomEntry] = &[RomEntry {
    name: "p0300_v109.u9",
    size: 0x200000,
    crc32: 0x2FCEE215,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_KILLBLD_1: &[RomEntry] = &[RomEntry {
    name: "kb_u2_v109.u2",
    size: 0x10000,
    crc32: 0xDE3EAE63,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_KILLBLD_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t0300.u14",
        size: 0x400000,
        crc32: 0x0922F7D9,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KILLBLD_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a0300.u9",
        size: 0x400000,
        crc32: 0x3F9455D3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0301.u10",
        size: 0x400000,
        crc32: 0x92776889,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0303.u11",
        size: 0x400000,
        crc32: 0x33F5CC69,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0306.u12",
        size: 0x400000,
        crc32: 0xCC018A8E,
        offset: 0xc00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0307.u2",
        size: 0x400000,
        crc32: 0xBC772E39,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KILLBLD_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b0300.u13",
        size: 0x400000,
        crc32: 0x7F876981,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b0302.u14",
        size: 0x400000,
        crc32: 0xEEA9C502,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b0303.u15",
        size: 0x200000,
        crc32: 0x77A9652E,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KILLBLD_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m0300.u1",
        size: 0x400000,
        crc32: 0x93159695,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KILLBLD_6: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_KILLBLD: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_KILLBLD_0,
    },
    RomRegionDesc { name: "igs022", total_size: 0x10000, fill_byte: 0x00, entries: ROMS_KILLBLD_1 },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_KILLBLD_2,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_KILLBLD_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_KILLBLD_4,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_KILLBLD_5 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_KILLBLD_6 },
];
static DESC_KILLBLD: RomSetDesc = RomSetDesc {
    shortname: "killbld",
    parent: None,
    bios: Some("pgm"),
    description: "The Killing Blade / Ao Jian Kuang Dao (ver. 109, Chinese Board)",
    year: "1998",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KILLBLD,
};
static ROMS_KILLBLD104_0: &[RomEntry] = &[
    RomEntry {
        name: "kb_u3_v104.u3",
        size: 0x80000,
        crc32: 0x6DB1D719,
        offset: 0x100001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "kb_u6_v104.u6",
        size: 0x80000,
        crc32: 0x31ECC978,
        offset: 0x100000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "kb_u4_v104.u4",
        size: 0x80000,
        crc32: 0x1ED8B2E7,
        offset: 0x200001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "kb_u5_v104.u5",
        size: 0x80000,
        crc32: 0xA0BAFC29,
        offset: 0x200000,
        flags: RomFlags::SKIP_1,
    },
];
static ROMS_KILLBLD104_1: &[RomEntry] = &[RomEntry {
    name: "kb_u2_v104.u2",
    size: 0x10000,
    crc32: 0xC970F6D5,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_KILLBLD104_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t0300.u14",
        size: 0x400000,
        crc32: 0x0922F7D9,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KILLBLD104_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a0300.u9",
        size: 0x400000,
        crc32: 0x3F9455D3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0301.u10",
        size: 0x400000,
        crc32: 0x92776889,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0303.u11",
        size: 0x400000,
        crc32: 0x33F5CC69,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0306.u12",
        size: 0x400000,
        crc32: 0xCC018A8E,
        offset: 0xc00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0307.u2",
        size: 0x400000,
        crc32: 0xBC772E39,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KILLBLD104_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b0300.u13",
        size: 0x400000,
        crc32: 0x7F876981,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b0302.u14",
        size: 0x400000,
        crc32: 0xEEA9C502,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b0303.u15",
        size: 0x200000,
        crc32: 0x77A9652E,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KILLBLD104_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m0300.u1",
        size: 0x400000,
        crc32: 0x93159695,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KILLBLD104_6: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_KILLBLD104: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_KILLBLD104_0,
    },
    RomRegionDesc {
        name: "igs022",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ROMS_KILLBLD104_1,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_KILLBLD104_2,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_KILLBLD104_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_KILLBLD104_4,
    },
    RomRegionDesc {
        name: "ics",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: ROMS_KILLBLD104_5,
    },
    RomRegionDesc {
        name: "bios",
        total_size: 0x20000,
        fill_byte: 0xFF,
        entries: ROMS_KILLBLD104_6,
    },
];
static DESC_KILLBLD104: RomSetDesc = RomSetDesc {
    shortname: "killbld104",
    parent: Some("killbld"),
    bios: Some("pgm"),
    description: "The Killing Blade / Ao Jian Kuang Dao (ver. 104)",
    year: "1998",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KILLBLD104,
};
static ROMS_KILLBLD106_0: &[RomEntry] = &[
    RomEntry {
        name: "kb_u3_v106.u3",
        size: 0x80000,
        crc32: 0x33B9111A,
        offset: 0x100001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "kb_u6_v106.u6",
        size: 0x80000,
        crc32: 0x1C957BD7,
        offset: 0x100000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "kb_u4_v106.u4",
        size: 0x80000,
        crc32: 0x169BBAAF,
        offset: 0x200001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "kb_u5_v106.u5",
        size: 0x80000,
        crc32: 0xDF85ABD4,
        offset: 0x200000,
        flags: RomFlags::SKIP_1,
    },
];
static ROMS_KILLBLD106_1: &[RomEntry] = &[RomEntry {
    name: "kb_u2_v106.u2",
    size: 0x10000,
    crc32: 0x5DF8CF51,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_KILLBLD106_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t0300.u14",
        size: 0x400000,
        crc32: 0x0922F7D9,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KILLBLD106_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a0300.u9",
        size: 0x400000,
        crc32: 0x3F9455D3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0301.u10",
        size: 0x400000,
        crc32: 0x92776889,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0303.u11",
        size: 0x400000,
        crc32: 0x33F5CC69,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0306.u12",
        size: 0x400000,
        crc32: 0xCC018A8E,
        offset: 0xc00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0307.u2",
        size: 0x400000,
        crc32: 0xBC772E39,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KILLBLD106_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b0300.u13",
        size: 0x400000,
        crc32: 0x7F876981,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b0302.u14",
        size: 0x400000,
        crc32: 0xEEA9C502,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b0303.u15",
        size: 0x200000,
        crc32: 0x77A9652E,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KILLBLD106_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m0300.u1",
        size: 0x400000,
        crc32: 0x93159695,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KILLBLD106_6: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_KILLBLD106: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_KILLBLD106_0,
    },
    RomRegionDesc {
        name: "igs022",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ROMS_KILLBLD106_1,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_KILLBLD106_2,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_KILLBLD106_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_KILLBLD106_4,
    },
    RomRegionDesc {
        name: "ics",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: ROMS_KILLBLD106_5,
    },
    RomRegionDesc {
        name: "bios",
        total_size: 0x20000,
        fill_byte: 0xFF,
        entries: ROMS_KILLBLD106_6,
    },
];
static DESC_KILLBLD106: RomSetDesc = RomSetDesc {
    shortname: "killbld106",
    parent: Some("killbld"),
    bios: Some("pgm"),
    description: "The Killing Blade / Ao Jian Kuang Dao (ver. 106)",
    year: "1998",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KILLBLD106,
};
static ROMS_KILLBLD100_0: &[RomEntry] = &[
    RomEntry {
        name: "kb_u3_v100.u3",
        size: 0x80000,
        crc32: 0xBA3233A9,
        offset: 0x100001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "kb_u6_v100.u6",
        size: 0x80000,
        crc32: 0x55AE1D39,
        offset: 0x100000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "kb_u4_v100.u4",
        size: 0x80000,
        crc32: 0xD56A8407,
        offset: 0x200001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "kb_u5_v100.u5",
        size: 0x80000,
        crc32: 0x99AFFF2B,
        offset: 0x200000,
        flags: RomFlags::SKIP_1,
    },
];
static ROMS_KILLBLD100_1: &[RomEntry] = &[RomEntry {
    name: "kb_u2_v100.u2",
    size: 0x10000,
    crc32: 0x6FBBDCB7,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_KILLBLD100_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t0300.u14",
        size: 0x400000,
        crc32: 0x0922F7D9,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KILLBLD100_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a0300.u9",
        size: 0x400000,
        crc32: 0x3F9455D3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0301.u10",
        size: 0x400000,
        crc32: 0x92776889,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0303.u11",
        size: 0x400000,
        crc32: 0x33F5CC69,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0306.u12",
        size: 0x400000,
        crc32: 0xCC018A8E,
        offset: 0xc00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0307.u2",
        size: 0x400000,
        crc32: 0xBC772E39,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KILLBLD100_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b0300.u13",
        size: 0x400000,
        crc32: 0x7F876981,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b0302.u14",
        size: 0x400000,
        crc32: 0xEEA9C502,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b0303.u15",
        size: 0x200000,
        crc32: 0x77A9652E,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KILLBLD100_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m0300.u1",
        size: 0x400000,
        crc32: 0x93159695,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KILLBLD100_6: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_KILLBLD100: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_KILLBLD100_0,
    },
    RomRegionDesc {
        name: "igs022",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ROMS_KILLBLD100_1,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_KILLBLD100_2,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_KILLBLD100_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_KILLBLD100_4,
    },
    RomRegionDesc {
        name: "ics",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: ROMS_KILLBLD100_5,
    },
    RomRegionDesc {
        name: "bios",
        total_size: 0x20000,
        fill_byte: 0xFF,
        entries: ROMS_KILLBLD100_6,
    },
];
static DESC_KILLBLD100: RomSetDesc = RomSetDesc {
    shortname: "killbld100",
    parent: Some("killbld"),
    bios: Some("pgm"),
    description: "The Killing Blade / Ao Jian Kuang Dao (ver. 100)",
    year: "1998",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KILLBLD100,
};
static ROMS_DRGW3_0: &[RomEntry] = &[
    RomEntry {
        name: "dw3_v106_u12.u12",
        size: 0x80000,
        crc32: 0xC3F6838B,
        offset: 0x100001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "dw3_v106_u13.u13",
        size: 0x80000,
        crc32: 0x28284E22,
        offset: 0x100000,
        flags: RomFlags::SKIP_1,
    },
];
static ROMS_DRGW3_1: &[RomEntry] = &[RomEntry {
    name: "dw3_text_u15.u15",
    size: 0x10000,
    crc32: 0x03DC4FDF,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DRGW3_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t0400.u18",
        size: 0x400000,
        crc32: 0xB70F3357,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DRGW3_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a0400.u9",
        size: 0x400000,
        crc32: 0xDD7BFD40,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0401.u10",
        size: 0x400000,
        crc32: 0xCAB6557F,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DRGW3_4: &[RomEntry] = &[RomEntry {
    name: "pgm_b0400.u13",
    size: 0x400000,
    crc32: 0x4BB87CC0,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DRGW3_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m0400.u1",
        size: 0x400000,
        crc32: 0x031EB9CE,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DRGW3_6: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_DRGW3: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x600000, fill_byte: 0x00, entries: ROMS_DRGW3_0 },
    RomRegionDesc { name: "igs022", total_size: 0x10000, fill_byte: 0x00, entries: ROMS_DRGW3_1 },
    RomRegionDesc { name: "igs023", total_size: 0xa00000, fill_byte: 0x00, entries: ROMS_DRGW3_2 },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_DRGW3_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_DRGW3_4,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_DRGW3_5 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_DRGW3_6 },
];
static DESC_DRGW3: RomSetDesc = RomSetDesc {
    shortname: "drgw3",
    parent: None,
    bios: Some("pgm"),
    description: "Dragon World 3 / Zhongguo Long 3 / Dungfong Zi Zyu 3 / Chuugokuryuu 3 Special (ver. 106)",
    year: "1998",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DRGW3,
};
static ROMS_DRGW3105_0: &[RomEntry] = &[
    RomEntry {
        name: "dw3_v105_u12.u12",
        size: 0x80000,
        crc32: 0xC5E24318,
        offset: 0x100001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "dw3_v105_u13.u13",
        size: 0x80000,
        crc32: 0x8D6C9D39,
        offset: 0x100000,
        flags: RomFlags::SKIP_1,
    },
];
static ROMS_DRGW3105_1: &[RomEntry] = &[RomEntry {
    name: "dw3_v100_u15.u15",
    size: 0x10000,
    crc32: 0x03DC4FDF,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DRGW3105_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t0400.u18",
        size: 0x400000,
        crc32: 0xB70F3357,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DRGW3105_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a0400.u9",
        size: 0x400000,
        crc32: 0xDD7BFD40,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0401.u10",
        size: 0x400000,
        crc32: 0xCAB6557F,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DRGW3105_4: &[RomEntry] = &[RomEntry {
    name: "pgm_b0400.u13",
    size: 0x400000,
    crc32: 0x4BB87CC0,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DRGW3105_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m0400.u1",
        size: 0x400000,
        crc32: 0x031EB9CE,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DRGW3105_6: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_DRGW3105: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_DRGW3105_0,
    },
    RomRegionDesc {
        name: "igs022",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ROMS_DRGW3105_1,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_DRGW3105_2,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_DRGW3105_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_DRGW3105_4,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_DRGW3105_5 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_DRGW3105_6 },
];
static DESC_DRGW3105: RomSetDesc = RomSetDesc {
    shortname: "drgw3105",
    parent: Some("drgw3"),
    bios: Some("pgm"),
    description: "Dragon World 3 / Zhongguo Long 3 / Dungfong Zi Zyu 3 / Chuugokuryuu 3 Special (ver. 105)",
    year: "1998",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DRGW3105,
};
static ROMS_DRGW3103_0: &[RomEntry] = &[
    RomEntry {
        name: "dragon_iii_v103j_u12.u12",
        size: 0x80000,
        crc32: 0x275B39A2,
        offset: 0x100001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "dragon_iii_v103j_u13.u13",
        size: 0x80000,
        crc32: 0x9AA56E8F,
        offset: 0x100000,
        flags: RomFlags::SKIP_1,
    },
];
static ROMS_DRGW3103_1: &[RomEntry] = &[RomEntry {
    name: "dw3_v100_u15.u15",
    size: 0x10000,
    crc32: 0x03DC4FDF,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DRGW3103_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t0400.u18",
        size: 0x400000,
        crc32: 0xB70F3357,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DRGW3103_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a0400.u9",
        size: 0x400000,
        crc32: 0xDD7BFD40,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0401.u10",
        size: 0x400000,
        crc32: 0xCAB6557F,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DRGW3103_4: &[RomEntry] = &[RomEntry {
    name: "pgm_b0400.u13",
    size: 0x400000,
    crc32: 0x4BB87CC0,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DRGW3103_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m0400.u1",
        size: 0x400000,
        crc32: 0x031EB9CE,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DRGW3103_6: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_DRGW3103: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_DRGW3103_0,
    },
    RomRegionDesc {
        name: "igs022",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ROMS_DRGW3103_1,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_DRGW3103_2,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_DRGW3103_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_DRGW3103_4,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_DRGW3103_5 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_DRGW3103_6 },
];
static DESC_DRGW3103: RomSetDesc = RomSetDesc {
    shortname: "drgw3103",
    parent: Some("drgw3"),
    bios: Some("pgm"),
    description: "Chuugokuryuu 3 Special (Japan, ver. 103)",
    year: "1998",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DRGW3103,
};
static ROMS_DRGW3100_0: &[RomEntry] = &[
    RomEntry {
        name: "dw3_v100_u12.u12",
        size: 0x80000,
        crc32: 0x47243906,
        offset: 0x100001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "dw3_v100_u13.u13",
        size: 0x80000,
        crc32: 0xB7CDED21,
        offset: 0x100000,
        flags: RomFlags::SKIP_1,
    },
];
static ROMS_DRGW3100_1: &[RomEntry] = &[RomEntry {
    name: "dw3_v100_u15.u15",
    size: 0x10000,
    crc32: 0x03DC4FDF,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DRGW3100_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t0400.u18",
        size: 0x400000,
        crc32: 0xB70F3357,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DRGW3100_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a0400.u9",
        size: 0x400000,
        crc32: 0xDD7BFD40,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0401.u10",
        size: 0x400000,
        crc32: 0xCAB6557F,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DRGW3100_4: &[RomEntry] = &[RomEntry {
    name: "pgm_b0400.u13",
    size: 0x400000,
    crc32: 0x4BB87CC0,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DRGW3100_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m0400.u1",
        size: 0x400000,
        crc32: 0x031EB9CE,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DRGW3100_6: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_DRGW3100: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_DRGW3100_0,
    },
    RomRegionDesc {
        name: "igs022",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ROMS_DRGW3100_1,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_DRGW3100_2,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_DRGW3100_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_DRGW3100_4,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_DRGW3100_5 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_DRGW3100_6 },
];
static DESC_DRGW3100: RomSetDesc = RomSetDesc {
    shortname: "drgw3100",
    parent: Some("drgw3"),
    bios: Some("pgm"),
    description: "Chuugokuryuu 3 Special (Japan, ver. 100)",
    year: "1998",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DRGW3100,
};
static ROMS_DWEX_0: &[RomEntry] = &[
    RomEntry {
        name: "dwex_v100.u12",
        size: 0x80000,
        crc32: 0xBC171799,
        offset: 0x100001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "dwex_v100.u13",
        size: 0x80000,
        crc32: 0x7AFE6322,
        offset: 0x100000,
        flags: RomFlags::SKIP_1,
    },
];
static ROMS_DWEX_1: &[RomEntry] = &[RomEntry {
    name: "dwiii_data_u15.u15",
    size: 0x10000,
    crc32: 0x03DC4FDF,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DWEX_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t0400.u18",
        size: 0x200000,
        crc32: 0x9ECC950D,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DWEX_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a0400.u9",
        size: 0x400000,
        crc32: 0xDD7BFD40,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0401.u10",
        size: 0x200000,
        crc32: 0xD36C06A4,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DWEX_4: &[RomEntry] = &[RomEntry {
    name: "pgm_b0400.u13",
    size: 0x400000,
    crc32: 0x4BB87CC0,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DWEX_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m0400.u1",
        size: 0x200000,
        crc32: 0x42D54FD5,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DWEX_6: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_DWEX: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x600000, fill_byte: 0x00, entries: ROMS_DWEX_0 },
    RomRegionDesc { name: "igs022", total_size: 0x10000, fill_byte: 0x00, entries: ROMS_DWEX_1 },
    RomRegionDesc { name: "igs023", total_size: 0x500000, fill_byte: 0x00, entries: ROMS_DWEX_2 },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_DWEX_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_DWEX_4,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_DWEX_5 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_DWEX_6 },
];
static DESC_DWEX: RomSetDesc = RomSetDesc {
    shortname: "dwex",
    parent: None,
    bios: Some("pgm"),
    description: "Dragon World 3 EX / Zhongguo Long 3 EX / Dungfong Zi Zyu 3 EX / Chuugokuryuu 3 EX (ver. 100)",
    year: "2000",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DWEX,
};
static ROMS_DWEX101CN_0: &[RomEntry] = &[
    RomEntry {
        name: "dwex_v101cn.u12",
        size: 0x80000,
        crc32: 0x4F951F42,
        offset: 0x100001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "dwex_v101cn.u13",
        size: 0x80000,
        crc32: 0x66172511,
        offset: 0x100000,
        flags: RomFlags::SKIP_1,
    },
];
static ROMS_DWEX101CN_1: &[RomEntry] = &[RomEntry {
    name: "dwiii_data_u15.u15",
    size: 0x10000,
    crc32: 0x03DC4FDF,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DWEX101CN_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t0400.u18",
        size: 0x200000,
        crc32: 0x9ECC950D,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DWEX101CN_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a0400.u9",
        size: 0x400000,
        crc32: 0xDD7BFD40,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0401.u10",
        size: 0x200000,
        crc32: 0xD36C06A4,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DWEX101CN_4: &[RomEntry] = &[RomEntry {
    name: "pgm_b0400.u13",
    size: 0x400000,
    crc32: 0x4BB87CC0,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DWEX101CN_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m0400.u1",
        size: 0x200000,
        crc32: 0x42D54FD5,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DWEX101CN_6: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_DWEX101CN: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_DWEX101CN_0,
    },
    RomRegionDesc {
        name: "igs022",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ROMS_DWEX101CN_1,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0x500000,
        fill_byte: 0x00,
        entries: ROMS_DWEX101CN_2,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_DWEX101CN_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_DWEX101CN_4,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_DWEX101CN_5 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_DWEX101CN_6 },
];
static DESC_DWEX101CN: RomSetDesc = RomSetDesc {
    shortname: "dwex101cn",
    parent: Some("dwex"),
    bios: Some("pgm"),
    description: "Dragon World 3 EX / Zhongguo Long 3 EX / Dungfong Zi Zyu 3 EX / Chuugokuryuu 3 EX (ver. 101CN)",
    year: "2001",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DWEX101CN,
};
static ROMS_PHOTOY2K_0: &[RomEntry] = &[RomEntry {
    name: "pgm_p0701_v105.u2",
    size: 0x200000,
    crc32: 0xFAB142E0,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_PHOTOY2K_1: &[RomEntry] = &[RomEntry {
    name: "igs027a_photoy2k_v100_china.asic",
    size: 0x4000,
    crc32: 0x1A0B68F6,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_PHOTOY2K_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t0700.u11",
        size: 0x80000,
        crc32: 0x93943B4D,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_PHOTOY2K_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a0700.u2",
        size: 0x800000,
        crc32: 0x503C855B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0701.u4",
        size: 0x800000,
        crc32: 0x845E11A8,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0702.u3",
        size: 0x80000,
        crc32: 0x42239E1B,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
];
static ROMS_PHOTOY2K_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b0700.u7",
        size: 0x800000,
        crc32: 0x8CD027F6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "photo_y2k_cg_v101_u6.u6",
        size: 0x20000,
        crc32: 0xDA02EC3E,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_PHOTOY2K_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m0700.u5",
        size: 0x80000,
        crc32: 0xACC7AFCE,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_PHOTOY2K_6: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_PHOTOY2K: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_PHOTOY2K_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_PHOTOY2K_1 },
    RomRegionDesc {
        name: "igs023",
        total_size: 0x280000,
        fill_byte: 0x00,
        entries: ROMS_PHOTOY2K_2,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_PHOTOY2K_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_PHOTOY2K_4,
    },
    RomRegionDesc { name: "ics", total_size: 0x480000, fill_byte: 0x00, entries: ROMS_PHOTOY2K_5 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_PHOTOY2K_6 },
];
static DESC_PHOTOY2K: RomSetDesc = RomSetDesc {
    shortname: "photoy2k",
    parent: None,
    bios: Some("pgm"),
    description: "Photo Y2K / Chaoji Bi Yi Bi / Dajia Lai Zhao Cha / Real and Fake (ver. 105)",
    year: "1999",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_PHOTOY2K,
};
static ROMS_PHOTOY2K104_0: &[RomEntry] = &[RomEntry {
    name: "v104.16m",
    size: 0x200000,
    crc32: 0xE051070F,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_PHOTOY2K104_1: &[RomEntry] = &[RomEntry {
    name: "igs027a_photoy2k_v100_china_alt.asic",
    size: 0x4000,
    crc32: 0x6DD7F257,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_PHOTOY2K104_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t0700.u11",
        size: 0x80000,
        crc32: 0x93943B4D,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_PHOTOY2K104_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a0700.u2",
        size: 0x800000,
        crc32: 0x503C855B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0701.u4",
        size: 0x800000,
        crc32: 0x845E11A8,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0702.u3",
        size: 0x80000,
        crc32: 0x42239E1B,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
];
static ROMS_PHOTOY2K104_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b0700.u7",
        size: 0x800000,
        crc32: 0x8CD027F6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "photo_y2k_cg_v101_u6.u6",
        size: 0x20000,
        crc32: 0xDA02EC3E,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_PHOTOY2K104_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m0700.u5",
        size: 0x80000,
        crc32: 0xACC7AFCE,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_PHOTOY2K104_6: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_PHOTOY2K104: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_PHOTOY2K104_0,
    },
    RomRegionDesc {
        name: "prot",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: ROMS_PHOTOY2K104_1,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0x280000,
        fill_byte: 0x00,
        entries: ROMS_PHOTOY2K104_2,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_PHOTOY2K104_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_PHOTOY2K104_4,
    },
    RomRegionDesc {
        name: "ics",
        total_size: 0x480000,
        fill_byte: 0x00,
        entries: ROMS_PHOTOY2K104_5,
    },
    RomRegionDesc {
        name: "bios",
        total_size: 0x20000,
        fill_byte: 0xFF,
        entries: ROMS_PHOTOY2K104_6,
    },
];
static DESC_PHOTOY2K104: RomSetDesc = RomSetDesc {
    shortname: "photoy2k104",
    parent: Some("photoy2k"),
    bios: Some("pgm"),
    description: "Photo Y2K / Chaoji Bi Yi Bi / Dajia Lai Zhao Cha / Real and Fake (ver. 104)",
    year: "1999",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_PHOTOY2K104,
};
static ROMS_PHOTOY2K103J_0: &[RomEntry] = &[
    RomEntry {
        name: "photo_y2k_v103_u4.u4",
        size: 0x80000,
        crc32: 0xC16DC699,
        offset: 0x100001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "photo_y2k_v103_u6.u6",
        size: 0x80000,
        crc32: 0x2E2671A4,
        offset: 0x100000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "photo_y2k_v103_u5.u5",
        size: 0x80000,
        crc32: 0x97839A61,
        offset: 0x200001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "photo_y2k_v103_u8.u8",
        size: 0x80000,
        crc32: 0x43AF9664,
        offset: 0x200000,
        flags: RomFlags::SKIP_1,
    },
];
static ROMS_PHOTOY2K103J_1: &[RomEntry] = &[RomEntry {
    name: "igs027a_photoy2k_v100_china.asic",
    size: 0x4000,
    crc32: 0x1A0B68F6,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_PHOTOY2K103J_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t0700.u11",
        size: 0x80000,
        crc32: 0x93943B4D,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_PHOTOY2K103J_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a0700.u2",
        size: 0x800000,
        crc32: 0x503C855B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0701.u4",
        size: 0x800000,
        crc32: 0x845E11A8,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "photo_yk2_cg_v101_u3.u3",
        size: 0x80000,
        crc32: 0x42239E1B,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
];
static ROMS_PHOTOY2K103J_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b0700.u7",
        size: 0x800000,
        crc32: 0x8CD027F6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "photo_y2k_cg_v101_u6.u6",
        size: 0x20000,
        crc32: 0xDA02EC3E,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_PHOTOY2K103J_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "photo_y2k_sp_v102_u5.u5",
        size: 0x80000,
        crc32: 0xACC7AFCE,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_PHOTOY2K103J_6: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_PHOTOY2K103J: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_PHOTOY2K103J_0,
    },
    RomRegionDesc {
        name: "prot",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: ROMS_PHOTOY2K103J_1,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0x280000,
        fill_byte: 0x00,
        entries: ROMS_PHOTOY2K103J_2,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_PHOTOY2K103J_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_PHOTOY2K103J_4,
    },
    RomRegionDesc {
        name: "ics",
        total_size: 0x480000,
        fill_byte: 0x00,
        entries: ROMS_PHOTOY2K103J_5,
    },
    RomRegionDesc {
        name: "bios",
        total_size: 0x20000,
        fill_byte: 0xFF,
        entries: ROMS_PHOTOY2K103J_6,
    },
];
static DESC_PHOTOY2K103J: RomSetDesc = RomSetDesc {
    shortname: "photoy2k103j",
    parent: Some("photoy2k"),
    bios: Some("pgm"),
    description: "Photo Y2K / Chaoji Bi Yi Bi / Dajia Lai Zhao Cha / Real and Fake (ver. 103, Japanese Board)",
    year: "1999",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_PHOTOY2K103J,
};
static ROMS_PHOTOY2K102J_0: &[RomEntry] = &[
    RomEntry {
        name: "photo_y2k_v102_u4.u4",
        size: 0x80000,
        crc32: 0xA65EDA9F,
        offset: 0x100001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "photo_y2k_v102_u6.u6",
        size: 0x80000,
        crc32: 0xB9CA5504,
        offset: 0x100000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "photo_y2k_v102_u5.u5",
        size: 0x80000,
        crc32: 0x9201621B,
        offset: 0x200001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "photo_y2k_v102_u8.u8",
        size: 0x80000,
        crc32: 0x3BE22B8F,
        offset: 0x200000,
        flags: RomFlags::SKIP_1,
    },
];
static ROMS_PHOTOY2K102J_1: &[RomEntry] = &[RomEntry {
    name: "igs027a_photoy2k_v100_china_alt.asic",
    size: 0x4000,
    crc32: 0x6DD7F257,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_PHOTOY2K102J_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t0700.u11",
        size: 0x80000,
        crc32: 0x93943B4D,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_PHOTOY2K102J_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a0700.u2",
        size: 0x800000,
        crc32: 0x503C855B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0701.u4",
        size: 0x800000,
        crc32: 0x845E11A8,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0702.u3",
        size: 0x80000,
        crc32: 0x42239E1B,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
];
static ROMS_PHOTOY2K102J_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b0700.u7",
        size: 0x800000,
        crc32: 0x8CD027F6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "photo_y2k_cg_v101_u6.u6",
        size: 0x20000,
        crc32: 0xDA02EC3E,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_PHOTOY2K102J_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "photo_y2k_sp_v102_u5.u5",
        size: 0x80000,
        crc32: 0xACC7AFCE,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_PHOTOY2K102J_6: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_PHOTOY2K102J: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_PHOTOY2K102J_0,
    },
    RomRegionDesc {
        name: "prot",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: ROMS_PHOTOY2K102J_1,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0x280000,
        fill_byte: 0x00,
        entries: ROMS_PHOTOY2K102J_2,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_PHOTOY2K102J_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_PHOTOY2K102J_4,
    },
    RomRegionDesc {
        name: "ics",
        total_size: 0x480000,
        fill_byte: 0x00,
        entries: ROMS_PHOTOY2K102J_5,
    },
    RomRegionDesc {
        name: "bios",
        total_size: 0x20000,
        fill_byte: 0xFF,
        entries: ROMS_PHOTOY2K102J_6,
    },
];
static DESC_PHOTOY2K102J: RomSetDesc = RomSetDesc {
    shortname: "photoy2k102j",
    parent: Some("photoy2k"),
    bios: Some("pgm"),
    description: "Photo Y2K / Chaoji Bi Yi Bi / Dajia Lai Zhao Cha / Real and Fake (ver. 102, Japanese Board)",
    year: "1999",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_PHOTOY2K102J,
};
static ROMS_KOVSH_0: &[RomEntry] = &[RomEntry {
    name: "pgm_p0605_v104.u1",
    size: 0x400000,
    crc32: 0x7C78E5F3,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_KOVSH_1: &[RomEntry] = &[RomEntry {
    name: "kovsh_v100_china.asic",
    size: 0x4000,
    crc32: 0x0F09A5C1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_KOVSH_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t0600.u11",
        size: 0x800000,
        crc32: 0x4ACC1AD6,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVSH_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a0600.u1",
        size: 0x800000,
        crc32: 0xD8167834,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0601.u3",
        size: 0x800000,
        crc32: 0xFF7A4373,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0602.u5",
        size: 0x800000,
        crc32: 0xE7A32959,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0613.u7",
        size: 0x400000,
        crc32: 0xEC31ABDA,
        offset: 0x1800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0604_v200.u9",
        size: 0x400000,
        crc32: 0x26B59FD3,
        offset: 0x1a00000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVSH_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b0600.u6",
        size: 0x800000,
        crc32: 0x7D3CD059,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b0601.u8",
        size: 0x400000,
        crc32: 0xA0BB1C2F,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b0602_v200.u10",
        size: 0x100000,
        crc32: 0x9DF77934,
        offset: 0xc00000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVSH_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m0600.u4",
        size: 0x400000,
        crc32: 0x3ADA4FD6,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVSH_6: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_KOVSH: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x600000, fill_byte: 0x00, entries: ROMS_KOVSH_0 },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_KOVSH_1 },
    RomRegionDesc { name: "igs023", total_size: 0xa00000, fill_byte: 0x00, entries: ROMS_KOVSH_2 },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_KOVSH_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_KOVSH_4,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_KOVSH_5 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_KOVSH_6 },
];
static DESC_KOVSH: RomSetDesc = RomSetDesc {
    shortname: "kovsh",
    parent: None,
    bios: Some("pgm"),
    description: "Knights of Valour Super Heroes / Sanguo Zhan Ji Fengyun Zaiqi / Sangoku Senki Super Heroes (ver. 104, CN)",
    year: "1999",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KOVSH,
};
static ROMS_KOVSH103_0: &[RomEntry] = &[RomEntry {
    name: "pgm_p0604_v103.u1",
    size: 0x400000,
    crc32: 0xF0B3DA82,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_KOVSH103_1: &[RomEntry] = &[RomEntry {
    name: "kovsh_v100_china.asic",
    size: 0x4000,
    crc32: 0x0F09A5C1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_KOVSH103_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t0600.u11",
        size: 0x800000,
        crc32: 0x4ACC1AD6,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVSH103_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a0600.u1",
        size: 0x800000,
        crc32: 0xD8167834,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0601.u3",
        size: 0x800000,
        crc32: 0xFF7A4373,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0602.u5",
        size: 0x800000,
        crc32: 0xE7A32959,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0613.u7",
        size: 0x400000,
        crc32: 0xEC31ABDA,
        offset: 0x1800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0604_v200.u9",
        size: 0x400000,
        crc32: 0x26B59FD3,
        offset: 0x1a00000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVSH103_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b0600.u6",
        size: 0x800000,
        crc32: 0x7D3CD059,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b0601.u8",
        size: 0x400000,
        crc32: 0xA0BB1C2F,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b0602_v200.u10",
        size: 0x100000,
        crc32: 0x9DF77934,
        offset: 0xc00000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVSH103_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m0600.u4",
        size: 0x400000,
        crc32: 0x3ADA4FD6,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVSH103_6: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_KOVSH103: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_KOVSH103_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_KOVSH103_1 },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_KOVSH103_2,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_KOVSH103_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_KOVSH103_4,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_KOVSH103_5 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_KOVSH103_6 },
];
static DESC_KOVSH103: RomSetDesc = RomSetDesc {
    shortname: "kovsh103",
    parent: Some("kovsh"),
    bios: Some("pgm"),
    description: "Knights of Valour Super Heroes / Sanguo Zhan Ji Fengyun Zaiqi / Sangoku Senki Super Heroes (ver. 103, CN)",
    year: "1999",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KOVSH103,
};
static ROMS_KOVSH102_0: &[RomEntry] = &[RomEntry {
    name: "p0600.102",
    size: 0x400000,
    crc32: 0xFDD4FB0F,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_KOVSH102_1: &[RomEntry] = &[RomEntry {
    name: "kovsh_v100_china.asic",
    size: 0x4000,
    crc32: 0x0F09A5C1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_KOVSH102_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t0600.u11",
        size: 0x800000,
        crc32: 0x4ACC1AD6,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVSH102_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a0600.u1",
        size: 0x800000,
        crc32: 0xD8167834,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0601.u3",
        size: 0x800000,
        crc32: 0xFF7A4373,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0602.u5",
        size: 0x800000,
        crc32: 0xE7A32959,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0613.u7",
        size: 0x400000,
        crc32: 0xEC31ABDA,
        offset: 0x1800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0604_v200.u9",
        size: 0x400000,
        crc32: 0x26B59FD3,
        offset: 0x1a00000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVSH102_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b0600.u6",
        size: 0x800000,
        crc32: 0x7D3CD059,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b0601.u8",
        size: 0x400000,
        crc32: 0xA0BB1C2F,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b0602_v200.u10",
        size: 0x100000,
        crc32: 0x9DF77934,
        offset: 0xc00000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVSH102_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m0600.u4",
        size: 0x400000,
        crc32: 0x3ADA4FD6,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVSH102_6: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_KOVSH102: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_KOVSH102_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_KOVSH102_1 },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_KOVSH102_2,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_KOVSH102_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_KOVSH102_4,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_KOVSH102_5 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_KOVSH102_6 },
];
static DESC_KOVSH102: RomSetDesc = RomSetDesc {
    shortname: "kovsh102",
    parent: Some("kovsh"),
    bios: Some("pgm"),
    description: "Knights of Valour Super Heroes / Sanguo Zhan Ji Fengyun Zaiqi / Sangoku Senki Super Heroes (ver. 102, CN)",
    year: "1999",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KOVSH102,
};
static ROMS_KOVSH101_0: &[RomEntry] = &[RomEntry {
    name: "p0600.101",
    size: 0x400000,
    crc32: 0x517A9BCF,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_KOVSH101_1: &[RomEntry] = &[RomEntry {
    name: "kovsh_v100_china.asic",
    size: 0x4000,
    crc32: 0x0F09A5C1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_KOVSH101_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t0600.u11",
        size: 0x800000,
        crc32: 0x4ACC1AD6,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVSH101_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a0600.u1",
        size: 0x800000,
        crc32: 0xD8167834,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0601.u3",
        size: 0x800000,
        crc32: 0xFF7A4373,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0602.u5",
        size: 0x800000,
        crc32: 0xE7A32959,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0613.u7",
        size: 0x400000,
        crc32: 0xEC31ABDA,
        offset: 0x1800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0604_v200.u9",
        size: 0x400000,
        crc32: 0x26B59FD3,
        offset: 0x1a00000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVSH101_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b0600.u6",
        size: 0x800000,
        crc32: 0x7D3CD059,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b0601.u8",
        size: 0x400000,
        crc32: 0xA0BB1C2F,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b0602_v200.u10",
        size: 0x100000,
        crc32: 0x9DF77934,
        offset: 0xc00000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVSH101_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m0600.u4",
        size: 0x400000,
        crc32: 0x3ADA4FD6,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVSH101_6: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_KOVSH101: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_KOVSH101_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_KOVSH101_1 },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_KOVSH101_2,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_KOVSH101_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_KOVSH101_4,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_KOVSH101_5 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_KOVSH101_6 },
];
static DESC_KOVSH101: RomSetDesc = RomSetDesc {
    shortname: "kovsh101",
    parent: Some("kovsh"),
    bios: Some("pgm"),
    description: "Knights of Valour Super Heroes / Sanguo Zhan Ji Fengyun Zaiqi / Sangoku Senki Super Heroes (ver. 101, CN)",
    year: "1999",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KOVSH101,
};
static ROMS_KOVSH100_0: &[RomEntry] = &[RomEntry {
    name: "kovsh-v0100-u1.bin",
    size: 0x400000,
    crc32: 0xD145C1CA,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_KOVSH100_1: &[RomEntry] = &[RomEntry {
    name: "kovsh_v100_china.asic",
    size: 0x4000,
    crc32: 0x0F09A5C1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_KOVSH100_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t0600.u11",
        size: 0x800000,
        crc32: 0x4ACC1AD6,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVSH100_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a0600.u1",
        size: 0x800000,
        crc32: 0xD8167834,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0601.u3",
        size: 0x800000,
        crc32: 0xFF7A4373,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0602.u5",
        size: 0x800000,
        crc32: 0xE7A32959,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0613.u7",
        size: 0x400000,
        crc32: 0xEC31ABDA,
        offset: 0x1800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0604_v200.u9",
        size: 0x400000,
        crc32: 0x26B59FD3,
        offset: 0x1a00000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVSH100_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b0600.u6",
        size: 0x800000,
        crc32: 0x7D3CD059,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b0601.u8",
        size: 0x400000,
        crc32: 0xA0BB1C2F,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b0602_v200.u10",
        size: 0x100000,
        crc32: 0x9DF77934,
        offset: 0xc00000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVSH100_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m0600.u4",
        size: 0x400000,
        crc32: 0x3ADA4FD6,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVSH100_6: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_KOVSH100: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_KOVSH100_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_KOVSH100_1 },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_KOVSH100_2,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_KOVSH100_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_KOVSH100_4,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_KOVSH100_5 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_KOVSH100_6 },
];
static DESC_KOVSH100: RomSetDesc = RomSetDesc {
    shortname: "kovsh100",
    parent: Some("kovsh"),
    bios: Some("pgm"),
    description: "Knights of Valour Super Heroes / Sanguo Zhan Ji Fengyun Zaiqi / Sangoku Senki Super Heroes (ver. 100, CN)",
    year: "1999",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KOVSH100,
};
static ROMS_KOVQHSGS_0: &[RomEntry] = &[RomEntry {
    name: "qhsg_c51.rom",
    size: 0x400000,
    crc32: 0xE5CBAC85,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_KOVQHSGS_1: &[RomEntry] = &[RomEntry {
    name: "qhsg_prot.c51",
    size: 0x4000,
    crc32: 0x0F09A5C1,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP,
}];
static ROMS_KOVQHSGS_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "lsqh2_t01.rom",
        size: 0x800000,
        crc32: 0xD498D97F,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVQHSGS_3: &[RomEntry] = &[
    RomEntry {
        name: "lsqh2_a01.rom",
        size: 0x1000000,
        crc32: 0x25AE3EFD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lsqh2_a23.rom",
        size: 0x1000000,
        crc32: 0x7A779112,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lsqh2_a45.rom",
        size: 0x1000000,
        crc32: 0x5D7DE052,
        offset: 0x2000000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVQHSGS_4: &[RomEntry] = &[RomEntry {
    name: "lsqh2_b01.rom",
    size: 0x1000000,
    crc32: 0xDF7CA696,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_KOVQHSGS_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "lsqh2_m01.rom",
        size: 0x1000000,
        crc32: 0x01AF1B65,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVQHSGS_6: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_KOVQHSGS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_KOVQHSGS_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_KOVQHSGS_1 },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_KOVQHSGS_2,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x4000000,
        fill_byte: 0x00,
        entries: ROMS_KOVQHSGS_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_KOVQHSGS_4,
    },
    RomRegionDesc { name: "ics", total_size: 0x1400000, fill_byte: 0x00, entries: ROMS_KOVQHSGS_5 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_KOVQHSGS_6 },
];
static DESC_KOVQHSGS: RomSetDesc = RomSetDesc {
    shortname: "kovqhsgs",
    parent: Some("kovsh"),
    bios: Some("pgm"),
    description: "Quanhuang Sanguo Tebie Ban (bootleg of Knights of Valour Super Heroes, V303CN, Nov 21 2008 19:03:49)",
    year: "2008",
    manufacturer: "bootleg (WDF)",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KOVQHSGS,
};
static ROMS_KOV2_0: &[RomEntry] = &[RomEntry {
    name: "v107_u18.u18",
    size: 0x400000,
    crc32: 0x661A5B2C,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_KOV2_1: &[RomEntry] = &[RomEntry {
    name: "kov2_v100_hongkong.asic",
    size: 0x4000,
    crc32: 0xE0D7679F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_KOV2_2: &[RomEntry] = &[RomEntry {
    name: "v102_u19.u19",
    size: 0x200000,
    crc32: 0x462E2980,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_KOV2_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t1200.u27",
        size: 0x800000,
        crc32: 0xD7E26609,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV2_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a1200.u1",
        size: 0x800000,
        crc32: 0xCEEB81D8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1201.u4",
        size: 0x800000,
        crc32: 0x21063CA7,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1202.u6",
        size: 0x800000,
        crc32: 0x4BB92FAE,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1203.u8",
        size: 0x800000,
        crc32: 0xE73CB627,
        offset: 0x1800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1204.u10",
        size: 0x200000,
        crc32: 0x14B4B5BB,
        offset: 0x2000000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV2_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b1200.u5",
        size: 0x800000,
        crc32: 0xBED7D994,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b1201.u7",
        size: 0x800000,
        crc32: 0xF251EB57,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV2_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m1200.u3",
        size: 0x800000,
        crc32: 0xB0D88720,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV2_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_KOV2: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x600000, fill_byte: 0x00, entries: ROMS_KOV2_0 },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_KOV2_1 },
    RomRegionDesc { name: "user1", total_size: 0x400000, fill_byte: 0x00, entries: ROMS_KOV2_2 },
    RomRegionDesc { name: "igs023", total_size: 0xa00000, fill_byte: 0x00, entries: ROMS_KOV2_3 },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x4000000,
        fill_byte: 0x00,
        entries: ROMS_KOV2_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_KOV2_5,
    },
    RomRegionDesc { name: "ics", total_size: 0x1000000, fill_byte: 0x00, entries: ROMS_KOV2_6 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_KOV2_7 },
];
static DESC_KOV2: RomSetDesc = RomSetDesc {
    shortname: "kov2",
    parent: None,
    bios: Some("pgm"),
    description: "Knights of Valour 2 / Sanguo Zhan Ji 2 / Sangoku Senki 2 (ver. 107, 102, 100HK)",
    year: "2000",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KOV2,
};
static ROMS_KOV2106_0: &[RomEntry] = &[RomEntry {
    name: "v106_u18.u18",
    size: 0x400000,
    crc32: 0x40051AD9,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_KOV2106_1: &[RomEntry] = &[RomEntry {
    name: "kov2_v100_hongkong.asic",
    size: 0x4000,
    crc32: 0xE0D7679F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_KOV2106_2: &[RomEntry] = &[RomEntry {
    name: "v102_u19.u19",
    size: 0x200000,
    crc32: 0x462E2980,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_KOV2106_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t1200.u27",
        size: 0x800000,
        crc32: 0xD7E26609,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV2106_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a1200.u1",
        size: 0x800000,
        crc32: 0xCEEB81D8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1201.u4",
        size: 0x800000,
        crc32: 0x21063CA7,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1202.u6",
        size: 0x800000,
        crc32: 0x4BB92FAE,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1203.u8",
        size: 0x800000,
        crc32: 0xE73CB627,
        offset: 0x1800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1204.u10",
        size: 0x200000,
        crc32: 0x14B4B5BB,
        offset: 0x2000000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV2106_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b1200.u5",
        size: 0x800000,
        crc32: 0xBED7D994,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b1201.u7",
        size: 0x800000,
        crc32: 0xF251EB57,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV2106_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m1200.u3",
        size: 0x800000,
        crc32: 0xB0D88720,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV2106_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_KOV2106: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_KOV2106_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_KOV2106_1 },
    RomRegionDesc { name: "user1", total_size: 0x400000, fill_byte: 0x00, entries: ROMS_KOV2106_2 },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_KOV2106_3,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x4000000,
        fill_byte: 0x00,
        entries: ROMS_KOV2106_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_KOV2106_5,
    },
    RomRegionDesc { name: "ics", total_size: 0x1000000, fill_byte: 0x00, entries: ROMS_KOV2106_6 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_KOV2106_7 },
];
static DESC_KOV2106: RomSetDesc = RomSetDesc {
    shortname: "kov2106",
    parent: Some("kov2"),
    bios: Some("pgm"),
    description: "Knights of Valour 2 / Sanguo Zhan Ji 2 / Sangoku Senki 2 (ver. 106, 102, 100HK)",
    year: "2000",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KOV2106,
};
static ROMS_KOV2104_0: &[RomEntry] = &[RomEntry {
    name: "v104_u18.u18",
    size: 0x400000,
    crc32: 0x0FDB050B,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_KOV2104_1: &[RomEntry] = &[RomEntry {
    name: "kov2_v100_hongkong.asic",
    size: 0x4000,
    crc32: 0xE0D7679F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_KOV2104_2: &[RomEntry] = &[RomEntry {
    name: "v102_u19.u19",
    size: 0x200000,
    crc32: 0x462E2980,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_KOV2104_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t1200.u27",
        size: 0x800000,
        crc32: 0xD7E26609,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV2104_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a1200.u1",
        size: 0x800000,
        crc32: 0xCEEB81D8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1201.u4",
        size: 0x800000,
        crc32: 0x21063CA7,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1202.u6",
        size: 0x800000,
        crc32: 0x4BB92FAE,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1203.u8",
        size: 0x800000,
        crc32: 0xE73CB627,
        offset: 0x1800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1204.u10",
        size: 0x200000,
        crc32: 0x14B4B5BB,
        offset: 0x2000000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV2104_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b1200.u5",
        size: 0x800000,
        crc32: 0xBED7D994,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b1201.u7",
        size: 0x800000,
        crc32: 0xF251EB57,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV2104_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m1200.u3",
        size: 0x800000,
        crc32: 0xB0D88720,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV2104_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_KOV2104: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_KOV2104_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_KOV2104_1 },
    RomRegionDesc { name: "user1", total_size: 0x400000, fill_byte: 0x00, entries: ROMS_KOV2104_2 },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_KOV2104_3,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x4000000,
        fill_byte: 0x00,
        entries: ROMS_KOV2104_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_KOV2104_5,
    },
    RomRegionDesc { name: "ics", total_size: 0x1000000, fill_byte: 0x00, entries: ROMS_KOV2104_6 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_KOV2104_7 },
];
static DESC_KOV2104: RomSetDesc = RomSetDesc {
    shortname: "kov2104",
    parent: Some("kov2"),
    bios: Some("pgm"),
    description: "Knights of Valour 2 / Sanguo Zhan Ji 2 / Sangoku Senki 2 (ver. 104, 102, 100HK)",
    year: "2000",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KOV2104,
};
static ROMS_KOV2103_0: &[RomEntry] = &[RomEntry {
    name: "v103_u18.u18",
    size: 0x400000,
    crc32: 0x98C32F76,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_KOV2103_1: &[RomEntry] = &[RomEntry {
    name: "kov2_v100_hongkong.asic",
    size: 0x4000,
    crc32: 0xE0D7679F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_KOV2103_2: &[RomEntry] = &[RomEntry {
    name: "v101_u19.u19",
    size: 0x200000,
    crc32: 0x8C35F2FE,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_KOV2103_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t1200.u27",
        size: 0x800000,
        crc32: 0xD7E26609,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV2103_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a1200.u1",
        size: 0x800000,
        crc32: 0xCEEB81D8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1201.u4",
        size: 0x800000,
        crc32: 0x21063CA7,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1202.u6",
        size: 0x800000,
        crc32: 0x4BB92FAE,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1203.u8",
        size: 0x800000,
        crc32: 0xE73CB627,
        offset: 0x1800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1204.u10",
        size: 0x200000,
        crc32: 0x14B4B5BB,
        offset: 0x2000000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV2103_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b1200.u5",
        size: 0x800000,
        crc32: 0xBED7D994,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b1201.u7",
        size: 0x800000,
        crc32: 0xF251EB57,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV2103_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m1200.u3",
        size: 0x800000,
        crc32: 0xB0D88720,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV2103_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_KOV2103: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_KOV2103_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_KOV2103_1 },
    RomRegionDesc { name: "user1", total_size: 0x400000, fill_byte: 0x00, entries: ROMS_KOV2103_2 },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_KOV2103_3,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x4000000,
        fill_byte: 0x00,
        entries: ROMS_KOV2103_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_KOV2103_5,
    },
    RomRegionDesc { name: "ics", total_size: 0x1000000, fill_byte: 0x00, entries: ROMS_KOV2103_6 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_KOV2103_7 },
];
static DESC_KOV2103: RomSetDesc = RomSetDesc {
    shortname: "kov2103",
    parent: Some("kov2"),
    bios: Some("pgm"),
    description: "Knights of Valour 2 / Sanguo Zhan Ji 2 / Sangoku Senki 2 (ver. 103, 101, 100HK)",
    year: "2000",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KOV2103,
};
static ROMS_KOV21022_0: &[RomEntry] = &[RomEntry {
    name: "v102_u18.u18",
    size: 0x400000,
    crc32: 0xA2489C37,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_KOV21022_1: &[RomEntry] = &[RomEntry {
    name: "kov2_v100_hongkong.asic",
    size: 0x4000,
    crc32: 0xE0D7679F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_KOV21022_2: &[RomEntry] = &[RomEntry {
    name: "v102_u19.u19",
    size: 0x200000,
    crc32: 0x462E2980,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_KOV21022_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t1200.u27",
        size: 0x800000,
        crc32: 0xD7E26609,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV21022_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a1200.u1",
        size: 0x800000,
        crc32: 0xCEEB81D8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1201.u4",
        size: 0x800000,
        crc32: 0x21063CA7,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1202.u6",
        size: 0x800000,
        crc32: 0x4BB92FAE,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1203.u8",
        size: 0x800000,
        crc32: 0xE73CB627,
        offset: 0x1800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1204.u10",
        size: 0x200000,
        crc32: 0x14B4B5BB,
        offset: 0x2000000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV21022_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b1200.u5",
        size: 0x800000,
        crc32: 0xBED7D994,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b1201.u7",
        size: 0x800000,
        crc32: 0xF251EB57,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV21022_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m1200.u3",
        size: 0x800000,
        crc32: 0xB0D88720,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV21022_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_KOV21022: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_KOV21022_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_KOV21022_1 },
    RomRegionDesc {
        name: "user1",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROMS_KOV21022_2,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_KOV21022_3,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x4000000,
        fill_byte: 0x00,
        entries: ROMS_KOV21022_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_KOV21022_5,
    },
    RomRegionDesc { name: "ics", total_size: 0x1000000, fill_byte: 0x00, entries: ROMS_KOV21022_6 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_KOV21022_7 },
];
static DESC_KOV21022: RomSetDesc = RomSetDesc {
    shortname: "kov21022",
    parent: Some("kov2"),
    bios: Some("pgm"),
    description: "Knights of Valour 2 / Sanguo Zhan Ji 2 / Sangoku Senki 2 (ver. 102, 102, 100HK)",
    year: "2000",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KOV21022,
};
static ROMS_KOV2102_0: &[RomEntry] = &[RomEntry {
    name: "v102_u18.u18",
    size: 0x400000,
    crc32: 0xA2489C37,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_KOV2102_1: &[RomEntry] = &[RomEntry {
    name: "kov2_v100_hongkong.asic",
    size: 0x4000,
    crc32: 0xE0D7679F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_KOV2102_2: &[RomEntry] = &[RomEntry {
    name: "v101_u19.u19",
    size: 0x200000,
    crc32: 0x8C35F2FE,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_KOV2102_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t1200.u27",
        size: 0x800000,
        crc32: 0xD7E26609,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV2102_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a1200.u1",
        size: 0x800000,
        crc32: 0xCEEB81D8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1201.u4",
        size: 0x800000,
        crc32: 0x21063CA7,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1202.u6",
        size: 0x800000,
        crc32: 0x4BB92FAE,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1203.u8",
        size: 0x800000,
        crc32: 0xE73CB627,
        offset: 0x1800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1204.u10",
        size: 0x200000,
        crc32: 0x14B4B5BB,
        offset: 0x2000000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV2102_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b1200.u5",
        size: 0x800000,
        crc32: 0xBED7D994,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b1201.u7",
        size: 0x800000,
        crc32: 0xF251EB57,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV2102_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m1200.u3",
        size: 0x800000,
        crc32: 0xB0D88720,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV2102_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_KOV2102: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_KOV2102_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_KOV2102_1 },
    RomRegionDesc { name: "user1", total_size: 0x400000, fill_byte: 0x00, entries: ROMS_KOV2102_2 },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_KOV2102_3,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x4000000,
        fill_byte: 0x00,
        entries: ROMS_KOV2102_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_KOV2102_5,
    },
    RomRegionDesc { name: "ics", total_size: 0x1000000, fill_byte: 0x00, entries: ROMS_KOV2102_6 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_KOV2102_7 },
];
static DESC_KOV2102: RomSetDesc = RomSetDesc {
    shortname: "kov2102",
    parent: Some("kov2"),
    bios: Some("pgm"),
    description: "Knights of Valour 2 / Sanguo Zhan Ji 2 / Sangoku Senki 2 (ver. 102, 101, 100HK)",
    year: "2000",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KOV2102,
};
static ROMS_KOV2101_0: &[RomEntry] = &[RomEntry {
    name: "v101_u18.u18",
    size: 0x400000,
    crc32: 0xC9926F35,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_KOV2101_1: &[RomEntry] = &[RomEntry {
    name: "kov2_v100_hongkong.asic",
    size: 0x4000,
    crc32: 0xE0D7679F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_KOV2101_2: &[RomEntry] = &[RomEntry {
    name: "v101_u19.u19",
    size: 0x200000,
    crc32: 0x8C35F2FE,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_KOV2101_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t1200.u27",
        size: 0x800000,
        crc32: 0xD7E26609,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV2101_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a1200.u1",
        size: 0x800000,
        crc32: 0xCEEB81D8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1201.u4",
        size: 0x800000,
        crc32: 0x21063CA7,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1202.u6",
        size: 0x800000,
        crc32: 0x4BB92FAE,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1203.u8",
        size: 0x800000,
        crc32: 0xE73CB627,
        offset: 0x1800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1204.u10",
        size: 0x200000,
        crc32: 0x14B4B5BB,
        offset: 0x2000000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV2101_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b1200.u5",
        size: 0x800000,
        crc32: 0xBED7D994,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b1201.u7",
        size: 0x800000,
        crc32: 0xF251EB57,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV2101_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m1200.u3",
        size: 0x800000,
        crc32: 0xB0D88720,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV2101_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_KOV2101: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_KOV2101_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_KOV2101_1 },
    RomRegionDesc { name: "user1", total_size: 0x400000, fill_byte: 0x00, entries: ROMS_KOV2101_2 },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_KOV2101_3,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x4000000,
        fill_byte: 0x00,
        entries: ROMS_KOV2101_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_KOV2101_5,
    },
    RomRegionDesc { name: "ics", total_size: 0x1000000, fill_byte: 0x00, entries: ROMS_KOV2101_6 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_KOV2101_7 },
];
static DESC_KOV2101: RomSetDesc = RomSetDesc {
    shortname: "kov2101",
    parent: Some("kov2"),
    bios: Some("pgm"),
    description: "Knights of Valour 2 / Sanguo Zhan Ji 2 / Sangoku Senki 2 (ver. 101, 101, 100HK)",
    year: "2000",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KOV2101,
};
static ROMS_KOV2100_0: &[RomEntry] = &[RomEntry {
    name: "v100_u18.u18",
    size: 0x400000,
    crc32: 0x86205879,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_KOV2100_1: &[RomEntry] = &[RomEntry {
    name: "kov2_v100_hongkong.asic",
    size: 0x4000,
    crc32: 0xE0D7679F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_KOV2100_2: &[RomEntry] = &[RomEntry {
    name: "v100_u19.u19",
    size: 0x200000,
    crc32: 0xEDD59922,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_KOV2100_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t1200.u27",
        size: 0x800000,
        crc32: 0xD7E26609,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV2100_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a1200.u1",
        size: 0x800000,
        crc32: 0xCEEB81D8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1201.u4",
        size: 0x800000,
        crc32: 0x21063CA7,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1202.u6",
        size: 0x800000,
        crc32: 0x4BB92FAE,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1203.u8",
        size: 0x800000,
        crc32: 0xE73CB627,
        offset: 0x1800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1204.u10",
        size: 0x200000,
        crc32: 0x14B4B5BB,
        offset: 0x2000000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV2100_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b1200.u5",
        size: 0x800000,
        crc32: 0xBED7D994,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b1201.u7",
        size: 0x800000,
        crc32: 0xF251EB57,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV2100_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m1200.u3",
        size: 0x800000,
        crc32: 0xB0D88720,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV2100_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_KOV2100: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_KOV2100_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_KOV2100_1 },
    RomRegionDesc { name: "user1", total_size: 0x400000, fill_byte: 0x00, entries: ROMS_KOV2100_2 },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_KOV2100_3,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x4000000,
        fill_byte: 0x00,
        entries: ROMS_KOV2100_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_KOV2100_5,
    },
    RomRegionDesc { name: "ics", total_size: 0x1000000, fill_byte: 0x00, entries: ROMS_KOV2100_6 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_KOV2100_7 },
];
static DESC_KOV2100: RomSetDesc = RomSetDesc {
    shortname: "kov2100",
    parent: Some("kov2"),
    bios: Some("pgm"),
    description: "Knights of Valour 2 / Sanguo Zhan Ji 2 / Sangoku Senki 2 (ver. 100, 100, 100HK)",
    year: "2000",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KOV2100,
};
static ROMS_KOV2P_0: &[RomEntry] = &[RomEntry {
    name: "v205_32m.u8",
    size: 0x400000,
    crc32: 0x3A2CC0DE,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_KOV2P_1: &[RomEntry] = &[RomEntry {
    name: "kov2p_igs027a_china.bin",
    size: 0x4000,
    crc32: 0x19A0BD95,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_KOV2P_2: &[RomEntry] = &[RomEntry {
    name: "v200_16m.u23",
    size: 0x200000,
    crc32: 0x16A0C11F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_KOV2P_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t1200.u21",
        size: 0x800000,
        crc32: 0xD7E26609,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV2P_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a1200.u1",
        size: 0x800000,
        crc32: 0xCEEB81D8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1201.u4",
        size: 0x800000,
        crc32: 0x21063CA7,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1202.u6",
        size: 0x800000,
        crc32: 0x4BB92FAE,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1203.u8",
        size: 0x800000,
        crc32: 0xE73CB627,
        offset: 0x1800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1204.u10",
        size: 0x200000,
        crc32: 0x14B4B5BB,
        offset: 0x2000000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV2P_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b1200.u5",
        size: 0x800000,
        crc32: 0xBED7D994,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b1201.u7",
        size: 0x800000,
        crc32: 0xF251EB57,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV2P_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m1200.u3",
        size: 0x800000,
        crc32: 0xB0D88720,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV2P_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_KOV2P: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x600000, fill_byte: 0x00, entries: ROMS_KOV2P_0 },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_KOV2P_1 },
    RomRegionDesc { name: "user1", total_size: 0x400000, fill_byte: 0x00, entries: ROMS_KOV2P_2 },
    RomRegionDesc { name: "igs023", total_size: 0xa00000, fill_byte: 0x00, entries: ROMS_KOV2P_3 },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x4000000,
        fill_byte: 0x00,
        entries: ROMS_KOV2P_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_KOV2P_5,
    },
    RomRegionDesc { name: "ics", total_size: 0x1000000, fill_byte: 0x00, entries: ROMS_KOV2P_6 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_KOV2P_7 },
];
static DESC_KOV2P: RomSetDesc = RomSetDesc {
    shortname: "kov2p",
    parent: None,
    bios: Some("pgm"),
    description: "Knights of Valour 2 Plus - Nine Dragons / Sanguo Zhan Ji 2 Qunxiong Zhengba / Sanguo Zhan Ji 2 Feilong Zai Tian / Sangoku Senki Busyou Souha (ver. M205XX, 200, 100CN)",
    year: "2001",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KOV2P,
};
static ROMS_KOV2P204_0: &[RomEntry] = &[RomEntry {
    name: "v204_32m.u8",
    size: 0x400000,
    crc32: 0x583E0650,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_KOV2P204_1: &[RomEntry] = &[RomEntry {
    name: "kov2p_igs027a_china.bin",
    size: 0x4000,
    crc32: 0x19A0BD95,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_KOV2P204_2: &[RomEntry] = &[RomEntry {
    name: "v200_16m.u23",
    size: 0x200000,
    crc32: 0x16A0C11F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_KOV2P204_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t1200.u21",
        size: 0x800000,
        crc32: 0xD7E26609,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV2P204_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a1200.u1",
        size: 0x800000,
        crc32: 0xCEEB81D8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1201.u4",
        size: 0x800000,
        crc32: 0x21063CA7,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1202.u6",
        size: 0x800000,
        crc32: 0x4BB92FAE,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1203.u8",
        size: 0x800000,
        crc32: 0xE73CB627,
        offset: 0x1800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1204.u10",
        size: 0x200000,
        crc32: 0x14B4B5BB,
        offset: 0x2000000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV2P204_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b1200.u5",
        size: 0x800000,
        crc32: 0xBED7D994,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b1201.u7",
        size: 0x800000,
        crc32: 0xF251EB57,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV2P204_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m1200.u3",
        size: 0x800000,
        crc32: 0xB0D88720,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV2P204_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_KOV2P204: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_KOV2P204_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_KOV2P204_1 },
    RomRegionDesc {
        name: "user1",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROMS_KOV2P204_2,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_KOV2P204_3,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x4000000,
        fill_byte: 0x00,
        entries: ROMS_KOV2P204_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_KOV2P204_5,
    },
    RomRegionDesc { name: "ics", total_size: 0x1000000, fill_byte: 0x00, entries: ROMS_KOV2P204_6 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_KOV2P204_7 },
];
static DESC_KOV2P204: RomSetDesc = RomSetDesc {
    shortname: "kov2p204",
    parent: Some("kov2p"),
    bios: Some("pgm"),
    description: "Knights of Valour 2 Plus - Nine Dragons / Sanguo Zhan Ji 2 Qunxiong Zhengba / Sanguo Zhan Ji 2 Feilong Zai Tian / Sangoku Senki Busyou Souha (ver. M204XX, 200, 100CN)",
    year: "2001",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KOV2P204,
};
static ROMS_KOV2P203_0: &[RomEntry] = &[RomEntry {
    name: "v203_32m.u8",
    size: 0x400000,
    crc32: 0x11416886,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_KOV2P203_1: &[RomEntry] = &[RomEntry {
    name: "kov2p_igs027a_china.bin",
    size: 0x4000,
    crc32: 0x19A0BD95,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_KOV2P203_2: &[RomEntry] = &[RomEntry {
    name: "v200_16m.u23",
    size: 0x200000,
    crc32: 0x16A0C11F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_KOV2P203_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t1200.u21",
        size: 0x800000,
        crc32: 0xD7E26609,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV2P203_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a1200.u1",
        size: 0x800000,
        crc32: 0xCEEB81D8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1201.u4",
        size: 0x800000,
        crc32: 0x21063CA7,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1202.u6",
        size: 0x800000,
        crc32: 0x4BB92FAE,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1203.u8",
        size: 0x800000,
        crc32: 0xE73CB627,
        offset: 0x1800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1204.u10",
        size: 0x200000,
        crc32: 0x14B4B5BB,
        offset: 0x2000000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV2P203_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b1200.u5",
        size: 0x800000,
        crc32: 0xBED7D994,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b1201.u7",
        size: 0x800000,
        crc32: 0xF251EB57,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV2P203_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m1200.u3",
        size: 0x800000,
        crc32: 0xB0D88720,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV2P203_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_KOV2P203: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_KOV2P203_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_KOV2P203_1 },
    RomRegionDesc {
        name: "user1",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROMS_KOV2P203_2,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_KOV2P203_3,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x4000000,
        fill_byte: 0x00,
        entries: ROMS_KOV2P203_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_KOV2P203_5,
    },
    RomRegionDesc { name: "ics", total_size: 0x1000000, fill_byte: 0x00, entries: ROMS_KOV2P203_6 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_KOV2P203_7 },
];
static DESC_KOV2P203: RomSetDesc = RomSetDesc {
    shortname: "kov2p203",
    parent: Some("kov2p"),
    bios: Some("pgm"),
    description: "Knights of Valour 2 Plus - Nine Dragons / Sanguo Zhan Ji 2 Qunxiong Zhengba / Sanguo Zhan Ji 2 Feilong Zai Tian / Sangoku Senki Busyou Souha (ver. M203XX, 200, 100CN)",
    year: "2001",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KOV2P203,
};
static ROMS_KOV2P202_0: &[RomEntry] = &[RomEntry {
    name: "v202_32m.u8",
    size: 0x400000,
    crc32: 0xE9B5AA0C,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_KOV2P202_1: &[RomEntry] = &[RomEntry {
    name: "kov2p_igs027a_china.bin",
    size: 0x4000,
    crc32: 0x19A0BD95,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_KOV2P202_2: &[RomEntry] = &[RomEntry {
    name: "v200_16m.u23",
    size: 0x200000,
    crc32: 0x16A0C11F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_KOV2P202_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t1200.u21",
        size: 0x800000,
        crc32: 0xD7E26609,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV2P202_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a1200.u1",
        size: 0x800000,
        crc32: 0xCEEB81D8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1201.u4",
        size: 0x800000,
        crc32: 0x21063CA7,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1202.u6",
        size: 0x800000,
        crc32: 0x4BB92FAE,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1203.u8",
        size: 0x800000,
        crc32: 0xE73CB627,
        offset: 0x1800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1204.u10",
        size: 0x200000,
        crc32: 0x14B4B5BB,
        offset: 0x2000000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV2P202_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b1200.u5",
        size: 0x800000,
        crc32: 0xBED7D994,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b1201.u7",
        size: 0x800000,
        crc32: 0xF251EB57,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV2P202_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m1200.u3",
        size: 0x800000,
        crc32: 0xB0D88720,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV2P202_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_KOV2P202: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_KOV2P202_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_KOV2P202_1 },
    RomRegionDesc {
        name: "user1",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROMS_KOV2P202_2,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_KOV2P202_3,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x4000000,
        fill_byte: 0x00,
        entries: ROMS_KOV2P202_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_KOV2P202_5,
    },
    RomRegionDesc { name: "ics", total_size: 0x1000000, fill_byte: 0x00, entries: ROMS_KOV2P202_6 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_KOV2P202_7 },
];
static DESC_KOV2P202: RomSetDesc = RomSetDesc {
    shortname: "kov2p202",
    parent: Some("kov2p"),
    bios: Some("pgm"),
    description: "Knights of Valour 2 Plus - Nine Dragons / Sanguo Zhan Ji 2 Qunxiong Zhengba / Sanguo Zhan Ji 2 Feilong Zai Tian / Sangoku Senki Busyou Souha (ver. M202XX, 200, 100CN)",
    year: "2001",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KOV2P202,
};
static ROMS_KOV2P200_0: &[RomEntry] = &[RomEntry {
    name: "v200_32m.u8",
    size: 0x400000,
    crc32: 0x9A09FD61,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_KOV2P200_1: &[RomEntry] = &[RomEntry {
    name: "kov2p_igs027a_china.bin",
    size: 0x4000,
    crc32: 0x19A0BD95,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_KOV2P200_2: &[RomEntry] = &[RomEntry {
    name: "v200_16m.u23",
    size: 0x200000,
    crc32: 0x16A0C11F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_KOV2P200_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t1200.u21",
        size: 0x800000,
        crc32: 0xD7E26609,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV2P200_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a1200.u1",
        size: 0x800000,
        crc32: 0xCEEB81D8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1201.u4",
        size: 0x800000,
        crc32: 0x21063CA7,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1202.u6",
        size: 0x800000,
        crc32: 0x4BB92FAE,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1203.u8",
        size: 0x800000,
        crc32: 0xE73CB627,
        offset: 0x1800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1204.u10",
        size: 0x200000,
        crc32: 0x14B4B5BB,
        offset: 0x2000000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV2P200_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b1200.u5",
        size: 0x800000,
        crc32: 0xBED7D994,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b1201.u7",
        size: 0x800000,
        crc32: 0xF251EB57,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV2P200_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m1200.u3",
        size: 0x800000,
        crc32: 0xB0D88720,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV2P200_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_KOV2P200: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_KOV2P200_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_KOV2P200_1 },
    RomRegionDesc {
        name: "user1",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROMS_KOV2P200_2,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_KOV2P200_3,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x4000000,
        fill_byte: 0x00,
        entries: ROMS_KOV2P200_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_KOV2P200_5,
    },
    RomRegionDesc { name: "ics", total_size: 0x1000000, fill_byte: 0x00, entries: ROMS_KOV2P200_6 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_KOV2P200_7 },
];
static DESC_KOV2P200: RomSetDesc = RomSetDesc {
    shortname: "kov2p200",
    parent: Some("kov2p"),
    bios: Some("pgm"),
    description: "Knights of Valour 2 Plus - Nine Dragons / Sanguo Zhan Ji 2 Qunxiong Zhengba / Sanguo Zhan Ji 2 Feilong Zai Tian / Sangoku Senki Busyou Souha (ver. M200XX, 200, 100CN)",
    year: "2001",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KOV2P200,
};
static ROMS_MARTMAST_0: &[RomEntry] = &[RomEntry {
    name: "v104_32m.u9",
    size: 0x400000,
    crc32: 0xCFD9DFF4,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_MARTMAST_1: &[RomEntry] = &[RomEntry {
    name: "martial_masters_v102_usa.asic",
    size: 0x4000,
    crc32: 0xA6C0828C,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_MARTMAST_2: &[RomEntry] = &[RomEntry {
    name: "v102_16m.u10",
    size: 0x200000,
    crc32: 0x18B745E6,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_MARTMAST_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t1000.u3",
        size: 0x800000,
        crc32: 0xBBF879B5,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_MARTMAST_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a1000.u3",
        size: 0x800000,
        crc32: 0x43577AC8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1001.u4",
        size: 0x800000,
        crc32: 0xFE7A476F,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1002.u6",
        size: 0x800000,
        crc32: 0x62E33D38,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1003.u8",
        size: 0x800000,
        crc32: 0xB2C4945A,
        offset: 0x1800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1004.u10",
        size: 0x400000,
        crc32: 0x9FD3F5FD,
        offset: 0x2000000,
        flags: RomFlags::NONE,
    },
];
static ROMS_MARTMAST_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b1000.u9",
        size: 0x800000,
        crc32: 0xC5961F6F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b1001.u11",
        size: 0x800000,
        crc32: 0x0B7E1C06,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_MARTMAST_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m1000.u5",
        size: 0x800000,
        crc32: 0xED407AE8,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_m1001.u7",
        size: 0x400000,
        crc32: 0x662D2D48,
        offset: 0xc00000,
        flags: RomFlags::NONE,
    },
];
static ROMS_MARTMAST_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_MARTMAST: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_MARTMAST_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_MARTMAST_1 },
    RomRegionDesc {
        name: "user1",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROMS_MARTMAST_2,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_MARTMAST_3,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x4000000,
        fill_byte: 0x00,
        entries: ROMS_MARTMAST_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_MARTMAST_5,
    },
    RomRegionDesc { name: "ics", total_size: 0x1000000, fill_byte: 0x00, entries: ROMS_MARTMAST_6 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_MARTMAST_7 },
];
static DESC_MARTMAST: RomSetDesc = RomSetDesc {
    shortname: "martmast",
    parent: None,
    bios: Some("pgm"),
    description: "Martial Masters / Xing Yi Quan (ver. 104, 102, 102US)",
    year: "2001",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_MARTMAST,
};
static ROMS_MARTMAST104C_0: &[RomEntry] = &[RomEntry {
    name: "v104_32m.u9",
    size: 0x400000,
    crc32: 0xCFD9DFF4,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_MARTMAST104C_1: &[RomEntry] = &[RomEntry {
    name: "martial_masters_v101_cn.asic",
    size: 0x4000,
    crc32: 0xB3E25B7D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_MARTMAST104C_2: &[RomEntry] = &[RomEntry {
    name: "v102_16m.u10",
    size: 0x200000,
    crc32: 0x18B745E6,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_MARTMAST104C_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t1000.u3",
        size: 0x800000,
        crc32: 0xBBF879B5,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_MARTMAST104C_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a1000.u3",
        size: 0x800000,
        crc32: 0x43577AC8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1001.u4",
        size: 0x800000,
        crc32: 0xFE7A476F,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1002.u6",
        size: 0x800000,
        crc32: 0x62E33D38,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1003.u8",
        size: 0x800000,
        crc32: 0xB2C4945A,
        offset: 0x1800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1004.u10",
        size: 0x400000,
        crc32: 0x9FD3F5FD,
        offset: 0x2000000,
        flags: RomFlags::NONE,
    },
];
static ROMS_MARTMAST104C_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b1000.u9",
        size: 0x800000,
        crc32: 0xC5961F6F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b1001.u11",
        size: 0x800000,
        crc32: 0x0B7E1C06,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_MARTMAST104C_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m1000.u5",
        size: 0x800000,
        crc32: 0xED407AE8,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_m1001.u7",
        size: 0x400000,
        crc32: 0x662D2D48,
        offset: 0xc00000,
        flags: RomFlags::NONE,
    },
];
static ROMS_MARTMAST104C_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_MARTMAST104C: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_MARTMAST104C_0,
    },
    RomRegionDesc {
        name: "prot",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: ROMS_MARTMAST104C_1,
    },
    RomRegionDesc {
        name: "user1",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROMS_MARTMAST104C_2,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_MARTMAST104C_3,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x4000000,
        fill_byte: 0x00,
        entries: ROMS_MARTMAST104C_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_MARTMAST104C_5,
    },
    RomRegionDesc {
        name: "ics",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_MARTMAST104C_6,
    },
    RomRegionDesc {
        name: "bios",
        total_size: 0x20000,
        fill_byte: 0xFF,
        entries: ROMS_MARTMAST104C_7,
    },
];
static DESC_MARTMAST104C: RomSetDesc = RomSetDesc {
    shortname: "martmast104c",
    parent: Some("martmast"),
    bios: Some("pgm"),
    description: "Martial Masters / Xing Yi Quan (ver. 104, 102, 101CN)",
    year: "2001",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_MARTMAST104C,
};
static ROMS_MARTMAST103C_0: &[RomEntry] = &[RomEntry {
    name: "v103_32m.u9",
    size: 0x400000,
    crc32: 0xDF5FFBE9,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_MARTMAST103C_1: &[RomEntry] = &[RomEntry {
    name: "martial_masters_v101_cn.asic",
    size: 0x4000,
    crc32: 0xB3E25B7D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_MARTMAST103C_2: &[RomEntry] = &[RomEntry {
    name: "v102_16m.u10",
    size: 0x200000,
    crc32: 0x18B745E6,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_MARTMAST103C_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t1000.u3",
        size: 0x800000,
        crc32: 0xBBF879B5,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_MARTMAST103C_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a1000.u3",
        size: 0x800000,
        crc32: 0x43577AC8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1001.u4",
        size: 0x800000,
        crc32: 0xFE7A476F,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1002.u6",
        size: 0x800000,
        crc32: 0x62E33D38,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1003.u8",
        size: 0x800000,
        crc32: 0xB2C4945A,
        offset: 0x1800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1004.u10",
        size: 0x400000,
        crc32: 0x9FD3F5FD,
        offset: 0x2000000,
        flags: RomFlags::NONE,
    },
];
static ROMS_MARTMAST103C_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b1000.u9",
        size: 0x800000,
        crc32: 0xC5961F6F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b1001.u11",
        size: 0x800000,
        crc32: 0x0B7E1C06,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_MARTMAST103C_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m1000.u5",
        size: 0x800000,
        crc32: 0xED407AE8,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_m1001.u7",
        size: 0x400000,
        crc32: 0x662D2D48,
        offset: 0xc00000,
        flags: RomFlags::NONE,
    },
];
static ROMS_MARTMAST103C_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_MARTMAST103C: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_MARTMAST103C_0,
    },
    RomRegionDesc {
        name: "prot",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: ROMS_MARTMAST103C_1,
    },
    RomRegionDesc {
        name: "user1",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROMS_MARTMAST103C_2,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_MARTMAST103C_3,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x4000000,
        fill_byte: 0x00,
        entries: ROMS_MARTMAST103C_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_MARTMAST103C_5,
    },
    RomRegionDesc {
        name: "ics",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_MARTMAST103C_6,
    },
    RomRegionDesc {
        name: "bios",
        total_size: 0x20000,
        fill_byte: 0xFF,
        entries: ROMS_MARTMAST103C_7,
    },
];
static DESC_MARTMAST103C: RomSetDesc = RomSetDesc {
    shortname: "martmast103c",
    parent: Some("martmast"),
    bios: Some("pgm"),
    description: "Martial Masters / Xing Yi Quan (ver. 103, 102, 101CN)",
    year: "2001",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_MARTMAST103C,
};
static ROMS_MARTMAST102C_0: &[RomEntry] = &[RomEntry {
    name: "mm_v102_u9.u9",
    size: 0x400000,
    crc32: 0xBB24B92A,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_MARTMAST102C_1: &[RomEntry] = &[RomEntry {
    name: "martial_masters_v101_cn.asic",
    size: 0x4000,
    crc32: 0xB3E25B7D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_MARTMAST102C_2: &[RomEntry] = &[RomEntry {
    name: "mm_v101_u10.u10",
    size: 0x400000,
    crc32: 0x41B9497C,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_MARTMAST102C_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t1000.u3",
        size: 0x800000,
        crc32: 0xBBF879B5,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_MARTMAST102C_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a1000.u3",
        size: 0x800000,
        crc32: 0x43577AC8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1001.u4",
        size: 0x800000,
        crc32: 0xFE7A476F,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1002.u6",
        size: 0x800000,
        crc32: 0x62E33D38,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1003.u8",
        size: 0x800000,
        crc32: 0xB2C4945A,
        offset: 0x1800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1004.u10",
        size: 0x400000,
        crc32: 0x9FD3F5FD,
        offset: 0x2000000,
        flags: RomFlags::NONE,
    },
];
static ROMS_MARTMAST102C_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b1000.u9",
        size: 0x800000,
        crc32: 0xC5961F6F,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b1001.u11",
        size: 0x800000,
        crc32: 0x0B7E1C06,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_MARTMAST102C_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m1000.u5",
        size: 0x800000,
        crc32: 0xED407AE8,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_m1001.u7",
        size: 0x400000,
        crc32: 0x662D2D48,
        offset: 0xc00000,
        flags: RomFlags::NONE,
    },
];
static ROMS_MARTMAST102C_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_MARTMAST102C: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_MARTMAST102C_0,
    },
    RomRegionDesc {
        name: "prot",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: ROMS_MARTMAST102C_1,
    },
    RomRegionDesc {
        name: "user1",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROMS_MARTMAST102C_2,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_MARTMAST102C_3,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x4000000,
        fill_byte: 0x00,
        entries: ROMS_MARTMAST102C_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_MARTMAST102C_5,
    },
    RomRegionDesc {
        name: "ics",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_MARTMAST102C_6,
    },
    RomRegionDesc {
        name: "bios",
        total_size: 0x20000,
        fill_byte: 0xFF,
        entries: ROMS_MARTMAST102C_7,
    },
];
static DESC_MARTMAST102C: RomSetDesc = RomSetDesc {
    shortname: "martmast102c",
    parent: Some("martmast"),
    bios: Some("pgm"),
    description: "Martial Masters / Xing Yi Quan (ver. 102, 101, 101CN)",
    year: "2001",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_MARTMAST102C,
};
static ROMS_DDP2_0: &[RomEntry] = &[RomEntry {
    name: "v102.u8",
    size: 0x200000,
    crc32: 0x5A9EA040,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_DDP2_1: &[RomEntry] = &[RomEntry {
    name: "ddp2_igs027a_world.bin",
    size: 0x4000,
    crc32: 0x3654E20B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDP2_2: &[RomEntry] = &[RomEntry {
    name: "v100_210.u23",
    size: 0x20000,
    crc32: 0x06C3DD29,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDP2_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t1300.u21",
        size: 0x800000,
        crc32: 0xE748F0CB,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDP2_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a1300.u1",
        size: 0x800000,
        crc32: 0xFC87A405,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1301.u2",
        size: 0x800000,
        crc32: 0x0C8520DA,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDP2_5: &[RomEntry] = &[RomEntry {
    name: "pgm_b1300.u7",
    size: 0x800000,
    crc32: 0xEF646604,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDP2_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m1300.u5",
        size: 0x400000,
        crc32: 0x82D4015D,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDP2_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_DDP2: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x600000, fill_byte: 0x00, entries: ROMS_DDP2_0 },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_DDP2_1 },
    RomRegionDesc { name: "user1", total_size: 0x400000, fill_byte: 0x00, entries: ROMS_DDP2_2 },
    RomRegionDesc { name: "igs023", total_size: 0xa00000, fill_byte: 0x00, entries: ROMS_DDP2_3 },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_DDP2_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: ROMS_DDP2_5,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_DDP2_6 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_DDP2_7 },
];
static DESC_DDP2: RomSetDesc = RomSetDesc {
    shortname: "ddp2",
    parent: None,
    bios: Some("pgm"),
    description: "DoDonPachi II - Bee Storm (World, ver. 102)",
    year: "2001",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_V,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DDP2,
};
static ROMS_DDP2101_0: &[RomEntry] = &[RomEntry {
    name: "v101_16m.u8",
    size: 0x200000,
    crc32: 0x5E5786FD,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_DDP2101_1: &[RomEntry] = &[RomEntry {
    name: "ddp2_igs027a_world.bin",
    size: 0x4000,
    crc32: 0x3654E20B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDP2101_2: &[RomEntry] = &[RomEntry {
    name: "v100_210.u23",
    size: 0x20000,
    crc32: 0x06C3DD29,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDP2101_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t1300.u21",
        size: 0x800000,
        crc32: 0xE748F0CB,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDP2101_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a1300.u1",
        size: 0x800000,
        crc32: 0xFC87A405,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1301.u2",
        size: 0x800000,
        crc32: 0x0C8520DA,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDP2101_5: &[RomEntry] = &[RomEntry {
    name: "pgm_b1300.u7",
    size: 0x800000,
    crc32: 0xEF646604,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDP2101_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m1300.u5",
        size: 0x400000,
        crc32: 0x82D4015D,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDP2101_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_DDP2101: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_DDP2101_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_DDP2101_1 },
    RomRegionDesc { name: "user1", total_size: 0x400000, fill_byte: 0x00, entries: ROMS_DDP2101_2 },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_DDP2101_3,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_DDP2101_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: ROMS_DDP2101_5,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_DDP2101_6 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_DDP2101_7 },
];
static DESC_DDP2101: RomSetDesc = RomSetDesc {
    shortname: "ddp2101",
    parent: Some("ddp2"),
    bios: Some("pgm"),
    description: "DoDonPachi II - Bee Storm (World, ver. 101)",
    year: "2001",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_V,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DDP2101,
};
static ROMS_DDP2100_0: &[RomEntry] = &[RomEntry {
    name: "v100_u8.u8",
    size: 0x200000,
    crc32: 0x0C8AA8EA,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_DDP2100_1: &[RomEntry] = &[RomEntry {
    name: "ddp2_igs027a_world.bin",
    size: 0x4000,
    crc32: 0x3654E20B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDP2100_2: &[RomEntry] = &[RomEntry {
    name: "v100_210.u23",
    size: 0x20000,
    crc32: 0x06C3DD29,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDP2100_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t1300.u21",
        size: 0x800000,
        crc32: 0xE748F0CB,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDP2100_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a1300.u1",
        size: 0x800000,
        crc32: 0xFC87A405,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1301.u2",
        size: 0x800000,
        crc32: 0x0C8520DA,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDP2100_5: &[RomEntry] = &[RomEntry {
    name: "pgm_b1300.u7",
    size: 0x800000,
    crc32: 0xEF646604,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDP2100_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m1300.u5",
        size: 0x400000,
        crc32: 0x82D4015D,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDP2100_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_DDP2100: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_DDP2100_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_DDP2100_1 },
    RomRegionDesc { name: "user1", total_size: 0x400000, fill_byte: 0x00, entries: ROMS_DDP2100_2 },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_DDP2100_3,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_DDP2100_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: ROMS_DDP2100_5,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_DDP2100_6 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_DDP2100_7 },
];
static DESC_DDP2100: RomSetDesc = RomSetDesc {
    shortname: "ddp2100",
    parent: Some("ddp2"),
    bios: Some("pgm"),
    description: "DoDonPachi II - Bee Storm (World, ver. 100)",
    year: "2001",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_V,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DDP2100,
};
static ROMS_DDP2HK_0: &[RomEntry] = &[RomEntry {
    name: "v102.u8",
    size: 0x200000,
    crc32: 0x5A9EA040,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_DDP2HK_1: &[RomEntry] = &[RomEntry {
    name: "ddp2_igs027a_hong_kong.bin",
    size: 0x4000,
    crc32: 0xA7D1CACE,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDP2HK_2: &[RomEntry] = &[RomEntry {
    name: "v100_210.u23",
    size: 0x20000,
    crc32: 0x06C3DD29,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDP2HK_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t1300.u21",
        size: 0x800000,
        crc32: 0xE748F0CB,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDP2HK_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a1300.u1",
        size: 0x800000,
        crc32: 0xFC87A405,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1301.u2",
        size: 0x800000,
        crc32: 0x0C8520DA,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDP2HK_5: &[RomEntry] = &[RomEntry {
    name: "pgm_b1300.u7",
    size: 0x800000,
    crc32: 0xEF646604,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDP2HK_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m1300.u5",
        size: 0x400000,
        crc32: 0x82D4015D,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDP2HK_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_DDP2HK: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_DDP2HK_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_DDP2HK_1 },
    RomRegionDesc { name: "user1", total_size: 0x400000, fill_byte: 0x00, entries: ROMS_DDP2HK_2 },
    RomRegionDesc { name: "igs023", total_size: 0xa00000, fill_byte: 0x00, entries: ROMS_DDP2HK_3 },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_DDP2HK_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: ROMS_DDP2HK_5,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_DDP2HK_6 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_DDP2HK_7 },
];
static DESC_DDP2HK: RomSetDesc = RomSetDesc {
    shortname: "ddp2hk",
    parent: Some("ddp2"),
    bios: Some("pgm"),
    description: "DoDonPachi II - Fung Bou (Hong Kong, ver. 102)",
    year: "2001",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_V,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DDP2HK,
};
static ROMS_DDP2101HK_0: &[RomEntry] = &[RomEntry {
    name: "v101_16m.u8",
    size: 0x200000,
    crc32: 0x5E5786FD,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_DDP2101HK_1: &[RomEntry] = &[RomEntry {
    name: "ddp2_igs027a_hong_kong.bin",
    size: 0x4000,
    crc32: 0xA7D1CACE,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDP2101HK_2: &[RomEntry] = &[RomEntry {
    name: "v100_210.u23",
    size: 0x20000,
    crc32: 0x06C3DD29,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDP2101HK_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t1300.u21",
        size: 0x800000,
        crc32: 0xE748F0CB,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDP2101HK_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a1300.u1",
        size: 0x800000,
        crc32: 0xFC87A405,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1301.u2",
        size: 0x800000,
        crc32: 0x0C8520DA,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDP2101HK_5: &[RomEntry] = &[RomEntry {
    name: "pgm_b1300.u7",
    size: 0x800000,
    crc32: 0xEF646604,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDP2101HK_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m1300.u5",
        size: 0x400000,
        crc32: 0x82D4015D,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDP2101HK_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_DDP2101HK: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_DDP2101HK_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_DDP2101HK_1 },
    RomRegionDesc {
        name: "user1",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROMS_DDP2101HK_2,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_DDP2101HK_3,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_DDP2101HK_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: ROMS_DDP2101HK_5,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_DDP2101HK_6 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_DDP2101HK_7 },
];
static DESC_DDP2101HK: RomSetDesc = RomSetDesc {
    shortname: "ddp2101hk",
    parent: Some("ddp2"),
    bios: Some("pgm"),
    description: "DoDonPachi II - Fung Bou (Hong Kong, ver. 101)",
    year: "2001",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_V,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DDP2101HK,
};
static ROMS_DDP2100HK_0: &[RomEntry] = &[RomEntry {
    name: "v100_u8.u8",
    size: 0x200000,
    crc32: 0x0C8AA8EA,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_DDP2100HK_1: &[RomEntry] = &[RomEntry {
    name: "ddp2_igs027a_hong_kong.bin",
    size: 0x4000,
    crc32: 0xA7D1CACE,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDP2100HK_2: &[RomEntry] = &[RomEntry {
    name: "v100_210.u23",
    size: 0x20000,
    crc32: 0x06C3DD29,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDP2100HK_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t1300.u21",
        size: 0x800000,
        crc32: 0xE748F0CB,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDP2100HK_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a1300.u1",
        size: 0x800000,
        crc32: 0xFC87A405,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1301.u2",
        size: 0x800000,
        crc32: 0x0C8520DA,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDP2100HK_5: &[RomEntry] = &[RomEntry {
    name: "pgm_b1300.u7",
    size: 0x800000,
    crc32: 0xEF646604,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDP2100HK_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m1300.u5",
        size: 0x400000,
        crc32: 0x82D4015D,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDP2100HK_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_DDP2100HK: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_DDP2100HK_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_DDP2100HK_1 },
    RomRegionDesc {
        name: "user1",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROMS_DDP2100HK_2,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_DDP2100HK_3,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_DDP2100HK_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: ROMS_DDP2100HK_5,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_DDP2100HK_6 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_DDP2100HK_7 },
];
static DESC_DDP2100HK: RomSetDesc = RomSetDesc {
    shortname: "ddp2100hk",
    parent: Some("ddp2"),
    bios: Some("pgm"),
    description: "DoDonPachi II - Fung Bou (Hong Kong, ver. 100)",
    year: "2001",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_V,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DDP2100HK,
};
static ROMS_DDP2K_0: &[RomEntry] = &[RomEntry {
    name: "v102.u8",
    size: 0x200000,
    crc32: 0x5A9EA040,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_DDP2K_1: &[RomEntry] = &[RomEntry {
    name: "ddp2_igs027a_korea.bin",
    size: 0x4000,
    crc32: 0xE5A81C17,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDP2K_2: &[RomEntry] = &[RomEntry {
    name: "v100_210.u23",
    size: 0x20000,
    crc32: 0x06C3DD29,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDP2K_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t1300.u21",
        size: 0x800000,
        crc32: 0xE748F0CB,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDP2K_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a1300.u1",
        size: 0x800000,
        crc32: 0xFC87A405,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1301.u2",
        size: 0x800000,
        crc32: 0x0C8520DA,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDP2K_5: &[RomEntry] = &[RomEntry {
    name: "pgm_b1300.u7",
    size: 0x800000,
    crc32: 0xEF646604,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDP2K_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m1300.u5",
        size: 0x400000,
        crc32: 0x82D4015D,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDP2K_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_DDP2K: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x600000, fill_byte: 0x00, entries: ROMS_DDP2K_0 },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_DDP2K_1 },
    RomRegionDesc { name: "user1", total_size: 0x400000, fill_byte: 0x00, entries: ROMS_DDP2K_2 },
    RomRegionDesc { name: "igs023", total_size: 0xa00000, fill_byte: 0x00, entries: ROMS_DDP2K_3 },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_DDP2K_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: ROMS_DDP2K_5,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_DDP2K_6 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_DDP2K_7 },
];
static DESC_DDP2K: RomSetDesc = RomSetDesc {
    shortname: "ddp2k",
    parent: Some("ddp2"),
    bios: Some("pgm"),
    description: "DoDonPachi II - Bee Storm (Korea, ver. 102)",
    year: "2001",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_V,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DDP2K,
};
static ROMS_DDP2101K_0: &[RomEntry] = &[RomEntry {
    name: "v101_16m.u8",
    size: 0x200000,
    crc32: 0x5E5786FD,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_DDP2101K_1: &[RomEntry] = &[RomEntry {
    name: "ddp2_igs027a_korea.bin",
    size: 0x4000,
    crc32: 0xE5A81C17,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDP2101K_2: &[RomEntry] = &[RomEntry {
    name: "v100_210.u23",
    size: 0x20000,
    crc32: 0x06C3DD29,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDP2101K_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t1300.u21",
        size: 0x800000,
        crc32: 0xE748F0CB,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDP2101K_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a1300.u1",
        size: 0x800000,
        crc32: 0xFC87A405,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1301.u2",
        size: 0x800000,
        crc32: 0x0C8520DA,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDP2101K_5: &[RomEntry] = &[RomEntry {
    name: "pgm_b1300.u7",
    size: 0x800000,
    crc32: 0xEF646604,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDP2101K_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m1300.u5",
        size: 0x400000,
        crc32: 0x82D4015D,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDP2101K_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_DDP2101K: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_DDP2101K_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_DDP2101K_1 },
    RomRegionDesc {
        name: "user1",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROMS_DDP2101K_2,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_DDP2101K_3,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_DDP2101K_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: ROMS_DDP2101K_5,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_DDP2101K_6 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_DDP2101K_7 },
];
static DESC_DDP2101K: RomSetDesc = RomSetDesc {
    shortname: "ddp2101k",
    parent: Some("ddp2"),
    bios: Some("pgm"),
    description: "DoDonPachi II - Bee Storm (Korea, ver. 101)",
    year: "2001",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_V,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DDP2101K,
};
static ROMS_DDP2100K_0: &[RomEntry] = &[RomEntry {
    name: "v100_u8.u8",
    size: 0x200000,
    crc32: 0x0C8AA8EA,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_DDP2100K_1: &[RomEntry] = &[RomEntry {
    name: "ddp2_igs027a_korea.bin",
    size: 0x4000,
    crc32: 0xE5A81C17,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDP2100K_2: &[RomEntry] = &[RomEntry {
    name: "v100_210.u23",
    size: 0x20000,
    crc32: 0x06C3DD29,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDP2100K_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t1300.u21",
        size: 0x800000,
        crc32: 0xE748F0CB,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDP2100K_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a1300.u1",
        size: 0x800000,
        crc32: 0xFC87A405,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1301.u2",
        size: 0x800000,
        crc32: 0x0C8520DA,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDP2100K_5: &[RomEntry] = &[RomEntry {
    name: "pgm_b1300.u7",
    size: 0x800000,
    crc32: 0xEF646604,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDP2100K_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m1300.u5",
        size: 0x400000,
        crc32: 0x82D4015D,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDP2100K_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_DDP2100K: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_DDP2100K_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_DDP2100K_1 },
    RomRegionDesc {
        name: "user1",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROMS_DDP2100K_2,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_DDP2100K_3,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_DDP2100K_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: ROMS_DDP2100K_5,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_DDP2100K_6 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_DDP2100K_7 },
];
static DESC_DDP2100K: RomSetDesc = RomSetDesc {
    shortname: "ddp2100k",
    parent: Some("ddp2"),
    bios: Some("pgm"),
    description: "DoDonPachi II - Bee Storm (Korea, ver. 100)",
    year: "2001",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_V,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DDP2100K,
};
static ROMS_DDP2J_0: &[RomEntry] = &[RomEntry {
    name: "v102.u8",
    size: 0x200000,
    crc32: 0x5A9EA040,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_DDP2J_1: &[RomEntry] = &[RomEntry {
    name: "ddp2_igs027a_japan.bin",
    size: 0x4000,
    crc32: 0x742D34D2,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDP2J_2: &[RomEntry] = &[RomEntry {
    name: "v100_210.u23",
    size: 0x20000,
    crc32: 0x06C3DD29,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDP2J_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t1300.u21",
        size: 0x800000,
        crc32: 0xE748F0CB,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDP2J_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a1300.u1",
        size: 0x800000,
        crc32: 0xFC87A405,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1301.u2",
        size: 0x800000,
        crc32: 0x0C8520DA,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDP2J_5: &[RomEntry] = &[RomEntry {
    name: "pgm_b1300.u7",
    size: 0x800000,
    crc32: 0xEF646604,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDP2J_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m1300.u5",
        size: 0x400000,
        crc32: 0x82D4015D,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDP2J_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_DDP2J: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x600000, fill_byte: 0x00, entries: ROMS_DDP2J_0 },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_DDP2J_1 },
    RomRegionDesc { name: "user1", total_size: 0x400000, fill_byte: 0x00, entries: ROMS_DDP2J_2 },
    RomRegionDesc { name: "igs023", total_size: 0xa00000, fill_byte: 0x00, entries: ROMS_DDP2J_3 },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_DDP2J_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: ROMS_DDP2J_5,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_DDP2J_6 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_DDP2J_7 },
];
static DESC_DDP2J: RomSetDesc = RomSetDesc {
    shortname: "ddp2j",
    parent: Some("ddp2"),
    bios: Some("pgm"),
    description: "DoDonPachi II (Japan, ver. 102)",
    year: "2001",
    manufacturer: "IGS (Cave license)",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_V,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DDP2J,
};
static ROMS_DDP2101J_0: &[RomEntry] = &[RomEntry {
    name: "v101_16m.u8",
    size: 0x200000,
    crc32: 0x5E5786FD,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_DDP2101J_1: &[RomEntry] = &[RomEntry {
    name: "ddp2_igs027a_japan.bin",
    size: 0x4000,
    crc32: 0x742D34D2,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDP2101J_2: &[RomEntry] = &[RomEntry {
    name: "v100_210.u23",
    size: 0x20000,
    crc32: 0x06C3DD29,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDP2101J_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t1300.u21",
        size: 0x800000,
        crc32: 0xE748F0CB,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDP2101J_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a1300.u1",
        size: 0x800000,
        crc32: 0xFC87A405,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1301.u2",
        size: 0x800000,
        crc32: 0x0C8520DA,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDP2101J_5: &[RomEntry] = &[RomEntry {
    name: "pgm_b1300.u7",
    size: 0x800000,
    crc32: 0xEF646604,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDP2101J_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m1300.u5",
        size: 0x400000,
        crc32: 0x82D4015D,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDP2101J_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_DDP2101J: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_DDP2101J_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_DDP2101J_1 },
    RomRegionDesc {
        name: "user1",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROMS_DDP2101J_2,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_DDP2101J_3,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_DDP2101J_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: ROMS_DDP2101J_5,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_DDP2101J_6 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_DDP2101J_7 },
];
static DESC_DDP2101J: RomSetDesc = RomSetDesc {
    shortname: "ddp2101j",
    parent: Some("ddp2"),
    bios: Some("pgm"),
    description: "DoDonPachi II (Japan, ver. 101)",
    year: "2001",
    manufacturer: "IGS (Cave license)",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_V,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DDP2101J,
};
static ROMS_DDP2100J_0: &[RomEntry] = &[RomEntry {
    name: "v100_u8.u8",
    size: 0x200000,
    crc32: 0x0C8AA8EA,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_DDP2100J_1: &[RomEntry] = &[RomEntry {
    name: "ddp2_igs027a_japan.bin",
    size: 0x4000,
    crc32: 0x742D34D2,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDP2100J_2: &[RomEntry] = &[RomEntry {
    name: "v100_210.u23",
    size: 0x20000,
    crc32: 0x06C3DD29,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDP2100J_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t1300.u21",
        size: 0x800000,
        crc32: 0xE748F0CB,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDP2100J_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a1300.u1",
        size: 0x800000,
        crc32: 0xFC87A405,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1301.u2",
        size: 0x800000,
        crc32: 0x0C8520DA,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDP2100J_5: &[RomEntry] = &[RomEntry {
    name: "pgm_b1300.u7",
    size: 0x800000,
    crc32: 0xEF646604,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDP2100J_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m1300.u5",
        size: 0x400000,
        crc32: 0x82D4015D,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDP2100J_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_DDP2100J: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_DDP2100J_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_DDP2100J_1 },
    RomRegionDesc {
        name: "user1",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROMS_DDP2100J_2,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_DDP2100J_3,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_DDP2100J_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: ROMS_DDP2100J_5,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_DDP2100J_6 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_DDP2100J_7 },
];
static DESC_DDP2100J: RomSetDesc = RomSetDesc {
    shortname: "ddp2100j",
    parent: Some("ddp2"),
    bios: Some("pgm"),
    description: "DoDonPachi II (Japan, ver. 100)",
    year: "2001",
    manufacturer: "IGS (Cave license)",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_V,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DDP2100J,
};
static ROMS_DDP2T_0: &[RomEntry] = &[RomEntry {
    name: "v102.u8",
    size: 0x200000,
    crc32: 0x5A9EA040,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_DDP2T_1: &[RomEntry] = &[RomEntry {
    name: "ddp2_igs027a_taiwan.bin",
    size: 0x4000,
    crc32: 0x1DD34BDC,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDP2T_2: &[RomEntry] = &[RomEntry {
    name: "v100_210.u23",
    size: 0x20000,
    crc32: 0x06C3DD29,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDP2T_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t1300.u21",
        size: 0x800000,
        crc32: 0xE748F0CB,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDP2T_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a1300.u1",
        size: 0x800000,
        crc32: 0xFC87A405,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1301.u2",
        size: 0x800000,
        crc32: 0x0C8520DA,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDP2T_5: &[RomEntry] = &[RomEntry {
    name: "pgm_b1300.u7",
    size: 0x800000,
    crc32: 0xEF646604,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDP2T_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m1300.u5",
        size: 0x400000,
        crc32: 0x82D4015D,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDP2T_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_DDP2T: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x600000, fill_byte: 0x00, entries: ROMS_DDP2T_0 },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_DDP2T_1 },
    RomRegionDesc { name: "user1", total_size: 0x400000, fill_byte: 0x00, entries: ROMS_DDP2T_2 },
    RomRegionDesc { name: "igs023", total_size: 0xa00000, fill_byte: 0x00, entries: ROMS_DDP2T_3 },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_DDP2T_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: ROMS_DDP2T_5,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_DDP2T_6 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_DDP2T_7 },
];
static DESC_DDP2T: RomSetDesc = RomSetDesc {
    shortname: "ddp2t",
    parent: Some("ddp2"),
    bios: Some("pgm"),
    description: "DoDonPachi - Feng Bao (Taiwan, ver. 102)",
    year: "2001",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_V,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DDP2T,
};
static ROMS_DDP2101T_0: &[RomEntry] = &[RomEntry {
    name: "v101_16m.u8",
    size: 0x200000,
    crc32: 0x5E5786FD,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_DDP2101T_1: &[RomEntry] = &[RomEntry {
    name: "ddp2_igs027a_taiwan.bin",
    size: 0x4000,
    crc32: 0x1DD34BDC,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDP2101T_2: &[RomEntry] = &[RomEntry {
    name: "v100_210.u23",
    size: 0x20000,
    crc32: 0x06C3DD29,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDP2101T_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t1300.u21",
        size: 0x800000,
        crc32: 0xE748F0CB,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDP2101T_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a1300.u1",
        size: 0x800000,
        crc32: 0xFC87A405,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1301.u2",
        size: 0x800000,
        crc32: 0x0C8520DA,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDP2101T_5: &[RomEntry] = &[RomEntry {
    name: "pgm_b1300.u7",
    size: 0x800000,
    crc32: 0xEF646604,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDP2101T_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m1300.u5",
        size: 0x400000,
        crc32: 0x82D4015D,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDP2101T_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_DDP2101T: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_DDP2101T_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_DDP2101T_1 },
    RomRegionDesc {
        name: "user1",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROMS_DDP2101T_2,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_DDP2101T_3,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_DDP2101T_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: ROMS_DDP2101T_5,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_DDP2101T_6 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_DDP2101T_7 },
];
static DESC_DDP2101T: RomSetDesc = RomSetDesc {
    shortname: "ddp2101t",
    parent: Some("ddp2"),
    bios: Some("pgm"),
    description: "DoDonPachi - Feng Bao (Taiwan, ver. 101)",
    year: "2001",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_V,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DDP2101T,
};
static ROMS_DDP2100T_0: &[RomEntry] = &[RomEntry {
    name: "v100_u8.u8",
    size: 0x200000,
    crc32: 0x0C8AA8EA,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_DDP2100T_1: &[RomEntry] = &[RomEntry {
    name: "ddp2_igs027a_taiwan.bin",
    size: 0x4000,
    crc32: 0x1DD34BDC,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDP2100T_2: &[RomEntry] = &[RomEntry {
    name: "v100_210.u23",
    size: 0x20000,
    crc32: 0x06C3DD29,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDP2100T_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t1300.u21",
        size: 0x800000,
        crc32: 0xE748F0CB,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDP2100T_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a1300.u1",
        size: 0x800000,
        crc32: 0xFC87A405,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1301.u2",
        size: 0x800000,
        crc32: 0x0C8520DA,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDP2100T_5: &[RomEntry] = &[RomEntry {
    name: "pgm_b1300.u7",
    size: 0x800000,
    crc32: 0xEF646604,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDP2100T_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m1300.u5",
        size: 0x400000,
        crc32: 0x82D4015D,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDP2100T_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_DDP2100T: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_DDP2100T_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_DDP2100T_1 },
    RomRegionDesc {
        name: "user1",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROMS_DDP2100T_2,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_DDP2100T_3,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_DDP2100T_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: ROMS_DDP2100T_5,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_DDP2100T_6 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_DDP2100T_7 },
];
static DESC_DDP2100T: RomSetDesc = RomSetDesc {
    shortname: "ddp2100t",
    parent: Some("ddp2"),
    bios: Some("pgm"),
    description: "DoDonPachi - Feng Bao (Taiwan, ver. 100)",
    year: "2001",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_V,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DDP2100T,
};
static ROMS_DDP2C_0: &[RomEntry] = &[RomEntry {
    name: "v102.u8",
    size: 0x200000,
    crc32: 0x5A9EA040,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_DDP2C_1: &[RomEntry] = &[RomEntry {
    name: "ddp2_igs027a_china.bin",
    size: 0x4000,
    crc32: 0x8C566319,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDP2C_2: &[RomEntry] = &[RomEntry {
    name: "v100_210.u23",
    size: 0x20000,
    crc32: 0x06C3DD29,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDP2C_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t1300.u21",
        size: 0x800000,
        crc32: 0xE748F0CB,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDP2C_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a1300.u1",
        size: 0x800000,
        crc32: 0xFC87A405,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1301.u2",
        size: 0x800000,
        crc32: 0x0C8520DA,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDP2C_5: &[RomEntry] = &[RomEntry {
    name: "pgm_b1300.u7",
    size: 0x800000,
    crc32: 0xEF646604,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDP2C_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m1300.u5",
        size: 0x400000,
        crc32: 0x82D4015D,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDP2C_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_DDP2C: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x600000, fill_byte: 0x00, entries: ROMS_DDP2C_0 },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_DDP2C_1 },
    RomRegionDesc { name: "user1", total_size: 0x400000, fill_byte: 0x00, entries: ROMS_DDP2C_2 },
    RomRegionDesc { name: "igs023", total_size: 0xa00000, fill_byte: 0x00, entries: ROMS_DDP2C_3 },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_DDP2C_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: ROMS_DDP2C_5,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_DDP2C_6 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_DDP2C_7 },
];
static DESC_DDP2C: RomSetDesc = RomSetDesc {
    shortname: "ddp2c",
    parent: Some("ddp2"),
    bios: Some("pgm"),
    description: "DoDonPachi - Feng Bao (China, ver. 102)",
    year: "2001",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_V,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DDP2C,
};
static ROMS_DDP2101C_0: &[RomEntry] = &[RomEntry {
    name: "v101_16m.u8",
    size: 0x200000,
    crc32: 0x5E5786FD,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_DDP2101C_1: &[RomEntry] = &[RomEntry {
    name: "ddp2_igs027a_china.bin",
    size: 0x4000,
    crc32: 0x8C566319,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDP2101C_2: &[RomEntry] = &[RomEntry {
    name: "v100_210.u23",
    size: 0x20000,
    crc32: 0x06C3DD29,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDP2101C_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t1300.u21",
        size: 0x800000,
        crc32: 0xE748F0CB,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDP2101C_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a1300.u1",
        size: 0x800000,
        crc32: 0xFC87A405,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1301.u2",
        size: 0x800000,
        crc32: 0x0C8520DA,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDP2101C_5: &[RomEntry] = &[RomEntry {
    name: "pgm_b1300.u7",
    size: 0x800000,
    crc32: 0xEF646604,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDP2101C_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m1300.u5",
        size: 0x400000,
        crc32: 0x82D4015D,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDP2101C_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_DDP2101C: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_DDP2101C_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_DDP2101C_1 },
    RomRegionDesc {
        name: "user1",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROMS_DDP2101C_2,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_DDP2101C_3,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_DDP2101C_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: ROMS_DDP2101C_5,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_DDP2101C_6 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_DDP2101C_7 },
];
static DESC_DDP2101C: RomSetDesc = RomSetDesc {
    shortname: "ddp2101c",
    parent: Some("ddp2"),
    bios: Some("pgm"),
    description: "DoDonPachi - Feng Bao (China, ver. 101)",
    year: "2001",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_V,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DDP2101C,
};
static ROMS_DDP2100C_0: &[RomEntry] = &[RomEntry {
    name: "v100_u8.u8",
    size: 0x200000,
    crc32: 0x0C8AA8EA,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_DDP2100C_1: &[RomEntry] = &[RomEntry {
    name: "ddp2_igs027a_china.bin",
    size: 0x4000,
    crc32: 0x8C566319,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDP2100C_2: &[RomEntry] = &[RomEntry {
    name: "v100_210.u23",
    size: 0x20000,
    crc32: 0x06C3DD29,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDP2100C_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t1300.u21",
        size: 0x800000,
        crc32: 0xE748F0CB,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDP2100C_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a1300.u1",
        size: 0x800000,
        crc32: 0xFC87A405,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1301.u2",
        size: 0x800000,
        crc32: 0x0C8520DA,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDP2100C_5: &[RomEntry] = &[RomEntry {
    name: "pgm_b1300.u7",
    size: 0x800000,
    crc32: 0xEF646604,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDP2100C_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m1300.u5",
        size: 0x400000,
        crc32: 0x82D4015D,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDP2100C_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_DDP2100C: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_DDP2100C_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_DDP2100C_1 },
    RomRegionDesc {
        name: "user1",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROMS_DDP2100C_2,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_DDP2100C_3,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_DDP2100C_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: ROMS_DDP2100C_5,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_DDP2100C_6 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_DDP2100C_7 },
];
static DESC_DDP2100C: RomSetDesc = RomSetDesc {
    shortname: "ddp2100c",
    parent: Some("ddp2"),
    bios: Some("pgm"),
    description: "DoDonPachi - Feng Bao (China, ver. 100)",
    year: "2001",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_V,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DDP2100C,
};
static ROMS_DW2001_0: &[RomEntry] = &[RomEntry {
    name: "dw2001_u22.u22",
    size: 0x80000,
    crc32: 0x5CABED92,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_DW2001_1: &[RomEntry] = &[RomEntry {
    name: "dw2001_igs027a_japan.bin",
    size: 0x4000,
    crc32: 0x3A79159B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DW2001_2: &[RomEntry] = &[RomEntry {
    name: "dw2001_u12.u12",
    size: 0x80000,
    crc32: 0x973DB1AB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DW2001_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "dw2001_u11.u11",
        size: 0x200000,
        crc32: 0xB27CF093,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DW2001_4: &[RomEntry] = &[
    RomEntry {
        name: "dw2001_u2.u2",
        size: 0x200000,
        crc32: 0xD11C733C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dw2001_u3.u3",
        size: 0x200000,
        crc32: 0x1435AEF2,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DW2001_5: &[RomEntry] = &[RomEntry {
    name: "dw2001_u9.u9",
    size: 0x200000,
    crc32: 0xCCBCA572,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DW2001_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "dw2001_u7.u7",
        size: 0x200000,
        crc32: 0x4EA62F21,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DW2001_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_DW2001: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_DW2001_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0xFF, entries: ROMS_DW2001_1 },
    RomRegionDesc { name: "user1", total_size: 0x4000000, fill_byte: 0xFF, entries: ROMS_DW2001_2 },
    RomRegionDesc { name: "igs023", total_size: 0x500000, fill_byte: 0x00, entries: ROMS_DW2001_3 },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROMS_DW2001_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: ROMS_DW2001_5,
    },
    RomRegionDesc { name: "ics", total_size: 0x1000000, fill_byte: 0x00, entries: ROMS_DW2001_6 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_DW2001_7 },
];
static DESC_DW2001: RomSetDesc = RomSetDesc {
    shortname: "dw2001",
    parent: None,
    bios: Some("pgm"),
    description: "Chuugokuryuu 2001 [Dragon World 2001] (V100 02/21/01 16:05:16, Japan)",
    year: "2001",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DW2001,
};
static ROMS_DWPC_0: &[RomEntry] = &[RomEntry {
    name: "dwpc_v110cn_u22.u22",
    size: 0x80000,
    crc32: 0x64F22362,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_DWPC_1: &[RomEntry] = &[RomEntry {
    name: "dw2001_igs027a_japan.bin",
    size: 0x4000,
    crc32: 0x3A79159B,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP,
}];
static ROMS_DWPC_2: &[RomEntry] = &[RomEntry {
    name: "dwpc_v110cn_u12.u12",
    size: 0x80000,
    crc32: 0x5BB1EE6A,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DWPC_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "dwpc_v110cn_u11.u11",
        size: 0x400000,
        crc32: 0xDB219CB8,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DWPC_4: &[RomEntry] = &[
    RomEntry {
        name: "dwpc_v101xx_u2.u2",
        size: 0x200000,
        crc32: 0x48B2F407,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dwpc_v101xx_u3.u3",
        size: 0x200000,
        crc32: 0x3BB45A97,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DWPC_5: &[RomEntry] = &[RomEntry {
    name: "dwpc_v101xx_u9.u9",
    size: 0x200000,
    crc32: 0x481B89B1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DWPC_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "dwpc_v101xx_u7.u7",
        size: 0x200000,
        crc32: 0x5CF9BADA,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DWPC_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_DWPC: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x600000, fill_byte: 0x00, entries: ROMS_DWPC_0 },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0xFF, entries: ROMS_DWPC_1 },
    RomRegionDesc { name: "user1", total_size: 0x4000000, fill_byte: 0xFF, entries: ROMS_DWPC_2 },
    RomRegionDesc { name: "igs023", total_size: 0xa00000, fill_byte: 0x00, entries: ROMS_DWPC_3 },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROMS_DWPC_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: ROMS_DWPC_5,
    },
    RomRegionDesc { name: "ics", total_size: 0x1000000, fill_byte: 0x00, entries: ROMS_DWPC_6 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_DWPC_7 },
];
static DESC_DWPC: RomSetDesc = RomSetDesc {
    shortname: "dwpc",
    parent: None,
    bios: Some("pgm"),
    description: "Zhongguo Long Pretty Chance [Dragon World Pretty Chance] (V110 03/19/02 11:13:16, China)",
    year: "2001",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DWPC,
};
static ROMS_DWPC101J_0: &[RomEntry] = &[RomEntry {
    name: "dwpc_v101jp_u22.u22",
    size: 0x80000,
    crc32: 0xB93027C0,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_DWPC101J_1: &[RomEntry] = &[RomEntry {
    name: "dw2001_igs027a_japan.bin",
    size: 0x4000,
    crc32: 0x3A79159B,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DWPC101J_2: &[RomEntry] = &[RomEntry {
    name: "dwpc_v100jp_u12.u12",
    size: 0x80000,
    crc32: 0x0D112126,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DWPC101J_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "dwpc_v100jp_u11.u11",
        size: 0x400000,
        crc32: 0xC29D8831,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DWPC101J_4: &[RomEntry] = &[
    RomEntry {
        name: "dwpc_v100jp_u2.u2",
        size: 0x200000,
        crc32: 0xE7115763,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "dwpc_v100jp_u3.u3",
        size: 0x200000,
        crc32: 0x49C184A4,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DWPC101J_5: &[RomEntry] = &[RomEntry {
    name: "dwpc_v100jp_u9.u9",
    size: 0x200000,
    crc32: 0x412B9913,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DWPC101J_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "dwpc_v100jp_u7.u7",
        size: 0x200000,
        crc32: 0x5CF9BADA,
        offset: 0x200000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DWPC101J_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_DWPC101J: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_DWPC101J_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0xFF, entries: ROMS_DWPC101J_1 },
    RomRegionDesc {
        name: "user1",
        total_size: 0x4000000,
        fill_byte: 0xFF,
        entries: ROMS_DWPC101J_2,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_DWPC101J_3,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROMS_DWPC101J_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: ROMS_DWPC101J_5,
    },
    RomRegionDesc { name: "ics", total_size: 0x1000000, fill_byte: 0x00, entries: ROMS_DWPC101J_6 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_DWPC101J_7 },
];
static DESC_DWPC101J: RomSetDesc = RomSetDesc {
    shortname: "dwpc101j",
    parent: Some("dwpc"),
    bios: Some("pgm"),
    description: "Chuugokuryuu Pretty Chance [Dragon World Pretty Chance] (V101 09/26/01 10:23:26, Japan)",
    year: "2001",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DWPC101J,
};
static ROMS_DMNFRNT_0: &[RomEntry] = &[RomEntry {
    name: "v105_16m.u5",
    size: 0x200000,
    crc32: 0xBDA083BD,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_DMNFRNT_1: &[RomEntry] = &[RomEntry {
    name: "dmnfrnt_igs027a.bin",
    size: 0x4000,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
}];
static ROMS_DMNFRNT_2: &[RomEntry] = &[RomEntry {
    name: "v105_32m.u26",
    size: 0x400000,
    crc32: 0xC798C2EF,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DMNFRNT_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "igs_t04501w064.u29",
        size: 0x800000,
        crc32: 0x900EAAAC,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DMNFRNT_4: &[RomEntry] = &[
    RomEntry {
        name: "igs_a04501w064.u3",
        size: 0x800000,
        crc32: 0x9741BEA6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_a04502w064.u4",
        size: 0x800000,
        crc32: 0xE104F405,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_a04503w064.u6",
        size: 0x800000,
        crc32: 0xBFD5CFE3,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DMNFRNT_5: &[RomEntry] = &[
    RomEntry {
        name: "igs_b04501w064.u9",
        size: 0x800000,
        crc32: 0x29320B7D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_b04502w016.u11",
        size: 0x200000,
        crc32: 0x578C00E9,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DMNFRNT_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "igs_w04501b064.u5",
        size: 0x800000,
        crc32: 0x3AB58137,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DMNFRNT_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_DMNFRNT: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_DMNFRNT_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_DMNFRNT_1 },
    RomRegionDesc { name: "user1", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_DMNFRNT_2 },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_DMNFRNT_3,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_DMNFRNT_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_DMNFRNT_5,
    },
    RomRegionDesc { name: "ics", total_size: 0x1000000, fill_byte: 0x00, entries: ROMS_DMNFRNT_6 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_DMNFRNT_7 },
];
static DESC_DMNFRNT: RomSetDesc = RomSetDesc {
    shortname: "dmnfrnt",
    parent: None,
    bios: Some("pgm"),
    description: "Demon Front / Moyu Zhanxian (68k label V105, ROM M105XX 08/05/02) (ARM label V105, ROM 08/05/02 S105XX)",
    year: "2002",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DMNFRNT,
};
static ROMS_DMNFRNT103_0: &[RomEntry] = &[RomEntry {
    name: "v103_16m.u5",
    size: 0x200000,
    crc32: 0x2DDAFB3D,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_DMNFRNT103_1: &[RomEntry] = &[RomEntry {
    name: "dmnfrnt_igs027a.bin",
    size: 0x4000,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
}];
static ROMS_DMNFRNT103_2: &[RomEntry] = &[RomEntry {
    name: "v103_32m.u26",
    size: 0x400000,
    crc32: 0xE78383A3,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DMNFRNT103_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "igs_t04501w064.u29",
        size: 0x800000,
        crc32: 0x900EAAAC,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DMNFRNT103_4: &[RomEntry] = &[
    RomEntry {
        name: "igs_a04501w064.u3",
        size: 0x800000,
        crc32: 0x9741BEA6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_a04502w064.u4",
        size: 0x800000,
        crc32: 0xE104F405,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_a04503w064.u6",
        size: 0x800000,
        crc32: 0xBFD5CFE3,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DMNFRNT103_5: &[RomEntry] = &[
    RomEntry {
        name: "igs_b04501w064.u9",
        size: 0x800000,
        crc32: 0x29320B7D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_b04502w016.u11",
        size: 0x200000,
        crc32: 0x578C00E9,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DMNFRNT103_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "igs_w04501b064.u5",
        size: 0x800000,
        crc32: 0x3AB58137,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DMNFRNT103_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_DMNFRNT103: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_DMNFRNT103_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_DMNFRNT103_1 },
    RomRegionDesc {
        name: "user1",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: ROMS_DMNFRNT103_2,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_DMNFRNT103_3,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_DMNFRNT103_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_DMNFRNT103_5,
    },
    RomRegionDesc {
        name: "ics",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_DMNFRNT103_6,
    },
    RomRegionDesc {
        name: "bios",
        total_size: 0x20000,
        fill_byte: 0xFF,
        entries: ROMS_DMNFRNT103_7,
    },
];
static DESC_DMNFRNT103: RomSetDesc = RomSetDesc {
    shortname: "dmnfrnt103",
    parent: Some("dmnfrnt"),
    bios: Some("pgm"),
    description: "Demon Front / Moyu Zhanxian (68k label V103, ROM M103XX 07/05/02) (ARM label V103, ROM 07/05/02 S103XX)",
    year: "2002",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DMNFRNT103,
};
static ROMS_DMNFRNT102_0: &[RomEntry] = &[RomEntry {
    name: "v102_16m.u5",
    size: 0x200000,
    crc32: 0x3D4D481A,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_DMNFRNT102_1: &[RomEntry] = &[RomEntry {
    name: "dmnfrnt_igs027a.bin",
    size: 0x4000,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
}];
static ROMS_DMNFRNT102_2: &[RomEntry] = &[RomEntry {
    name: "v101_32m.u26",
    size: 0x400000,
    crc32: 0x93965281,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DMNFRNT102_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "igs_t04501w064.u29",
        size: 0x800000,
        crc32: 0x900EAAAC,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DMNFRNT102_4: &[RomEntry] = &[
    RomEntry {
        name: "igs_a04501w064.u3",
        size: 0x800000,
        crc32: 0x9741BEA6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_a04502w064.u4",
        size: 0x800000,
        crc32: 0xE104F405,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_a04503w064.u6",
        size: 0x800000,
        crc32: 0xBFD5CFE3,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DMNFRNT102_5: &[RomEntry] = &[
    RomEntry {
        name: "igs_b04501w064.u9",
        size: 0x800000,
        crc32: 0x29320B7D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_b04502w016.u11",
        size: 0x200000,
        crc32: 0x578C00E9,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DMNFRNT102_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "igs_w04501b064.u5",
        size: 0x800000,
        crc32: 0x3AB58137,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DMNFRNT102_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_DMNFRNT102: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_DMNFRNT102_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_DMNFRNT102_1 },
    RomRegionDesc {
        name: "user1",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: ROMS_DMNFRNT102_2,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_DMNFRNT102_3,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_DMNFRNT102_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_DMNFRNT102_5,
    },
    RomRegionDesc {
        name: "ics",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_DMNFRNT102_6,
    },
    RomRegionDesc {
        name: "bios",
        total_size: 0x20000,
        fill_byte: 0xFF,
        entries: ROMS_DMNFRNT102_7,
    },
];
static DESC_DMNFRNT102: RomSetDesc = RomSetDesc {
    shortname: "dmnfrnt102",
    parent: Some("dmnfrnt"),
    bios: Some("pgm"),
    description: "Demon Front / Moyu Zhanxian (68k label V102, ROM M102XX 06/19/02) (ARM label V102, ROM 05/24/02 S101XX)",
    year: "2002",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DMNFRNT102,
};
static ROMS_DMNFRNTPCB_0: &[RomEntry] = &[
    RomEntry {
        name: "pgm_p02s.u42",
        size: 0x20000,
        crc32: 0x78C15FA2,
        offset: 0x0,
        flags: RomFlags::SWAP_16,
    },
    RomEntry {
        name: "demon_front_v107kr_u43.u43",
        size: 0x200000,
        crc32: 0x671D8A31,
        offset: 0x100000,
        flags: RomFlags::SWAP_16,
    },
];
static ROMS_DMNFRNTPCB_1: &[RomEntry] = &[RomEntry {
    name: "dmnfrnt_igs027a.bin",
    size: 0x4000,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
}];
static ROMS_DMNFRNTPCB_2: &[RomEntry] = &[RomEntry {
    name: "demon_front_v107kr_u62.u62",
    size: 0x400000,
    crc32: 0xCB94772E,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DMNFRNTPCB_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "igs_t04501w064.u71",
        size: 0x800000,
        crc32: 0x900EAAAC,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DMNFRNTPCB_4: &[RomEntry] = &[
    RomEntry {
        name: "igs_a04501w064.u30",
        size: 0x800000,
        crc32: 0x9741BEA6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_a04502w064.u31",
        size: 0x800000,
        crc32: 0xE104F405,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_a04503w064.u32",
        size: 0x800000,
        crc32: 0xBFD5CFE3,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DMNFRNTPCB_5: &[RomEntry] = &[
    RomEntry {
        name: "igs_b04501w064.u40",
        size: 0x800000,
        crc32: 0x29320B7D,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_b04502w016.u41",
        size: 0x200000,
        crc32: 0x578C00E9,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DMNFRNTPCB_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "igs_w04501b064.u8",
        size: 0x800000,
        crc32: 0x3AB58137,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static REGIONS_DMNFRNTPCB: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_DMNFRNTPCB_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_DMNFRNTPCB_1 },
    RomRegionDesc {
        name: "user1",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: ROMS_DMNFRNTPCB_2,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_DMNFRNTPCB_3,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_DMNFRNTPCB_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_DMNFRNTPCB_5,
    },
    RomRegionDesc {
        name: "ics",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_DMNFRNTPCB_6,
    },
];
static DESC_DMNFRNTPCB: RomSetDesc = RomSetDesc {
    shortname: "dmnfrntpcb",
    parent: Some("dmnfrnt"),
    bios: Some("pgm"),
    description: "Demon Front V1.1 / Moyu Zhanxian V1.1 (68k label V107KR, ROM M107KR 11/03/03) (ARM label V106KR, ROM 10/16/03 S106KR) (JAMMA PCB)",
    year: "2002",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DMNFRNTPCB,
};
static ROMS_DDP3_0: &[RomEntry] = &[
    RomEntry {
        name: "ddp3_bios.u37",
        size: 0x80000,
        crc32: 0xB3CC5C8F,
        offset: 0x0,
        flags: RomFlags::SWAP_16,
    },
    RomEntry {
        name: "ddp3_v101_16m.u36",
        size: 0x200000,
        crc32: 0xFBA2180E,
        offset: 0x100000,
        flags: RomFlags::SWAP_16,
    },
];
static ROMS_DDP3_1: &[RomEntry] = &[RomEntry {
    name: "ddp3_igs027a.bin",
    size: 0x4000,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
}];
static ROMS_DDP3_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "cave_t04401w064.u19",
        size: 0x800000,
        crc32: 0x3A95F19C,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDP3_3: &[RomEntry] = &[
    RomEntry {
        name: "cave_a04401w064.u7",
        size: 0x800000,
        crc32: 0xED229794,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cave_a04402w064.u8",
        size: 0x800000,
        crc32: 0x752167B0,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDP3_4: &[RomEntry] = &[RomEntry {
    name: "cave_b04401w064.u1",
    size: 0x800000,
    crc32: 0x17731C9D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDP3_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "cave_m04401b032.u17",
        size: 0x400000,
        crc32: 0x5A0DBD76,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDP3_6: &[RomEntry] = &[RomEntry {
    name: "ddp3_defaults.nv",
    size: 0x20000,
    crc32: 0x571E96C0,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static REGIONS_DDP3: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x600000, fill_byte: 0x00, entries: ROMS_DDP3_0 },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_DDP3_1 },
    RomRegionDesc { name: "igs023", total_size: 0xa00000, fill_byte: 0x00, entries: ROMS_DDP3_2 },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_DDP3_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_DDP3_4,
    },
    RomRegionDesc { name: "ics", total_size: 0x1000000, fill_byte: 0x00, entries: ROMS_DDP3_5 },
    RomRegionDesc { name: "sram", total_size: 0x20000, fill_byte: 0x00, entries: ROMS_DDP3_6 },
];
static DESC_DDP3: RomSetDesc = RomSetDesc {
    shortname: "ddp3",
    parent: None,
    bios: Some("pgm"),
    description: "DoDonPachi III (World, 2002.05.15 Master Ver)",
    year: "2002",
    manufacturer: "Cave (AMI license)",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_V,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DDP3,
};
static ROMS_DDPDOJ_0: &[RomEntry] = &[
    RomEntry {
        name: "ddp3_bios.u37",
        size: 0x80000,
        crc32: 0xB3CC5C8F,
        offset: 0x0,
        flags: RomFlags::SWAP_16,
    },
    RomEntry {
        name: "ddp3_v101.u36",
        size: 0x200000,
        crc32: 0x195B5C1E,
        offset: 0x100000,
        flags: RomFlags::SWAP_16,
    },
];
static ROMS_DDPDOJ_1: &[RomEntry] = &[RomEntry {
    name: "ddp3_igs027a.bin",
    size: 0x4000,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
}];
static ROMS_DDPDOJ_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "cave_t04401w064.u19",
        size: 0x800000,
        crc32: 0x3A95F19C,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDPDOJ_3: &[RomEntry] = &[
    RomEntry {
        name: "cave_a04401w064.u7",
        size: 0x800000,
        crc32: 0xED229794,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cave_a04402w064.u8",
        size: 0x800000,
        crc32: 0x752167B0,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDPDOJ_4: &[RomEntry] = &[RomEntry {
    name: "cave_b04401w064.u1",
    size: 0x800000,
    crc32: 0x17731C9D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDPDOJ_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "cave_m04401b032.u17",
        size: 0x400000,
        crc32: 0x5A0DBD76,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDPDOJ_6: &[RomEntry] = &[RomEntry {
    name: "ddp3_defaults.nv",
    size: 0x20000,
    crc32: 0x571E96C0,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static REGIONS_DDPDOJ: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_DDPDOJ_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_DDPDOJ_1 },
    RomRegionDesc { name: "igs023", total_size: 0xa00000, fill_byte: 0x00, entries: ROMS_DDPDOJ_2 },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_DDPDOJ_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_DDPDOJ_4,
    },
    RomRegionDesc { name: "ics", total_size: 0x1000000, fill_byte: 0x00, entries: ROMS_DDPDOJ_5 },
    RomRegionDesc { name: "sram", total_size: 0x20000, fill_byte: 0x00, entries: ROMS_DDPDOJ_6 },
];
static DESC_DDPDOJ: RomSetDesc = RomSetDesc {
    shortname: "ddpdoj",
    parent: Some("ddp3"),
    bios: Some("pgm"),
    description: "DoDonPachi Dai-Ou-Jou (Japan, 2002.04.05.Master Ver, 68k Label V101)",
    year: "2002",
    manufacturer: "Cave (AMI license)",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_V,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DDPDOJ,
};
static ROMS_DDPDOJA_0: &[RomEntry] = &[
    RomEntry {
        name: "ddp3_bios.u37",
        size: 0x80000,
        crc32: 0xB3CC5C8F,
        offset: 0x0,
        flags: RomFlags::SWAP_16,
    },
    RomEntry {
        name: "ddp3_d_d_1_0.u36",
        size: 0x200000,
        crc32: 0x5D3F85BA,
        offset: 0x100000,
        flags: RomFlags::SWAP_16,
    },
];
static ROMS_DDPDOJA_1: &[RomEntry] = &[RomEntry {
    name: "ddp3_igs027a.bin",
    size: 0x4000,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
}];
static ROMS_DDPDOJA_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "cave_t04401w064.u19",
        size: 0x800000,
        crc32: 0x3A95F19C,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDPDOJA_3: &[RomEntry] = &[
    RomEntry {
        name: "cave_a04401w064.u7",
        size: 0x800000,
        crc32: 0xED229794,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cave_a04402w064.u8",
        size: 0x800000,
        crc32: 0x752167B0,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDPDOJA_4: &[RomEntry] = &[RomEntry {
    name: "cave_b04401w064.u1",
    size: 0x800000,
    crc32: 0x17731C9D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDPDOJA_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "cave_m04401b032.u17",
        size: 0x400000,
        crc32: 0x5A0DBD76,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDPDOJA_6: &[RomEntry] = &[RomEntry {
    name: "ddp3_defaults.nv",
    size: 0x20000,
    crc32: 0x571E96C0,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static REGIONS_DDPDOJA: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_DDPDOJA_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_DDPDOJA_1 },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_DDPDOJA_2,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_DDPDOJA_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_DDPDOJA_4,
    },
    RomRegionDesc { name: "ics", total_size: 0x1000000, fill_byte: 0x00, entries: ROMS_DDPDOJA_5 },
    RomRegionDesc { name: "sram", total_size: 0x20000, fill_byte: 0x00, entries: ROMS_DDPDOJA_6 },
];
static DESC_DDPDOJA: RomSetDesc = RomSetDesc {
    shortname: "ddpdoja",
    parent: Some("ddp3"),
    bios: Some("pgm"),
    description: "DoDonPachi Dai-Ou-Jou (Japan, 2002.04.05.Master Ver, 68k Label V100)",
    year: "2002",
    manufacturer: "Cave (AMI license)",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_V,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DDPDOJA,
};
static ROMS_DDPDOJB_0: &[RomEntry] = &[
    RomEntry {
        name: "ddp3_bios.u37",
        size: 0x80000,
        crc32: 0xB3CC5C8F,
        offset: 0x0,
        flags: RomFlags::SWAP_16,
    },
    RomEntry {
        name: "dd_v100.u36",
        size: 0x200000,
        crc32: 0x7DA0C1E4,
        offset: 0x100000,
        flags: RomFlags::SWAP_16,
    },
];
static ROMS_DDPDOJB_1: &[RomEntry] = &[RomEntry {
    name: "ddp3_igs027a.bin",
    size: 0x4000,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
}];
static ROMS_DDPDOJB_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "cave_t04401w064.u19",
        size: 0x800000,
        crc32: 0x3A95F19C,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDPDOJB_3: &[RomEntry] = &[
    RomEntry {
        name: "cave_a04401w064.u7",
        size: 0x800000,
        crc32: 0xED229794,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cave_a04402w064.u8",
        size: 0x800000,
        crc32: 0x752167B0,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDPDOJB_4: &[RomEntry] = &[RomEntry {
    name: "cave_b04401w064.u1",
    size: 0x800000,
    crc32: 0x17731C9D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDPDOJB_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "cave_m04401b032.u17",
        size: 0x400000,
        crc32: 0x5A0DBD76,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDPDOJB_6: &[RomEntry] = &[RomEntry {
    name: "ddp3_defaults.nv",
    size: 0x20000,
    crc32: 0x571E96C0,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static REGIONS_DDPDOJB: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_DDPDOJB_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_DDPDOJB_1 },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_DDPDOJB_2,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_DDPDOJB_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_DDPDOJB_4,
    },
    RomRegionDesc { name: "ics", total_size: 0x1000000, fill_byte: 0x00, entries: ROMS_DDPDOJB_5 },
    RomRegionDesc { name: "sram", total_size: 0x20000, fill_byte: 0x00, entries: ROMS_DDPDOJB_6 },
];
static DESC_DDPDOJB: RomSetDesc = RomSetDesc {
    shortname: "ddpdojb",
    parent: Some("ddp3"),
    bios: Some("pgm"),
    description: "DoDonPachi Dai-Ou-Jou (Japan, 2002.04.05 Master Ver)",
    year: "2002",
    manufacturer: "Cave (AMI license)",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_V,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DDPDOJB,
};
static ROMS_DDPDOJP_0: &[RomEntry] = &[
    RomEntry {
        name: "pgmbios.u20.27c210",
        size: 0x20000,
        crc32: 0x1D2A7C15,
        offset: 0x0,
        flags: RomFlags::SWAP_16,
    },
    RomEntry {
        name: "ca008.cod_prom.u13.27c322",
        size: 0x400000,
        crc32: 0x2BA7FA3B,
        offset: 0x100000,
        flags: RomFlags::SWAP_16,
    },
];
static ROMS_DDPDOJP_1: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "fnt_cg.0_cgrom0.u8.27c322",
        size: 0x400000,
        crc32: 0x1805E198,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "fnt_cg.1_cgrom1.u10.27c322",
        size: 0x400000,
        crc32: 0xF06CE99C,
        offset: 0x580000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDPDOJP_2: &[RomEntry] = &[
    RomEntry {
        name: "sp_cg.0_imcs0.u11.27c322",
        size: 0x400000,
        crc32: 0xC66BDD8E,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sp_cg.1_imcs1.u13.27c322",
        size: 0x400000,
        crc32: 0xD30EAC89,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sp_cg.2_imcs2.u15.27c322",
        size: 0x400000,
        crc32: 0xF31B010E,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sp_cg.3_imcs3.u17.27c322",
        size: 0x400000,
        crc32: 0x01EC23F5,
        offset: 0xc00000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDPDOJP_3: &[RomEntry] = &[
    RomEntry {
        name: "sp_mp.0_bitcs0.u5.27c322",
        size: 0x400000,
        crc32: 0xE30494A4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "sp_mp.1_bitcs1.u6.27c322",
        size: 0x400000,
        crc32: 0x0239DAEC,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDPDOJP_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "sndmask.rom_mcs1.u3.27c322",
        size: 0x400000,
        crc32: 0x5A0DBD76,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDPDOJP_5: &[RomEntry] = &[RomEntry {
    name: "ddp3_defaults.nv",
    size: 0x20000,
    crc32: 0x571E96C0,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static REGIONS_DDPDOJP: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_DDPDOJP_0,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_DDPDOJP_1,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_DDPDOJP_2,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_DDPDOJP_3,
    },
    RomRegionDesc { name: "ics", total_size: 0x1000000, fill_byte: 0x00, entries: ROMS_DDPDOJP_4 },
    RomRegionDesc { name: "sram", total_size: 0x20000, fill_byte: 0x00, entries: ROMS_DDPDOJP_5 },
];
static DESC_DDPDOJP: RomSetDesc = RomSetDesc {
    shortname: "ddpdojp",
    parent: Some("ddp3"),
    bios: Some("pgm"),
    description: "DoDonPachi Dai-Ou-Jou (Japan, 2002.04.05 Master Ver, location test)",
    year: "2002",
    manufacturer: "Cave (AMI license)",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_V,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DDPDOJP,
};
static ROMS_DDPDOJBLK_0: &[RomEntry] = &[
    RomEntry {
        name: "ddp3_bios.u37",
        size: 0x80000,
        crc32: 0xB3CC5C8F,
        offset: 0x0,
        flags: RomFlags::SWAP_16,
    },
    RomEntry {
        name: "ddb10_10_8_434f.u45",
        size: 0x200000,
        crc32: 0xD21561DB,
        offset: 0x100000,
        flags: RomFlags::SWAP_16,
    },
];
static ROMS_DDPDOJBLK_1: &[RomEntry] = &[RomEntry {
    name: "ddp3_igs027a.bin",
    size: 0x4000,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
}];
static ROMS_DDPDOJBLK_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "cave_t04401w064.u19",
        size: 0x800000,
        crc32: 0x3A95F19C,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDPDOJBLK_3: &[RomEntry] = &[
    RomEntry {
        name: "cave_a04401w064.u7",
        size: 0x800000,
        crc32: 0xED229794,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cave_a04402w064.u8",
        size: 0x800000,
        crc32: 0x752167B0,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDPDOJBLK_4: &[RomEntry] = &[RomEntry {
    name: "cave_b04401w064.u1",
    size: 0x800000,
    crc32: 0x17731C9D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDPDOJBLK_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "cave_m04401b032.u17",
        size: 0x400000,
        crc32: 0x5A0DBD76,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDPDOJBLK_6: &[RomEntry] = &[RomEntry {
    name: "ddp3blk_defaults.nv",
    size: 0x20000,
    crc32: 0xC2282720,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static REGIONS_DDPDOJBLK: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_DDPDOJBLK_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_DDPDOJBLK_1 },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_DDPDOJBLK_2,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_DDPDOJBLK_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_DDPDOJBLK_4,
    },
    RomRegionDesc {
        name: "ics",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_DDPDOJBLK_5,
    },
    RomRegionDesc { name: "sram", total_size: 0x20000, fill_byte: 0x00, entries: ROMS_DDPDOJBLK_6 },
];
static DESC_DDPDOJBLK: RomSetDesc = RomSetDesc {
    shortname: "ddpdojblk",
    parent: Some("ddp3"),
    bios: Some("pgm"),
    description: "DoDonPachi Dai-Ou-Jou Black Label (Japan, 2002.10.07.Black Ver, newer)",
    year: "2002",
    manufacturer: "Cave (AMI license)",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_V,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DDPDOJBLK,
};
static ROMS_DDPDOJBLKA_0: &[RomEntry] = &[
    RomEntry {
        name: "ddp3_bios.u37",
        size: 0x80000,
        crc32: 0xB3CC5C8F,
        offset: 0x0,
        flags: RomFlags::SWAP_16,
    },
    RomEntry {
        name: "ddb_1dot.u45",
        size: 0x200000,
        crc32: 0x265F26CD,
        offset: 0x100000,
        flags: RomFlags::SWAP_16,
    },
];
static ROMS_DDPDOJBLKA_1: &[RomEntry] = &[RomEntry {
    name: "ddp3_igs027a.bin",
    size: 0x4000,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
}];
static ROMS_DDPDOJBLKA_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "cave_t04401w064.u19",
        size: 0x800000,
        crc32: 0x3A95F19C,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDPDOJBLKA_3: &[RomEntry] = &[
    RomEntry {
        name: "cave_a04401w064.u7",
        size: 0x800000,
        crc32: 0xED229794,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cave_a04402w064.u8",
        size: 0x800000,
        crc32: 0x752167B0,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDPDOJBLKA_4: &[RomEntry] = &[RomEntry {
    name: "cave_b04401w064.u1",
    size: 0x800000,
    crc32: 0x17731C9D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDPDOJBLKA_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "cave_m04401b032.u17",
        size: 0x400000,
        crc32: 0x5A0DBD76,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDPDOJBLKA_6: &[RomEntry] = &[RomEntry {
    name: "ddp3blk_defaults.nv",
    size: 0x20000,
    crc32: 0xA1651904,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static REGIONS_DDPDOJBLKA: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_DDPDOJBLKA_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_DDPDOJBLKA_1 },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_DDPDOJBLKA_2,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_DDPDOJBLKA_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_DDPDOJBLKA_4,
    },
    RomRegionDesc {
        name: "ics",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_DDPDOJBLKA_5,
    },
    RomRegionDesc {
        name: "sram",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROMS_DDPDOJBLKA_6,
    },
];
static DESC_DDPDOJBLKA: RomSetDesc = RomSetDesc {
    shortname: "ddpdojblka",
    parent: Some("ddp3"),
    bios: Some("pgm"),
    description: "DoDonPachi Dai-Ou-Jou Black Label (Japan, 2002.10.07.Black Ver, older)",
    year: "2002",
    manufacturer: "Cave (AMI license)",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_V,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DDPDOJBLKA,
};
static ROMS_DDPDOJBLKB_0: &[RomEntry] = &[
    RomEntry {
        name: "ddp3_bios.u37",
        size: 0x80000,
        crc32: 0xB3CC5C8F,
        offset: 0x0,
        flags: RomFlags::SWAP_16,
    },
    RomEntry {
        name: "ddb10.u45",
        size: 0x200000,
        crc32: 0x72B35510,
        offset: 0x100000,
        flags: RomFlags::SWAP_16,
    },
];
static ROMS_DDPDOJBLKB_1: &[RomEntry] = &[RomEntry {
    name: "ddp3_igs027a.bin",
    size: 0x4000,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
}];
static ROMS_DDPDOJBLKB_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "cave_t04401w064.u19",
        size: 0x800000,
        crc32: 0x3A95F19C,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDPDOJBLKB_3: &[RomEntry] = &[
    RomEntry {
        name: "cave_a04401w064.u7",
        size: 0x800000,
        crc32: 0xED229794,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cave_a04402w064.u8",
        size: 0x800000,
        crc32: 0x752167B0,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDPDOJBLKB_4: &[RomEntry] = &[RomEntry {
    name: "cave_b04401w064.u1",
    size: 0x800000,
    crc32: 0x17731C9D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDPDOJBLKB_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "cave_m04401b032.u17",
        size: 0x400000,
        crc32: 0x5A0DBD76,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDPDOJBLKB_6: &[RomEntry] = &[RomEntry {
    name: "ddp3blk_defaults.nv",
    size: 0x20000,
    crc32: 0xA1651904,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static REGIONS_DDPDOJBLKB: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_DDPDOJBLKB_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_DDPDOJBLKB_1 },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_DDPDOJBLKB_2,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_DDPDOJBLKB_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_DDPDOJBLKB_4,
    },
    RomRegionDesc {
        name: "ics",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_DDPDOJBLKB_5,
    },
    RomRegionDesc {
        name: "sram",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROMS_DDPDOJBLKB_6,
    },
];
static DESC_DDPDOJBLKB: RomSetDesc = RomSetDesc {
    shortname: "ddpdojblkb",
    parent: Some("ddp3"),
    bios: Some("pgm"),
    description: "DoDonPachi Dai-Ou-Jou Black Label (Japan, 2002.10.07 Black Ver)",
    year: "2002",
    manufacturer: "Cave (AMI license)",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_V,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DDPDOJBLKB,
};
static ROMS_DDPDOJBLKBL_0: &[RomEntry] = &[RomEntry {
    name: "ddp_doj_u1.bin",
    size: 0x400000,
    crc32: 0xEB4AB06A,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_DDPDOJBLKBL_1: &[RomEntry] = &[RomEntry {
    name: "kovsh_v100_china.asic",
    size: 0x4000,
    crc32: 0x0F09A5C1,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDPDOJBLKBL_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "t04401w064.u19",
        size: 0x800000,
        crc32: 0x3A95F19C,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDPDOJBLKBL_3: &[RomEntry] = &[
    RomEntry {
        name: "a04401w064.u7",
        size: 0x800000,
        crc32: 0xED229794,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a04402w064.u8",
        size: 0x800000,
        crc32: 0x752167B0,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDPDOJBLKBL_4: &[RomEntry] = &[RomEntry {
    name: "b04401w064_corrupt.u1",
    size: 0x800000,
    crc32: 0x8CBFF066,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DDPDOJBLKBL_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "m04401b032.u17",
        size: 0x400000,
        crc32: 0x5A0DBD76,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DDPDOJBLKBL_6: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_DDPDOJBLKBL: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_DDPDOJBLKBL_0,
    },
    RomRegionDesc {
        name: "prot",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: ROMS_DDPDOJBLKBL_1,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_DDPDOJBLKBL_2,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_DDPDOJBLKBL_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_DDPDOJBLKBL_4,
    },
    RomRegionDesc {
        name: "ics",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_DDPDOJBLKBL_5,
    },
    RomRegionDesc {
        name: "bios",
        total_size: 0x20000,
        fill_byte: 0xFF,
        entries: ROMS_DDPDOJBLKBL_6,
    },
];
static DESC_DDPDOJBLKBL: RomSetDesc = RomSetDesc {
    shortname: "ddpdojblkbl",
    parent: Some("ddp3"),
    bios: Some("pgm"),
    description: "DoDonPachi Dai-Ou-Jou Black Label (Japan, 2002.10.07 Black Ver., bootleg Knights of Valour Super Heroes conversion)",
    year: "2012",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_V,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DDPDOJBLKBL,
};
static ROMS_KET_0: &[RomEntry] = &[RomEntry {
    name: "ketsui_v100.u38",
    size: 0x200000,
    crc32: 0xDFE62F3B,
    offset: 0x0,
    flags: RomFlags::SWAP_16,
}];
static ROMS_KET_1: &[RomEntry] = &[RomEntry {
    name: "ket_igs027a.bin",
    size: 0x4000,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
}];
static ROMS_KET_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "cave_t04701w064.u19",
        size: 0x800000,
        crc32: 0x2665B041,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KET_3: &[RomEntry] = &[
    RomEntry {
        name: "cave_a04701w064.u7",
        size: 0x800000,
        crc32: 0x5EF1B94B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cave_a04702w064.u8",
        size: 0x800000,
        crc32: 0x26D6DA7F,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KET_4: &[RomEntry] = &[RomEntry {
    name: "cave_b04701w064.u1",
    size: 0x800000,
    crc32: 0x1BEC008D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_KET_5: &[RomEntry] = &[RomEntry {
    name: "cave_m04701b032.u17",
    size: 0x400000,
    crc32: 0xB46E22D1,
    offset: 0x400000,
    flags: RomFlags::NONE,
}];
static ROMS_KET_6: &[RomEntry] = &[RomEntry {
    name: "ket_defaults.nv",
    size: 0x20000,
    crc32: 0x3CA892D8,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static REGIONS_KET: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x600000, fill_byte: 0x00, entries: ROMS_KET_0 },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_KET_1 },
    RomRegionDesc { name: "igs023", total_size: 0xa00000, fill_byte: 0x00, entries: ROMS_KET_2 },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_KET_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: ROMS_KET_4,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_KET_5 },
    RomRegionDesc { name: "sram", total_size: 0x20000, fill_byte: 0x00, entries: ROMS_KET_6 },
];
static DESC_KET: RomSetDesc = RomSetDesc {
    shortname: "ket",
    parent: None,
    bios: Some("pgm"),
    description: "Ketsui: Kizuna Jigoku Tachi (2003/01/01. Master Ver.)",
    year: "2002",
    manufacturer: "Cave (AMI license)",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_V,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KET,
};
static ROMS_KET1_0: &[RomEntry] = &[RomEntry {
    name: "ketsui_v100_alt_fill.u38",
    size: 0x200000,
    crc32: 0xE140F8A4,
    offset: 0x0,
    flags: RomFlags::SWAP_16,
}];
static ROMS_KET1_1: &[RomEntry] = &[RomEntry {
    name: "ket_igs027a.bin",
    size: 0x4000,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
}];
static ROMS_KET1_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "cave_t04701w064.u19",
        size: 0x800000,
        crc32: 0x2665B041,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KET1_3: &[RomEntry] = &[
    RomEntry {
        name: "cave_a04701w064.u7",
        size: 0x800000,
        crc32: 0x5EF1B94B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cave_a04702w064.u8",
        size: 0x800000,
        crc32: 0x26D6DA7F,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KET1_4: &[RomEntry] = &[RomEntry {
    name: "cave_b04701w064.u1",
    size: 0x800000,
    crc32: 0x1BEC008D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_KET1_5: &[RomEntry] = &[RomEntry {
    name: "cave_m04701b032.u17",
    size: 0x400000,
    crc32: 0xB46E22D1,
    offset: 0x400000,
    flags: RomFlags::NONE,
}];
static ROMS_KET1_6: &[RomEntry] = &[RomEntry {
    name: "ket_defaults.nv",
    size: 0x20000,
    crc32: 0x3CA892D8,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static REGIONS_KET1: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x600000, fill_byte: 0x00, entries: ROMS_KET1_0 },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_KET1_1 },
    RomRegionDesc { name: "igs023", total_size: 0xa00000, fill_byte: 0x00, entries: ROMS_KET1_2 },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_KET1_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: ROMS_KET1_4,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_KET1_5 },
    RomRegionDesc { name: "sram", total_size: 0x20000, fill_byte: 0x00, entries: ROMS_KET1_6 },
];
static DESC_KET1: RomSetDesc = RomSetDesc {
    shortname: "ket1",
    parent: Some("ket"),
    bios: Some("pgm"),
    description: "Ketsui: Kizuna Jigoku Tachi (2003/01/01. Master Ver.) (alt ROM fill)",
    year: "2002",
    manufacturer: "Cave (AMI license)",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_V,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KET1,
};
static ROMS_KETA_0: &[RomEntry] = &[RomEntry {
    name: "ketsui_prg_revised.bin",
    size: 0x200000,
    crc32: 0x69FCF5EB,
    offset: 0x0,
    flags: RomFlags::SWAP_16,
}];
static ROMS_KETA_1: &[RomEntry] = &[RomEntry {
    name: "ket_igs027a.bin",
    size: 0x4000,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
}];
static ROMS_KETA_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "cave_t04701w064.u19",
        size: 0x800000,
        crc32: 0x2665B041,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KETA_3: &[RomEntry] = &[
    RomEntry {
        name: "cave_a04701w064.u7",
        size: 0x800000,
        crc32: 0x5EF1B94B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cave_a04702w064.u8",
        size: 0x800000,
        crc32: 0x26D6DA7F,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KETA_4: &[RomEntry] = &[RomEntry {
    name: "cave_b04701w064.u1",
    size: 0x800000,
    crc32: 0x1BEC008D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_KETA_5: &[RomEntry] = &[RomEntry {
    name: "cave_m04701b032.u17",
    size: 0x400000,
    crc32: 0xB46E22D1,
    offset: 0x400000,
    flags: RomFlags::NONE,
}];
static ROMS_KETA_6: &[RomEntry] = &[RomEntry {
    name: "ket_defaults.nv",
    size: 0x20000,
    crc32: 0x3CA892D8,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static REGIONS_KETA: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x600000, fill_byte: 0x00, entries: ROMS_KETA_0 },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_KETA_1 },
    RomRegionDesc { name: "igs023", total_size: 0xa00000, fill_byte: 0x00, entries: ROMS_KETA_2 },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_KETA_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: ROMS_KETA_4,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_KETA_5 },
    RomRegionDesc { name: "sram", total_size: 0x20000, fill_byte: 0x00, entries: ROMS_KETA_6 },
];
static DESC_KETA: RomSetDesc = RomSetDesc {
    shortname: "keta",
    parent: Some("ket"),
    bios: Some("pgm"),
    description: "Ketsui: Kizuna Jigoku Tachi (2003/01/01 Master Ver.)",
    year: "2002",
    manufacturer: "Cave (AMI license)",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_V,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KETA,
};
static ROMS_KETB_0: &[RomEntry] = &[RomEntry {
    name: "ketsui_prg_original.bin",
    size: 0x200000,
    crc32: 0xCCA5E153,
    offset: 0x0,
    flags: RomFlags::SWAP_16,
}];
static ROMS_KETB_1: &[RomEntry] = &[RomEntry {
    name: "ket_igs027a.bin",
    size: 0x4000,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
}];
static ROMS_KETB_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "cave_t04701w064.u19",
        size: 0x800000,
        crc32: 0x2665B041,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KETB_3: &[RomEntry] = &[
    RomEntry {
        name: "cave_a04701w064.u7",
        size: 0x800000,
        crc32: 0x5EF1B94B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cave_a04702w064.u8",
        size: 0x800000,
        crc32: 0x26D6DA7F,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KETB_4: &[RomEntry] = &[RomEntry {
    name: "cave_b04701w064.u1",
    size: 0x800000,
    crc32: 0x1BEC008D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_KETB_5: &[RomEntry] = &[RomEntry {
    name: "cave_m04701b032.u17",
    size: 0x400000,
    crc32: 0xB46E22D1,
    offset: 0x400000,
    flags: RomFlags::NONE,
}];
static ROMS_KETB_6: &[RomEntry] = &[RomEntry {
    name: "ket_defaults.nv",
    size: 0x20000,
    crc32: 0x3CA892D8,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static REGIONS_KETB: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x600000, fill_byte: 0x00, entries: ROMS_KETB_0 },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_KETB_1 },
    RomRegionDesc { name: "igs023", total_size: 0xa00000, fill_byte: 0x00, entries: ROMS_KETB_2 },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_KETB_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: ROMS_KETB_4,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_KETB_5 },
    RomRegionDesc { name: "sram", total_size: 0x20000, fill_byte: 0x00, entries: ROMS_KETB_6 },
];
static DESC_KETB: RomSetDesc = RomSetDesc {
    shortname: "ketb",
    parent: Some("ket"),
    bios: Some("pgm"),
    description: "Ketsui: Kizuna Jigoku Tachi (2003/01/01 Master Ver)",
    year: "2002",
    manufacturer: "Cave (AMI license)",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_V,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KETB,
};
static ROMS_KETBL_0: &[RomEntry] = &[RomEntry {
    name: "ketsui_u1.bin",
    size: 0x400000,
    crc32: 0x391767B4,
    offset: 0x0,
    flags: RomFlags::SWAP_16,
}];
static ROMS_KETBL_1: &[RomEntry] = &[RomEntry {
    name: "ddp2_igs027a_japan.bin",
    size: 0x4000,
    crc32: 0x742D34D2,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_KETBL_2: &[RomEntry] = &[RomEntry {
    name: "v100.u23",
    size: 0x20000,
    crc32: 0x06C3DD29,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_KETBL_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "t04701w064.u19",
        size: 0x800000,
        crc32: 0x2665B041,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KETBL_4: &[RomEntry] = &[
    RomEntry {
        name: "a04701w064.u7",
        size: 0x800000,
        crc32: 0x5EF1B94B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a04702w064.u8",
        size: 0x800000,
        crc32: 0x26D6DA7F,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KETBL_5: &[RomEntry] = &[RomEntry {
    name: "b04701w064.u1",
    size: 0x800000,
    crc32: 0x1BEC008D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_KETBL_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "m04701b032.u17",
        size: 0x400000,
        crc32: 0xB46E22D1,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KETBL_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_KETBL: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x600000, fill_byte: 0x00, entries: ROMS_KETBL_0 },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_KETBL_1 },
    RomRegionDesc { name: "user1", total_size: 0x400000, fill_byte: 0x00, entries: ROMS_KETBL_2 },
    RomRegionDesc { name: "igs023", total_size: 0xa00000, fill_byte: 0x00, entries: ROMS_KETBL_3 },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_KETBL_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: ROMS_KETBL_5,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_KETBL_6 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_KETBL_7 },
];
static DESC_KETBL: RomSetDesc = RomSetDesc {
    shortname: "ketbl",
    parent: Some("ket"),
    bios: Some("pgm"),
    description: "Ketsui: Kizuna Jigoku Tachi (2003/01/01. Master Ver., bootleg cartridge conversion)",
    year: "2002",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_V,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KETBL,
};
static ROMS_KETIKD_0: &[RomEntry] = &[RomEntry {
    name: "ketsui_v100_ikd.u38",
    size: 0x200000,
    crc32: 0xDFA8A180,
    offset: 0x0,
    flags: RomFlags::SWAP_16,
}];
static ROMS_KETIKD_1: &[RomEntry] = &[RomEntry {
    name: "ket_igs027a.bin",
    size: 0x4000,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
}];
static ROMS_KETIKD_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "cave_t04701w064.u19",
        size: 0x800000,
        crc32: 0x2665B041,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KETIKD_3: &[RomEntry] = &[
    RomEntry {
        name: "cave_a04701w064.u7",
        size: 0x800000,
        crc32: 0x5EF1B94B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cave_a04702w064.u8",
        size: 0x800000,
        crc32: 0x26D6DA7F,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KETIKD_4: &[RomEntry] = &[RomEntry {
    name: "cave_b04701w064.u1",
    size: 0x800000,
    crc32: 0x1BEC008D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_KETIKD_5: &[RomEntry] = &[RomEntry {
    name: "cave_m04701b032.u17",
    size: 0x400000,
    crc32: 0xB46E22D1,
    offset: 0x400000,
    flags: RomFlags::NONE,
}];
static ROMS_KETIKD_6: &[RomEntry] = &[RomEntry {
    name: "ket_defaults.nv",
    size: 0x20000,
    crc32: 0x3CA892D8,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static REGIONS_KETIKD: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_KETIKD_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_KETIKD_1 },
    RomRegionDesc { name: "igs023", total_size: 0xa00000, fill_byte: 0x00, entries: ROMS_KETIKD_2 },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_KETIKD_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: ROMS_KETIKD_4,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_KETIKD_5 },
    RomRegionDesc { name: "sram", total_size: 0x20000, fill_byte: 0x00, entries: ROMS_KETIKD_6 },
];
static DESC_KETIKD: RomSetDesc = RomSetDesc {
    shortname: "ketikd",
    parent: Some("ket"),
    bios: Some("pgm"),
    description: "Ketsui: Kizuna Jigoku Tachi (IKD 2007 Special - 2007 Cave Matsuri Version)",
    year: "2007",
    manufacturer: "Cave (AMI license)",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_V,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KETIKD,
};
static ROMS_KETARR_0: &[RomEntry] = &[RomEntry {
    name: "ketarr17_v100.u38",
    size: 0x200000,
    crc32: 0x2CB80B89,
    offset: 0x0,
    flags: RomFlags::SWAP_16,
}];
static ROMS_KETARR_1: &[RomEntry] = &[RomEntry {
    name: "ket_igs027a.bin",
    size: 0x4000,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
}];
static ROMS_KETARR_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "cave_t04701w064.u19",
        size: 0x800000,
        crc32: 0x2665B041,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KETARR_3: &[RomEntry] = &[
    RomEntry {
        name: "cave_a04701w064.u7",
        size: 0x800000,
        crc32: 0x5EF1B94B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cave_a04702w064.u8",
        size: 0x800000,
        crc32: 0x26D6DA7F,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KETARR_4: &[RomEntry] = &[RomEntry {
    name: "cave_b04701w064.u1",
    size: 0x800000,
    crc32: 0x1BEC008D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_KETARR_5: &[RomEntry] = &[RomEntry {
    name: "cave_m04701b032.u17",
    size: 0x400000,
    crc32: 0xB46E22D1,
    offset: 0x400000,
    flags: RomFlags::NONE,
}];
static ROMS_KETARR_6: &[RomEntry] = &[RomEntry {
    name: "ket_defaults.nv",
    size: 0x20000,
    crc32: 0x3CA892D8,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static REGIONS_KETARR: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_KETARR_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_KETARR_1 },
    RomRegionDesc { name: "igs023", total_size: 0xa00000, fill_byte: 0x00, entries: ROMS_KETARR_2 },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_KETARR_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: ROMS_KETARR_4,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_KETARR_5 },
    RomRegionDesc { name: "sram", total_size: 0x20000, fill_byte: 0x00, entries: ROMS_KETARR_6 },
];
static DESC_KETARR: RomSetDesc = RomSetDesc {
    shortname: "ketarr",
    parent: Some("ket"),
    bios: Some("pgm"),
    description: "Ketsui: Kizuna Jigoku Tachi (2014/07/16 ARRANGE 1.7 VER) (hack)",
    year: "2014",
    manufacturer: "hack (trap15)",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_V,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KETARR,
};
static ROMS_KETARR151_0: &[RomEntry] = &[RomEntry {
    name: "ketarr151_v100.u38",
    size: 0x200000,
    crc32: 0x2B7C030D,
    offset: 0x0,
    flags: RomFlags::SWAP_16,
}];
static ROMS_KETARR151_1: &[RomEntry] = &[RomEntry {
    name: "ket_igs027a.bin",
    size: 0x4000,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
}];
static ROMS_KETARR151_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "cave_t04701w064.u19",
        size: 0x800000,
        crc32: 0x2665B041,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KETARR151_3: &[RomEntry] = &[
    RomEntry {
        name: "cave_a04701w064.u7",
        size: 0x800000,
        crc32: 0x5EF1B94B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cave_a04702w064.u8",
        size: 0x800000,
        crc32: 0x26D6DA7F,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KETARR151_4: &[RomEntry] = &[RomEntry {
    name: "cave_b04701w064.u1",
    size: 0x800000,
    crc32: 0x1BEC008D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_KETARR151_5: &[RomEntry] = &[RomEntry {
    name: "cave_m04701b032.u17",
    size: 0x400000,
    crc32: 0xB46E22D1,
    offset: 0x400000,
    flags: RomFlags::NONE,
}];
static ROMS_KETARR151_6: &[RomEntry] = &[RomEntry {
    name: "ket_defaults.nv",
    size: 0x20000,
    crc32: 0x3CA892D8,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static REGIONS_KETARR151: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_KETARR151_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_KETARR151_1 },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_KETARR151_2,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_KETARR151_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: ROMS_KETARR151_4,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_KETARR151_5 },
    RomRegionDesc { name: "sram", total_size: 0x20000, fill_byte: 0x00, entries: ROMS_KETARR151_6 },
];
static DESC_KETARR151: RomSetDesc = RomSetDesc {
    shortname: "ketarr151",
    parent: Some("ket"),
    bios: Some("pgm"),
    description: "Ketsui: Kizuna Jigoku Tachi (2012/06/26 ARRANGE 1.51 VER) (hack)",
    year: "2012",
    manufacturer: "hack (trap15)",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_V,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KETARR151,
};
static ROMS_KETARR15_0: &[RomEntry] = &[RomEntry {
    name: "ketarr15_v100.u38",
    size: 0x200000,
    crc32: 0x552A7D95,
    offset: 0x0,
    flags: RomFlags::SWAP_16,
}];
static ROMS_KETARR15_1: &[RomEntry] = &[RomEntry {
    name: "ket_igs027a.bin",
    size: 0x4000,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
}];
static ROMS_KETARR15_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "cave_t04701w064.u19",
        size: 0x800000,
        crc32: 0x2665B041,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KETARR15_3: &[RomEntry] = &[
    RomEntry {
        name: "cave_a04701w064.u7",
        size: 0x800000,
        crc32: 0x5EF1B94B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cave_a04702w064.u8",
        size: 0x800000,
        crc32: 0x26D6DA7F,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KETARR15_4: &[RomEntry] = &[RomEntry {
    name: "cave_b04701w064.u1",
    size: 0x800000,
    crc32: 0x1BEC008D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_KETARR15_5: &[RomEntry] = &[RomEntry {
    name: "cave_m04701b032.u17",
    size: 0x400000,
    crc32: 0xB46E22D1,
    offset: 0x400000,
    flags: RomFlags::NONE,
}];
static ROMS_KETARR15_6: &[RomEntry] = &[RomEntry {
    name: "ket_defaults.nv",
    size: 0x20000,
    crc32: 0x3CA892D8,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static REGIONS_KETARR15: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_KETARR15_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_KETARR15_1 },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_KETARR15_2,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_KETARR15_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: ROMS_KETARR15_4,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_KETARR15_5 },
    RomRegionDesc { name: "sram", total_size: 0x20000, fill_byte: 0x00, entries: ROMS_KETARR15_6 },
];
static DESC_KETARR15: RomSetDesc = RomSetDesc {
    shortname: "ketarr15",
    parent: Some("ket"),
    bios: Some("pgm"),
    description: "Ketsui: Kizuna Jigoku Tachi (2012/06/26 ARRANGE 1.5 VER) (hack)",
    year: "2012",
    manufacturer: "hack (trap15)",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_V,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KETARR15,
};
static ROMS_KETARR10_0: &[RomEntry] = &[RomEntry {
    name: "ketarr_v100.u38",
    size: 0x200000,
    crc32: 0xD4C7A8AB,
    offset: 0x0,
    flags: RomFlags::SWAP_16,
}];
static ROMS_KETARR10_1: &[RomEntry] = &[RomEntry {
    name: "ket_igs027a.bin",
    size: 0x4000,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
}];
static ROMS_KETARR10_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "cave_t04701w064.u19",
        size: 0x800000,
        crc32: 0x2665B041,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KETARR10_3: &[RomEntry] = &[
    RomEntry {
        name: "cave_a04701w064.u7",
        size: 0x800000,
        crc32: 0x5EF1B94B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cave_a04702w064.u8",
        size: 0x800000,
        crc32: 0x26D6DA7F,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KETARR10_4: &[RomEntry] = &[RomEntry {
    name: "cave_b04701w064.u1",
    size: 0x800000,
    crc32: 0x1BEC008D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_KETARR10_5: &[RomEntry] = &[RomEntry {
    name: "cave_m04701b032.u17",
    size: 0x400000,
    crc32: 0xB46E22D1,
    offset: 0x400000,
    flags: RomFlags::NONE,
}];
static ROMS_KETARR10_6: &[RomEntry] = &[RomEntry {
    name: "ket_defaults.nv",
    size: 0x20000,
    crc32: 0x3CA892D8,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static REGIONS_KETARR10: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_KETARR10_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_KETARR10_1 },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_KETARR10_2,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_KETARR10_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: ROMS_KETARR10_4,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_KETARR10_5 },
    RomRegionDesc { name: "sram", total_size: 0x20000, fill_byte: 0x00, entries: ROMS_KETARR10_6 },
];
static DESC_KETARR10: RomSetDesc = RomSetDesc {
    shortname: "ketarr10",
    parent: Some("ket"),
    bios: Some("pgm"),
    description: "Ketsui: Kizuna Jigoku Tachi (2012/04/17 ARRANGE VER) (hack)",
    year: "2012",
    manufacturer: "hack (trap15)",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_V,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KETARR10,
};
static ROMS_KETARRS151_0: &[RomEntry] = &[RomEntry {
    name: "ketarrs151_v100.u38",
    size: 0x200000,
    crc32: 0x35C984E4,
    offset: 0x0,
    flags: RomFlags::SWAP_16,
}];
static ROMS_KETARRS151_1: &[RomEntry] = &[RomEntry {
    name: "ket_igs027a.bin",
    size: 0x4000,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
}];
static ROMS_KETARRS151_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "cave_t04701w064.u19",
        size: 0x800000,
        crc32: 0x2665B041,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KETARRS151_3: &[RomEntry] = &[
    RomEntry {
        name: "cave_a04701w064.u7",
        size: 0x800000,
        crc32: 0x5EF1B94B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cave_a04702w064.u8",
        size: 0x800000,
        crc32: 0x26D6DA7F,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KETARRS151_4: &[RomEntry] = &[RomEntry {
    name: "cave_b04701w064.u1",
    size: 0x800000,
    crc32: 0x1BEC008D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_KETARRS151_5: &[RomEntry] = &[RomEntry {
    name: "cave_m04701b032.u17",
    size: 0x400000,
    crc32: 0xB46E22D1,
    offset: 0x400000,
    flags: RomFlags::NONE,
}];
static ROMS_KETARRS151_6: &[RomEntry] = &[RomEntry {
    name: "ket_defaults.nv",
    size: 0x20000,
    crc32: 0x3CA892D8,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static REGIONS_KETARRS151: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_KETARRS151_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_KETARRS151_1 },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_KETARRS151_2,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_KETARRS151_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: ROMS_KETARRS151_4,
    },
    RomRegionDesc {
        name: "ics",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: ROMS_KETARRS151_5,
    },
    RomRegionDesc {
        name: "sram",
        total_size: 0x20000,
        fill_byte: 0x00,
        entries: ROMS_KETARRS151_6,
    },
];
static DESC_KETARRS151: RomSetDesc = RomSetDesc {
    shortname: "ketarrs151",
    parent: Some("ket"),
    bios: Some("pgm"),
    description: "Ketsui: Kizuna Jigoku Tachi (2012/06/27 MR.STOIC 1.51 VER) (hack)",
    year: "2012",
    manufacturer: "hack (trap15)",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_V,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KETARRS151,
};
static ROMS_KETARRS15_0: &[RomEntry] = &[RomEntry {
    name: "ketarrs15_v100.u38",
    size: 0x200000,
    crc32: 0xA95E71E0,
    offset: 0x0,
    flags: RomFlags::SWAP_16,
}];
static ROMS_KETARRS15_1: &[RomEntry] = &[RomEntry {
    name: "ket_igs027a.bin",
    size: 0x4000,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
}];
static ROMS_KETARRS15_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "cave_t04701w064.u19",
        size: 0x800000,
        crc32: 0x2665B041,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KETARRS15_3: &[RomEntry] = &[
    RomEntry {
        name: "cave_a04701w064.u7",
        size: 0x800000,
        crc32: 0x5EF1B94B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cave_a04702w064.u8",
        size: 0x800000,
        crc32: 0x26D6DA7F,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KETARRS15_4: &[RomEntry] = &[RomEntry {
    name: "cave_b04701w064.u1",
    size: 0x800000,
    crc32: 0x1BEC008D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_KETARRS15_5: &[RomEntry] = &[RomEntry {
    name: "cave_m04701b032.u17",
    size: 0x400000,
    crc32: 0xB46E22D1,
    offset: 0x400000,
    flags: RomFlags::NONE,
}];
static ROMS_KETARRS15_6: &[RomEntry] = &[RomEntry {
    name: "ket_defaults.nv",
    size: 0x20000,
    crc32: 0x3CA892D8,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static REGIONS_KETARRS15: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_KETARRS15_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_KETARRS15_1 },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_KETARRS15_2,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_KETARRS15_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: ROMS_KETARRS15_4,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_KETARRS15_5 },
    RomRegionDesc { name: "sram", total_size: 0x20000, fill_byte: 0x00, entries: ROMS_KETARRS15_6 },
];
static DESC_KETARRS15: RomSetDesc = RomSetDesc {
    shortname: "ketarrs15",
    parent: Some("ket"),
    bios: Some("pgm"),
    description: "Ketsui: Kizuna Jigoku Tachi (2012/06/27 MR.STOIC 1.5 VER) (hack)",
    year: "2012",
    manufacturer: "hack (trap15)",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_V,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KETARRS15,
};
static ROMS_KETARRF_0: &[RomEntry] = &[RomEntry {
    name: "ketarrf_v100.u38",
    size: 0x200000,
    crc32: 0x6AD17AA4,
    offset: 0x0,
    flags: RomFlags::SWAP_16,
}];
static ROMS_KETARRF_1: &[RomEntry] = &[RomEntry {
    name: "ket_igs027a.bin",
    size: 0x4000,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
}];
static ROMS_KETARRF_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "cave_t04701w064.u19",
        size: 0x800000,
        crc32: 0x2665B041,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KETARRF_3: &[RomEntry] = &[
    RomEntry {
        name: "cave_a04701w064.u7",
        size: 0x800000,
        crc32: 0x5EF1B94B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cave_a04702w064.u8",
        size: 0x800000,
        crc32: 0x26D6DA7F,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KETARRF_4: &[RomEntry] = &[RomEntry {
    name: "cave_b04701w064.u1",
    size: 0x800000,
    crc32: 0x1BEC008D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_KETARRF_5: &[RomEntry] = &[RomEntry {
    name: "cave_m04701b032.u17",
    size: 0x400000,
    crc32: 0xB46E22D1,
    offset: 0x400000,
    flags: RomFlags::NONE,
}];
static ROMS_KETARRF_6: &[RomEntry] = &[RomEntry {
    name: "ket_defaults.nv",
    size: 0x20000,
    crc32: 0x3CA892D8,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static REGIONS_KETARRF: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_KETARRF_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_KETARRF_1 },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_KETARRF_2,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_KETARRF_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: ROMS_KETARRF_4,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_KETARRF_5 },
    RomRegionDesc { name: "sram", total_size: 0x20000, fill_byte: 0x00, entries: ROMS_KETARRF_6 },
];
static DESC_KETARRF: RomSetDesc = RomSetDesc {
    shortname: "ketarrf",
    parent: Some("ket"),
    bios: Some("pgm"),
    description: "Ketsui: Kizuna Jigoku Tachi (2012/04/17 FAST. VER) (hack)",
    year: "2012",
    manufacturer: "hack (trap15)",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_V,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KETARRF,
};
static ROMS_ESPGAL_0: &[RomEntry] = &[RomEntry {
    name: "espgaluda_v100.u38",
    size: 0x200000,
    crc32: 0x08ECEC34,
    offset: 0x0,
    flags: RomFlags::SWAP_16,
}];
static ROMS_ESPGAL_1: &[RomEntry] = &[RomEntry {
    name: "espgal_igs027a.bin",
    size: 0x4000,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
}];
static ROMS_ESPGAL_2: &[RomEntry] = &[
    RomEntry {
        name: "t01s.u18",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "cave_t04801w064.u19",
        size: 0x800000,
        crc32: 0x6021C79E,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_ESPGAL_3: &[RomEntry] = &[
    RomEntry {
        name: "cave_a04801w064.u7",
        size: 0x800000,
        crc32: 0x26DD4932,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "cave_a04802w064.u8",
        size: 0x800000,
        crc32: 0x0E6BF7A9,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_ESPGAL_4: &[RomEntry] = &[RomEntry {
    name: "cave_b04801w064.u1",
    size: 0x800000,
    crc32: 0x98DCE13A,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_ESPGAL_5: &[RomEntry] = &[RomEntry {
    name: "cave_w04801b032.u17",
    size: 0x400000,
    crc32: 0x60298536,
    offset: 0x400000,
    flags: RomFlags::NONE,
}];
static REGIONS_ESPGAL: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_ESPGAL_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_ESPGAL_1 },
    RomRegionDesc { name: "igs023", total_size: 0xa00000, fill_byte: 0x00, entries: ROMS_ESPGAL_2 },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_ESPGAL_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: ROMS_ESPGAL_4,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_ESPGAL_5 },
];
static DESC_ESPGAL: RomSetDesc = RomSetDesc {
    shortname: "espgal",
    parent: None,
    bios: Some("pgm"),
    description: "Espgaluda (2003/10/15 Master Ver)",
    year: "2003",
    manufacturer: "Cave (AMI license)",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_V,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_ESPGAL,
};
static ROMS_ESPGALBL_0: &[RomEntry] = &[RomEntry {
    name: "espgaluda_u8.bin",
    size: 0x400000,
    crc32: 0x6A92DD52,
    offset: 0x0,
    flags: RomFlags::SWAP_16,
}];
static ROMS_ESPGALBL_1: &[RomEntry] = &[RomEntry {
    name: "ddp2_igs027a_japan.bin",
    size: 0x4000,
    crc32: 0x742D34D2,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_ESPGALBL_2: &[RomEntry] = &[RomEntry {
    name: "v100.u23",
    size: 0x20000,
    crc32: 0x06C3DD29,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_ESPGALBL_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "t04801w064.u19",
        size: 0x800000,
        crc32: 0x6021C79E,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_ESPGALBL_4: &[RomEntry] = &[
    RomEntry {
        name: "a04801w064.u7",
        size: 0x800000,
        crc32: 0x26DD4932,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a04802w064.u8",
        size: 0x800000,
        crc32: 0x0E6BF7A9,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_ESPGALBL_5: &[RomEntry] = &[RomEntry {
    name: "b04801w064.u1",
    size: 0x800000,
    crc32: 0x98DCE13A,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_ESPGALBL_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "w04801b032.u17",
        size: 0x400000,
        crc32: 0x60298536,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_ESPGALBL_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_ESPGALBL: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_ESPGALBL_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_ESPGALBL_1 },
    RomRegionDesc {
        name: "user1",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROMS_ESPGALBL_2,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_ESPGALBL_3,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_ESPGALBL_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: ROMS_ESPGALBL_5,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_ESPGALBL_6 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_ESPGALBL_7 },
];
static DESC_ESPGALBL: RomSetDesc = RomSetDesc {
    shortname: "espgalbl",
    parent: Some("espgal"),
    bios: Some("pgm"),
    description: "Espgaluda (2003/10/15 Master Ver, bootleg cartridge conversion)",
    year: "2003",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_V,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_ESPGALBL,
};
static ROMS_PUZZLI2_0: &[RomEntry] = &[RomEntry {
    name: "v100_u5.u5",
    size: 0x200000,
    crc32: 0x1ABB4595,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_PUZZLI2_1: &[RomEntry] = &[RomEntry {
    name: "puzzli2_igs027a.bin",
    size: 0x4000,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
}];
static ROMS_PUZZLI2_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t0900.u9",
        size: 0x200000,
        crc32: 0x70615611,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_PUZZLI2_3: &[RomEntry] = &[RomEntry {
    name: "pgm_a0900.u3",
    size: 0x400000,
    crc32: 0x14911251,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_PUZZLI2_4: &[RomEntry] = &[RomEntry {
    name: "pgm_b0900.u4",
    size: 0x200000,
    crc32: 0x6F0638B6,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_PUZZLI2_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m0900.u2",
        size: 0x400000,
        crc32: 0x9EA7AF2E,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_PUZZLI2_6: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_PUZZLI2: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_PUZZLI2_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0xFF, entries: ROMS_PUZZLI2_1 },
    RomRegionDesc {
        name: "igs023",
        total_size: 0x500000,
        fill_byte: 0x00,
        entries: ROMS_PUZZLI2_2,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROMS_PUZZLI2_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: ROMS_PUZZLI2_4,
    },
    RomRegionDesc { name: "ics", total_size: 0x1000000, fill_byte: 0x00, entries: ROMS_PUZZLI2_5 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_PUZZLI2_6 },
];
static DESC_PUZZLI2: RomSetDesc = RomSetDesc {
    shortname: "puzzli2",
    parent: None,
    bios: Some("pgm"),
    description: "Puzzli 2 / Pao Pao Yu (ver. 100)",
    year: "1999",
    manufacturer: "IGS (Metro license)",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_PUZZLI2,
};
static ROMS_PUZZLI2S_0: &[RomEntry] = &[
    RomEntry {
        name: "2sp_v200.u3",
        size: 0x80000,
        crc32: 0x2A5BA8A6,
        offset: 0x100000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "2sp_v200.u4",
        size: 0x80000,
        crc32: 0xFA5C86C1,
        offset: 0x100001,
        flags: RomFlags::SKIP_1,
    },
];
static ROMS_PUZZLI2S_1: &[RomEntry] = &[RomEntry {
    name: "puzzli2_igs027a.bin",
    size: 0x4000,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
}];
static ROMS_PUZZLI2S_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t0900.u9",
        size: 0x200000,
        crc32: 0x70615611,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_PUZZLI2S_3: &[RomEntry] = &[RomEntry {
    name: "pgm_a0900.u3",
    size: 0x400000,
    crc32: 0x14911251,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_PUZZLI2S_4: &[RomEntry] = &[RomEntry {
    name: "pgm_b0900.u4",
    size: 0x200000,
    crc32: 0x6F0638B6,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_PUZZLI2S_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m0900.u2",
        size: 0x400000,
        crc32: 0x9EA7AF2E,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_PUZZLI2S_6: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_PUZZLI2S: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_PUZZLI2S_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0xFF, entries: ROMS_PUZZLI2S_1 },
    RomRegionDesc {
        name: "igs023",
        total_size: 0x500000,
        fill_byte: 0x00,
        entries: ROMS_PUZZLI2S_2,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROMS_PUZZLI2S_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x200000,
        fill_byte: 0x00,
        entries: ROMS_PUZZLI2S_4,
    },
    RomRegionDesc { name: "ics", total_size: 0x1000000, fill_byte: 0x00, entries: ROMS_PUZZLI2S_5 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_PUZZLI2S_6 },
];
static DESC_PUZZLI2S: RomSetDesc = RomSetDesc {
    shortname: "puzzli2s",
    parent: Some("puzzli2"),
    bios: Some("pgm"),
    description: "Puzzli 2 Super / Pao Pao Yu Super (ver. 200)",
    year: "2001",
    manufacturer: "IGS (Metro license)",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_PUZZLI2S,
};
static ROMS_KILLBLDP_0: &[RomEntry] = &[RomEntry {
    name: "v300xx_u6.u6",
    size: 0x80000,
    crc32: 0xB7FB8EC9,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_KILLBLDP_1: &[RomEntry] = &[RomEntry {
    name: "killbldp_igs027a_alt.bin",
    size: 0x4000,
    crc32: 0x98316B06,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_KILLBLDP_2: &[RomEntry] = &[RomEntry {
    name: "v300xx_u26.u26",
    size: 0x200000,
    crc32: 0x144388C8,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_KILLBLDP_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "igs_t05701w032.u33",
        size: 0x400000,
        crc32: 0x567C714F,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KILLBLDP_4: &[RomEntry] = &[
    RomEntry {
        name: "igs_a05701w064.u3",
        size: 0x800000,
        crc32: 0x8C0C992C,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_a05702w064.u4",
        size: 0x800000,
        crc32: 0x7E5B0F27,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_a05703w064.u6",
        size: 0x800000,
        crc32: 0xACCBDB44,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KILLBLDP_5: &[RomEntry] = &[
    RomEntry {
        name: "igs_b05701w064.u9",
        size: 0x800000,
        crc32: 0xA20CDCEF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_b05702w016.u11",
        size: 0x200000,
        crc32: 0xFE7457DF,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KILLBLDP_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "igs_w05701b032.u5",
        size: 0x400000,
        crc32: 0x2D3AE593,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KILLBLDP_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_KILLBLDP: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_KILLBLDP_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_KILLBLDP_1 },
    RomRegionDesc {
        name: "user1",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: ROMS_KILLBLDP_2,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_KILLBLDP_3,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_KILLBLDP_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_KILLBLDP_5,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_KILLBLDP_6 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_KILLBLDP_7 },
];
static DESC_KILLBLDP: RomSetDesc = RomSetDesc {
    shortname: "killbldp",
    parent: None,
    bios: Some("pgm"),
    description: "The Killing Blade Plus / Ao Jian Kuang Dao Jiaqiang Ban (China, ver. 300)",
    year: "2005",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KILLBLDP,
};
static ROMS_THEGLAD_0: &[RomEntry] = &[RomEntry {
    name: "v101_u6.u6",
    size: 0x80000,
    crc32: 0xF799E866,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_THEGLAD_1: &[RomEntry] = &[
    RomEntry {
        name: "theglad_igs027a_execute_only_area",
        size: 0x188,
        crc32: 0x00000000,
        offset: 0x0,
        flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
    },
    RomEntry {
        name: "theglad_igs027a_v100_overseas.bin",
        size: 0x3e78,
        crc32: 0x02FE6F52,
        offset: 0x188,
        flags: RomFlags::NONE,
    },
];
static ROMS_THEGLAD_2: &[RomEntry] = &[RomEntry {
    name: "v107_u26.u26",
    size: 0x200000,
    crc32: 0xF7C61357,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_THEGLAD_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "igs_t04601w64m.u33",
        size: 0x800000,
        crc32: 0xE5DAB371,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_THEGLAD_4: &[RomEntry] = &[
    RomEntry {
        name: "igs_a04601w64m.u2",
        size: 0x800000,
        crc32: 0xD9B2E004,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_a04602w64m.u4",
        size: 0x800000,
        crc32: 0x14F22308,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_a04603w64m.u6",
        size: 0x800000,
        crc32: 0x8F621E17,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
];
static ROMS_THEGLAD_5: &[RomEntry] = &[
    RomEntry {
        name: "igs_b04601w64m.u11",
        size: 0x800000,
        crc32: 0xEE72BCCF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_b04602w32m.u12",
        size: 0x400000,
        crc32: 0x7DBA9C38,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_THEGLAD_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "igs_w04601b64m.u1",
        size: 0x800000,
        crc32: 0x5F15DDB3,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_THEGLAD_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_THEGLAD: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_THEGLAD_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_THEGLAD_1 },
    RomRegionDesc { name: "user1", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_THEGLAD_2 },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_THEGLAD_3,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_THEGLAD_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_THEGLAD_5,
    },
    RomRegionDesc { name: "ics", total_size: 0x1000000, fill_byte: 0x00, entries: ROMS_THEGLAD_6 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_THEGLAD_7 },
];
static DESC_THEGLAD: RomSetDesc = RomSetDesc {
    shortname: "theglad",
    parent: None,
    bios: Some("pgm"),
    description: "The Gladiator / Shen Jian Fu Mo Lu / Shen Jian Fengyun (M68k label V101) (ARM label V107, ROM 06/06/03 SHEN JIAN V107)",
    year: "2003",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_THEGLAD,
};
static ROMS_THEGLAD104_0: &[RomEntry] = &[RomEntry {
    name: "v100.u6",
    size: 0x80000,
    crc32: 0xBCF3B172,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_THEGLAD104_1: &[RomEntry] = &[
    RomEntry {
        name: "theglad_igs027a_execute_only_area",
        size: 0x188,
        crc32: 0x00000000,
        offset: 0x0,
        flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
    },
    RomEntry {
        name: "theglad_igs027a_v100_overseas.bin",
        size: 0x3e78,
        crc32: 0x02FE6F52,
        offset: 0x188,
        flags: RomFlags::BAD_DUMP,
    },
];
static ROMS_THEGLAD104_2: &[RomEntry] = &[RomEntry {
    name: "v104_u26.u26",
    size: 0x200000,
    crc32: 0x81B5DF6D,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_THEGLAD104_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "igs_t04601w64m.u33",
        size: 0x800000,
        crc32: 0xE5DAB371,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_THEGLAD104_4: &[RomEntry] = &[
    RomEntry {
        name: "igs_a04601w64m.u2",
        size: 0x800000,
        crc32: 0xD9B2E004,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_a04602w64m.u4",
        size: 0x800000,
        crc32: 0x14F22308,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_a04603w64m.u6",
        size: 0x800000,
        crc32: 0x8F621E17,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
];
static ROMS_THEGLAD104_5: &[RomEntry] = &[
    RomEntry {
        name: "igs_b04601w64m.u11",
        size: 0x800000,
        crc32: 0xEE72BCCF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_b04602w32m.u12",
        size: 0x400000,
        crc32: 0x7DBA9C38,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_THEGLAD104_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "igs_w04601b64m.u1",
        size: 0x800000,
        crc32: 0x5F15DDB3,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_THEGLAD104_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_THEGLAD104: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_THEGLAD104_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_THEGLAD104_1 },
    RomRegionDesc {
        name: "user1",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: ROMS_THEGLAD104_2,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_THEGLAD104_3,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_THEGLAD104_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_THEGLAD104_5,
    },
    RomRegionDesc {
        name: "ics",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_THEGLAD104_6,
    },
    RomRegionDesc {
        name: "bios",
        total_size: 0x20000,
        fill_byte: 0xFF,
        entries: ROMS_THEGLAD104_7,
    },
];
static DESC_THEGLAD104: RomSetDesc = RomSetDesc {
    shortname: "theglad104",
    parent: Some("theglad"),
    bios: Some("pgm"),
    description: "The Gladiator / Shen Jian Fu Mo Lu / Shen Jian Fengyun (M68k label V100) (ARM label V104, ROM 04/02/03 SHEN JIAN V104)",
    year: "2003",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_THEGLAD104,
};
static ROMS_THEGLAD101_0: &[RomEntry] = &[RomEntry {
    name: "v100.u6",
    size: 0x80000,
    crc32: 0xBCF3B172,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_THEGLAD101_1: &[RomEntry] = &[
    RomEntry {
        name: "theglad_igs027a_execute_only_area",
        size: 0x188,
        crc32: 0x00000000,
        offset: 0x0,
        flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
    },
    RomEntry {
        name: "theglad_igs027a_v100_overseas.bin",
        size: 0x3e78,
        crc32: 0x02FE6F52,
        offset: 0x188,
        flags: RomFlags::NONE,
    },
];
static ROMS_THEGLAD101_2: &[RomEntry] = &[RomEntry {
    name: "v101.u26",
    size: 0x200000,
    crc32: 0x23FAEC02,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_THEGLAD101_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "igs_t04601w64m.u33",
        size: 0x800000,
        crc32: 0xE5DAB371,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_THEGLAD101_4: &[RomEntry] = &[
    RomEntry {
        name: "igs_a04601w64m.u2",
        size: 0x800000,
        crc32: 0xD9B2E004,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_a04602w64m.u4",
        size: 0x800000,
        crc32: 0x14F22308,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_a04603w64m.u6",
        size: 0x800000,
        crc32: 0x8F621E17,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
];
static ROMS_THEGLAD101_5: &[RomEntry] = &[
    RomEntry {
        name: "igs_b04601w64m.u11",
        size: 0x800000,
        crc32: 0xEE72BCCF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_b04602w32m.u12",
        size: 0x400000,
        crc32: 0x7DBA9C38,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_THEGLAD101_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "igs_w04601b64m.u1",
        size: 0x800000,
        crc32: 0x5F15DDB3,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_THEGLAD101_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_THEGLAD101: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_THEGLAD101_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_THEGLAD101_1 },
    RomRegionDesc {
        name: "user1",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: ROMS_THEGLAD101_2,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_THEGLAD101_3,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_THEGLAD101_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_THEGLAD101_5,
    },
    RomRegionDesc {
        name: "ics",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_THEGLAD101_6,
    },
    RomRegionDesc {
        name: "bios",
        total_size: 0x20000,
        fill_byte: 0xFF,
        entries: ROMS_THEGLAD101_7,
    },
];
static DESC_THEGLAD101: RomSetDesc = RomSetDesc {
    shortname: "theglad101",
    parent: Some("theglad"),
    bios: Some("pgm"),
    description: "The Gladiator / Shen Jian Fu Mo Lu / Shen Jian Fengyun (M68k label V100) (ARM label V101, ROM 03/13/03 SHEN JIAN)",
    year: "2003",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_THEGLAD101,
};
static ROMS_THEGLAD100_0: &[RomEntry] = &[RomEntry {
    name: "u6.rom",
    size: 0x80000,
    crc32: 0x14C85212,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_THEGLAD100_1: &[RomEntry] = &[
    RomEntry {
        name: "theglad_igs027a_execute_only_area",
        size: 0x188,
        crc32: 0x00000000,
        offset: 0x0,
        flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
    },
    RomEntry {
        name: "theglad_igs027a_older.bin",
        size: 0x3e78,
        crc32: 0x02FE6F52,
        offset: 0x188,
        flags: RomFlags::BAD_DUMP,
    },
];
static ROMS_THEGLAD100_2: &[RomEntry] = &[RomEntry {
    name: "u2.rom",
    size: 0x200000,
    crc32: 0xC7BCF2AE,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_THEGLAD100_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "igs_t04601w64m.u33",
        size: 0x800000,
        crc32: 0xE5DAB371,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_THEGLAD100_4: &[RomEntry] = &[
    RomEntry {
        name: "igs_a04601w64m.u2",
        size: 0x800000,
        crc32: 0xD9B2E004,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_a04602w64m.u4",
        size: 0x800000,
        crc32: 0x14F22308,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_a04603w64m.u6",
        size: 0x800000,
        crc32: 0x8F621E17,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
];
static ROMS_THEGLAD100_5: &[RomEntry] = &[
    RomEntry {
        name: "igs_b04601w64m.u11",
        size: 0x800000,
        crc32: 0xEE72BCCF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_b04602w32m.u12",
        size: 0x400000,
        crc32: 0x7DBA9C38,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_THEGLAD100_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "igs_w04601b64m.u1",
        size: 0x800000,
        crc32: 0x5F15DDB3,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_THEGLAD100_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_THEGLAD100: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_THEGLAD100_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_THEGLAD100_1 },
    RomRegionDesc {
        name: "user1",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: ROMS_THEGLAD100_2,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_THEGLAD100_3,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_THEGLAD100_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_THEGLAD100_5,
    },
    RomRegionDesc {
        name: "ics",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_THEGLAD100_6,
    },
    RomRegionDesc {
        name: "bios",
        total_size: 0x20000,
        fill_byte: 0xFF,
        entries: ROMS_THEGLAD100_7,
    },
];
static DESC_THEGLAD100: RomSetDesc = RomSetDesc {
    shortname: "theglad100",
    parent: Some("theglad"),
    bios: Some("pgm"),
    description: "The Gladiator / Shen Jian Fu Mo Lu / Shen Jian Fengyun (M68k label V100) (ARM label V100, ROM 01/16/03 SHEN JIAN)",
    year: "2003",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_THEGLAD100,
};
static ROMS_THEGLADPCB_0: &[RomEntry] = &[
    RomEntry {
        name: "bios.u42",
        size: 0x20000,
        crc32: 0x517CF7A2,
        offset: 0x0,
        flags: RomFlags::SWAP_16,
    },
    RomEntry {
        name: "v100_u43.u43",
        size: 0x80000,
        crc32: 0xBCF3B172,
        offset: 0x100000,
        flags: RomFlags::SWAP_16,
    },
];
static ROMS_THEGLADPCB_1: &[RomEntry] = &[
    RomEntry {
        name: "thegladpcb_igs027a_execute_only_area",
        size: 0x188,
        crc32: 0x00000000,
        offset: 0x0,
        flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
    },
    RomEntry {
        name: "thegladpcb_igs027a_v100_japan.bin",
        size: 0x3e78,
        crc32: 0xD7F06E2D,
        offset: 0x188,
        flags: RomFlags::NONE,
    },
];
static ROMS_THEGLADPCB_2: &[RomEntry] = &[RomEntry {
    name: "v101_u62.u62",
    size: 0x200000,
    crc32: 0x23FAEC02,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_THEGLADPCB_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.u72",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "igs_t04601w64m.u71",
        size: 0x800000,
        crc32: 0xE5DAB371,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_THEGLADPCB_4: &[RomEntry] = &[
    RomEntry {
        name: "igs_a04601w64m.u30",
        size: 0x800000,
        crc32: 0xD9B2E004,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_a04602w64m.u31",
        size: 0x800000,
        crc32: 0x14F22308,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_a04603w64m.u32",
        size: 0x800000,
        crc32: 0x8F621E17,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
];
static ROMS_THEGLADPCB_5: &[RomEntry] = &[
    RomEntry {
        name: "igs_b04601w64m.u40",
        size: 0x800000,
        crc32: 0xEE72BCCF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_b04602w32m.u41",
        size: 0x400000,
        crc32: 0x7DBA9C38,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_THEGLADPCB_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.u4",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "igs_w04601b64m.u8",
        size: 0x800000,
        crc32: 0x5F15DDB3,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "wave_u29.u29",
        size: 0x200000,
        crc32: 0x51ACB395,
        offset: 0xc00000,
        flags: RomFlags::NONE,
    },
];
static REGIONS_THEGLADPCB: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_THEGLADPCB_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_THEGLADPCB_1 },
    RomRegionDesc {
        name: "user1",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: ROMS_THEGLADPCB_2,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_THEGLADPCB_3,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_THEGLADPCB_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_THEGLADPCB_5,
    },
    RomRegionDesc {
        name: "ics",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_THEGLADPCB_6,
    },
];
static DESC_THEGLADPCB: RomSetDesc = RomSetDesc {
    shortname: "thegladpcb",
    parent: Some("theglad"),
    bios: Some("pgm"),
    description: "Tougenkyou - Road of the Sword (M68k label V100) (ARM label V101, ROM 03/13/03 SHEN JIAN) (Japan, JAMMA PCB)",
    year: "2003",
    manufacturer: "IGS (Alta/AMI license)",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_THEGLADPCB,
};
static ROMS_THEGLADPCBA_0: &[RomEntry] = &[
    RomEntry {
        name: "bios.u42",
        size: 0x20000,
        crc32: 0x517CF7A2,
        offset: 0x0,
        flags: RomFlags::SWAP_16,
    },
    RomEntry {
        name: "v100_u43.u43",
        size: 0x80000,
        crc32: 0xBCF3B172,
        offset: 0x100000,
        flags: RomFlags::SWAP_16,
    },
];
static ROMS_THEGLADPCBA_1: &[RomEntry] = &[
    RomEntry {
        name: "thegladpcb_igs027a_execute_only_area",
        size: 0x188,
        crc32: 0x00000000,
        offset: 0x0,
        flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
    },
    RomEntry {
        name: "thegladpcb_igs027a_v100_japan.bin",
        size: 0x3e78,
        crc32: 0xD7F06E2D,
        offset: 0x188,
        flags: RomFlags::NONE,
    },
];
static ROMS_THEGLADPCBA_2: &[RomEntry] = &[RomEntry {
    name: "v100_u62.u62",
    size: 0x200000,
    crc32: 0x0F3F511E,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_THEGLADPCBA_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.u72",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "igs_t04601w64m.u71",
        size: 0x800000,
        crc32: 0xE5DAB371,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_THEGLADPCBA_4: &[RomEntry] = &[
    RomEntry {
        name: "igs_a04601w64m.u30",
        size: 0x800000,
        crc32: 0xD9B2E004,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_a04602w64m.u31",
        size: 0x800000,
        crc32: 0x14F22308,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_a04603w64m.u32",
        size: 0x800000,
        crc32: 0x8F621E17,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
];
static ROMS_THEGLADPCBA_5: &[RomEntry] = &[
    RomEntry {
        name: "igs_b04601w64m.u40",
        size: 0x800000,
        crc32: 0xEE72BCCF,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_b04602w32m.u41",
        size: 0x400000,
        crc32: 0x7DBA9C38,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_THEGLADPCBA_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.u4",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "igs_w04601b64m.u8",
        size: 0x800000,
        crc32: 0x5F15DDB3,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "wave_u29.u29",
        size: 0x200000,
        crc32: 0x51ACB395,
        offset: 0xc00000,
        flags: RomFlags::NONE,
    },
];
static REGIONS_THEGLADPCBA: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_THEGLADPCBA_0,
    },
    RomRegionDesc {
        name: "prot",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: ROMS_THEGLADPCBA_1,
    },
    RomRegionDesc {
        name: "user1",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: ROMS_THEGLADPCBA_2,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_THEGLADPCBA_3,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_THEGLADPCBA_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_THEGLADPCBA_5,
    },
    RomRegionDesc {
        name: "ics",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_THEGLADPCBA_6,
    },
];
static DESC_THEGLADPCBA: RomSetDesc = RomSetDesc {
    shortname: "thegladpcba",
    parent: Some("theglad"),
    bios: Some("pgm"),
    description: "Tougenkyou - Road of the Sword (M68k label V100) (ARM label V100, ROM 02/25/03 SHEN JIAN) (Japan, JAMMA PCB)",
    year: "2003",
    manufacturer: "IGS (Alta/AMI license)",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_THEGLADPCBA,
};
static ROMS_SVG_0: &[RomEntry] = &[RomEntry {
    name: "svg_v200_u30.u30",
    size: 0x80000,
    crc32: 0x34C18F3F,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_SVG_1: &[RomEntry] = &[
    RomEntry {
        name: "svg_igs027a_execute_only_area",
        size: 0x188,
        crc32: 0x00000000,
        offset: 0x0,
        flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
    },
    RomEntry {
        name: "svg_igs027a_v200_china.bin",
        size: 0x3e78,
        crc32: 0x72B73169,
        offset: 0x188,
        flags: RomFlags::NONE,
    },
];
static ROMS_SVG_2: &[RomEntry] = &[
    RomEntry {
        name: "epr.u26",
        size: 0x400000,
        crc32: 0x46826EC8,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "epr.u36",
        size: 0x400000,
        crc32: 0xFA5F3901,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_SVG_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "igs_t05601w016.u29",
        size: 0x200000,
        crc32: 0x03E110DC,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_SVG_4: &[RomEntry] = &[
    RomEntry {
        name: "igs_a05601w064.u3",
        size: 0x800000,
        crc32: 0xEA6453E4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_a05602w064.u4",
        size: 0x800000,
        crc32: 0x6D00621B,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_a05603w064.u6",
        size: 0x800000,
        crc32: 0x7B71C64F,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_a05604w032.u8",
        size: 0x400000,
        crc32: 0x9452A567,
        offset: 0x1800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_SVG_5: &[RomEntry] = &[
    RomEntry {
        name: "igs_b05601w064.u9",
        size: 0x800000,
        crc32: 0x35C0A489,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_b05602w064.u11",
        size: 0x800000,
        crc32: 0x8AAD3F85,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_SVG_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "igs_w05601b064.u5",
        size: 0x800000,
        crc32: 0xBFE61A71,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_w05602b032.u7",
        size: 0x400000,
        crc32: 0x0685166D,
        offset: 0xc00000,
        flags: RomFlags::NONE,
    },
];
static ROMS_SVG_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_SVG: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x600000, fill_byte: 0x00, entries: ROMS_SVG_0 },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_SVG_1 },
    RomRegionDesc { name: "user1", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_SVG_2 },
    RomRegionDesc { name: "igs023", total_size: 0x500000, fill_byte: 0x00, entries: ROMS_SVG_3 },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_SVG_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_SVG_5,
    },
    RomRegionDesc { name: "ics", total_size: 0x1000000, fill_byte: 0x00, entries: ROMS_SVG_6 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_SVG_7 },
];
static DESC_SVG: RomSetDesc = RomSetDesc {
    shortname: "svg",
    parent: None,
    bios: Some("pgm"),
    description: "S.V.G. - Spectral vs Generation / Sheng Mo Shiji (M68k label V200) (ARM label V200, ROM 10/11/05 S.V.G V201)",
    year: "2005",
    manufacturer: "IGS / Idea Factory",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_SVG,
};
static ROMS_SVGHK_0: &[RomEntry] = &[RomEntry {
    name: "v101hk_u30.u30",
    size: 0x80000,
    crc32: 0x8D0405E4,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_SVGHK_1: &[RomEntry] = &[
    RomEntry {
        name: "svgpcb_igs027a_execute_only_area",
        size: 0x188,
        crc32: 0x00000000,
        offset: 0x0,
        flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
    },
    RomEntry {
        name: "svgcpb_igs027a_v100_japan.bin",
        size: 0x3e78,
        crc32: 0x7A59DA5D,
        offset: 0x188,
        flags: RomFlags::NONE,
    },
];
static ROMS_SVGHK_2: &[RomEntry] = &[
    RomEntry {
        name: "v101hk_u26.u26",
        size: 0x400000,
        crc32: 0x42B0D5A9,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "v101hk_u36.u36",
        size: 0x400000,
        crc32: 0xBF15A47A,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_SVGHK_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "igs_t05601w016.u29",
        size: 0x200000,
        crc32: 0x03E110DC,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_SVGHK_4: &[RomEntry] = &[
    RomEntry {
        name: "igs_a05601w064.u3",
        size: 0x800000,
        crc32: 0xEA6453E4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_a05602w064.u4",
        size: 0x800000,
        crc32: 0x6D00621B,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_a05603w064.u6",
        size: 0x800000,
        crc32: 0x7B71C64F,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_a05604w032.u8",
        size: 0x400000,
        crc32: 0x9452A567,
        offset: 0x1800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_SVGHK_5: &[RomEntry] = &[
    RomEntry {
        name: "igs_b05601w064.u9",
        size: 0x800000,
        crc32: 0x35C0A489,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_b05602w064.u11",
        size: 0x800000,
        crc32: 0x8AAD3F85,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_SVGHK_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "igs_w05601b064.u5",
        size: 0x800000,
        crc32: 0xBFE61A71,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_w05602b032.u7",
        size: 0x400000,
        crc32: 0x0685166D,
        offset: 0xc00000,
        flags: RomFlags::NONE,
    },
];
static ROMS_SVGHK_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_SVGHK: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x600000, fill_byte: 0x00, entries: ROMS_SVGHK_0 },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_SVGHK_1 },
    RomRegionDesc { name: "user1", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_SVGHK_2 },
    RomRegionDesc { name: "igs023", total_size: 0x500000, fill_byte: 0x00, entries: ROMS_SVGHK_3 },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_SVGHK_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_SVGHK_5,
    },
    RomRegionDesc { name: "ics", total_size: 0x1000000, fill_byte: 0x00, entries: ROMS_SVGHK_6 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_SVGHK_7 },
];
static DESC_SVGHK: RomSetDesc = RomSetDesc {
    shortname: "svghk",
    parent: Some("svg"),
    bios: Some("pgm"),
    description: "S.V.G. - Spectral vs Generation / Sheng Mo Shiji (M68k label V101HK) (ARM label V101HK, ROM 06/20/05 S.V.G V100)",
    year: "2005",
    manufacturer: "IGS / Idea Factory",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_SVGHK,
};
static ROMS_SVGTW_0: &[RomEntry] = &[RomEntry {
    name: "v101tw_u30.u30",
    size: 0x80000,
    crc32: 0x8D0405E4,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_SVGTW_1: &[RomEntry] = &[
    RomEntry {
        name: "svgpcb_igs027a_execute_only_area",
        size: 0x188,
        crc32: 0x00000000,
        offset: 0x0,
        flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
    },
    RomEntry {
        name: "svgcpb_igs027a_v100_japan.bin",
        size: 0x3e78,
        crc32: 0x7A59DA5D,
        offset: 0x188,
        flags: RomFlags::NONE,
    },
];
static ROMS_SVGTW_2: &[RomEntry] = &[
    RomEntry {
        name: "v101tw_u26.u26",
        size: 0x400000,
        crc32: 0xCC24F542,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "v101tw_u36.u36",
        size: 0x400000,
        crc32: 0xF18283E2,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_SVGTW_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "igs_t05601w016.u29",
        size: 0x200000,
        crc32: 0x03E110DC,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_SVGTW_4: &[RomEntry] = &[
    RomEntry {
        name: "igs_a05601w064.u3",
        size: 0x800000,
        crc32: 0xEA6453E4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_a05602w064.u4",
        size: 0x800000,
        crc32: 0x6D00621B,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_a05603w064.u6",
        size: 0x800000,
        crc32: 0x7B71C64F,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_a05604w032.u8",
        size: 0x400000,
        crc32: 0x9452A567,
        offset: 0x1800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_SVGTW_5: &[RomEntry] = &[
    RomEntry {
        name: "igs_b05601w064.u9",
        size: 0x800000,
        crc32: 0x35C0A489,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_b05602w064.u11",
        size: 0x800000,
        crc32: 0x8AAD3F85,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_SVGTW_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "igs_w05601b064.u5",
        size: 0x800000,
        crc32: 0xBFE61A71,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_w05602b032.u7",
        size: 0x400000,
        crc32: 0x0685166D,
        offset: 0xc00000,
        flags: RomFlags::NONE,
    },
];
static ROMS_SVGTW_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_SVGTW: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x600000, fill_byte: 0x00, entries: ROMS_SVGTW_0 },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_SVGTW_1 },
    RomRegionDesc { name: "user1", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_SVGTW_2 },
    RomRegionDesc { name: "igs023", total_size: 0x500000, fill_byte: 0x00, entries: ROMS_SVGTW_3 },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_SVGTW_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_SVGTW_5,
    },
    RomRegionDesc { name: "ics", total_size: 0x1000000, fill_byte: 0x00, entries: ROMS_SVGTW_6 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_SVGTW_7 },
];
static DESC_SVGTW: RomSetDesc = RomSetDesc {
    shortname: "svgtw",
    parent: Some("svg"),
    bios: Some("pgm"),
    description: "S.V.G. - Spectral vs Generation / Sheng Mo Shiji (M68k label V101TW) (ARM label V101TW, ROM 06/20/05 S.V.G V100)",
    year: "2005",
    manufacturer: "IGS / Idea Factory",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_SVGTW,
};
static ROMS_SVGPCB_0: &[RomEntry] = &[
    RomEntry {
        name: "svg_bios.u49",
        size: 0x20000,
        crc32: 0x3346401F,
        offset: 0x0,
        flags: RomFlags::SWAP_16,
    },
    RomEntry {
        name: "svg_v100jp_u50.u50",
        size: 0x80000,
        crc32: 0x8D0405E4,
        offset: 0x100000,
        flags: RomFlags::SWAP_16,
    },
];
static ROMS_SVGPCB_1: &[RomEntry] = &[
    RomEntry {
        name: "svgpcb_igs027a_execute_only_area",
        size: 0x188,
        crc32: 0x00000000,
        offset: 0x0,
        flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
    },
    RomEntry {
        name: "svgcpb_igs027a_v100_japan.bin",
        size: 0x3e78,
        crc32: 0x7A59DA5D,
        offset: 0x188,
        flags: RomFlags::NONE,
    },
];
static ROMS_SVGPCB_2: &[RomEntry] = &[
    RomEntry {
        name: "svg_v100jp_u64.u64",
        size: 0x400000,
        crc32: 0x399D4A8B,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "svg_v100jp_u65.u65",
        size: 0x400000,
        crc32: 0x6E1C33B1,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_SVGPCB_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "igs_t05601w016.u70",
        size: 0x200000,
        crc32: 0x03E110DC,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_SVGPCB_4: &[RomEntry] = &[
    RomEntry {
        name: "igs_a05601w064.u44",
        size: 0x800000,
        crc32: 0xEA6453E4,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_a05602w064.u45",
        size: 0x800000,
        crc32: 0x6D00621B,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_a05603w064.u46",
        size: 0x800000,
        crc32: 0x7B71C64F,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_a05604w032.u47",
        size: 0x400000,
        crc32: 0x9452A567,
        offset: 0x1800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_SVGPCB_5: &[RomEntry] = &[
    RomEntry {
        name: "igs_b05601w064.u61",
        size: 0x800000,
        crc32: 0x35C0A489,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_b05602w064.u62",
        size: 0x800000,
        crc32: 0x8AAD3F85,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_SVGPCB_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "igs_w05601b064.u30",
        size: 0x800000,
        crc32: 0xBFE61A71,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_w05602b032.u31",
        size: 0x400000,
        crc32: 0x0685166D,
        offset: 0xc00000,
        flags: RomFlags::NONE,
    },
];
static REGIONS_SVGPCB: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_SVGPCB_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_SVGPCB_1 },
    RomRegionDesc { name: "user1", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_SVGPCB_2 },
    RomRegionDesc { name: "igs023", total_size: 0x500000, fill_byte: 0x00, entries: ROMS_SVGPCB_3 },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_SVGPCB_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_SVGPCB_5,
    },
    RomRegionDesc { name: "ics", total_size: 0x1000000, fill_byte: 0x00, entries: ROMS_SVGPCB_6 },
];
static DESC_SVGPCB: RomSetDesc = RomSetDesc {
    shortname: "svgpcb",
    parent: Some("svg"),
    bios: Some("pgm"),
    description: "S.V.G. - Spectral vs Generation / Sheng Mo Shiji (M68k label V100JP) (ARM label V100JP, ROM 05/12/05 S.V.G V100) (Japan, JAMMA PCB)",
    year: "2005",
    manufacturer: "IGS / Idea Factory (AMI license)",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_SVGPCB,
};
static ROMS_HAPPY6_0: &[RomEntry] = &[RomEntry {
    name: "s101xx_u5.u5",
    size: 0x80000,
    crc32: 0xAA4646E3,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_HAPPY6_1: &[RomEntry] = &[
    RomEntry {
        name: "happy6_igs027a_execute_only_area",
        size: 0x188,
        crc32: 0x00000000,
        offset: 0x0,
        flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
    },
    RomEntry {
        name: "happy6_igs027a_v100_china.bin",
        size: 0x3e78,
        crc32: 0xED530445,
        offset: 0x188,
        flags: RomFlags::NONE,
    },
];
static ROMS_HAPPY6_2: &[RomEntry] = &[RomEntry {
    name: "v-102cn_u26.u26",
    size: 0x400000,
    crc32: 0x310510FB,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_HAPPY6_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "t01w64m_u29.u29",
        size: 0x800000,
        crc32: 0x2D3FEB8B,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_HAPPY6_4: &[RomEntry] = &[
    RomEntry {
        name: "a01w64m_u5.u5",
        size: 0x800000,
        crc32: 0xBBAA3DF3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a02w64m_u6.u6",
        size: 0x800000,
        crc32: 0xF8C9CD36,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_HAPPY6_5: &[RomEntry] = &[RomEntry {
    name: "b01w64m_u19.u19",
    size: 0x800000,
    crc32: 0x73F5F225,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_HAPPY6_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "w01w64m_u17.u17",
        size: 0x800000,
        crc32: 0x7E23E2BE,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_HAPPY6_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_HAPPY6: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_HAPPY6_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_HAPPY6_1 },
    RomRegionDesc { name: "user1", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_HAPPY6_2 },
    RomRegionDesc { name: "igs023", total_size: 0xa00000, fill_byte: 0x00, entries: ROMS_HAPPY6_3 },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_HAPPY6_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_HAPPY6_5,
    },
    RomRegionDesc { name: "ics", total_size: 0x1000000, fill_byte: 0x00, entries: ROMS_HAPPY6_6 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_HAPPY6_7 },
];
static DESC_HAPPY6: RomSetDesc = RomSetDesc {
    shortname: "happy6",
    parent: None,
    bios: Some("pgm"),
    description: "Huanle Liuhe Yi (Happy 6-in-1) (M68K ver. V101, ARM ver. V102CN)",
    year: "2004",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_HAPPY6,
};
static ROMS_HAPPY6101_0: &[RomEntry] = &[RomEntry {
    name: "v100cn_u5.u5",
    size: 0x80000,
    crc32: 0xA25418E8,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_HAPPY6101_1: &[RomEntry] = &[
    RomEntry {
        name: "happy6_igs027a_execute_only_area",
        size: 0x188,
        crc32: 0x00000000,
        offset: 0x0,
        flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
    },
    RomEntry {
        name: "happy6_igs027a_v100_china.bin",
        size: 0x3e78,
        crc32: 0xED530445,
        offset: 0x188,
        flags: RomFlags::NONE,
    },
];
static ROMS_HAPPY6101_2: &[RomEntry] = &[RomEntry {
    name: "v101cn_u26.u26",
    size: 0x400000,
    crc32: 0x4A48CA1C,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_HAPPY6101_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "t01w64m_u29.u29",
        size: 0x800000,
        crc32: 0x2D3FEB8B,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_HAPPY6101_4: &[RomEntry] = &[
    RomEntry {
        name: "a01w64m_u5.u5",
        size: 0x800000,
        crc32: 0xBBAA3DF3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a02w64m_u6.u6",
        size: 0x800000,
        crc32: 0xF8C9CD36,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_HAPPY6101_5: &[RomEntry] = &[RomEntry {
    name: "b01w64m_u19.u19",
    size: 0x800000,
    crc32: 0x73F5F225,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_HAPPY6101_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "w01w64m_u17.u17",
        size: 0x800000,
        crc32: 0x7E23E2BE,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_HAPPY6101_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_HAPPY6101: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_HAPPY6101_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_HAPPY6101_1 },
    RomRegionDesc {
        name: "user1",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: ROMS_HAPPY6101_2,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_HAPPY6101_3,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_HAPPY6101_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_HAPPY6101_5,
    },
    RomRegionDesc {
        name: "ics",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_HAPPY6101_6,
    },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_HAPPY6101_7 },
];
static DESC_HAPPY6101: RomSetDesc = RomSetDesc {
    shortname: "happy6101",
    parent: Some("happy6"),
    bios: Some("pgm"),
    description: "Huanle Liuhe Yi (Happy 6-in-1) (M68K ver. V100, ARM ver. V101CN)",
    year: "2004",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_HAPPY6101,
};
static ROMS_HAPPY6100HK_0: &[RomEntry] = &[RomEntry {
    name: "v100hk_u5.u5",
    size: 0x80000,
    crc32: 0xA25418E8,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_HAPPY6100HK_1: &[RomEntry] = &[
    RomEntry {
        name: "happy6_igs027a_execute_only_area",
        size: 0x188,
        crc32: 0x00000000,
        offset: 0x0,
        flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
    },
    RomEntry {
        name: "happy6_igs027a_v100_china.bin",
        size: 0x3e78,
        crc32: 0xED530445,
        offset: 0x188,
        flags: RomFlags::BAD_DUMP,
    },
];
static ROMS_HAPPY6100HK_2: &[RomEntry] = &[RomEntry {
    name: "v100hk_u26.u26",
    size: 0x400000,
    crc32: 0x8F2FEB1F,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_HAPPY6100HK_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "t01w64m_u29.u29",
        size: 0x800000,
        crc32: 0x2D3FEB8B,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_HAPPY6100HK_4: &[RomEntry] = &[
    RomEntry {
        name: "a01w64m_u5.u5",
        size: 0x800000,
        crc32: 0xBBAA3DF3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a02w64m_u6.u6",
        size: 0x800000,
        crc32: 0xF8C9CD36,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_HAPPY6100HK_5: &[RomEntry] = &[RomEntry {
    name: "b01w64m_u19.u19",
    size: 0x800000,
    crc32: 0x73F5F225,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_HAPPY6100HK_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "w01w64m_u17.u17",
        size: 0x800000,
        crc32: 0x7E23E2BE,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_HAPPY6100HK_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_HAPPY6100HK: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_HAPPY6100HK_0,
    },
    RomRegionDesc {
        name: "prot",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: ROMS_HAPPY6100HK_1,
    },
    RomRegionDesc {
        name: "user1",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: ROMS_HAPPY6100HK_2,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_HAPPY6100HK_3,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_HAPPY6100HK_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_HAPPY6100HK_5,
    },
    RomRegionDesc {
        name: "ics",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_HAPPY6100HK_6,
    },
    RomRegionDesc {
        name: "bios",
        total_size: 0x20000,
        fill_byte: 0xFF,
        entries: ROMS_HAPPY6100HK_7,
    },
];
static DESC_HAPPY6100HK: RomSetDesc = RomSetDesc {
    shortname: "happy6100hk",
    parent: Some("happy6"),
    bios: Some("pgm"),
    description: "Huanle Liuhe Yi (Happy 6-in-1) (M68K ver. V100HK, ARM ver. V100HK)",
    year: "2004",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_HAPPY6100HK,
};
static ROMS_HAPPY6100CN_0: &[RomEntry] = &[RomEntry {
    name: "v100cn_u5.u5",
    size: 0x80000,
    crc32: 0xA25418E8,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_HAPPY6100CN_1: &[RomEntry] = &[
    RomEntry {
        name: "happy6_igs027a_execute_only_area",
        size: 0x188,
        crc32: 0x00000000,
        offset: 0x0,
        flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
    },
    RomEntry {
        name: "happy6_igs027a_v100_china.bin",
        size: 0x3e78,
        crc32: 0xED530445,
        offset: 0x188,
        flags: RomFlags::NONE,
    },
];
static ROMS_HAPPY6100CN_2: &[RomEntry] = &[RomEntry {
    name: "v100cn_u26.u26",
    size: 0x400000,
    crc32: 0x9C29E482,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_HAPPY6100CN_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "t01w64m_u29.u29",
        size: 0x800000,
        crc32: 0x2D3FEB8B,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_HAPPY6100CN_4: &[RomEntry] = &[
    RomEntry {
        name: "a01w64m_u5.u5",
        size: 0x800000,
        crc32: 0xBBAA3DF3,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a02w64m_u6.u6",
        size: 0x800000,
        crc32: 0xF8C9CD36,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_HAPPY6100CN_5: &[RomEntry] = &[RomEntry {
    name: "b01w64m_u19.u19",
    size: 0x800000,
    crc32: 0x73F5F225,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_HAPPY6100CN_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "w01w64m_u17.u17",
        size: 0x800000,
        crc32: 0x7E23E2BE,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_HAPPY6100CN_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_HAPPY6100CN: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_HAPPY6100CN_0,
    },
    RomRegionDesc {
        name: "prot",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: ROMS_HAPPY6100CN_1,
    },
    RomRegionDesc {
        name: "user1",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: ROMS_HAPPY6100CN_2,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_HAPPY6100CN_3,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_HAPPY6100CN_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_HAPPY6100CN_5,
    },
    RomRegionDesc {
        name: "ics",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_HAPPY6100CN_6,
    },
    RomRegionDesc {
        name: "bios",
        total_size: 0x20000,
        fill_byte: 0xFF,
        entries: ROMS_HAPPY6100CN_7,
    },
];
static DESC_HAPPY6100CN: RomSetDesc = RomSetDesc {
    shortname: "happy6100cn",
    parent: Some("happy6"),
    bios: Some("pgm"),
    description: "Huanle Liuhe Yi (Happy 6-in-1) (M68K ver. V100, ARM ver. V100CN)",
    year: "2004",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_HAPPY6100CN,
};
static ROMS_PY2K2_0: &[RomEntry] = &[RomEntry {
    name: "y2k2_m-101xx.u1",
    size: 0x200000,
    crc32: 0xC47795F1,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_PY2K2_1: &[RomEntry] = &[RomEntry {
    name: "igs027a_photoy2k2.asic",
    size: 0x4000,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
}];
static ROMS_PY2K2_2: &[RomEntry] = &[RomEntry {
    name: "pgm_t01s.rom",
    size: 0x200000,
    crc32: 0x1A7123A0,
    offset: 0x0,
    flags: RomFlags::BIOS_OPTIONAL,
}];
static ROMS_PY2K2_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a1100.u6",
        size: 0x800000,
        crc32: 0xE32CE499,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1101.u7",
        size: 0x800000,
        crc32: 0x4E7568BC,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1102.u8",
        size: 0x800000,
        crc32: 0x6DA7C143,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1103.u9",
        size: 0x800000,
        crc32: 0x0EBEBFDC,
        offset: 0x1800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_PY2K2_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b1100.u4",
        size: 0x800000,
        crc32: 0xFA53D6F6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b1101.u5",
        size: 0x800000,
        crc32: 0x001E4C81,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_PY2K2_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m1100.u3",
        size: 0x200000,
        crc32: 0xFB1515F8,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_PY2K2_6: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_PY2K2: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x600000, fill_byte: 0x00, entries: ROMS_PY2K2_0 },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_PY2K2_1 },
    RomRegionDesc { name: "igs023", total_size: 0x280000, fill_byte: 0x00, entries: ROMS_PY2K2_2 },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_PY2K2_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_PY2K2_4,
    },
    RomRegionDesc { name: "ics", total_size: 0x880000, fill_byte: 0x00, entries: ROMS_PY2K2_5 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_PY2K2_6 },
];
static DESC_PY2K2: RomSetDesc = RomSetDesc {
    shortname: "py2k2",
    parent: None,
    bios: Some("pgm"),
    description: "Photo Y2K 2 / Chaoji Bi Yi Bi 2 / Dajia Lai Zhao Cha 2 / Real and Fake 2 Photo Y2K (M101XX 05/25/01 11:02:54)",
    year: "2001",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_PY2K2,
};
static ROMS_PY2K2100_0: &[RomEntry] = &[RomEntry {
    name: "y2kii_v100.u1",
    size: 0x100000,
    crc32: 0x7A1E36AC,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_PY2K2100_1: &[RomEntry] = &[RomEntry {
    name: "igs027a_photoy2k2.asic",
    size: 0x4000,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
}];
static ROMS_PY2K2100_2: &[RomEntry] = &[RomEntry {
    name: "pgm_t01s.rom",
    size: 0x200000,
    crc32: 0x1A7123A0,
    offset: 0x0,
    flags: RomFlags::BIOS_OPTIONAL,
}];
static ROMS_PY2K2100_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a1100.u6",
        size: 0x800000,
        crc32: 0xE32CE499,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1101.u7",
        size: 0x800000,
        crc32: 0x4E7568BC,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1102.u8",
        size: 0x800000,
        crc32: 0x6DA7C143,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1103.u9",
        size: 0x800000,
        crc32: 0x0EBEBFDC,
        offset: 0x1800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_PY2K2100_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b1100.u4",
        size: 0x800000,
        crc32: 0xFA53D6F6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b1101.u5",
        size: 0x800000,
        crc32: 0x001E4C81,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_PY2K2100_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m1100.u3",
        size: 0x200000,
        crc32: 0xFB1515F8,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_PY2K2100_6: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_PY2K2100: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_PY2K2100_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_PY2K2100_1 },
    RomRegionDesc {
        name: "igs023",
        total_size: 0x280000,
        fill_byte: 0x00,
        entries: ROMS_PY2K2100_2,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_PY2K2100_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_PY2K2100_4,
    },
    RomRegionDesc { name: "ics", total_size: 0x880000, fill_byte: 0x00, entries: ROMS_PY2K2100_5 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_PY2K2100_6 },
];
static DESC_PY2K2100: RomSetDesc = RomSetDesc {
    shortname: "py2k2100",
    parent: Some("py2k2"),
    bios: Some("pgm"),
    description: "Photo Y2K 2 / Chaoji Bi Yi Bi 2 / Dajia Lai Zhao Cha 2 / Real and Fake 2 Photo Y2K (ver. 100, Japanese Board)",
    year: "2000",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_PY2K2100,
};
static ROMS_OLDS_0: &[RomEntry] = &[
    RomEntry {
        name: "sp_v101_u2.u2",
        size: 0x80000,
        crc32: 0x08EB9661,
        offset: 0x100001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "sp_v101_u3.u3",
        size: 0x80000,
        crc32: 0x0A358C1E,
        offset: 0x100000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "sp_v101_u4.u4",
        size: 0x80000,
        crc32: 0x766570E0,
        offset: 0x200001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "sp_v101_u5.u5",
        size: 0x80000,
        crc32: 0x58662E12,
        offset: 0x200000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "sp_v101_u1.u1",
        size: 0x80000,
        crc32: 0x2B2F4F1E,
        offset: 0x300000,
        flags: RomFlags::SWAP_16,
    },
];
static ROMS_OLDS_1: &[RomEntry] = &[RomEntry {
    name: "sp_v101_u6.u6",
    size: 0x10000,
    crc32: 0x097046BC,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_OLDS_2: &[RomEntry] = &[RomEntry {
    name: "ram_dump",
    size: 0x4000,
    crc32: 0x280CFB4E,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_OLDS_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t0500.u18",
        size: 0x400000,
        crc32: 0xD881726C,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_t0501.u19",
        size: 0x200000,
        crc32: 0xD2106864,
        offset: 0x580000,
        flags: RomFlags::NONE,
    },
];
static ROMS_OLDS_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a0500.u5",
        size: 0x400000,
        crc32: 0x80A59197,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0501.u6",
        size: 0x400000,
        crc32: 0x98C931B1,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0502.u7",
        size: 0x400000,
        crc32: 0xC3FCDF1D,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0503.u8",
        size: 0x400000,
        crc32: 0x066DFFEC,
        offset: 0xc00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0504.u11",
        size: 0x400000,
        crc32: 0x45337583,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0505.u12",
        size: 0x400000,
        crc32: 0x5B8CF3A5,
        offset: 0x1400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0506.u13",
        size: 0x400000,
        crc32: 0x087AC60C,
        offset: 0x1800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_OLDS_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b0500.u9",
        size: 0x400000,
        crc32: 0xCDE07F74,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b0501.u10",
        size: 0x400000,
        crc32: 0x1546C2E9,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b0502.u15",
        size: 0x400000,
        crc32: 0xE97B31C3,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b0503.u16",
        size: 0x400000,
        crc32: 0xE41D98E4,
        offset: 0xc00000,
        flags: RomFlags::NONE,
    },
];
static ROMS_OLDS_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m0500.u1",
        size: 0x200000,
        crc32: 0x37928CDD,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_OLDS_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_OLDS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x600000, fill_byte: 0x00, entries: ROMS_OLDS_0 },
    RomRegionDesc { name: "igs028", total_size: 0x10000, fill_byte: 0x00, entries: ROMS_OLDS_1 },
    RomRegionDesc { name: "user2", total_size: 0x4000, fill_byte: 0xFF, entries: ROMS_OLDS_2 },
    RomRegionDesc { name: "igs023", total_size: 0xa00000, fill_byte: 0x00, entries: ROMS_OLDS_3 },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_OLDS_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_OLDS_5,
    },
    RomRegionDesc { name: "ics", total_size: 0x1000000, fill_byte: 0x00, entries: ROMS_OLDS_6 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_OLDS_7 },
];
static DESC_OLDS: RomSetDesc = RomSetDesc {
    shortname: "olds",
    parent: None,
    bios: Some("pgm"),
    description: "Oriental Legend Super / Xiyou Shi E Zhuan Super (ver. 101, Korean Board)",
    year: "1998",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_OLDS,
};
static ROMS_OLDS100_0: &[RomEntry] = &[
    RomEntry {
        name: "sp_v100_u2.u2",
        size: 0x80000,
        crc32: 0x517C2A06,
        offset: 0x100001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "sp_v100_u3.u3",
        size: 0x80000,
        crc32: 0xD0E2B741,
        offset: 0x100000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "sp_v100_u4.u4",
        size: 0x80000,
        crc32: 0x32A6BDBD,
        offset: 0x200001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "sp_v100_u5.u5",
        size: 0x80000,
        crc32: 0xB4A1CAFB,
        offset: 0x200000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "sp_v100_u1.u1",
        size: 0x80000,
        crc32: 0x37EA4E75,
        offset: 0x300000,
        flags: RomFlags::SWAP_16,
    },
];
static ROMS_OLDS100_1: &[RomEntry] = &[RomEntry {
    name: "ram_dump",
    size: 0x4000,
    crc32: 0x280CFB4E,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_OLDS100_2: &[RomEntry] = &[RomEntry {
    name: "sp_v100_u6.u6",
    size: 0x10000,
    crc32: 0xE7613DDA,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_OLDS100_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t0500.u18",
        size: 0x400000,
        crc32: 0xD881726C,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_t0501.u19",
        size: 0x200000,
        crc32: 0xD2106864,
        offset: 0x580000,
        flags: RomFlags::NONE,
    },
];
static ROMS_OLDS100_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a0500.u5",
        size: 0x400000,
        crc32: 0x80A59197,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0501.u6",
        size: 0x400000,
        crc32: 0x98C931B1,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0502.u7",
        size: 0x400000,
        crc32: 0xC3FCDF1D,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0503.u8",
        size: 0x400000,
        crc32: 0x066DFFEC,
        offset: 0xc00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0504.u11",
        size: 0x400000,
        crc32: 0x45337583,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0505.u12",
        size: 0x400000,
        crc32: 0x5B8CF3A5,
        offset: 0x1400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0506.u13",
        size: 0x400000,
        crc32: 0x087AC60C,
        offset: 0x1800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_OLDS100_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b0500.u9",
        size: 0x400000,
        crc32: 0xCDE07F74,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b0501.u10",
        size: 0x400000,
        crc32: 0x1546C2E9,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b0502.u15",
        size: 0x400000,
        crc32: 0xE97B31C3,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b0503.u16",
        size: 0x400000,
        crc32: 0xE41D98E4,
        offset: 0xc00000,
        flags: RomFlags::NONE,
    },
];
static ROMS_OLDS100_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m0500.u1",
        size: 0x200000,
        crc32: 0x37928CDD,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_OLDS100_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_OLDS100: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_OLDS100_0,
    },
    RomRegionDesc { name: "user2", total_size: 0x4000, fill_byte: 0xFF, entries: ROMS_OLDS100_1 },
    RomRegionDesc { name: "igs028", total_size: 0x10000, fill_byte: 0x00, entries: ROMS_OLDS100_2 },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_OLDS100_3,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_OLDS100_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_OLDS100_5,
    },
    RomRegionDesc { name: "ics", total_size: 0x1000000, fill_byte: 0x00, entries: ROMS_OLDS100_6 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_OLDS100_7 },
];
static DESC_OLDS100: RomSetDesc = RomSetDesc {
    shortname: "olds100",
    parent: Some("olds"),
    bios: Some("pgm"),
    description: "Oriental Legend Special / Xiyou Shi E Zhuan Super (ver. 100, set 1)",
    year: "1998",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_OLDS100,
};
static ROMS_OLDS100A_0: &[RomEntry] = &[RomEntry {
    name: "pgm_p0500_v100.u24",
    size: 0x400000,
    crc32: 0x8981FC87,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_OLDS100A_1: &[RomEntry] = &[RomEntry {
    name: "sp_data.u6",
    size: 0x10000,
    crc32: 0xE7613DDA,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_OLDS100A_2: &[RomEntry] = &[RomEntry {
    name: "ram_dump",
    size: 0x4000,
    crc32: 0x280CFB4E,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_OLDS100A_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t0500.u18",
        size: 0x400000,
        crc32: 0xD881726C,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_t0501.u19",
        size: 0x200000,
        crc32: 0xD2106864,
        offset: 0x580000,
        flags: RomFlags::NONE,
    },
];
static ROMS_OLDS100A_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a0500.u5",
        size: 0x400000,
        crc32: 0x80A59197,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0501.u6",
        size: 0x400000,
        crc32: 0x98C931B1,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0502.u7",
        size: 0x400000,
        crc32: 0xC3FCDF1D,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0503.u8",
        size: 0x400000,
        crc32: 0x066DFFEC,
        offset: 0xc00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0504.u11",
        size: 0x400000,
        crc32: 0x45337583,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0505.u12",
        size: 0x400000,
        crc32: 0x5B8CF3A5,
        offset: 0x1400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0506.u13",
        size: 0x400000,
        crc32: 0x087AC60C,
        offset: 0x1800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_OLDS100A_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b0500.u9",
        size: 0x400000,
        crc32: 0xCDE07F74,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b0501.u10",
        size: 0x400000,
        crc32: 0x1546C2E9,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b0502.u15",
        size: 0x400000,
        crc32: 0xE97B31C3,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b0503.u16",
        size: 0x400000,
        crc32: 0xE41D98E4,
        offset: 0xc00000,
        flags: RomFlags::NONE,
    },
];
static ROMS_OLDS100A_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m0500.u1",
        size: 0x200000,
        crc32: 0x37928CDD,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_OLDS100A_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_OLDS100A: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_OLDS100A_0,
    },
    RomRegionDesc {
        name: "igs028",
        total_size: 0x10000,
        fill_byte: 0x00,
        entries: ROMS_OLDS100A_1,
    },
    RomRegionDesc { name: "user2", total_size: 0x4000, fill_byte: 0xFF, entries: ROMS_OLDS100A_2 },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_OLDS100A_3,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_OLDS100A_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_OLDS100A_5,
    },
    RomRegionDesc { name: "ics", total_size: 0x1000000, fill_byte: 0x00, entries: ROMS_OLDS100A_6 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_OLDS100A_7 },
];
static DESC_OLDS100A: RomSetDesc = RomSetDesc {
    shortname: "olds100a",
    parent: Some("olds"),
    bios: Some("pgm"),
    description: "Oriental Legend Special / Xiyou Shi E Zhuan Super (ver. 100, set 2)",
    year: "1998",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_OLDS100A,
};
static ROMS_OLDS103T_0: &[RomEntry] = &[RomEntry {
    name: "p0500.v103",
    size: 0x400000,
    crc32: 0x17E32E14,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_OLDS103T_1: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t0500.u18",
        size: 0x400000,
        crc32: 0xD881726C,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_t0501.u19",
        size: 0x200000,
        crc32: 0xD2106864,
        offset: 0x580000,
        flags: RomFlags::NONE,
    },
];
static ROMS_OLDS103T_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a0500.u5",
        size: 0x400000,
        crc32: 0x80A59197,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0501.u6",
        size: 0x400000,
        crc32: 0x98C931B1,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0502.u7",
        size: 0x400000,
        crc32: 0xC3FCDF1D,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0503.u8",
        size: 0x400000,
        crc32: 0x066DFFEC,
        offset: 0xc00000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0504.u11",
        size: 0x400000,
        crc32: 0x45337583,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0505.u12",
        size: 0x400000,
        crc32: 0x5B8CF3A5,
        offset: 0x1400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0506.u13",
        size: 0x400000,
        crc32: 0x087AC60C,
        offset: 0x1800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_OLDS103T_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b0500.u9",
        size: 0x400000,
        crc32: 0xCDE07F74,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b0501.u10",
        size: 0x400000,
        crc32: 0x1546C2E9,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b0502.u15",
        size: 0x400000,
        crc32: 0xE97B31C3,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b0503.u16",
        size: 0x400000,
        crc32: 0xE41D98E4,
        offset: 0xc00000,
        flags: RomFlags::NONE,
    },
];
static ROMS_OLDS103T_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m0500.u1",
        size: 0x200000,
        crc32: 0x37928CDD,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_OLDS103T_5: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_OLDS103T: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_OLDS103T_0,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_OLDS103T_1,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_OLDS103T_2,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_OLDS103T_3,
    },
    RomRegionDesc { name: "ics", total_size: 0x1000000, fill_byte: 0x00, entries: ROMS_OLDS103T_4 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_OLDS103T_5 },
];
static DESC_OLDS103T: RomSetDesc = RomSetDesc {
    shortname: "olds103t",
    parent: Some("olds"),
    bios: Some("pgm"),
    description: "Xiyou Shi E Zhuan Super (ver. 103, China, Tencent) (unprotected)",
    year: "1998",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_OLDS103T,
};
static ROMS_KOV_0: &[RomEntry] = &[RomEntry {
    name: "pgm_p0601_v117.u1",
    size: 0x400000,
    crc32: 0xC4D19FE6,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_KOV_1: &[RomEntry] = &[RomEntry {
    name: "kov_igs027a.bin",
    size: 0x4000,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
}];
static ROMS_KOV_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t0600.u11",
        size: 0x800000,
        crc32: 0x4ACC1AD6,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a0600.u2",
        size: 0x800000,
        crc32: 0xD8167834,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0601.u4",
        size: 0x800000,
        crc32: 0xFF7A4373,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0602.u6",
        size: 0x800000,
        crc32: 0xE7A32959,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0603.u9",
        size: 0x400000,
        crc32: 0xEC31ABDA,
        offset: 0x1800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b0600.u5",
        size: 0x800000,
        crc32: 0x7D3CD059,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b0601.u7",
        size: 0x400000,
        crc32: 0xA0BB1C2F,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m0600.u3",
        size: 0x400000,
        crc32: 0x3ADA4FD6,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV_6: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_KOV: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x600000, fill_byte: 0x00, entries: ROMS_KOV_0 },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_KOV_1 },
    RomRegionDesc { name: "igs023", total_size: 0xa00000, fill_byte: 0x00, entries: ROMS_KOV_2 },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_KOV_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_KOV_4,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_KOV_5 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_KOV_6 },
];
static DESC_KOV: RomSetDesc = RomSetDesc {
    shortname: "kov",
    parent: None,
    bios: Some("pgm"),
    description: "Knights of Valour / Sanguo Zhan Ji / Sangoku Senki (ver. 117, Hong Kong)",
    year: "1999",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KOV,
};
static ROMS_KOV115_0: &[RomEntry] = &[RomEntry {
    name: "p0600.115",
    size: 0x400000,
    crc32: 0x527A2924,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_KOV115_1: &[RomEntry] = &[RomEntry {
    name: "kov_igs027a.bin",
    size: 0x4000,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
}];
static ROMS_KOV115_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t0600.u11",
        size: 0x800000,
        crc32: 0x4ACC1AD6,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV115_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a0600.u2",
        size: 0x800000,
        crc32: 0xD8167834,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0601.u4",
        size: 0x800000,
        crc32: 0xFF7A4373,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0602.u6",
        size: 0x800000,
        crc32: 0xE7A32959,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0603.u9",
        size: 0x400000,
        crc32: 0xEC31ABDA,
        offset: 0x1800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV115_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b0600.u5",
        size: 0x800000,
        crc32: 0x7D3CD059,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b0601.u7",
        size: 0x400000,
        crc32: 0xA0BB1C2F,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV115_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m0600.u3",
        size: 0x400000,
        crc32: 0x3ADA4FD6,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV115_6: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_KOV115: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_KOV115_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_KOV115_1 },
    RomRegionDesc { name: "igs023", total_size: 0xa00000, fill_byte: 0x00, entries: ROMS_KOV115_2 },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_KOV115_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_KOV115_4,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_KOV115_5 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_KOV115_6 },
];
static DESC_KOV115: RomSetDesc = RomSetDesc {
    shortname: "kov115",
    parent: Some("kov"),
    bios: Some("pgm"),
    description: "Knights of Valour / Sanguo Zhan Ji / Sangoku Senki (ver. 115)",
    year: "1999",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KOV115,
};
static ROMS_KOV114_0: &[RomEntry] = &[
    RomEntry {
        name: "sav114_u4.u4",
        size: 0x80000,
        crc32: 0x4DB3D4D3,
        offset: 0x100001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "sav114_u7.u7",
        size: 0x80000,
        crc32: 0xB8D12B0C,
        offset: 0x100000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "sav114_u5.u5",
        size: 0x80000,
        crc32: 0x9E586DAB,
        offset: 0x200001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "sav114_u8.u8",
        size: 0x80000,
        crc32: 0xAB129997,
        offset: 0x200000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "sav114_u10.u10",
        size: 0x80000,
        crc32: 0x8F84ECFD,
        offset: 0x300000,
        flags: RomFlags::SWAP_16,
    },
];
static ROMS_KOV114_1: &[RomEntry] = &[RomEntry {
    name: "kov_igs027.bin",
    size: 0x4000,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
}];
static ROMS_KOV114_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t0600.u11",
        size: 0x800000,
        crc32: 0x4ACC1AD6,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV114_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a0600.u2",
        size: 0x800000,
        crc32: 0xD8167834,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0601.u4",
        size: 0x800000,
        crc32: 0xFF7A4373,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0602.u6",
        size: 0x800000,
        crc32: 0xE7A32959,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0603.u9",
        size: 0x400000,
        crc32: 0xEC31ABDA,
        offset: 0x1800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV114_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b0600.u5",
        size: 0x800000,
        crc32: 0x7D3CD059,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b0601.u7",
        size: 0x400000,
        crc32: 0xA0BB1C2F,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV114_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m0600.u3",
        size: 0x400000,
        crc32: 0x3ADA4FD6,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV114_6: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_KOV114: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_KOV114_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_KOV114_1 },
    RomRegionDesc { name: "igs023", total_size: 0xa00000, fill_byte: 0x00, entries: ROMS_KOV114_2 },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_KOV114_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_KOV114_4,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_KOV114_5 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_KOV114_6 },
];
static DESC_KOV114: RomSetDesc = RomSetDesc {
    shortname: "kov114",
    parent: Some("kov"),
    bios: Some("pgm"),
    description: "Knights of Valour / Sanguo Zhan Ji / Sangoku Senki (ver. 114, Hong Kong)",
    year: "1999",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KOV114,
};
static ROMS_KOV111_0: &[RomEntry] = &[
    RomEntry {
        name: "sav111_u4.u4",
        size: 0x80000,
        crc32: 0xAE2F1B4E,
        offset: 0x100001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "sav111_u7.u7",
        size: 0x80000,
        crc32: 0x95EEDF0E,
        offset: 0x100000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "sav111_u5.u5",
        size: 0x80000,
        crc32: 0x5FDD4AA8,
        offset: 0x200001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "sav111_u8.u8",
        size: 0x80000,
        crc32: 0x003CBF49,
        offset: 0x200000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "sav111_u10.u10",
        size: 0x80000,
        crc32: 0xD5536107,
        offset: 0x300000,
        flags: RomFlags::SWAP_16,
    },
];
static ROMS_KOV111_1: &[RomEntry] = &[RomEntry {
    name: "kov_igs027a.bin",
    size: 0x4000,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
}];
static ROMS_KOV111_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t0600.u11",
        size: 0x800000,
        crc32: 0x4ACC1AD6,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV111_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a0600.u2",
        size: 0x800000,
        crc32: 0xD8167834,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0601.u4",
        size: 0x800000,
        crc32: 0xFF7A4373,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0602.u6",
        size: 0x800000,
        crc32: 0xE7A32959,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0603.u9",
        size: 0x400000,
        crc32: 0xEC31ABDA,
        offset: 0x1800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV111_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b0600.u5",
        size: 0x800000,
        crc32: 0x7D3CD059,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b0601.u7",
        size: 0x400000,
        crc32: 0xA0BB1C2F,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV111_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m0600.u3",
        size: 0x400000,
        crc32: 0x3ADA4FD6,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOV111_6: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_KOV111: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_KOV111_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_KOV111_1 },
    RomRegionDesc { name: "igs023", total_size: 0xa00000, fill_byte: 0x00, entries: ROMS_KOV111_2 },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_KOV111_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_KOV111_4,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_KOV111_5 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_KOV111_6 },
];
static DESC_KOV111: RomSetDesc = RomSetDesc {
    shortname: "kov111",
    parent: Some("kov"),
    bios: Some("pgm"),
    description: "Knights of Valour / Sanguo Zhan Ji / Sangoku Senki (ver. 111, Japanese Board)",
    year: "1999",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KOV111,
};
static ROMS_KOVPLUS_0: &[RomEntry] = &[RomEntry {
    name: "pgm_p0603_v119.u1",
    size: 0x400000,
    crc32: 0xE4B0875D,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_KOVPLUS_1: &[RomEntry] = &[RomEntry {
    name: "kov_igs027a.bin",
    size: 0x4000,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
}];
static ROMS_KOVPLUS_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t0600.u11",
        size: 0x800000,
        crc32: 0x4ACC1AD6,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVPLUS_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a0600.u2",
        size: 0x800000,
        crc32: 0xD8167834,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0601.u4",
        size: 0x800000,
        crc32: 0xFF7A4373,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0602.u6",
        size: 0x800000,
        crc32: 0xE7A32959,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0603.u9",
        size: 0x400000,
        crc32: 0xEC31ABDA,
        offset: 0x1800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVPLUS_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b0600.u5",
        size: 0x800000,
        crc32: 0x7D3CD059,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b0601.u7",
        size: 0x400000,
        crc32: 0xA0BB1C2F,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVPLUS_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m0600.u3",
        size: 0x400000,
        crc32: 0x3ADA4FD6,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVPLUS_6: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_KOVPLUS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_KOVPLUS_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_KOVPLUS_1 },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_KOVPLUS_2,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_KOVPLUS_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_KOVPLUS_4,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_KOVPLUS_5 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_KOVPLUS_6 },
];
static DESC_KOVPLUS: RomSetDesc = RomSetDesc {
    shortname: "kovplus",
    parent: None,
    bios: Some("pgm"),
    description: "Knights of Valour Plus / Sanguo Zhan Ji Zhengzong Plus / Sangoku Senki Masamune Plus (ver. 119, set 1)",
    year: "1999",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KOVPLUS,
};
static ROMS_KOVPLUSA_0: &[RomEntry] = &[
    RomEntry {
        name: "v119.u4",
        size: 0x80000,
        crc32: 0x6750388F,
        offset: 0x100001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "v119.u7",
        size: 0x80000,
        crc32: 0xD4101FFD,
        offset: 0x100000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "v119.u5",
        size: 0x80000,
        crc32: 0x8200ECE6,
        offset: 0x200001,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "v119.u8",
        size: 0x80000,
        crc32: 0x71E28F27,
        offset: 0x200000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "v119.u10",
        size: 0x80000,
        crc32: 0x29588EF2,
        offset: 0x300000,
        flags: RomFlags::SWAP_16,
    },
];
static ROMS_KOVPLUSA_1: &[RomEntry] = &[RomEntry {
    name: "kov_igs027a.bin",
    size: 0x4000,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
}];
static ROMS_KOVPLUSA_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t0600.u11",
        size: 0x800000,
        crc32: 0x4ACC1AD6,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVPLUSA_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a0600.u2",
        size: 0x800000,
        crc32: 0xD8167834,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0601.u4",
        size: 0x800000,
        crc32: 0xFF7A4373,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0602.u6",
        size: 0x800000,
        crc32: 0xE7A32959,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0603.u9",
        size: 0x400000,
        crc32: 0xEC31ABDA,
        offset: 0x1800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVPLUSA_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b0600.u5",
        size: 0x800000,
        crc32: 0x7D3CD059,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b0601.u7",
        size: 0x400000,
        crc32: 0xA0BB1C2F,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVPLUSA_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m0600.u3",
        size: 0x400000,
        crc32: 0x3ADA4FD6,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVPLUSA_6: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_KOVPLUSA: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_KOVPLUSA_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_KOVPLUSA_1 },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_KOVPLUSA_2,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_KOVPLUSA_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_KOVPLUSA_4,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_KOVPLUSA_5 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_KOVPLUSA_6 },
];
static DESC_KOVPLUSA: RomSetDesc = RomSetDesc {
    shortname: "kovplusa",
    parent: Some("kovplus"),
    bios: Some("pgm"),
    description: "Knights of Valour Plus / Sanguo Zhan Ji Zhengzong Plus / Sangoku Senki Masamune Plus (ver. 119, set 2)",
    year: "1999",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KOVPLUSA,
};
static ROMS_KOVSGQYZ_0: &[RomEntry] = &[RomEntry {
    name: "pgm_sgqyz.rom",
    size: 0x400000,
    crc32: 0x18E1EED9,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_KOVSGQYZ_1: &[RomEntry] = &[RomEntry {
    name: "kovsgqyz_igs027a.bin",
    size: 0x4000,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
}];
static ROMS_KOVSGQYZ_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t0600.u11",
        size: 0x800000,
        crc32: 0x4ACC1AD6,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVSGQYZ_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a0600.u2",
        size: 0x800000,
        crc32: 0xD8167834,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0601.u4",
        size: 0x800000,
        crc32: 0xFF7A4373,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0602.u6",
        size: 0x800000,
        crc32: 0xE7A32959,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "qyza0603.rom",
        size: 0x800000,
        crc32: 0xC8B92220,
        offset: 0x1800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVSGQYZ_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b0600.u5",
        size: 0x800000,
        crc32: 0x7D3CD059,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "qyzb0601.rom",
        size: 0x800000,
        crc32: 0x64F55882,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVSGQYZ_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m0600.u3",
        size: 0x400000,
        crc32: 0x3ADA4FD6,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVSGQYZ_6: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_KOVSGQYZ: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_KOVSGQYZ_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_KOVSGQYZ_1 },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_KOVSGQYZ_2,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_KOVSGQYZ_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_KOVSGQYZ_4,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_KOVSGQYZ_5 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_KOVSGQYZ_6 },
];
static DESC_KOVSGQYZ: RomSetDesc = RomSetDesc {
    shortname: "kovsgqyz",
    parent: Some("kovplus"),
    bios: Some("pgm"),
    description: "Sanguo Qunying Zhuan Zhengzong Plus (bootleg of Knights of Valour Plus, set 1)",
    year: "1999",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KOVSGQYZ,
};
static ROMS_KOVSGQYZA_0: &[RomEntry] = &[RomEntry {
    name: "pgm_sgqyza.rom",
    size: 0x400000,
    crc32: 0x5A30DCB7,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_KOVSGQYZA_1: &[RomEntry] = &[RomEntry {
    name: "kovsgqyza_igs027a.bin",
    size: 0x4000,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
}];
static ROMS_KOVSGQYZA_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t0600.u11",
        size: 0x800000,
        crc32: 0x4ACC1AD6,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVSGQYZA_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a0600.u2",
        size: 0x800000,
        crc32: 0xD8167834,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0601.u4",
        size: 0x800000,
        crc32: 0xFF7A4373,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0602.u6",
        size: 0x800000,
        crc32: 0xE7A32959,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "qyza0603.rom",
        size: 0x800000,
        crc32: 0xC8B92220,
        offset: 0x1800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVSGQYZA_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b0600.u5",
        size: 0x800000,
        crc32: 0x7D3CD059,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "qyzb0601.rom",
        size: 0x800000,
        crc32: 0x64F55882,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVSGQYZA_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m0600.u3",
        size: 0x400000,
        crc32: 0x3ADA4FD6,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVSGQYZA_6: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_KOVSGQYZA: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_KOVSGQYZA_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_KOVSGQYZA_1 },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_KOVSGQYZA_2,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_KOVSGQYZA_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_KOVSGQYZA_4,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_KOVSGQYZA_5 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_KOVSGQYZA_6 },
];
static DESC_KOVSGQYZA: RomSetDesc = RomSetDesc {
    shortname: "kovsgqyza",
    parent: Some("kovplus"),
    bios: Some("pgm"),
    description: "Sanguo Qunying Zhuan Zhengzong Plus (bootleg of Knights of Valour Plus, set 2)",
    year: "1999",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KOVSGQYZA,
};
static ROMS_KOVSGQYZB_0: &[RomEntry] = &[RomEntry {
    name: "pgm_sgqyzb.rom",
    size: 0x400000,
    crc32: 0x18B8B9C0,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_KOVSGQYZB_1: &[RomEntry] = &[RomEntry {
    name: "kovsgqyzb_igs027a.bin",
    size: 0x4000,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
}];
static ROMS_KOVSGQYZB_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t0600.u11",
        size: 0x800000,
        crc32: 0x4ACC1AD6,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVSGQYZB_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a0600.u2",
        size: 0x800000,
        crc32: 0xD8167834,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0601.u4",
        size: 0x800000,
        crc32: 0xFF7A4373,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0602.u6",
        size: 0x800000,
        crc32: 0xE7A32959,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "qyza0603.rom",
        size: 0x800000,
        crc32: 0xC8B92220,
        offset: 0x1800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVSGQYZB_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b0600.u5",
        size: 0x800000,
        crc32: 0x7D3CD059,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "qyzb0601.rom",
        size: 0x800000,
        crc32: 0x64F55882,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVSGQYZB_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m0600.u3",
        size: 0x400000,
        crc32: 0x3ADA4FD6,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVSGQYZB_6: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_KOVSGQYZB: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_KOVSGQYZB_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_KOVSGQYZB_1 },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_KOVSGQYZB_2,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_KOVSGQYZB_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_KOVSGQYZB_4,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_KOVSGQYZB_5 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_KOVSGQYZB_6 },
];
static DESC_KOVSGQYZB: RomSetDesc = RomSetDesc {
    shortname: "kovsgqyzb",
    parent: Some("kovplus"),
    bios: Some("pgm"),
    description: "Sanguo Qunying Zhuan Zhengzong Plus (bootleg of Knights of Valour Plus, set 3)",
    year: "1999",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KOVSGQYZB,
};
static ROMS_DRGW2_0: &[RomEntry] = &[RomEntry {
    name: "dragon_ii_v-110x.u2",
    size: 0x80000,
    crc32: 0x1978106B,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_DRGW2_1: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t0200.u7",
        size: 0x400000,
        crc32: 0xB0F6534D,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DRGW2_2: &[RomEntry] = &[RomEntry {
    name: "pgm_a0200.u5",
    size: 0x400000,
    crc32: 0x13B95069,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DRGW2_3: &[RomEntry] = &[RomEntry {
    name: "pgm_b0200.u9",
    size: 0x400000,
    crc32: 0x932D0F13,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DRGW2_4: &[RomEntry] = &[RomEntry {
    name: "pgm_m01s.rom",
    size: 0x200000,
    crc32: 0x45AE7159,
    offset: 0x0,
    flags: RomFlags::BIOS_OPTIONAL,
}];
static ROMS_DRGW2_5: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_DRGW2: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x600000, fill_byte: 0x00, entries: ROMS_DRGW2_0 },
    RomRegionDesc { name: "igs023", total_size: 0xa00000, fill_byte: 0x00, entries: ROMS_DRGW2_1 },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROMS_DRGW2_2,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROMS_DRGW2_3,
    },
    RomRegionDesc { name: "ics", total_size: 0x400000, fill_byte: 0x00, entries: ROMS_DRGW2_4 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_DRGW2_5 },
];
static DESC_DRGW2: RomSetDesc = RomSetDesc {
    shortname: "drgw2",
    parent: None,
    bios: Some("pgm"),
    description: "Dragon World II (ver. 110X, Export)",
    year: "1997",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DRGW2,
};
static ROMS_DRGW2100X_0: &[RomEntry] = &[RomEntry {
    name: "dragon_ii_v-100x.u2",
    size: 0x80000,
    crc32: 0x5E71851D,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_DRGW2100X_1: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t0200.u7",
        size: 0x400000,
        crc32: 0xB0F6534D,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DRGW2100X_2: &[RomEntry] = &[RomEntry {
    name: "pgm_a0200.u5",
    size: 0x400000,
    crc32: 0x13B95069,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DRGW2100X_3: &[RomEntry] = &[RomEntry {
    name: "pgm_b0200.u9",
    size: 0x400000,
    crc32: 0x932D0F13,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DRGW2100X_4: &[RomEntry] = &[RomEntry {
    name: "pgm_m01s.rom",
    size: 0x200000,
    crc32: 0x45AE7159,
    offset: 0x0,
    flags: RomFlags::BIOS_OPTIONAL,
}];
static ROMS_DRGW2100X_5: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_DRGW2100X: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_DRGW2100X_0,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_DRGW2100X_1,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROMS_DRGW2100X_2,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROMS_DRGW2100X_3,
    },
    RomRegionDesc { name: "ics", total_size: 0x400000, fill_byte: 0x00, entries: ROMS_DRGW2100X_4 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_DRGW2100X_5 },
];
static DESC_DRGW2100X: RomSetDesc = RomSetDesc {
    shortname: "drgw2100x",
    parent: Some("drgw2"),
    bios: Some("pgm"),
    description: "Dragon World II (ver. 100X, Export)",
    year: "1997",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DRGW2100X,
};
static ROMS_DRGW2100J_0: &[RomEntry] = &[RomEntry {
    name: "dragon_ii_v100j.u2",
    size: 0x80000,
    crc32: 0xF8F8393E,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_DRGW2100J_1: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t0200.u7",
        size: 0x400000,
        crc32: 0xB0F6534D,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DRGW2100J_2: &[RomEntry] = &[RomEntry {
    name: "pgm_a0200.u5",
    size: 0x400000,
    crc32: 0x13B95069,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DRGW2100J_3: &[RomEntry] = &[RomEntry {
    name: "pgm_b0200.u9",
    size: 0x400000,
    crc32: 0x932D0F13,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DRGW2100J_4: &[RomEntry] = &[RomEntry {
    name: "pgm_m01s.rom",
    size: 0x200000,
    crc32: 0x45AE7159,
    offset: 0x0,
    flags: RomFlags::BIOS_OPTIONAL,
}];
static ROMS_DRGW2100J_5: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_DRGW2100J: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_DRGW2100J_0,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_DRGW2100J_1,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROMS_DRGW2100J_2,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROMS_DRGW2100J_3,
    },
    RomRegionDesc { name: "ics", total_size: 0x400000, fill_byte: 0x00, entries: ROMS_DRGW2100J_4 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_DRGW2100J_5 },
];
static DESC_DRGW2100J: RomSetDesc = RomSetDesc {
    shortname: "drgw2100j",
    parent: Some("drgw2"),
    bios: Some("pgm"),
    description: "Chuugokuryuu II (ver. 100J, Japan)",
    year: "1997",
    manufacturer: "IGS (Alta license)",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DRGW2100J,
};
static ROMS_DRGW2101C_0: &[RomEntry] = &[RomEntry {
    name: "dragon_ii_v-101c.u2",
    size: 0x80000,
    crc32: 0xB0C592FA,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_DRGW2101C_1: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t0200.u7",
        size: 0x400000,
        crc32: 0xB0F6534D,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DRGW2101C_2: &[RomEntry] = &[RomEntry {
    name: "pgm_a0200.u5",
    size: 0x400000,
    crc32: 0x13B95069,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DRGW2101C_3: &[RomEntry] = &[RomEntry {
    name: "pgm_b0200.u9",
    size: 0x400000,
    crc32: 0x932D0F13,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DRGW2101C_4: &[RomEntry] = &[RomEntry {
    name: "pgm_m01s.rom",
    size: 0x200000,
    crc32: 0x45AE7159,
    offset: 0x0,
    flags: RomFlags::BIOS_OPTIONAL,
}];
static ROMS_DRGW2101C_5: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_DRGW2101C: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_DRGW2101C_0,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_DRGW2101C_1,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROMS_DRGW2101C_2,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROMS_DRGW2101C_3,
    },
    RomRegionDesc { name: "ics", total_size: 0x400000, fill_byte: 0x00, entries: ROMS_DRGW2101C_4 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_DRGW2101C_5 },
];
static DESC_DRGW2101C: RomSetDesc = RomSetDesc {
    shortname: "drgw2101c",
    parent: Some("drgw2"),
    bios: Some("pgm"),
    description: "Zhongguo Long II (ver. 101C, China)",
    year: "1997",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DRGW2101C,
};
static ROMS_DRGW2100C_0: &[RomEntry] = &[RomEntry {
    name: "dragon_ii_v-100c.u2",
    size: 0x80000,
    crc32: 0x67467981,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_DRGW2100C_1: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t0200.u7",
        size: 0x400000,
        crc32: 0xB0F6534D,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DRGW2100C_2: &[RomEntry] = &[RomEntry {
    name: "pgm_a0200.u5",
    size: 0x400000,
    crc32: 0x13B95069,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DRGW2100C_3: &[RomEntry] = &[RomEntry {
    name: "pgm_b0200.u9",
    size: 0x400000,
    crc32: 0x932D0F13,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DRGW2100C_4: &[RomEntry] = &[RomEntry {
    name: "pgm_m01s.rom",
    size: 0x200000,
    crc32: 0x45AE7159,
    offset: 0x0,
    flags: RomFlags::BIOS_OPTIONAL,
}];
static ROMS_DRGW2100C_5: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_DRGW2100C: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_DRGW2100C_0,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_DRGW2100C_1,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROMS_DRGW2100C_2,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROMS_DRGW2100C_3,
    },
    RomRegionDesc { name: "ics", total_size: 0x400000, fill_byte: 0x00, entries: ROMS_DRGW2100C_4 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_DRGW2100C_5 },
];
static DESC_DRGW2100C: RomSetDesc = RomSetDesc {
    shortname: "drgw2100c",
    parent: Some("drgw2"),
    bios: Some("pgm"),
    description: "Zhongguo Long II (ver. 100C, China)",
    year: "1997",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DRGW2100C,
};
static ROMS_DRGW2100HK_0: &[RomEntry] = &[RomEntry {
    name: "dragon_ii_v-100-h.u2",
    size: 0x80000,
    crc32: 0xC6E2E6EC,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_DRGW2100HK_1: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t0200.u7",
        size: 0x400000,
        crc32: 0xB0F6534D,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_DRGW2100HK_2: &[RomEntry] = &[RomEntry {
    name: "pgm_a0200.u5",
    size: 0x400000,
    crc32: 0x13B95069,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DRGW2100HK_3: &[RomEntry] = &[RomEntry {
    name: "pgm_b0200.u9",
    size: 0x400000,
    crc32: 0x932D0F13,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_DRGW2100HK_4: &[RomEntry] = &[RomEntry {
    name: "pgm_m01s.rom",
    size: 0x200000,
    crc32: 0x45AE7159,
    offset: 0x0,
    flags: RomFlags::BIOS_OPTIONAL,
}];
static ROMS_DRGW2100HK_5: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_DRGW2100HK: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_DRGW2100HK_0,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_DRGW2100HK_1,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROMS_DRGW2100HK_2,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROMS_DRGW2100HK_3,
    },
    RomRegionDesc {
        name: "ics",
        total_size: 0x400000,
        fill_byte: 0x00,
        entries: ROMS_DRGW2100HK_4,
    },
    RomRegionDesc {
        name: "bios",
        total_size: 0x20000,
        fill_byte: 0xFF,
        entries: ROMS_DRGW2100HK_5,
    },
];
static DESC_DRGW2100HK: RomSetDesc = RomSetDesc {
    shortname: "drgw2100hk",
    parent: Some("drgw2"),
    bios: Some("pgm"),
    description: "Dungfong Zi Zyu II (ver. 100H, Hong Kong)",
    year: "1997",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_DRGW2100HK,
};
static ROMS_PUZLSTAR_0: &[RomEntry] = &[
    RomEntry {
        name: "puzzlestar_u1_v100mg.u1",
        size: 0x80000,
        crc32: 0xC6EE43D7,
        offset: 0x100000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "puzzlestar_u2_v100mg.u2",
        size: 0x80000,
        crc32: 0x42AA03CE,
        offset: 0x100001,
        flags: RomFlags::SKIP_1,
    },
];
static ROMS_PUZLSTAR_1: &[RomEntry] = &[RomEntry {
    name: "puzlstar_igs027a.bin",
    size: 0x4000,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
}];
static ROMS_PUZLSTAR_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t0800.u5",
        size: 0x200000,
        crc32: 0xF9D84E59,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_PUZLSTAR_3: &[RomEntry] = &[RomEntry {
    name: "pgm_a0800.u1",
    size: 0x400000,
    crc32: 0xE1E6EC40,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_PUZLSTAR_4: &[RomEntry] = &[RomEntry {
    name: "pgm_b0800.u3",
    size: 0x200000,
    crc32: 0x52E7BEF5,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_PUZLSTAR_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m0800.u2",
        size: 0x400000,
        crc32: 0xE1A46541,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_PUZLSTAR_6: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_PUZLSTAR: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_PUZLSTAR_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_PUZLSTAR_1 },
    RomRegionDesc {
        name: "igs023",
        total_size: 0x500000,
        fill_byte: 0x00,
        entries: ROMS_PUZLSTAR_2,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_PUZLSTAR_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_PUZLSTAR_4,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_PUZLSTAR_5 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_PUZLSTAR_6 },
];
static DESC_PUZLSTAR: RomSetDesc = RomSetDesc {
    shortname: "puzlstar",
    parent: None,
    bios: Some("pgm"),
    description: "Puzzle Star / Mohuan Xingzuo (ver. 100MG, 09/30/99 build)",
    year: "1999",
    manufacturer: "IGS (Metro license)",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_PUZLSTAR,
};
static ROMS_PUZLSTARA_0: &[RomEntry] = &[
    RomEntry {
        name: "v100mg.u1",
        size: 0x80000,
        crc32: 0x5788B77D,
        offset: 0x100000,
        flags: RomFlags::SKIP_1,
    },
    RomEntry {
        name: "v100mg.u2",
        size: 0x80000,
        crc32: 0x4C79D979,
        offset: 0x100001,
        flags: RomFlags::SKIP_1,
    },
];
static ROMS_PUZLSTARA_1: &[RomEntry] = &[RomEntry {
    name: "puzlstar_igs027a.bin",
    size: 0x4000,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
}];
static ROMS_PUZLSTARA_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t0800.u5",
        size: 0x200000,
        crc32: 0xF9D84E59,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_PUZLSTARA_3: &[RomEntry] = &[RomEntry {
    name: "pgm_a0800.u1",
    size: 0x400000,
    crc32: 0xE1E6EC40,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_PUZLSTARA_4: &[RomEntry] = &[RomEntry {
    name: "pgm_b0800.u3",
    size: 0x200000,
    crc32: 0x52E7BEF5,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_PUZLSTARA_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m0800.u2",
        size: 0x400000,
        crc32: 0xE1A46541,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_PUZLSTARA_6: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_PUZLSTARA: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_PUZLSTARA_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_PUZLSTARA_1 },
    RomRegionDesc {
        name: "igs023",
        total_size: 0x500000,
        fill_byte: 0x00,
        entries: ROMS_PUZLSTARA_2,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_PUZLSTARA_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_PUZLSTARA_4,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_PUZLSTARA_5 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_PUZLSTARA_6 },
];
static DESC_PUZLSTARA: RomSetDesc = RomSetDesc {
    shortname: "puzlstara",
    parent: Some("puzlstar"),
    bios: Some("pgm"),
    description: "Puzzle Star / Mohuan Xingzuo (ver. 100MG, 09/20/99 build)",
    year: "1999",
    manufacturer: "IGS (Metro license)",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_PUZLSTARA,
};
static ROMS_PGM3IN1_0: &[RomEntry] = &[RomEntry {
    name: "v-102cn.u3",
    size: 0x200000,
    crc32: 0x72E06B2B,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_PGM3IN1_1: &[RomEntry] = &[RomEntry {
    name: "igs027a_pgm3in1.asic",
    size: 0x4000,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
}];
static ROMS_PGM3IN1_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "u5.u5",
        size: 0x200000,
        crc32: 0xDA375A50,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_PGM3IN1_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a1100.u4",
        size: 0x800000,
        crc32: 0xE32CE499,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1101.u5",
        size: 0x800000,
        crc32: 0x4E7568BC,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1102.u6",
        size: 0x800000,
        crc32: 0x6DA7C143,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1103.u7",
        size: 0x800000,
        crc32: 0x0EBEBFDC,
        offset: 0x1800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ext_bit_cg.u20",
        size: 0x400000,
        crc32: 0xFE314754,
        offset: 0x2000000,
        flags: RomFlags::NONE,
    },
];
static ROMS_PGM3IN1_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b1100.u8",
        size: 0x800000,
        crc32: 0xFA53D6F6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b1101.u9",
        size: 0x800000,
        crc32: 0x001E4C81,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ext_bit_map.u21",
        size: 0x100000,
        crc32: 0xFE31DCA6,
        offset: 0xf00000,
        flags: RomFlags::NONE,
    },
];
static ROMS_PGM3IN1_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m1100.u17",
        size: 0x200000,
        crc32: 0xFB1515F8,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "u16.u16",
        size: 0x800000,
        crc32: 0x714C33E5,
        offset: 0x600000,
        flags: RomFlags::NONE,
    },
];
static ROMS_PGM3IN1_6: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_PGM3IN1: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_PGM3IN1_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_PGM3IN1_1 },
    RomRegionDesc {
        name: "igs023",
        total_size: 0x500000,
        fill_byte: 0x00,
        entries: ROMS_PGM3IN1_2,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x4000000,
        fill_byte: 0x00,
        entries: ROMS_PGM3IN1_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_PGM3IN1_4,
    },
    RomRegionDesc { name: "ics", total_size: 0xe80000, fill_byte: 0x00, entries: ROMS_PGM3IN1_5 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_PGM3IN1_6 },
];
static DESC_PGM3IN1: RomSetDesc = RomSetDesc {
    shortname: "pgm3in1",
    parent: None,
    bios: Some("pgm"),
    description: "Shan Liang San He Yi (Flash 3-in-1) (V102 08/23/04 13:03:26)",
    year: "2004",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_PGM3IN1,
};
static ROMS_PGM3IN1C100_0: &[RomEntry] = &[RomEntry {
    name: "v-100cn.u3",
    size: 0x200000,
    crc32: 0xA39F59B4,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_PGM3IN1C100_1: &[RomEntry] = &[RomEntry {
    name: "igs027a_pgm3in1.asic",
    size: 0x4000,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
}];
static ROMS_PGM3IN1C100_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "u5.u5",
        size: 0x200000,
        crc32: 0xDA375A50,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_PGM3IN1C100_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a1100.u4",
        size: 0x800000,
        crc32: 0xE32CE499,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1101.u5",
        size: 0x800000,
        crc32: 0x4E7568BC,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1102.u6",
        size: 0x800000,
        crc32: 0x6DA7C143,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a1103.u7",
        size: 0x800000,
        crc32: 0x0EBEBFDC,
        offset: 0x1800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ext_bit_cg.u20",
        size: 0x400000,
        crc32: 0xFE314754,
        offset: 0x2000000,
        flags: RomFlags::NONE,
    },
];
static ROMS_PGM3IN1C100_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b1100.u8",
        size: 0x800000,
        crc32: 0xFA53D6F6,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b1101.u9",
        size: 0x800000,
        crc32: 0x001E4C81,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "ext_bit_map.u21",
        size: 0x100000,
        crc32: 0xFE31DCA6,
        offset: 0xf00000,
        flags: RomFlags::NONE,
    },
];
static ROMS_PGM3IN1C100_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m1100.u17",
        size: 0x200000,
        crc32: 0xFB1515F8,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "u16.u16",
        size: 0x800000,
        crc32: 0x714C33E5,
        offset: 0x600000,
        flags: RomFlags::NONE,
    },
];
static ROMS_PGM3IN1C100_6: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_PGM3IN1C100: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_PGM3IN1C100_0,
    },
    RomRegionDesc {
        name: "prot",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: ROMS_PGM3IN1C100_1,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0x500000,
        fill_byte: 0x00,
        entries: ROMS_PGM3IN1C100_2,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x4000000,
        fill_byte: 0x00,
        entries: ROMS_PGM3IN1C100_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_PGM3IN1C100_4,
    },
    RomRegionDesc {
        name: "ics",
        total_size: 0xe80000,
        fill_byte: 0x00,
        entries: ROMS_PGM3IN1C100_5,
    },
    RomRegionDesc {
        name: "bios",
        total_size: 0x20000,
        fill_byte: 0xFF,
        entries: ROMS_PGM3IN1C100_6,
    },
];
static DESC_PGM3IN1C100: RomSetDesc = RomSetDesc {
    shortname: "pgm3in1c100",
    parent: Some("pgm3in1"),
    bios: Some("pgm"),
    description: "Shan Liang San He Yi (Flash 3-in-1) (V100 07/13/04 12:09:20)",
    year: "2004",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 2,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_PGM3IN1C100,
};
static ROMS_OLDSPLUS_0: &[RomEntry] = &[RomEntry {
    name: "v-205cn.u10",
    size: 0x400000,
    crc32: 0x923F7246,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_OLDSPLUS_1: &[RomEntry] = &[RomEntry {
    name: "oldsplus_igs027a.bin",
    size: 0x4000,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
}];
static ROMS_OLDSPLUS_2: &[RomEntry] = &[];
static ROMS_OLDSPLUS_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "igs_t05301w064.u2",
        size: 0x800000,
        crc32: 0x8257BBB0,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_OLDSPLUS_4: &[RomEntry] = &[
    RomEntry {
        name: "igs_a05301w064.u3",
        size: 0x800000,
        crc32: 0x57946FD2,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_a05302w064.u4",
        size: 0x800000,
        crc32: 0x3459A0B8,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_a05303w064.u6",
        size: 0x800000,
        crc32: 0x13475D85,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_a05304w064.u8",
        size: 0x800000,
        crc32: 0xF03EF7A6,
        offset: 0x1800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_OLDSPLUS_5: &[RomEntry] = &[
    RomEntry {
        name: "igs_b05301w064.u9",
        size: 0x800000,
        crc32: 0xFD98F503,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_b05302w064.u11",
        size: 0x800000,
        crc32: 0x9F6094A8,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_OLDSPLUS_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "igs_w05301b032.u5",
        size: 0x400000,
        crc32: 0x86EC83BC,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_OLDSPLUS_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_OLDSPLUS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_OLDSPLUS_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_OLDSPLUS_1 },
    RomRegionDesc {
        name: "user1",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: ROMS_OLDSPLUS_2,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_OLDSPLUS_3,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_OLDSPLUS_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_OLDSPLUS_5,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_OLDSPLUS_6 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_OLDSPLUS_7 },
];
static DESC_OLDSPLUS: RomSetDesc = RomSetDesc {
    shortname: "oldsplus",
    parent: None,
    bios: Some("pgm"),
    description: "Oriental Legend 2 (Korea) / Xiyou Shi E Zhuan Qunmoluanwu (World, China, Japan, Hong Kong, Taiwan) (ver. 205) [Oriental Ex]",
    year: "2004",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_OLDSPLUS,
};
static ROMS_OLDSPLUS203_0: &[RomEntry] = &[RomEntry {
    name: "v-203cn.u10",
    size: 0x400000,
    crc32: 0xC728CADC,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_OLDSPLUS203_1: &[RomEntry] = &[RomEntry {
    name: "oldsplus_igs027a.bin",
    size: 0x4000,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
}];
static ROMS_OLDSPLUS203_2: &[RomEntry] = &[];
static ROMS_OLDSPLUS203_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "igs_t05301w064.u2",
        size: 0x800000,
        crc32: 0x8257BBB0,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_OLDSPLUS203_4: &[RomEntry] = &[
    RomEntry {
        name: "igs_a05301w064.u3",
        size: 0x800000,
        crc32: 0x57946FD2,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_a05302w064.u4",
        size: 0x800000,
        crc32: 0x3459A0B8,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_a05303w064.u6",
        size: 0x800000,
        crc32: 0x13475D85,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_a05304w064.u8",
        size: 0x800000,
        crc32: 0xF03EF7A6,
        offset: 0x1800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_OLDSPLUS203_5: &[RomEntry] = &[
    RomEntry {
        name: "igs_b05301w064.u9",
        size: 0x800000,
        crc32: 0xFD98F503,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_b05302w064.u11",
        size: 0x800000,
        crc32: 0x9F6094A8,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_OLDSPLUS203_6: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "igs_w05301b032.u5",
        size: 0x400000,
        crc32: 0x86EC83BC,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_OLDSPLUS203_7: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_OLDSPLUS203: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_OLDSPLUS203_0,
    },
    RomRegionDesc {
        name: "prot",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: ROMS_OLDSPLUS203_1,
    },
    RomRegionDesc {
        name: "user1",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: ROMS_OLDSPLUS203_2,
    },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_OLDSPLUS203_3,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_OLDSPLUS203_4,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_OLDSPLUS203_5,
    },
    RomRegionDesc {
        name: "ics",
        total_size: 0x800000,
        fill_byte: 0x00,
        entries: ROMS_OLDSPLUS203_6,
    },
    RomRegionDesc {
        name: "bios",
        total_size: 0x20000,
        fill_byte: 0xFF,
        entries: ROMS_OLDSPLUS203_7,
    },
];
static DESC_OLDSPLUS203: RomSetDesc = RomSetDesc {
    shortname: "oldsplus203",
    parent: Some("oldsplus"),
    bios: Some("pgm"),
    description: "Oriental Legend 2 (Korea) / Xiyou Shi E Zhuan Qunmoluanwu (World, China, Japan, Hong Kong, Taiwan) (ver. 203) [Oriental Ex]",
    year: "2004",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_OLDSPLUS203,
};
static ROMS_KOVSHP_0: &[RomEntry] = &[RomEntry {
    name: "p0600h_101.rom",
    size: 0x400000,
    crc32: 0xE1D89A19,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_KOVSHP_1: &[RomEntry] = &[RomEntry {
    name: "kovsh_v100_china.asic",
    size: 0x4000,
    crc32: 0x0F09A5C1,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP,
}];
static ROMS_KOVSHP_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t0600.u2",
        size: 0x800000,
        crc32: 0x4ACC1AD6,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVSHP_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a0600.u3",
        size: 0x800000,
        crc32: 0xD8167834,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0601.u4",
        size: 0x800000,
        crc32: 0xFF7A4373,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0602.u6",
        size: 0x800000,
        crc32: 0xE7A32959,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_a05401w064.u8",
        size: 0x800000,
        crc32: 0x4FD3413E,
        offset: 0x1800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVSHP_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b0600.u9",
        size: 0x800000,
        crc32: 0x7D3CD059,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_b05401w064.u11",
        size: 0x800000,
        crc32: 0x60999757,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVSHP_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m0600.u5",
        size: 0x400000,
        crc32: 0x3ADA4FD6,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVSHP_6: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_KOVSHP: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_KOVSHP_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_KOVSHP_1 },
    RomRegionDesc { name: "igs023", total_size: 0xa00000, fill_byte: 0x00, entries: ROMS_KOVSHP_2 },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_KOVSHP_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_KOVSHP_4,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_KOVSHP_5 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_KOVSHP_6 },
];
static DESC_KOVSHP: RomSetDesc = RomSetDesc {
    shortname: "kovshp",
    parent: None,
    bios: Some("pgm"),
    description: "Knights of Valour Super Heroes Plus / Sanguo Zhan Ji Luanshi Xiaoxiong (ver. 101)",
    year: "2004",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KOVSHP,
};
static ROMS_KOVSHP100_0: &[RomEntry] = &[RomEntry {
    name: "s__s_m-100cn.u10",
    size: 0x400000,
    crc32: 0xE251E8E4,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_KOVSHP100_1: &[RomEntry] = &[RomEntry {
    name: "kovsh_v100_china.asic",
    size: 0x4000,
    crc32: 0x0F09A5C1,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP,
}];
static ROMS_KOVSHP100_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t0600.u2",
        size: 0x800000,
        crc32: 0x4ACC1AD6,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVSHP100_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a0600.u3",
        size: 0x800000,
        crc32: 0xD8167834,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0601.u4",
        size: 0x800000,
        crc32: 0xFF7A4373,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0602.u6",
        size: 0x800000,
        crc32: 0xE7A32959,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_a05401w064.u8",
        size: 0x800000,
        crc32: 0x4FD3413E,
        offset: 0x1800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVSHP100_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b0600.u9",
        size: 0x800000,
        crc32: 0x7D3CD059,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_b05401w064.u11",
        size: 0x800000,
        crc32: 0x60999757,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVSHP100_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m0600.u5",
        size: 0x400000,
        crc32: 0x3ADA4FD6,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVSHP100_6: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_KOVSHP100: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_KOVSHP100_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_KOVSHP100_1 },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_KOVSHP100_2,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_KOVSHP100_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_KOVSHP100_4,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_KOVSHP100_5 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_KOVSHP100_6 },
];
static DESC_KOVSHP100: RomSetDesc = RomSetDesc {
    shortname: "kovshp100",
    parent: Some("kovshp"),
    bios: Some("pgm"),
    description: "Knights of Valour Super Heroes Plus / Sanguo Zhan Ji Luanshi Xiaoxiong (ver. 100)",
    year: "2004",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KOVSHP100,
};
static ROMS_KOVYTZY_0: &[RomEntry] = &[RomEntry {
    name: "ytzy_v201cn.rom",
    size: 0x400000,
    crc32: 0xF3705EA0,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_KOVYTZY_1: &[RomEntry] = &[RomEntry {
    name: "kovsh_v100_china.asic",
    size: 0x4000,
    crc32: 0x0F09A5C1,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP,
}];
static ROMS_KOVYTZY_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_t0600.u2",
        size: 0x800000,
        crc32: 0x4ACC1AD6,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVYTZY_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a0600.u3",
        size: 0x800000,
        crc32: 0xD8167834,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0601.u4",
        size: 0x800000,
        crc32: 0xFF7A4373,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0602.u6",
        size: 0x800000,
        crc32: 0xE7A32959,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_a05401w064.u8",
        size: 0x800000,
        crc32: 0x4FD3413E,
        offset: 0x1800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVYTZY_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b0600.u9",
        size: 0x800000,
        crc32: 0x7D3CD059,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "igs_b05401w064.u11",
        size: 0x800000,
        crc32: 0x60999757,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVYTZY_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m0600.u5",
        size: 0x400000,
        crc32: 0x3ADA4FD6,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVYTZY_6: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_KOVYTZY: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_KOVYTZY_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_KOVYTZY_1 },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_KOVYTZY_2,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_KOVYTZY_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_KOVYTZY_4,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_KOVYTZY_5 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_KOVYTZY_6 },
];
static DESC_KOVYTZY: RomSetDesc = RomSetDesc {
    shortname: "kovytzy",
    parent: None,
    bios: Some("pgm"),
    description: "Knights of Valour Super Heroes / Sanguo Zhan Ji Fengyun Zaiqi / Sangoku Senki Super Heroes (SANGO EX+) (ver. 201 'Yitong Zhongyuan', China)",
    year: "1999",
    manufacturer: "IGS",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KOVYTZY,
};
static ROMS_KOVSHXAS_0: &[RomEntry] = &[RomEntry {
    name: "assg_v202cn.rom",
    size: 0x400000,
    crc32: 0x3B7B627F,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_KOVSHXAS_1: &[RomEntry] = &[RomEntry {
    name: "kovsh_v100_china.asic",
    size: 0x4000,
    crc32: 0x0F09A5C1,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP,
}];
static ROMS_KOVSHXAS_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "t0600.rom",
        size: 0x800000,
        crc32: 0x4ACC1AD6,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVSHXAS_3: &[RomEntry] = &[
    RomEntry {
        name: "a0600.rom",
        size: 0x800000,
        crc32: 0xD8167834,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a0601.rom",
        size: 0x800000,
        crc32: 0xFF7A4373,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a0602.rom",
        size: 0x800000,
        crc32: 0xE7A32959,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a0603as.rom",
        size: 0x800000,
        crc32: 0x7057B37E,
        offset: 0x1800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVSHXAS_4: &[RomEntry] = &[
    RomEntry {
        name: "b0600.rom",
        size: 0x800000,
        crc32: 0x7D3CD059,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "b0601as.rom",
        size: 0x800000,
        crc32: 0x3784FB49,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVSHXAS_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "m0600.rom",
        size: 0x400000,
        crc32: 0x3ADA4FD6,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVSHXAS_6: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_KOVSHXAS: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_KOVSHXAS_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_KOVSHXAS_1 },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_KOVSHXAS_2,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_KOVSHXAS_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_KOVSHXAS_4,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_KOVSHXAS_5 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_KOVSHXAS_6 },
];
static DESC_KOVSHXAS: RomSetDesc = RomSetDesc {
    shortname: "kovshxas",
    parent: Some("kovshp"),
    bios: Some("pgm"),
    description: "Aoshi Sanguo (bootleg of Knights of Valour Super Heroes Plus, V202CN, Oct 6 2008 09:59:26)",
    year: "2008",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KOVSHXAS,
};
static ROMS_KOVLSQH_0: &[RomEntry] = &[RomEntry {
    name: "lsqh_v200cn.rom",
    size: 0x400000,
    crc32: 0x9935A27A,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_KOVLSQH_1: &[RomEntry] = &[RomEntry {
    name: "kovsh_v100_china.asic",
    size: 0x4000,
    crc32: 0x0F09A5C1,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP,
}];
static ROMS_KOVLSQH_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "lsqh2_t01.rom",
        size: 0x800000,
        crc32: 0xD498D97F,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVLSQH_3: &[RomEntry] = &[
    RomEntry {
        name: "lsqh2_a01.rom",
        size: 0x1000000,
        crc32: 0x25AE3EFD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lsqh2_a23.rom",
        size: 0x1000000,
        crc32: 0x7A779112,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lsqh2_a45.rom",
        size: 0x1000000,
        crc32: 0x5D7DE052,
        offset: 0x2000000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVLSQH_4: &[RomEntry] = &[RomEntry {
    name: "lsqh2_b01.rom",
    size: 0x1000000,
    crc32: 0xDF7CA696,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_KOVLSQH_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "lsqh2_m01.rom",
        size: 0x1000000,
        crc32: 0x01AF1B65,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVLSQH_6: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_KOVLSQH: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_KOVLSQH_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_KOVLSQH_1 },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_KOVLSQH_2,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x4000000,
        fill_byte: 0x00,
        entries: ROMS_KOVLSQH_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_KOVLSQH_4,
    },
    RomRegionDesc { name: "ics", total_size: 0x1400000, fill_byte: 0x00, entries: ROMS_KOVLSQH_5 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_KOVLSQH_6 },
];
static DESC_KOVLSQH: RomSetDesc = RomSetDesc {
    shortname: "kovlsqh",
    parent: Some("kovshp"),
    bios: Some("pgm"),
    description: "Luanshi Quanhuang (bootleg of Knights of Valour Super Heroes Plus, ver. 200CN)",
    year: "200?",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KOVLSQH,
};
static ROMS_KOVLSQH2_0: &[RomEntry] = &[RomEntry {
    name: "lsqh2_prg.rom",
    size: 0x400000,
    crc32: 0xD71E3D50,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_KOVLSQH2_1: &[RomEntry] = &[RomEntry {
    name: "kovsh_v100_china.asic",
    size: 0x4000,
    crc32: 0x0F09A5C1,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP,
}];
static ROMS_KOVLSQH2_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "lsqh2_t01.rom",
        size: 0x800000,
        crc32: 0xD498D97F,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVLSQH2_3: &[RomEntry] = &[
    RomEntry {
        name: "lsqh2_a01.rom",
        size: 0x1000000,
        crc32: 0x25AE3EFD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lsqh2_a23.rom",
        size: 0x1000000,
        crc32: 0x7A779112,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lsqh2_a45.rom",
        size: 0x1000000,
        crc32: 0x5D7DE052,
        offset: 0x2000000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVLSQH2_4: &[RomEntry] = &[RomEntry {
    name: "lsqh2_b01.rom",
    size: 0x1000000,
    crc32: 0xDF7CA696,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_KOVLSQH2_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "lsqh2_m01.rom",
        size: 0x1000000,
        crc32: 0x01AF1B65,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVLSQH2_6: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_KOVLSQH2: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_KOVLSQH2_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_KOVLSQH2_1 },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_KOVLSQH2_2,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x4000000,
        fill_byte: 0x00,
        entries: ROMS_KOVLSQH2_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_KOVLSQH2_4,
    },
    RomRegionDesc { name: "ics", total_size: 0x1400000, fill_byte: 0x00, entries: ROMS_KOVLSQH2_5 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_KOVLSQH2_6 },
];
static DESC_KOVLSQH2: RomSetDesc = RomSetDesc {
    shortname: "kovlsqh2",
    parent: Some("kovshp"),
    bios: Some("pgm"),
    description: "Luanshi Quanhuang 2 (bootleg of Knights of Valour Super Heroes Plus, ver. 200CN)",
    year: "200?",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KOVLSQH2,
};
static ROMS_KOVLSJB_0: &[RomEntry] = &[RomEntry {
    name: "lsjb_prg.rom",
    size: 0x400000,
    crc32: 0xADF06B37,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_KOVLSJB_1: &[RomEntry] = &[RomEntry {
    name: "kovsh_v100_china.asic",
    size: 0x4000,
    crc32: 0x0F09A5C1,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP,
}];
static ROMS_KOVLSJB_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "lsqh2_t01.rom",
        size: 0x800000,
        crc32: 0xD498D97F,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVLSJB_3: &[RomEntry] = &[
    RomEntry {
        name: "lsqh2_a01.rom",
        size: 0x1000000,
        crc32: 0x25AE3EFD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lsqh2_a23.rom",
        size: 0x1000000,
        crc32: 0x7A779112,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lsqh2_a45.rom",
        size: 0x1000000,
        crc32: 0x5D7DE052,
        offset: 0x2000000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVLSJB_4: &[RomEntry] = &[RomEntry {
    name: "lsqh2_b01.rom",
    size: 0x1000000,
    crc32: 0xDF7CA696,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_KOVLSJB_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "lsqh2_m01.rom",
        size: 0x1000000,
        crc32: 0x01AF1B65,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVLSJB_6: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_KOVLSJB: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_KOVLSJB_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_KOVLSJB_1 },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_KOVLSJB_2,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x4000000,
        fill_byte: 0x00,
        entries: ROMS_KOVLSJB_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_KOVLSJB_4,
    },
    RomRegionDesc { name: "ics", total_size: 0x1400000, fill_byte: 0x00, entries: ROMS_KOVLSJB_5 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_KOVLSJB_6 },
];
static DESC_KOVLSJB: RomSetDesc = RomSetDesc {
    shortname: "kovlsjb",
    parent: Some("kovshp"),
    bios: Some("pgm"),
    description: "Luanshi Jie Ba (bootleg of Knights of Valour Super Heroes Plus, ver. 200CN, set 1)",
    year: "200?",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KOVLSJB,
};
static ROMS_KOVLSJBA_0: &[RomEntry] = &[RomEntry {
    name: "lsjba_prg.rom",
    size: 0x400000,
    crc32: 0x8B42F456,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_KOVLSJBA_1: &[RomEntry] = &[RomEntry {
    name: "kovsh_v100_china.asic",
    size: 0x4000,
    crc32: 0x0F09A5C1,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP,
}];
static ROMS_KOVLSJBA_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "lsqh2_t01.rom",
        size: 0x800000,
        crc32: 0xD498D97F,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVLSJBA_3: &[RomEntry] = &[
    RomEntry {
        name: "lsqh2_a01.rom",
        size: 0x1000000,
        crc32: 0x25AE3EFD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lsqh2_a23.rom",
        size: 0x1000000,
        crc32: 0x7A779112,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "lsqh2_a45.rom",
        size: 0x1000000,
        crc32: 0x5D7DE052,
        offset: 0x2000000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVLSJBA_4: &[RomEntry] = &[RomEntry {
    name: "lsqh2_b01.rom",
    size: 0x1000000,
    crc32: 0xDF7CA696,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_KOVLSJBA_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "lsqh2_m01.rom",
        size: 0x1000000,
        crc32: 0x01AF1B65,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVLSJBA_6: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_KOVLSJBA: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_KOVLSJBA_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_KOVLSJBA_1 },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_KOVLSJBA_2,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x4000000,
        fill_byte: 0x00,
        entries: ROMS_KOVLSJBA_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_KOVLSJBA_4,
    },
    RomRegionDesc { name: "ics", total_size: 0x1400000, fill_byte: 0x00, entries: ROMS_KOVLSJBA_5 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_KOVLSJBA_6 },
];
static DESC_KOVLSJBA: RomSetDesc = RomSetDesc {
    shortname: "kovlsjba",
    parent: Some("kovshp"),
    bios: Some("pgm"),
    description: "Luanshi Jie Ba (bootleg of Knights of Valour Super Heroes Plus, ver. 200CN, set 2)",
    year: "200?",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KOVLSJBA,
};
static ROMS_KOVGSYX_0: &[RomEntry] = &[RomEntry {
    name: "27c322.u3",
    size: 0x400000,
    crc32: 0x4018559F,
    offset: 0x100000,
    flags: RomFlags::SWAP_16,
}];
static ROMS_KOVGSYX_1: &[RomEntry] = &[RomEntry {
    name: "qhsg_prot.c51",
    size: 0x4000,
    crc32: 0x0F09A5C1,
    offset: 0x0,
    flags: RomFlags::BAD_DUMP,
}];
static ROMS_KOVGSYX_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "t01.u8",
        size: 0x800000,
        crc32: 0xD498D97F,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVGSYX_3: &[RomEntry] = &[
    RomEntry {
        name: "a01.u8",
        size: 0x1000000,
        crc32: 0x25AE3EFD,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a23.u9",
        size: 0x1000000,
        crc32: 0x1F51C140,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "a45.u10",
        size: 0x1000000,
        crc32: 0x5E44FD82,
        offset: 0x2000000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVGSYX_4: &[RomEntry] = &[RomEntry {
    name: "b01.u6",
    size: 0x1000000,
    crc32: 0x779825D3,
    offset: 0x0,
    flags: RomFlags::NONE,
}];
static ROMS_KOVGSYX_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "m01.u5",
        size: 0x1000000,
        crc32: 0xAF5E9BE0,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVGSYX_6: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_KOVGSYX: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_KOVGSYX_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_KOVGSYX_1 },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_KOVGSYX_2,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x4000000,
        fill_byte: 0x00,
        entries: ROMS_KOVGSYX_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_KOVGSYX_4,
    },
    RomRegionDesc { name: "ics", total_size: 0x1400000, fill_byte: 0x00, entries: ROMS_KOVGSYX_5 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_KOVGSYX_6 },
];
static DESC_KOVGSYX: RomSetDesc = RomSetDesc {
    shortname: "kovgsyx",
    parent: Some("kovshp"),
    bios: Some("pgm"),
    description: "Gaishi Xingxiong Tebie Ban (bootleg of Knights of Valour Super Heroes Plus, V302CN, Dec 29 2010 16:31:32)",
    year: "2010",
    manufacturer: "bootleg (WDF)",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KOVGSYX,
};
static ROMS_KOVBL_0: &[RomEntry] = &[
    RomEntry {
        name: "prg1.29f1610ml",
        size: 0x200000,
        crc32: 0xE74FCC47,
        offset: 0x100000,
        flags: RomFlags::SWAP_16,
    },
    RomEntry {
        name: "prg2.am27c4096",
        size: 0x80000,
        crc32: 0x7B3577DC,
        offset: 0x300000,
        flags: RomFlags::SWAP_16,
    },
];
static ROMS_KOVBL_1: &[RomEntry] = &[RomEntry {
    name: "kov_igs027a.bin",
    size: 0x4000,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
}];
static ROMS_KOVBL_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "t0600a 1610",
        size: 0x200000,
        crc32: 0x64E406A1,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "t0600b 1610",
        size: 0x200000,
        crc32: 0x26591209,
        offset: 0x380000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "t0600c 1610",
        size: 0x200000,
        crc32: 0x461DC80C,
        offset: 0x580000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "t0600d 1610",
        size: 0x200000,
        crc32: 0xF7E6B529,
        offset: 0x780000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVBL_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a0600.u2",
        size: 0x800000,
        crc32: 0xD8167834,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0601.u4",
        size: 0x800000,
        crc32: 0xFF7A4373,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0602.u6",
        size: 0x800000,
        crc32: 0xE7A32959,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0603.u9",
        size: 0x400000,
        crc32: 0xEC31ABDA,
        offset: 0x1800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVBL_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b0600.u5",
        size: 0x800000,
        crc32: 0x7D3CD059,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b0601.u7",
        size: 0x400000,
        crc32: 0xA0BB1C2F,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVBL_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m0600.u3",
        size: 0x400000,
        crc32: 0x3ADA4FD6,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVBL_6: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_KOVBL: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x600000, fill_byte: 0x00, entries: ROMS_KOVBL_0 },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_KOVBL_1 },
    RomRegionDesc { name: "igs023", total_size: 0xa00000, fill_byte: 0x00, entries: ROMS_KOVBL_2 },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_KOVBL_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_KOVBL_4,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_KOVBL_5 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_KOVBL_6 },
];
static DESC_KOVBL: RomSetDesc = RomSetDesc {
    shortname: "kovbl",
    parent: Some("kov"),
    bios: Some("pgm"),
    description: "Knights of Valour / Sanguo Zhan Ji / Sangoku Senki (bootleg, ver. 112CN?)",
    year: "199?",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KOVBL,
};
static ROMS_KOVPLUSBL_0: &[RomEntry] = &[
    RomEntry {
        name: "prg1.29f1610ml",
        size: 0x200000,
        crc32: 0x35806D1B,
        offset: 0x100000,
        flags: RomFlags::SWAP_16,
    },
    RomEntry {
        name: "prg2.am27c4096",
        size: 0x80000,
        crc32: 0x7B3577DC,
        offset: 0x300000,
        flags: RomFlags::SWAP_16,
    },
];
static ROMS_KOVPLUSBL_1: &[RomEntry] = &[RomEntry {
    name: "kov_igs027a.bin",
    size: 0x4000,
    crc32: 0x00000000,
    offset: 0x0,
    flags: RomFlags::NO_DUMP.with(RomFlags::OPTIONAL),
}];
static ROMS_KOVPLUSBL_2: &[RomEntry] = &[
    RomEntry {
        name: "pgm_t01s.rom",
        size: 0x200000,
        crc32: 0x1A7123A0,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "t0600a 1610",
        size: 0x200000,
        crc32: 0x64E406A1,
        offset: 0x180000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "t0600b 1610",
        size: 0x200000,
        crc32: 0x26591209,
        offset: 0x380000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "t0600c 1610",
        size: 0x200000,
        crc32: 0x461DC80C,
        offset: 0x580000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "t0600d 1610",
        size: 0x200000,
        crc32: 0xF7E6B529,
        offset: 0x780000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVPLUSBL_3: &[RomEntry] = &[
    RomEntry {
        name: "pgm_a0600.u2",
        size: 0x800000,
        crc32: 0xD8167834,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0601.u4",
        size: 0x800000,
        crc32: 0xFF7A4373,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0602.u6",
        size: 0x800000,
        crc32: 0xE7A32959,
        offset: 0x1000000,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_a0603.u9",
        size: 0x400000,
        crc32: 0xEC31ABDA,
        offset: 0x1800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVPLUSBL_4: &[RomEntry] = &[
    RomEntry {
        name: "pgm_b0600.u5",
        size: 0x800000,
        crc32: 0x7D3CD059,
        offset: 0x0,
        flags: RomFlags::NONE,
    },
    RomEntry {
        name: "pgm_b0601.u7",
        size: 0x400000,
        crc32: 0xA0BB1C2F,
        offset: 0x800000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVPLUSBL_5: &[RomEntry] = &[
    RomEntry {
        name: "pgm_m01s.rom",
        size: 0x200000,
        crc32: 0x45AE7159,
        offset: 0x0,
        flags: RomFlags::BIOS_OPTIONAL,
    },
    RomEntry {
        name: "pgm_m0600.u3",
        size: 0x400000,
        crc32: 0x3ADA4FD6,
        offset: 0x400000,
        flags: RomFlags::NONE,
    },
];
static ROMS_KOVPLUSBL_6: &[RomEntry] = &[RomEntry {
    name: "pgm_p02s.u20",
    size: 0x20000,
    crc32: 0x78C15FA2,
    offset: 0x0,
    flags: RomFlags::SWAP_16.with(RomFlags::BIOS_OPTIONAL),
}];
static REGIONS_KOVPLUSBL: &[RomRegionDesc] = &[
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x600000,
        fill_byte: 0x00,
        entries: ROMS_KOVPLUSBL_0,
    },
    RomRegionDesc { name: "prot", total_size: 0x4000, fill_byte: 0x00, entries: ROMS_KOVPLUSBL_1 },
    RomRegionDesc {
        name: "igs023",
        total_size: 0xa00000,
        fill_byte: 0x00,
        entries: ROMS_KOVPLUSBL_2,
    },
    RomRegionDesc {
        name: "igs023:sprcol",
        total_size: 0x2000000,
        fill_byte: 0x00,
        entries: ROMS_KOVPLUSBL_3,
    },
    RomRegionDesc {
        name: "igs023:sprmask",
        total_size: 0x1000000,
        fill_byte: 0x00,
        entries: ROMS_KOVPLUSBL_4,
    },
    RomRegionDesc { name: "ics", total_size: 0x800000, fill_byte: 0x00, entries: ROMS_KOVPLUSBL_5 },
    RomRegionDesc { name: "bios", total_size: 0x20000, fill_byte: 0xFF, entries: ROMS_KOVPLUSBL_6 },
];
static DESC_KOVPLUSBL: RomSetDesc = RomSetDesc {
    shortname: "kovplusbl",
    parent: Some("kovplus"),
    bios: Some("pgm"),
    description: "Knights of Valour Plus / Sanguo Zhan Ji Zhengzong Plus / Sangoku Senki Masamune Plus (bootleg, ver. 117CN?)",
    year: "199?",
    manufacturer: "bootleg",
    driver_id: DRIVER_ID,
    screen: PGM_SCREEN_H,
    players: 4,
    buttons: 4,
    uses_pointer: false,
    uses_analog: false,
    regions: REGIONS_KOVPLUSBL,
};

/// All registered IGS PGM parent and clone ROM set descriptors.
pub static ROM_SETS: &[&RomSetDesc] = &[
    &DESC_ORLEGEND,
    &DESC_ORLEGENDE,
    &DESC_ORLEGENDC,
    &DESC_ORLEGENDCA,
    &DESC_ORLEGEND111C,
    &DESC_ORLEGEND111T,
    &DESC_ORLEGEND111K,
    &DESC_ORLEGEND105T,
    &DESC_ORLEGEND105K,
    &DESC_KILLBLD,
    &DESC_KILLBLD104,
    &DESC_KILLBLD106,
    &DESC_KILLBLD100,
    &DESC_DRGW3,
    &DESC_DRGW3105,
    &DESC_DRGW3103,
    &DESC_DRGW3100,
    &DESC_DWEX,
    &DESC_DWEX101CN,
    &DESC_PHOTOY2K,
    &DESC_PHOTOY2K104,
    &DESC_PHOTOY2K103J,
    &DESC_PHOTOY2K102J,
    &DESC_KOVSH,
    &DESC_KOVSH103,
    &DESC_KOVSH102,
    &DESC_KOVSH101,
    &DESC_KOVSH100,
    &DESC_KOVQHSGS,
    &DESC_KOV2,
    &DESC_KOV2106,
    &DESC_KOV2104,
    &DESC_KOV2103,
    &DESC_KOV21022,
    &DESC_KOV2102,
    &DESC_KOV2101,
    &DESC_KOV2100,
    &DESC_KOV2P,
    &DESC_KOV2P204,
    &DESC_KOV2P203,
    &DESC_KOV2P202,
    &DESC_KOV2P200,
    &DESC_MARTMAST,
    &DESC_MARTMAST104C,
    &DESC_MARTMAST103C,
    &DESC_MARTMAST102C,
    &DESC_DDP2,
    &DESC_DDP2101,
    &DESC_DDP2100,
    &DESC_DDP2HK,
    &DESC_DDP2101HK,
    &DESC_DDP2100HK,
    &DESC_DDP2K,
    &DESC_DDP2101K,
    &DESC_DDP2100K,
    &DESC_DDP2J,
    &DESC_DDP2101J,
    &DESC_DDP2100J,
    &DESC_DDP2T,
    &DESC_DDP2101T,
    &DESC_DDP2100T,
    &DESC_DDP2C,
    &DESC_DDP2101C,
    &DESC_DDP2100C,
    &DESC_DW2001,
    &DESC_DWPC,
    &DESC_DWPC101J,
    &DESC_DMNFRNT,
    &DESC_DMNFRNT103,
    &DESC_DMNFRNT102,
    &DESC_DMNFRNTPCB,
    &DESC_DDP3,
    &DESC_DDPDOJ,
    &DESC_DDPDOJA,
    &DESC_DDPDOJB,
    &DESC_DDPDOJP,
    &DESC_DDPDOJBLK,
    &DESC_DDPDOJBLKA,
    &DESC_DDPDOJBLKB,
    &DESC_DDPDOJBLKBL,
    &DESC_KET,
    &DESC_KET1,
    &DESC_KETA,
    &DESC_KETB,
    &DESC_KETBL,
    &DESC_KETIKD,
    &DESC_KETARR,
    &DESC_KETARR151,
    &DESC_KETARR15,
    &DESC_KETARR10,
    &DESC_KETARRS151,
    &DESC_KETARRS15,
    &DESC_KETARRF,
    &DESC_ESPGAL,
    &DESC_ESPGALBL,
    &DESC_PUZZLI2,
    &DESC_PUZZLI2S,
    &DESC_KILLBLDP,
    &DESC_THEGLAD,
    &DESC_THEGLAD104,
    &DESC_THEGLAD101,
    &DESC_THEGLAD100,
    &DESC_THEGLADPCB,
    &DESC_THEGLADPCBA,
    &DESC_SVG,
    &DESC_SVGHK,
    &DESC_SVGTW,
    &DESC_SVGPCB,
    &DESC_HAPPY6,
    &DESC_HAPPY6101,
    &DESC_HAPPY6100HK,
    &DESC_HAPPY6100CN,
    &DESC_PY2K2,
    &DESC_PY2K2100,
    &DESC_OLDS,
    &DESC_OLDS100,
    &DESC_OLDS100A,
    &DESC_OLDS103T,
    &DESC_KOV,
    &DESC_KOV115,
    &DESC_KOV114,
    &DESC_KOV111,
    &DESC_KOVPLUS,
    &DESC_KOVPLUSA,
    &DESC_KOVSGQYZ,
    &DESC_KOVSGQYZA,
    &DESC_KOVSGQYZB,
    &DESC_DRGW2,
    &DESC_DRGW2100X,
    &DESC_DRGW2100J,
    &DESC_DRGW2101C,
    &DESC_DRGW2100C,
    &DESC_DRGW2100HK,
    &DESC_PUZLSTAR,
    &DESC_PUZLSTARA,
    &DESC_PGM3IN1,
    &DESC_PGM3IN1C100,
    &DESC_OLDSPLUS,
    &DESC_OLDSPLUS203,
    &DESC_KOVSHP,
    &DESC_KOVSHP100,
    &DESC_KOVYTZY,
    &DESC_KOVSHXAS,
    &DESC_KOVLSQH,
    &DESC_KOVLSQH2,
    &DESC_KOVLSJB,
    &DESC_KOVLSJBA,
    &DESC_KOVGSYX,
    &DESC_KOVBL,
    &DESC_KOVPLUSBL,
];

/// Per-set hardware metadata table parallel to [`ROM_SETS`].
pub static PGM_META: &[PgmMeta] = &[
    PgmMeta {
        shortname: "orlegend",
        crypt: PgmCryptKind::None,
        prot: PgmProtKind::Asic3Orlegend { input_variant: 0 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "orlegende",
        crypt: PgmCryptKind::None,
        prot: PgmProtKind::Asic3Orlegend { input_variant: 0 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "orlegendc",
        crypt: PgmCryptKind::None,
        prot: PgmProtKind::Asic3Orlegend { input_variant: 0 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "orlegendca",
        crypt: PgmCryptKind::None,
        prot: PgmProtKind::Asic3Orlegend { input_variant: 0 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "orlegend111c",
        crypt: PgmCryptKind::None,
        prot: PgmProtKind::Asic3Orlegend { input_variant: 0 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "orlegend111t",
        crypt: PgmCryptKind::None,
        prot: PgmProtKind::Asic3Orlegend { input_variant: 1 },
        post_op: PgmPostLoadOp::None,
        region_default: 0x01,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "orlegend111k",
        crypt: PgmCryptKind::None,
        prot: PgmProtKind::Asic3Orlegend { input_variant: 2 },
        post_op: PgmPostLoadOp::None,
        region_default: 0x04,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "orlegend105t",
        crypt: PgmCryptKind::None,
        prot: PgmProtKind::Asic3Orlegend { input_variant: 1 },
        post_op: PgmPostLoadOp::None,
        region_default: 0x01,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "orlegend105k",
        crypt: PgmCryptKind::None,
        prot: PgmProtKind::Asic3Orlegend { input_variant: 2 },
        post_op: PgmPostLoadOp::None,
        region_default: 0x04,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "killbld",
        crypt: PgmCryptKind::Killbld,
        prot: PgmProtKind::Igs022Igs025Killbld,
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "killbld104",
        crypt: PgmCryptKind::Killbld,
        prot: PgmProtKind::Igs022Igs025Killbld,
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "killbld106",
        crypt: PgmCryptKind::Killbld,
        prot: PgmProtKind::Igs022Igs025Killbld,
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "killbld100",
        crypt: PgmCryptKind::Killbld,
        prot: PgmProtKind::Igs022Igs025Killbld,
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "drgw3",
        crypt: PgmCryptKind::Drgw3,
        prot: PgmProtKind::Igs022Igs025Drgw3 { japan_only: false },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "drgw3105",
        crypt: PgmCryptKind::Drgw3,
        prot: PgmProtKind::Igs022Igs025Drgw3 { japan_only: false },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "drgw3103",
        crypt: PgmCryptKind::Drgw3,
        prot: PgmProtKind::Igs022Igs025Drgw3 { japan_only: false },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "drgw3100",
        crypt: PgmCryptKind::Drgw3,
        prot: PgmProtKind::Igs022Igs025Drgw3 { japan_only: true },
        post_op: PgmPostLoadOp::None,
        region_default: 0x02,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "dwex",
        crypt: PgmCryptKind::Drgw3,
        prot: PgmProtKind::Igs022Igs025Drgw3 { japan_only: false },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "dwex101cn",
        crypt: PgmCryptKind::Drgw3,
        prot: PgmProtKind::Igs022Igs025Drgw3 { japan_only: false },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "photoy2k",
        crypt: PgmCryptKind::Photoy2k,
        prot: PgmProtKind::ArmType1 { sub: Type1ArmSub::Photoy2k },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "photoy2k104",
        crypt: PgmCryptKind::Photoy2k,
        prot: PgmProtKind::ArmType1 { sub: Type1ArmSub::Photoy2k },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "photoy2k103j",
        crypt: PgmCryptKind::Photoy2k,
        prot: PgmProtKind::ArmType1 { sub: Type1ArmSub::Photoy2k },
        post_op: PgmPostLoadOp::None,
        region_default: 0x02,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "photoy2k102j",
        crypt: PgmCryptKind::Photoy2k,
        prot: PgmProtKind::ArmType1 { sub: Type1ArmSub::Photoy2k },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "kovsh",
        crypt: PgmCryptKind::Kovsh,
        prot: PgmProtKind::ArmType1 { sub: Type1ArmSub::Kovsh },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "kovsh103",
        crypt: PgmCryptKind::Kovsh,
        prot: PgmProtKind::ArmType1 { sub: Type1ArmSub::Kovsh },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "kovsh102",
        crypt: PgmCryptKind::Kovsh,
        prot: PgmProtKind::ArmType1 { sub: Type1ArmSub::Kovsh },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "kovsh101",
        crypt: PgmCryptKind::Kovsh,
        prot: PgmProtKind::ArmType1 { sub: Type1ArmSub::Kovsh },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "kovsh100",
        crypt: PgmCryptKind::Kovsh,
        prot: PgmProtKind::ArmType1 { sub: Type1ArmSub::Kovsh },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "kovqhsgs",
        crypt: PgmCryptKind::Kovqhsgs,
        prot: PgmProtKind::ArmType1 { sub: Type1ArmSub::Kovqhsgs },
        post_op: PgmPostLoadOp::Lsqh2AudioContinue,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "kov2",
        crypt: PgmCryptKind::Kov2,
        prot: PgmProtKind::ArmType2 { sub: Type2ArmSub::Kov2, arm_clock_hz: 20000000 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "kov2106",
        crypt: PgmCryptKind::Kov2,
        prot: PgmProtKind::ArmType2 { sub: Type2ArmSub::Kov2, arm_clock_hz: 20000000 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "kov2104",
        crypt: PgmCryptKind::Kov2,
        prot: PgmProtKind::ArmType2 { sub: Type2ArmSub::Kov2, arm_clock_hz: 20000000 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "kov2103",
        crypt: PgmCryptKind::Kov2,
        prot: PgmProtKind::ArmType2 { sub: Type2ArmSub::Kov2, arm_clock_hz: 20000000 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "kov21022",
        crypt: PgmCryptKind::Kov2,
        prot: PgmProtKind::ArmType2 { sub: Type2ArmSub::Kov2, arm_clock_hz: 20000000 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "kov2102",
        crypt: PgmCryptKind::Kov2,
        prot: PgmProtKind::ArmType2 { sub: Type2ArmSub::Kov2, arm_clock_hz: 20000000 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "kov2101",
        crypt: PgmCryptKind::Kov2,
        prot: PgmProtKind::ArmType2 { sub: Type2ArmSub::Kov2, arm_clock_hz: 20000000 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "kov2100",
        crypt: PgmCryptKind::Kov2,
        prot: PgmProtKind::ArmType2 { sub: Type2ArmSub::Kov2, arm_clock_hz: 20000000 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "kov2p",
        crypt: PgmCryptKind::Kov2p,
        prot: PgmProtKind::ArmType2 { sub: Type2ArmSub::Kov2p, arm_clock_hz: 20000000 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "kov2p204",
        crypt: PgmCryptKind::Kov2p,
        prot: PgmProtKind::ArmType2 { sub: Type2ArmSub::Kov2p, arm_clock_hz: 20000000 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "kov2p203",
        crypt: PgmCryptKind::Kov2p,
        prot: PgmProtKind::ArmType2 { sub: Type2ArmSub::Kov2p, arm_clock_hz: 20000000 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "kov2p202",
        crypt: PgmCryptKind::Kov2p,
        prot: PgmProtKind::ArmType2 { sub: Type2ArmSub::Kov2p, arm_clock_hz: 20000000 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "kov2p200",
        crypt: PgmCryptKind::Kov2p,
        prot: PgmProtKind::ArmType2 { sub: Type2ArmSub::Kov2p, arm_clock_hz: 20000000 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "martmast",
        crypt: PgmCryptKind::Martmast,
        prot: PgmProtKind::ArmType2 { sub: Type2ArmSub::Martmast, arm_clock_hz: 22000000 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "martmast104c",
        crypt: PgmCryptKind::Martmast,
        prot: PgmProtKind::ArmType2 { sub: Type2ArmSub::Martmast, arm_clock_hz: 22000000 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "martmast103c",
        crypt: PgmCryptKind::Martmast,
        prot: PgmProtKind::ArmType2 { sub: Type2ArmSub::Martmast, arm_clock_hz: 22000000 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "martmast102c",
        crypt: PgmCryptKind::Martmast,
        prot: PgmProtKind::ArmType2 { sub: Type2ArmSub::Martmast, arm_clock_hz: 22000000 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "ddp2",
        crypt: PgmCryptKind::Ddp2,
        prot: PgmProtKind::ArmType2 { sub: Type2ArmSub::Ddp2, arm_clock_hz: 20000000 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "ddp2101",
        crypt: PgmCryptKind::Ddp2,
        prot: PgmProtKind::ArmType2 { sub: Type2ArmSub::Ddp2, arm_clock_hz: 20000000 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "ddp2100",
        crypt: PgmCryptKind::Ddp2,
        prot: PgmProtKind::ArmType2 { sub: Type2ArmSub::Ddp2, arm_clock_hz: 20000000 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "ddp2hk",
        crypt: PgmCryptKind::Ddp2,
        prot: PgmProtKind::ArmType2 { sub: Type2ArmSub::Ddp2, arm_clock_hz: 20000000 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "ddp2101hk",
        crypt: PgmCryptKind::Ddp2,
        prot: PgmProtKind::ArmType2 { sub: Type2ArmSub::Ddp2, arm_clock_hz: 20000000 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "ddp2100hk",
        crypt: PgmCryptKind::Ddp2,
        prot: PgmProtKind::ArmType2 { sub: Type2ArmSub::Ddp2, arm_clock_hz: 20000000 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "ddp2k",
        crypt: PgmCryptKind::Ddp2,
        prot: PgmProtKind::ArmType2 { sub: Type2ArmSub::Ddp2, arm_clock_hz: 20000000 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "ddp2101k",
        crypt: PgmCryptKind::Ddp2,
        prot: PgmProtKind::ArmType2 { sub: Type2ArmSub::Ddp2, arm_clock_hz: 20000000 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "ddp2100k",
        crypt: PgmCryptKind::Ddp2,
        prot: PgmProtKind::ArmType2 { sub: Type2ArmSub::Ddp2, arm_clock_hz: 20000000 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "ddp2j",
        crypt: PgmCryptKind::Ddp2,
        prot: PgmProtKind::ArmType2 { sub: Type2ArmSub::Ddp2, arm_clock_hz: 20000000 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "ddp2101j",
        crypt: PgmCryptKind::Ddp2,
        prot: PgmProtKind::ArmType2 { sub: Type2ArmSub::Ddp2, arm_clock_hz: 20000000 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "ddp2100j",
        crypt: PgmCryptKind::Ddp2,
        prot: PgmProtKind::ArmType2 { sub: Type2ArmSub::Ddp2, arm_clock_hz: 20000000 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "ddp2t",
        crypt: PgmCryptKind::Ddp2,
        prot: PgmProtKind::ArmType2 { sub: Type2ArmSub::Ddp2, arm_clock_hz: 20000000 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "ddp2101t",
        crypt: PgmCryptKind::Ddp2,
        prot: PgmProtKind::ArmType2 { sub: Type2ArmSub::Ddp2, arm_clock_hz: 20000000 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "ddp2100t",
        crypt: PgmCryptKind::Ddp2,
        prot: PgmProtKind::ArmType2 { sub: Type2ArmSub::Ddp2, arm_clock_hz: 20000000 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "ddp2c",
        crypt: PgmCryptKind::Ddp2,
        prot: PgmProtKind::ArmType2 { sub: Type2ArmSub::Ddp2, arm_clock_hz: 20000000 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "ddp2101c",
        crypt: PgmCryptKind::Ddp2,
        prot: PgmProtKind::ArmType2 { sub: Type2ArmSub::Ddp2, arm_clock_hz: 20000000 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "ddp2100c",
        crypt: PgmCryptKind::Ddp2,
        prot: PgmProtKind::ArmType2 { sub: Type2ArmSub::Ddp2, arm_clock_hz: 20000000 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "dw2001",
        crypt: PgmCryptKind::Martmast,
        prot: PgmProtKind::ArmType2 { sub: Type2ArmSub::Dw2001, arm_clock_hz: 22000000 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "dwpc",
        crypt: PgmCryptKind::Dwpc,
        prot: PgmProtKind::ArmType2 { sub: Type2ArmSub::Dwpc, arm_clock_hz: 22000000 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "dwpc101j",
        crypt: PgmCryptKind::Martmast,
        prot: PgmProtKind::ArmType2 { sub: Type2ArmSub::Dwpc101j, arm_clock_hz: 22000000 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "dmnfrnt",
        crypt: PgmCryptKind::Dmnfrnt,
        prot: PgmProtKind::ArmType3 { sub: Type3ArmSub::Dmnfrnt, arm_clock_hz: 22000000 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "dmnfrnt103",
        crypt: PgmCryptKind::Dmnfrnt,
        prot: PgmProtKind::ArmType3 { sub: Type3ArmSub::Dmnfrnt, arm_clock_hz: 22000000 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "dmnfrnt102",
        crypt: PgmCryptKind::Dmnfrnt,
        prot: PgmProtKind::ArmType3 { sub: Type3ArmSub::Dmnfrnt, arm_clock_hz: 22000000 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "dmnfrntpcb",
        crypt: PgmCryptKind::Dmnfrnt,
        prot: PgmProtKind::ArmType3 { sub: Type3ArmSub::Dmnfrnt, arm_clock_hz: 24000000 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: true,
    },
    PgmMeta {
        shortname: "ddp3",
        crypt: PgmCryptKind::Py2k2,
        prot: PgmProtKind::ArmType1Sim { sub: Type1SimSub::Ddp3, cave_mem: true },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: true,
    },
    PgmMeta {
        shortname: "ddpdoj",
        crypt: PgmCryptKind::Py2k2,
        prot: PgmProtKind::ArmType1Sim { sub: Type1SimSub::Ddp3, cave_mem: true },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: true,
    },
    PgmMeta {
        shortname: "ddpdoja",
        crypt: PgmCryptKind::Py2k2,
        prot: PgmProtKind::ArmType1Sim { sub: Type1SimSub::Ddp3, cave_mem: true },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: true,
    },
    PgmMeta {
        shortname: "ddpdojb",
        crypt: PgmCryptKind::Py2k2,
        prot: PgmProtKind::ArmType1Sim { sub: Type1SimSub::Ddp3, cave_mem: true },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: true,
    },
    PgmMeta {
        shortname: "ddpdojp",
        crypt: PgmCryptKind::None,
        prot: PgmProtKind::None,
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: true,
    },
    PgmMeta {
        shortname: "ddpdojblk",
        crypt: PgmCryptKind::Py2k2,
        prot: PgmProtKind::ArmType1Sim { sub: Type1SimSub::Ddp3, cave_mem: true },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: true,
    },
    PgmMeta {
        shortname: "ddpdojblka",
        crypt: PgmCryptKind::Py2k2,
        prot: PgmProtKind::ArmType1Sim { sub: Type1SimSub::Ddp3, cave_mem: true },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: true,
    },
    PgmMeta {
        shortname: "ddpdojblkb",
        crypt: PgmCryptKind::Py2k2,
        prot: PgmProtKind::ArmType1Sim { sub: Type1SimSub::Ddp3, cave_mem: true },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: true,
    },
    PgmMeta {
        shortname: "ddpdojblkbl",
        crypt: PgmCryptKind::Kovsh,
        prot: PgmProtKind::ArmType1 { sub: Type1ArmSub::Kovsh },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "ket",
        crypt: PgmCryptKind::Ket,
        prot: PgmProtKind::ArmType1Sim { sub: Type1SimSub::Ket, cave_mem: true },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: true,
    },
    PgmMeta {
        shortname: "ket1",
        crypt: PgmCryptKind::Ket,
        prot: PgmProtKind::ArmType1Sim { sub: Type1SimSub::Ket, cave_mem: true },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: true,
    },
    PgmMeta {
        shortname: "keta",
        crypt: PgmCryptKind::Ket,
        prot: PgmProtKind::ArmType1Sim { sub: Type1SimSub::Ket, cave_mem: true },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: true,
    },
    PgmMeta {
        shortname: "ketb",
        crypt: PgmCryptKind::Ket,
        prot: PgmProtKind::ArmType1Sim { sub: Type1SimSub::Ket, cave_mem: true },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: true,
    },
    PgmMeta {
        shortname: "ketbl",
        crypt: PgmCryptKind::Ddp2,
        prot: PgmProtKind::ArmType2 { sub: Type2ArmSub::Ddp2, arm_clock_hz: 20000000 },
        post_op: PgmPostLoadOp::KetblSecondHalf,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: true,
    },
    PgmMeta {
        shortname: "ketikd",
        crypt: PgmCryptKind::Ket,
        prot: PgmProtKind::ArmType1Sim { sub: Type1SimSub::Ket, cave_mem: true },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: true,
    },
    PgmMeta {
        shortname: "ketarr",
        crypt: PgmCryptKind::Ket,
        prot: PgmProtKind::ArmType1Sim { sub: Type1SimSub::Ket, cave_mem: true },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: true,
    },
    PgmMeta {
        shortname: "ketarr151",
        crypt: PgmCryptKind::Ket,
        prot: PgmProtKind::ArmType1Sim { sub: Type1SimSub::Ket, cave_mem: true },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: true,
    },
    PgmMeta {
        shortname: "ketarr15",
        crypt: PgmCryptKind::Ket,
        prot: PgmProtKind::ArmType1Sim { sub: Type1SimSub::Ket, cave_mem: true },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: true,
    },
    PgmMeta {
        shortname: "ketarr10",
        crypt: PgmCryptKind::Ket,
        prot: PgmProtKind::ArmType1Sim { sub: Type1SimSub::Ket, cave_mem: true },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: true,
    },
    PgmMeta {
        shortname: "ketarrs151",
        crypt: PgmCryptKind::Ket,
        prot: PgmProtKind::ArmType1Sim { sub: Type1SimSub::Ket, cave_mem: true },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: true,
    },
    PgmMeta {
        shortname: "ketarrs15",
        crypt: PgmCryptKind::Ket,
        prot: PgmProtKind::ArmType1Sim { sub: Type1SimSub::Ket, cave_mem: true },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: true,
    },
    PgmMeta {
        shortname: "ketarrf",
        crypt: PgmCryptKind::Ket,
        prot: PgmProtKind::ArmType1Sim { sub: Type1SimSub::Ket, cave_mem: true },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: true,
    },
    PgmMeta {
        shortname: "espgal",
        crypt: PgmCryptKind::Espgal,
        prot: PgmProtKind::ArmType1Sim { sub: Type1SimSub::Espgal, cave_mem: true },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: true,
    },
    PgmMeta {
        shortname: "espgalbl",
        crypt: PgmCryptKind::Ddp2,
        prot: PgmProtKind::ArmType2 { sub: Type2ArmSub::Ddp2, arm_clock_hz: 20000000 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "puzzli2",
        crypt: PgmCryptKind::Puzzli2,
        prot: PgmProtKind::ArmType1Sim { sub: Type1SimSub::Puzzli2, cave_mem: false },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: true,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "puzzli2s",
        crypt: PgmCryptKind::Puzzli2,
        prot: PgmProtKind::ArmType1Sim { sub: Type1SimSub::Puzzli2, cave_mem: false },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: true,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "killbldp",
        crypt: PgmCryptKind::Killbldp,
        prot: PgmProtKind::ArmType3 { sub: Type3ArmSub::Killbldp, arm_clock_hz: 33868800 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "theglad",
        crypt: PgmCryptKind::Theglad,
        prot: PgmProtKind::ArmType3 { sub: Type3ArmSub::Theglad, arm_clock_hz: 22000000 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "theglad104",
        crypt: PgmCryptKind::Theglad,
        prot: PgmProtKind::ArmType3 { sub: Type3ArmSub::Theglad, arm_clock_hz: 22000000 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "theglad101",
        crypt: PgmCryptKind::Theglad,
        prot: PgmProtKind::ArmType3 { sub: Type3ArmSub::Theglad, arm_clock_hz: 22000000 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "theglad100",
        crypt: PgmCryptKind::Theglada,
        prot: PgmProtKind::ArmType3 { sub: Type3ArmSub::Theglada, arm_clock_hz: 22000000 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "thegladpcb",
        crypt: PgmCryptKind::Theglad,
        prot: PgmProtKind::ArmType3 { sub: Type3ArmSub::Theglad, arm_clock_hz: 33000000 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: true,
    },
    PgmMeta {
        shortname: "thegladpcba",
        crypt: PgmCryptKind::Theglad,
        prot: PgmProtKind::ArmType3 { sub: Type3ArmSub::Theglad, arm_clock_hz: 33000000 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: true,
    },
    PgmMeta {
        shortname: "svg",
        crypt: PgmCryptKind::Svg,
        prot: PgmProtKind::ArmType3 { sub: Type3ArmSub::Svg, arm_clock_hz: 33000000 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "svghk",
        crypt: PgmCryptKind::Svgpcb,
        prot: PgmProtKind::ArmType3 { sub: Type3ArmSub::Svgpcb, arm_clock_hz: 33000000 },
        post_op: PgmPostLoadOp::None,
        region_default: 0x04,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "svgtw",
        crypt: PgmCryptKind::Svgpcb,
        prot: PgmProtKind::ArmType3 { sub: Type3ArmSub::Svgpcb, arm_clock_hz: 33000000 },
        post_op: PgmPostLoadOp::None,
        region_default: 0x01,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "svgpcb",
        crypt: PgmCryptKind::Svgpcb,
        prot: PgmProtKind::ArmType3 { sub: Type3ArmSub::Svgpcb, arm_clock_hz: 33000000 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: true,
    },
    PgmMeta {
        shortname: "happy6",
        crypt: PgmCryptKind::Happy6,
        prot: PgmProtKind::ArmType3 { sub: Type3ArmSub::Happy6, arm_clock_hz: 24000000 },
        post_op: PgmPostLoadOp::None,
        region_default: 0x00,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "happy6101",
        crypt: PgmCryptKind::Happy6,
        prot: PgmProtKind::ArmType3 { sub: Type3ArmSub::Happy6, arm_clock_hz: 24000000 },
        post_op: PgmPostLoadOp::None,
        region_default: 0x00,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "happy6100hk",
        crypt: PgmCryptKind::Happy6,
        prot: PgmProtKind::ArmType3 { sub: Type3ArmSub::Happy6, arm_clock_hz: 24000000 },
        post_op: PgmPostLoadOp::None,
        region_default: 0x02,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "happy6100cn",
        crypt: PgmCryptKind::Happy6,
        prot: PgmProtKind::ArmType3 { sub: Type3ArmSub::Happy6, arm_clock_hz: 24000000 },
        post_op: PgmPostLoadOp::None,
        region_default: 0x00,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "py2k2",
        crypt: PgmCryptKind::Py2k2,
        prot: PgmProtKind::ArmType1Sim { sub: Type1SimSub::Py2k2, cave_mem: false },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "py2k2100",
        crypt: PgmCryptKind::Py2k2,
        prot: PgmProtKind::ArmType1Sim { sub: Type1SimSub::Py2k2, cave_mem: false },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "olds",
        crypt: PgmCryptKind::None,
        prot: PgmProtKind::Igs028Igs025Olds,
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "olds100",
        crypt: PgmCryptKind::None,
        prot: PgmProtKind::Igs028Igs025Olds,
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "olds100a",
        crypt: PgmCryptKind::None,
        prot: PgmProtKind::Igs028Igs025Olds,
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "olds103t",
        crypt: PgmCryptKind::None,
        prot: PgmProtKind::None,
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "kov",
        crypt: PgmCryptKind::Kov,
        prot: PgmProtKind::ArmType1Sim { sub: Type1SimSub::Kov, cave_mem: false },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "kov115",
        crypt: PgmCryptKind::Kov,
        prot: PgmProtKind::ArmType1Sim { sub: Type1SimSub::Kov, cave_mem: false },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "kov114",
        crypt: PgmCryptKind::Kov,
        prot: PgmProtKind::ArmType1Sim { sub: Type1SimSub::Kov, cave_mem: false },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "kov111",
        crypt: PgmCryptKind::Kov,
        prot: PgmProtKind::ArmType1Sim { sub: Type1SimSub::Kov, cave_mem: false },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "kovplus",
        crypt: PgmCryptKind::Kov,
        prot: PgmProtKind::ArmType1Sim { sub: Type1SimSub::Kov, cave_mem: false },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "kovplusa",
        crypt: PgmCryptKind::Kov,
        prot: PgmProtKind::ArmType1Sim { sub: Type1SimSub::Kov, cave_mem: false },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "kovsgqyz",
        crypt: PgmCryptKind::None,
        prot: PgmProtKind::ArmType1Sim { sub: Type1SimSub::KovBoot, cave_mem: false },
        post_op: PgmPostLoadOp::None,
        region_default: 0x00,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "kovsgqyza",
        crypt: PgmCryptKind::None,
        prot: PgmProtKind::ArmType1Sim { sub: Type1SimSub::KovBoot, cave_mem: false },
        post_op: PgmPostLoadOp::None,
        region_default: 0x00,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "kovsgqyzb",
        crypt: PgmCryptKind::None,
        prot: PgmProtKind::ArmType1Sim { sub: Type1SimSub::KovBoot, cave_mem: false },
        post_op: PgmPostLoadOp::None,
        region_default: 0x00,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "drgw2",
        crypt: PgmCryptKind::Drgw2,
        prot: PgmProtKind::Igs012Igs025Drgw2 { variant: 0 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "drgw2100x",
        crypt: PgmCryptKind::Drgw2,
        prot: PgmProtKind::Igs012Igs025Drgw2 { variant: 1 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "drgw2100j",
        crypt: PgmCryptKind::Drgw2,
        prot: PgmProtKind::Igs012Igs025Drgw2 { variant: 2 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "drgw2101c",
        crypt: PgmCryptKind::Drgw2,
        prot: PgmProtKind::Igs012Igs025Drgw2 { variant: 3 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "drgw2100c",
        crypt: PgmCryptKind::Drgw2,
        prot: PgmProtKind::Igs012Igs025Drgw2 { variant: 4 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "drgw2100hk",
        crypt: PgmCryptKind::Drgw2,
        prot: PgmProtKind::Igs012Igs025Drgw2 { variant: 5 },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "puzlstar",
        crypt: PgmCryptKind::Pstar,
        prot: PgmProtKind::ArmType1Sim { sub: Type1SimSub::Pstar, cave_mem: false },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "puzlstara",
        crypt: PgmCryptKind::Pstar,
        prot: PgmProtKind::ArmType1Sim { sub: Type1SimSub::Pstar, cave_mem: false },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "pgm3in1",
        crypt: PgmCryptKind::Pgm3in1,
        prot: PgmProtKind::ArmType1Sim { sub: Type1SimSub::Pgm3in1, cave_mem: false },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: true,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "pgm3in1c100",
        crypt: PgmCryptKind::Pgm3in1,
        prot: PgmProtKind::ArmType1Sim { sub: Type1SimSub::Pgm3in1, cave_mem: false },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: true,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "oldsplus",
        crypt: PgmCryptKind::Oldsplus,
        prot: PgmProtKind::ArmType1Sim { sub: Type1SimSub::Oldsplus, cave_mem: false },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "oldsplus203",
        crypt: PgmCryptKind::Oldsplus,
        prot: PgmProtKind::ArmType1Sim { sub: Type1SimSub::Oldsplus, cave_mem: false },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "kovshp",
        crypt: PgmCryptKind::Kovshp,
        prot: PgmProtKind::ArmType1 { sub: Type1ArmSub::Kovshp },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "kovshp100",
        crypt: PgmCryptKind::Kovshp,
        prot: PgmProtKind::ArmType1 { sub: Type1ArmSub::Kovshp },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "kovytzy",
        crypt: PgmCryptKind::Kovshp,
        prot: PgmProtKind::ArmType1 { sub: Type1ArmSub::Kovshp },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "kovshxas",
        crypt: PgmCryptKind::None,
        prot: PgmProtKind::ArmType1 { sub: Type1ArmSub::Kovshxas },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "kovlsqh",
        crypt: PgmCryptKind::Kovlsqh2,
        prot: PgmProtKind::ArmType1 { sub: Type1ArmSub::Kovlsqh2 },
        post_op: PgmPostLoadOp::Lsqh2AudioContinue,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "kovlsqh2",
        crypt: PgmCryptKind::Kovlsqh2,
        prot: PgmProtKind::ArmType1 { sub: Type1ArmSub::Kovlsqh2 },
        post_op: PgmPostLoadOp::Lsqh2AudioContinue,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "kovlsjb",
        crypt: PgmCryptKind::Kovlsqh2,
        prot: PgmProtKind::ArmType1 { sub: Type1ArmSub::Kovlsqh2 },
        post_op: PgmPostLoadOp::Lsqh2AudioContinue,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "kovlsjba",
        crypt: PgmCryptKind::Kovlsqh2,
        prot: PgmProtKind::ArmType1 { sub: Type1ArmSub::Kovlsqh2 },
        post_op: PgmPostLoadOp::Lsqh2AudioContinue,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "kovgsyx",
        crypt: PgmCryptKind::Kovqhsgs,
        prot: PgmProtKind::ArmType1 { sub: Type1ArmSub::Kovqhsgs },
        post_op: PgmPostLoadOp::Lsqh2AudioContinue,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "kovbl",
        crypt: PgmCryptKind::Kov,
        prot: PgmProtKind::ArmType1Sim { sub: Type1SimSub::Kov, cave_mem: false },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
    PgmMeta {
        shortname: "kovplusbl",
        crypt: PgmCryptKind::Kov,
        prot: PgmProtKind::ArmType1Sim { sub: Type1SimSub::Kov, cave_mem: false },
        post_op: PgmPostLoadOp::None,
        region_default: 0xFF,
        irq4_disabled: false,
        has_own_bios: false,
    },
];

/// Looks up [`PgmMeta`] by archive shortname.
#[must_use]
pub fn meta_for(shortname: &str) -> &'static PgmMeta {
    PGM_META.iter().find(|m| m.shortname.eq_ignore_ascii_case(shortname)).unwrap_or(&PGM_META[0])
}
