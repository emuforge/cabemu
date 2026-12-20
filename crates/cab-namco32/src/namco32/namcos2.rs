//! Namco System 2 (`namcos2`) arcade board driver.
//!
//! Covers all six System 2 PCB graphics variants across 28 parent games and 61 total ROM sets:
//! - **Standard System 2**: *Assault*, *Burning Force*, *Cosmo Gang the Video*, *Dirt Fox*,
//!   *Dragon Saber*, *Finest Hour*, *Golly! Ghost!*, *Bubble Trouble*, *Kyuukai Douchuuki*,
//!   *Marvel Land*, *Mirai Ninja*, *Ordyne*, *Phelios*, *Rolling Thunder 2*,
//!   *Super World Stadium* ('91/'92/'93), and *Valkyrie no Densetsu*;
//! - **Final Lap Roadway**: *Final Lap 1/2/3* and *Four Trax*;
//! - **Metal Hawk Dual-ROZ**: *Metal Hawk*;
//! - **Steel Gunner C355**: *Steel Gunner 1/2*;
//! - **Suzuka C355 + Roadway**: *Suzuka 8 Hours 1/2*;
//! - **Lucky & Wild C355 + C169 ROZ + Roadway**: *Lucky & Wild*.
//!
//! Architecture:
//! - Master & Slave `forge-m68000` @ `12.288 MHz` (`49.152 MHz / 4`), coordinated by linked
//!   [`NamcoC148`] interrupt/bus controllers;
//! - Sound `forge-m6809` @ `2.048 MHz` (`49.152 MHz / 24`) with 16 KiB ROM banking;
//! - `forge-ym2151` @ `3.579545 MHz` + `forge-namco-c140` (`Variant::C140`, 24-ch PCM @ `21.333 kHz`);
//! - Clean-room built-in [`NamcoC65C68Hle`] I/O MCU HLE (zero `namcoc65`/`namcoc68` BIOS required);
//! - Shared [`NamcoC116`] palette/raster, [`NamcoC123`] 6-layer tilemap, [`NamcoC169`] ROZ,
//!   [`NamcoC355`] zoomed sprites, [`NamcoC45Road`] road generator, [`NamcoS2Sprites`],
//!   and [`NamcoS2Roz`].
//!
//! Hardware facts audited from MAME `mame0289` (`BSD-3-Clause`):
//! - `src/mame/namco/namcos2.h` / `namcos2.cpp` / `namcos2_m.cpp` / `namcos2_v.cpp`

use cab_board::drive::{self, Shifter};
use cab_board::m68k::reset as reset_m68k;
use cab_board::{ArcadeDriver, ControlHint, DriverConfig, FrameInput, VideoFrame};
use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{C140, YM2151, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_m6809::{Bus as M6809Bus, Cpu as M6809Cpu};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_namco_c140::{BankMode, LinearFormat, NamcoC140, SampleMemory, Variant as C140Variant};
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;

use super::c45::NamcoC45Road;
use super::c116::{ClipRect, NamcoC116};
use super::c123::NamcoC123;
use super::c148::{C148Event, NamcoC148};
use super::c169::NamcoC169;
use super::c355::NamcoC355;
use super::namcos2_asic::{
    NamcoC65C68Hle, NamcoC139Sci, NamcoS2Roz, NamcoS2Sprites, S2_HEIGHT, S2_WIDTH, S2InputProfile,
    S2SpriteKind,
};
use super::namcos2_roms::REFRESH_HZ;

const MAIN_OSC: f64 = 49_152_000.0;
const M68K_CYCLES_PER_LINE: u32 = 768; // 12.288 MHz / 60.6061 Hz / 264 lines
const M6809_CYCLES_PER_LINE: u32 = 128; // 2.048 MHz / 60.6061 Hz / 264 lines
/// Master and slave 68000 take turns four times a line. Kyuukai Douchuuki's slave counts frames
/// at 0x40921C right after the master releases it and the master tests that count a few
/// instructions later; with whole-line turns the order of the two flips from frame to frame and
/// its attract never sees the count it waits for.
const M68K_SLICES_PER_LINE: u32 = 4;
const TOTAL_SCANLINES: usize = 264;
const YM2151_RATE: f64 = 3_579_545.0 / 64.0;
const C140_RATE: f64 = MAIN_OSC / 384.0 / 6.0; // 21_333.333 Hz
const FRAME_PIXELS: usize = S2_WIDTH * S2_HEIGHT;

/// Graphics board variant coupled to the System 2 CPU board.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum S2BoardKind {
    /// Standard System 2: C123 + S2 Sprites + C102 S2 ROZ.
    Standard,
    /// Final Lap / Four Trax: C123 + S2 Sprites + C45 Road.
    FinalLap,
    /// Metal Hawk: C123 + Metal Hawk Sprites + C169 Dual ROZ.
    MetalHawk,
    /// Steel Gunner 1/2: C123 + C355 Sprites.
    SteelGunner,
    /// Suzuka 8 Hours 1/2: C123 + Buffered C355 Sprites + C45 Road.
    Suzuka8h,
    /// Lucky & Wild: C123 + Buffered C355 Sprites + C45 Road + C169 Dual ROZ.
    LuckyWild,
}

/// Specific System 2 game ID controlling KeyCus protection, mix balance, and quirks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum S2GameType {
    /// Assault (World/US).
    Assault,
    /// Assault (Japan).
    AssaultJp,
    /// Assault Plus (Japan).
    AssaultPlus,
    /// Burning Force.
    BurningForce,
    /// Cosmo Gang the Video.
    CosmoGang,
    /// Dirt Fox (Japan).
    DirtFoxJp,
    /// Dragon Saber.
    DragonSaber,
    /// Final Lap.
    FinalLap,
    /// Final Lap 2.
    FinalLap2,
    /// Final Lap 3.
    FinalLap3,
    /// Final Lap 3 (bootleg).
    FinalLap3Bootleg,
    /// Finest Hour.
    FinestHour,
    /// Four Trax.
    FourTrax,
    /// Golly! Ghost!.
    GollyGhost,
    /// Bubble Trouble (Golly! Ghost! 2).
    BubbleTrouble,
    /// Kyuukai Douchuuki.
    KyuukaiDouchuuki,
    /// Lucky & Wild.
    LuckyAndWild,
    /// Marvel Land.
    MarvelLand,
    /// Metal Hawk.
    MetalHawk,
    /// Mirai Ninja.
    MiraiNinja,
    /// Ordyne.
    Ordyne,
    /// Phelios.
    Phelios,
    /// Rolling Thunder 2.
    RollingThunder2,
    /// Steel Gunner.
    SteelGunner,
    /// Steel Gunner 2.
    SteelGunner2,
    /// Super World Stadium.
    SuperWStadium,
    /// Super World Stadium '92.
    SuperWStadium92,
    /// Super World Stadium '92 Gekitouban.
    SuperWStadium92T,
    /// Super World Stadium '93.
    SuperWStadium93,
    /// Suzuka 8 Hours.
    Suzuka8Hours,
    /// Suzuka 8 Hours 2.
    Suzuka8Hours2,
    /// Valkyrie no Densetsu.
    Valkyrie,
}

/// Per-game board configuration derived from the ROM set's short name.
#[derive(Clone, Copy, Debug)]
struct S2GameConfig {
    board: S2BoardKind,
    game: S2GameType,
    input: S2InputProfile,
    is_c68: bool,
    finalap2_tmap: bool,
    finallap_sprites: bool,
    update_before_posirq: bool,
    ym_gain: i32,
    c140_gain: i32,
}

fn game_config_for(short_name: &str) -> S2GameConfig {
    // Note: forge-ym2151 outputs >> 2 relative to full-scale i16, so YM2151 gain is scaled ~2.5x.
    let mut cfg = S2GameConfig {
        board: S2BoardKind::Standard,
        game: S2GameType::Assault,
        input: S2InputProfile::Standard,
        is_c68: false,
        finalap2_tmap: false,
        finallap_sprites: false,
        update_before_posirq: false,
        ym_gain: route(0.80, YM2151),
        c140_gain: route(0.75, C140),
    };

    match short_name {
        "finallap" | "finallapd" | "finallapc" | "finallapjc" | "finallapjb" => {
            cfg.board = S2BoardKind::FinalLap;
            cfg.game = S2GameType::FinalLap;
            cfg.input = S2InputProfile::FinalLap;
            cfg.finallap_sprites = true;
        }
        "finalap2" | "finalap2j" | "finalap2jb" => {
            cfg.board = S2BoardKind::FinalLap;
            cfg.game = S2GameType::FinalLap2;
            cfg.input = S2InputProfile::FinalLap;
            cfg.finalap2_tmap = true;
        }
        "finalap3" | "finalap3a" | "finalap3j" | "finalap3jc" => {
            cfg.board = S2BoardKind::FinalLap;
            cfg.game = S2GameType::FinalLap3;
            cfg.input = S2InputProfile::FinalLap;
            cfg.is_c68 = true;
            cfg.finalap2_tmap = true;
        }
        "finalap3bl" => {
            cfg.board = S2BoardKind::FinalLap;
            cfg.game = S2GameType::FinalLap3Bootleg;
            cfg.input = S2InputProfile::FinalLap;
            cfg.is_c68 = true;
            cfg.finalap2_tmap = true;
        }
        "fourtrax" | "fourtraxj" | "fourtraxa" => {
            cfg.board = S2BoardKind::FinalLap;
            cfg.game = S2GameType::FourTrax;
            cfg.input = S2InputProfile::FourTrax;
        }
        "assault" => {
            cfg.game = S2GameType::Assault;
            cfg.input = S2InputProfile::Assault;
            cfg.c140_gain = route(1.0, C140);
        }
        "assaultj" => {
            cfg.game = S2GameType::AssaultJp;
            cfg.input = S2InputProfile::Assault;
            cfg.c140_gain = route(1.0, C140);
        }
        "assaultp" => {
            cfg.game = S2GameType::AssaultPlus;
            cfg.input = S2InputProfile::Assault;
            cfg.c140_gain = route(1.0, C140);
        }
        "metlhawk" | "metlhawkj" => {
            cfg.board = S2BoardKind::MetalHawk;
            cfg.game = S2GameType::MetalHawk;
            cfg.input = S2InputProfile::MetalHawk;
            cfg.c140_gain = route(1.0, C140);
        }
        "ordyne" | "ordyneje" | "ordynej" => {
            cfg.game = S2GameType::Ordyne;
        }
        "mirninja" | "mirninjaa" => {
            cfg.game = S2GameType::MiraiNinja;
        }
        "phelios" | "pheliosj" => {
            cfg.game = S2GameType::Phelios;
            cfg.c140_gain = route(1.0, C140);
        }
        "dirtfoxj" => {
            cfg.game = S2GameType::DirtFoxJp;
            cfg.input = S2InputProfile::DirtFox;
            cfg.c140_gain = route(1.0, C140);
        }
        "valkyrie" => {
            cfg.game = S2GameType::Valkyrie;
            cfg.ym_gain = route(1.0, YM2151);
            cfg.c140_gain = route(0.45, C140);
        }
        "finehour" => {
            cfg.game = S2GameType::FinestHour;
            cfg.c140_gain = route(1.0, C140);
        }
        "burnforc" | "burnforco" => {
            cfg.game = S2GameType::BurningForce;
            cfg.update_before_posirq = true;
            cfg.ym_gain = route(1.0, YM2151);
            cfg.c140_gain = route(0.45, C140);
        }
        "marvland" | "marvlandup" => {
            cfg.game = S2GameType::MarvelLand;
        }
        "kyukaidk" | "kyukaidko" => {
            cfg.game = S2GameType::KyuukaiDouchuuki;
            cfg.input = S2InputProfile::Kyukaidk;
        }
        "dsaber" | "dsabera" | "dsaberj" => {
            cfg.game = S2GameType::DragonSaber;
            cfg.ym_gain = route(1.0, YM2151);
            cfg.c140_gain = route(0.45, C140);
        }
        "gollygho" => {
            cfg.game = S2GameType::GollyGhost;
            cfg.input = S2InputProfile::GollyGhost;
        }
        "bubbletr" | "bubbletrj" => {
            cfg.game = S2GameType::BubbleTrouble;
            cfg.input = S2InputProfile::BubbleTrouble;
        }
        "rthun2" | "rthun2j" => {
            cfg.game = S2GameType::RollingThunder2;
            cfg.ym_gain = route(1.0, YM2151);
            cfg.c140_gain = route(0.45, C140);
        }
        "sgunner" | "sgunnerj" => {
            cfg.board = S2BoardKind::SteelGunner;
            cfg.game = S2GameType::SteelGunner;
            cfg.input = S2InputProfile::SteelGunner;
        }
        "sgunner2" | "sgunner2j" => {
            cfg.board = S2BoardKind::SteelGunner;
            cfg.game = S2GameType::SteelGunner2;
            cfg.input = S2InputProfile::SteelGunner;
            cfg.is_c68 = true;
        }
        "cosmogng" | "cosmogngj" => {
            cfg.game = S2GameType::CosmoGang;
        }
        "luckywld" | "luckywldj" => {
            cfg.board = S2BoardKind::LuckyWild;
            cfg.game = S2GameType::LuckyAndWild;
            cfg.input = S2InputProfile::LuckyWild;
            cfg.is_c68 = true;
        }
        "suzuka8h" | "suzuka8hj" => {
            cfg.board = S2BoardKind::Suzuka8h;
            cfg.game = S2GameType::Suzuka8Hours;
            cfg.input = S2InputProfile::Suzuka;
            cfg.is_c68 = true;
        }
        "suzuk8h2" | "suzuk8h2j" => {
            cfg.board = S2BoardKind::Suzuka8h;
            cfg.game = S2GameType::Suzuka8Hours2;
            cfg.input = S2InputProfile::Suzuka;
            cfg.is_c68 = true;
            cfg.update_before_posirq = true;
        }
        "sws" => {
            cfg.game = S2GameType::SuperWStadium;
            cfg.is_c68 = true;
        }
        "sws92" => {
            cfg.game = S2GameType::SuperWStadium92;
            cfg.is_c68 = true;
        }
        "sws92g" => {
            cfg.game = S2GameType::SuperWStadium92T;
            cfg.is_c68 = true;
        }
        "sws93" => {
            cfg.game = S2GameType::SuperWStadium93;
            cfg.is_c68 = true;
        }
        _ => {}
    }
    cfg
}

/// Evaluates System 2 key protection reads (`namcos2_68k_key_r` in MAME 0.289 `namcos2_m.cpp`).
#[must_use]
pub fn read_s2_key(game: S2GameType, offset: usize, sendval: &mut bool, prng: &mut u32) -> u16 {
    match game {
        S2GameType::Ordyne => match offset {
            2 => return 0x1001,
            3 => return 0x0001,
            4 => return 0x0110,
            5 => return 0x0010,
            6 | 7 => return 0x00B0,
            _ => {}
        },
        S2GameType::SteelGunner | S2GameType::SteelGunner2 => {
            if offset == 4 {
                return 0x015A;
            }
        }
        S2GameType::MiraiNinja => {
            if offset == 7 {
                return 0x00B1;
            }
        }
        S2GameType::Phelios => match offset {
            0 => return 0x00F0,
            1 => return 0x0FF0,
            2 | 3 | 7 => return 0x00B2,
            4 => return 0x000F,
            5 => return 0xF00F,
            _ => {}
        },
        S2GameType::DirtFoxJp => {
            if offset == 1 {
                return 0x00B4;
            }
        }
        S2GameType::FinestHour => {
            if offset == 7 {
                return 0x00BC;
            }
        }
        S2GameType::BurningForce => {
            if offset == 1 {
                return 0x00BD;
            }
        }
        S2GameType::MarvelLand => match offset {
            0 => return 0x0010,
            1 => return 0x0110,
            4 => return 0x00BE,
            6 => return 0x1001,
            7 => return if *sendval { 0x00BE } else { 0x0001 },
            _ => {}
        },
        S2GameType::DragonSaber => {
            if offset == 2 {
                return 0x00C0;
            }
        }
        S2GameType::RollingThunder2 => match offset {
            4 | 7 => {
                if *sendval {
                    *sendval = false;
                    return 0x013F;
                }
            }
            2 => return 0,
            _ => {}
        },
        S2GameType::CosmoGang => {
            if offset == 3 {
                return 0x014A;
            }
        }
        S2GameType::SuperWStadium => {
            if offset == 4 {
                return 0x0142;
            }
        }
        S2GameType::SuperWStadium92 => {
            if offset == 3 {
                return 0x014B;
            }
        }
        S2GameType::SuperWStadium92T => {
            if offset == 3 {
                return 0x014C;
            }
        }
        S2GameType::SuperWStadium93 => {
            if offset == 3 {
                return 0x014E;
            }
        }
        S2GameType::Suzuka8Hours2 => match offset {
            3 => return 0x014D,
            2 => return 0,
            _ => {}
        },
        S2GameType::GollyGhost => match offset {
            0 | 1 => return 2,
            2 => return 0,
            4 => return 0x0143,
            _ => {}
        },
        S2GameType::BubbleTrouble => match offset {
            0 | 1 => return 2,
            2 => return 0,
            4 => return 0x0141,
            _ => {}
        },
        _ => {}
    }
    // Deterministic xorshift32 PRNG fallback (replaces MAME machine().rand()).
    let mut x = if *prng == 0 { 0xA5A5_1234 } else { *prng };
    x ^= x << 13;
    x ^= x >> 17;
    x ^= x << 5;
    *prng = x;
    (x & 0xFFFF) as u16
}

/// Evaluates Final Lap protection reads (`0x300000..0x33FFFF`).
#[must_use]
pub fn read_finallap_prot(word_offset: usize, count: &mut u32) -> u16 {
    const TABLE0: [u16; 8] = [0x0000, 0x0040, 0x0440, 0x2440, 0x2480, 0xA080, 0x8081, 0x8041];
    const TABLE1: [u16; 8] = [0x0040, 0x0060, 0x0060, 0x0860, 0x0864, 0x08E4, 0x08E5, 0x08A5];
    match word_offset {
        0 => 0x0101,
        1 => 0x3E55,
        2 => (TABLE1[(*count & 7) as usize] & 0xFF00) >> 8,
        3 => {
            let v = TABLE1[(*count & 7) as usize] & 0x00FF;
            *count = count.wrapping_add(1);
            v
        }
        0x1FFFE => TABLE0[(*count & 7) as usize] & 0xFF00,
        0x1FFFF => {
            let v = (TABLE0[(*count & 7) as usize] & 0x00FF) << 8;
            *count = count.wrapping_add(1);
            v
        }
        _ => 0,
    }
}

/// Adapter mapping `forge-namco-c140` `BankMode::System2` sample indices onto System 2's
/// 2 MiB big-endian `c140` ROM region (`voice1` at even bytes `0x000000..`, `voice2` at `0x100000..`).
struct S2C140Rom<'a>(&'a [u8]);

impl SampleMemory for S2C140Rom<'_> {
    #[inline(always)]
    fn read_byte(&self, addr: u32) -> u8 {
        if self.0.is_empty() {
            return 0;
        }
        let romsel = ((addr >> 20) & 1) as usize;
        let byte_off = (romsel << 20) | (((addr as usize) & 0x7_FFFF) << 1);
        self.0.get(byte_off).copied().unwrap_or(0)
    }
}

/// Shared memory and peripheral state accessed by Master 68000, Slave 68000, and Sound 6809.
struct S2Shared {
    cfg: S2GameConfig,
    /// Master 68000 program ROM (256 KiB).
    main_rom: Vec<u8>,
    /// Slave 68000 program ROM (256 KiB).
    slave_rom: Vec<u8>,
    /// Shared data ROM (2 MiB).
    data_rom: Vec<u8>,
    /// Sound 6809 banked program ROM (128 KiB or 256 KiB).
    audio_rom: Vec<u8>,
    /// C140 voice ROM (2 MiB big-endian 16-bit layout).
    c140_rom: Vec<u8>,
    /// Optional C45 road CLUT PROM (256 bytes).
    road_clut: Vec<u8>,
    /// C123 tilemap graphics and 1bpp mask ROMs.
    tmap_rom: Vec<u8>,
    tmap_mask: Vec<u8>,
    /// C169 ROZ graphics and 1bpp mask ROMs (Metal Hawk / Lucky & Wild).
    roz_rom: Vec<u8>,
    roz_mask: Vec<u8>,
    /// C355 sprite graphics ROM (Steel Gunner / Suzuka 8H / Lucky & Wild).
    c355_rom: Vec<u8>,

    /// Master 68000 private work RAM (64 KiB at `0x100000..0x10FFFF`).
    main_ram: Vec<u8>,
    /// Slave 68000 private work RAM (256 KiB at `0x100000..0x13FFFF`).
    slave_ram: Vec<u8>,
    /// 8 KiB battery-backed NVRAM (`0x180000..0x183FFF` low bytes).
    nvram: Vec<u8>,
    /// 2 KiB Dual-Port RAM shared by Master/Slave 68000, 6809, and C65/C68 MCU HLE.
    dpram: [u8; 0x800],
    /// 8 KiB Sound 6809 private RAM (`0x8000..0x9FFF`).
    sound_ram: [u8; 0x2000],

    /// Linked C148 interrupt controllers.
    master_intc: NamcoC148,
    slave_intc: NamcoC148,
    /// C139 Serial Interface stub.
    sci: NamcoC139Sci,
    /// Clean-room C65/C68 I/O MCU HLE.
    mcu_hle: NamcoC65C68Hle,

    /// Shared video ASICs.
    c116: NamcoC116,
    c123: NamcoC123,
    s2_sprites: Option<NamcoS2Sprites>,
    s2_roz: Option<NamcoS2Roz>,
    c169: Option<NamcoC169>,
    c355: Option<NamcoC355>,
    c45: Option<NamcoC45Road>,

    /// Audio chips.
    ym2151: Ym2151,
    c140: NamcoC140,

    /// Control registers and sub-CPU reset state.
    gfx_ctrl: u16,
    sound_bank: u8,
    sound_in_reset: bool,
    slave_in_reset: bool,
    pending_sound_reset_release: bool,
    pending_slave_reset_release: bool,
    c140_firq_pending: bool,
    c140_irq_enabled: bool,
    sendval: bool,
    finallap_prot_count: u32,
    prng: u32,
}

impl S2Shared {
    #[inline(always)]
    fn read_common_u16(&mut self, addr: u32) -> u16 {
        let a = addr & 0x00FF_FFFE;
        match a {
            0x20_0000..=0x3F_FFFF => {
                if self.cfg.game == S2GameType::FinalLap3Bootleg && a == 0x3F_FFF0 {
                    return 0x4D00;
                }
                if self.cfg.board == S2BoardKind::FinalLap && (0x30_0000..=0x33_FFFF).contains(&a) {
                    return read_finallap_prot(
                        ((a - 0x30_0000) >> 1) as usize,
                        &mut self.finallap_prot_count,
                    );
                }
                let off = (a - 0x20_0000) as usize;
                if off + 1 < self.data_rom.len() {
                    u16::from_be_bytes([self.data_rom[off], self.data_rom[off + 1]])
                } else {
                    0xFFFF
                }
            }
            0x40_0000..=0x41_FFFF => self.c123.read_vram_u16(((a & 0xFFFF) >> 1) as usize),
            0x42_0000..=0x43_FFFF => self.c123.read_control_u16(((a & 0x3F) >> 1) as usize),
            0x44_0000..=0x45_FFFF => u16::from(self.c116.read(((a & 0xFFFF) >> 1) as usize)),
            0x46_0000..=0x47_FFFF => u16::from(self.dpram[((a & 0xFFF) >> 1) as usize]),
            0x48_0000..=0x49_FFFF => self.sci.read_ram(((a & 0x3FFF) >> 1) as usize),
            0x4A_0000..=0x4B_FFFF => self.sci.read_reg(((a & 0x0F) >> 1) as usize),
            _ => self.read_gfx_board_u16(a),
        }
    }

    #[inline(always)]
    fn write_common_u16(&mut self, addr: u32, data: u16, mask: u16) {
        let a = addr & 0x00FF_FFFE;
        match a {
            0x40_0000..=0x41_FFFF => {
                self.c123.write_vram_u16(((a & 0xFFFF) >> 1) as usize, data, mask);
            }
            0x42_0000..=0x43_FFFF => {
                self.c123.write_control_u16(((a & 0x3F) >> 1) as usize, data, mask);
            }
            0x44_0000..=0x45_FFFF => {
                if (mask & 0x00FF) != 0 {
                    self.c116.write(((a & 0xFFFF) >> 1) as usize, (data & 0xFF) as u8);
                }
            }
            0x46_0000..=0x47_FFFF => {
                if (mask & 0x00FF) != 0 {
                    let off = ((a & 0xFFF) >> 1) as usize;
                    let byte = (data & 0xFF) as u8;
                    self.dpram[off] = byte;
                    self.mcu_hle.observe_dpram_write(off, byte);
                }
            }
            0x48_0000..=0x49_FFFF => {
                self.sci.write_ram(((a & 0x3FFF) >> 1) as usize, data, mask);
            }
            0x4A_0000..=0x4B_FFFF => {}
            _ => self.write_gfx_board_u16(a, data, mask),
        }
    }

    #[inline]
    fn read_gfx_board_u16(&mut self, a: u32) -> u16 {
        match self.cfg.board {
            S2BoardKind::Standard => match a {
                0xC0_0000..=0xC0_3FFF => self
                    .s2_sprites
                    .as_ref()
                    .map_or(0, |s| s.read_word(((a - 0xC0_0000) >> 1) as usize)),
                0xC4_0000..=0xC4_0001 => self.gfx_ctrl,
                0xC8_0000..=0xC9_FFFF => {
                    self.s2_roz.as_ref().map_or(0, |r| r.read_ram(((a - 0xC8_0000) >> 1) as usize))
                }
                0xCC_0000..=0xCC_000F => {
                    self.s2_roz.as_ref().map_or(0, |r| r.read_ctrl(((a - 0xCC_0000) >> 1) as usize))
                }
                0xD0_0000..=0xD0_000F => read_s2_key(
                    self.cfg.game,
                    ((a - 0xD0_0000) >> 1) as usize,
                    &mut self.sendval,
                    &mut self.prng,
                ),
                _ => 0,
            },
            S2BoardKind::FinalLap => match a {
                0x80_0000..=0x80_FFFF => self
                    .s2_sprites
                    .as_ref()
                    .map_or(0, |s| s.read_word(((a - 0x80_0000) >> 1) as usize)),
                0x84_0000..=0x84_0001 => self.gfx_ctrl,
                0x88_0000..=0x89_FFFF => {
                    self.c45.as_ref().map_or(0, |r| r.read_u16(((a - 0x88_0000) >> 1) as usize))
                }
                0xA0_0000..=0xA0_000F => read_s2_key(
                    self.cfg.game,
                    ((a - 0xA0_0000) >> 1) as usize,
                    &mut self.sendval,
                    &mut self.prng,
                ),
                _ => 0,
            },
            S2BoardKind::MetalHawk => match a {
                0xC0_0000..=0xC0_3FFF => self
                    .s2_sprites
                    .as_ref()
                    .map_or(0, |s| s.read_word(((a - 0xC0_0000) >> 1) as usize)),
                0xC4_0000..=0xC4_FFFF => self
                    .c169
                    .as_ref()
                    .map_or(0, |r| r.read_vram_u16(((a - 0xC4_0000) >> 1) as usize)),
                0xD0_0000..=0xD0_001F => self
                    .c169
                    .as_ref()
                    .map_or(0, |r| r.read_control_u16(((a - 0xD0_0000) >> 1) as usize)),
                0xE0_0000..=0xE0_0001 => self.gfx_ctrl,
                _ => 0,
            },
            S2BoardKind::SteelGunner => match a {
                0x80_0000..=0x81_41FF => self
                    .c355
                    .as_ref()
                    .map_or(0, |s| s.read_ram_u16(((a - 0x80_0000) >> 1) as usize)),
                0xA0_0000..=0xA0_000F => read_s2_key(
                    self.cfg.game,
                    ((a - 0xA0_0000) >> 1) as usize,
                    &mut self.sendval,
                    &mut self.prng,
                ),
                _ => 0,
            },
            S2BoardKind::Suzuka8h | S2BoardKind::LuckyWild => match a {
                0x80_0000..=0x81_41FF => self
                    .c355
                    .as_ref()
                    .map_or(0, |s| s.read_ram_u16(((a - 0x80_0000) >> 1) as usize)),
                0x90_0000..=0x90_0007 => self
                    .c355
                    .as_ref()
                    .map_or(0, |s| s.read_position_u16(((a - 0x90_0000) >> 1) as usize)),
                0xA0_0000..=0xA1_FFFF => {
                    self.c45.as_ref().map_or(0, |r| r.read_u16(((a - 0xA0_0000) >> 1) as usize))
                }
                0xC0_0000..=0xC0_FFFF if self.cfg.board == S2BoardKind::LuckyWild => self
                    .c169
                    .as_ref()
                    .map_or(0, |r| r.read_vram_u16(((a - 0xC0_0000) >> 1) as usize)),
                0xD0_0000..=0xD0_001F if self.cfg.board == S2BoardKind::LuckyWild => self
                    .c169
                    .as_ref()
                    .map_or(0, |r| r.read_control_u16(((a - 0xD0_0000) >> 1) as usize)),
                0xF0_0000..=0xF0_0007 => read_s2_key(
                    self.cfg.game,
                    ((a - 0xF0_0000) >> 1) as usize,
                    &mut self.sendval,
                    &mut self.prng,
                ),
                _ => 0,
            },
        }
    }

    #[inline]
    fn write_gfx_board_u16(&mut self, a: u32, data: u16, mask: u16) {
        match self.cfg.board {
            S2BoardKind::Standard => match a {
                0xC0_0000..=0xC0_3FFF => {
                    if let Some(s) = self.s2_sprites.as_mut() {
                        s.write_word(((a - 0xC0_0000) >> 1) as usize, data, mask);
                    }
                }
                0xC4_0000..=0xC4_0001 => {
                    self.gfx_ctrl = (self.gfx_ctrl & !mask) | (data & mask);
                }
                0xC8_0000..=0xC9_FFFF => {
                    if let Some(r) = self.s2_roz.as_mut() {
                        r.write_ram(((a - 0xC8_0000) >> 1) as usize, data, mask);
                    }
                }
                0xCC_0000..=0xCC_000F => {
                    if let Some(r) = self.s2_roz.as_mut() {
                        r.write_ctrl(((a - 0xCC_0000) >> 1) as usize, data, mask);
                    }
                }
                0xD0_0000..=0xD0_000F => {
                    self.write_key(((a - 0xD0_0000) >> 1) as usize, data);
                }
                _ => {}
            },
            S2BoardKind::FinalLap => match a {
                0x80_0000..=0x80_FFFF => {
                    if let Some(s) = self.s2_sprites.as_mut() {
                        s.write_word(((a - 0x80_0000) >> 1) as usize, data, mask);
                    }
                }
                0x84_0000..=0x84_0001 => {
                    self.gfx_ctrl = (self.gfx_ctrl & !mask) | (data & mask);
                }
                0x88_0000..=0x89_FFFF => {
                    if let Some(r) = self.c45.as_mut() {
                        r.write_u16(((a - 0x88_0000) >> 1) as usize, data, mask);
                    }
                }
                0xA0_0000..=0xA0_000F => {
                    self.write_key(((a - 0xA0_0000) >> 1) as usize, data);
                }
                _ => {}
            },
            S2BoardKind::MetalHawk => match a {
                0xC0_0000..=0xC0_3FFF => {
                    if let Some(s) = self.s2_sprites.as_mut() {
                        s.write_word(((a - 0xC0_0000) >> 1) as usize, data, mask);
                    }
                }
                0xC4_0000..=0xC4_FFFF => {
                    if let Some(r) = self.c169.as_mut() {
                        r.write_vram_u16(((a - 0xC4_0000) >> 1) as usize, data, mask);
                    }
                }
                0xD0_0000..=0xD0_001F => {
                    if let Some(r) = self.c169.as_mut() {
                        r.write_control_u16(((a - 0xD0_0000) >> 1) as usize, data, mask);
                    }
                }
                0xE0_0000..=0xE0_0001 => {
                    self.gfx_ctrl = (self.gfx_ctrl & !mask) | (data & mask);
                }
                _ => {}
            },
            S2BoardKind::SteelGunner => match a {
                0x80_0000..=0x81_41FF => {
                    if let Some(s) = self.c355.as_mut() {
                        s.write_ram_u16(((a - 0x80_0000) >> 1) as usize, data, mask);
                    }
                }
                0xA0_0000..=0xA0_000F => {
                    self.write_key(((a - 0xA0_0000) >> 1) as usize, data);
                }
                _ => {}
            },
            S2BoardKind::Suzuka8h | S2BoardKind::LuckyWild => match a {
                0x80_0000..=0x81_41FF => {
                    if let Some(s) = self.c355.as_mut() {
                        s.write_ram_u16(((a - 0x80_0000) >> 1) as usize, data, mask);
                    }
                }
                0x90_0000..=0x90_0007 => {
                    if let Some(s) = self.c355.as_mut() {
                        s.write_position_u16(((a - 0x90_0000) >> 1) as usize, data, mask);
                    }
                }
                0xA0_0000..=0xA1_FFFF => {
                    if let Some(r) = self.c45.as_mut() {
                        r.write_u16(((a - 0xA0_0000) >> 1) as usize, data, mask);
                    }
                }
                0xC0_0000..=0xC0_FFFF if self.cfg.board == S2BoardKind::LuckyWild => {
                    if let Some(r) = self.c169.as_mut() {
                        r.write_vram_u16(((a - 0xC0_0000) >> 1) as usize, data, mask);
                    }
                }
                0xD0_0000..=0xD0_001F if self.cfg.board == S2BoardKind::LuckyWild => {
                    if let Some(r) = self.c169.as_mut() {
                        r.write_control_u16(((a - 0xD0_0000) >> 1) as usize, data, mask);
                    }
                }
                0xF0_0000..=0xF0_0007 => {
                    self.write_key(((a - 0xF0_0000) >> 1) as usize, data);
                }
                _ => {}
            },
        }
    }

    #[inline]
    fn write_key(&mut self, offset: usize, data: u16) {
        if self.cfg.game == S2GameType::MarvelLand {
            if offset == 5 && data == 0x615E {
                self.sendval = true;
            } else if offset == 6 && data == 0x1001 {
                self.sendval = false;
            }
        } else if self.cfg.game == S2GameType::RollingThunder2
            && (offset == 4 || offset == 7)
            && data == 0x13EC
        {
            self.sendval = true;
        }
    }

    fn handle_master_c148_event(&mut self, ev: C148Event) {
        match ev {
            C148Event::None => {}
            C148Event::AssertLinkedCpuIrq => {
                self.slave_intc.trigger_cpu();
            }
            C148Event::Ext1(val) => {
                let run = (val & 0x01) != 0;
                if run && self.sound_in_reset {
                    self.sound_in_reset = false;
                    self.pending_sound_reset_release = true;
                } else if !run {
                    self.sound_in_reset = true;
                }
            }
            C148Event::Ext2(val) => {
                let run = (val & 0x01) != 0;
                if run && self.slave_in_reset {
                    self.slave_in_reset = false;
                    self.pending_slave_reset_release = true;
                    self.mcu_hle.on_reset_release(&mut self.dpram);
                } else if !run {
                    self.slave_in_reset = true;
                }
            }
        }
    }
}

/// Master 68000 bus view into [`S2Shared`].
struct MasterBus<'a>(&'a mut S2Shared);

impl M68kBus for MasterBus<'_> {
    #[inline(always)]
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let a = addr & 0x00FF_FFFF;
        match a {
            0x00_0000..=0x03_FFFF => self.0.main_rom.get(a as usize).copied().unwrap_or(0),
            0x10_0000..=0x10_FFFF => self.0.main_ram[(a & 0xFFFF) as usize],
            0x18_0000..=0x18_3FFF => {
                if (a & 1) != 0 {
                    self.0.nvram[((a - 0x18_0000) >> 1) as usize & 0x1FFF]
                } else {
                    0xFF
                }
            }
            0x1C_0000..=0x1F_FFFF => {
                let w = self.0.master_intc.read_u16(a - 0x1C_0000, 0x07);
                if (a & 1) != 0 { (w & 0xFF) as u8 } else { (w >> 8) as u8 }
            }
            _ => {
                let w = self.0.read_common_u16(a);
                if (a & 1) != 0 { (w & 0xFF) as u8 } else { (w >> 8) as u8 }
            }
        }
    }

    #[inline(always)]
    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        let a = addr & 0x00FF_FFFE;
        match a {
            0x00_0000..=0x03_FFFF => {
                let idx = a as usize;
                if idx + 1 < self.0.main_rom.len() {
                    u16::from_be_bytes([self.0.main_rom[idx], self.0.main_rom[idx + 1]])
                } else {
                    0
                }
            }
            0x10_0000..=0x10_FFFF => {
                let idx = (a & 0xFFFF) as usize;
                u16::from_be_bytes([self.0.main_ram[idx], self.0.main_ram[idx + 1]])
            }
            0x18_0000..=0x18_3FFF => {
                0xFF00 | u16::from(self.0.nvram[((a - 0x18_0000) >> 1) as usize & 0x1FFF])
            }
            0x1C_0000..=0x1F_FFFF => self.0.master_intc.read_u16(a - 0x1C_0000, 0x07),
            _ => self.0.read_common_u16(a),
        }
    }

    #[inline(always)]
    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let a = addr & 0x00FF_FFFF;
        match a {
            0x10_0000..=0x10_FFFF => self.0.main_ram[(a & 0xFFFF) as usize] = val,
            0x18_0000..=0x18_3FFF => {
                if (a & 1) != 0 {
                    let idx = ((a - 0x18_0000) >> 1) as usize & 0x1FFF;
                    self.0.nvram[idx] = val;
                }
            }
            0x1C_0000..=0x1F_FFFF => {
                if (a & 1) != 0 {
                    let ev = self.0.master_intc.write_u16(a - 0x1C_0000, u16::from(val));
                    self.0.handle_master_c148_event(ev);
                }
            }
            _ => {
                if (a & 1) == 0 {
                    self.0.write_common_u16(a, u16::from(val) << 8, 0xFF00);
                } else {
                    self.0.write_common_u16(a, u16::from(val), 0x00FF);
                }
            }
        }
    }

    #[inline(always)]
    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        let a = addr & 0x00FF_FFFE;
        match a {
            0x10_0000..=0x10_FFFF => {
                let idx = (a & 0xFFFF) as usize;
                let [hi, lo] = val.to_be_bytes();
                self.0.main_ram[idx] = hi;
                self.0.main_ram[idx + 1] = lo;
            }
            0x18_0000..=0x18_3FFF => {
                let idx = ((a - 0x18_0000) >> 1) as usize & 0x1FFF;
                self.0.nvram[idx] = (val & 0xFF) as u8;
            }
            0x1C_0000..=0x1F_FFFF => {
                let ev = self.0.master_intc.write_u16(a - 0x1C_0000, val);
                self.0.handle_master_c148_event(ev);
            }
            _ => self.0.write_common_u16(a, val, 0xFFFF),
        }
    }

    #[inline(always)]
    fn ipl(&mut self, _at: u64) -> u8 {
        self.0.master_intc.ipl()
    }

    #[inline]
    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        self.0.master_intc.on_cpu_ack(level);
        None
    }
}

/// Slave 68000 bus view into [`S2Shared`].
struct SlaveBus<'a>(&'a mut S2Shared);

impl M68kBus for SlaveBus<'_> {
    #[inline(always)]
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let a = addr & 0x00FF_FFFF;
        match a {
            0x00_0000..=0x03_FFFF => self.0.slave_rom.get(a as usize).copied().unwrap_or(0),
            0x10_0000..=0x13_FFFF => self.0.slave_ram[(a - 0x10_0000) as usize],
            0x1C_0000..=0x1F_FFFF => {
                let w = self.0.slave_intc.read_u16(a - 0x1C_0000, 0x07);
                if (a & 1) != 0 { (w & 0xFF) as u8 } else { (w >> 8) as u8 }
            }
            _ => {
                let w = self.0.read_common_u16(a);
                if (a & 1) != 0 { (w & 0xFF) as u8 } else { (w >> 8) as u8 }
            }
        }
    }

    #[inline(always)]
    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        let a = addr & 0x00FF_FFFE;
        match a {
            0x00_0000..=0x03_FFFF => {
                let idx = a as usize;
                if idx + 1 < self.0.slave_rom.len() {
                    u16::from_be_bytes([self.0.slave_rom[idx], self.0.slave_rom[idx + 1]])
                } else {
                    0
                }
            }
            0x10_0000..=0x13_FFFF => {
                let idx = (a - 0x10_0000) as usize;
                u16::from_be_bytes([self.0.slave_ram[idx], self.0.slave_ram[idx + 1]])
            }
            0x1C_0000..=0x1F_FFFF => self.0.slave_intc.read_u16(a - 0x1C_0000, 0x07),
            _ => self.0.read_common_u16(a),
        }
    }

    #[inline(always)]
    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let a = addr & 0x00FF_FFFF;
        match a {
            0x10_0000..=0x13_FFFF => self.0.slave_ram[(a - 0x10_0000) as usize] = val,
            0x1C_0000..=0x1F_FFFF => {
                if (a & 1) != 0
                    && let C148Event::AssertLinkedCpuIrq =
                        self.0.slave_intc.write_u16(a - 0x1C_0000, u16::from(val))
                {
                    self.0.master_intc.trigger_cpu();
                }
            }
            _ => {
                if (a & 1) == 0 {
                    self.0.write_common_u16(a, u16::from(val) << 8, 0xFF00);
                } else {
                    self.0.write_common_u16(a, u16::from(val), 0x00FF);
                }
            }
        }
    }

    #[inline(always)]
    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        let a = addr & 0x00FF_FFFE;
        match a {
            0x10_0000..=0x13_FFFF => {
                let idx = (a - 0x10_0000) as usize;
                let [hi, lo] = val.to_be_bytes();
                self.0.slave_ram[idx] = hi;
                self.0.slave_ram[idx + 1] = lo;
            }
            0x1C_0000..=0x1F_FFFF => {
                if let C148Event::AssertLinkedCpuIrq =
                    self.0.slave_intc.write_u16(a - 0x1C_0000, val)
                {
                    self.0.master_intc.trigger_cpu();
                }
            }
            _ => self.0.write_common_u16(a, val, 0xFFFF),
        }
    }

    #[inline(always)]
    fn ipl(&mut self, _at: u64) -> u8 {
        self.0.slave_intc.ipl()
    }

    #[inline]
    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        self.0.slave_intc.on_cpu_ack(level);
        None
    }
}

/// Sound MC6809 bus view into [`S2Shared`].
struct SoundBus<'a>(&'a mut S2Shared);

impl M6809Bus for SoundBus<'_> {
    #[inline(always)]
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x3FFF => {
                let banks = (self.0.audio_rom.len() / 0x4000).max(1);
                let bank = usize::from(self.0.sound_bank) % banks;
                let idx = bank * 0x4000 + usize::from(addr);
                self.0.audio_rom.get(idx).copied().unwrap_or(0)
            }
            0x4000..=0x4001 => self.0.ym2151.read_port((addr & 1) as u8),
            0x5000..=0x6FFF => self.0.c140.read_reg(addr & 0x01FF),
            0x7000..=0x7FFF => self.0.dpram[usize::from(addr & 0x07FF)],
            0x8000..=0x9FFF => self.0.sound_ram[usize::from(addr - 0x8000)],
            0xC000..=0xFFFF => {
                let idx = usize::from(addr - 0xC000);
                self.0.audio_rom.get(idx).copied().unwrap_or(0)
            }
            _ => 0xFF,
        }
    }

    #[inline(always)]
    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x4000..=0x4001 => self.0.ym2151.write_port((addr & 1) as u8, val),
            0x5000..=0x6FFF => {
                let reg = addr & 0x01FF;
                if reg == 0x01FA {
                    self.0.c140_firq_pending = false;
                } else if reg == 0x01FE {
                    self.0.c140_irq_enabled = (val & 0x01) != 0;
                    if !self.0.c140_irq_enabled {
                        self.0.c140_firq_pending = false;
                    }
                }
                self.0.c140.write_reg(reg, val);
            }
            0x7000..=0x7FFF => self.0.dpram[usize::from(addr & 0x07FF)] = val,
            0x8000..=0x9FFF => self.0.sound_ram[usize::from(addr - 0x8000)] = val,
            0xC000..=0xC001 => {
                self.0.sound_bank = val >> 4;
            }
            _ => {}
        }
    }
}

/// Namco System 2 (`namcos2`) arcade driver.
pub struct NamcoS2Driver {
    rom_set: &'static RomSetDesc,
    master: M68kCpu,
    slave: M68kCpu,
    audio: M6809Cpu,
    shared: S2Shared,
    /// Persistent 16-bit palette pen framebuffer (`288 * 224`).
    pen_buf: Vec<u16>,
    /// Persistent 8-bit priority buffer (`288 * 224`).
    pri_buf: Vec<u8>,
    /// Persistent RGBA8888 output framebuffer (`288 * 224 * 4`).
    rgba_buf: Vec<u8>,
    /// Persistent audio scratch buffers (zero per-frame heap allocation).
    ym_buf: Vec<i16>,
    c140_buf: Vec<i16>,
    mixer: AudioMixer,
    ym_phase: f64,
    c140_phase: f64,
    audio_frac: f64,
    /// Cycles the master and slave 68000 ran past the end of their last turn.
    master_over: u32,
    slave_over: u32,
    frame_count: u64,
}

impl NamcoS2Driver {
    /// Creates a new Namco System 2 driver instance from a loaded ROM set.
    #[must_use]
    pub fn new(rom: &LoadedRomSet, _cfg: &DriverConfig) -> Self {
        let gcfg = game_config_for(rom.desc.shortname);

        let main_rom = rom.region("maincpu").unwrap_or(&[]).to_vec();
        let slave_rom = rom.region("slave").unwrap_or(&[]).to_vec();
        let data_rom = rom.region("data_rom").unwrap_or(&[]).to_vec();
        let audio_rom = rom.region("audiocpu").unwrap_or(&[]).to_vec();
        let c140_rom = rom.region("c140").unwrap_or(&[]).to_vec();
        let road_clut = rom.region("c45_road:clut").unwrap_or(&[]).to_vec();

        let mut nvram = vec![0xFFu8; 0x2000];
        if let Some(nv_rom) = rom.region("nvram") {
            let len = nv_rom.len().min(nvram.len());
            nvram[..len].copy_from_slice(&nv_rom[..len]);
        }
        // Final Lap 3 bootleg requires NVRAM[0x10] == 0x6B when no default .nv file is provided.
        if gcfg.game == S2GameType::FinalLap3Bootleg && nvram[0x10] == 0xFF {
            nvram[0x10] = 0x6B;
        }

        let mut c116 = NamcoC116::new();
        c116.unmapped_regs_ff = gcfg.game == S2GameType::FinalLap;
        c116.reset();

        let tmap_rom = rom.region("c123tmap").unwrap_or(&[]).to_vec();
        let tmap_mask = rom.region("c123tmap:mask").unwrap_or(&[]).to_vec();
        let c123 = NamcoC123::new(16 * 256, 0, 0, false);

        let s2_sprites = match gcfg.board {
            S2BoardKind::Standard => Some(NamcoS2Sprites::new(
                S2SpriteKind::Standard,
                rom.region("sprite").unwrap_or(&[]),
                0x2000,
            )),
            S2BoardKind::FinalLap => {
                let mut spr = NamcoS2Sprites::new(
                    if gcfg.finallap_sprites {
                        S2SpriteKind::FinalLap
                    } else {
                        S2SpriteKind::Standard
                    },
                    rom.region("sprite").unwrap_or(&[]),
                    0x8000,
                );
                spr.full_priority = true;
                Some(spr)
            }
            S2BoardKind::MetalHawk => Some(NamcoS2Sprites::new(
                S2SpriteKind::MetalHawk,
                rom.region("sprite").unwrap_or(&[]),
                0x2000,
            )),
            S2BoardKind::SteelGunner | S2BoardKind::Suzuka8h | S2BoardKind::LuckyWild => None,
        };

        let s2_roz = if gcfg.board == S2BoardKind::Standard {
            Some(NamcoS2Roz::new(rom.region("s2roz").unwrap_or(&[]).to_vec()))
        } else {
            None
        };

        let mut roz_rom = Vec::new();
        let mut roz_mask = Vec::new();
        let c169 = match gcfg.board {
            S2BoardKind::MetalHawk => {
                roz_rom = rom.region("c169roz").unwrap_or(&[]).to_vec();
                roz_mask = rom.region("c169roz:mask").unwrap_or(&[]).to_vec();
                Some(NamcoC169::new(0x8000, 0))
            }
            S2BoardKind::LuckyWild => {
                roz_rom = rom.region("c169roz").unwrap_or(&[]).to_vec();
                roz_mask = rom.region("c169roz:mask").unwrap_or(&[]).to_vec();
                // Unscramble Lucky & Wild ROZ mask bits (namcos2.cpp::init_luckywld).
                for b in roz_mask.iter_mut().take(32 * 0x4000) {
                    *b = b.reverse_bits();
                }
                Some(NamcoC169::new(0x8000, 0))
            }
            _ => None,
        };

        let mut c355_rom = Vec::new();
        let c355 = match gcfg.board {
            S2BoardKind::SteelGunner => {
                c355_rom = rom.region("c355spr").unwrap_or(&[]).to_vec();
                Some(NamcoC355::new(S2_WIDTH, S2_HEIGHT, 0, [0x26, 0x19], 1, false))
            }
            S2BoardKind::Suzuka8h | S2BoardKind::LuckyWild => {
                c355_rom = rom.region("c355spr").unwrap_or(&[]).to_vec();
                Some(NamcoC355::new(S2_WIDTH, S2_HEIGHT, 0, [0x26, 0x19], 2, true))
            }
            _ => None,
        };

        let c45 = match gcfg.board {
            S2BoardKind::FinalLap | S2BoardKind::Suzuka8h | S2BoardKind::LuckyWild => {
                Some(NamcoC45Road::new(-72))
            }
            _ => None,
        };

        let mut c140 = NamcoC140::new(C140Variant::C140);
        c140.set_bank_mode(BankMode::System2);
        c140.set_linear_format(LinearFormat::Linear8);

        let shared = S2Shared {
            cfg: gcfg,
            main_rom,
            slave_rom,
            data_rom,
            audio_rom,
            c140_rom,
            road_clut,
            tmap_rom,
            tmap_mask,
            roz_rom,
            roz_mask,
            c355_rom,
            main_ram: vec![0; 0x10000],
            slave_ram: vec![0; 0x40000],
            nvram,
            dpram: [0; 0x800],
            sound_ram: [0; 0x2000],
            master_intc: NamcoC148::new(),
            slave_intc: NamcoC148::new(),
            sci: NamcoC139Sci::new(),
            mcu_hle: NamcoC65C68Hle::new(gcfg.input, gcfg.is_c68),
            c116,
            c123,
            s2_sprites,
            s2_roz,
            c169,
            c355,
            c45,
            ym2151: Ym2151::new(),
            c140,
            gfx_ctrl: 0,
            sound_bank: 0,
            sound_in_reset: true,
            slave_in_reset: true,
            pending_sound_reset_release: false,
            pending_slave_reset_release: false,
            c140_firq_pending: false,
            c140_irq_enabled: false,
            sendval: false,
            finallap_prot_count: 0,
            prng: 0x5EED_C0DE,
        };

        let mut drv = Self {
            rom_set: rom.desc,
            master: M68kCpu::new(),
            slave: M68kCpu::new(),
            audio: M6809Cpu::new(),
            shared,
            pen_buf: vec![0x1FFF; FRAME_PIXELS],
            pri_buf: vec![0; FRAME_PIXELS],
            rgba_buf: vec![0; FRAME_PIXELS * 4],
            ym_buf: Vec::with_capacity(2048),
            c140_buf: Vec::with_capacity(1024),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            ym_phase: 0.0,
            c140_phase: 0.0,
            audio_frac: 0.0,
            master_over: 0,
            slave_over: 0,
            frame_count: 0,
        };
        drv.reset();
        drv
    }

    /// Renders scanline band `min_y..=max_y` into `pen_buf` / `pri_buf` and resolves RGBA.
    fn render_band(&mut self, min_y: i32, max_y: i32) {
        let band = ClipRect {
            min_x: 0,
            max_x: S2_WIDTH as i32 - 1,
            min_y: min_y.max(0),
            max_y: max_y.min(S2_HEIGHT as i32 - 1),
        };
        // Clear entire scanline band to background pen (0x1FFF) and priority 0 before clipping.
        for y in band.min_y..=band.max_y {
            let row_start = y as usize * S2_WIDTH;
            self.pen_buf[row_start..row_start + S2_WIDTH].fill(0x1FFF);
            self.pri_buf[row_start..row_start + S2_WIDTH].fill(0);
        }

        let clip = self.shared.c116.clip_rect(0x4A, 0x21, band);
        if clip.is_empty() {
            self.shared.c116.resolve_rgba(&self.pen_buf, &mut self.rgba_buf);
            return;
        }

        let flip_screen = self.shared.c123.flip_screen;
        let finalap2_tmap = self.shared.cfg.finalap2_tmap;
        // System 2 C123 tile bit order (namcos2_v.cpp::TilemapCB / TilemapCB_finalap2):
        // standard: bitswap<16>(code, 13, 12, 11, 15, 14, 10..0);
        // finalap2: bitswap<15>(code, 13, 12, 11, 14, 10..0); mask uses unswapped code.
        let tile_cb = move |code: u16| -> (usize, usize) {
            let tile = if finalap2_tmap {
                usize::from(((code & 0x3800) << 1) | ((code & 0x4000) >> 3) | (code & 0x07FF))
            } else {
                usize::from(((code & 0x3800) << 2) | ((code & 0xC000) >> 3) | (code & 0x07FF))
            };
            (tile, usize::from(code))
        };

        let sprite_bank = (self.shared.gfx_ctrl & 0x000F) as u8;
        let roz_color = ((self.shared.gfx_ctrl >> 8) & 0x000F) as u8;
        let roz_pri = ((self.shared.gfx_ctrl >> 12) & 0x0007) as u8;

        // Road boards mix 16 levels: tilemap priority `n` at level `2n`, road (and Lucky &
        // Wild's ROZ) at every level (MAME 0.289 `namcos2_v.cpp`, `screen_update_finallap`
        // and `screen_update_luckywld`); the others mix tilemaps and ROZ at 8.
        let levels: u8 = match self.shared.cfg.board {
            S2BoardKind::FinalLap | S2BoardKind::Suzuka8h | S2BoardKind::LuckyWild => 16,
            S2BoardKind::Standard | S2BoardKind::MetalHawk | S2BoardKind::SteelGunner => 8,
        };
        for pri in 0..levels {
            if levels == 8 || pri & 1 == 0 {
                self.shared.c123.draw_priority(
                    &self.shared.tmap_rom,
                    &self.shared.tmap_mask,
                    S2_WIDTH,
                    clip,
                    if levels == 8 { pri } else { pri / 2 },
                    pri,
                    &mut self.pen_buf,
                    &mut self.pri_buf,
                    tile_cb,
                );
            }

            match self.shared.cfg.board {
                S2BoardKind::Standard => {
                    if roz_pri == pri
                        && let Some(roz) = self.shared.s2_roz.as_ref()
                    {
                        roz.draw(
                            &mut self.pen_buf,
                            &mut self.pri_buf,
                            S2_WIDTH,
                            clip,
                            roz_color,
                            pri,
                            flip_screen,
                        );
                    }
                }
                S2BoardKind::FinalLap => {
                    if let Some(road) = self.shared.c45.as_ref() {
                        road.draw_priority(
                            &self.shared.road_clut,
                            S2_WIDTH,
                            clip,
                            pri,
                            pri,
                            &mut self.pen_buf,
                            &mut self.pri_buf,
                        );
                    }
                }
                S2BoardKind::MetalHawk => {
                    if let Some(roz) = self.shared.c169.as_ref() {
                        roz.draw_priority(
                            &self.shared.roz_rom,
                            &self.shared.roz_mask,
                            S2_WIDTH,
                            clip,
                            pri,
                            pri,
                            &mut self.pen_buf,
                            &mut self.pri_buf,
                            // Tile bits 9-12 come from code bits 12, 9, 10, 11; the mask takes the code
                            // as it is (MAME `namcos2_v.cpp` `RozCB_metlhawk`).
                            |code, _| {
                                let tile = (code & 0x01FF)
                                    | (((code >> 12) & 1) << 9)
                                    | (((code >> 9) & 7) << 10);
                                (usize::from(tile), usize::from(code))
                            },
                        );
                    }
                }
                S2BoardKind::SteelGunner => {}
                S2BoardKind::Suzuka8h => {
                    if let Some(road) = self.shared.c45.as_ref() {
                        road.draw_priority(
                            &self.shared.road_clut,
                            S2_WIDTH,
                            clip,
                            pri,
                            pri,
                            &mut self.pen_buf,
                            &mut self.pri_buf,
                        );
                    }
                }
                S2BoardKind::LuckyWild => {
                    if let Some(roz) = self.shared.c169.as_ref() {
                        roz.draw_priority(
                            &self.shared.roz_rom,
                            &self.shared.roz_mask,
                            S2_WIDTH,
                            clip,
                            pri,
                            pri,
                            &mut self.pen_buf,
                            &mut self.pri_buf,
                            |code, _| {
                                let tile = usize::from(code & 0x3FFF);
                                (tile, tile)
                            },
                        );
                    }
                    if let Some(road) = self.shared.c45.as_ref() {
                        road.draw_priority(
                            &self.shared.road_clut,
                            S2_WIDTH,
                            clip,
                            pri,
                            pri,
                            &mut self.pen_buf,
                            &mut self.pri_buf,
                        );
                    }
                }
            }
        }

        // System 2 sprite pass (Standard / Final Lap / Metal Hawk) composited after tilemaps/ROZ.
        if let Some(spr) = self.shared.s2_sprites.as_mut() {
            spr.draw_all(
                &mut self.pen_buf,
                &mut self.pri_buf,
                S2_WIDTH,
                clip,
                sprite_bank,
                flip_screen,
            );
        }

        // C355 sprite compositing pass for Steel Gunner, Suzuka 8H, and Lucky & Wild.
        if let Some(c355) = self.shared.c355.as_ref() {
            c355.composite_s2(clip, &mut self.pen_buf, &mut self.pri_buf);
        }

        self.shared.c116.resolve_rgba(&self.pen_buf, &mut self.rgba_buf);
    }

    /// Runs the master for `budget` cycles less what it ran past the last turn.
    fn run_master_cycles(&mut self, budget: u32) {
        self.master.invalidate_irq_cache();
        let mut ran = u64::from(self.master_over);
        let budget = u64::from(budget);
        while ran < budget {
            let mut bus = MasterBus(&mut self.shared);
            ran = ran.saturating_add(self.master.step(&mut bus));
            if self.shared.pending_sound_reset_release {
                self.shared.pending_sound_reset_release = false;
                let mut sbus = SoundBus(&mut self.shared);
                self.audio.reset(&mut sbus);
            }
            if self.shared.pending_slave_reset_release {
                self.shared.pending_slave_reset_release = false;
                let mut slbus = SlaveBus(&mut self.shared);
                reset_m68k(&mut self.slave, &mut slbus);
            }
        }
        self.master_over = (ran - budget) as u32;
    }

    fn run_slave_cycles(&mut self, budget: u32) {
        if self.shared.slave_in_reset {
            self.slave_over = 0;
            return;
        }
        self.slave.invalidate_irq_cache();
        let mut ran = u64::from(self.slave_over);
        let budget = u64::from(budget);
        while ran < budget {
            let mut bus = SlaveBus(&mut self.shared);
            ran = ran.saturating_add(self.slave.step(&mut bus));
        }
        self.slave_over = (ran - budget) as u32;
    }

    fn run_audio_cycles(&mut self, budget: u32) {
        if self.shared.sound_in_reset {
            return;
        }
        let mut ran = 0u32;
        while ran < budget {
            self.audio.set_firq(self.shared.c140_firq_pending);
            let mut bus = SoundBus(&mut self.shared);
            ran = ran.saturating_add(self.audio.step(&mut bus));
        }
        self.audio.set_firq(self.shared.c140_firq_pending);
    }
}

impl ArcadeDriver for NamcoS2Driver {
    fn control_hints(&self) -> Vec<ControlHint> {
        match self.shared.cfg.input {
            S2InputProfile::FinalLap | S2InputProfile::FourTrax => {
                drive::hints(Shifter::LowHigh, true, &[])
            }
            S2InputProfile::DirtFox => drive::hints(Shifter::UpDown, true, &[]),
            S2InputProfile::Suzuka => drive::hints(Shifter::None, true, &[]),
            S2InputProfile::LuckyWild => {
                let mut hints = drive::hints(Shifter::None, true, &[]);
                hints.extend([("Right stick", "aim (where it points)"), ("R1", "fire")]);
                hints
            }
            _ => Vec::new(),
        }
    }

    fn light_guns(&self) -> usize {
        match self.shared.cfg.input {
            S2InputProfile::SteelGunner
            | S2InputProfile::GollyGhost
            | S2InputProfile::BubbleTrouble
            | S2InputProfile::LuckyWild => 2,
            _ => 0,
        }
    }

    /// Golly! Ghost! and Bubble Trouble draw a reticle for each gun all through play.
    fn game_draws_sights(&self) -> bool {
        matches!(self.shared.cfg.input, S2InputProfile::GollyGhost | S2InputProfile::BubbleTrouble)
    }

    /// Lucky & Wild steers with player 1's left stick, so that gun aims with the right one.
    fn gun_right_stick_only(&self, player: usize) -> bool {
        player == 0 && self.shared.cfg.input == S2InputProfile::LuckyWild
    }

    fn rom_set(&self) -> &'static RomSetDesc {
        self.rom_set
    }

    fn hardware_summary(&self) -> String {
        let mcu = if self.shared.cfg.is_c68 { "C68 HLE" } else { "C65 HLE" };
        format!(
            "Namco System 2 ({:?}): Dual 68000 @ 12.288 MHz + 6809 @ 2.048 MHz + YM2151 + C140 + {mcu}",
            self.shared.cfg.board
        )
    }

    fn reset(&mut self) {
        self.shared.main_ram.fill(0);
        self.shared.slave_ram.fill(0);
        self.shared.dpram.fill(0);
        self.shared.sound_ram.fill(0);
        self.shared.master_intc.reset();
        self.shared.slave_intc.reset();
        self.shared.sci.reset();
        self.shared.mcu_hle.reset();
        self.shared.c116.reset();
        self.shared.c123.reset();
        if let Some(s) = self.shared.s2_sprites.as_mut() {
            s.reset();
        }
        if let Some(r) = self.shared.s2_roz.as_mut() {
            r.reset();
        }
        if let Some(r) = self.shared.c169.as_mut() {
            r.reset();
        }
        if let Some(s) = self.shared.c355.as_mut() {
            s.reset();
        }
        if let Some(r) = self.shared.c45.as_mut() {
            r.reset();
        }
        self.shared.ym2151.reset();
        self.shared.c140.reset();
        self.shared.gfx_ctrl = 0;
        self.shared.sound_bank = 0;
        self.shared.sound_in_reset = true;
        self.shared.slave_in_reset = true;
        self.shared.pending_sound_reset_release = false;
        self.shared.pending_slave_reset_release = false;
        self.shared.c140_firq_pending = false;
        self.shared.c140_irq_enabled = false;
        self.shared.sendval = false;
        self.shared.finallap_prot_count = 0;
        self.shared.prng = 0x5EED_C0DE;

        let mut mbus = MasterBus(&mut self.shared);
        reset_m68k(&mut self.master, &mut mbus);
        self.frame_count = 0;
        self.ym_phase = 0.0;
        self.c140_phase = 0.0;
        self.audio_frac = 0.0;
        self.master_over = 0;
        self.slave_over = 0;
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let mut next_render_y = 0i32;

        // Pre-prepare C355 sprite buffer at start of frame when present.
        if render_video && let Some(c355) = self.shared.c355.as_mut() {
            let full = ClipRect::full(S2_WIDTH, S2_HEIGHT);
            c355.prepare_frame(
                &self.shared.c355_rom,
                full,
                // Four priority bits (MAME 0.289 `namco_c355spr.h`, `default_priority`).
                |pal| Some(((pal >> 4) & 0x0F) as u8),
                usize::from,
            );
        }

        for line in 0..TOTAL_SCANLINES {
            // Periodic 120 Hz IRQ + C140 INT1 FIRQ to 6809 sound CPU (lines 108 and 240).
            if (line == 108 || line == 240) && !self.shared.sound_in_reset {
                self.audio.set_irq(true);
                if self.shared.c140_irq_enabled {
                    self.shared.c140_firq_pending = true;
                }
            }

            // Scanline 200: C65/C68 I/O MCU service tick.
            if line == 200 && !self.shared.slave_in_reset {
                self.shared.mcu_hle.tick_frame(input, &mut self.shared.dpram);
            }

            // Scanline 240: VBLANK IRQ to Master & Slave C148, plus C355 vblank buffer swap.
            if line == 240 {
                if render_video && next_render_y < S2_HEIGHT as i32 {
                    self.render_band(next_render_y, S2_HEIGHT as i32 - 1);
                    next_render_y = S2_HEIGHT as i32;
                }
                self.shared.master_intc.trigger_vblank();
                self.shared.slave_intc.trigger_vblank();
                if let Some(c355) = self.shared.c355.as_mut() {
                    c355.copy_buffer_on_vblank();
                }
            }

            // Raster position IRQ from C116 register 5.
            let posirq = i32::from(self.shared.c116.pos_irq_line()) - 0x21;
            if posirq >= 0 && line as i32 == posirq {
                if render_video {
                    let end_y = if self.shared.cfg.update_before_posirq {
                        (line as i32 - 1).min(S2_HEIGHT as i32 - 1)
                    } else {
                        (line as i32).min(S2_HEIGHT as i32 - 1)
                    };
                    if end_y >= next_render_y {
                        self.render_band(next_render_y, end_y);
                        next_render_y = end_y + 1;
                    }
                }
                self.shared.master_intc.trigger_pos();
                self.shared.slave_intc.trigger_pos();
            }

            // Run interleaved Master 68K, Slave 68K, and Sound 6809 slices for one scanline.
            for _ in 0..M68K_SLICES_PER_LINE {
                self.run_master_cycles(M68K_CYCLES_PER_LINE / M68K_SLICES_PER_LINE);
                self.run_slave_cycles(M68K_CYCLES_PER_LINE / M68K_SLICES_PER_LINE);
            }
            self.run_audio_cycles(M6809_CYCLES_PER_LINE);

            // Release periodic 6809 IRQ pulse after one line.
            if line == 108 || line == 240 {
                self.audio.set_irq(false);
            }
        }

        if render_video && next_render_y < S2_HEIGHT as i32 {
            self.render_band(next_render_y, S2_HEIGHT as i32 - 1);
        }

        // Advance audio chips deterministically every frame; mix only when render_audio is true.
        self.ym_phase += YM2151_RATE / REFRESH_HZ;
        let ym_count = self.ym_phase.floor() as usize;
        self.ym_phase -= ym_count as f64;
        self.ym_buf.clear();
        for _ in 0..ym_count {
            let (l, r) = self.shared.ym2151.step_sample();
            if render_audio {
                self.ym_buf.push(l);
                self.ym_buf.push(r);
            }
        }

        self.c140_phase += C140_RATE / REFRESH_HZ;
        let c140_count = self.c140_phase.floor() as usize;
        self.c140_phase -= c140_count as f64;
        self.c140_buf.clear();
        let c140_rom = S2C140Rom(&self.shared.c140_rom);
        for _ in 0..c140_count {
            let (l, r) = self.shared.c140.step_sample_mem(&c140_rom);
            if render_audio {
                self.c140_buf.push(l);
                self.c140_buf.push(r);
            }
        }

        if render_audio {
            let exact_out = f64::from(self.mixer.sample_rate()) / REFRESH_HZ + self.audio_frac;
            let out_frames = exact_out as usize;
            self.audio_frac = exact_out - (out_frames as f64);
            self.mixer.begin_frame(out_frames);
            self.mixer.mix_resampled_stereo(&self.ym_buf, self.shared.cfg.ym_gain);
            self.mixer.mix_resampled_stereo(&self.c140_buf, self.shared.cfg.c140_gain);
            self.mixer.finish_frame(false);
        }
        self.frame_count = self.frame_count.wrapping_add(1);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: S2_WIDTH as u32, height: S2_HEIGHT as u32, rgba: &self.rgba_buf }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn state(&mut self, io: &mut StateIo) {
        Stateful::state(self, io);
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.shared.nvram)
    }

    fn load_nvram(&mut self, data: &[u8]) {
        let len = data.len().min(self.shared.nvram.len());
        self.shared.nvram[..len].copy_from_slice(&data[..len]);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.shared.main_ram)
    }
}

impl Stateful for NamcoS2Driver {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"NS20", 2, |io, ver| {
            self.master.state(io);
            self.slave.state(io);
            self.audio.state(io);
            self.shared.main_ram.state(io);
            self.shared.slave_ram.state(io);
            self.shared.nvram.state(io);
            self.shared.dpram.state(io);
            self.shared.sound_ram.state(io);
            self.shared.master_intc.state(io);
            self.shared.slave_intc.state(io);
            self.shared.sci.state(io);
            self.shared.mcu_hle.state(io);
            self.shared.c116.state(io);
            self.shared.c123.state(io);
            if let Some(s) = self.shared.s2_sprites.as_mut() {
                s.state(io);
            }
            if let Some(r) = self.shared.s2_roz.as_mut() {
                r.state(io);
            }
            if let Some(r) = self.shared.c169.as_mut() {
                r.state(io);
            }
            if let Some(s) = self.shared.c355.as_mut() {
                s.state(io);
            }
            if let Some(r) = self.shared.c45.as_mut() {
                r.state(io);
            }
            self.shared.ym2151.state(io);
            self.shared.c140.state(io);
            self.shared.gfx_ctrl.state(io);
            self.shared.sound_bank.state(io);
            self.shared.sound_in_reset.state(io);
            self.shared.slave_in_reset.state(io);
            self.shared.pending_sound_reset_release.state(io);
            self.shared.pending_slave_reset_release.state(io);
            self.shared.c140_firq_pending.state(io);
            self.shared.c140_irq_enabled.state(io);
            self.shared.sendval.state(io);
            self.shared.finallap_prot_count.state(io);
            self.shared.prng.state(io);
            let mut ym_bits = self.ym_phase.to_bits();
            ym_bits.state(io);
            self.ym_phase = f64::from_bits(ym_bits);
            let mut c140_bits = self.c140_phase.to_bits();
            c140_bits.state(io);
            self.c140_phase = f64::from_bits(c140_bits);
            let mut audio_bits = self.audio_frac.to_bits();
            audio_bits.state(io);
            self.audio_frac = f64::from_bits(audio_bits);
            self.frame_count.state(io);
            if ver >= 2 {
                self.master_over.state(io);
                self.slave_over.state(io);
            } else {
                self.master_over = 0;
                self.slave_over = 0;
            }
        });
    }
}
