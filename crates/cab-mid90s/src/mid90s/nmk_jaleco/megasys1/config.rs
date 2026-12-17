//! Per-game hardware configuration, DIP defaults, and board variant tables
//! for all 55 Jaleco MegaSystem 1 parent and clone sets.
//!
//! Derived from audited MAME `mame0289` (`src/mame/jaleco/megasys1.cpp`, BSD-3-Clause).
#![forbid(unsafe_code)]

use crate::{Difficulty, DriverConfig};

use super::gatearray::GateArrayKind;

/// Primary MegaSystem 1 PCB architecture family.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SystemKind {
    /// System Z (`lomakai`, `makaiden`): 68000 (6 MHz) + Z80 (3 MHz) + YM2203, 2 scroll layers.
    SystemZ,
    /// System A (`p47`, `astyanax`, `rodland`, `stdragon`, `soldam`, etc.): 68000 (6 MHz) + 68000 (7 MHz) + YM2151 + 2x OKI6295.
    SystemA,
    /// System B (`avspirit`, `edf`, `hayaosi1`, `monkelf`, `edfbl`): 68000 (8 MHz) + 68000 (7 MHz) + YM2151 + 2x OKI6295.
    SystemB,
    /// System C (`64street`, `bigstrik`, `chimerab`, `cybattlr`): 68000 (12 MHz) + 68000 (7 MHz) + YM2151 + 2x OKI6295 + sprite bank.
    SystemC,
    /// System D (`peekaboo`, `peekaboou`): 68000 (8 MHz) + banked OKI6295 (2 MHz), 2 scroll layers, RGBx555 palette.
    SystemD,
}

/// Sound subsystem variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SoundKind {
    /// System Z: Z80 (3 MHz) + YM2203 (1.5 MHz).
    Z80Ym2203,
    /// Standard System A/B/C: 68000 (7 MHz) + YM2151 (3.5 MHz) + 2x OKI6295 (4 MHz).
    M68kYm2151DualOki4M,
    /// System B `hayaosi1`: 68000 (7 MHz) + YM2151 (3.5 MHz) + 2x OKI6295 (2 MHz).
    M68kYm2151DualOki2M,
    /// System A `kickoffb`: 68000 (7 MHz) + YM2203 (3.5 MHz) + 1x OKI6295 (4 MHz).
    M68kYm2203SingleOki,
    /// System A `p47bl`: 68000 (7.2 MHz) + YM2203 (3.6 MHz) + extra Z80 (3.6 MHz) + 2x MSM5205.
    P47Bootleg,
    /// System D `peekaboo`: no sound CPU; main 68000 directly drives banked OKI6295 (2 MHz).
    DirectOkiBanked,
    /// System B `edfbl`: bootleg without working sound wiring (`MACHINE_NO_SOUND`).
    None,
}

/// Input / MCU interface variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum IoKind {
    /// Direct 16-bit memory-mapped inputs at `0x080000..=0x080007` (System Z and A).
    DirectA,
    /// Toshiba TMP91640 TLCS-90 IO MCU at `0x0E0000` (System B) or `0x0D8000` (System C).
    IoMcu,
    /// Simulated IO MCU for `hayaosi1` (System B).
    IoSimHayaosi1,
    /// Simulated IO MCU for `chimeraba` (System C).
    IoSimChimeraba,
    /// Direct bootleg inputs at `0x0E0002..=0x0E000B` for `edfbl`.
    DirectEdfbl,
    /// Direct bootleg inputs at `0x0E0002..=0x0E000B` + scroll quirk for `monkelf`.
    DirectMonkelf,
    /// System D (`peekaboo`) direct SYSTEM/DSW + `0x100000` custom I/O & OKI banking.
    SystemDPeekaboo,
}

/// Scanline IRQ timing profile for the main 68000 CPU.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum IrqKind {
    /// System A / Z default: line 16 -> IPL 3, line 96 -> IPL 1, line 240 -> IPL 2.
    Base,
    /// `kazan` / `iganinju` / `iganinjub`: line 240 -> IPL 2 only when `ram[0] != 0`.
    Iganinju,
    /// System B / C without IOMCU: line 16 -> IPL 2, line 96 -> IPL 1, line 240 -> IPL 4.
    Bc,
    /// System B / C with IOMCU: line 16 -> MCU INT1 high, line 96 -> IPL 1, line 240 -> IPL 4 + MCU INT1 low.
    BcIoMcu,
    /// System B bootlegs (`edfbl`, `monkelf`): line 0 -> IPL 2, line 128 -> IPL 1, line 240 -> IPL 4.
    Bbl,
    /// System D (`peekaboo`): VBlank (line 240) -> IPL 2.
    SystemD,
}

/// Optional GFX ROM unmangling routine.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GfxUnmangle {
    /// Standard unscrambled tile/sprite ROMs.
    None,
    /// `rodland`, `rodlanda`, `rodlandj`, `rodlandjb` (`scroll1` + `sprites`).
    Rodland,
    /// `jitsupro` (`scroll1` + `sprites`).
    Jitsupro,
    /// `stdragona`, `stdragonb` (`scroll1` + `sprites`).
    Stdragona,
}

/// Optional bootleg main CPU ROM patch/decryption.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RomPatch {
    /// No patch.
    None,
    /// `lordofkbp` daughter-card odd-byte decryption.
    Lordofkbp,
    /// `monkelf` ROM trap NOP + bootleg priority PROM conversion.
    Monkelf,
}

/// Input / DIP switch profile matching MAME `INPUT_PORTS_START`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum InputProfile {
    /// `lomakai`, `makaiden`
    Lomakai,
    /// `p47` and clones
    P47,
    /// `kickoff`, `kickoffb`
    Kickoff,
    /// `tshingen`, `tshingena` (3 buttons)
    Tshingen,
    /// `kazan`, `iganinju`, `iganinjub`
    Kazan,
    /// `astyanax` and clones (3 buttons)
    Astyanax,
    /// `hachoo` and clones
    Hachoo,
    /// `jitsupro` (3 buttons)
    Jitsupro,
    /// `plusalph`
    Plusalph,
    /// `stdragon` and clones
    Stdragon,
    /// `rodland` and clones
    Rodland,
    /// `phantasm`
    Phantasm,
    /// `edfp`
    Edfp,
    /// `inyourfa` (3 buttons)
    Inyourfa,
    /// `soldam`, `soldamj`
    Soldam,
    /// `avspirit`, `monkelf`
    Avspirit,
    /// `edf` and clones
    Edf,
    /// `hayaosi1` (3-player quiz buttons)
    Hayaosi1,
    /// `64street` and clones
    Street64,
    /// `bigstrik` (3 buttons)
    Bigstrik,
    /// `chimerab`, `chimeraba`
    Chimerab,
    /// `cybattlr`
    Cybattlr,
    /// `peekaboo`, `peekaboou`
    Peekaboo,
}

/// Complete hardware configuration for one MegaSystem 1 ROM set.
#[derive(Clone, Copy, Debug)]
pub struct GameConfig {
    /// Shortname matching `RomSetDesc::shortname`.
    pub shortname: &'static str,
    /// Primary PCB variant.
    pub system: SystemKind,
    /// Sound subsystem variant.
    pub sound: SoundKind,
    /// Gate array decryption and overlay variant.
    pub gatearray: GateArrayKind,
    /// Input / MCU wiring variant.
    pub io: IoKind,
    /// Scanline IRQ timing profile.
    pub irq: IrqKind,
    /// Optional GFX ROM unmangling.
    pub gfx_unmangle: GfxUnmangle,
    /// Optional main ROM / PROM patch.
    pub rom_patch: RomPatch,
    /// Input and DIP switch profile.
    pub input: InputProfile,
    /// Scroll layer 1 8x8 tile code multiplier (`4` for `soldam`/`soldamj`, `1` for all others).
    pub scroll1_8x8_factor: u32,
    /// Whether OKI status reads return `0` (`true` for all except `hachoo*`).
    pub ignore_oki_status: bool,
    /// Main 68000 clock override (`0` uses system default: 6/8/12 MHz).
    pub main_clock_hz: u64,
}

impl GameConfig {
    /// Effective main 68000 CPU clock in Hz.
    #[must_use]
    pub const fn effective_main_clock(&self) -> u64 {
        if self.main_clock_hz != 0 {
            return self.main_clock_hz;
        }
        match self.system {
            SystemKind::SystemZ | SystemKind::SystemA => 6_000_000,
            SystemKind::SystemB | SystemKind::SystemD => 8_000_000,
            SystemKind::SystemC => 12_000_000,
        }
    }

    /// Total scanlines per video frame: the `set_raw` totals of MAME `megasys1.cpp`, and its
    /// `set_size(32*8, 32*8)` where it gives a refresh rate instead.
    #[must_use]
    pub const fn total_scanlines(&self) -> u32 {
        match self.system {
            SystemKind::SystemB | SystemKind::SystemC => {
                if matches!(self.io, IoKind::DirectEdfbl) {
                    256
                } else {
                    278
                }
            }
            SystemKind::SystemA => 263,
            SystemKind::SystemZ | SystemKind::SystemD => 256,
        }
    }

    /// Exact frame refresh rate in Hz.
    #[must_use]
    pub const fn refresh_hz(&self) -> f64 {
        match self.system {
            SystemKind::SystemZ | SystemKind::SystemD => 56.18,
            SystemKind::SystemA => 6_000_000.0 / (406.0 * 263.0),
            SystemKind::SystemB | SystemKind::SystemC => {
                if matches!(self.io, IoKind::DirectEdfbl) {
                    56.18
                } else {
                    6_000_000.0 / (384.0 * 278.0)
                }
            }
        }
    }

    /// Computes `(dsw1, dsw2)` DIP switch bytes (or `(dsw_lo, dsw_hi)` for 16-bit DSW boards)
    /// applying MAME defaults, `DriverConfig::free_play`, `DriverConfig::difficulty`,
    /// `service_active`, and explicit DIP overrides.
    #[must_use]
    pub fn evaluate_dips(&self, config: &DriverConfig, service_active: bool) -> (u8, u8) {
        if config.dip_a != 0 || config.dip_b != 0 {
            return (config.dip_a, config.dip_b);
        }

        // Default active-low DIP settings directly matching MAME INPUT_PORTS_START.
        let (mut lo, mut hi) = match self.input {
            // 16-bit DSW games: lo = bits 0..7, hi = bits 8..15
            InputProfile::Lomakai => (0xBF, 0xBF), // Demo Sounds ON (bit 14 = 0), Upright (bit 6 = 0)
            InputProfile::P47 => (0xFF, 0xFF),     // Demo Sounds ON (bit 14 = 1)
            InputProfile::Kickoff => (0xBF, 0xBF), // Joystick (bit 6 = 0), Demo Sounds ON (bit 14 = 0)
            InputProfile::Tshingen => (0xDD, 0xFF), // Lives=3 (0x01), Diff=Normal (0x10), Demo ON (bit 14=1)
            InputProfile::Kazan => (0xBF, 0xBF), // Upright (bit 6 = 0), Demo Sounds ON (bit 14 = 0)
            InputProfile::Astyanax => (0xFF, 0xBF), // Demo Sounds ON (bit 14 = 0)
            InputProfile::Hachoo => (0xFF, 0xFF), // Demo Sounds ON (bit 14 = 1)
            InputProfile::Jitsupro => (0xFF, 0xBF), // Demo Sounds ON (bit 14 = 0)
            InputProfile::Plusalph => (0xBF, 0xFF), // Upright (bit 6 = 0), Demo Sounds ON (bit 14 = 1)
            InputProfile::Stdragon => (0xBF, 0xFF), // Upright (bit 6 = 0), Demo Sounds ON (bit 14 = 1)
            InputProfile::Rodland => (0xFF, 0xBF),  // Demo Sounds ON (bit 14 = 0)
            InputProfile::Phantasm => (0xFD, 0xFF), // Demo Sounds ON (bit 1 = 0)
            InputProfile::Edfp => (0xFF, 0xFF),     // Demo Sounds ON (bit 14 = 1)
            InputProfile::Inyourfa => (0xFF, 0xFF), // Demo Sounds ON (bit 14 = 1)
            InputProfile::Soldam => (0xFF, 0xFF),   // Demo Sounds ON (bit 14 = 1)
            InputProfile::Peekaboo => (0xFF, 0xFF), // Demo Sounds ON (bit 14 = 1), Paddles (bit 3 = 1)
            // Split DSW1/DSW2 games: lo = DSW1, hi = DSW2
            InputProfile::Avspirit => (0xFF, 0xFD), // DSW2 bit 1 = 0 (Demo Sounds ON)
            InputProfile::Edf => (0xFF, 0xFF),      // DSW1 bit 6 = 1 (Demo Sounds ON)
            InputProfile::Hayaosi1 => (0xFF, 0xFF), // DSW2 bit 1 = 1 (Demo Sounds ON)
            InputProfile::Street64 => (0xFF, 0xFD), // DSW2 bit 1 = 0 (Demo Sounds ON)
            InputProfile::Bigstrik => (0xFF, 0xFF), // DSW2 bit 5 = 1 (Demo Sounds ON)
            InputProfile::Chimerab => (0xBD, 0xFF), // DSW1: Demo Sounds ON (bit 1 = 0), 3 Lives (0x20)
            InputProfile::Cybattlr => (0xFF, 0xBF), // DSW2 bit 6 = 0 (Demo Sounds ON)
        };

        // Apply Free Play override.
        if config.free_play {
            match self.input {
                InputProfile::Lomakai
                | InputProfile::P47
                | InputProfile::Kickoff
                | InputProfile::Tshingen
                | InputProfile::Kazan
                | InputProfile::Hachoo
                | InputProfile::Jitsupro
                | InputProfile::Plusalph
                | InputProfile::Stdragon
                | InputProfile::Rodland
                | InputProfile::Edfp
                | InputProfile::Inyourfa
                | InputProfile::Soldam
                | InputProfile::Peekaboo => {
                    hi &= !0x07; // Coin A bits 10..8 = 0 -> Free Play
                }
                InputProfile::Phantasm => {
                    hi &= !0x0F; // Coin A bits 11..8 = 0 -> Free Play
                }
                InputProfile::Avspirit
                | InputProfile::Hayaosi1
                | InputProfile::Street64
                | InputProfile::Bigstrik => {
                    lo &= !0x0F; // DSW1 bits 3..0 = 0 -> Free Play
                }
                InputProfile::Chimerab => {
                    hi &= !0x0F; // DSW2 bits 3..0 = 0 -> Free Play
                }
                InputProfile::Edf => {
                    lo &= !0x07; // DSW1 bits 2..0 = 0 -> Free Play
                }
                InputProfile::Cybattlr => {
                    lo &= !0x40; // DSW1 bit 6 = 0 -> Free Play
                }
                InputProfile::Astyanax => {}
            }
        }

        // Apply Difficulty override when explicitly requested.
        if config.difficulty != Difficulty::Default {
            match self.input {
                InputProfile::Street64 | InputProfile::Chimerab | InputProfile::Hayaosi1 => {
                    let bits = match config.difficulty {
                        Difficulty::Easiest | Difficulty::Easy => 0x10,
                        Difficulty::Normal | Difficulty::Default => 0x18,
                        Difficulty::Hard => 0x08,
                        Difficulty::Hardest => 0x00,
                    };
                    if matches!(self.input, InputProfile::Chimerab) {
                        lo = (lo & !0x18) | bits;
                    } else {
                        hi = (hi & !0x18) | bits;
                    }
                }
                InputProfile::Avspirit | InputProfile::Phantasm => {
                    let bits = match config.difficulty {
                        Difficulty::Easiest | Difficulty::Easy => 0x08,
                        Difficulty::Normal | Difficulty::Default => 0x18,
                        Difficulty::Hard => 0x10,
                        Difficulty::Hardest => 0x00,
                    };
                    if matches!(self.input, InputProfile::Phantasm) {
                        lo = (lo & !0x18) | bits;
                    } else {
                        hi = (hi & !0x18) | bits;
                    }
                }
                InputProfile::P47 => {
                    let bits = match config.difficulty {
                        Difficulty::Easiest | Difficulty::Easy => 0x00,
                        Difficulty::Normal | Difficulty::Default => 0x30,
                        Difficulty::Hard => 0x20,
                        Difficulty::Hardest => 0x10,
                    };
                    lo = (lo & !0x30) | bits;
                }
                InputProfile::Rodland => {
                    let bits = match config.difficulty {
                        Difficulty::Easiest | Difficulty::Easy => 0x00,
                        Difficulty::Normal | Difficulty::Default => 0x60,
                        Difficulty::Hard => 0x20,
                        Difficulty::Hardest => 0x40,
                    };
                    lo = (lo & !0x60) | bits;
                }
                InputProfile::Astyanax => {
                    let bit = match config.difficulty {
                        Difficulty::Hard | Difficulty::Hardest => 0x00,
                        _ => 0x20,
                    };
                    lo = (lo & !0x20) | bit;
                }
                _ => {}
            }
        }

        // Apply cabinet Test / Service DIP switch when requested.
        if service_active {
            match self.input {
                InputProfile::Astyanax
                | InputProfile::Rodland
                | InputProfile::Soldam
                | InputProfile::Edfp => hi &= !0x80,
                InputProfile::Phantasm => lo &= !0x80,
                InputProfile::Street64 | InputProfile::Avspirit | InputProfile::Bigstrik => {
                    hi &= !0x80;
                }
                InputProfile::Chimerab | InputProfile::Cybattlr | InputProfile::Edf => {
                    lo &= !0x80;
                }
                InputProfile::Peekaboo => lo &= !0x04,
                _ => {}
            }
        }

        (lo, hi)
    }
}

macro_rules! cfg {
    (
        $name:literal, $sys:ident, $snd:ident, $ga:ident, $io:ident, $irq:ident,
        $gfx:ident, $patch:ident, $inp:ident, $s1f:expr, $igoki:expr, $clk:expr
    ) => {
        GameConfig {
            shortname: $name,
            system: SystemKind::$sys,
            sound: SoundKind::$snd,
            gatearray: GateArrayKind::$ga,
            io: IoKind::$io,
            irq: IrqKind::$irq,
            gfx_unmangle: GfxUnmangle::$gfx,
            rom_patch: RomPatch::$patch,
            input: InputProfile::$inp,
            scroll1_8x8_factor: $s1f,
            ignore_oki_status: $igoki,
            main_clock_hz: $clk,
        }
    };
}

/// Complete configuration table covering all 55 MegaSystem 1 parent and clone sets.
pub static GAME_CONFIGS: &[GameConfig] = &[
    // Type Z
    cfg!("lomakai", SystemZ, Z80Ym2203, None, DirectA, Base, None, None, Lomakai, 1, true, 0),
    cfg!("makaiden", SystemZ, Z80Ym2203, None, DirectA, Base, None, None, Lomakai, 1, true, 0),
    // Type A
    cfg!("p47", SystemA, M68kYm2151DualOki4M, None, DirectA, Base, None, None, P47, 1, true, 0),
    cfg!("p47a", SystemA, M68kYm2151DualOki4M, None, DirectA, Base, None, None, P47, 1, true, 0),
    cfg!("p47j", SystemA, M68kYm2151DualOki4M, None, DirectA, Base, None, None, P47, 1, true, 0),
    cfg!("p47je", SystemA, M68kYm2151DualOki4M, None, DirectA, Base, None, None, P47, 1, true, 0),
    cfg!("p47bl", SystemA, P47Bootleg, None, DirectA, Base, None, None, P47, 1, true, 0),
    cfg!(
        "kickoff",
        SystemA,
        M68kYm2151DualOki4M,
        None,
        DirectA,
        Base,
        None,
        None,
        Kickoff,
        1,
        true,
        0
    ),
    cfg!(
        "kickoffb",
        SystemA,
        M68kYm2203SingleOki,
        None,
        DirectA,
        Base,
        None,
        None,
        Kickoff,
        1,
        true,
        0
    ),
    cfg!(
        "tshingen",
        SystemA,
        M68kYm2151DualOki4M,
        D65006,
        DirectA,
        Base,
        None,
        None,
        Tshingen,
        1,
        true,
        0
    ),
    cfg!(
        "tshingena",
        SystemA,
        M68kYm2151DualOki4M,
        D65006,
        DirectA,
        Base,
        None,
        None,
        Tshingen,
        1,
        true,
        0
    ),
    cfg!(
        "kazan",
        SystemA,
        M68kYm2151DualOki4M,
        D65006,
        DirectA,
        Iganinju,
        None,
        None,
        Kazan,
        1,
        true,
        0
    ),
    cfg!(
        "iganinju",
        SystemA,
        M68kYm2151DualOki4M,
        D65006,
        DirectA,
        Iganinju,
        None,
        None,
        Kazan,
        1,
        true,
        0
    ),
    cfg!(
        "iganinjub",
        SystemA,
        M68kYm2151DualOki4M,
        None,
        DirectA,
        Iganinju,
        None,
        None,
        Kazan,
        1,
        true,
        0
    ),
    cfg!(
        "astyanax",
        SystemA,
        M68kYm2151DualOki4M,
        Gs88000,
        DirectA,
        Base,
        None,
        None,
        Astyanax,
        1,
        true,
        0
    ),
    cfg!(
        "astyanaxa",
        SystemA,
        M68kYm2151DualOki4M,
        Gs88000,
        DirectA,
        Base,
        None,
        None,
        Astyanax,
        1,
        true,
        0
    ),
    cfg!(
        "lordofk",
        SystemA,
        M68kYm2151DualOki4M,
        Gs88000,
        DirectA,
        Base,
        None,
        None,
        Astyanax,
        1,
        true,
        0
    ),
    cfg!(
        "lordofkb",
        SystemA,
        M68kYm2151DualOki4M,
        None,
        DirectA,
        Base,
        None,
        None,
        Astyanax,
        1,
        true,
        0
    ),
    cfg!(
        "lordofkbp",
        SystemA,
        M68kYm2151DualOki4M,
        None,
        DirectA,
        Base,
        None,
        Lordofkbp,
        Astyanax,
        1,
        true,
        0
    ),
    cfg!(
        "hachoo",
        SystemA,
        M68kYm2151DualOki4M,
        Gs88000,
        DirectA,
        Base,
        None,
        None,
        Hachoo,
        1,
        false,
        0
    ),
    cfg!(
        "hachooa",
        SystemA,
        M68kYm2151DualOki4M,
        Gs88000,
        DirectA,
        Base,
        None,
        None,
        Hachoo,
        1,
        false,
        0
    ),
    cfg!(
        "hachooj",
        SystemA,
        M68kYm2151DualOki4M,
        Gs88000,
        DirectA,
        Base,
        None,
        None,
        Hachoo,
        1,
        false,
        0
    ),
    cfg!(
        "jitsupro",
        SystemA,
        M68kYm2151DualOki4M,
        Gs88000,
        DirectA,
        Base,
        Jitsupro,
        None,
        Jitsupro,
        1,
        true,
        0
    ),
    cfg!(
        "plusalph",
        SystemA,
        M68kYm2151DualOki4M,
        Gs88000,
        DirectA,
        Base,
        None,
        None,
        Plusalph,
        1,
        true,
        0
    ),
    cfg!(
        "stdragon",
        SystemA,
        M68kYm2151DualOki4M,
        D65006,
        DirectA,
        Base,
        None,
        None,
        Stdragon,
        1,
        true,
        0
    ),
    cfg!(
        "stdragona",
        SystemA,
        M68kYm2151DualOki4M,
        D65006,
        DirectA,
        Base,
        Stdragona,
        None,
        Stdragon,
        1,
        true,
        0
    ),
    cfg!(
        "stdragonb",
        SystemA,
        M68kYm2151DualOki4M,
        None,
        DirectA,
        Base,
        Stdragona,
        None,
        Stdragon,
        1,
        true,
        0
    ),
    cfg!(
        "rodland",
        SystemA,
        M68kYm2151DualOki4M,
        UnkArray,
        DirectA,
        Base,
        Rodland,
        None,
        Rodland,
        1,
        true,
        0
    ),
    cfg!(
        "rodlanda",
        SystemA,
        M68kYm2151DualOki4M,
        Gs88000,
        DirectA,
        Base,
        Rodland,
        None,
        Rodland,
        1,
        true,
        0
    ),
    cfg!(
        "rodlandj",
        SystemA,
        M68kYm2151DualOki4M,
        Gs88000,
        DirectA,
        Base,
        Rodland,
        None,
        Rodland,
        1,
        true,
        0
    ),
    cfg!(
        "rittam",
        SystemA,
        M68kYm2151DualOki4M,
        Gs88000,
        DirectA,
        Base,
        None,
        None,
        Rodland,
        1,
        true,
        0
    ),
    cfg!(
        "rodlandjb",
        SystemA,
        M68kYm2151DualOki4M,
        None,
        DirectA,
        Base,
        Rodland,
        None,
        Rodland,
        1,
        true,
        0
    ),
    cfg!(
        "rodlandjb2",
        SystemA,
        M68kYm2151DualOki4M,
        None,
        DirectA,
        Base,
        None,
        None,
        Rodland,
        1,
        true,
        0
    ),
    cfg!(
        "phantasm",
        SystemA,
        M68kYm2151DualOki4M,
        D65006,
        DirectA,
        Base,
        None,
        None,
        Phantasm,
        1,
        true,
        0
    ),
    cfg!("edfp", SystemA, M68kYm2151DualOki4M, D65006, DirectA, Base, None, None, Edfp, 1, true, 0),
    cfg!(
        "inyourfa",
        SystemA,
        M68kYm2151DualOki4M,
        D65006,
        DirectA,
        Base,
        None,
        None,
        Inyourfa,
        1,
        true,
        0
    ),
    cfg!(
        "soldam",
        SystemA,
        M68kYm2151DualOki4M,
        D65006,
        DirectA,
        Base,
        None,
        None,
        Soldam,
        4,
        true,
        0
    ),
    cfg!(
        "soldamj",
        SystemA,
        M68kYm2151DualOki4M,
        Gs88000,
        DirectA,
        Base,
        None,
        None,
        Soldam,
        4,
        true,
        0
    ),
    // Type B
    cfg!(
        "avspirit",
        SystemB,
        M68kYm2151DualOki4M,
        None,
        IoMcu,
        BcIoMcu,
        None,
        None,
        Avspirit,
        1,
        true,
        0
    ),
    cfg!(
        "monkelf",
        SystemB,
        M68kYm2151DualOki4M,
        None,
        DirectMonkelf,
        Bbl,
        None,
        Monkelf,
        Avspirit,
        1,
        true,
        0
    ),
    cfg!("edf", SystemB, M68kYm2151DualOki4M, None, IoMcu, BcIoMcu, None, None, Edf, 1, true, 0),
    cfg!("edfa", SystemB, M68kYm2151DualOki4M, None, IoMcu, BcIoMcu, None, None, Edf, 1, true, 0),
    cfg!("edfb", SystemB, M68kYm2151DualOki4M, None, IoMcu, BcIoMcu, None, None, Edf, 1, true, 0),
    cfg!("edfu", SystemB, M68kYm2151DualOki4M, None, IoMcu, BcIoMcu, None, None, Edf, 1, true, 0),
    cfg!("edfbl", SystemB, None, None, DirectEdfbl, Bbl, None, None, Edf, 1, true, 6_000_000),
    cfg!(
        "hayaosi1",
        SystemB,
        M68kYm2151DualOki2M,
        None,
        IoSimHayaosi1,
        Bc,
        None,
        None,
        Hayaosi1,
        1,
        true,
        0
    ),
    // Type C
    cfg!(
        "64street",
        SystemC,
        M68kYm2151DualOki4M,
        None,
        IoMcu,
        BcIoMcu,
        None,
        None,
        Street64,
        1,
        true,
        0
    ),
    cfg!(
        "64streetj",
        SystemC,
        M68kYm2151DualOki4M,
        None,
        IoMcu,
        BcIoMcu,
        None,
        None,
        Street64,
        1,
        true,
        0
    ),
    cfg!(
        "64streetja",
        SystemC,
        M68kYm2151DualOki4M,
        None,
        IoMcu,
        BcIoMcu,
        None,
        None,
        Street64,
        1,
        true,
        0
    ),
    cfg!(
        "bigstrik",
        SystemC,
        M68kYm2151DualOki4M,
        None,
        IoMcu,
        BcIoMcu,
        None,
        None,
        Bigstrik,
        1,
        true,
        0
    ),
    cfg!(
        "chimerab",
        SystemC,
        M68kYm2151DualOki4M,
        None,
        IoMcu,
        BcIoMcu,
        None,
        None,
        Chimerab,
        1,
        true,
        0
    ),
    cfg!(
        "chimeraba",
        SystemC,
        M68kYm2151DualOki4M,
        None,
        IoSimChimeraba,
        Bc,
        None,
        None,
        Chimerab,
        1,
        true,
        0
    ),
    cfg!(
        "cybattlr",
        SystemC,
        M68kYm2151DualOki4M,
        None,
        IoMcu,
        BcIoMcu,
        None,
        None,
        Cybattlr,
        1,
        true,
        0
    ),
    // Type D
    cfg!(
        "peekaboo",
        SystemD,
        DirectOkiBanked,
        None,
        SystemDPeekaboo,
        SystemD,
        None,
        None,
        Peekaboo,
        1,
        true,
        0
    ),
    cfg!(
        "peekaboou",
        SystemD,
        DirectOkiBanked,
        None,
        SystemDPeekaboo,
        SystemD,
        None,
        None,
        Peekaboo,
        1,
        true,
        0
    ),
];

/// Looks up the static [`GameConfig`] for a MegaSystem 1 shortname.
#[must_use]
pub fn find_game_config(shortname: &str) -> Option<&'static GameConfig> {
    GAME_CONFIGS.iter().find(|c| c.shortname.eq_ignore_ascii_case(shortname))
}
