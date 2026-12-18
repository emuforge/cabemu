//! Namco System NB-1 / NB-2 (`namconb1`) arcade board driver.
//!
//! Hardware architecture:
//! - Main CPU: Motorola MC68EC020 @ `24.192 MHz` (`48.384 MHz / 2`, 24-bit external bus)
//! - Sound / I/O MCU: Mitsubishi M37702 (`C75`) @ `16.128 MHz` (`48.384 MHz / 3`), running
//!   the optional internal 16 KiB ROM when present OR a clean-room built-in C75 shared-RAM
//!   input/sync HLE fallback so zero external `namcoc75.zip` archive is required
//! - Audio: Namco C352 32-channel stereo PCM synthesizer (`48.384 MHz / 2 / 288 = 84 kHz`)
//! - Video: Shared Namco C116 palette/clipping/POSIRQ + Namco C123 6-layer tilemaps +
//!   Namco C355 zooming sprites + Namco C169 dual-layer ROZ (NB-2: `outfxies`, `machbrkr`)
//!   (`288x224 @ 59.6591 Hz`)
//! - Storage: Parallel 28C16 (2 KiB) EEPROM
//! - Controls: Standard 2P/4P arcade inputs plus Point Blank / Gun Bullet light gun with
//!   both pointer/mouse and modern gamepad analog-stick/D-pad aiming
//!
//! Hardware details derived from audited MAME `mame0289` (`BSD-3-Clause`):
//! - `src/mame/namco/namconb1.cpp`
//! - `src/mame/namco/namcomcu.cpp`
//! - `src/mame/namco/namco_c116.cpp`, `namco_c123tmap.cpp`, `namco_c169roz.cpp`
//! - `src/mame/shared/namco_c355spr.cpp`

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_m37710::{Bus as M377Bus, IrqSource, M37710, Variant as M377Variant};
use forge_m68020::{Bus as M68020Bus, Cpu as M68020Cpu, Model as M68020Model};
use forge_namco_c352::NamcoC352;
use forge_state::{StateIo, Stateful};

use super::c116::{C116_BLACK_PEN, ClipRect, NamcoC116};
use super::c123::NamcoC123;
use super::c169::NamcoC169;
use super::c355::NamcoC355;
use super::namconb1_roms::REFRESH_HZ;
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame, frame};

/// Board driver identifier for Namco System NB-1 / NB-2.
pub const DRIVER_ID: &str = "namconb1";

const SCREEN_W: usize = 288;
const SCREEN_H: usize = 224;
const SCREEN_PIXELS: usize = SCREEN_W * SCREEN_H;
const TOTAL_SCANLINES: usize = 264;

const MASTER_CLOCK_HZ: u64 = 48_384_000;
const MAIN_CLOCK_HZ: u64 = MASTER_CLOCK_HZ / 2; // 24,192,000 Hz
const MAIN_CYCLES_PER_FRAME: u64 = 405_504; // exact: 4 * 384 * 264
const MCU_CYCLES_PER_FRAME: u64 = 270_336; // exact: 270,336 (16.128 MHz)
const C352_CLOCK_HZ: u32 = (MASTER_CLOCK_HZ / 2) as u32;
const C352_DIVIDER: u32 = 288; // 84,000 Hz native

/// Per-game NB-1 / NB-2 hardware profile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Nb1GameType {
    /// Nebulas Ray (`C366`).
    Nebulray,
    /// Point Blank / Gun Bullet (`C386` + dual light guns).
    Gunbulet,
    /// Great Sluggers '93 / '94 US (`C359`).
    Gslgr94u,
    /// Great Sluggers '94 Japan (`C370`-family).
    Gslgr94j,
    /// Super World Stadium '95 (`C393`).
    Sws95,
    /// Super World Stadium '96 (`C426`).
    Sws96,
    /// Super World Stadium '97 (`C434`).
    Sws97,
    /// J-League Soccer V-Shoot (`C368`).
    Vshoot,
    /// NB-2: The Outfoxies (`C390`, mangled tile/ROZ addressing).
    Outfxies,
    /// NB-2: The Outfoxies Japan alt GFX (Mach Breakers GFX banking).
    OutfxiesAltGfx,
    /// NB-2: Mach Breakers.
    Machbrkr,
}

impl Nb1GameType {
    /// Resolves hardware profile from a ROM set shortname.
    #[must_use]
    pub fn from_shortname(name: &str) -> Self {
        match name {
            "nebulray" | "nebulrayj" | "nebulrayp" => Self::Nebulray,
            "ptblank" | "ptblanka" | "gunbuletj" | "gunbuletw" => Self::Gunbulet,
            "gslugrsj" | "gslgr94u" => Self::Gslgr94u,
            "gslgr94j" | "gslgr94ua" => Self::Gslgr94j,
            "sws95" => Self::Sws95,
            "sws96" => Self::Sws96,
            "sws97" => Self::Sws97,
            "vshoot" => Self::Vshoot,
            "outfxies" | "outfxiesj" | "outfxiesa" => Self::Outfxies,
            "outfxiesja" => Self::OutfxiesAltGfx,
            "machbrkr" | "machbrkrj" => Self::Machbrkr,
            _ => Self::Nebulray,
        }
    }

    /// Returns `true` for NB-2 boards (`outfxies`, `machbrkr`).
    #[must_use]
    pub const fn is_nb2(self) -> bool {
        matches!(self, Self::Outfxies | Self::OutfxiesAltGfx | Self::Machbrkr)
    }

    /// Returns `true` when the board uses Mach Breakers GFX bank/scrambling rules.
    #[must_use]
    pub const fn uses_machbrkr_gfx(self) -> bool {
        matches!(self, Self::Machbrkr | Self::OutfxiesAltGfx)
    }
}

/// Evaluates NB-1 / NB-2 per-game KeyCus 32-bit read at long `offset` (`0..8`).
#[must_use]
pub fn read_nb1_keycus(game: Nb1GameType, offset: usize, rng: &mut u32, count: &mut u16) -> u32 {
    let next_rand = |s: &mut u32| -> u16 {
        let mut x = if *s == 0 { 0xCAFE_BABE } else { *s };
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        *s = x;
        (x & 0xFFFF) as u16
    };
    let old = *count;
    loop {
        *count = next_rand(rng);
        if *count != old {
            break;
        }
    }

    match game {
        Nb1GameType::Gunbulet | Nb1GameType::Machbrkr => 0,
        Nb1GameType::Sws95 => match offset {
            0 => 0x0189,
            1 => u32::from(*count) << 16,
            _ => 0,
        },
        Nb1GameType::Sws96 => match offset {
            0 => 0x01AA << 16,
            4 => u32::from(*count) << 16,
            _ => 0,
        },
        Nb1GameType::Sws97 => match offset {
            2 => 0x01B2 << 16,
            5 => u32::from(*count) << 16,
            _ => 0,
        },
        Nb1GameType::Gslgr94u => match offset {
            0 => 0x0167,
            1 => u32::from(*count) << 16,
            _ => 0,
        },
        Nb1GameType::Gslgr94j => match offset {
            1 => 0,
            3 => (0x0171 << 16) | u32::from(*count),
            _ => 0,
        },
        Nb1GameType::Nebulray => match offset {
            1 => 0x016E,
            3 => u32::from(*count),
            _ => 0,
        },
        Nb1GameType::Vshoot => match offset {
            2 => u32::from(*count) << 16,
            3 => 0x0170 << 16,
            _ => 0,
        },
        Nb1GameType::Outfxies | Nb1GameType::OutfxiesAltGfx => match offset {
            0 => 0x0186,
            1 => u32::from(*count) << 16,
            _ => 0,
        },
    }
}

/// Outfoxies tilemap index bit-swap (`bitswap<16>(code, 15..9, 6, 7, 8, 5..0)`).
#[inline]
#[must_use]
pub const fn outfxies_tile_swap(code: u16) -> usize {
    let hi = code & 0xFE00;
    let b8 = (code >> 6) & 1;
    let b7 = (code >> 7) & 1;
    let b6 = (code >> 8) & 1;
    let lo = code & 0x003F;
    (hi | (b8 << 8) | (b7 << 7) | (b6 << 6) | lo) as usize
}

/// Outfoxies ROZ tile index bit-swap (`bitswap<19>(m, 18..7, 4, 5, 6, 3..0)`).
#[inline]
#[must_use]
pub const fn outfxies_roz_swap(mangle: usize) -> usize {
    let hi = mangle & 0x7FF80;
    let b6 = (mangle >> 4) & 1;
    let b5 = (mangle >> 5) & 1;
    let b4 = (mangle >> 6) & 1;
    let lo = mangle & 0x0F;
    hi | (b6 << 6) | (b5 << 5) | (b4 << 4) | lo
}

struct Nb1State {
    game: Nb1GameType,
    is_nb2: bool,
    main_rom: Vec<u8>,
    data_rom: Vec<u8>,
    c75_data_rom: Vec<u8>,
    mcu_rom: Vec<u8>,
    has_mcu_rom: bool,
    c352_rom: Vec<u8>,
    tmap_gfx: Vec<u8>,
    tmap_mask: Vec<u8>,
    spr_gfx: Vec<u8>,
    roz_gfx: Vec<u8>,
    roz_mask: Vec<u8>,
    /// 64 KiB fast RAM (`0x1C0000..=0x1CFFFF`).
    ram_1c: Vec<u8>,
    /// 32 KiB 68020/C75 shared RAM (`0x200000..=0x207FFF` on 68020, `0x004000..=0x00BFFF` on C75).
    share_ram: Vec<u16>,
    /// 992 KiB main work RAM (`0x208000..=0x2FFFFF`).
    main_ram: Vec<u8>,
    /// 2 KiB parallel 28C16 EEPROM.
    eeprom: [u8; 0x800],
    /// Sprite banking registers (16 bytes on NB-1, 8 bytes on NB-2).
    spritebank: [u8; 16],
    spritebank_delayed: [u8; 16],
    /// NB-2 tilemap bank registers (`0x940000..=0x94000F`).
    tilebank: [u8; 16],
    /// NB-2 ROZ bank registers (`0x980000..=0x98000F`).
    rozbank: [u8; 16],
    /// NB-2 auxiliary XY offset RAM (`0x640000..=0x64000F`).
    nb2_unk_xy: [u8; 16],
    /// Shared Namco video ASICs.
    c116: NamcoC116,
    c123: NamcoC123,
    c355: NamcoC355,
    c169: NamcoC169,
    /// Namco C352 32-channel PCM audio chip.
    c352: NamcoC352,
    /// Interrupt levels & pending bitmask for MC68EC020.
    vbl_irq_level: u8,
    pos_irq_level: u8,
    unk_irq_level: u8,
    irq_pending_mask: u8,
    /// C75 MCU control & ports.
    mcu_halted: bool,
    mcu_reset_req: bool,
    mcu_port6: u8,
    /// Hardware RNG and KeyCus state.
    rng_state: u32,
    key_count: u16,
    /// Active-low digital inputs (`P1`, `P2`, `P3`, `P4`, `MISC`).
    in_p1: u8,
    in_p2: u8,
    in_p3: u8,
    in_p4: u8,
    in_misc: u8,
    /// Light-gun coordinates (`0..=255`) for Point Blank / Gun Bullet (`[P1, P2]`).
    gun_x: [u8; 2],
    gun_y: [u8; 2],
    /// C75 HLE heartbeat counter when running without `c75.bin`.
    hle_tick: u16,
}

impl Nb1State {
    #[inline]
    fn next_rng_u32(&mut self) -> u32 {
        let mut x = if self.rng_state == 0 { 0x9E37_79B9 } else { self.rng_state };
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng_state = x;
        x
    }

    fn gun_read_u32(&self, offset: usize) -> u32 {
        let res: u8 = match offset {
            0 | 1 => (0x0F + (u32::from(self.gun_y[1]) * 224 / 255)) as u8,
            2 | 3 => (0x26 + (u32::from(self.gun_x[1]) * 288 / 314)) as u8,
            4 | 5 => (0x0F + (u32::from(self.gun_y[0]) * 224 / 255)) as u8,
            6 | 7 => (0x26 + (u32::from(self.gun_x[0]) * 288 / 314)) as u8,
            _ => 0,
        };
        u32::from(res) << 24
    }

    fn cpureg_write(&mut self, off: usize, data: u8) {
        if !self.is_nb2 {
            match off {
                0x01 => {
                    self.irq_pending_mask &= !(1 << (self.pos_irq_level & 7));
                    self.pos_irq_level = data & 0x0F;
                }
                0x02 => {
                    self.irq_pending_mask &= !(1 << (self.unk_irq_level & 7));
                    self.unk_irq_level = data & 0x0F;
                }
                0x04 => {
                    self.irq_pending_mask &= !(1 << (self.vbl_irq_level & 7));
                    self.vbl_irq_level = data & 0x0F;
                }
                0x06 => self.irq_pending_mask &= !(1 << (self.pos_irq_level & 7)),
                0x07 => self.irq_pending_mask &= !(1 << (self.unk_irq_level & 7)),
                0x09 => self.irq_pending_mask &= !(1 << (self.vbl_irq_level & 7)),
                0x18 => {
                    if (data & 1) != 0 {
                        self.mcu_halted = false;
                        self.mcu_reset_req = true;
                    } else {
                        self.mcu_halted = true;
                    }
                }
                _ => {}
            }
        } else {
            match off {
                0x00 => {
                    self.irq_pending_mask &= !(1 << (self.vbl_irq_level & 7));
                    self.vbl_irq_level = data & 0x0F;
                }
                0x01 => {
                    self.irq_pending_mask &= !(1 << (self.unk_irq_level & 7));
                    self.unk_irq_level = data & 0x0F;
                }
                0x02 => {
                    self.irq_pending_mask &= !(1 << (self.pos_irq_level & 7));
                    self.pos_irq_level = data & 0x0F;
                }
                0x04 => self.irq_pending_mask &= !(1 << (self.vbl_irq_level & 7)),
                0x05 => self.irq_pending_mask &= !(1 << (self.unk_irq_level & 7)),
                0x06 => self.irq_pending_mask &= !(1 << (self.pos_irq_level & 7)),
                0x16 => {
                    if (data & 1) != 0 {
                        self.mcu_halted = false;
                        self.mcu_reset_req = true;
                    } else {
                        self.mcu_halted = true;
                    }
                }
                _ => {}
            }
        }
    }

    /// Clean-room C75 HLE per-frame sync & I/O update when `c75.bin` is absent.
    fn hle_c75_service(&mut self) {
        self.hle_tick = self.hle_tick.wrapping_add(1);
        // Toggle C75 alive/sync bit at shareram byte offset 0x6000 (`word 0x3000`).
        self.share_ram[0x3000] = (self.share_ram[0x3000] & !0x0080) | ((self.hle_tick & 1) << 7);
        // Mirror active-high player/coin inputs into C75 shared I/O block.
        self.share_ram[0x3001] = (u16::from(!self.in_p1) << 8) | u16::from(!self.in_p2);
        self.share_ram[0x3002] = (u16::from(!self.in_p3) << 8) | u16::from(!self.in_p4);
        self.share_ram[0x3003] = u16::from(!self.in_misc);
    }

    #[inline]
    fn read_u8_main(&mut self, addr: u32) -> u8 {
        let a = addr & 0x00FF_FFFF;
        // Fast-first ROM and RAM paths
        if a < 0x100000 {
            return self.main_rom.get(a as usize).copied().unwrap_or(0);
        }
        if (0x208000..0x300000).contains(&a) {
            return self.main_ram[(a - 0x208000) as usize];
        }
        if (0x1C0000..0x1D0000).contains(&a) {
            return self.ram_1c[(a - 0x1C0000) as usize];
        }
        if (0x200000..0x208000).contains(&a) {
            let off = (a - 0x200000) as usize;
            let w = self.share_ram[off >> 1];
            return if (off & 1) == 0 { (w >> 8) as u8 } else { w as u8 };
        }
        if (0x1E4000..0x1E4004).contains(&a) {
            let v = self.next_rng_u32();
            return (v >> ((3 - (a & 3)) * 8)) as u8;
        }
        if !self.is_nb2 {
            // NB-1 map
            if self.game == Nb1GameType::Gunbulet && (0x100000..0x100020).contains(&a) {
                let v = self.gun_read_u32(((a - 0x100000) >> 2) as usize);
                return (v >> ((3 - (a & 3)) * 8)) as u8;
            }
            if (0x400000..0x400020).contains(&a) {
                return 0xFF;
            }
            if (0x580000..0x580800).contains(&a) {
                return self.eeprom[(a - 0x580000) as usize];
            }
            if (0x600000..0x620000).contains(&a) {
                let w = self.c355.read_ram_u16(((a - 0x600000) >> 1) as usize);
                return if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 };
            }
            if (0x620000..0x620008).contains(&a) {
                let w = self.c355.read_position_u16(((a - 0x620000) >> 1) as usize);
                return if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 };
            }
            if (0x640000..0x650000).contains(&a) {
                return self.c123.read_vram_u8((a - 0x640000) as usize);
            }
            if (0x660000..0x660040).contains(&a) {
                return self.c123.read_control_u8((a - 0x660000) as usize);
            }
            if (0x680000..0x680010).contains(&a) {
                return self.spritebank[(a - 0x680000) as usize];
            }
            if (0x6E0000..0x6E0020).contains(&a) {
                let v = read_nb1_keycus(
                    self.game,
                    ((a - 0x6E0000) >> 2) as usize,
                    &mut self.rng_state,
                    &mut self.key_count,
                );
                return (v >> ((3 - (a & 3)) * 8)) as u8;
            }
            if (0x700000..0x708000).contains(&a) {
                return self.c116.read((a - 0x700000) as usize);
            }
            0
        } else {
            // NB-2 map
            if (0x400000..0x500000).contains(&a) {
                return self.data_rom.get((a - 0x400000) as usize).copied().unwrap_or(0);
            }
            if (0x600000..0x620000).contains(&a) {
                let w = self.c355.read_ram_u16(((a - 0x600000) >> 1) as usize);
                return if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 };
            }
            if (0x620000..0x620008).contains(&a) {
                let w = self.c355.read_position_u16(((a - 0x620000) >> 1) as usize);
                return if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 };
            }
            if (0x640000..0x640010).contains(&a) {
                return self.nb2_unk_xy[(a - 0x640000) as usize];
            }
            if (0x680000..0x690000).contains(&a) {
                return self.c123.read_vram_u8((a - 0x680000) as usize);
            }
            if (0x6C0000..0x6C0040).contains(&a) {
                return self.c123.read_control_u8((a - 0x6C0000) as usize);
            }
            if (0x700000..0x720000).contains(&a) {
                let w = self.c169.read_vram_u16(((a - 0x700000) >> 1) as usize);
                return if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 };
            }
            if (0x740000..0x740020).contains(&a) {
                let w = self.c169.read_control_u16(((a - 0x740000) >> 1) as usize);
                return if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 };
            }
            if (0x800000..0x808000).contains(&a) {
                return self.c116.read((a - 0x800000) as usize);
            }
            if (0x900008..0x900010).contains(&a) {
                return self.spritebank[(a - 0x900008) as usize];
            }
            if (0x940000..0x940010).contains(&a) {
                return self.tilebank[(a - 0x940000) as usize];
            }
            if (0x980000..0x980010).contains(&a) {
                return self.rozbank[(a - 0x980000) as usize];
            }
            if (0xA00000..0xA00800).contains(&a) {
                return self.eeprom[(a - 0xA00000) as usize];
            }
            if (0xC00000..0xC00020).contains(&a) {
                let v = read_nb1_keycus(
                    self.game,
                    ((a - 0xC00000) >> 2) as usize,
                    &mut self.rng_state,
                    &mut self.key_count,
                );
                return (v >> ((3 - (a & 3)) * 8)) as u8;
            }
            if (0xF00000..0xF00020).contains(&a) {
                return 0xFF;
            }
            0
        }
    }

    #[inline]
    fn write_u8_main(&mut self, addr: u32, val: u8) {
        let a = addr & 0x00FF_FFFF;
        if (0x208000..0x300000).contains(&a) {
            self.main_ram[(a - 0x208000) as usize] = val;
            return;
        }
        if (0x1C0000..0x1D0000).contains(&a) {
            self.ram_1c[(a - 0x1C0000) as usize] = val;
            return;
        }
        if (0x200000..0x208000).contains(&a) {
            let off = (a - 0x200000) as usize;
            let idx = off >> 1;
            if (off & 1) == 0 {
                self.share_ram[idx] = (self.share_ram[idx] & 0x00FF) | (u16::from(val) << 8);
            } else {
                self.share_ram[idx] = (self.share_ram[idx] & 0xFF00) | u16::from(val);
            }
            return;
        }
        let (w_data, w_mask) =
            if (a & 1) == 0 { (u16::from(val) << 8, 0xFF00) } else { (u16::from(val), 0x00FF) };

        if !self.is_nb2 {
            if (0x400000..0x400020).contains(&a) {
                self.cpureg_write((a - 0x400000) as usize, val);
            } else if (0x580000..0x580800).contains(&a) {
                self.eeprom[(a - 0x580000) as usize] = val;
            } else if (0x600000..0x620000).contains(&a) {
                self.c355.write_ram_u16(((a - 0x600000) >> 1) as usize, w_data, w_mask);
            } else if (0x620000..0x620008).contains(&a) {
                self.c355.write_position_u16(((a - 0x620000) >> 1) as usize, w_data, w_mask);
            } else if (0x640000..0x650000).contains(&a) {
                self.c123.write_vram_u8((a - 0x640000) as usize, val);
            } else if (0x660000..0x660040).contains(&a) {
                self.c123.write_control_u8((a - 0x660000) as usize, val);
            } else if (0x680000..0x680010).contains(&a) {
                self.spritebank[(a - 0x680000) as usize] = val;
            } else if (0x700000..0x708000).contains(&a) {
                self.c116.write((a - 0x700000) as usize, val);
            }
        } else if (0x600000..0x620000).contains(&a) {
            self.c355.write_ram_u16(((a - 0x600000) >> 1) as usize, w_data, w_mask);
        } else if (0x620000..0x620008).contains(&a) {
            self.c355.write_position_u16(((a - 0x620000) >> 1) as usize, w_data, w_mask);
        } else if (0x640000..0x640010).contains(&a) {
            self.nb2_unk_xy[(a - 0x640000) as usize] = val;
        } else if (0x680000..0x690000).contains(&a) {
            self.c123.write_vram_u8((a - 0x680000) as usize, val);
        } else if (0x6C0000..0x6C0040).contains(&a) {
            self.c123.write_control_u8((a - 0x6C0000) as usize, val);
        } else if (0x700000..0x720000).contains(&a) {
            self.c169.write_vram_u16(((a - 0x700000) >> 1) as usize, w_data, w_mask);
        } else if (0x740000..0x740020).contains(&a) {
            self.c169.write_control_u16(((a - 0x740000) >> 1) as usize, w_data, w_mask);
        } else if (0x800000..0x808000).contains(&a) {
            self.c116.write((a - 0x800000) as usize, val);
        } else if (0x900008..0x900010).contains(&a) {
            self.spritebank[(a - 0x900008) as usize] = val;
        } else if (0x940000..0x940010).contains(&a) {
            self.tilebank[(a - 0x940000) as usize] = val;
        } else if (0x980000..0x980010).contains(&a) {
            self.rozbank[(a - 0x980000) as usize] = val;
        } else if (0xA00000..0xA00800).contains(&a) {
            self.eeprom[(a - 0xA00000) as usize] = val;
        } else if (0xF00000..0xF00020).contains(&a) {
            self.cpureg_write((a - 0xF00000) as usize, val);
        }
    }
}

struct Nb1MainBus<'a>(&'a mut Nb1State);

impl M68020Bus for Nb1MainBus<'_> {
    #[inline(always)]
    fn read_u8(&mut self, addr: u32, _at: u64) -> u8 {
        self.0.read_u8_main(addr)
    }

    #[inline(always)]
    fn read_u16(&mut self, addr: u32, _at: u64) -> u16 {
        let a = addr & 0x00FF_FFFF;
        if (a & 1) == 0 {
            if a < 0x100000 {
                let i = a as usize;
                if i + 1 < self.0.main_rom.len() {
                    return u16::from_be_bytes([self.0.main_rom[i], self.0.main_rom[i + 1]]);
                }
            } else if (0x208000..0x300000).contains(&a) {
                let i = (a - 0x208000) as usize;
                return u16::from_be_bytes([self.0.main_ram[i], self.0.main_ram[i + 1]]);
            } else if (0x1C0000..0x1D0000).contains(&a) {
                let i = (a - 0x1C0000) as usize;
                return u16::from_be_bytes([self.0.ram_1c[i], self.0.ram_1c[i + 1]]);
            } else if (0x200000..0x208000).contains(&a) {
                return self.0.share_ram[((a - 0x200000) >> 1) as usize];
            }
        }
        let hi = self.0.read_u8_main(a);
        let lo = self.0.read_u8_main(a.wrapping_add(1));
        u16::from_be_bytes([hi, lo])
    }

    #[inline(always)]
    fn read_u32(&mut self, addr: u32, at: u64) -> u32 {
        let a = addr & 0x00FF_FFFF;
        if (a & 3) == 0 {
            if a < 0x100000 {
                let i = a as usize;
                if i + 3 < self.0.main_rom.len() {
                    return u32::from_be_bytes([
                        self.0.main_rom[i],
                        self.0.main_rom[i + 1],
                        self.0.main_rom[i + 2],
                        self.0.main_rom[i + 3],
                    ]);
                }
            } else if (0x208000..0x300000).contains(&a) {
                let i = (a - 0x208000) as usize;
                return u32::from_be_bytes([
                    self.0.main_ram[i],
                    self.0.main_ram[i + 1],
                    self.0.main_ram[i + 2],
                    self.0.main_ram[i + 3],
                ]);
            } else if (0x1C0000..0x1D0000).contains(&a) {
                let i = (a - 0x1C0000) as usize;
                return u32::from_be_bytes([
                    self.0.ram_1c[i],
                    self.0.ram_1c[i + 1],
                    self.0.ram_1c[i + 2],
                    self.0.ram_1c[i + 3],
                ]);
            } else if (!self.0.is_nb2 && (0x6E0000..0x6E0020).contains(&a))
                || (self.0.is_nb2 && (0xC00000..0xC00020).contains(&a))
            {
                let off = ((a & 0x1F) >> 2) as usize;
                return read_nb1_keycus(
                    self.0.game,
                    off,
                    &mut self.0.rng_state,
                    &mut self.0.key_count,
                );
            } else if !self.0.is_nb2
                && self.0.game == Nb1GameType::Gunbulet
                && (0x100000..0x100020).contains(&a)
            {
                return self.0.gun_read_u32(((a - 0x100000) >> 2) as usize);
            } else if a == 0x1E4000 {
                return self.0.next_rng_u32();
            }
        }
        let hi = self.read_u16(a, at);
        let lo = self.read_u16(a.wrapping_add(2), at);
        (u32::from(hi) << 16) | u32::from(lo)
    }

    #[inline(always)]
    fn write_u8(&mut self, addr: u32, val: u8, _at: u64) {
        self.0.write_u8_main(addr, val);
    }

    #[inline(always)]
    fn write_u16(&mut self, addr: u32, val: u16, _at: u64) {
        let a = addr & 0x00FF_FFFF;
        if (a & 1) == 0 {
            if (0x208000..0x300000).contains(&a) {
                let i = (a - 0x208000) as usize;
                let [hi, lo] = val.to_be_bytes();
                self.0.main_ram[i] = hi;
                self.0.main_ram[i + 1] = lo;
                return;
            }
            if (0x1C0000..0x1D0000).contains(&a) {
                let i = (a - 0x1C0000) as usize;
                let [hi, lo] = val.to_be_bytes();
                self.0.ram_1c[i] = hi;
                self.0.ram_1c[i + 1] = lo;
                return;
            }
            if (0x200000..0x208000).contains(&a) {
                self.0.share_ram[((a - 0x200000) >> 1) as usize] = val;
                return;
            }
            if (0x600000..0x620000).contains(&a) {
                self.0.c355.write_ram_u16(((a - 0x600000) >> 1) as usize, val, 0xFFFF);
                return;
            }
        }
        self.0.write_u8_main(a, (val >> 8) as u8);
        self.0.write_u8_main(a.wrapping_add(1), val as u8);
    }

    #[inline(always)]
    fn write_u32(&mut self, addr: u32, val: u32, at: u64) {
        let a = addr & 0x00FF_FFFF;
        if (a & 3) == 0 && (0x208000..0x300000).contains(&a) {
            let i = (a - 0x208000) as usize;
            let bytes = val.to_be_bytes();
            self.0.main_ram[i..i + 4].copy_from_slice(&bytes);
            return;
        }
        self.write_u16(a, (val >> 16) as u16, at);
        self.write_u16(a.wrapping_add(2), val as u16, at);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        for lvl in (1..=7u8).rev() {
            if (self.0.irq_pending_mask & (1 << lvl)) != 0 {
                return lvl;
            }
        }
        0
    }

    fn next_interrupt(&mut self, _at: u64) -> u64 {
        if self.0.irq_pending_mask != 0 { 0 } else { u64::MAX }
    }

    fn write_may_affect_ipl(&self, addr: u32) -> bool {
        let a = addr & 0x00FF_FFFF;
        if self.0.is_nb2 {
            (0xF00000..0xF00020).contains(&a)
        } else {
            (0x400000..0x400020).contains(&a)
        }
    }
}

struct Nb1McuBus<'a>(&'a mut Nb1State);

impl M377Bus for Nb1McuBus<'_> {
    #[inline(always)]
    fn read_u8(&mut self, addr: u32) -> u8 {
        let a = addr & 0x00FF_FFFF;
        if (0x00C000..=0x00FFFF).contains(&a) {
            return self.0.mcu_rom.get((a - 0x00C000) as usize).copied().unwrap_or(0);
        }
        if (0x004000..=0x00BFFF).contains(&a) {
            let off = (a - 0x004000) as usize;
            let w = self.0.share_ram[off >> 1];
            return if (off & 1) == 0 { w as u8 } else { (w >> 8) as u8 };
        }
        if (0x200000..=0x27FFFF).contains(&a) {
            return self.0.c75_data_rom.get((a - 0x200000) as usize).copied().unwrap_or(0xFF);
        }
        if (0x002000..=0x002FFF).contains(&a) {
            // M37702 accesses C352 in little-endian 16-bit word layout (word 0x200..0x206 = byte 0x400..0x40C).
            let word = self.0.c352.read_word(((a & 0x07FF) >> 1) as u16);
            return if (a & 1) == 0 { word as u8 } else { (word >> 8) as u8 };
        }
        0
    }

    #[inline(always)]
    fn write_u8(&mut self, addr: u32, val: u8) {
        let a = addr & 0x00FF_FFFF;
        if (0x004000..=0x00BFFF).contains(&a) {
            let off = (a - 0x004000) as usize;
            let idx = off >> 1;
            if (off & 1) == 0 {
                self.0.share_ram[idx] = (self.0.share_ram[idx] & 0xFF00) | u16::from(val);
            } else {
                self.0.share_ram[idx] = (self.0.share_ram[idx] & 0x00FF) | (u16::from(val) << 8);
            }
        } else if (0x002000..=0x002FFF).contains(&a) {
            let byte_addr = (a & 0x07FF) as u16;
            // Little-endian byte to C352 16-bit register word
            let word_idx = byte_addr >> 1;
            if word_idx == 0x202 {
                self.0.c352.apply_key_events();
            } else {
                let cur = self.0.c352.read_word(word_idx);
                let updated = if (byte_addr & 1) == 0 {
                    (cur & 0xFF00) | u16::from(val)
                } else {
                    (cur & 0x00FF) | (u16::from(val) << 8)
                };
                self.0.c352.write_word(word_idx, updated);
            }
        }
    }

    fn read_port(&mut self, port: u8) -> u8 {
        match port {
            6 => self.0.mcu_port6,
            7 => match self.0.mcu_port6 & 0xF0 {
                0x00 => self.0.in_p4,
                0x20 => self.0.in_misc,
                0x40 => self.0.in_p1,
                0x60 => self.0.in_p2,
                _ => 0xFF,
            },
            _ => 0xFF,
        }
    }

    fn write_port(&mut self, port: u8, val: u8) {
        if port == 6 {
            self.0.mcu_port6 = val;
        }
    }

    fn read_adc(&mut self, channel: u8) -> u16 {
        const BIT_MAP: [u8; 8] = [6, 5, 4, 0, 1, 2, 3, 7];
        let bit = BIT_MAP[usize::from(channel & 7)];
        if ((self.0.in_p3 >> bit) & 1) != 0 { 0x03FF } else { 0x0000 }
    }
}

/// Namco System NB-1 / NB-2 arcade board driver.
pub struct NamcoNb1Driver {
    desc: &'static RomSetDesc,
    maincpu: M68020Cpu,
    mcu: M37710,
    state: Nb1State,
    pen_buf: Vec<u16>,
    pri_buf: Vec<u8>,
    rgba: Vec<u8>,
    mixer: AudioMixer,
    c352_buf: Vec<i16>,
    c352_accum: u64,
    audio_frac: f64,
    cpu_speed_pct: u32,
}

impl NamcoNb1Driver {
    /// Creates a new `namconb1` driver from a loaded ROM set.
    ///
    /// # Errors
    /// Returns an error if the main MC68EC020 program ROM is missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_rom = rom_set
            .region("maincpu")
            .ok_or_else(|| "missing maincpu ROM region".to_owned())?
            .to_vec();
        let game = Nb1GameType::from_shortname(rom_set.desc.shortname);
        let is_nb2 = game.is_nb2();

        let data_rom = rom_set.region("data").map(<[u8]>::to_vec).unwrap_or_default();
        let c75_data_rom = rom_set.region("c75data").map(<[u8]>::to_vec).unwrap_or_default();
        let mcu_rom = rom_set.region("mcu").map(<[u8]>::to_vec).unwrap_or_default();
        let has_mcu_rom = mcu_rom.len() >= 0x4000 && mcu_rom.iter().any(|&b| b != 0);
        let c352_rom = rom_set.region("c352").map(<[u8]>::to_vec).unwrap_or_default();
        let tmap_gfx = rom_set.region("c123tmap").map(<[u8]>::to_vec).unwrap_or_default();
        let tmap_mask = rom_set.region("c123tmap:mask").map(<[u8]>::to_vec).unwrap_or_default();
        let spr_gfx = rom_set.region("c355spr").map(<[u8]>::to_vec).unwrap_or_default();
        let roz_gfx = rom_set.region("c169roz").map(<[u8]>::to_vec).unwrap_or_default();
        let roz_mask = rom_set.region("c169roz:mask").map(<[u8]>::to_vec).unwrap_or_default();

        let mut eeprom = [0xFFu8; 0x800];
        if let Some(ep) = rom_set.region("eeprom") {
            let n = ep.len().min(0x800);
            if ep[..n].iter().any(|&b| b != 0xFF) {
                eeprom[..n].copy_from_slice(&ep[..n]);
            }
        }

        let state = Nb1State {
            game,
            is_nb2,
            main_rom,
            data_rom,
            c75_data_rom,
            mcu_rom,
            has_mcu_rom,
            c352_rom,
            tmap_gfx,
            tmap_mask,
            spr_gfx,
            roz_gfx,
            roz_mask,
            ram_1c: vec![0; 0x10000],
            share_ram: vec![0; 0x4000],
            main_ram: vec![0; 0xF8000],
            eeprom,
            spritebank: [0; 16],
            spritebank_delayed: [0; 16],
            tilebank: [0; 16],
            rozbank: [0; 16],
            nb2_unk_xy: [0; 16],
            c116: NamcoC116::new(),
            c123: NamcoC123::new(0x1000, 0, 0, false),
            c355: NamcoC355::new(SCREEN_W, SCREEN_H, 0, [0x26, 0x19], 2, true),
            c169: NamcoC169::new(0x10000, 0x1800),
            c352: NamcoC352::with_clock_divider(C352_CLOCK_HZ, C352_DIVIDER),
            vbl_irq_level: 0,
            pos_irq_level: 0,
            unk_irq_level: 0,
            irq_pending_mask: 0,
            mcu_halted: false,
            mcu_reset_req: false,
            mcu_port6: 0,
            rng_state: 0x2468_ACE1,
            key_count: 0,
            in_p1: 0xFF,
            in_p2: 0xFF,
            in_p3: 0xFF,
            in_p4: 0xFF,
            in_misc: 0xFF,
            gun_x: [0x80, 0x80],
            gun_y: [0x80, 0x80],
            hle_tick: 0,
        };

        let mut drv = Self {
            desc: rom_set.desc,
            maincpu: M68020Cpu::new(M68020Model::Mc68ec020),
            mcu: M37710::new(M377Variant::M37702),
            state,
            pen_buf: vec![0; SCREEN_PIXELS],
            pri_buf: vec![0; SCREEN_PIXELS],
            rgba: vec![0; SCREEN_PIXELS * 4],
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            c352_buf: Vec::with_capacity(4096),
            c352_accum: 0,
            audio_frac: 0.0,
            cpu_speed_pct: config.cpu_speed_percent.clamp(50, 200),
        };
        drv.reset();
        Ok(drv)
    }

    fn pack_joy(pad: ArcadePad, axis: [i16; 4]) -> u8 {
        let mut v = 0xFFu8;
        if pad.has(ArcadePad::RIGHT) || axis[0] > 10_000 {
            v &= !0x01;
        }
        if pad.has(ArcadePad::LEFT) || axis[0] < -10_000 {
            v &= !0x02;
        }
        if pad.has(ArcadePad::DOWN) || axis[1] < -10_000 {
            v &= !0x04;
        }
        if pad.has(ArcadePad::UP) || axis[1] > 10_000 {
            v &= !0x08;
        }
        if pad.has(ArcadePad::BTN1) {
            v &= !0x10;
        }
        if pad.has(ArcadePad::BTN2) {
            v &= !0x20;
        }
        if pad.has(ArcadePad::BTN3) {
            v &= !0x40;
        }
        if pad.has(ArcadePad::START) {
            v &= !0x80;
        }
        v
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        if self.state.game == Nb1GameType::Gunbulet {
            // Light gun: Pointer/Mouse AND Left/Right Analog Stick AND D-pad aiming (+Y = up -> screen top).
            if input.pointer.on_screen {
                self.state.gun_x[0] = (input.pointer.x.clamp(0.0, 1.0) * 255.0) as u8;
                self.state.gun_y[0] = (input.pointer.y.clamp(0.0, 1.0) * 255.0) as u8;
            } else {
                let ax = if input.axes[0][2].abs() > input.axes[0][0].abs() {
                    input.axes[0][2]
                } else {
                    input.axes[0][0]
                };
                let ay = if input.axes[0][3].abs() > input.axes[0][1].abs() {
                    input.axes[0][3]
                } else {
                    input.axes[0][1]
                };
                if ax.abs() > 2500 || ay.abs() > 2500 {
                    self.state.gun_x[0] =
                        ((i32::from(ax) + 32768) * 255 / 65535).clamp(0, 255) as u8;
                    self.state.gun_y[0] =
                        ((32767 - i32::from(ay)) * 255 / 65535).clamp(0, 255) as u8;
                } else {
                    let step = 4i32;
                    if input.pads[0].has(ArcadePad::LEFT) {
                        self.state.gun_x[0] = self.state.gun_x[0].saturating_sub(step as u8);
                    }
                    if input.pads[0].has(ArcadePad::RIGHT) {
                        self.state.gun_x[0] = self.state.gun_x[0].saturating_add(step as u8);
                    }
                    if input.pads[0].has(ArcadePad::UP) {
                        self.state.gun_y[0] = self.state.gun_y[0].saturating_sub(step as u8);
                    }
                    if input.pads[0].has(ArcadePad::DOWN) {
                        self.state.gun_y[0] = self.state.gun_y[0].saturating_add(step as u8);
                    }
                }
            }
            // P2 light gun via P2 stick/D-pad
            let ax2 = if input.axes[1][2].abs() > input.axes[1][0].abs() {
                input.axes[1][2]
            } else {
                input.axes[1][0]
            };
            let ay2 = if input.axes[1][3].abs() > input.axes[1][1].abs() {
                input.axes[1][3]
            } else {
                input.axes[1][1]
            };
            if ax2.abs() > 2500 || ay2.abs() > 2500 {
                self.state.gun_x[1] = ((i32::from(ax2) + 32768) * 255 / 65535).clamp(0, 255) as u8;
                self.state.gun_y[1] = ((32767 - i32::from(ay2)) * 255 / 65535).clamp(0, 255) as u8;
            } else {
                let step = 4u8;
                if input.pads[1].has(ArcadePad::LEFT) {
                    self.state.gun_x[1] = self.state.gun_x[1].saturating_sub(step);
                }
                if input.pads[1].has(ArcadePad::RIGHT) {
                    self.state.gun_x[1] = self.state.gun_x[1].saturating_add(step);
                }
                if input.pads[1].has(ArcadePad::UP) {
                    self.state.gun_y[1] = self.state.gun_y[1].saturating_sub(step);
                }
                if input.pads[1].has(ArcadePad::DOWN) {
                    self.state.gun_y[1] = self.state.gun_y[1].saturating_add(step);
                }
            }

            let mut p1 = 0xFFu8;
            if input.pointer.left || input.pads[0].has(ArcadePad::BTN1) || input.triggers[0][1] > 64
            {
                p1 &= !0x10;
            }
            if input.pads[0].has(ArcadePad::START) {
                p1 &= !0x80;
            }
            let mut p2 = 0xFFu8;
            if input.pads[1].has(ArcadePad::BTN1) || input.triggers[1][1] > 64 {
                p2 &= !0x10;
            }
            if input.pads[1].has(ArcadePad::START) {
                p2 &= !0x80;
            }
            self.state.in_p1 = p1;
            self.state.in_p2 = p2;
            self.state.in_p3 = 0xFF;
            self.state.in_p4 = 0xFF;
        } else {
            self.state.in_p1 = Self::pack_joy(input.pads[0], input.axes[0]);
            self.state.in_p2 = Self::pack_joy(input.pads[1], input.axes[1]);
            self.state.in_p3 = Self::pack_joy(input.pads[2], input.axes[2]);
            self.state.in_p4 = Self::pack_joy(input.pads[3], input.axes[3]);
        }

        let mut misc = 0xFFu8;
        if input.pads[3].has(ArcadePad::COIN) {
            misc &= !0x04;
        }
        if input.pads[2].has(ArcadePad::COIN) {
            misc &= !0x08;
        }
        if input.pads[1].has(ArcadePad::COIN) {
            misc &= !0x10;
        }
        if input.pads[0].has(ArcadePad::COIN) {
            misc &= !0x20;
        }
        if input.service_active || input.pads[0].has(ArcadePad::TEST) {
            misc &= !0x02;
        }
        if input.pads[0].has(ArcadePad::SERVICE) {
            misc &= !0x80;
        }
        self.state.in_misc = misc;
    }

    fn prepare_sprites(&mut self, clip: ClipRect) {
        let is_nb2 = self.state.is_nb2;
        let uses_mb = self.state.game.uses_machbrkr_gfx();
        let banks = self.state.spritebank_delayed;

        self.state.c355.prepare_frame(
            &self.state.spr_gfx,
            clip,
            |palette| Some(((palette >> 4) & 0x0F) as u8),
            |raw_code| {
                let code = usize::from(raw_code);
                if !is_nb2 {
                    let b_idx = (code >> 11) & 7;
                    let bank = u16::from_be_bytes([banks[b_idx * 2], banks[b_idx * 2 + 1]]);
                    (code & 0x7FF) | (usize::from(bank) << 11)
                } else {
                    let bank = usize::from(banks[(code >> 11) & 7] & 0x5F);
                    let swizzled = if uses_mb {
                        // bitswap<6>(bank, 6, 4, 3, 2, 1, 0)
                        ((bank & 0x40) >> 1) | (bank & 0x1F)
                    } else {
                        // Outfoxies: bitswap<6>(bank, 6, 4, 3, 1, 2, 0)
                        ((bank & 0x40) >> 1)
                            | (bank & 0x18)
                            | ((bank & 0x02) << 1)
                            | ((bank & 0x04) >> 1)
                            | (bank & 0x01)
                    };
                    (code & 0x7FF) | (swizzled << 11)
                }
            },
        );
    }

    fn render_frame(&mut self) {
        let full = ClipRect::full(SCREEN_W, SCREEN_H);
        let x_sub = if self.state.is_nb2 { 0x4B } else { 0x4A };
        let clip = self.state.c116.clip_rect(x_sub, 0x21, full);

        self.pen_buf.fill(C116_BLACK_PEN);
        self.pri_buf.fill(0);

        if !clip.is_empty() {
            if !self.state.is_nb2 {
                for pri in 0..8u8 {
                    self.state.c123.draw_priority(
                        &self.state.tmap_gfx,
                        &self.state.tmap_mask,
                        SCREEN_W,
                        clip,
                        pri,
                        pri,
                        &mut self.pen_buf,
                        &mut self.pri_buf,
                        |code| (usize::from(code), usize::from(code)),
                    );
                }
                self.state.c355.composite_s2(clip, &mut self.pen_buf, &mut self.pri_buf);
            } else {
                let uses_mb = self.state.game.uses_machbrkr_gfx();
                let tbank = self.state.tilebank;
                let rbank = self.state.rozbank;

                for pri in 0..16u8 {
                    self.state.c169.draw_priority(
                        &self.state.roz_gfx,
                        &self.state.roz_mask,
                        SCREEN_W,
                        clip,
                        pri,
                        pri,
                        &mut self.pen_buf,
                        &mut self.pri_buf,
                        |code, which| {
                            let bank =
                                usize::from(rbank[(which * 8) + usize::from((code >> 11) & 7)]);
                            let mangle = usize::from(code & 0x7FF) | (bank << 11);
                            if uses_mb {
                                (mangle, mangle)
                            } else {
                                (outfxies_roz_swap(mangle), mangle)
                            }
                        },
                    );
                    if (pri & 1) == 0 {
                        self.state.c123.draw_priority(
                            &self.state.tmap_gfx,
                            &self.state.tmap_mask,
                            SCREEN_W,
                            clip,
                            pri >> 1,
                            pri,
                            &mut self.pen_buf,
                            &mut self.pri_buf,
                            |code| {
                                if uses_mb {
                                    let b = usize::from(tbank[usize::from(code >> 13) + 8]);
                                    let m = usize::from(code & 0x1FFF) | (b << 13);
                                    (m, m)
                                } else {
                                    (outfxies_tile_swap(code), usize::from(code))
                                }
                            },
                        );
                    }
                }
                self.state.c355.composite_s2(clip, &mut self.pen_buf, &mut self.pri_buf);
            }
        }

        self.state.c116.resolve_rgba(&self.pen_buf, &mut self.rgba);
    }
}

impl ArcadeDriver for NamcoNb1Driver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        let board = if self.state.is_nb2 { "Namco NB-2" } else { "Namco NB-1" };
        let mcu_str = if self.state.has_mcu_rom { "C75 (M37702)" } else { "C75 HLE" };
        format!("{board}: MC68EC020 @ 24.19 MHz + {mcu_str} + C352 PCM")
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);

        let frame_main = (MAIN_CYCLES_PER_FRAME * u64::from(self.cpu_speed_pct)) / 100;
        let line_main = (frame_main / (TOTAL_SCANLINES as u64)).max(1);
        let line_mcu = (MCU_CYCLES_PER_FRAME / (TOTAL_SCANLINES as u64)).max(1) as u32;
        let (_, f_end) = frame::bounds(self.maincpu.cycles(), frame_main.max(1));

        for scanline in 0..TOTAL_SCANLINES {
            let target = if scanline + 1 == TOTAL_SCANLINES {
                f_end
            } else {
                self.maincpu.cycles().saturating_add(line_main)
            };

            if scanline == 224 {
                // End of visible display (scanline 224): rasterize current frame BEFORE
                // VBLANK latches next-frame sprite buffers and fires the VBL IRQ (so 1-frame
                // palette flashes like Point Blank's light-gun flash display on the exact frame).
                let full = ClipRect::full(SCREEN_W, SCREEN_H);
                self.prepare_sprites(full);
                if render_video {
                    self.render_frame();
                }
                self.state.c355.copy_buffer_on_vblank();
                self.state.spritebank_delayed = self.state.spritebank;

                if self.state.vbl_irq_level != 0 {
                    self.state.irq_pending_mask |= 1 << (self.state.vbl_irq_level & 7);
                    self.maincpu.invalidate_irq_cache();
                }
                if self.state.has_mcu_rom {
                    self.mcu.assert_irq(IrqSource::Int0);
                } else {
                    self.state.hle_c75_service();
                }
            } else if scanline == 0 && self.state.has_mcu_rom {
                self.mcu.assert_irq(IrqSource::Int2);
            }

            let pos_line = i32::from(self.state.c116.get_reg(5)) - 32;
            if pos_line == scanline as i32 && self.state.pos_irq_level != 0 {
                self.state.irq_pending_mask |= 1 << (self.state.pos_irq_level & 7);
                self.maincpu.invalidate_irq_cache();
            }

            {
                let mut bus = Nb1MainBus(&mut self.state);
                self.maincpu.run(&mut bus, target);
            }

            if self.state.has_mcu_rom {
                if self.state.mcu_reset_req {
                    self.state.mcu_reset_req = false;
                    let mut mbus = Nb1McuBus(&mut self.state);
                    self.mcu.reset(&mut mbus);
                }
                if !self.state.mcu_halted {
                    let mut mbus = Nb1McuBus(&mut self.state);
                    self.mcu.run(&mut mbus, line_mcu);
                }
            }
        }

        if render_audio {
            let exact_out = f64::from(self.mixer.sample_rate()) / REFRESH_HZ + self.audio_frac;
            let out_frames = exact_out as usize;
            self.audio_frac = exact_out - (out_frames as f64);

            // Generate C352 samples at native 84 kHz and band-limited resample to 44.1 kHz.
            let c352_rate = u64::from(C352_CLOCK_HZ / C352_DIVIDER);
            self.c352_accum += MAIN_CYCLES_PER_FRAME * c352_rate;
            let native_samples = (self.c352_accum / MAIN_CLOCK_HZ) as usize;
            self.c352_accum %= MAIN_CLOCK_HZ;

            self.c352_buf.clear();
            for _ in 0..native_samples {
                let (l, r) = self.state.c352.step_sample(&self.state.c352_rom);
                self.c352_buf.push(l);
                self.c352_buf.push(r);
            }

            self.mixer.begin_frame(out_frames);
            self.mixer.mix_resampled_stereo(&self.c352_buf, 256);
            self.mixer.finish_frame(false);
        }
    }

    fn reset(&mut self) {
        self.maincpu = M68020Cpu::new(M68020Model::Mc68ec020);
        self.mcu = M37710::new(M377Variant::M37702);
        self.state.ram_1c.fill(0);
        self.state.share_ram.fill(0);
        self.state.main_ram.fill(0);
        self.state.spritebank = [0; 16];
        self.state.spritebank_delayed = [0; 16];
        self.state.tilebank = [0; 16];
        self.state.rozbank = [0; 16];
        self.state.nb2_unk_xy = [0; 16];
        self.state.c116.reset();
        self.state.c123.reset();
        self.state.c355.reset();
        self.state.c169.reset();
        self.state.c352.reset();
        self.state.vbl_irq_level = 0;
        self.state.pos_irq_level = 0;
        self.state.unk_irq_level = 0;
        self.state.irq_pending_mask = 0;
        self.state.mcu_halted = false;
        self.state.mcu_reset_req = false;
        self.state.mcu_port6 = 0;
        self.state.rng_state = 0x2468_ACE1;
        self.state.key_count = 0;
        self.state.hle_tick = 0;
        self.mixer.reset();
        self.c352_accum = 0;
        self.audio_frac = 0.0;

        {
            let mut bus = Nb1MainBus(&mut self.state);
            self.maincpu.reset(&mut bus);
        }
        if self.state.has_mcu_rom {
            let mut mbus = Nb1McuBus(&mut self.state);
            self.mcu.reset(&mut mbus);
        } else {
            self.state.hle_c75_service();
        }
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SCREEN_W as u32, height: SCREEN_H as u32, rgba: &self.rgba }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.cpu_speed_pct = config.cpu_speed_percent.clamp(50, 200);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"NNB1", 1, |io, _| {
            self.maincpu.state(io);
            self.mcu.state(io);
            io.bytes(&mut self.state.ram_1c);
            for w in &mut self.state.share_ram {
                w.state(io);
            }
            io.bytes(&mut self.state.main_ram);
            io.bytes(&mut self.state.eeprom);
            io.bytes(&mut self.state.spritebank);
            io.bytes(&mut self.state.spritebank_delayed);
            io.bytes(&mut self.state.tilebank);
            io.bytes(&mut self.state.rozbank);
            io.bytes(&mut self.state.nb2_unk_xy);
            self.state.c116.state(io);
            self.state.c123.state(io);
            self.state.c355.state(io);
            self.state.c169.state(io);
            self.state.c352.state(io);
            self.state.vbl_irq_level.state(io);
            self.state.pos_irq_level.state(io);
            self.state.unk_irq_level.state(io);
            self.state.irq_pending_mask.state(io);
            self.state.mcu_halted.state(io);
            self.state.mcu_reset_req.state(io);
            self.state.mcu_port6.state(io);
            self.state.rng_state.state(io);
            self.state.key_count.state(io);
            self.state.gun_x[0].state(io);
            self.state.gun_x[1].state(io);
            self.state.gun_y[0].state(io);
            self.state.gun_y[1].state(io);
            self.state.hle_tick.state(io);
            self.c352_accum.state(io);
            let mut audio_frac_bits = self.audio_frac.to_bits();
            audio_frac_bits.state(io);
            self.audio_frac = f64::from_bits(audio_frac_bits);
            self.mixer.state(io);
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.state.eeprom)
    }

    fn load_nvram(&mut self, data: &[u8]) {
        let n = data.len().min(self.state.eeprom.len());
        self.state.eeprom[..n].copy_from_slice(&data[..n]);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.state.main_ram)
    }

    fn set_firmware_override(&mut self, bytes: Vec<u8>) {
        if bytes.len() >= 0x4000 {
            self.state.mcu_rom = bytes;
            self.state.has_mcu_rom = true;
            self.reset();
        }
    }
}
