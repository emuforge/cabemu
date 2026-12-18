//! Audited MAME `mame0289` ROM manifests and hardware descriptors for Sega System 32 and
//! Sega System Multi 32 boards (`sega/segas32.cpp`).
//!
//! Covers all 53 System 32 and Multi 32 sets (24 parents and 29 clones). Sprite ROMs that
//! use 64-bit interleaved byte or word loads (`ROM_LOAD64_BYTE` / `ROM_LOAD64_WORD`) are
//! stored in contiguous lane slots inside the `"sprites"` region and assembled into
//! big-endian 32-bit sprite words at driver initialization according to [`SpriteRomLayout`].
#![forbid(unsafe_code)]

use cab_rom::{Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec};

/// Sega System 32 / Multi 32 native display specification (toggles dynamically between
/// `320x224` and `416x224` at 60.0 Hz via `videoram[0x1FF00/2]` bit 15).
pub const SCREEN_S32: ScreenSpec =
    ScreenSpec { width: 416, height: 224, refresh_hz: 60.0, orientation: Orientation::Horizontal };

/// Holosseum uses a flipped mirror display (`ORIENTATION_FLIP_Y`, represented as `Rotate180`
/// for upright display in standard orientation or standard horizontal with Y-flip in video).
pub const SCREEN_S32_HOLO: ScreenSpec =
    ScreenSpec { width: 416, height: 224, refresh_hz: 60.0, orientation: Orientation::Horizontal };

const F_NONE: RomFlags = RomFlags::NONE;
const F_OPT: RomFlags = RomFlags::OPTIONAL;
const F_SKIP1: RomFlags = RomFlags::SKIP_1;
const F_SKIP3: RomFlags = RomFlags::SKIP_3;
const F_G2S2: RomFlags = RomFlags::GROUP_2_SKIP_2;
const F_G2S2_SWAP: RomFlags = RomFlags::GROUP_2_SKIP_2.with(RomFlags::SWAP_16);

const fn rom(
    name: &'static str,
    size: usize,
    crc32: u32,
    offset: usize,
    flags: RomFlags,
) -> RomEntry {
    RomEntry { name, size, crc32, offset, flags }
}

/// Hardware sub-variant for a Sega System 32 or Multi 32 set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum S32BoardKind {
    /// Standard System 32 PCB (V60 @ 16.1 MHz, 2x YM3438 + RF5C68, 1x 315-5296).
    System32,
    /// System 32 + 837-7536 analog A/D PCB (MSM6253 4-channel ADC).
    System32Analog,
    /// System 32 + 837-7968 4-player / fighting i8255 PPI PCB.
    System32Ppi4p,
    /// System 32 + 837-8685 triple uPD4701A trackball PCB (`sonic`, `sonicp`).
    System32Trackball,
    /// System 32 + V25 protection sub-board + i8255 PPI (`ga2*`, `arabfgt*`).
    System32V25,
    /// System 32 dual-PCB direct link + analog (`f1en*`).
    System32DualDirect,
    /// System 32 dual-PCB direct link + analog + uPD7725 math DSP (`arescue*`).
    System32DualDsp,
    /// System 32 + SCSI CD-ROM board (`kokoroj*`).
    System32Cd,
    /// System Multi 32 base PCB (V70 @ 20 MHz, YM3438 + MultiPCM, 2x 315-5296).
    Multi32,
    /// System Multi 32 + banked MSM6253 analog A/D PCB (`orunners*`, `scross*`).
    Multi32Analog,
    /// System Multi 32 + 6-player i8255 PPI PCB (`harddunk*`).
    Multi32Ppi6p,
}

impl S32BoardKind {
    /// Returns `true` for System Multi 32 boards.
    #[must_use]
    pub const fn is_multi32(self) -> bool {
        matches!(self, Self::Multi32 | Self::Multi32Analog | Self::Multi32Ppi6p)
    }

    /// Returns `true` when an MSM6253 ADC is mapped at `0xC00050..=0xC00057`.
    #[must_use]
    pub const fn has_adc(self) -> bool {
        matches!(
            self,
            Self::System32Analog
                | Self::System32DualDirect
                | Self::System32DualDsp
                | Self::Multi32Analog
        )
    }

    /// Returns `true` when an i8255 PPI is mapped at `0xC00060..=0xC00067`.
    #[must_use]
    pub const fn has_ppi(self) -> bool {
        matches!(self, Self::System32Ppi4p | Self::System32V25 | Self::Multi32Ppi6p)
    }
}

/// Game-specific protection / patch type on System 32.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum S32Protection {
    /// No special protection handler.
    None,
    /// Golden Axe: Revenge of Death Adder V25 DPRAM protection simulation.
    Ga2,
    /// Arabian Fight V25 DPRAM protection simulation.
    ArabFgt,
    /// SegaSonic the Hedgehog rev. C level-load protection (`0x20E5C4`).
    Sonic,
    /// Burning Rival FD1149 read/write protection (`0x20BA00` / `0xA00000`).
    Brival,
    /// Dark Edge FD1149 VBLANK RAM patch + `0xA00000` stubs.
    DarkEdge,
    /// F1 Super Lap FD1149 VBLANK RAM patch (`0x20F7C6`, `0x20EE81`).
    F1Lap,
    /// Dragon Ball Z V.R.V.S. FD1149 protection write (`0xA00000`).
    DbzVrvs,
    /// The J.League 1994 FD1149 protection write (`0x20F700`).
    JLeague,
    /// Air Rescue uPD7725 math DSP HLE (`0xA00000..=0xA00007`) + dual-PCB comms.
    AirRescue,
    /// F1 Exhaust Note dual-PCB direct comms (`0x810000`, `0x818000`).
    F1En,
    /// Jurassic Park drive-board bypass ROM patch (`0xC15A8`).
    JPark,
}

/// Control scheme used for mapping [`cab_board::FrameInput`] onto System 32 / Multi 32 I/O.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum S32ControlScheme {
    /// Standard 2-player 8-way joystick + 3 buttons (`svf`, `jleague`, `holo`, `dbzvrvs`, `as1`).
    Standard2p,
    /// 4-player beat-em-up (`ga2`, `arabfgt`, `spidman`).
    BeatEmUp4p {
        /// US cabinets (`ga2u`, `arabfgtu`, `spidmanu`) move Coin 1/2 to `EXTRA3` bits 3/2.
        us_coin_order: bool,
    },
    /// 6-button fighting game (`brival`).
    Fighter6Btn,
    /// 5-button fighting game (`darkedge`, buttons shifted to P1/P2 bits 1..2 + EXTRA2).
    DarkEdge5Btn,
    /// 6-player Multi 32 sports (`harddunk`).
    Sports6p,
    /// Single-screen System 32 driving (`radm`, `radr`, `f1en`, `f1lap`, `slipstrm`).
    DrivingS32 {
        /// True for `radm` (buttons on bits 1..2: Light/Wiper).
        radm_buttons: bool,
        /// True for `radr`/`slipstrm` (single toggle gear on bit 0).
        toggle_gear: bool,
    },
    /// Multi 32 twin-screen driving (`orunners`).
    DrivingOutRunners,
    /// Multi 32 twin-screen motocross (`scross` - reversed steering, active-high wheelie bit 1).
    DrivingStadiumCross,
    /// Dual-player analog light gun (`alien3`, `jpark`).
    LightGun2p {
        /// True for `alien3` (swapped Coin1/Coin2 and 2 buttons per gun).
        is_alien3: bool,
    },
    /// 3-player trackball (`sonic`, `sonicp`).
    Trackball3p,
    /// Dual-stick boxing (`titlef`).
    DualStickTitleFight,
    /// Flight stick (`arescue` - reversed X, Y, Z throttle + 2 triggers).
    FlightAirRescue,
    /// 4-player 4-button quiz (`kokoroj`, `kokoroj2`).
    Quiz4p,
}

/// Describes how the contiguous lane slices in `"sprites"` interleave into big-endian `u32` words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpriteRomLayout {
    /// No sprite ROMs (`as1`, `as1a`).
    Empty,
    /// 8 byte-wide ROMs of `chip_size` bytes each at offsets `0..8*chip_size` (`ROM_LOAD64_BYTE`).
    Load64Byte {
        /// Size of each of the 8 byte-lane ROMs in bytes (`0x80000` or `0x100000`).
        chip_size: usize,
    },
    /// 4 or 8 word-wide ROMs (`ROM_LOAD64_WORD`), 4 lanes at `0..4*lo_size` and optional 4 lanes
    /// at `0x800000..0x800000+4*hi_size` (stride 8 -> 2 BE `u32` words per 64-bit group).
    Load64Word {
        /// Size of each lower-bank word-lane ROM (`0x100000` or `0x200000`).
        lo_size: usize,
        /// Size of each upper-bank word-lane ROM (`0`, `0x100000`, or `0x200000`).
        hi_size: usize,
    },
}

/// Mirroring descriptor for `"maincpu"` (`0x200000` bytes).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MainRomMirror {
    /// `0x000000..0x020000` repeated 8x across `0x000000..0x0FFFFF`; upper half untouched.
    Lo128x8,
    /// `0x000000..0x020000` x4 and `0x080000..0x0A0000` x4; upper half untouched.
    Lo128x4Pair,
    /// Same as `Lo128x4Pair` plus `0x100000..0x17FFFF` mirrored to `0x180000..0x1FFFFF`.
    Lo128x4PairHi512x2,
    /// Same as `Lo128x4Pair` plus `0x100000..0x13FFFF` repeated 4x across `0x100000..0x1FFFFF`.
    Lo128x4PairHi256x4,
    /// `0x000000..0x020000` x8 plus `0x100000..0x17FFFF` mirrored to `0x180000..0x1FFFFF`.
    Lo128x8Hi512x2,
    /// `0x000000..0x040000` x2 and `0x080000..0x0C0000` x2; upper half untouched.
    Lo256x2Pair,
    /// `0x000000..0x080000` repeated 2x across `0x000000..0x0FFFFF`; upper half untouched.
    Lo512x2,
    /// Flat (no mirroring needed; `dbzvrvs`).
    Flat,
    /// Multi 32: `0x000000..0x03FFFF` repeated 4x across `0x000000..0x0FFFFF`.
    Lo256x4,
    /// Multi 32: `0x000000..0x07FFFF` repeated 4x across full `0x000000..0x1FFFFF` (`titlefu`/`titlefj`).
    Full512x4,
}

/// Mirroring descriptor for `"soundcpu"`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SoundRomMirror {
    /// System 32: `0x000000` (`base_size`) tiled to `0x100000`, and each 1 MiB bank `1..4`
    /// with `bank_size == 0x80000` tiled x2.
    System32 {
        /// Base sound program ROM size (`0x10000`, `0x20000`, or `0x40000`).
        base_size: usize,
        /// True when banks at `0x100000..0x3FFFFF` are 512 KiB ROMs mirrored x2.
        banks_512k_x2: bool,
    },
    /// Multi 32: `0x00000` (`0x20000`) tiled x4 to `0x80000`, or flat `0x80000`.
    Multi32 {
        /// Base ROM size (`0x20000` or `0x80000`).
        base_size: usize,
    },
}

/// Complete per-game hardware configuration for `SegaS32Driver`.
#[derive(Clone, Copy, Debug)]
pub struct S32GameConfig {
    /// Board variant.
    pub board: S32BoardKind,
    /// Per-game protection handler.
    pub protection: S32Protection,
    /// Control scheme.
    pub controls: S32ControlScheme,
    /// Sprite ROM lane assembly layout.
    pub sprite_layout: SpriteRomLayout,
    /// Main CPU ROM mirror pattern.
    pub main_mirror: MainRomMirror,
    /// Sound CPU ROM mirror pattern.
    pub sound_mirror: SoundRomMirror,
    /// True for Stadium Cross (`scross_bank_w` sets both MultiPCM bank halves to `data & 7`).
    pub scross_pcm_bank: bool,
    /// True for Holosseum (`ORIENTATION_FLIP_Y`).
    pub flip_y: bool,
    /// True for `kokoroj*` (SW1:4 defaults to 0 = CD & Printer Off so game boots without CD).
    pub dip_cd_off: bool,
}

/// Program of the link board a game drives at `0x800000` (`segas32.cpp` `set_linktype`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum S32Link {
    /// No link program modelled: the board only holds its RAM and CN/FG flags.
    None,
    /// EPR-14084 (Rad Rally).
    Epr14084,
}

/// Looks up the link board program of a shortname.
#[must_use]
pub fn link_program(shortname: &str) -> S32Link {
    match shortname {
        "radr" | "radru" | "radrj" => S32Link::Epr14084,
        _ => S32Link::None,
    }
}

/// Looks up the [`S32GameConfig`] for a Sega System 32 / Multi 32 shortname.
#[must_use]
pub fn game_config(shortname: &str) -> S32GameConfig {
    match shortname {
        "arescue" | "arescueu" | "arescuej" => S32GameConfig {
            board: S32BoardKind::System32DualDsp,
            protection: S32Protection::AirRescue,
            controls: S32ControlScheme::FlightAirRescue,
            sprite_layout: SpriteRomLayout::Load64Byte { chip_size: 0x10_0000 },
            main_mirror: MainRomMirror::Lo128x4Pair,
            sound_mirror: SoundRomMirror::System32 { base_size: 0x4_0000, banks_512k_x2: true },
            scross_pcm_bank: false,
            flip_y: false,
            dip_cd_off: false,
        },
        "alien3" | "alien3u" | "alien3j" => S32GameConfig {
            board: S32BoardKind::System32Analog,
            protection: S32Protection::None,
            controls: S32ControlScheme::LightGun2p { is_alien3: true },
            sprite_layout: SpriteRomLayout::Load64Word { lo_size: 0x20_0000, hi_size: 0x20_0000 },
            main_mirror: MainRomMirror::Lo256x2Pair,
            sound_mirror: SoundRomMirror::System32 { base_size: 0x4_0000, banks_512k_x2: false },
            scross_pcm_bank: false,
            flip_y: false,
            dip_cd_off: false,
        },
        "arabfgt" | "arabfgtu" | "arabfgtj" => S32GameConfig {
            board: S32BoardKind::System32V25,
            protection: S32Protection::ArabFgt,
            controls: S32ControlScheme::BeatEmUp4p { us_coin_order: shortname == "arabfgtu" },
            sprite_layout: SpriteRomLayout::Load64Word { lo_size: 0x20_0000, hi_size: 0x20_0000 },
            main_mirror: MainRomMirror::Lo128x8Hi512x2,
            sound_mirror: SoundRomMirror::System32 { base_size: 0x2_0000, banks_512k_x2: false },
            scross_pcm_bank: false,
            flip_y: false,
            dip_cd_off: false,
        },
        "brival" | "brivalj" => S32GameConfig {
            board: S32BoardKind::System32Ppi4p,
            protection: S32Protection::Brival,
            controls: S32ControlScheme::Fighter6Btn,
            sprite_layout: SpriteRomLayout::Load64Word { lo_size: 0x20_0000, hi_size: 0x20_0000 },
            main_mirror: MainRomMirror::Lo128x8,
            sound_mirror: SoundRomMirror::System32 { base_size: 0x2_0000, banks_512k_x2: false },
            scross_pcm_bank: false,
            flip_y: false,
            dip_cd_off: false,
        },
        "darkedge" | "darkedgej" => S32GameConfig {
            board: S32BoardKind::System32Ppi4p,
            protection: S32Protection::DarkEdge,
            controls: S32ControlScheme::DarkEdge5Btn,
            sprite_layout: SpriteRomLayout::Load64Word { lo_size: 0x20_0000, hi_size: 0x20_0000 },
            main_mirror: MainRomMirror::Lo512x2,
            sound_mirror: SoundRomMirror::System32 { base_size: 0x2_0000, banks_512k_x2: false },
            scross_pcm_bank: false,
            flip_y: false,
            dip_cd_off: false,
        },
        "dbzvrvs" => S32GameConfig {
            board: S32BoardKind::System32Analog,
            protection: S32Protection::DbzVrvs,
            controls: S32ControlScheme::Standard2p,
            sprite_layout: SpriteRomLayout::Load64Word { lo_size: 0x20_0000, hi_size: 0x20_0000 },
            main_mirror: MainRomMirror::Flat,
            sound_mirror: SoundRomMirror::System32 { base_size: 0x4_0000, banks_512k_x2: false },
            scross_pcm_bank: false,
            flip_y: false,
            dip_cd_off: false,
        },
        "f1en" | "f1enu" | "f1enj" => S32GameConfig {
            board: S32BoardKind::System32DualDirect,
            protection: S32Protection::F1En,
            controls: S32ControlScheme::DrivingS32 { radm_buttons: false, toggle_gear: false },
            sprite_layout: SpriteRomLayout::Load64Byte { chip_size: 0x8_0000 },
            main_mirror: MainRomMirror::Lo128x8Hi512x2,
            sound_mirror: SoundRomMirror::System32 { base_size: 0x2_0000, banks_512k_x2: true },
            scross_pcm_bank: false,
            flip_y: false,
            dip_cd_off: false,
        },
        "f1lap" | "f1lapt" | "f1lapj" => S32GameConfig {
            board: S32BoardKind::System32Analog,
            protection: if shortname == "f1lapt" {
                S32Protection::None
            } else {
                S32Protection::F1Lap
            },
            controls: S32ControlScheme::DrivingS32 { radm_buttons: false, toggle_gear: false },
            sprite_layout: SpriteRomLayout::Load64Word { lo_size: 0x20_0000, hi_size: 0x20_0000 },
            main_mirror: MainRomMirror::Lo128x4PairHi512x2,
            sound_mirror: SoundRomMirror::System32 { base_size: 0x2_0000, banks_512k_x2: false },
            scross_pcm_bank: false,
            flip_y: false,
            dip_cd_off: false,
        },
        "ga2" | "ga2u" | "ga2j" => S32GameConfig {
            board: S32BoardKind::System32V25,
            protection: S32Protection::Ga2,
            controls: S32ControlScheme::BeatEmUp4p { us_coin_order: shortname == "ga2u" },
            sprite_layout: SpriteRomLayout::Load64Word { lo_size: 0x20_0000, hi_size: 0x20_0000 },
            main_mirror: MainRomMirror::Lo128x4PairHi512x2,
            sound_mirror: SoundRomMirror::System32 { base_size: 0x1_0000, banks_512k_x2: false },
            scross_pcm_bank: false,
            flip_y: false,
            dip_cd_off: false,
        },
        "holo" => S32GameConfig {
            board: S32BoardKind::System32,
            protection: S32Protection::None,
            controls: S32ControlScheme::Standard2p,
            sprite_layout: SpriteRomLayout::Load64Byte { chip_size: 0x10_0000 },
            main_mirror: MainRomMirror::Lo128x4PairHi256x4,
            sound_mirror: SoundRomMirror::System32 { base_size: 0x2_0000, banks_512k_x2: false },
            scross_pcm_bank: false,
            flip_y: true,
            dip_cd_off: false,
        },
        "jpark" | "jparkj" | "jparkja" | "jparkjc" => S32GameConfig {
            board: S32BoardKind::System32Analog,
            protection: S32Protection::JPark,
            controls: S32ControlScheme::LightGun2p { is_alien3: false },
            sprite_layout: SpriteRomLayout::Load64Word { lo_size: 0x20_0000, hi_size: 0x20_0000 },
            main_mirror: MainRomMirror::Lo512x2,
            sound_mirror: SoundRomMirror::System32 { base_size: 0x4_0000, banks_512k_x2: false },
            scross_pcm_bank: false,
            flip_y: false,
            dip_cd_off: false,
        },
        "kokoroj" | "kokoroja" => S32GameConfig {
            board: S32BoardKind::System32Cd,
            protection: S32Protection::None,
            controls: S32ControlScheme::Quiz4p,
            sprite_layout: SpriteRomLayout::Load64Word { lo_size: 0x20_0000, hi_size: 0x20_0000 },
            main_mirror: MainRomMirror::Lo128x8,
            sound_mirror: SoundRomMirror::System32 { base_size: 0x2_0000, banks_512k_x2: true },
            scross_pcm_bank: false,
            flip_y: false,
            dip_cd_off: true,
        },
        "kokoroj2" => S32GameConfig {
            board: S32BoardKind::System32Cd,
            protection: S32Protection::None,
            controls: S32ControlScheme::Quiz4p,
            sprite_layout: SpriteRomLayout::Load64Word { lo_size: 0x20_0000, hi_size: 0x20_0000 },
            main_mirror: MainRomMirror::Lo128x8,
            sound_mirror: SoundRomMirror::System32 { base_size: 0x2_0000, banks_512k_x2: false },
            scross_pcm_bank: false,
            flip_y: false,
            dip_cd_off: true,
        },
        "radm" | "radmu" => S32GameConfig {
            board: S32BoardKind::System32Analog,
            protection: S32Protection::None,
            controls: S32ControlScheme::DrivingS32 { radm_buttons: true, toggle_gear: false },
            sprite_layout: SpriteRomLayout::Load64Byte { chip_size: 0x10_0000 },
            main_mirror: MainRomMirror::Lo128x8,
            sound_mirror: SoundRomMirror::System32 { base_size: 0x2_0000, banks_512k_x2: true },
            scross_pcm_bank: false,
            flip_y: false,
            dip_cd_off: false,
        },
        "radr" | "radru" | "radrj" => S32GameConfig {
            board: S32BoardKind::System32Analog,
            protection: S32Protection::None,
            controls: S32ControlScheme::DrivingS32 { radm_buttons: false, toggle_gear: true },
            sprite_layout: SpriteRomLayout::Load64Byte { chip_size: 0x10_0000 },
            main_mirror: MainRomMirror::Lo128x8,
            sound_mirror: SoundRomMirror::System32 { base_size: 0x2_0000, banks_512k_x2: true },
            scross_pcm_bank: false,
            flip_y: false,
            dip_cd_off: false,
        },
        "slipstrm" | "slipstrmh" => S32GameConfig {
            board: S32BoardKind::System32Analog,
            protection: S32Protection::None,
            controls: S32ControlScheme::DrivingS32 { radm_buttons: false, toggle_gear: true },
            sprite_layout: SpriteRomLayout::Load64Byte { chip_size: 0x8_0000 },
            main_mirror: MainRomMirror::Lo512x2,
            sound_mirror: SoundRomMirror::System32 { base_size: 0x2_0000, banks_512k_x2: true },
            scross_pcm_bank: false,
            flip_y: false,
            dip_cd_off: false,
        },
        "sonic" => S32GameConfig {
            board: S32BoardKind::System32Trackball,
            protection: S32Protection::Sonic,
            controls: S32ControlScheme::Trackball3p,
            sprite_layout: SpriteRomLayout::Load64Word { lo_size: 0x20_0000, hi_size: 0x10_0000 },
            main_mirror: MainRomMirror::Lo128x4PairHi512x2,
            sound_mirror: SoundRomMirror::System32 { base_size: 0x4_0000, banks_512k_x2: false },
            scross_pcm_bank: false,
            flip_y: false,
            dip_cd_off: false,
        },
        "sonicp" => S32GameConfig {
            board: S32BoardKind::System32Trackball,
            protection: S32Protection::None,
            controls: S32ControlScheme::Trackball3p,
            sprite_layout: SpriteRomLayout::Load64Byte { chip_size: 0x10_0000 },
            main_mirror: MainRomMirror::Lo128x4PairHi512x2,
            sound_mirror: SoundRomMirror::System32 { base_size: 0x4_0000, banks_512k_x2: false },
            scross_pcm_bank: false,
            flip_y: false,
            dip_cd_off: false,
        },
        "spidman" | "spidmanu" | "spidmanj" => S32GameConfig {
            board: S32BoardKind::System32Ppi4p,
            protection: S32Protection::None,
            controls: S32ControlScheme::BeatEmUp4p { us_coin_order: shortname == "spidmanu" },
            sprite_layout: SpriteRomLayout::Load64Byte { chip_size: 0x10_0000 },
            main_mirror: MainRomMirror::Lo128x4PairHi256x4,
            sound_mirror: SoundRomMirror::System32 { base_size: 0x4_0000, banks_512k_x2: true },
            scross_pcm_bank: false,
            flip_y: false,
            dip_cd_off: false,
        },
        "svf" | "svfo" | "svs" | "jleague" | "jleagueo" => S32GameConfig {
            board: S32BoardKind::System32,
            protection: if matches!(shortname, "jleague" | "jleagueo") {
                S32Protection::JLeague
            } else {
                S32Protection::None
            },
            controls: S32ControlScheme::Standard2p,
            sprite_layout: SpriteRomLayout::Load64Word { lo_size: 0x20_0000, hi_size: 0x20_0000 },
            main_mirror: MainRomMirror::Lo128x4Pair,
            sound_mirror: SoundRomMirror::System32 {
                base_size: if matches!(shortname, "svf" | "svfo") { 0x2_0000 } else { 0x4_0000 },
                banks_512k_x2: false,
            },
            scross_pcm_bank: false,
            flip_y: false,
            dip_cd_off: false,
        },
        // ---- Multi 32 ----
        "harddunk" | "harddunkj" => S32GameConfig {
            board: S32BoardKind::Multi32Ppi6p,
            protection: S32Protection::None,
            controls: S32ControlScheme::Sports6p,
            sprite_layout: SpriteRomLayout::Load64Word { lo_size: 0x20_0000, hi_size: 0x20_0000 },
            main_mirror: MainRomMirror::Lo512x2,
            sound_mirror: SoundRomMirror::Multi32 { base_size: 0x2_0000 },
            scross_pcm_bank: false,
            flip_y: false,
            dip_cd_off: false,
        },
        "orunners" | "orunnersu" | "orunnersj" => S32GameConfig {
            board: S32BoardKind::Multi32Analog,
            protection: S32Protection::None,
            controls: S32ControlScheme::DrivingOutRunners,
            sprite_layout: SpriteRomLayout::Load64Word { lo_size: 0x20_0000, hi_size: 0x20_0000 },
            main_mirror: MainRomMirror::Lo256x4,
            sound_mirror: SoundRomMirror::Multi32 { base_size: 0x8_0000 },
            scross_pcm_bank: false,
            flip_y: false,
            dip_cd_off: false,
        },
        "scross" | "scrossa" | "scrossu" => S32GameConfig {
            board: S32BoardKind::Multi32Analog,
            protection: S32Protection::None,
            controls: S32ControlScheme::DrivingStadiumCross,
            sprite_layout: SpriteRomLayout::Load64Word { lo_size: 0x10_0000, hi_size: 0x10_0000 },
            main_mirror: MainRomMirror::Lo512x2,
            sound_mirror: SoundRomMirror::Multi32 { base_size: 0x2_0000 },
            scross_pcm_bank: true,
            flip_y: false,
            dip_cd_off: false,
        },
        "titlef" | "titlefu" | "titlefj" => S32GameConfig {
            board: S32BoardKind::Multi32,
            protection: S32Protection::None,
            controls: S32ControlScheme::DualStickTitleFight,
            sprite_layout: SpriteRomLayout::Load64Word { lo_size: 0x20_0000, hi_size: 0x20_0000 },
            main_mirror: if shortname == "titlef" {
                MainRomMirror::Lo512x2
            } else {
                MainRomMirror::Full512x4
            },
            sound_mirror: SoundRomMirror::Multi32 { base_size: 0x2_0000 },
            scross_pcm_bank: false,
            flip_y: false,
            dip_cd_off: false,
        },
        "as1" | "as1a" => S32GameConfig {
            board: S32BoardKind::Multi32,
            protection: S32Protection::None,
            controls: S32ControlScheme::Standard2p,
            sprite_layout: SpriteRomLayout::Empty,
            main_mirror: MainRomMirror::Lo256x4,
            sound_mirror: SoundRomMirror::Multi32 { base_size: 0x2_0000 },
            scross_pcm_bank: false,
            flip_y: false,
            dip_cd_off: false,
        },
        "as1b" | "as1c" => S32GameConfig {
            board: S32BoardKind::Multi32,
            protection: S32Protection::None,
            controls: S32ControlScheme::Standard2p,
            sprite_layout: SpriteRomLayout::Load64Word { lo_size: 0x10_0000, hi_size: 0 },
            main_mirror: MainRomMirror::Lo256x4,
            sound_mirror: SoundRomMirror::Multi32 { base_size: 0x2_0000 },
            scross_pcm_bank: false,
            flip_y: false,
            dip_cd_off: false,
        },
        _ => S32GameConfig {
            board: S32BoardKind::System32,
            protection: S32Protection::None,
            controls: S32ControlScheme::Standard2p,
            sprite_layout: SpriteRomLayout::Empty,
            main_mirror: MainRomMirror::Flat,
            sound_mirror: SoundRomMirror::System32 { base_size: 0x2_0000, banks_512k_x2: false },
            scross_pcm_bank: false,
            flip_y: false,
            dip_cd_off: false,
        },
    }
}

// ============================================================================
// Shared ROM entry slices (tiles, sprites, sound, PCM, EEPROM)
// ============================================================================

// ---- Air Rescue ----
static ARESCUE_SND: &[RomEntry] = &[
    rom("epr-14513.ic35", 0x4_0000, 0xf9a8_84cd, 0x00_0000, F_NONE),
    rom("mpr-14512.ic31", 0x8_0000, 0x9da4_8051, 0x10_0000, F_NONE),
    rom("mpr-14511.ic26", 0x8_0000, 0x074c_53cc, 0x20_0000, F_NONE),
    rom("mpr-14510.ic22", 0x8_0000, 0x5ea6_d52d, 0x30_0000, F_NONE),
];
static ARESCUE_TILES: &[RomEntry] = &[
    rom("mpr-14499.ic38", 0x8_0000, 0xfadc_4b2b, 0x00_0000, F_SKIP3),
    rom("mpr-14497.ic29", 0x8_0000, 0xebd7_ed17, 0x00_0001, F_SKIP3),
    rom("mpr-14498.ic34", 0x8_0000, 0xd4a7_64bd, 0x00_0002, F_SKIP3),
    rom("mpr-14496.ic25", 0x8_0000, 0x737d_a16c, 0x00_0003, F_SKIP3),
];
static ARESCUE_SPR: &[RomEntry] = &[
    rom("mpr-14507.ic36", 0x10_0000, 0xdb3f_59ec, 0x00_0000, F_NONE),
    rom("mpr-14506.ic32", 0x10_0000, 0x5dd8_fb6b, 0x10_0000, F_NONE),
    rom("mpr-14505.ic27", 0x10_0000, 0xbe14_2c1f, 0x20_0000, F_NONE),
    rom("mpr-14504.ic23", 0x10_0000, 0x46dd_038d, 0x30_0000, F_NONE),
    rom("mpr-14503.ic37", 0x10_0000, 0x9055_6aca, 0x40_0000, F_NONE),
    rom("mpr-14502.ic33", 0x10_0000, 0x9885_55a9, 0x50_0000, F_NONE),
    rom("mpr-14501.ic28", 0x10_0000, 0x4662_bb41, 0x60_0000, F_NONE),
    rom("mpr-14500.ic24", 0x10_0000, 0x0a06_4e9b, 0x70_0000, F_NONE),
];
static ARESCUE_DSP: &[RomEntry] = &[rom("d7725.01", 0x2800, 0xa7ec_5644, 0x0000, F_OPT)];

static ARESCUE_MAIN: &[RomEntry] = &[
    rom("epr-14542.ic13", 0x2_0000, 0x6d39_fc18, 0x00_0000, F_NONE),
    rom("epr-14541.ic6", 0x2_0000, 0x5c3f_2ec5, 0x08_0000, F_NONE),
    rom("epr-14509.ic14", 0x8_0000, 0xdaa5_a356, 0x10_0000, F_SKIP1),
    rom("epr-14508.ic7", 0x8_0000, 0x6702_c14d, 0x10_0001, F_SKIP1),
];
static ARESCUEU_MAIN: &[RomEntry] = &[
    rom("epr-14540.ic13", 0x2_0000, 0xc2b4_e5d0, 0x00_0000, F_NONE),
    rom("epr-14539.ic6", 0x2_0000, 0x1a1b_5532, 0x08_0000, F_NONE),
    rom("epr-14509.ic14", 0x8_0000, 0xdaa5_a356, 0x10_0000, F_SKIP1),
    rom("epr-14508.ic7", 0x8_0000, 0x6702_c14d, 0x10_0001, F_SKIP1),
];
static ARESCUEJ_MAIN: &[RomEntry] = &[
    rom("epr-14515.ic13", 0x2_0000, 0xfb5e_efbd, 0x00_0000, F_NONE),
    rom("epr-14514.ic6", 0x2_0000, 0xebf6_dfc5, 0x08_0000, F_NONE),
    rom("epr-14509.ic14", 0x8_0000, 0xdaa5_a356, 0x10_0000, F_SKIP1),
    rom("epr-14508.ic7", 0x8_0000, 0x6702_c14d, 0x10_0001, F_SKIP1),
];

// ---- Alien 3: The Gun ----
static ALIEN3_SND: &[RomEntry] = &[
    rom("epr-15859a.ic36", 0x4_0000, 0x91b5_5bd0, 0x00_0000, F_NONE),
    rom("mpr-15858.ic35", 0x10_0000, 0x2eb6_4c10, 0x10_0000, F_NONE),
    rom("mpr-15857.ic34", 0x10_0000, 0x915c_56df, 0x20_0000, F_NONE),
    rom("mpr-15856.ic24", 0x10_0000, 0xa5ef_4f1f, 0x30_0000, F_NONE),
];
static ALIEN3J_SND: &[RomEntry] = &[
    rom("epr-15859.ic36", 0x4_0000, 0x7eed_a800, 0x00_0000, F_NONE),
    rom("mpr-15858.ic35", 0x10_0000, 0x2eb6_4c10, 0x10_0000, F_NONE),
    rom("mpr-15857.ic34", 0x10_0000, 0x915c_56df, 0x20_0000, F_NONE),
    rom("mpr-15856.ic24", 0x10_0000, 0xa5ef_4f1f, 0x30_0000, F_NONE),
];
static ALIEN3_TILES: &[RomEntry] = &[
    rom("mpr-15863.ic14", 0x20_0000, 0x9d36_b645, 0x00_0000, F_SKIP1),
    rom("mpr-15862.ic5", 0x20_0000, 0x9e27_7d25, 0x00_0001, F_SKIP1),
];
static ALIEN3_SPR: &[RomEntry] = &[
    rom("mpr-15864.ic32", 0x20_0000, 0x5820_7157, 0x00_0000, F_NONE),
    rom("mpr-15866.ic30", 0x20_0000, 0x9c53_732c, 0x20_0000, F_NONE),
    rom("mpr-15868.ic28", 0x20_0000, 0x62d5_56e8, 0x40_0000, F_NONE),
    rom("mpr-15870.ic26", 0x20_0000, 0xd31c_0400, 0x60_0000, F_NONE),
    rom("mpr-15865.ic31", 0x20_0000, 0xdd64_f87b, 0x80_0000, F_NONE),
    rom("mpr-15867.ic29", 0x20_0000, 0x8cf9_cb11, 0xa0_0000, F_NONE),
    rom("mpr-15869.ic27", 0x20_0000, 0xdd4b_137f, 0xc0_0000, F_NONE),
    rom("mpr-15871.ic25", 0x20_0000, 0x58eb_10ae, 0xe0_0000, F_NONE),
];
static ALIEN3_EEPROM: &[RomEntry] = &[rom("93c45_eeprom.ic76", 0x80, 0x6e1d_9df3, 0x0000, F_OPT)];
static ALIEN3_MAIN: &[RomEntry] = &[
    rom("epr-15943.ic17", 0x4_0000, 0xac45_91aa, 0x00_0000, F_NONE),
    rom("epr-15942.ic8", 0x4_0000, 0xa1e1_d0ec, 0x08_0000, F_NONE),
    rom("mpr-15855.ic18", 0x8_0000, 0xa6fa_dabe, 0x10_0000, F_SKIP1),
    rom("mpr-15854.ic9", 0x8_0000, 0xd1ae_c392, 0x10_0001, F_SKIP1),
];
static ALIEN3U_MAIN: &[RomEntry] = &[
    rom("epr-15941.ic17", 0x4_0000, 0xbf8c_257f, 0x00_0000, F_NONE),
    rom("epr-15940a.ic8", 0x4_0000, 0x8840_b51e, 0x08_0000, F_NONE),
    rom("mpr-15855.ic18", 0x8_0000, 0xa6fa_dabe, 0x10_0000, F_SKIP1),
    rom("mpr-15854.ic9", 0x8_0000, 0xd1ae_c392, 0x10_0001, F_SKIP1),
];
static ALIEN3J_MAIN: &[RomEntry] = &[
    rom("epr-15861.ic17", 0x4_0000, 0xe970_603f, 0x00_0000, F_NONE),
    rom("epr-15860.ic8", 0x4_0000, 0x9af0_d996, 0x08_0000, F_NONE),
    rom("mpr-15855.ic18", 0x8_0000, 0xa6fa_dabe, 0x10_0000, F_SKIP1),
    rom("mpr-15854.ic9", 0x8_0000, 0xd1ae_c392, 0x10_0001, F_SKIP1),
];

// ---- Arabian Fight ----
static ARABFGT_SND: &[RomEntry] = &[
    rom("epr-14596.ic36", 0x2_0000, 0xbd01_faec, 0x00_0000, F_NONE),
    rom("mpr-14595f.ic35", 0x10_0000, 0x5173_d1af, 0x10_0000, F_NONE),
    rom("mpr-14594f.ic34", 0x10_0000, 0x0177_7645, 0x20_0000, F_NONE),
    rom("mpr-14593f.ic24", 0x10_0000, 0xaa03_7047, 0x30_0000, F_NONE),
];
static ARABFGT_MCU: &[RomEntry] = &[rom("epr-14468-01.u3", 0x1_0000, 0xc3c5_91e4, 0x0000, F_OPT)];
static ARABFGT_TILES: &[RomEntry] = &[
    rom("mpr-14599f.ic14", 0x20_0000, 0x94f1_cf10, 0x00_0000, F_SKIP1),
    rom("mpr-14598f.ic5", 0x20_0000, 0x0106_56f3, 0x00_0001, F_SKIP1),
];
static ARABFGT_SPR: &[RomEntry] = &[
    rom("mpr-14600f.ic32", 0x20_0000, 0xe860_988a, 0x00_0000, F_NONE),
    rom("mpr-14602.ic30", 0x20_0000, 0x6452_4e4d, 0x20_0000, F_NONE),
    rom("mpr-14604.ic28", 0x20_0000, 0x5f8d_5167, 0x40_0000, F_NONE),
    rom("mpr-14606.ic26", 0x20_0000, 0x7047_f437, 0x60_0000, F_NONE),
    rom("mpr-14601f.ic31", 0x20_0000, 0xa2f3_bb32, 0x80_0000, F_NONE),
    rom("mpr-14603.ic29", 0x20_0000, 0xf6ce_494b, 0xa0_0000, F_NONE),
    rom("mpr-14605.ic27", 0x20_0000, 0xaaf5_2697, 0xc0_0000, F_NONE),
    rom("mpr-14607.ic25", 0x20_0000, 0xb70b_0735, 0xe0_0000, F_NONE),
];
static ARABFGT_MAIN: &[RomEntry] = &[
    rom("epr-14609.ic8", 0x2_0000, 0x6a43_c7fb, 0x00_0000, F_NONE),
    rom("epr-14592.ic18", 0x4_0000, 0xf7df_f316, 0x10_0000, F_SKIP1),
    rom("epr-14591.ic9", 0x4_0000, 0xbbd9_40fb, 0x10_0001, F_SKIP1),
];
static ARABFGTU_MAIN: &[RomEntry] = &[
    rom("epr-14608.ic8", 0x2_0000, 0xcd5e_fba9, 0x00_0000, F_NONE),
    rom("epr-14592.ic18", 0x4_0000, 0xf7df_f316, 0x10_0000, F_SKIP1),
    rom("epr-14591.ic9", 0x4_0000, 0xbbd9_40fb, 0x10_0001, F_SKIP1),
];
static ARABFGTJ_MAIN: &[RomEntry] = &[
    rom("epr-14597.ic8", 0x2_0000, 0x7a6f_e222, 0x00_0000, F_NONE),
    rom("epr-14592.ic18", 0x4_0000, 0xf7df_f316, 0x10_0000, F_SKIP1),
    rom("epr-14591.ic9", 0x4_0000, 0xbbd9_40fb, 0x10_0001, F_SKIP1),
];

// ---- Burning Rival ----
static BRIVAL_SND: &[RomEntry] = &[
    rom("epr-15725.ic36", 0x2_0000, 0xea14_07d7, 0x00_0000, F_NONE),
    rom("mpr-15627.ic35", 0x10_0000, 0x8a83_88c5, 0x10_0000, F_NONE),
    rom("mpr-15626.ic34", 0x10_0000, 0x8330_6d1e, 0x20_0000, F_NONE),
    rom("mpr-15625.ic24", 0x10_0000, 0x3ce8_2932, 0x30_0000, F_NONE),
];
static BRIVAL_TILES: &[RomEntry] = &[
    rom("mpr-15629.ic14", 0x20_0000, 0x2c8d_d96d, 0x00_0000, F_SKIP1),
    rom("mpr-15628.ic5", 0x20_0000, 0x58d4_ca40, 0x00_0001, F_SKIP1),
];
static BRIVAL_SPR: &[RomEntry] = &[
    rom("mpr-15637.ic32", 0x20_0000, 0xb6cf_2f05, 0x00_0000, F_NONE),
    rom("mpr-15635.ic30", 0x20_0000, 0x70f2_eb2b, 0x20_0000, F_NONE),
    rom("mpr-15633.ic28", 0x20_0000, 0x005d_fed5, 0x40_0000, F_NONE),
    rom("mpr-15631.ic26", 0x20_0000, 0xc35e_2f21, 0x60_0000, F_NONE),
    rom("mpr-15636.ic31", 0x20_0000, 0xd81c_a97b, 0x80_0000, F_NONE),
    rom("mpr-15634.ic29", 0x20_0000, 0xb0c6_c52a, 0xa0_0000, F_NONE),
    rom("mpr-15632.ic27", 0x20_0000, 0x8476_e52b, 0xc0_0000, F_NONE),
    rom("mpr-15630.ic25", 0x20_0000, 0xbf7d_d2f6, 0xe0_0000, F_NONE),
];
static BRIVAL_MAIN: &[RomEntry] = &[
    rom("epr-15722.ic8", 0x2_0000, 0x1381_41c0, 0x00_0000, F_NONE),
    rom("epr-15723.ic18", 0x8_0000, 0x4ff4_0d39, 0x10_0000, F_SKIP1),
    rom("epr-15724.ic9", 0x8_0000, 0x3ff8_a052, 0x10_0001, F_SKIP1),
];
static BRIVALJ_MAIN: &[RomEntry] = &[
    rom("epr-15720.ic8", 0x2_0000, 0x0d18_2d78, 0x00_0000, F_NONE),
    rom("epr-15723.ic18", 0x8_0000, 0x4ff4_0d39, 0x10_0000, F_SKIP1),
    rom("epr-15724.ic9", 0x8_0000, 0x3ff8_a052, 0x10_0001, F_SKIP1),
];

// ---- Dark Edge ----
static DARKEDGE_SND: &[RomEntry] = &[
    rom("epr-15243.ic36", 0x2_0000, 0x08ca_5f11, 0x00_0000, F_NONE),
    rom("mpr-15242.ic35", 0x10_0000, 0xffb7_d917, 0x10_0000, F_NONE),
    rom("mpr-15241.ic34", 0x10_0000, 0x8ecc_c4fe, 0x20_0000, F_NONE),
    rom("mpr-15240.ic24", 0x10_0000, 0x867d_59e8, 0x30_0000, F_NONE),
];
static DARKEDGE_TILES: &[RomEntry] = &[
    rom("mpr-15248.ic14", 0x8_0000, 0x185b_308b, 0x00_0000, F_SKIP1),
    rom("mpr-15247.ic5", 0x8_0000, 0xbe21_548c, 0x00_0001, F_SKIP1),
];
static DARKEDGE_SPR: &[RomEntry] = &[
    rom("mpr-15249.ic32", 0x20_0000, 0x2b43_71a8, 0x00_0000, F_NONE),
    rom("mpr-15251.ic30", 0x20_0000, 0xefe2_d689, 0x20_0000, F_NONE),
    rom("mpr-15253.ic28", 0x20_0000, 0x8356_ed01, 0x40_0000, F_NONE),
    rom("mpr-15255.ic26", 0x20_0000, 0xff04_a5b0, 0x60_0000, F_NONE),
    rom("mpr-15250.ic31", 0x20_0000, 0xc5ca_b71a, 0x80_0000, F_NONE),
    rom("mpr-15252.ic29", 0x20_0000, 0xf888_5fea, 0xa0_0000, F_NONE),
    rom("mpr-15254.ic27", 0x20_0000, 0x7765_424b, 0xc0_0000, F_NONE),
    rom("mpr-15256.ic25", 0x20_0000, 0x44c3_6b62, 0xe0_0000, F_NONE),
];
static DARKEDGE_MAIN: &[RomEntry] =
    &[rom("epr-15246.ic8", 0x8_0000, 0xc0bd_ceeb, 0x00_0000, F_NONE)];
static DARKEDGEJ_MAIN: &[RomEntry] =
    &[rom("epr-15244.ic8", 0x8_0000, 0x0db1_38cb, 0x00_0000, F_NONE)];

// ---- Dragon Ball Z: V.R. V.S. ----
static DBZVRVS_MAIN: &[RomEntry] = &[
    rom("epr-16543", 0x8_0000, 0x7b9b_c6f5, 0x00_0000, F_NONE),
    rom("epr-16542a", 0x8_0000, 0x6449_ab22, 0x08_0000, F_NONE),
];
static DBZVRVS_SND: &[RomEntry] = &[
    rom("epr-16541", 0x4_0000, 0x1d61_d836, 0x00_0000, F_NONE),
    rom("mpr-16540", 0x10_0000, 0xb6f9_bb43, 0x10_0000, F_NONE),
    rom("mpr-16539", 0x10_0000, 0x38c2_6418, 0x20_0000, F_NONE),
    rom("mpr-16538", 0x10_0000, 0x4d40_2c31, 0x30_0000, F_NONE),
];
static DBZVRVS_TILES: &[RomEntry] = &[
    rom("mpr-16545", 0x10_0000, 0x5174_8bac, 0x00_0000, F_SKIP1),
    rom("mpr-16544", 0x10_0000, 0xf6c9_3dfc, 0x00_0001, F_SKIP1),
];
static DBZVRVS_SPR: &[RomEntry] = &[
    rom("mpr-16546", 0x20_0000, 0x96f4_be31, 0x00_0000, F_NONE),
    rom("mpr-16548", 0x20_0000, 0x0037_7f59, 0x20_0000, F_NONE),
    rom("mpr-16550", 0x20_0000, 0x168e_8966, 0x40_0000, F_NONE),
    rom("mpr-16552", 0x20_0000, 0xa31d_ae31, 0x60_0000, F_NONE),
    rom("mpr-16547", 0x20_0000, 0x50d3_28ed, 0x80_0000, F_NONE),
    rom("mpr-16549", 0x20_0000, 0xa580_2e9f, 0xa0_0000, F_NONE),
    rom("mpr-16551", 0x20_0000, 0xdede_05fc, 0xc0_0000, F_NONE),
    rom("mpr-16553", 0x20_0000, 0xc0a4_3009, 0xe0_0000, F_NONE),
];

// ---- F1 Exhaust Note ----
static F1EN_SND: &[RomEntry] = &[
    rom("epr-14449.ic35", 0x2_0000, 0x2d29_699c, 0x00_0000, F_NONE),
    rom("epr-14448.ic31", 0x8_0000, 0x87ca_1e8d, 0x10_0000, F_NONE),
    rom("epr-14447.ic26", 0x8_0000, 0xdb1c_fcbd, 0x20_0000, F_NONE),
    rom("epr-14446.ic22", 0x8_0000, 0x646e_c2cb, 0x30_0000, F_NONE),
];
static F1EN_TILES: &[RomEntry] = &[
    rom("mpr-14362.ic38", 0x4_0000, 0xfb1c_4e79, 0x00_0000, F_SKIP3),
    rom("mpr-14360.ic29", 0x4_0000, 0xc5e8_da79, 0x00_0001, F_SKIP3),
    rom("mpr-14361.ic34", 0x4_0000, 0xe320_4bda, 0x00_0002, F_SKIP3),
    rom("mpr-14359.ic25", 0x4_0000, 0x7030_5c68, 0x00_0003, F_SKIP3),
];
static F1EN_SPR: &[RomEntry] = &[
    rom("mpr-14370.ic36", 0x8_0000, 0xfda7_8289, 0x00_0000, F_NONE),
    rom("mpr-14369.ic32", 0x8_0000, 0x7765_116d, 0x08_0000, F_NONE),
    rom("mpr-14368.ic27", 0x8_0000, 0x5744_a30e, 0x10_0000, F_NONE),
    rom("mpr-14367.ic23", 0x8_0000, 0x77bb_9003, 0x18_0000, F_NONE),
    rom("mpr-14366.ic37", 0x8_0000, 0x2107_8e83, 0x20_0000, F_NONE),
    rom("mpr-14365.ic33", 0x8_0000, 0x3691_3790, 0x28_0000, F_NONE),
    rom("mpr-14364.ic28", 0x8_0000, 0x0fa1_2ecd, 0x30_0000, F_NONE),
    rom("mpr-14363.ic24", 0x8_0000, 0xf342_7a56, 0x38_0000, F_NONE),
];
static F1EN_MAIN: &[RomEntry] = &[
    rom("epr-14452a.ic6", 0x2_0000, 0xb5b4_a9d9, 0x00_0000, F_NONE),
    rom("epr-14445.ic14", 0x4_0000, 0xd062_61ab, 0x10_0000, F_SKIP1),
    rom("epr-14444.ic7", 0x4_0000, 0x0772_4354, 0x10_0001, F_SKIP1),
];
static F1ENU_MAIN: &[RomEntry] = &[
    rom("epr-14451a.ic6", 0x2_0000, 0xe172_59c9, 0x00_0000, F_NONE),
    rom("epr-14445.ic14", 0x4_0000, 0xd062_61ab, 0x10_0000, F_SKIP1),
    rom("epr-14444.ic7", 0x4_0000, 0x0772_4354, 0x10_0001, F_SKIP1),
];
static F1ENJ_MAIN: &[RomEntry] = &[
    rom("epr-14450a.ic6", 0x2_0000, 0x10f6_2723, 0x00_0000, F_NONE),
    rom("epr-14445.ic14", 0x4_0000, 0xd062_61ab, 0x10_0000, F_SKIP1),
    rom("epr-14444.ic7", 0x4_0000, 0x0772_4354, 0x10_0001, F_SKIP1),
];

// ---- F1 Super Lap ----
static F1LAP_SND: &[RomEntry] = &[
    rom("epr-15592.ic36", 0x2_0000, 0x7c05_5cc8, 0x00_0000, F_NONE),
    rom("mpr-15593.ic35", 0x10_0000, 0xe730_0441, 0x10_0000, F_NONE),
    rom("mpr-15594.ic34", 0x10_0000, 0x7f4c_a3bb, 0x20_0000, F_NONE),
    rom("mpr-15595.ic24", 0x10_0000, 0x3fbd_ad9a, 0x30_0000, F_NONE),
];
static F1LAP_TILES: &[RomEntry] = &[
    rom("mpr-15608.ic14", 0x20_0000, 0x6446_2c69, 0x00_0000, F_SKIP1),
    rom("mpr-15609.ic5", 0x20_0000, 0xd586_e455, 0x00_0001, F_SKIP1),
];
static F1LAP_SPR: &[RomEntry] = &[
    rom("mpr-15600.ic32", 0x20_0000, 0xd269_8d23, 0x00_0000, F_NONE),
    rom("mpr-15602.ic30", 0x20_0000, 0x1674_764d, 0x20_0000, F_NONE),
    rom("mpr-15604.ic28", 0x20_0000, 0x1552_bbb9, 0x40_0000, F_NONE),
    rom("mpr-15606.ic26", 0x20_0000, 0x2b4f_5265, 0x60_0000, F_NONE),
    rom("mpr-15601.ic31", 0x20_0000, 0x31a8_f40a, 0x80_0000, F_NONE),
    rom("mpr-15603.ic29", 0x20_0000, 0x3805_ecbc, 0xa0_0000, F_NONE),
    rom("mpr-15605.ic27", 0x20_0000, 0xcbdb_f35e, 0xc0_0000, F_NONE),
    rom("mpr-15607.ic25", 0x20_0000, 0x6c88_17c9, 0xe0_0000, F_NONE),
];
static F1LAP_MAIN: &[RomEntry] = &[
    rom("epr-15598.ic17", 0x2_0000, 0x9fea_b7cd, 0x00_0000, F_NONE),
    rom("epr-15611.ic8", 0x2_0000, 0x0d8c_97c2, 0x08_0000, F_NONE),
    rom("epr-15596.ic18", 0x4_0000, 0x20e9_2909, 0x10_0000, F_SKIP1),
    rom("epr-15597.ic9", 0x4_0000, 0xcd1c_cddb, 0x10_0001, F_SKIP1),
];
static F1LAPT_MAIN: &[RomEntry] = &[
    rom("epr-15598.ic17", 0x2_0000, 0x9fea_b7cd, 0x00_0000, F_NONE),
    rom("epr-15611t.ic8", 0x2_0000, 0x7a57_b792, 0x08_0000, F_NONE),
    rom("epr-15596t.ic18", 0x4_0000, 0x20e9_2909, 0x10_0000, F_SKIP1),
    rom("epr-15597t.ic9", 0x4_0000, 0xcd1c_cddb, 0x10_0001, F_SKIP1),
];
static F1LAPJ_MAIN: &[RomEntry] = &[
    rom("epr-15598.ic17", 0x2_0000, 0x9fea_b7cd, 0x00_0000, F_NONE),
    rom("epr-15599.ic8", 0x2_0000, 0x5c5a_c112, 0x08_0000, F_NONE),
    rom("epr-15596.ic18", 0x4_0000, 0x20e9_2909, 0x10_0000, F_SKIP1),
    rom("epr-15597.ic9", 0x4_0000, 0xcd1c_cddb, 0x10_0001, F_SKIP1),
];

// ---- Golden Axe: The Revenge of Death Adder ----
static GA2_SND: &[RomEntry] = &[
    rom("epr-14945.ic36", 0x1_0000, 0x4781_d4cb, 0x00_0000, F_NONE),
    rom("mpr-14944.ic35", 0x10_0000, 0xfd4d_4b86, 0x10_0000, F_NONE),
    rom("mpr-14943.ic34", 0x10_0000, 0x24d4_0333, 0x20_0000, F_NONE),
    rom("mpr-14942.ic24", 0x10_0000, 0xa89b_0e90, 0x30_0000, F_NONE),
];
static GA2_MCU: &[RomEntry] = &[rom("epr-14468-02.u3", 0x1_0000, 0x7763_4daa, 0x0000, F_OPT)];
static GA2_TILES: &[RomEntry] = &[
    rom("mpr-14948.ic14", 0x20_0000, 0x7505_0d4a, 0x00_0000, F_SKIP1),
    rom("mpr-14947.ic5", 0x20_0000, 0xb53e_62f4, 0x00_0001, F_SKIP1),
];
static GA2_SPR: &[RomEntry] = &[
    rom("mpr-14949.ic32", 0x20_0000, 0x152c_716c, 0x00_0000, F_NONE),
    rom("mpr-14951.ic30", 0x20_0000, 0xfdb1_a534, 0x20_0000, F_NONE),
    rom("mpr-14953.ic28", 0x20_0000, 0x33bd_1c15, 0x40_0000, F_NONE),
    rom("mpr-14955.ic26", 0x20_0000, 0xe426_84aa, 0x60_0000, F_NONE),
    rom("mpr-14950.ic31", 0x20_0000, 0x15fd_0026, 0x80_0000, F_NONE),
    rom("mpr-14952.ic29", 0x20_0000, 0x96f9_6613, 0xa0_0000, F_NONE),
    rom("mpr-14954.ic27", 0x20_0000, 0x39b2_ac9e, 0xc0_0000, F_NONE),
    rom("mpr-14956.ic25", 0x20_0000, 0x298f_ca50, 0xe0_0000, F_NONE),
];
static GA2_MAIN: &[RomEntry] = &[
    rom("epr-14961b.ic17", 0x2_0000, 0xd9cd_8885, 0x00_0000, F_NONE),
    rom("epr-14958b.ic8", 0x2_0000, 0x0be3_24a3, 0x08_0000, F_NONE),
    rom("epr-15148b.ic18", 0x4_0000, 0xc477_a9fd, 0x10_0000, F_SKIP1),
    rom("epr-15147b.ic9", 0x4_0000, 0x1bb6_76ea, 0x10_0001, F_SKIP1),
];
static GA2U_MAIN: &[RomEntry] = &[
    rom("epr-14960a.ic17", 0x2_0000, 0x8718_2fea, 0x00_0000, F_NONE),
    rom("epr-14957a.ic8", 0x2_0000, 0xab78_7cf4, 0x08_0000, F_NONE),
    rom("epr-15146a.ic18", 0x4_0000, 0x7293_d5c3, 0x10_0000, F_SKIP1),
    rom("epr-15145a.ic9", 0x4_0000, 0x0da6_1782, 0x10_0001, F_SKIP1),
];
static GA2J_MAIN: &[RomEntry] = &[
    rom("epr-14959.ic17", 0x2_0000, 0xf192_9177, 0x00_0000, F_NONE),
    rom("epr-14946.ic8", 0x2_0000, 0xeaca_fe94, 0x08_0000, F_NONE),
    rom("epr-14941.ic18", 0x4_0000, 0x0ffb_8203, 0x10_0000, F_SKIP1),
    rom("epr-14940.ic9", 0x4_0000, 0x3b5b_3084, 0x10_0001, F_SKIP1),
];

// ---- Holosseum ----
static HOLO_MAIN: &[RomEntry] = &[
    rom("epr-14977a", 0x2_0000, 0xe0d7_e288, 0x00_0000, F_NONE),
    rom("epr-14976a", 0x2_0000, 0xe56f_13be, 0x08_0000, F_NONE),
    rom("epr-15011", 0x2_0000, 0xb9f5_9f59, 0x10_0000, F_SKIP1),
    rom("epr-15010", 0x2_0000, 0x0c09_c57b, 0x10_0001, F_SKIP1),
];
static HOLO_SND: &[RomEntry] = &[
    rom("epr-14965", 0x2_0000, 0x3a91_8cfe, 0x00_0000, F_NONE),
    rom("mpr-14964", 0x10_0000, 0x7ff5_81d5, 0x10_0000, F_NONE),
    rom("mpr-14963", 0x10_0000, 0x0974_a60e, 0x20_0000, F_NONE),
    rom("mpr-14962", 0x10_0000, 0x6b2e_694e, 0x30_0000, F_NONE),
];
static HOLO_SPR: &[RomEntry] = &[
    rom("mpr-14973", 0x10_0000, 0xb3c3_ff6b, 0x00_0000, F_NONE),
    rom("mpr-14972", 0x10_0000, 0x0c16_1374, 0x10_0000, F_NONE),
    rom("mpr-14971", 0x10_0000, 0xdfcf_6fdf, 0x20_0000, F_NONE),
    rom("mpr-14970", 0x10_0000, 0xcae3_a745, 0x30_0000, F_NONE),
    rom("mpr-14969", 0x10_0000, 0xc06b_7c15, 0x40_0000, F_NONE),
    rom("mpr-14968", 0x10_0000, 0xf413_894a, 0x50_0000, F_NONE),
    rom("mpr-14967", 0x10_0000, 0x5377_fce0, 0x60_0000, F_NONE),
    rom("mpr-14966", 0x10_0000, 0xdffb_a2e9, 0x70_0000, F_NONE),
];

// ---- Jurassic Park ----
static JPARK_SND: &[RomEntry] = &[
    rom("epr-16399.ic36", 0x4_0000, 0xb09b_2fe3, 0x00_0000, F_NONE),
    rom("mpr-16398.ic35", 0x10_0000, 0xfa71_0ca6, 0x10_0000, F_NONE),
    rom("mpr-16397.ic34", 0x10_0000, 0x6e96_e0be, 0x20_0000, F_NONE),
    rom("mpr-16396.ic24", 0x10_0000, 0xf69a_2dc4, 0x30_0000, F_NONE),
];
static JPARKJC_SND: &[RomEntry] = &[
    rom("epr-16630.ic36", 0x4_0000, 0x9558_55eb, 0x00_0000, F_NONE),
    rom("mpr-16398.ic35", 0x10_0000, 0xfa71_0ca6, 0x10_0000, F_NONE),
    rom("mpr-16397.ic34", 0x10_0000, 0x6e96_e0be, 0x20_0000, F_NONE),
    rom("mpr-16396.ic24", 0x10_0000, 0xf69a_2dc4, 0x30_0000, F_NONE),
];
static JPARK_TILES: &[RomEntry] = &[
    rom("mpr-16404.ic14", 0x20_0000, 0x1128_3807, 0x00_0000, F_SKIP1),
    rom("mpr-16403.ic5", 0x20_0000, 0x0253_0a9b, 0x00_0001, F_SKIP1),
];
static JPARK_SPR: &[RomEntry] = &[
    rom("mpr-16405.ic32", 0x20_0000, 0xb425_f182, 0x00_0000, F_NONE),
    rom("mpr-16407.ic30", 0x20_0000, 0xbc49_ffd9, 0x20_0000, F_NONE),
    rom("mpr-16409.ic28", 0x20_0000, 0xfe73_660d, 0x40_0000, F_NONE),
    rom("mpr-16411.ic26", 0x20_0000, 0x71ca_bbc5, 0x60_0000, F_NONE),
    rom("mpr-16406.ic31", 0x20_0000, 0xb9ed_73d6, 0x80_0000, F_NONE),
    rom("mpr-16408.ic29", 0x20_0000, 0x7b2f_476b, 0xa0_0000, F_NONE),
    rom("mpr-16410.ic27", 0x20_0000, 0x49c8_f952, 0xc0_0000, F_NONE),
    rom("mpr-16412.ic25", 0x20_0000, 0x105d_c26e, 0xe0_0000, F_NONE),
];
static JPARK_MAIN: &[RomEntry] = &[
    rom("epr-16402a.ic8", 0x8_0000, 0xc70d_b239, 0x00_0000, F_NONE),
    rom("epr-16395.ic18", 0x8_0000, 0xac5a_01d6, 0x10_0000, F_SKIP1),
    rom("epr-16394.ic9", 0x8_0000, 0xc08c_3a8a, 0x10_0001, F_SKIP1),
];
static JPARKJ_MAIN: &[RomEntry] = &[
    rom("epr-16400a.ic8", 0x8_0000, 0x1e03_dbfe, 0x00_0000, F_NONE),
    rom("epr-16395.ic18", 0x8_0000, 0xac5a_01d6, 0x10_0000, F_SKIP1),
    rom("epr-16394.ic9", 0x8_0000, 0xc08c_3a8a, 0x10_0001, F_SKIP1),
];
static JPARKJA_MAIN: &[RomEntry] = &[
    rom("epr-16400.ic8", 0x8_0000, 0x321c_3411, 0x00_0000, F_NONE),
    rom("epr-16395.ic18", 0x8_0000, 0xac5a_01d6, 0x10_0000, F_SKIP1),
    rom("epr-16394.ic9", 0x8_0000, 0xc08c_3a8a, 0x10_0001, F_SKIP1),
];

// ---- Soreike Kokology 1 & 2 ----
static KOKOROJ_MAIN: &[RomEntry] = &[
    rom("epr-15524a.ic8", 0x2_0000, 0x3b4c_c0cf, 0x00_0000, F_NONE),
    rom("epr-15521a.ic18", 0x8_0000, 0x24c0_2cf9, 0x10_0000, F_SKIP1),
    rom("epr-15520a.ic9", 0x8_0000, 0xbfba_e875, 0x10_0001, F_SKIP1),
];
static KOKOROJA_MAIN: &[RomEntry] = &[
    rom("epr-15524.ic8", 0x2_0000, 0x1356_40f6, 0x00_0000, F_NONE),
    rom("epr-15521.ic18", 0x8_0000, 0xb0a8_0786, 0x10_0000, F_SKIP1),
    rom("epr-15520.ic9", 0x8_0000, 0xf2a8_7e48, 0x10_0001, F_SKIP1),
];
static KOKOROJ_SND: &[RomEntry] = &[
    rom("epr-15523.ic36", 0x2_0000, 0xb3b9_d29c, 0x00_0000, F_NONE),
    rom("mpr-15522.ic35", 0x8_0000, 0xfb68_a351, 0x10_0000, F_NONE),
];
static KOKOROJA_SND: &[RomEntry] = &[
    rom("epr-15523.ic36", 0x2_0000, 0xba85_2239, 0x00_0000, F_NONE),
    rom("mpr-15522.ic35", 0x8_0000, 0xfb68_a351, 0x10_0000, F_NONE),
];
static KOKOROJ_TILES: &[RomEntry] = &[
    rom("mpr-15526.ic14", 0x10_0000, 0xf690_7c13, 0x00_0000, F_SKIP1),
    rom("mpr-15525.ic5", 0x10_0000, 0x8c0c_876f, 0x00_0001, F_SKIP1),
];
static KOKOROJ_SPR: &[RomEntry] = &[
    rom("mpr-15527.ic32", 0x20_0000, 0x132f_91c6, 0x00_0000, F_NONE),
    rom("mpr-15529.ic30", 0x20_0000, 0xc1b8_26f7, 0x20_0000, F_NONE),
    rom("mpr-15531.ic28", 0x20_0000, 0xd624_e05f, 0x40_0000, F_NONE),
    rom("mpr-15533.ic26", 0x20_0000, 0xaff0_e9a8, 0x60_0000, F_NONE),
    rom("mpr-15528.ic31", 0x20_0000, 0x2e4b_c090, 0x80_0000, F_NONE),
    rom("mpr-15530.ic29", 0x20_0000, 0x3078_77a8, 0xa0_0000, F_NONE),
    rom("mpr-15532.ic27", 0x20_0000, 0x923b_a3e5, 0xc0_0000, F_NONE),
    rom("mpr-15534.ic25", 0x20_0000, 0x4fa5_c56d, 0xe0_0000, F_NONE),
];

static KOKOROJ2_MAIN: &[RomEntry] = &[
    rom("epr-16186.ic8", 0x2_0000, 0x8c3a_fb6e, 0x00_0000, F_NONE),
    rom("epr-16183.ic18", 0x8_0000, 0x4844_432f, 0x10_0000, F_SKIP1),
    rom("epr-16182.ic9", 0x8_0000, 0xa27f_5f5f, 0x10_0001, F_SKIP1),
];
static KOKOROJ2_SND: &[RomEntry] = &[
    rom("epr-16185.ic36", 0x2_0000, 0xafb9_7c4d, 0x00_0000, F_NONE),
    rom("mpr-16184.ic35", 0x10_0000, 0xd7a1_9751, 0x10_0000, F_NONE),
];
static KOKOROJ2_TILES: &[RomEntry] = &[
    rom("mpr-16188.ic14", 0x20_0000, 0x83a4_50ab, 0x00_0000, F_SKIP1),
    rom("mpr-16187.ic5", 0x20_0000, 0x98b6_2f8b, 0x00_0001, F_SKIP1),
];
static KOKOROJ2_SPR: &[RomEntry] = &[
    rom("mpr-16189.ic32", 0x20_0000, 0x0937_f713, 0x00_0000, F_NONE),
    rom("mpr-16191.ic30", 0x20_0000, 0xcfef_4aaa, 0x20_0000, F_NONE),
    rom("mpr-16193.ic28", 0x20_0000, 0xa070_6e4e, 0x40_0000, F_NONE),
    rom("mpr-16195.ic26", 0x20_0000, 0xa4dd_cd61, 0x60_0000, F_NONE),
    rom("mpr-16190.ic31", 0x20_0000, 0x528d_408e, 0x80_0000, F_NONE),
    rom("mpr-16192.ic29", 0x20_0000, 0xefaa_93d1, 0xa0_0000, F_NONE),
    rom("mpr-16194.ic27", 0x20_0000, 0x39b5_efe7, 0xc0_0000, F_NONE),
    rom("mpr-16196.ic25", 0x20_0000, 0xb8e2_2e05, 0xe0_0000, F_NONE),
];

// ---- Rad Mobile ----
static RADM_SND: &[RomEntry] = &[
    rom("epr-13527.ic9", 0x2_0000, 0xa2e3_fbbe, 0x00_0000, F_NONE),
    rom("epr-13523.ic14", 0x8_0000, 0xd556_3697, 0x10_0000, F_NONE),
    rom("epr-13699.ic20", 0x8_0000, 0x33fd_2913, 0x20_0000, F_NONE),
    rom("epr-13523.ic22", 0x8_0000, 0xd556_3697, 0x30_0000, F_NONE),
];
static RADM_TILES: &[RomEntry] = &[
    rom("mpr-13519.ic3", 0x8_0000, 0xbedc_9534, 0x00_0000, F_SKIP3),
    rom("mpr-13521.ic12", 0x8_0000, 0xe9bc_a903, 0x00_0001, F_SKIP3),
    rom("mpr-13520.ic7", 0x8_0000, 0x3532_e91a, 0x00_0002, F_SKIP3),
    rom("mpr-13522.ic18", 0x8_0000, 0x25e0_4648, 0x00_0003, F_SKIP3),
];
static RADM_SPR: &[RomEntry] = &[
    rom("mpr-13511.ic1", 0x10_0000, 0xf8f1_5b11, 0x00_0000, F_NONE),
    rom("mpr-13512.ic5", 0x10_0000, 0xd0be_34a6, 0x10_0000, F_NONE),
    rom("mpr-13513.ic10", 0x10_0000, 0xfeef_1982, 0x20_0000, F_NONE),
    rom("mpr-13514.ic16", 0x10_0000, 0xd0f9_ebd1, 0x30_0000, F_NONE),
    rom("mpr-13515.ic2", 0x10_0000, 0x77bf_2387, 0x40_0000, F_NONE),
    rom("mpr-13516.ic6", 0x10_0000, 0x8c4b_c62d, 0x50_0000, F_NONE),
    rom("mpr-13517.ic11", 0x10_0000, 0x1d7d_84a7, 0x60_0000, F_NONE),
    rom("mpr-13518.ic17", 0x10_0000, 0x9ea4_b15d, 0x70_0000, F_NONE),
];
static RADM_EEPROM: &[RomEntry] = &[rom("eeprom-radm.ic76", 0x80, 0xb173_7c06, 0x0000, F_OPT)];
static RADM_MAIN: &[RomEntry] = &[
    rom("epr-13693.ic21", 0x2_0000, 0x3f09_a211, 0x00_0000, F_NONE),
    rom("epr-13525.ic37", 0x8_0000, 0x62ad_83a0, 0x10_0000, F_SKIP1),
    rom("epr-13526.ic38", 0x8_0000, 0x59ea_372a, 0x10_0001, F_SKIP1),
];
static RADMU_MAIN: &[RomEntry] = &[
    rom("epr-13690.ic21", 0x2_0000, 0x2163_7dec, 0x00_0000, F_NONE),
    rom("epr-13525.ic37", 0x8_0000, 0x62ad_83a0, 0x10_0000, F_SKIP1),
    rom("epr-13526.ic38", 0x8_0000, 0x59ea_372a, 0x10_0001, F_SKIP1),
];

// ---- Rad Rally ----
static RADR_SND: &[RomEntry] = &[
    rom("epr-14108.ic9", 0x2_0000, 0x38a9_9b4d, 0x00_0000, F_NONE),
    rom("epr-14109.ic14", 0x8_0000, 0xd556_3697, 0x10_0000, F_NONE),
    rom("epr-14110.ic20", 0x8_0000, 0x33fd_2913, 0x20_0000, F_NONE),
    rom("epr-14237.ic22", 0x8_0000, 0x0a4b_4b29, 0x30_0000, F_NONE),
];
static RADR_TILES: &[RomEntry] = &[
    rom("epr-14102.ic3", 0x4_0000, 0x5626_e80f, 0x00_0000, F_SKIP3),
    rom("epr-14104.ic12", 0x4_0000, 0xb017_3646, 0x00_0001, F_SKIP3),
    rom("epr-14103.ic7", 0x4_0000, 0x08c7_e804, 0x00_0002, F_SKIP3),
    rom("epr-14105.ic18", 0x4_0000, 0x6148_43b6, 0x00_0003, F_SKIP3),
];
static RADRU_TILES: &[RomEntry] = &[
    rom("epr-14102.ic3", 0x4_0000, 0x5626_e80f, 0x00_0000, F_SKIP3),
    rom("epr-14104.ic12", 0x4_0000, 0xb017_3646, 0x00_0001, F_SKIP3),
    rom("epr-14103.ic7", 0x4_0000, 0x08c7_e804, 0x00_0002, F_SKIP3),
    rom("epr-14105.ic16", 0x4_0000, 0x6148_43b6, 0x00_0003, F_SKIP3),
];
static RADR_EEPROM: &[RomEntry] = &[rom("eeprom-radr.ic76", 0x80, 0x6020_32c6, 0x0000, F_OPT)];
static RADR_MAIN: &[RomEntry] = &[
    rom("epr-14241.ic21", 0x2_0000, 0x59a5_f63d, 0x00_0000, F_NONE),
    rom("epr-14106.ic37", 0x8_0000, 0xe73c_63bf, 0x10_0000, F_SKIP1),
    rom("epr-14107.ic38", 0x8_0000, 0x832f_797a, 0x10_0001, F_SKIP1),
];
static RADRU_MAIN: &[RomEntry] = &[
    rom("epr-14240.ic21", 0x2_0000, 0x8473_e7ab, 0x00_0000, F_NONE),
    rom("epr-14106.ic37", 0x8_0000, 0xe73c_63bf, 0x10_0000, F_SKIP1),
    rom("epr-14107.ic38", 0x8_0000, 0x832f_797a, 0x10_0001, F_SKIP1),
];
static RADRJ_MAIN: &[RomEntry] = &[
    rom("epr-14111.ic21", 0x2_0000, 0x7adc_6d17, 0x00_0000, F_NONE),
    rom("epr-14106.ic37", 0x8_0000, 0xe73c_63bf, 0x10_0000, F_SKIP1),
    rom("epr-14107.ic38", 0x8_0000, 0x832f_797a, 0x10_0001, F_SKIP1),
];

// ---- Slip Stream ----
static SLIPSTRM_SND: &[RomEntry] = &[
    rom("s32_snd00.ic35", 0x2_0000, 0x0fee_2278, 0x00_0000, F_NONE),
    rom("s32_snd01.ic31", 0x8_0000, 0xae7b_e5f2, 0x10_0000, F_NONE),
];
static SLIPSTRM_TILES: &[RomEntry] = &[
    rom("s32_scr00.ic38", 0x8_0000, 0x3cbb_2d0b, 0x00_0000, F_SKIP3),
    rom("s32_scr02.ic29", 0x8_0000, 0x52c4_bb85, 0x00_0001, F_SKIP3),
    rom("s32_scr01.ic34", 0x8_0000, 0x4167_be55, 0x00_0002, F_SKIP3),
    rom("s32_scr03.ic25", 0x8_0000, 0x4948_604a, 0x00_0003, F_SKIP3),
];
static SLIPSTRM_SPR: &[RomEntry] = &[
    rom("s32_obj00.ic36", 0x8_0000, 0xcffe_9e0d, 0x00_0000, F_NONE),
    rom("s32_obj01.ic32", 0x8_0000, 0x4ebd_1383, 0x08_0000, F_NONE),
    rom("s32_obj02.ic27", 0x8_0000, 0xb3cf_4fe2, 0x10_0000, F_NONE),
    rom("s32_obj03.ic23", 0x8_0000, 0xc634_5391, 0x18_0000, F_NONE),
    rom("s32_obj04.ic37", 0x8_0000, 0x2de4_288e, 0x20_0000, F_NONE),
    rom("s32_obj05.ic33", 0x8_0000, 0x6cfb_74fb, 0x28_0000, F_NONE),
    rom("s32_obj06.ic28", 0x8_0000, 0x5323_4bf4, 0x30_0000, F_NONE),
    rom("s32_obj07.ic24", 0x8_0000, 0x22c1_29cf, 0x38_0000, F_NONE),
];
static SLIPSTRM_MAIN: &[RomEntry] = &[
    rom("s32b_prg01.ic6", 0x8_0000, 0x7d06_6307, 0x00_0000, F_NONE),
    rom("s32_dat00.ic14", 0x8_0000, 0xc3ff_6309, 0x10_0000, F_SKIP1),
    rom("s32_dat01.ic7", 0x8_0000, 0x0e60_5c81, 0x10_0001, F_SKIP1),
];
static SLIPSTRMH_MAIN: &[RomEntry] = &[
    rom("s32h_prg01.ic6", 0x8_0000, 0xab77_8297, 0x00_0000, F_NONE),
    rom("s32_dat00.ic14", 0x8_0000, 0xc3ff_6309, 0x10_0000, F_SKIP1),
    rom("s32_dat01.ic7", 0x8_0000, 0x0e60_5c81, 0x10_0001, F_SKIP1),
];

// ---- SegaSonic The Hedgehog ----
static SONIC_MAIN: &[RomEntry] = &[
    rom("epr-15787c.ic17", 0x2_0000, 0x25e3_c27e, 0x00_0000, F_NONE),
    rom("epr-15786c.ic8", 0x2_0000, 0xefe9_524c, 0x08_0000, F_NONE),
    rom("epr-15781c.ic18", 0x4_0000, 0x65b0_6c25, 0x10_0000, F_SKIP1),
    rom("epr-15780c.ic9", 0x4_0000, 0x2db6_6fd2, 0x10_0001, F_SKIP1),
];
static SONIC_SND: &[RomEntry] = &[
    rom("epr-15785.ic36", 0x4_0000, 0x0fe7_422e, 0x00_0000, F_NONE),
    rom("mpr-15784.ic35", 0x10_0000, 0x42f0_6714, 0x10_0000, F_NONE),
    rom("mpr-15783.ic34", 0x10_0000, 0xe422_0eea, 0x20_0000, F_NONE),
    rom("mpr-15782.ic33", 0x10_0000, 0xcf56_b5a0, 0x30_0000, F_NONE),
];
static SONIC_TILES: &[RomEntry] = &[
    rom("mpr-15789.ic14", 0x10_0000, 0x4378_f12b, 0x00_0000, F_SKIP1),
    rom("mpr-15788.ic5", 0x10_0000, 0xa6ed_5d7a, 0x00_0001, F_SKIP1),
];
static SONIC_SPR: &[RomEntry] = &[
    rom("mpr-15790.ic32", 0x20_0000, 0xc69d_51b1, 0x00_0000, F_NONE),
    rom("mpr-15792.ic30", 0x20_0000, 0x1006_bb67, 0x20_0000, F_NONE),
    rom("mpr-15794.ic28", 0x20_0000, 0x8672_b480, 0x40_0000, F_NONE),
    rom("mpr-15796.ic26", 0x20_0000, 0x95b8_011c, 0x60_0000, F_NONE),
    rom("mpr-15791.ic31", 0x10_0000, 0x4221_7066, 0x80_0000, F_NONE),
    rom("mpr-15793.ic29", 0x10_0000, 0x75ba_fe55, 0x90_0000, F_NONE),
    rom("mpr-15795.ic27", 0x10_0000, 0x7f3d_ad30, 0xa0_0000, F_NONE),
    rom("mpr-15797.ic25", 0x10_0000, 0x013c_6cab, 0xb0_0000, F_NONE),
];

static SONICP_MAIN: &[RomEntry] = &[
    rom("sonpg0.bin", 0x2_0000, 0xda05_dcbb, 0x00_0000, F_NONE),
    rom("sonpg1.bin", 0x2_0000, 0xc57d_c5c5, 0x08_0000, F_NONE),
    rom("sonpd0.bin", 0x4_0000, 0xa7da_7546, 0x10_0000, F_SKIP1),
    rom("sonpd1.bin", 0x4_0000, 0xc30e_4c70, 0x10_0001, F_SKIP1),
];
static SONICP_SND: &[RomEntry] = &[
    rom("sonsnd0.bin", 0x4_0000, 0x569c_8d4b, 0x00_0000, F_NONE),
    rom("sonsnd1.bin", 0x10_0000, 0xf4fa_5a21, 0x10_0000, F_NONE),
    rom("sonsnd2.bin", 0x10_0000, 0xe1bd_45a5, 0x20_0000, F_NONE),
    rom("sonsnd3.bin", 0x10_0000, 0xcf56_b5a0, 0x30_0000, F_NONE),
];
static SONICP_TILES: &[RomEntry] = &[
    rom("sonscl0.bin", 0x8_0000, 0x445e_31b9, 0x00_0000, F_SKIP3),
    rom("sonscl2.bin", 0x8_0000, 0xa5de_28b2, 0x00_0001, F_SKIP3),
    rom("sonscl1.bin", 0x8_0000, 0x3d23_4181, 0x00_0002, F_SKIP3),
    rom("sonscl3.bin", 0x8_0000, 0x7ce7_554b, 0x00_0003, F_SKIP3),
];
static SONICP_SPR: &[RomEntry] = &[
    rom("sonobj0.bin", 0x10_0000, 0xceea_18e3, 0x00_0000, F_NONE),
    rom("sonobj1.bin", 0x10_0000, 0x6bbc_226b, 0x10_0000, F_NONE),
    rom("sonobj2.bin", 0x10_0000, 0xfcd5_ef0e, 0x20_0000, F_NONE),
    rom("sonobj3.bin", 0x10_0000, 0xb99b_42ab, 0x30_0000, F_NONE),
    rom("sonobj4.bin", 0x10_0000, 0xc7ec_1456, 0x40_0000, F_NONE),
    rom("sonobj5.bin", 0x10_0000, 0xbd5d_a27f, 0x50_0000, F_NONE),
    rom("sonobj6.bin", 0x10_0000, 0x313c_92d1, 0x60_0000, F_NONE),
    rom("sonobj7.bin", 0x10_0000, 0x3784_c507, 0x70_0000, F_NONE),
];

// ---- Spider-Man: The Videogame ----
static SPIDMAN_SND: &[RomEntry] = &[
    rom("epr-14285.ic35", 0x4_0000, 0x25ae_fad6, 0x00_0000, F_NONE),
    rom("mpr-14284.ic31", 0x8_0000, 0x7605_42d4, 0x10_0000, F_NONE),
    rom("mpr-14283.ic26", 0x8_0000, 0xc863_a91c, 0x20_0000, F_NONE),
    rom("mpr-14282.ic22", 0x8_0000, 0xea20_979e, 0x30_0000, F_NONE),
];
static SPIDMAN_TILES: &[RomEntry] = &[
    rom("mpr-14291-s.ic38", 0x10_0000, 0x490f_95a1, 0x00_0000, F_SKIP3),
    rom("mpr-14289-s.ic29", 0x10_0000, 0x3857_0582, 0x00_0001, F_SKIP3),
    rom("mpr-14290-s.ic34", 0x10_0000, 0xa144_162d, 0x00_0002, F_SKIP3),
    rom("mpr-14288-s.ic25", 0x10_0000, 0x3188_b636, 0x00_0003, F_SKIP3),
];
static SPIDMAN_SPR: &[RomEntry] = &[
    rom("mpr-14299-h.ic36", 0x10_0000, 0xce59_231b, 0x00_0000, F_NONE),
    rom("mpr-14298-h.ic32", 0x10_0000, 0x2745_c84c, 0x10_0000, F_NONE),
    rom("mpr-14297-h.ic27", 0x10_0000, 0x29cb_9450, 0x20_0000, F_NONE),
    rom("mpr-14296-h.ic23", 0x10_0000, 0x9d8c_bd31, 0x30_0000, F_NONE),
    rom("mpr-14295-h.ic37", 0x10_0000, 0x2959_1f50, 0x40_0000, F_NONE),
    rom("mpr-14294-h.ic33", 0x10_0000, 0xfa86_b794, 0x50_0000, F_NONE),
    rom("mpr-14293-s.ic28", 0x10_0000, 0x5289_9269, 0x60_0000, F_NONE),
    rom("mpr-14292-s.ic24", 0x10_0000, 0x41f7_1443, 0x70_0000, F_NONE),
];
static SPIDMAN_MAIN: &[RomEntry] = &[
    rom("epr-14307.ic13", 0x2_0000, 0xd900_219c, 0x00_0000, F_NONE),
    rom("epr-14306.ic7", 0x2_0000, 0x6437_9dc6, 0x08_0000, F_NONE),
    rom("epr-14281.ic14", 0x2_0000, 0x8a74_6c42, 0x10_0000, F_SKIP1),
    rom("epr-14280.ic6", 0x2_0000, 0x3c81_48f7, 0x10_0001, F_SKIP1),
];
static SPIDMANU_MAIN: &[RomEntry] = &[
    rom("epr-14303a.ic13", 0x2_0000, 0x7f1b_d28f, 0x00_0000, F_NONE),
    rom("epr-14302a.ic7", 0x2_0000, 0xd954_c40a, 0x08_0000, F_NONE),
    rom("epr-14281.ic14", 0x2_0000, 0x8a74_6c42, 0x10_0000, F_SKIP1),
    rom("epr-14280.ic6", 0x2_0000, 0x3c81_48f7, 0x10_0001, F_SKIP1),
];
static SPIDMANJ_MAIN: &[RomEntry] = &[
    rom("epr-14287.ic13", 0x2_0000, 0x403c_cdc9, 0x00_0000, F_NONE),
    rom("epr-14286.ic7", 0x2_0000, 0x5c2b_4e2c, 0x08_0000, F_NONE),
    rom("epr-14281.ic14", 0x2_0000, 0x8a74_6c42, 0x10_0000, F_SKIP1),
    rom("epr-14280.ic6", 0x2_0000, 0x3c81_48f7, 0x10_0001, F_SKIP1),
];

// ---- Super Visual Football / Soccer / J.League 1994 ----
static SVF_SND: &[RomEntry] = &[
    rom("epr-16866.ic36", 0x2_0000, 0x7443_1350, 0x00_0000, F_NONE),
    rom("mpr-16779.ic35", 0x10_0000, 0x7055_e859, 0x10_0000, F_NONE),
    rom("mpr-16778.ic34", 0x10_0000, 0xfeed_aecf, 0x20_0000, F_NONE),
    rom("mpr-16777.ic24", 0x10_0000, 0x14b5_d5df, 0x30_0000, F_NONE),
];
static SVS_SND: &[RomEntry] = &[
    rom("epr-16868.ic36", 0x4_0000, 0x47aa_4ec7, 0x00_0000, F_NONE),
    rom("mpr-16779.ic35", 0x10_0000, 0x7055_e859, 0x10_0000, F_NONE),
    rom("mpr-16778.ic34", 0x10_0000, 0xfeed_aecf, 0x20_0000, F_NONE),
    rom("mpr-16777.ic24", 0x10_0000, 0x14b5_d5df, 0x30_0000, F_NONE),
];
static JLEAGUE_SND: &[RomEntry] = &[
    rom("epr-16780.ic36", 0x4_0000, 0x47aa_4ec7, 0x00_0000, F_NONE),
    rom("mpr-16779.ic35", 0x10_0000, 0x7055_e859, 0x10_0000, F_NONE),
    rom("mpr-16778.ic34", 0x10_0000, 0xfeed_aecf, 0x20_0000, F_NONE),
    rom("mpr-16777.ic24", 0x10_0000, 0x14b5_d5df, 0x30_0000, F_NONE),
];
static SVF_TILES: &[RomEntry] = &[
    rom("mpr-16784.ic14", 0x10_0000, 0x4608_efe2, 0x00_0000, F_SKIP1),
    rom("mpr-16783.ic5", 0x10_0000, 0x042e_abe7, 0x00_0001, F_SKIP1),
];
static SVF_SPR: &[RomEntry] = &[
    rom("mpr-16785.ic32", 0x20_0000, 0x51f7_75ce, 0x00_0000, F_NONE),
    rom("mpr-16787.ic30", 0x20_0000, 0xdee7_a204, 0x20_0000, F_NONE),
    rom("mpr-16789.ic28", 0x20_0000, 0x6b6c_8ad3, 0x40_0000, F_NONE),
    rom("mpr-16791.ic26", 0x20_0000, 0x4f72_36da, 0x60_0000, F_NONE),
    rom("mpr-16860.ic31", 0x20_0000, 0x578a_7325, 0x80_0000, F_NONE),
    rom("mpr-16861.ic29", 0x20_0000, 0xd79c_3f73, 0xa0_0000, F_NONE),
    rom("mpr-16862.ic27", 0x20_0000, 0x0079_3354, 0xc0_0000, F_NONE),
    rom("mpr-16863.ic25", 0x20_0000, 0x4233_8226, 0xe0_0000, F_NONE),
];
static JLEAGUE_SPR: &[RomEntry] = &[
    rom("mpr-16785.ic32", 0x20_0000, 0x51f7_75ce, 0x00_0000, F_NONE),
    rom("mpr-16787.ic30", 0x20_0000, 0xdee7_a204, 0x20_0000, F_NONE),
    rom("mpr-16789.ic28", 0x20_0000, 0x6b6c_8ad3, 0x40_0000, F_NONE),
    rom("mpr-16791.ic26", 0x20_0000, 0x4f72_36da, 0x60_0000, F_NONE),
    rom("mpr-16786.ic31", 0x20_0000, 0xd08a_2d32, 0x80_0000, F_NONE),
    rom("mpr-16788.ic29", 0x20_0000, 0xcd9d_3605, 0xa0_0000, F_NONE),
    rom("mpr-16790.ic27", 0x20_0000, 0x2ea7_5746, 0xc0_0000, F_NONE),
    rom("mpr-16792.ic25", 0x20_0000, 0x9f41_6072, 0xe0_0000, F_NONE),
];
static SVF_MAIN: &[RomEntry] = &[
    rom("epr-16872a.ic17", 0x2_0000, 0x1f38_3b00, 0x00_0000, F_NONE),
    rom("epr-16871a.ic8", 0x2_0000, 0xf706_1bd7, 0x08_0000, F_NONE),
    rom("epr-16865.ic18", 0x8_0000, 0x9198_ca9f, 0x10_0000, F_SKIP1),
    rom("epr-16864.ic9", 0x8_0000, 0x201a_940e, 0x10_0001, F_SKIP1),
];
static SVFO_MAIN: &[RomEntry] = &[
    rom("epr-16872.ic17", 0x2_0000, 0x654d_8c95, 0x00_0000, F_NONE),
    rom("epr-16871.ic8", 0x2_0000, 0xe0d0_cac0, 0x08_0000, F_NONE),
    rom("epr-16865.ic18", 0x8_0000, 0x9198_ca9f, 0x10_0000, F_SKIP1),
    rom("epr-16864.ic9", 0x8_0000, 0x201a_940e, 0x10_0001, F_SKIP1),
];
static SVS_MAIN: &[RomEntry] = &[
    rom("epr-16883a.ic17", 0x2_0000, 0xe1c0_c3ce, 0x00_0000, F_NONE),
    rom("epr-16882a.ic8", 0x2_0000, 0x1161_bbbe, 0x08_0000, F_NONE),
    rom("epr-16865.ic18", 0x8_0000, 0x9198_ca9f, 0x10_0000, F_SKIP1),
    rom("epr-16864.ic9", 0x8_0000, 0x201a_940e, 0x10_0001, F_SKIP1),
];
static JLEAGUE_MAIN: &[RomEntry] = &[
    rom("epr-16782a.ic17", 0x2_0000, 0xb399_ac47, 0x00_0000, F_NONE),
    rom("epr-16781a.ic8", 0x2_0000, 0xe6d8_0225, 0x08_0000, F_NONE),
    rom("epr-16776.ic18", 0x8_0000, 0xe869_4626, 0x10_0000, F_SKIP1),
    rom("epr-16775.ic9", 0x8_0000, 0xe81e_2c3d, 0x10_0001, F_SKIP1),
];
static JLEAGUEO_MAIN: &[RomEntry] = &[
    rom("epr-16782.ic17", 0x2_0000, 0xf027_8944, 0x00_0000, F_NONE),
    rom("epr-16781.ic8", 0x2_0000, 0x7df9_529b, 0x08_0000, F_NONE),
    rom("epr-16776.ic18", 0x8_0000, 0xe869_4626, 0x10_0000, F_SKIP1),
    rom("epr-16775.ic9", 0x8_0000, 0xe81e_2c3d, 0x10_0001, F_SKIP1),
];

// ---- Multi 32: Hard Dunk ----
static HARDDUNK_SND: &[RomEntry] =
    &[rom("epr-16505.ic31", 0x2_0000, 0xeeb9_0a07, 0x00_0000, F_NONE)];
static HARDDUNK_TILES: &[RomEntry] = &[
    rom("mpr-16503.ic3", 0x8_0000, 0xac1b_6f1a, 0x00_0000, F_SKIP1),
    rom("mpr-16504.ic11", 0x8_0000, 0x7c61_fcd8, 0x00_0001, F_SKIP1),
];
static HARDDUNK_SPR: &[RomEntry] = &[
    rom("mpr-16495.ic14", 0x20_0000, 0x6e5f_26be, 0x00_0000, F_NONE),
    rom("mpr-16497.ic15", 0x20_0000, 0x42ab_5859, 0x20_0000, F_NONE),
    rom("mpr-16499.ic10", 0x20_0000, 0xa290_ea36, 0x40_0000, F_NONE),
    rom("mpr-16501.ic38", 0x20_0000, 0xf156_6620, 0x60_0000, F_NONE),
    rom("mpr-16496.ic22", 0x20_0000, 0xd9d2_7247, 0x80_0000, F_NONE),
    rom("mpr-16498.ic23", 0x20_0000, 0xc022_a991, 0xa0_0000, F_NONE),
    rom("mpr-16500.ic18", 0x20_0000, 0x452c_0be3, 0xc0_0000, F_NONE),
    rom("mpr-16502.ic41", 0x20_0000, 0xffc3_147e, 0xe0_0000, F_NONE),
];
static HARDDUNK_PCM: &[RomEntry] = &[
    rom("mpr-16506.1", 0x20_0000, 0xe779_f5ed, 0x00_0000, F_NONE),
    rom("mpr-16507.2", 0x20_0000, 0x31e0_68d3, 0x20_0000, F_NONE),
];
static HARDDUNKJ_PCM: &[RomEntry] = &[
    rom("mpr-16506.ic1", 0x20_0000, 0xe779_f5ed, 0x00_0000, F_NONE),
    rom("mpr-16507.ic2", 0x20_0000, 0x31e0_68d3, 0x20_0000, F_NONE),
];
static HARDDUNK_MAIN: &[RomEntry] = &[
    rom("epr-16512.ic37", 0x4_0000, 0x1a7d_e085, 0x00_0000, F_G2S2),
    rom("epr-16513.ic40", 0x4_0000, 0x603d_ee75, 0x00_0002, F_G2S2),
];
static HARDDUNKJ_MAIN: &[RomEntry] = &[
    rom("epr-16508.ic37", 0x4_0000, 0xb371_3be5, 0x00_0000, F_G2S2),
    rom("epr-16509.ic40", 0x4_0000, 0x603d_ee75, 0x00_0002, F_G2S2),
];

// ---- Multi 32: OutRunners ----
static ORUNNERS_SND: &[RomEntry] =
    &[rom("epr-15550.ic31", 0x8_0000, 0x0205_d2ed, 0x00_0000, F_NONE)];
static ORUNNERS_TILES: &[RomEntry] = &[
    rom("mpr-15548.ic3", 0x20_0000, 0xb647_0a66, 0x00_0000, F_SKIP1),
    rom("mpr-15549.ic11", 0x20_0000, 0x81d1_2520, 0x00_0001, F_SKIP1),
];
static ORUNNERS_SPR: &[RomEntry] = &[
    rom("mpr-15540.ic14", 0x20_0000, 0xa10d_72b4, 0x00_0000, F_NONE),
    rom("mpr-15542.ic15", 0x20_0000, 0x4095_2374, 0x20_0000, F_NONE),
    rom("mpr-15544.ic10", 0x20_0000, 0x39e3_df45, 0x40_0000, F_NONE),
    rom("mpr-15546.ic38", 0x20_0000, 0xe3fc_c12c, 0x60_0000, F_NONE),
    rom("mpr-15541.ic22", 0x20_0000, 0xa200_3c2d, 0x80_0000, F_NONE),
    rom("mpr-15543.ic23", 0x20_0000, 0x933e_8e7b, 0xa0_0000, F_NONE),
    rom("mpr-15545.ic18", 0x20_0000, 0x53dd_0235, 0xc0_0000, F_NONE),
    rom("mpr-15547.ic41", 0x20_0000, 0xedcb_2a43, 0xe0_0000, F_NONE),
];
static ORUNNERS_PCM: &[RomEntry] = &[
    rom("mpr-15551.ic1", 0x20_0000, 0x4894_bc73, 0x00_0000, F_NONE),
    rom("mpr-15552.ic2", 0x20_0000, 0x1c4b_5e73, 0x20_0000, F_NONE),
];
static ORUNNERS_MAIN: &[RomEntry] = &[
    rom("epr-15620.ic37", 0x2_0000, 0x84f5_ad92, 0x00_0000, F_G2S2),
    rom("epr-15621.ic40", 0x2_0000, 0xd98b_765a, 0x00_0002, F_G2S2),
    rom("mpr-15538.ic36", 0x8_0000, 0x9395_8820, 0x10_0000, F_G2S2),
    rom("mpr-15539.ic39", 0x8_0000, 0x2197_60fa, 0x10_0002, F_G2S2),
];
static ORUNNERSU_MAIN: &[RomEntry] = &[
    rom("epr-15618.ic37", 0x2_0000, 0x2564_7f76, 0x00_0000, F_G2S2),
    rom("epr-15619.ic40", 0x2_0000, 0x2a55_8f95, 0x00_0002, F_G2S2),
    rom("mpr-15538.ic36", 0x8_0000, 0x9395_8820, 0x10_0000, F_G2S2),
    rom("mpr-15539.ic39", 0x8_0000, 0x2197_60fa, 0x10_0002, F_G2S2),
];
static ORUNNERSJ_MAIN: &[RomEntry] = &[
    rom("epr-15616.ic37", 0x2_0000, 0xfb55_0545, 0x00_0000, F_G2S2),
    rom("epr-15617.ic40", 0x2_0000, 0x6bb7_41e0, 0x00_0002, F_G2S2),
    rom("mpr-15538.ic36", 0x8_0000, 0x9395_8820, 0x10_0000, F_G2S2),
    rom("mpr-15539.ic39", 0x8_0000, 0x2197_60fa, 0x10_0002, F_G2S2),
];

// ---- Multi 32: Stadium Cross ----
static SCROSS_SND: &[RomEntry] = &[rom("epr-15192.ic31", 0x2_0000, 0x7524_290b, 0x00_0000, F_NONE)];
static SCROSS_TILES: &[RomEntry] = &[
    rom("mpr-15020.ic3", 0x10_0000, 0xde47_006a, 0x00_0000, F_SKIP1),
    rom("mpr-15021.ic11", 0x10_0000, 0x3677_db02, 0x00_0001, F_SKIP1),
];
static SCROSS_SPR: &[RomEntry] = &[
    rom("mpr-15022.ic14", 0x10_0000, 0xbaee_6fd5, 0x00_0000, F_NONE),
    rom("mpr-15024.ic15", 0x10_0000, 0xb9f3_39e2, 0x10_0000, F_NONE),
    rom("mpr-15026.ic10", 0x10_0000, 0xb72e_8df6, 0x20_0000, F_NONE),
    rom("mpr-15028.ic38", 0x10_0000, 0x183f_6eb0, 0x30_0000, F_NONE),
    rom("mpr-15023.ic22", 0x10_0000, 0x2307_35ed, 0x80_0000, F_NONE),
    rom("mpr-15025.ic23", 0x10_0000, 0xda43_15cb, 0x90_0000, F_NONE),
    rom("mpr-15027.ic18", 0x10_0000, 0xb765_efb8, 0xa0_0000, F_NONE),
    rom("mpr-15029.ic41", 0x10_0000, 0xcf8e_3b2b, 0xb0_0000, F_NONE),
];
static SCROSS_PCM: &[RomEntry] = &[
    rom("mpr-15031.ic1", 0x10_0000, 0x6af1_39dc, 0x00_0000, F_NONE),
    rom("mpr-15032.ic2", 0x10_0000, 0x915d_6096, 0x20_0000, F_NONE),
];
static SCROSS_MAIN: &[RomEntry] = &[
    rom("epr-15093.ic37", 0x4_0000, 0x2adc_7a4b, 0x00_0000, F_G2S2),
    rom("epr-15094.ic40", 0x4_0000, 0xbbb0_ae73, 0x00_0002, F_G2S2),
    rom("mpr-15018.ic36", 0x8_0000, 0x3a98_385e, 0x10_0000, F_G2S2),
    rom("mpr-15019.ic39", 0x8_0000, 0x8bf4_ac83, 0x10_0002, F_G2S2),
];
static SCROSSA_MAIN: &[RomEntry] = &[
    rom("ic37", 0x4_0000, 0x240a_7655, 0x00_0000, F_G2S2),
    rom("ic40", 0x4_0000, 0x3a07_3060, 0x00_0002, F_G2S2),
    rom("mpr-15018.ic36", 0x8_0000, 0x3a98_385e, 0x10_0000, F_G2S2),
    rom("mpr-15019.ic39", 0x8_0000, 0x8bf4_ac83, 0x10_0002, F_G2S2),
];
static SCROSSU_MAIN: &[RomEntry] = &[
    rom("epr-15091.ic37", 0x4_0000, 0x2c57_2293, 0x00_0000, F_G2S2),
    rom("epr-15092.ic40", 0x4_0000, 0x6e3e_175a, 0x00_0002, F_G2S2),
    rom("epr-15018.ic36", 0x8_0000, 0x3a98_385e, 0x10_0000, F_G2S2),
    rom("epr-15019.ic39", 0x8_0000, 0x8bf4_ac83, 0x10_0002, F_G2S2),
];

// ---- Multi 32: Title Fight ----
static TITLEF_SND: &[RomEntry] = &[rom("epr-15384.ic31", 0x2_0000, 0x0f7d_208d, 0x00_0000, F_NONE)];
static TITLEF_TILES: &[RomEntry] = &[
    rom("mpr-15381.ic3", 0x20_0000, 0x162c_c4d6, 0x00_0000, F_SKIP1),
    rom("mpr-15382.ic11", 0x20_0000, 0xfd03_a130, 0x00_0001, F_SKIP1),
];
static TITLEF_SPR: &[RomEntry] = &[
    rom("mpr-15379.ic14", 0x20_0000, 0xe5c7_4b11, 0x00_0000, F_NONE),
    rom("mpr-15375.ic15", 0x20_0000, 0x046a_9b50, 0x20_0000, F_NONE),
    rom("mpr-15371.ic10", 0x20_0000, 0x9990_46c6, 0x40_0000, F_NONE),
    rom("mpr-15373.ic38", 0x20_0000, 0x9b32_94d9, 0x60_0000, F_NONE),
    rom("mpr-15380.ic22", 0x20_0000, 0x6ea0_e58d, 0x80_0000, F_NONE),
    rom("mpr-15376.ic23", 0x20_0000, 0xde3e_05c5, 0xa0_0000, F_NONE),
    rom("mpr-15372.ic18", 0x20_0000, 0xc187_c36a, 0xc0_0000, F_NONE),
    rom("mpr-15374.ic41", 0x20_0000, 0xe026_aab0, 0xe0_0000, F_NONE),
];
static TITLEF_PCM: &[RomEntry] = &[rom("mpr-15385.ic1", 0x20_0000, 0x5a9b_0aa0, 0x00_0000, F_NONE)];
static TITLEF_MAIN: &[RomEntry] = &[
    rom("epr-15388.ic37", 0x4_0000, 0xdb1e_efbd, 0x00_0000, F_G2S2),
    rom("epr-15389.ic40", 0x4_0000, 0xda9f_60a3, 0x00_0002, F_G2S2),
];
static TITLEFU_MAIN: &[RomEntry] = &[
    rom("epr-15386.ic37", 0x4_0000, 0xe36e_2516, 0x00_0000, F_G2S2),
    rom("epr-15387.ic40", 0x4_0000, 0xe634_06d3, 0x00_0002, F_G2S2),
];
static TITLEFJ_MAIN: &[RomEntry] = &[
    rom("epr-15377.ic37", 0x4_0000, 0x1868_403c, 0x00_0000, F_G2S2),
    rom("epr-15378.ic40", 0x4_0000, 0x4448_7b0a, 0x00_0002, F_G2S2),
];

// ---- Multi 32: AS-1 Controller ----
static AS1_SND: &[RomEntry] = &[rom("epr-15367.ic31", 0x2_0000, 0x0220_f078, 0x00_0000, F_NONE)];
static AS1C_SND: &[RomEntry] = &[rom("epr-15695.ic31", 0x2_0000, 0xa976_0b04, 0x00_0000, F_NONE)];
static AS1_TILES: &[RomEntry] = &[
    rom("epr-15422.ic3", 0x8_0000, 0x6c61_ba6d, 0x00_0000, F_SKIP1),
    rom("epr-15423.ic11", 0x8_0000, 0x5178_912a, 0x00_0001, F_SKIP1),
];
static AS1B_TILES: &[RomEntry] = &[
    rom("epr-15363.ic3", 0x8_0000, 0x1586_b05c, 0x00_0000, F_SKIP1),
    rom("epr-15364.ic11", 0x8_0000, 0xec75_1e99, 0x00_0001, F_SKIP1),
];
static AS1_MAIN: &[RomEntry] = &[
    rom("epr-15420.ic37", 0x2_0000, 0x1f97_47b0, 0x00_0000, F_G2S2),
    rom("epr-15421.ic40", 0x2_0000, 0xaa96_422a, 0x00_0002, F_G2S2),
];
static AS1A_MAIN: &[RomEntry] = &[
    rom("epr-16631.ic37", 0x2_0000, 0xfef1_a8ef, 0x00_0000, F_G2S2),
    rom("epr-16632.ic40", 0x2_0000, 0xe41d_bf85, 0x00_0002, F_G2S2),
];
static AS1B_MAIN: &[RomEntry] = &[
    rom("epr-17881.ic37", 0x2_0000, 0x4f69_cb5b, 0x00_0000, F_G2S2),
    rom("epr-17882.ic40", 0x2_0000, 0x06de_75f5, 0x00_0002, F_G2S2),
    rom("epr-15357.ic36", 0x8_0000, 0x5e7a_4d40, 0x10_0000, F_G2S2),
    rom("epr-15358.ic39", 0x8_0000, 0xb262_a1ab, 0x10_0002, F_G2S2),
];
static AS1B_SPR: &[RomEntry] = &[
    rom("epr-15359.ic14", 0x10_0000, 0x39b5_f9c6, 0x00_0000, F_NONE),
    rom("epr-15360.ic15", 0x10_0000, 0x1cb8_62d6, 0x10_0000, F_NONE),
    rom("epr-15361.ic10", 0x10_0000, 0x0f45_174c, 0x20_0000, F_NONE),
    rom("epr-15362.ic38", 0x10_0000, 0x09f7_13db, 0x30_0000, F_NONE),
];
static AS1B_PCM: &[RomEntry] = &[
    rom("epr-15365.ic1", 0x10_0000, 0x56d4_7661, 0x00_0000, F_NONE),
    rom("epr-15366.ic2", 0x10_0000, 0x9ac1_4e99, 0x10_0000, F_NONE),
];
static AS1C_MAIN: &[RomEntry] = &[
    rom("epr-15683.ic37", 0x2_0000, 0x3234_26f0, 0x00_0000, F_G2S2),
    rom("epr-15684.ic40", 0x2_0000, 0xfc41_8a55, 0x00_0002, F_G2S2_SWAP),
    rom("epr-15685.ic36", 0x8_0000, 0x5da8_2597, 0x10_0000, F_G2S2),
    rom("epr-15686.ic39", 0x8_0000, 0xf11a_50fd, 0x10_0002, F_G2S2),
];
static AS1C_SPR: &[RomEntry] = &[
    rom("epr-15689.ic14", 0x10_0000, 0xbb8f_c39e, 0x00_0000, F_NONE),
    rom("epr-15690.ic15", 0x10_0000, 0xb26f_b774, 0x10_0000, F_NONE),
    rom("epr-15691.ic10", 0x10_0000, 0xb3d2_732b, 0x20_0000, F_NONE),
    rom("epr-15692.ic38", 0x10_0000, 0x2c18_f008, 0x30_0000, F_NONE),
];
static AS1C_PCM: &[RomEntry] = &[
    rom("epr-15693.ic1", 0x10_0000, 0x1bf0_2938, 0x00_0000, F_NONE),
    rom("epr-15694.ic2", 0x10_0000, 0x831c_23cd, 0x10_0000, F_NONE),
];

// ============================================================================
// Region table builder helper macro
// ============================================================================

macro_rules! s32_regions {
    ($name:ident, main: $main:expr, snd: $snd:expr, tiles_sz: $tsz:expr, tiles: $tiles:expr, spr_sz: $ssz:expr, spr: $spr:expr $(, extra: [ $( ($ename:expr, $esz:expr, $efill:expr, $eent:expr) ),* $(,)? ] )? ) => {
        static $name: &[RomRegionDesc] = &[
            RomRegionDesc { name: "maincpu", total_size: 0x20_0000, fill_byte: 0, entries: $main },
            RomRegionDesc { name: "soundcpu", total_size: 0x40_0000, fill_byte: 0, entries: $snd },
            RomRegionDesc { name: "tiles", total_size: $tsz, fill_byte: 0xFF, entries: $tiles },
            RomRegionDesc { name: "sprites", total_size: $ssz, fill_byte: 0xFF, entries: $spr },
            $( $( RomRegionDesc { name: $ename, total_size: $esz, fill_byte: $efill, entries: $eent }, )* )?
        ];
    };
}

macro_rules! m32_regions {
    ($name:ident, main: $main:expr, snd: $snd:expr, tiles_sz: $tsz:expr, tiles: $tiles:expr, spr_sz: $ssz:expr, spr: $spr:expr, pcm: $pcm:expr) => {
        static $name: &[RomRegionDesc] = &[
            RomRegionDesc { name: "maincpu", total_size: 0x20_0000, fill_byte: 0, entries: $main },
            RomRegionDesc { name: "soundcpu", total_size: 0x8_0000, fill_byte: 0, entries: $snd },
            RomRegionDesc { name: "tiles", total_size: $tsz, fill_byte: 0xFF, entries: $tiles },
            RomRegionDesc { name: "sprites", total_size: $ssz, fill_byte: 0xFF, entries: $spr },
            RomRegionDesc { name: "sega", total_size: 0x40_0000, fill_byte: 0xFF, entries: $pcm },
        ];
    };
}

s32_regions!(REG_ARESCUE, main: ARESCUE_MAIN, snd: ARESCUE_SND, tiles_sz: 0x20_0000, tiles: ARESCUE_TILES, spr_sz: 0x80_0000, spr: ARESCUE_SPR, extra: [("dsp", 0x2800, 0xFF, ARESCUE_DSP)]);
s32_regions!(REG_ARESCUEU, main: ARESCUEU_MAIN, snd: ARESCUE_SND, tiles_sz: 0x20_0000, tiles: ARESCUE_TILES, spr_sz: 0x80_0000, spr: ARESCUE_SPR, extra: [("dsp", 0x2800, 0xFF, ARESCUE_DSP)]);
s32_regions!(REG_ARESCUEJ, main: ARESCUEJ_MAIN, snd: ARESCUE_SND, tiles_sz: 0x20_0000, tiles: ARESCUE_TILES, spr_sz: 0x80_0000, spr: ARESCUE_SPR, extra: [("dsp", 0x2800, 0xFF, ARESCUE_DSP)]);

s32_regions!(REG_ALIEN3, main: ALIEN3_MAIN, snd: ALIEN3_SND, tiles_sz: 0x40_0000, tiles: ALIEN3_TILES, spr_sz: 0x100_0000, spr: ALIEN3_SPR, extra: [("eeprom", 0x80, 0xFF, ALIEN3_EEPROM)]);
s32_regions!(REG_ALIEN3U, main: ALIEN3U_MAIN, snd: ALIEN3_SND, tiles_sz: 0x40_0000, tiles: ALIEN3_TILES, spr_sz: 0x100_0000, spr: ALIEN3_SPR, extra: [("eeprom", 0x80, 0xFF, ALIEN3_EEPROM)]);
s32_regions!(REG_ALIEN3J, main: ALIEN3J_MAIN, snd: ALIEN3J_SND, tiles_sz: 0x40_0000, tiles: ALIEN3_TILES, spr_sz: 0x100_0000, spr: ALIEN3_SPR, extra: [("eeprom", 0x80, 0xFF, ALIEN3_EEPROM)]);

s32_regions!(REG_ARABFGT, main: ARABFGT_MAIN, snd: ARABFGT_SND, tiles_sz: 0x40_0000, tiles: ARABFGT_TILES, spr_sz: 0x100_0000, spr: ARABFGT_SPR, extra: [("mcu", 0x1_0000, 0xFF, ARABFGT_MCU)]);
s32_regions!(REG_ARABFGTU, main: ARABFGTU_MAIN, snd: ARABFGT_SND, tiles_sz: 0x40_0000, tiles: ARABFGT_TILES, spr_sz: 0x100_0000, spr: ARABFGT_SPR, extra: [("mcu", 0x1_0000, 0xFF, ARABFGT_MCU)]);
s32_regions!(REG_ARABFGTJ, main: ARABFGTJ_MAIN, snd: ARABFGT_SND, tiles_sz: 0x40_0000, tiles: ARABFGT_TILES, spr_sz: 0x100_0000, spr: ARABFGT_SPR, extra: [("mcu", 0x1_0000, 0xFF, ARABFGT_MCU)]);

s32_regions!(REG_BRIVAL, main: BRIVAL_MAIN, snd: BRIVAL_SND, tiles_sz: 0x40_0000, tiles: BRIVAL_TILES, spr_sz: 0x100_0000, spr: BRIVAL_SPR);
s32_regions!(REG_BRIVALJ, main: BRIVALJ_MAIN, snd: BRIVAL_SND, tiles_sz: 0x40_0000, tiles: BRIVAL_TILES, spr_sz: 0x100_0000, spr: BRIVAL_SPR);

s32_regions!(REG_DARKEDGE, main: DARKEDGE_MAIN, snd: DARKEDGE_SND, tiles_sz: 0x10_0000, tiles: DARKEDGE_TILES, spr_sz: 0x100_0000, spr: DARKEDGE_SPR);
s32_regions!(REG_DARKEDGEJ, main: DARKEDGEJ_MAIN, snd: DARKEDGE_SND, tiles_sz: 0x10_0000, tiles: DARKEDGE_TILES, spr_sz: 0x100_0000, spr: DARKEDGE_SPR);

s32_regions!(REG_DBZVRVS, main: DBZVRVS_MAIN, snd: DBZVRVS_SND, tiles_sz: 0x20_0000, tiles: DBZVRVS_TILES, spr_sz: 0x100_0000, spr: DBZVRVS_SPR);

s32_regions!(REG_F1EN, main: F1EN_MAIN, snd: F1EN_SND, tiles_sz: 0x10_0000, tiles: F1EN_TILES, spr_sz: 0x40_0000, spr: F1EN_SPR);
s32_regions!(REG_F1ENU, main: F1ENU_MAIN, snd: F1EN_SND, tiles_sz: 0x10_0000, tiles: F1EN_TILES, spr_sz: 0x40_0000, spr: F1EN_SPR);
s32_regions!(REG_F1ENJ, main: F1ENJ_MAIN, snd: F1EN_SND, tiles_sz: 0x10_0000, tiles: F1EN_TILES, spr_sz: 0x40_0000, spr: F1EN_SPR);

s32_regions!(REG_F1LAP, main: F1LAP_MAIN, snd: F1LAP_SND, tiles_sz: 0x40_0000, tiles: F1LAP_TILES, spr_sz: 0x100_0000, spr: F1LAP_SPR);
s32_regions!(REG_F1LAPT, main: F1LAPT_MAIN, snd: F1LAP_SND, tiles_sz: 0x40_0000, tiles: F1LAP_TILES, spr_sz: 0x100_0000, spr: F1LAP_SPR);
s32_regions!(REG_F1LAPJ, main: F1LAPJ_MAIN, snd: F1LAP_SND, tiles_sz: 0x40_0000, tiles: F1LAP_TILES, spr_sz: 0x100_0000, spr: F1LAP_SPR);

s32_regions!(REG_GA2, main: GA2_MAIN, snd: GA2_SND, tiles_sz: 0x40_0000, tiles: GA2_TILES, spr_sz: 0x100_0000, spr: GA2_SPR, extra: [("mcu", 0x1_0000, 0xFF, GA2_MCU)]);
s32_regions!(REG_GA2U, main: GA2U_MAIN, snd: GA2_SND, tiles_sz: 0x40_0000, tiles: GA2_TILES, spr_sz: 0x100_0000, spr: GA2_SPR, extra: [("mcu", 0x1_0000, 0xFF, GA2_MCU)]);
s32_regions!(REG_GA2J, main: GA2J_MAIN, snd: GA2_SND, tiles_sz: 0x40_0000, tiles: GA2_TILES, spr_sz: 0x100_0000, spr: GA2_SPR, extra: [("mcu", 0x1_0000, 0xFF, GA2_MCU)]);

s32_regions!(REG_HOLO, main: HOLO_MAIN, snd: HOLO_SND, tiles_sz: 0x100, tiles: &[], spr_sz: 0x80_0000, spr: HOLO_SPR);

s32_regions!(REG_JPARK, main: JPARK_MAIN, snd: JPARK_SND, tiles_sz: 0x40_0000, tiles: JPARK_TILES, spr_sz: 0x100_0000, spr: JPARK_SPR);
s32_regions!(REG_JPARKJ, main: JPARKJ_MAIN, snd: JPARK_SND, tiles_sz: 0x40_0000, tiles: JPARK_TILES, spr_sz: 0x100_0000, spr: JPARK_SPR);
s32_regions!(REG_JPARKJA, main: JPARKJA_MAIN, snd: JPARK_SND, tiles_sz: 0x40_0000, tiles: JPARK_TILES, spr_sz: 0x100_0000, spr: JPARK_SPR);
s32_regions!(REG_JPARKJC, main: JPARKJ_MAIN, snd: JPARKJC_SND, tiles_sz: 0x40_0000, tiles: JPARK_TILES, spr_sz: 0x100_0000, spr: JPARK_SPR);

s32_regions!(REG_KOKOROJ, main: KOKOROJ_MAIN, snd: KOKOROJ_SND, tiles_sz: 0x20_0000, tiles: KOKOROJ_TILES, spr_sz: 0x100_0000, spr: KOKOROJ_SPR);
s32_regions!(REG_KOKOROJA, main: KOKOROJA_MAIN, snd: KOKOROJA_SND, tiles_sz: 0x20_0000, tiles: KOKOROJ_TILES, spr_sz: 0x100_0000, spr: KOKOROJ_SPR);
s32_regions!(REG_KOKOROJ2, main: KOKOROJ2_MAIN, snd: KOKOROJ2_SND, tiles_sz: 0x40_0000, tiles: KOKOROJ2_TILES, spr_sz: 0x100_0000, spr: KOKOROJ2_SPR);

s32_regions!(REG_RADM, main: RADM_MAIN, snd: RADM_SND, tiles_sz: 0x20_0000, tiles: RADM_TILES, spr_sz: 0x80_0000, spr: RADM_SPR, extra: [("eeprom", 0x80, 0xFF, RADM_EEPROM)]);
s32_regions!(REG_RADMU, main: RADMU_MAIN, snd: RADM_SND, tiles_sz: 0x20_0000, tiles: RADM_TILES, spr_sz: 0x80_0000, spr: RADM_SPR, extra: [("eeprom", 0x80, 0xFF, RADM_EEPROM)]);

s32_regions!(REG_RADR, main: RADR_MAIN, snd: RADR_SND, tiles_sz: 0x10_0000, tiles: RADR_TILES, spr_sz: 0x80_0000, spr: RADM_SPR, extra: [("eeprom", 0x80, 0xFF, RADR_EEPROM)]);
s32_regions!(REG_RADRU, main: RADRU_MAIN, snd: RADR_SND, tiles_sz: 0x10_0000, tiles: RADRU_TILES, spr_sz: 0x80_0000, spr: RADM_SPR, extra: [("eeprom", 0x80, 0xFF, RADR_EEPROM)]);
s32_regions!(REG_RADRJ, main: RADRJ_MAIN, snd: RADR_SND, tiles_sz: 0x10_0000, tiles: RADRU_TILES, spr_sz: 0x80_0000, spr: RADM_SPR, extra: [("eeprom", 0x80, 0xFF, RADR_EEPROM)]);

s32_regions!(REG_SLIPSTRM, main: SLIPSTRM_MAIN, snd: SLIPSTRM_SND, tiles_sz: 0x20_0000, tiles: SLIPSTRM_TILES, spr_sz: 0x40_0000, spr: SLIPSTRM_SPR);
s32_regions!(REG_SLIPSTRMH, main: SLIPSTRMH_MAIN, snd: SLIPSTRM_SND, tiles_sz: 0x20_0000, tiles: SLIPSTRM_TILES, spr_sz: 0x40_0000, spr: SLIPSTRM_SPR);

s32_regions!(REG_SONIC, main: SONIC_MAIN, snd: SONIC_SND, tiles_sz: 0x20_0000, tiles: SONIC_TILES, spr_sz: 0x100_0000, spr: SONIC_SPR);
s32_regions!(REG_SONICP, main: SONICP_MAIN, snd: SONICP_SND, tiles_sz: 0x20_0000, tiles: SONICP_TILES, spr_sz: 0x80_0000, spr: SONICP_SPR);

s32_regions!(REG_SPIDMAN, main: SPIDMAN_MAIN, snd: SPIDMAN_SND, tiles_sz: 0x40_0000, tiles: SPIDMAN_TILES, spr_sz: 0x80_0000, spr: SPIDMAN_SPR);
s32_regions!(REG_SPIDMANU, main: SPIDMANU_MAIN, snd: SPIDMAN_SND, tiles_sz: 0x40_0000, tiles: SPIDMAN_TILES, spr_sz: 0x80_0000, spr: SPIDMAN_SPR);
s32_regions!(REG_SPIDMANJ, main: SPIDMANJ_MAIN, snd: SPIDMAN_SND, tiles_sz: 0x40_0000, tiles: SPIDMAN_TILES, spr_sz: 0x80_0000, spr: SPIDMAN_SPR);

s32_regions!(REG_SVF, main: SVF_MAIN, snd: SVF_SND, tiles_sz: 0x20_0000, tiles: SVF_TILES, spr_sz: 0x100_0000, spr: SVF_SPR);
s32_regions!(REG_SVFO, main: SVFO_MAIN, snd: SVF_SND, tiles_sz: 0x20_0000, tiles: SVF_TILES, spr_sz: 0x100_0000, spr: SVF_SPR);
s32_regions!(REG_SVS, main: SVS_MAIN, snd: SVS_SND, tiles_sz: 0x20_0000, tiles: SVF_TILES, spr_sz: 0x100_0000, spr: SVF_SPR);
s32_regions!(REG_JLEAGUE, main: JLEAGUE_MAIN, snd: JLEAGUE_SND, tiles_sz: 0x20_0000, tiles: SVF_TILES, spr_sz: 0x100_0000, spr: JLEAGUE_SPR);
s32_regions!(REG_JLEAGUEO, main: JLEAGUEO_MAIN, snd: JLEAGUE_SND, tiles_sz: 0x20_0000, tiles: SVF_TILES, spr_sz: 0x100_0000, spr: JLEAGUE_SPR);

m32_regions!(REG_HARDDUNK, main: HARDDUNK_MAIN, snd: HARDDUNK_SND, tiles_sz: 0x10_0000, tiles: HARDDUNK_TILES, spr_sz: 0x100_0000, spr: HARDDUNK_SPR, pcm: HARDDUNK_PCM);
m32_regions!(REG_HARDDUNKJ, main: HARDDUNKJ_MAIN, snd: HARDDUNK_SND, tiles_sz: 0x10_0000, tiles: HARDDUNK_TILES, spr_sz: 0x100_0000, spr: HARDDUNK_SPR, pcm: HARDDUNKJ_PCM);

m32_regions!(REG_ORUNNERS, main: ORUNNERS_MAIN, snd: ORUNNERS_SND, tiles_sz: 0x40_0000, tiles: ORUNNERS_TILES, spr_sz: 0x100_0000, spr: ORUNNERS_SPR, pcm: ORUNNERS_PCM);
m32_regions!(REG_ORUNNERSU, main: ORUNNERSU_MAIN, snd: ORUNNERS_SND, tiles_sz: 0x40_0000, tiles: ORUNNERS_TILES, spr_sz: 0x100_0000, spr: ORUNNERS_SPR, pcm: ORUNNERS_PCM);
m32_regions!(REG_ORUNNERSJ, main: ORUNNERSJ_MAIN, snd: ORUNNERS_SND, tiles_sz: 0x40_0000, tiles: ORUNNERS_TILES, spr_sz: 0x100_0000, spr: ORUNNERS_SPR, pcm: ORUNNERS_PCM);

m32_regions!(REG_SCROSS, main: SCROSS_MAIN, snd: SCROSS_SND, tiles_sz: 0x40_0000, tiles: SCROSS_TILES, spr_sz: 0x100_0000, spr: SCROSS_SPR, pcm: SCROSS_PCM);
m32_regions!(REG_SCROSSA, main: SCROSSA_MAIN, snd: SCROSS_SND, tiles_sz: 0x40_0000, tiles: SCROSS_TILES, spr_sz: 0x100_0000, spr: SCROSS_SPR, pcm: SCROSS_PCM);
m32_regions!(REG_SCROSSU, main: SCROSSU_MAIN, snd: SCROSS_SND, tiles_sz: 0x40_0000, tiles: SCROSS_TILES, spr_sz: 0x100_0000, spr: SCROSS_SPR, pcm: SCROSS_PCM);

m32_regions!(REG_TITLEF, main: TITLEF_MAIN, snd: TITLEF_SND, tiles_sz: 0x40_0000, tiles: TITLEF_TILES, spr_sz: 0x100_0000, spr: TITLEF_SPR, pcm: TITLEF_PCM);
m32_regions!(REG_TITLEFU, main: TITLEFU_MAIN, snd: TITLEF_SND, tiles_sz: 0x40_0000, tiles: TITLEF_TILES, spr_sz: 0x100_0000, spr: TITLEF_SPR, pcm: TITLEF_PCM);
m32_regions!(REG_TITLEFJ, main: TITLEFJ_MAIN, snd: TITLEF_SND, tiles_sz: 0x40_0000, tiles: TITLEF_TILES, spr_sz: 0x100_0000, spr: TITLEF_SPR, pcm: TITLEF_PCM);

m32_regions!(REG_AS1, main: AS1_MAIN, snd: AS1_SND, tiles_sz: 0x10_0000, tiles: AS1_TILES, spr_sz: 0x100, spr: &[], pcm: &[]);
m32_regions!(REG_AS1A, main: AS1A_MAIN, snd: AS1_SND, tiles_sz: 0x10_0000, tiles: AS1_TILES, spr_sz: 0x100, spr: &[], pcm: &[]);
m32_regions!(REG_AS1B, main: AS1B_MAIN, snd: AS1_SND, tiles_sz: 0x10_0000, tiles: AS1B_TILES, spr_sz: 0x40_0000, spr: AS1B_SPR, pcm: AS1B_PCM);
m32_regions!(REG_AS1C, main: AS1C_MAIN, snd: AS1C_SND, tiles_sz: 0x10_0000, tiles: AS1B_TILES, spr_sz: 0x40_0000, spr: AS1C_SPR, pcm: AS1C_PCM);

// ============================================================================
// Complete audited MAME mame0289 manifest list (24 parents + 29 clones = 53 sets)
// ============================================================================

macro_rules! s32_set {
    ($short:expr, $parent:expr, $desc:expr, $year:expr, $mfg:expr, $screen:expr, $players:expr, $buttons:expr, $ptr:expr, $analog:expr, $regs:expr) => {
        RomSetDesc {
            shortname: $short,
            parent: $parent,
            bios: None,
            description: $desc,
            year: $year,
            manufacturer: $mfg,
            driver_id: "sega_s32",
            screen: $screen,
            players: $players,
            buttons: $buttons,
            uses_pointer: $ptr,
            uses_analog: $analog,
            regions: $regs,
        }
    };
}

/// Complete audited MAME `mame0289` Sega System 32 and Multi 32 ROM set manifests
/// (24 parents and 29 clones = 53 sets).
pub static SEGA_S32_ROM_SETS: &[RomSetDesc] = &[
    // Air Rescue
    s32_set!(
        "arescue",
        None,
        "Air Rescue (World)",
        "1992",
        "Sega",
        SCREEN_S32,
        1,
        2,
        false,
        true,
        REG_ARESCUE
    ),
    s32_set!(
        "arescueu",
        Some("arescue"),
        "Air Rescue (US)",
        "1992",
        "Sega",
        SCREEN_S32,
        1,
        2,
        false,
        true,
        REG_ARESCUEU
    ),
    s32_set!(
        "arescuej",
        Some("arescue"),
        "Air Rescue (Japan)",
        "1992",
        "Sega",
        SCREEN_S32,
        1,
        2,
        false,
        true,
        REG_ARESCUEJ
    ),
    // Alien 3: The Gun
    s32_set!(
        "alien3",
        None,
        "Alien3: The Gun (World)",
        "1993",
        "Sega",
        SCREEN_S32,
        2,
        2,
        true,
        true,
        REG_ALIEN3
    ),
    s32_set!(
        "alien3u",
        Some("alien3"),
        "Alien3: The Gun (US, Rev A)",
        "1993",
        "Sega",
        SCREEN_S32,
        2,
        2,
        true,
        true,
        REG_ALIEN3U
    ),
    s32_set!(
        "alien3j",
        Some("alien3"),
        "Alien3: The Gun (Japan)",
        "1993",
        "Sega",
        SCREEN_S32,
        2,
        2,
        true,
        true,
        REG_ALIEN3J
    ),
    // Arabian Fight
    s32_set!(
        "arabfgt",
        None,
        "Arabian Fight (World)",
        "1991",
        "Sega",
        SCREEN_S32,
        4,
        3,
        false,
        false,
        REG_ARABFGT
    ),
    s32_set!(
        "arabfgtu",
        Some("arabfgt"),
        "Arabian Fight (US)",
        "1991",
        "Sega",
        SCREEN_S32,
        4,
        3,
        false,
        false,
        REG_ARABFGTU
    ),
    s32_set!(
        "arabfgtj",
        Some("arabfgt"),
        "Arabian Fight (Japan)",
        "1991",
        "Sega",
        SCREEN_S32,
        4,
        3,
        false,
        false,
        REG_ARABFGTJ
    ),
    // Burning Rival
    s32_set!(
        "brival",
        None,
        "Burning Rival (World)",
        "1992",
        "Sega",
        SCREEN_S32,
        2,
        6,
        false,
        false,
        REG_BRIVAL
    ),
    s32_set!(
        "brivalj",
        Some("brival"),
        "Burning Rival (Japan)",
        "1992",
        "Sega",
        SCREEN_S32,
        2,
        6,
        false,
        false,
        REG_BRIVALJ
    ),
    // Dark Edge
    s32_set!(
        "darkedge",
        None,
        "Dark Edge (World)",
        "1992",
        "Sega",
        SCREEN_S32,
        2,
        5,
        false,
        false,
        REG_DARKEDGE
    ),
    s32_set!(
        "darkedgej",
        Some("darkedge"),
        "Dark Edge (Japan)",
        "1992",
        "Sega",
        SCREEN_S32,
        2,
        5,
        false,
        false,
        REG_DARKEDGEJ
    ),
    // Dragon Ball Z: V.R. V.S.
    s32_set!(
        "dbzvrvs",
        None,
        "Dragon Ball Z: V.R. V.S. (Japan, Rev A)",
        "1994",
        "Sega / Banpresto",
        SCREEN_S32,
        2,
        3,
        false,
        false,
        REG_DBZVRVS
    ),
    // F1 Exhaust Note
    s32_set!(
        "f1en",
        None,
        "F1 Exhaust Note (World, Rev A)",
        "1991",
        "Sega",
        SCREEN_S32,
        1,
        2,
        false,
        true,
        REG_F1EN
    ),
    s32_set!(
        "f1enu",
        Some("f1en"),
        "F1 Exhaust Note (US, Rev A)",
        "1991",
        "Sega",
        SCREEN_S32,
        1,
        2,
        false,
        true,
        REG_F1ENU
    ),
    s32_set!(
        "f1enj",
        Some("f1en"),
        "F1 Exhaust Note (Japan, Rev A)",
        "1991",
        "Sega",
        SCREEN_S32,
        1,
        2,
        false,
        true,
        REG_F1ENJ
    ),
    // F1 Super Lap
    s32_set!(
        "f1lap",
        None,
        "F1 Super Lap (World)",
        "1993",
        "Sega",
        SCREEN_S32,
        1,
        3,
        false,
        true,
        REG_F1LAP
    ),
    s32_set!(
        "f1lapt",
        Some("f1lap"),
        "F1 Super Lap (World, Unprotected)",
        "1993",
        "Sega",
        SCREEN_S32,
        1,
        3,
        false,
        true,
        REG_F1LAPT
    ),
    s32_set!(
        "f1lapj",
        Some("f1lap"),
        "F1 Super Lap (Japan)",
        "1993",
        "Sega",
        SCREEN_S32,
        1,
        3,
        false,
        true,
        REG_F1LAPJ
    ),
    // Golden Axe: The Revenge of Death Adder
    s32_set!(
        "ga2",
        None,
        "Golden Axe: The Revenge of Death Adder (World, Rev B)",
        "1992",
        "Sega",
        SCREEN_S32,
        4,
        3,
        false,
        false,
        REG_GA2
    ),
    s32_set!(
        "ga2u",
        Some("ga2"),
        "Golden Axe: The Revenge of Death Adder (US, Rev A)",
        "1992",
        "Sega",
        SCREEN_S32,
        4,
        3,
        false,
        false,
        REG_GA2U
    ),
    s32_set!(
        "ga2j",
        Some("ga2"),
        "Golden Axe: The Revenge of Death Adder (Japan)",
        "1992",
        "Sega",
        SCREEN_S32,
        4,
        3,
        false,
        false,
        REG_GA2J
    ),
    // Holosseum
    s32_set!(
        "holo",
        None,
        "Holosseum (US, Rev A)",
        "1992",
        "Sega",
        SCREEN_S32_HOLO,
        2,
        2,
        false,
        false,
        REG_HOLO
    ),
    // Jurassic Park
    s32_set!(
        "jpark",
        None,
        "Jurassic Park (World, Rev A)",
        "1993",
        "Sega",
        SCREEN_S32,
        2,
        1,
        true,
        true,
        REG_JPARK
    ),
    s32_set!(
        "jparkj",
        Some("jpark"),
        "Jurassic Park (Japan, Rev A, Deluxe)",
        "1993",
        "Sega",
        SCREEN_S32,
        2,
        1,
        true,
        true,
        REG_JPARKJ
    ),
    s32_set!(
        "jparkja",
        Some("jpark"),
        "Jurassic Park (Japan, Deluxe)",
        "1993",
        "Sega",
        SCREEN_S32,
        2,
        1,
        true,
        true,
        REG_JPARKJA
    ),
    s32_set!(
        "jparkjc",
        Some("jpark"),
        "Jurassic Park (Japan, Rev A, Conversion)",
        "1993",
        "Sega",
        SCREEN_S32,
        2,
        1,
        true,
        true,
        REG_JPARKJC
    ),
    // Soreike Kokology
    s32_set!(
        "kokoroj",
        None,
        "Soreike Kokology (Rev A)",
        "1992",
        "Sega",
        SCREEN_S32,
        4,
        4,
        false,
        false,
        REG_KOKOROJ
    ),
    s32_set!(
        "kokoroja",
        Some("kokoroj"),
        "Soreike Kokology",
        "1992",
        "Sega",
        SCREEN_S32,
        4,
        4,
        false,
        false,
        REG_KOKOROJA
    ),
    s32_set!(
        "kokoroj2",
        None,
        "Soreike Kokology Vol. 2 - Kokoro no Tanteikyoku",
        "1993",
        "Sega",
        SCREEN_S32,
        4,
        4,
        false,
        false,
        REG_KOKOROJ2
    ),
    // Rad Mobile
    s32_set!(
        "radm",
        None,
        "Rad Mobile (World)",
        "1990",
        "Sega",
        SCREEN_S32,
        1,
        2,
        false,
        true,
        REG_RADM
    ),
    s32_set!(
        "radmu",
        Some("radm"),
        "Rad Mobile (US)",
        "1990",
        "Sega",
        SCREEN_S32,
        1,
        2,
        false,
        true,
        REG_RADMU
    ),
    // Rad Rally
    s32_set!(
        "radr",
        None,
        "Rad Rally (World)",
        "1991",
        "Sega",
        SCREEN_S32,
        1,
        1,
        false,
        true,
        REG_RADR
    ),
    s32_set!(
        "radru",
        Some("radr"),
        "Rad Rally (US)",
        "1991",
        "Sega",
        SCREEN_S32,
        1,
        1,
        false,
        true,
        REG_RADRU
    ),
    s32_set!(
        "radrj",
        Some("radr"),
        "Rad Rally (Japan)",
        "1991",
        "Sega",
        SCREEN_S32,
        1,
        1,
        false,
        true,
        REG_RADRJ
    ),
    // Slip Stream
    s32_set!(
        "slipstrm",
        None,
        "Slip Stream (Brazil 950515)",
        "1995",
        "Capcom",
        SCREEN_S32,
        1,
        1,
        false,
        true,
        REG_SLIPSTRM
    ),
    s32_set!(
        "slipstrmh",
        Some("slipstrm"),
        "Slip Stream (Hispanic 950515)",
        "1995",
        "Capcom",
        SCREEN_S32,
        1,
        1,
        false,
        true,
        REG_SLIPSTRMH
    ),
    // SegaSonic The Hedgehog
    s32_set!(
        "sonic",
        None,
        "SegaSonic The Hedgehog (Japan, rev. C)",
        "1992",
        "Sega",
        SCREEN_S32,
        3,
        1,
        true,
        true,
        REG_SONIC
    ),
    s32_set!(
        "sonicp",
        Some("sonic"),
        "SegaSonic The Hedgehog (Japan, prototype)",
        "1992",
        "Sega",
        SCREEN_S32,
        3,
        1,
        true,
        true,
        REG_SONICP
    ),
    // Spider-Man: The Videogame
    s32_set!(
        "spidman",
        None,
        "Spider-Man: The Videogame (World)",
        "1991",
        "Sega",
        SCREEN_S32,
        4,
        3,
        false,
        false,
        REG_SPIDMAN
    ),
    s32_set!(
        "spidmanu",
        Some("spidman"),
        "Spider-Man: The Videogame (US, Rev A)",
        "1991",
        "Sega",
        SCREEN_S32,
        4,
        3,
        false,
        false,
        REG_SPIDMANU
    ),
    s32_set!(
        "spidmanj",
        Some("spidman"),
        "Spider-Man: The Videogame (Japan)",
        "1991",
        "Sega",
        SCREEN_S32,
        4,
        3,
        false,
        false,
        REG_SPIDMANJ
    ),
    // Super Visual Football / Soccer / J.League 1994
    s32_set!(
        "svf",
        None,
        "Super Visual Football: European Sega Cup (Rev A)",
        "1994",
        "Sega",
        SCREEN_S32,
        2,
        3,
        false,
        false,
        REG_SVF
    ),
    s32_set!(
        "svfo",
        Some("svf"),
        "Super Visual Football: European Sega Cup",
        "1994",
        "Sega",
        SCREEN_S32,
        2,
        3,
        false,
        false,
        REG_SVFO
    ),
    s32_set!(
        "svs",
        Some("svf"),
        "Super Visual Soccer: Sega Cup (US, Rev A)",
        "1994",
        "Sega",
        SCREEN_S32,
        2,
        3,
        false,
        false,
        REG_SVS
    ),
    s32_set!(
        "jleague",
        Some("svf"),
        "The J.League 1994 (Japan, Rev A)",
        "1994",
        "Sega",
        SCREEN_S32,
        2,
        3,
        false,
        false,
        REG_JLEAGUE
    ),
    s32_set!(
        "jleagueo",
        Some("svf"),
        "The J.League 1994 (Japan)",
        "1994",
        "Sega",
        SCREEN_S32,
        2,
        3,
        false,
        false,
        REG_JLEAGUEO
    ),
    // Multi 32: Hard Dunk
    s32_set!(
        "harddunk",
        None,
        "Hard Dunk (World)",
        "1994",
        "Sega",
        SCREEN_S32,
        4,
        4,
        false,
        false,
        REG_HARDDUNK
    ),
    s32_set!(
        "harddunkj",
        Some("harddunk"),
        "Hard Dunk (Japan)",
        "1994",
        "Sega",
        SCREEN_S32,
        4,
        4,
        false,
        false,
        REG_HARDDUNKJ
    ),
    // Multi 32: OutRunners
    s32_set!(
        "orunners",
        None,
        "OutRunners (World)",
        "1992",
        "Sega",
        SCREEN_S32,
        2,
        4,
        false,
        true,
        REG_ORUNNERS
    ),
    s32_set!(
        "orunnersu",
        Some("orunners"),
        "OutRunners (US)",
        "1992",
        "Sega",
        SCREEN_S32,
        2,
        4,
        false,
        true,
        REG_ORUNNERSU
    ),
    s32_set!(
        "orunnersj",
        Some("orunners"),
        "OutRunners (Japan)",
        "1992",
        "Sega",
        SCREEN_S32,
        2,
        4,
        false,
        true,
        REG_ORUNNERSJ
    ),
    // Multi 32: Stadium Cross
    s32_set!(
        "scross",
        None,
        "Stadium Cross (World)",
        "1992",
        "Sega",
        SCREEN_S32,
        2,
        3,
        false,
        true,
        REG_SCROSS
    ),
    s32_set!(
        "scrossa",
        Some("scross"),
        "Stadium Cross (World, linkable)",
        "1992",
        "Sega",
        SCREEN_S32,
        2,
        3,
        false,
        true,
        REG_SCROSSA
    ),
    s32_set!(
        "scrossu",
        Some("scross"),
        "Stadium Cross (US)",
        "1992",
        "Sega",
        SCREEN_S32,
        2,
        3,
        false,
        true,
        REG_SCROSSU
    ),
    // Multi 32: Title Fight
    s32_set!(
        "titlef",
        None,
        "Title Fight (World)",
        "1992",
        "Sega",
        SCREEN_S32,
        2,
        4,
        false,
        false,
        REG_TITLEF
    ),
    s32_set!(
        "titlefu",
        Some("titlef"),
        "Title Fight (US)",
        "1992",
        "Sega",
        SCREEN_S32,
        2,
        4,
        false,
        false,
        REG_TITLEFU
    ),
    s32_set!(
        "titlefj",
        Some("titlef"),
        "Title Fight (Japan)",
        "1992",
        "Sega",
        SCREEN_S32,
        2,
        4,
        false,
        false,
        REG_TITLEFJ
    ),
    // Multi 32: AS-1 Controller
    s32_set!(
        "as1",
        None,
        "AS-1 Controller (set 1)",
        "1993",
        "Sega",
        SCREEN_S32,
        2,
        3,
        false,
        false,
        REG_AS1
    ),
    s32_set!(
        "as1a",
        Some("as1"),
        "AS-1 Controller (set 2)",
        "1993",
        "Sega",
        SCREEN_S32,
        2,
        3,
        false,
        false,
        REG_AS1A
    ),
    s32_set!(
        "as1b",
        Some("as1"),
        "AS-1 Controller (set 3)",
        "1993",
        "Sega",
        SCREEN_S32,
        2,
        3,
        false,
        false,
        REG_AS1B
    ),
    s32_set!(
        "as1c",
        Some("as1"),
        "AS-1 Controller (set 4)",
        "1993",
        "Sega",
        SCREEN_S32,
        2,
        3,
        false,
        false,
        REG_AS1C
    ),
];
