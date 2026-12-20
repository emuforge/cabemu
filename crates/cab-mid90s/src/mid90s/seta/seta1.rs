//! Seta 1 family arcade board driver (`seta.cpp`, 67 sets).
//!
//! Covers all Seta 1 PCB variants:
//! - *Daioh* (`daioh`, `daioha`, `daiohp`, `daiohp2`, `daiohp3`): M68000 (16 MHz) + X1-001 + 2x X1-012 + X1-010
//! - *Blandia* (`blandia`, `blandiap`): M68000 (16 MHz) + X1-001 + 2x X1-012 (6bpp + palette effect) + banked X1-010
//! - *Gundhara* (`gundhara`, `gundharac`): M68000 + PIT8254 + X1-001 + 2x X1-012 (6bpp) + X1-010 + modern rotary assist
//! - *Krazy Bowl* (`krzybowl`): M68000 (14.318 MHz) + X1-001 + 2x uPD4701A trackballs + X1-010
//! - *Zing Zing Zip*, *Eight Forces*, *Extreme Downhill*, *J.J. Squawkers*, *Mad Shark*,
//!   *Mobile Suit Gundam*, *Masked Riders Club Battle Race*, *Magical Speed*, *Rezon*,
//!   *Oishii Puzzle*, *Triple Fun*, *Zombie Raid* (ADC0834 lightguns), *Dragon Unit*,
//!   *Strike Gunner S.T.G*, *Quiz Kokology 1/2*, *Wits*, *Thunder & Lightning*, *Wiggie Waggie*,
//!   *Super Bar*, *Ultra Man Club*, *Uchuu Tokkyuu Medallion*, *War of Aero*, *Orbs*,
//!   *Keroppi*, *Pair Love*, *Crazy Fight*, *Atehate*, *Block Carnival*, *The Roulette*, *Jockey Club*.
#![forbid(unsafe_code)]

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{MSM6295, OPL, X1_010, YM2151, YM3438, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_m68000::{Bus as Bus68k, Cpu as Cpu68k};
use forge_oki6295::Oki6295;
use forge_opl::Opl;
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;
use forge_ym2612::Ym2612;
use forge_z80::{Bus as BusZ80, Cpu as CpuZ80};

use super::chips::{
    Adc0834, ClipRect, CoinImpulse, Pit8254, TileSet, TrackballState, Upd4701, X1001, X1001Config,
    X1010Wrap, X1012, decode_seta_16x16_4bpp_split, decode_seta_tilemap_4bpp,
    decode_seta_tilemap_6bpp, decode_tiles_bitplanes, interleave_24bit_byte_word_swap,
    interleave_24bit_three_bytes, right_stick_to_rotary12, xrgb555_to_rgba,
};
use super::seta1_roms::{self, ContinueChunk};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Driver identifier matching [`seta1_roms::DRIVER_ID`].
pub const DRIVER_ID: &str = seta1_roms::DRIVER_ID;

/// Driver factory registered in the Seta family registry.
pub const DRIVER_FACTORY: DriverFactory = DriverFactory {
    driver_id: DRIVER_ID,
    family_name: "Seta 1 (Daioh / Blandia / Gundhara / Zing Zing Zip)",
    create: create_driver,
};

/// Memory-map layout class inside `seta.cpp`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MapKind {
    Atehate,
    Blandia,
    Blandiap,
    Blockcar,
    Blockcarb,
    Daioh,
    Daiohp,
    Drgnunit,
    Extdwnhl,
    Jjsquawb,
    Kamenrid,
    Keroppi,
    Krzybowl,
    Madshark,
    Madsharkbl,
    Magspeed,
    Msgundam,
    Msgundamb,
    Oisipuzl,
    Orbs,
    Pairlove,
    Rezon,
    Setaroul,
    Thunderl,
    Thunderlbl,
    Triplfun,
    Umanclub,
    Utoukond,
    Wiggie,
    Wits,
    Wrofaero,
    Zingzip,
    Zingzipbl,
    Zombraid,
    Crazyfgt,
    Jockeyc,
    Inttoote,
}

/// Palette architecture inside `seta.cpp`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PalKind {
    Direct512,
    Direct1024,
    Direct1536,
    Blandia,
    Gundhara,
    Jjsquawk,
    Zingzip,
    Prom512,
}

/// IRQ scheduling mode inside `seta.cpp`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum IrqKind {
    /// Scanline 240: IPL 1 HOLD, scanline 112: IPL 2 HOLD.
    Int1And2Hold,
    /// Scanline 240: IPL 2 ASSERT, scanline 112: IPL 4 ASSERT.
    Int2And4Assert,
    /// VBlank (240): IPL 2 ASSERT.
    Vbl2Assert,
    /// VBlank (240): IPL 2 HOLD.
    Vbl2Hold,
    /// VBlank (240): IPL 3 ASSERT.
    Vbl3Assert,
    /// VBlank (240): IPL 3 HOLD.
    Vbl3Hold,
    /// VBlank (240): IPL 6 HOLD (`zingzipbl`).
    Vbl6Hold,
    /// VBlank (240): IPL 1 ASSERT (`crazyfgt`).
    Vbl1Assert,
    /// `setaroul` (every 32 lines IPL 1 HOLD, line 248 IPL 2 HOLD).
    Setaroul,
    /// `jockeyc` / `inttoote` multi-line HOLD IRQs.
    Jockeyc,
}

/// Sound subsystem architecture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SoundKind {
    /// Direct 68k X1-010 (16 MHz or 14.318 MHz).
    X1010Direct,
    /// Direct 68k X1-010 with 256 KiB upper bank (`blandia`, `eightfrc`).
    X1010Bank256k,
    /// Direct 68k X1-010 with 512 KiB upper bank (`zombraid`).
    X1010Bank512k,
    /// Direct 68k Oki6295 (`triplfun`, `zingzipbl`, `madsharkbl`).
    OkiDirect,
    /// Direct 68k YM3812 + Oki6295 (`crazyfgt`).
    Ym3812OkiDirect,
    /// Z80 + YM3438 + X1-010 (`utoukond`).
    Z80Ym3438X1010,
    /// Z80 + YM2151 + Oki6295 (`blockcarb`).
    Z80Ym2151Oki,
    /// Z80 + YM2151 (`thunderlbl`).
    Z80Ym2151,
    /// Z80 + Oki6295 (`wiggie`, `superbar`).
    Z80Oki,
}

/// Tilemap GFX decode scheme.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LayerGfxKind {
    None,
    /// Single 4bpp layer (`drgnunit`, `stg`, `qzkklogy`, `jockeyc`).
    Single4bpp,
    /// Single 8bpp layer (`setaroul`).
    Single8bpp,
    /// Two 4bpp layers (`daioh`, `msgundam`, `kamenrid`, `magspeed`, `rezon`, `eightfrc`, `oisipuzl`, `triplfun`, `utoukond`, `wrofaero`).
    Dual4bppMsgundam,
    /// Two 6bpp layers with `blandia` colorbases (`blandia`, `blandiap`, `crazyfgt`).
    Dual6bppBlandia,
    /// Two 6bpp layers with `jjsquawk` colorbases (`gundhara`, `zombraid`, `jjsquawk`, `madshark`, `madsharkbl`).
    Dual6bppJjsquawk,
    /// Two 6bpp layers with `jjsquawkb` split layout (`jjsquawkb`, `simpsonjr`).
    Dual6bppJjsquawkb,
    /// Layer 0 = 6bpp + Layer 1 = 4bpp (`zingzip`, `extdwnhl`, `sokonuke`).
    DualZingzip,
    /// `zingzipbl` custom 6bpp + 4bpp layout from `"gfxtemp"`.
    DualZingzipbl,
}

/// Complete static hardware descriptor for a Seta 1 set.
#[derive(Clone, Copy, Debug)]
struct BoardSpec {
    map: MapKind,
    pal: PalKind,
    irq: IrqKind,
    sound: SoundKind,
    layers: LayerGfxKind,
    main_hz: u32,
    snd_hz: u32,
    oki_hz: u32,
    has_pit: bool,
    buffer_sprites_eof: bool,
    tnzs_eof: bool,
    vis_x: (usize, usize),
    vis_y: (usize, usize),
    fg_x: (i32, i32),
    fg_y: (i32, i32),
    l0_x: [i32; 2],
    l1_x: [i32; 2],
    joy_type1: bool,
    default_dsw: u16,
    is_gundhara: bool,
    is_krzybowl: bool,
    is_zombraid: bool,
    is_daioh: bool,
    is_wiggie: bool,
    is_superbar: bool,
    is_inttoote: bool,
    is_pairlove: bool,
}

impl BoardSpec {
    fn from_shortname(name: &str) -> Self {
        // Defaults shared by the majority of 16 MHz dual-layer Seta 1 boards
        let mut s = Self {
            map: MapKind::Zingzip,
            pal: PalKind::Direct1536,
            irq: IrqKind::Int1And2Hold,
            sound: SoundKind::X1010Direct,
            layers: LayerGfxKind::Dual4bppMsgundam,
            main_hz: 16_000_000,
            snd_hz: 16_000_000,
            oki_hz: 1_000_000,
            has_pit: false,
            buffer_sprites_eof: false,
            tnzs_eof: false,
            vis_x: (0, 383),
            vis_y: (8, 247),
            fg_x: (0, 0),
            fg_y: (-0x12, 0x0E),
            l0_x: [-2, -2],
            l1_x: [-2, -2],
            joy_type1: true,
            default_dsw: 0xFFFF,
            is_gundhara: false,
            is_krzybowl: false,
            is_zombraid: false,
            is_daioh: false,
            is_wiggie: false,
            is_superbar: false,
            is_inttoote: false,
            is_pairlove: false,
        };

        match name {
            "daioh" | "daioha" => {
                s.map = MapKind::Daioh;
                s.is_daioh = true;
                s.default_dsw = 0xFF7F;
            }
            "daiohp" | "daiohp2" | "daiohp3" => {
                s.map = MapKind::Daiohp;
                s.is_daioh = true;
                s.default_dsw = 0xFF7F;
            }
            "blandia" => {
                s.map = MapKind::Blandia;
                s.pal = PalKind::Blandia;
                s.irq = IrqKind::Int2And4Assert;
                s.sound = SoundKind::X1010Bank256k;
                s.layers = LayerGfxKind::Dual6bppBlandia;
                s.buffer_sprites_eof = true;
                s.fg_x = (8, 0);
                s.l0_x = [6, -2];
                s.l1_x = [6, -2];
                s.joy_type1 = false;
            }
            "blandiap" => {
                s.map = MapKind::Blandiap;
                s.pal = PalKind::Blandia;
                s.irq = IrqKind::Int2And4Assert;
                s.sound = SoundKind::X1010Bank256k;
                s.layers = LayerGfxKind::Dual6bppBlandia;
                s.buffer_sprites_eof = true;
                s.fg_x = (8, 0);
                s.l0_x = [6, -2];
                s.l1_x = [6, -2];
                s.joy_type1 = false;
            }
            "gundhara" | "gundharac" => {
                s.map = MapKind::Wrofaero;
                s.pal = PalKind::Gundhara;
                s.irq = IrqKind::Int1And2Hold;
                s.layers = LayerGfxKind::Dual6bppJjsquawk;
                s.has_pit = true;
                s.l0_x = [0, 0];
                s.l1_x = [0, 0];
                s.is_gundhara = true;
            }
            "zombraid" | "zombraidp" | "zombraidpj" => {
                s.map = MapKind::Zombraid;
                s.pal = PalKind::Gundhara;
                s.irq = IrqKind::Int1And2Hold;
                s.sound = SoundKind::X1010Bank512k;
                s.layers = LayerGfxKind::Dual6bppJjsquawk;
                s.is_zombraid = true;
                s.default_dsw = 0xFFFD;
            }
            "krzybowl" => {
                s.map = MapKind::Krzybowl;
                s.pal = PalKind::Direct512;
                s.irq = IrqKind::Int1And2Hold;
                s.layers = LayerGfxKind::None;
                s.main_hz = 14_318_181;
                s.snd_hz = 14_318_181;
                s.vis_x = (8, 311);
                s.fg_y = (-0x06, 0x0E);
                s.is_krzybowl = true;
            }
            "zingzip" => {
                s.map = MapKind::Zingzip;
                s.pal = PalKind::Zingzip;
                s.irq = IrqKind::Vbl3Hold;
                s.layers = LayerGfxKind::DualZingzip;
                s.l0_x = [-2, -1];
                s.l1_x = [-2, -1];
            }
            "zingzipbl" => {
                s.map = MapKind::Zingzipbl;
                s.pal = PalKind::Zingzip;
                s.irq = IrqKind::Vbl6Hold;
                s.sound = SoundKind::OkiDirect;
                s.layers = LayerGfxKind::DualZingzipbl;
                s.l0_x = [-2, -1];
                s.l1_x = [-2, -1];
            }
            "eightfrc" => {
                s.map = MapKind::Zingzip;
                s.pal = PalKind::Direct1536;
                s.irq = IrqKind::Int1And2Hold;
                s.sound = SoundKind::X1010Bank256k;
                s.vis_y = (16, 239);
                s.fg_x = (4, 3);
                s.l0_x = [0, 0];
                s.l1_x = [0, 0];
            }
            "extdwnhl" | "sokonuke" => {
                s.map = MapKind::Extdwnhl;
                s.pal = PalKind::Zingzip;
                s.layers = LayerGfxKind::DualZingzip;
                s.vis_x = (0, 319);
            }
            "jjsquawk" | "jjsquawko" | "jjsquawkb2" => {
                s.map = MapKind::Zingzip;
                s.pal = PalKind::Jjsquawk;
                s.layers = LayerGfxKind::Dual6bppJjsquawk;
                s.fg_x = (1, 1);
                s.l0_x = [-1, -1];
                s.l1_x = [-1, -1];
                s.joy_type1 = false;
            }
            "jjsquawkb" | "simpsonjr" => {
                s.map = MapKind::Jjsquawb;
                s.pal = PalKind::Jjsquawk;
                s.layers = LayerGfxKind::Dual6bppJjsquawkb;
                s.fg_x = (1, 1);
                s.l0_x = [-1, -1];
                s.l1_x = [-1, -1];
                s.joy_type1 = false;
            }
            "kamenrid" => {
                s.map = MapKind::Kamenrid;
                s.irq = IrqKind::Vbl2Assert;
                s.has_pit = true;
                s.joy_type1 = false;
            }
            "madshark" => {
                s.map = MapKind::Madshark;
                s.pal = PalKind::Jjsquawk;
                s.irq = IrqKind::Vbl2Assert;
                s.layers = LayerGfxKind::Dual6bppJjsquawk;
                s.has_pit = true;
                s.vis_y = (16, 239);
                s.l0_x = [0, 0];
                s.l1_x = [0, 0];
            }
            "madsharkbl" => {
                s.map = MapKind::Madsharkbl;
                s.pal = PalKind::Jjsquawk;
                s.irq = IrqKind::Vbl2Assert;
                s.sound = SoundKind::OkiDirect;
                s.layers = LayerGfxKind::Dual6bppJjsquawk;
                s.vis_y = (16, 239);
                s.l0_x = [0, 0];
                s.l1_x = [0, 0];
            }
            "magspeed" => {
                s.map = MapKind::Magspeed;
                s.irq = IrqKind::Vbl2Assert;
                s.has_pit = true;
                s.l0_x = [0, -2];
                s.l1_x = [0, -2];
            }
            "msgundam" | "msgundam1" => {
                s.map = MapKind::Msgundam;
                s.irq = IrqKind::Vbl2Assert;
                s.has_pit = true;
                s.buffer_sprites_eof = true;
                s.joy_type1 = false;
            }
            "msgundamb" => {
                s.map = MapKind::Msgundamb;
                s.irq = IrqKind::Vbl2Assert;
                s.has_pit = true;
                s.buffer_sprites_eof = true;
                s.joy_type1 = false;
            }
            "oisipuzl" => {
                s.map = MapKind::Oisipuzl;
                s.vis_x = (0, 319);
                s.vis_y = (16, 239);
                s.fg_x = (1, 1);
                s.l0_x = [-1, -1];
                s.l1_x = [-1, -1];
                s.joy_type1 = false;
            }
            "triplfun" | "triplfunk" => {
                s.map = MapKind::Triplfun;
                s.irq = IrqKind::Vbl3Hold;
                s.sound = SoundKind::OkiDirect;
                s.oki_hz = 792_000;
                s.vis_x = (0, 319);
                s.vis_y = (16, 239);
                s.fg_x = (1, 1);
                s.l0_x = [-1, -1];
                s.l1_x = [-1, -1];
                s.joy_type1 = false;
            }
            "rezon" | "rezono" => {
                s.map = MapKind::Rezon;
                s.irq = IrqKind::Vbl2Assert;
                s.joy_type1 = false;
            }
            "wrofaero" | "daiohc" => {
                s.map = MapKind::Wrofaero;
                s.irq = IrqKind::Vbl2Hold;
                s.has_pit = true;
                s.l0_x = [0, 0];
                s.l1_x = [0, 0];
            }
            "utoukond" => {
                s.map = MapKind::Utoukond;
                s.sound = SoundKind::Z80Ym3438X1010;
                s.vis_y = (16, 239);
                s.l0_x = [0, -2];
                s.l1_x = [0, -2];
                s.joy_type1 = false;
            }
            "drgnunit" | "stg" | "qzkklogy" | "qzkklgy2" => {
                s.map = MapKind::Drgnunit;
                s.pal = PalKind::Direct512;
                s.layers = LayerGfxKind::Single4bpp;
                s.main_hz = 8_000_000;
                s.buffer_sprites_eof = true;
                match name {
                    "drgnunit" => {
                        s.fg_x = (2, 2);
                        s.l0_x = [-2, -2];
                    }
                    "stg" => {
                        s.fg_x = (0, 0);
                        s.l0_x = [-2, -2];
                    }
                    "qzkklogy" => {
                        s.fg_x = (1, 1);
                        s.l0_x = [-1, -1];
                    }
                    _ => {
                        s.fg_x = (0, 0);
                        s.l0_x = [-3, -1];
                    }
                }
            }
            "atehate" => {
                s.map = MapKind::Atehate;
                s.pal = PalKind::Direct512;
                s.layers = LayerGfxKind::None;
            }
            "orbs" => {
                s.map = MapKind::Orbs;
                s.pal = PalKind::Direct512;
                s.layers = LayerGfxKind::None;
                s.main_hz = 7_159_090;
                s.snd_hz = 14_318_181;
                s.vis_x = (8, 311);
            }
            "keroppi" | "keroppij" => {
                s.map = MapKind::Keroppi;
                s.pal = PalKind::Direct512;
                s.layers = LayerGfxKind::None;
                s.main_hz = 7_159_090;
                s.snd_hz = 14_318_180;
                s.vis_x = (0, 319);
            }
            "blockcar" => {
                s.map = MapKind::Blockcar;
                s.pal = PalKind::Direct512;
                s.irq = IrqKind::Vbl3Assert;
                s.layers = LayerGfxKind::None;
                s.main_hz = 8_000_000;
            }
            "blockcarb" => {
                s.map = MapKind::Blockcarb;
                s.pal = PalKind::Direct512;
                s.irq = IrqKind::Vbl3Assert;
                s.sound = SoundKind::Z80Ym2151Oki;
                s.layers = LayerGfxKind::None;
                s.main_hz = 8_000_000;
            }
            "thunderl" | "thunderla" => {
                s.map = MapKind::Thunderl;
                s.pal = PalKind::Direct512;
                s.irq = IrqKind::Vbl2Assert;
                s.layers = LayerGfxKind::None;
                s.main_hz = 8_000_000;
            }
            "thunderlbl" | "thunderlbl2" => {
                s.map = MapKind::Thunderlbl;
                s.pal = PalKind::Direct512;
                s.irq = IrqKind::Vbl2Assert;
                s.sound = SoundKind::Z80Ym2151;
                s.layers = LayerGfxKind::None;
                s.main_hz = 8_000_000;
            }
            "wiggie" | "superbar" => {
                s.map = MapKind::Wiggie;
                s.pal = PalKind::Direct512;
                s.irq = IrqKind::Vbl2Assert;
                s.sound = SoundKind::Z80Oki;
                s.layers = LayerGfxKind::None;
                s.main_hz = 8_000_000;
                s.is_wiggie = name == "wiggie";
                s.is_superbar = name == "superbar";
                if name == "wiggie" {
                    s.default_dsw = 0xE9FF;
                }
            }
            "wits" => {
                s.map = MapKind::Wits;
                s.pal = PalKind::Direct512;
                s.irq = IrqKind::Vbl2Assert;
                s.layers = LayerGfxKind::None;
                s.main_hz = 8_000_000;
            }
            "umanclub" | "neobattl" => {
                s.map = MapKind::Umanclub;
                s.pal = PalKind::Direct512;
                s.irq = IrqKind::Vbl3Hold;
                s.layers = LayerGfxKind::None;
            }
            "pairlove" => {
                s.map = MapKind::Pairlove;
                s.pal = PalKind::Direct1024;
                s.layers = LayerGfxKind::None;
                s.main_hz = 8_000_000;
                s.is_pairlove = true;
            }
            "crazyfgt" => {
                s.map = MapKind::Crazyfgt;
                s.pal = PalKind::Gundhara;
                s.irq = IrqKind::Vbl1Assert;
                s.sound = SoundKind::Ym3812OkiDirect;
                s.oki_hz = 1_108_405;
                s.layers = LayerGfxKind::Dual6bppBlandia;
                s.vis_y = (16, 239);
                s.l0_x = [0, -2];
                s.l1_x = [0, -2];
                s.joy_type1 = false;
                s.default_dsw = 0xFF3F;
            }
            "setaroul" | "setaroula" | "setaroulm" => {
                s.map = MapKind::Setaroul;
                s.pal = PalKind::Prom512;
                s.irq = IrqKind::Setaroul;
                s.layers = LayerGfxKind::Single8bpp;
                s.main_hz = 8_000_000;
                s.tnzs_eof = true;
                s.fg_x = (0, 7);
                s.l0_x = [0, 5];
            }
            "jockeyc" | "inttoote2" | "spkings" | "gderby" => {
                s.map = MapKind::Jockeyc;
                s.pal = PalKind::Prom512;
                s.irq = IrqKind::Jockeyc;
                s.layers = LayerGfxKind::Single4bpp;
                s.fg_y = (-0x12 + 8, 0x0E);
                s.l0_x = [126, -2];
            }
            "inttoote" => {
                s.map = MapKind::Inttoote;
                s.pal = PalKind::Prom512;
                s.irq = IrqKind::Jockeyc;
                s.layers = LayerGfxKind::Single4bpp;
                s.fg_y = (-0x12 + 8, 0x0E);
                s.l0_x = [0, -2];
                s.is_inttoote = true;
            }
            _ => {}
        }
        s
    }
}

/// Hardware bus state for Seta 1 boards.
struct Seta1Hw {
    spec: BoardSpec,
    main_rom: Vec<u8>,
    z80_rom: Vec<u8>,
    x1_rom_full: Vec<u8>,
    oki_rom_full: Vec<u8>,
    oki_rom_window: Vec<u8>,
    proms: Vec<u8>,

    main_ram: Vec<u8>,
    ram2: Vec<u8>,
    nvram: Vec<u8>,
    z80_ram: Vec<u8>,
    pal1: Vec<u16>,
    pal2: Vec<u16>,
    pal_scratch: Vec<u16>,
    spr_scratch: Vec<u16>,

    spritegen: X1001,
    layer0: X1012,
    layer1: X1012,
    x1snd: X1010Wrap,
    oki: Oki6295,
    ym3438: Ym2612,
    ym2151: Ym2151,
    ym3812: Opl,
    pit: Pit8254,
    upd1: Upd4701,
    upd2: Upd4701,
    adc: Adc0834,
    ds2430a: Ds2430a,
    m68k_at: u64,

    vregs: u8,
    samples_bank: u8,
    oki_bank: u8,
    /// The tilemaps flip opposite to the sprites (MAME `set_tilemaps_flip(1)`).
    tilemaps_flip: bool,
    setaroul_led: u8,
    setaroul_mux: u8,
    jockeyc_mux: u16,
    inttoote_700000: Vec<u16>,
    thunderl_prot: u16,
    keroppi_prot_cnt: usize,
    pairlove_prot: Vec<u16>,
    pairlove_prot_old: Vec<u16>,
    soundlatch: u8,
    z80_nmi_pending: bool,
    z80_int_line: bool,

    irq_assert_mask: u8,
    irq_hold_mask: u8,

    // Live inputs
    in_p1: u16,
    in_p2: u16,
    in_p3: u16,
    in_p4: u16,
    in_coins: u16,
    in_extra: u16,
    in_dsw: u16,
    track1: TrackballState,
    track2: TrackballState,

    // Native-rate sound accumulation buffers
    x1_buf: Vec<i16>,
    oki_buf: Vec<i16>,
    fm_buf: Vec<i16>,
    audio_frac_x1: u64,
    audio_frac_oki: u64,
    audio_frac_fm: u64,
}

impl Seta1Hw {
    fn new(spec: BoardSpec, rom_set: &LoadedRomSet) -> Self {
        let short = rom_set.desc.shortname;
        let conts = seta1_roms::continue_chunks(short);

        let mut main_rom = reconstruct_region(rom_set, "maincpu", conts);
        if spec.is_wiggie || spec.is_superbar {
            descramble_wiggie(&mut main_rom);
        }
        if spec.is_inttoote && main_rom.len() >= 0x4E00 {
            // MAME init_inttoote code patches
            main_rom[0x4DE0] = 0x4E;
            main_rom[0x4DE1] = 0x71;
            main_rom[0x4DE2] = 0x4E;
            main_rom[0x4DE3] = 0x71;
            main_rom[0x368A] = 0x50;
            main_rom[0x368B] = 0xF9;
        }

        let z80_rom = rom_set.region("audiocpu").map(<[u8]>::to_vec).unwrap_or_default();
        let x1_rom_full = reconstruct_region(rom_set, "x1snd", conts);
        let oki_rom_full = rom_set.region("oki").map(<[u8]>::to_vec).unwrap_or_default();
        let mut oki_rom_window = vec![0u8; 0x40000];
        if !oki_rom_full.is_empty() {
            let n = oki_rom_full.len().min(0x40000);
            oki_rom_window[..n].copy_from_slice(&oki_rom_full[..n]);
        }
        let proms = rom_set.region("proms").map(<[u8]>::to_vec).unwrap_or_default();

        let main_ram_size = match spec.map {
            MapKind::Atehate => 0x100000,
            MapKind::Extdwnhl => 0x40000,
            MapKind::Blandia
            | MapKind::Blandiap
            | MapKind::Zingzip
            | MapKind::Wrofaero
            | MapKind::Zombraid
            | MapKind::Jjsquawb => 0x20000,
            _ => 0x10000,
        };

        let pal1_len = match spec.pal {
            PalKind::Direct512 | PalKind::Prom512 => 0x200,
            PalKind::Direct1024 => 0x400,
            _ => 0x600,
        };
        let pal2_len = if spec.pal == PalKind::Blandia { 0x600 } else { 0 };

        let mut x1001_cfg = X1001Config {
            fg_flipxoffs: spec.fg_x.0,
            fg_noflipxoffs: spec.fg_x.1,
            fg_flipyoffs: spec.fg_y.0,
            fg_noflipyoffs: spec.fg_y.1,
            bg_flipxoffs: 0,
            bg_noflipxoffs: 0,
            bg_flipyoffs: 1,
            bg_noflipyoffs: -1,
            colorbase: 0,
            spritelimit: 0x1FF,
            transpen: 0,
        };
        if spec.map == MapKind::Setaroul {
            x1001_cfg.colorbase = 0;
        }

        let mut x1snd = X1010Wrap::new(spec.snd_hz, &x1_rom_full);
        if spec.sound == SoundKind::X1010Bank256k {
            x1snd.set_bank_256k_hi(0, &x1_rom_full);
        } else if spec.sound == SoundKind::X1010Bank512k {
            x1snd.set_bank_512k_hi(1, &x1_rom_full);
        }

        let mut oki = Oki6295::new(true);
        oki.set_pin7(true);

        let mut ds2430a = Ds2430a::new(rom_set.region("eeprom").unwrap_or(&[]));
        ds2430a.reset_protocol();

        let mut hw = Self {
            spec,
            main_rom,
            z80_rom,
            x1_rom_full,
            oki_rom_full,
            oki_rom_window,
            proms,
            main_ram: vec![0; main_ram_size],
            ram2: vec![0; 0x10000],
            nvram: vec![0; 0x10000],
            z80_ram: vec![0; 0x1000],
            pal1: vec![0; pal1_len],
            pal2: vec![0; pal2_len],
            pal_scratch: vec![0; 0x8000],
            spr_scratch: vec![0; 0x8000],
            spritegen: X1001::new(x1001_cfg),
            layer0: X1012::new(spec.l0_x),
            layer1: X1012::new(spec.l1_x),
            x1snd,
            oki,
            ym3438: Ym2612::new_ym3438(),
            ym2151: Ym2151::new(),
            ym3812: Opl::ym3812(),
            pit: Pit8254::new(),
            upd1: Upd4701::new(),
            upd2: Upd4701::new(),
            adc: Adc0834::new(),
            ds2430a,
            m68k_at: 0,
            vregs: 0,
            samples_bank: 0,
            oki_bank: 0,
            tilemaps_flip: matches!(spec.map, MapKind::Oisipuzl | MapKind::Triplfun),
            setaroul_led: 0x80,
            setaroul_mux: 0,
            jockeyc_mux: 0,
            inttoote_700000: vec![0; 0x81],
            thunderl_prot: 0,
            keroppi_prot_cnt: 0,
            pairlove_prot: vec![0; 0x100],
            pairlove_prot_old: vec![0; 0x100],
            soundlatch: 0,
            z80_nmi_pending: false,
            z80_int_line: false,
            irq_assert_mask: 0,
            irq_hold_mask: 0,
            in_p1: 0xFFFF,
            in_p2: 0xFFFF,
            in_p3: 0xFFFF,
            in_p4: 0xFFFF,
            in_coins: 0xFFFF,
            in_extra: 0xFFFF,
            in_dsw: spec.default_dsw,
            track1: TrackballState::default(),
            track2: TrackballState::default(),
            x1_buf: Vec::with_capacity(1200),
            oki_buf: Vec::with_capacity(600),
            fm_buf: Vec::with_capacity(2000),
            audio_frac_x1: 0,
            audio_frac_oki: 0,
            audio_frac_fm: 0,
        };
        hw.reset_preserve_nvram();
        hw
    }

    fn reset_preserve_nvram(&mut self) {
        self.main_ram.fill(0);
        self.ram2.fill(0);
        self.z80_ram.fill(0);
        self.pal1.fill(0);
        self.pal2.fill(0);
        self.pal_scratch.fill(0);
        self.spr_scratch.fill(0);
        self.spritegen.reset();
        self.layer0.reset();
        self.layer1.reset();
        self.x1snd.reset();
        self.oki.reset();
        self.oki.set_pin7(true);
        self.ym3438.reset();
        self.ym2151.reset();
        self.ym3812.reset();
        self.pit.reset();
        self.upd1.reset();
        self.upd2.reset();
        self.adc.reset();
        self.ds2430a.reset_protocol();
        self.m68k_at = 0;
        self.vregs = 0;
        self.samples_bank = 0;
        self.oki_bank = 0;
        self.tilemaps_flip = matches!(self.spec.map, MapKind::Oisipuzl | MapKind::Triplfun);
        self.setaroul_led = 0x80;
        self.setaroul_mux = 0;
        self.jockeyc_mux = 0;
        self.inttoote_700000.fill(0);
        self.thunderl_prot = 0;
        self.keroppi_prot_cnt = 0;
        self.pairlove_prot.fill(0);
        self.pairlove_prot_old.fill(0);
        self.soundlatch = 0;
        self.z80_nmi_pending = false;
        self.z80_int_line = false;
        self.irq_assert_mask = 0;
        self.irq_hold_mask = 0;
        self.audio_frac_x1 = 0;
        self.audio_frac_oki = 0;
        self.audio_frac_fm = 0;
        if self.spec.sound == SoundKind::X1010Bank256k {
            self.x1snd.set_bank_256k_hi(0, &self.x1_rom_full);
        } else if self.spec.sound == SoundKind::X1010Bank512k {
            self.x1snd.set_bank_512k_hi(1, &self.x1_rom_full);
        }
    }

    #[inline]
    fn assert_irq(&mut self, level: u8) {
        if (1..=7).contains(&level) {
            self.irq_assert_mask |= 1 << level;
        }
    }

    #[inline]
    fn clear_irq(&mut self, level: u8) {
        if (1..=7).contains(&level) {
            self.irq_assert_mask &= !(1 << level);
            self.irq_hold_mask &= !(1 << level);
        }
    }

    #[inline]
    fn hold_irq(&mut self, level: u8) {
        if (1..=7).contains(&level) {
            self.irq_hold_mask |= 1 << level;
        }
    }

    #[inline]
    fn highest_irq(&self) -> u8 {
        let combined = self.irq_assert_mask | self.irq_hold_mask;
        for lvl in (1..=7u8).rev() {
            if (combined & (1 << lvl)) != 0 {
                return lvl;
            }
        }
        0
    }

    fn seta_vregs_w(&mut self, data: u8) {
        self.vregs = data;
        let new_bank = (data >> 3) & 0x07;
        if new_bank != self.samples_bank {
            self.samples_bank = new_bank;
            match self.spec.sound {
                SoundKind::X1010Bank256k => {
                    self.x1snd.set_bank_256k_hi(new_bank, &self.x1_rom_full);
                }
                SoundKind::X1010Bank512k => {
                    // zombraid: bank 0 maps to +0x80000 (same as bank 1)
                    let eff = if new_bank == 0 { 1 } else { new_bank };
                    self.x1snd.set_bank_512k_hi(eff, &self.x1_rom_full);
                }
                _ => {}
            }
        }
    }

    #[inline]
    fn seta_dsw_r(&self, offset: usize) -> u16 {
        if offset == 0 { (self.in_dsw >> 8) & 0xFF } else { self.in_dsw & 0xFF }
    }

    fn set_madsharkbl_oki_bank(&mut self, data: u8) {
        let bank = (((data >> 3) & 1) << 1) | ((data >> 2) & 1);
        self.oki_bank = bank;
        if !self.oki_rom_full.is_empty() {
            let start = (usize::from(bank) * 0x20000) % self.oki_rom_full.len();
            for i in 0..0x20000 {
                self.oki_rom_window[0x20000 + i] =
                    self.oki_rom_full[(start + i) % self.oki_rom_full.len()];
            }
        }
    }

    fn read_68k_word(&mut self, addr: u32) -> u16 {
        let a = addr & 0xFF_FFFE;
        match self.spec.map {
            MapKind::Daioh => self.read_daioh(a, false),
            MapKind::Daiohp => self.read_daioh(a, true),
            MapKind::Blandia => self.read_blandia(a),
            MapKind::Blandiap
            | MapKind::Rezon
            | MapKind::Zingzip
            | MapKind::Wrofaero
            | MapKind::Zombraid => self.read_zingzip_family(a),
            MapKind::Zingzipbl => self.read_zingzipbl(a),
            MapKind::Jjsquawb => self.read_jjsquawb(a),
            MapKind::Extdwnhl => self.read_extdwnhl(a),
            MapKind::Kamenrid | MapKind::Madshark | MapKind::Madsharkbl | MapKind::Magspeed => {
                self.read_pit_board(a)
            }
            MapKind::Msgundam | MapKind::Msgundamb => self.read_msgundam(a),
            MapKind::Oisipuzl | MapKind::Triplfun => self.read_oisipuzl(a),
            MapKind::Utoukond => self.read_utoukond(a),
            MapKind::Drgnunit
            | MapKind::Thunderl
            | MapKind::Thunderlbl
            | MapKind::Wits
            | MapKind::Wiggie => self.read_drgnunit_family(a),
            MapKind::Atehate => self.read_atehate(a),
            MapKind::Orbs
            | MapKind::Keroppi
            | MapKind::Krzybowl
            | MapKind::Blockcar
            | MapKind::Blockcarb
            | MapKind::Pairlove => self.read_orbs_family(a),
            MapKind::Umanclub => self.read_umanclub(a),
            MapKind::Crazyfgt => self.read_crazyfgt(a),
            MapKind::Setaroul => self.read_setaroul(a),
            MapKind::Jockeyc | MapKind::Inttoote => self.read_jockeyc(a),
        }
    }

    fn write_68k_word(&mut self, addr: u32, data: u16, mask: u16) {
        let a = addr & 0xFF_FFFE;
        match self.spec.map {
            MapKind::Daioh => self.write_daioh(a, data, mask, false),
            MapKind::Daiohp => self.write_daioh(a, data, mask, true),
            MapKind::Blandia => self.write_blandia(a, data, mask),
            MapKind::Blandiap
            | MapKind::Rezon
            | MapKind::Zingzip
            | MapKind::Wrofaero
            | MapKind::Zombraid => self.write_zingzip_family(a, data, mask),
            MapKind::Zingzipbl => self.write_zingzipbl(a, data, mask),
            MapKind::Jjsquawb => self.write_jjsquawb(a, data, mask),
            MapKind::Extdwnhl => self.write_extdwnhl(a, data, mask),
            MapKind::Kamenrid | MapKind::Madshark | MapKind::Madsharkbl | MapKind::Magspeed => {
                self.write_pit_board(a, data, mask)
            }
            MapKind::Msgundam | MapKind::Msgundamb => self.write_msgundam(a, data, mask),
            MapKind::Oisipuzl | MapKind::Triplfun => self.write_oisipuzl(a, data, mask),
            MapKind::Utoukond => self.write_utoukond(a, data, mask),
            MapKind::Drgnunit
            | MapKind::Thunderl
            | MapKind::Thunderlbl
            | MapKind::Wits
            | MapKind::Wiggie => self.write_drgnunit_family(a, data, mask),
            MapKind::Atehate => self.write_atehate(a, data, mask),
            MapKind::Orbs
            | MapKind::Keroppi
            | MapKind::Krzybowl
            | MapKind::Blockcar
            | MapKind::Blockcarb
            | MapKind::Pairlove => self.write_orbs_family(a, data, mask),
            MapKind::Umanclub => self.write_umanclub(a, data, mask),
            MapKind::Crazyfgt => self.write_crazyfgt(a, data, mask),
            MapKind::Setaroul => self.write_setaroul(a, data, mask),
            MapKind::Jockeyc | MapKind::Inttoote => self.write_jockeyc(a, data, mask),
        }
    }

    fn read_daioh(&mut self, a: u32, proto: bool) -> u16 {
        if proto {
            match a {
                0x000000..=0x0FFFFE => return read_be16(&self.main_rom, (a & 0x7FFFE) as usize),
                0x100000..=0x1FFFFE => {
                    return read_be16(&self.main_rom, (0x100000 + (a & 0x7FFFE)) as usize);
                }
                0x200000..=0x20FFFE => return read_be16(&self.main_ram, (a - 0x200000) as usize),
                _ => {}
            }
        } else {
            match a {
                0x000000..=0x0FFFFE => return read_be16(&self.main_rom, a as usize),
                0x100000..=0x10FFFE => return read_be16(&self.main_ram, (a - 0x100000) as usize),
                _ => {}
            }
        }
        match a {
            0x400000 => self.in_p1,
            0x400002 => self.in_p2,
            0x400004 => self.in_coins,
            0x500006 => self.in_extra,
            0x600000..=0x600002 => self.seta_dsw_r(((a - 0x600000) >> 1) as usize),
            0x700400..=0x700FFE => self.pal1[((a - 0x700400) >> 1) as usize],
            0x700000..=0x70FFFE => self.pal_scratch[((a - 0x700000) >> 1) as usize & 0x7FFF],
            0x800000..=0x803FFE => self.layer0.vram_r(((a - 0x800000) >> 1) as usize),
            0x880000..=0x883FFE => self.layer1.vram_r(((a - 0x880000) >> 1) as usize),
            0x900000..=0x900004 => self.layer0.vctrl_r(((a - 0x900000) >> 1) as usize),
            0x980000..=0x980004 => self.layer1.vctrl_r(((a - 0x980000) >> 1) as usize),
            0xA00000..=0xA005FE => self.spritegen.spriteylow_r16(((a - 0xA00000) >> 1) as usize),
            0xA00600..=0xA00606 => self.spritegen.spritectrl_r16(((a - 0xA00600) >> 1) as usize),
            0xB00000..=0xB03FFE => self.spritegen.spritecode_r16(((a - 0xB00000) >> 1) as usize),
            0xB04000..=0xB13FFE => self.spr_scratch[((a - 0xB04000) >> 1) as usize],
            0xC00000..=0xC03FFE => self.x1snd.word_r(((a - 0xC00000) >> 1) as usize),
            _ => 0xFFFF,
        }
    }

    fn write_daioh(&mut self, a: u32, data: u16, mask: u16, proto: bool) {
        if proto && (0x200000..=0x20FFFE).contains(&a) {
            write_be16(&mut self.main_ram, (a - 0x200000) as usize, data, mask);
            return;
        }
        if !proto && (0x100000..=0x10FFFE).contains(&a) {
            write_be16(&mut self.main_ram, (a - 0x100000) as usize, data, mask);
            return;
        }
        match a {
            0x500002 => {
                if (mask & 0x00FF) != 0 {
                    self.seta_vregs_w((data & 0xFF) as u8);
                }
            }
            0x700400..=0x700FFE => {
                let idx = ((a - 0x700400) >> 1) as usize;
                self.pal1[idx] = (self.pal1[idx] & !mask) | (data & mask);
            }
            0x700000..=0x70FFFE => {
                let idx = ((a - 0x700000) >> 1) as usize & 0x7FFF;
                self.pal_scratch[idx] = (self.pal_scratch[idx] & !mask) | (data & mask);
            }
            0x800000..=0x803FFE => self.layer0.vram_w(((a - 0x800000) >> 1) as usize, data, mask),
            0x880000..=0x883FFE => self.layer1.vram_w(((a - 0x880000) >> 1) as usize, data, mask),
            0x900000..=0x900004 => self.layer0.vctrl_w(((a - 0x900000) >> 1) as usize, data, mask),
            0x980000..=0x980004 => self.layer1.vctrl_w(((a - 0x980000) >> 1) as usize, data, mask),
            0xA00000..=0xA005FE => {
                self.spritegen.spriteylow_w16(((a - 0xA00000) >> 1) as usize, data, mask);
            }
            0xA00600..=0xA00606 => {
                self.spritegen.spritectrl_w16(((a - 0xA00600) >> 1) as usize, data, mask);
            }
            0xB00000..=0xB03FFE => {
                self.spritegen.spritecode_w16(((a - 0xB00000) >> 1) as usize, data, mask);
            }
            0xB04000..=0xB13FFE => {
                let idx = ((a - 0xB04000) >> 1) as usize;
                self.spr_scratch[idx] = (self.spr_scratch[idx] & !mask) | (data & mask);
            }
            0xC00000..=0xC03FFE => self.x1snd.word_w(((a - 0xC00000) >> 1) as usize, data, mask),
            _ => {}
        }
    }

    fn read_blandia(&mut self, a: u32) -> u16 {
        match a {
            0x000000..=0x1FFFFE => read_be16(&self.main_rom, a as usize),
            0x200000..=0x21FFFE => read_be16(&self.main_ram, (a - 0x200000) as usize),
            0x300000..=0x30FFFE => read_be16(&self.ram2, (a - 0x300000) as usize),
            0x400000 => self.in_p1,
            0x400002 => self.in_p2,
            0x400004 => self.in_coins,
            0x600000..=0x600002 => self.seta_dsw_r(((a - 0x600000) >> 1) as usize),
            0x700400..=0x700FFE => self.pal1[((a - 0x700400) >> 1) as usize],
            0x703C00..=0x7047FE => self.pal2[((a - 0x703C00) >> 1) as usize],
            0x700000..=0x7003FE => self.pal_scratch[((a - 0x700000) >> 1) as usize],
            0x800000..=0x8005FE => self.spritegen.spriteylow_r16(((a - 0x800000) >> 1) as usize),
            0x800600..=0x800606 => self.spritegen.spritectrl_r16(((a - 0x800600) >> 1) as usize),
            0x900000..=0x903FFE => self.spritegen.spritecode_r16(((a - 0x900000) >> 1) as usize),
            0xA00000..=0xA00004 => self.layer0.vctrl_r(((a - 0xA00000) >> 1) as usize),
            0xA80000..=0xA80004 => self.layer1.vctrl_r(((a - 0xA80000) >> 1) as usize),
            0xB00000..=0xB03FFE => self.layer0.vram_r(((a - 0xB00000) >> 1) as usize),
            0xB80000..=0xB83FFE => self.layer1.vram_r(((a - 0xB80000) >> 1) as usize),
            0xC00000..=0xC03FFE => self.x1snd.word_r(((a - 0xC00000) >> 1) as usize),
            _ => 0xFFFF,
        }
    }

    fn write_blandia(&mut self, a: u32, data: u16, mask: u16) {
        match a {
            0x200000..=0x21FFFE => {
                write_be16(&mut self.main_ram, (a - 0x200000) as usize, data, mask)
            }
            0x300000..=0x30FFFE => write_be16(&mut self.ram2, (a - 0x300000) as usize, data, mask),
            0x500002 => {
                if (mask & 0x00FF) != 0 {
                    self.seta_vregs_w((data & 0xFF) as u8);
                }
            }
            0x700400..=0x700FFE => {
                let idx = ((a - 0x700400) >> 1) as usize;
                self.pal1[idx] = (self.pal1[idx] & !mask) | (data & mask);
            }
            0x703C00..=0x7047FE => {
                let idx = ((a - 0x703C00) >> 1) as usize;
                self.pal2[idx] = (self.pal2[idx] & !mask) | (data & mask);
            }
            0x700000..=0x7003FE => {
                let idx = ((a - 0x700000) >> 1) as usize;
                self.pal_scratch[idx] = (self.pal_scratch[idx] & !mask) | (data & mask);
            }
            0x800000..=0x8005FE => {
                self.spritegen.spriteylow_w16(((a - 0x800000) >> 1) as usize, data, mask);
            }
            0x800600..=0x800606 => {
                self.spritegen.spritectrl_w16(((a - 0x800600) >> 1) as usize, data, mask);
            }
            0x900000..=0x903FFE => {
                self.spritegen.spritecode_w16(((a - 0x900000) >> 1) as usize, data, mask);
            }
            0xA00000..=0xA00004 => self.layer0.vctrl_w(((a - 0xA00000) >> 1) as usize, data, mask),
            0xA80000..=0xA80004 => self.layer1.vctrl_w(((a - 0xA80000) >> 1) as usize, data, mask),
            0xB00000..=0xB03FFE => self.layer0.vram_w(((a - 0xB00000) >> 1) as usize, data, mask),
            0xB80000..=0xB83FFE => self.layer1.vram_w(((a - 0xB80000) >> 1) as usize, data, mask),
            0xC00000..=0xC03FFE => self.x1snd.word_w(((a - 0xC00000) >> 1) as usize, data, mask),
            0xE00000 => self.clear_irq(2),
            0xF00000 => self.clear_irq(4),
            _ => {}
        }
    }

    fn read_zingzip_family(&mut self, a: u32) -> u16 {
        match a {
            0x000000..=0x1FFFFE => read_be16(&self.main_rom, a as usize),
            0x200000..=0x21FFFE => read_be16(&self.main_ram, (a - 0x200000) as usize),
            0x300000..=0x30FFFE => read_be16(&self.nvram, (a - 0x300000) as usize),
            0x400000 => self.in_p1,
            0x400002 => self.in_p2,
            0x400004 => self.in_coins,
            0x600000..=0x600002 => self.seta_dsw_r(((a - 0x600000) >> 1) as usize),
            0x700400..=0x700FFE => self.pal1[((a - 0x700400) >> 1) as usize],
            0x703C00..=0x7047FE if self.spec.map == MapKind::Blandiap => {
                self.pal2[((a - 0x703C00) >> 1) as usize]
            }
            0x700000..=0x70FFFE => self.pal_scratch[((a - 0x700000) >> 1) as usize & 0x7FFF],
            0x800000..=0x803FFE => self.layer0.vram_r(((a - 0x800000) >> 1) as usize),
            0x880000..=0x883FFE => self.layer1.vram_r(((a - 0x880000) >> 1) as usize),
            0x900000..=0x900004 => self.layer0.vctrl_r(((a - 0x900000) >> 1) as usize),
            0x980000..=0x980004 => self.layer1.vctrl_r(((a - 0x980000) >> 1) as usize),
            0xA00000..=0xA005FE => self.spritegen.spriteylow_r16(((a - 0xA00000) >> 1) as usize),
            0xA00600..=0xA00606 => self.spritegen.spritectrl_r16(((a - 0xA00600) >> 1) as usize),
            0xB00000..=0xB03FFE => self.spritegen.spritecode_r16(((a - 0xB00000) >> 1) as usize),
            0xC00000..=0xC03FFE => self.x1snd.word_r(((a - 0xC00000) >> 1) as usize),
            0xF00002 if self.spec.map == MapKind::Zombraid => u16::from(self.adc.do_r()),
            _ => 0xFFFF,
        }
    }

    fn write_zingzip_family(&mut self, a: u32, data: u16, mask: u16) {
        match a {
            0x200000..=0x21FFFE => {
                write_be16(&mut self.main_ram, (a - 0x200000) as usize, data, mask)
            }
            0x300000..=0x30FFFE => write_be16(&mut self.nvram, (a - 0x300000) as usize, data, mask),
            0x500002 => {
                if (mask & 0x00FF) != 0 {
                    self.seta_vregs_w((data & 0xFF) as u8);
                }
            }
            0x500004 if self.spec.map == MapKind::Rezon => self.clear_irq(2),
            0x700400..=0x700FFE => {
                let idx = ((a - 0x700400) >> 1) as usize;
                self.pal1[idx] = (self.pal1[idx] & !mask) | (data & mask);
            }
            0x703C00..=0x7047FE if self.spec.map == MapKind::Blandiap => {
                let idx = ((a - 0x703C00) >> 1) as usize;
                self.pal2[idx] = (self.pal2[idx] & !mask) | (data & mask);
            }
            0x700000..=0x70FFFE => {
                let idx = ((a - 0x700000) >> 1) as usize & 0x7FFF;
                self.pal_scratch[idx] = (self.pal_scratch[idx] & !mask) | (data & mask);
            }
            0x800000..=0x803FFE => self.layer0.vram_w(((a - 0x800000) >> 1) as usize, data, mask),
            0x880000..=0x883FFE => self.layer1.vram_w(((a - 0x880000) >> 1) as usize, data, mask),
            0x900000..=0x900004 => self.layer0.vctrl_w(((a - 0x900000) >> 1) as usize, data, mask),
            0x980000..=0x980004 => self.layer1.vctrl_w(((a - 0x980000) >> 1) as usize, data, mask),
            0xA00000..=0xA005FE => {
                self.spritegen.spriteylow_w16(((a - 0xA00000) >> 1) as usize, data, mask);
            }
            0xA00600..=0xA00606 => {
                self.spritegen.spritectrl_w16(((a - 0xA00600) >> 1) as usize, data, mask);
            }
            0xB00000..=0xB03FFE => {
                self.spritegen.spritecode_w16(((a - 0xB00000) >> 1) as usize, data, mask);
            }
            0xC00000..=0xC03FFE => self.x1snd.word_w(((a - 0xC00000) >> 1) as usize, data, mask),
            0xD00000..=0xD00006 if self.spec.map == MapKind::Wrofaero => {
                if (mask & 0x00FF) != 0 {
                    self.pit.write(((a - 0xD00000) >> 1) as usize, (data & 0xFF) as u8);
                }
            }
            0xE00000 if self.spec.map == MapKind::Blandiap => self.clear_irq(2),
            0xF00000 => match self.spec.map {
                MapKind::Blandiap | MapKind::Wrofaero => self.clear_irq(4),
                MapKind::Zombraid => {
                    self.adc.cs_w((data & 4) != 0);
                    self.adc.di_w((data & 2) != 0);
                    self.adc.clk_w((data & 1) != 0);
                }
                _ => {}
            },
            _ => {}
        }
    }

    fn read_zingzipbl(&mut self, a: u32) -> u16 {
        match a {
            0x000000..=0x07FFFE => read_be16(&self.main_rom, a as usize),
            0x200000..=0x20FFFE => read_be16(&self.main_ram, (a - 0x200000) as usize),
            0x700400..=0x700FFE => self.pal1[((a - 0x700400) >> 1) as usize],
            0x800000..=0x803FFE => self.layer0.vram_r(((a - 0x800000) >> 1) as usize),
            0x880000..=0x883FFE => self.layer1.vram_r(((a - 0x880000) >> 1) as usize),
            0x902000 => u16::from(self.oki.read_status()),
            0x902010..=0x902012 => self.seta_dsw_r(((a - 0x902010) >> 1) as usize),
            0x902014 => self.in_p1,
            0x902016 => self.in_p2,
            0xA00000..=0xA005FE => self.spritegen.spriteylow_r16(((a - 0xA00000) >> 1) as usize),
            0xA00600..=0xA00606 => self.spritegen.spritectrl_r16(((a - 0xA00600) >> 1) as usize),
            0xB00000..=0xB03FFE => self.spritegen.spritecode_r16(((a - 0xB00000) >> 1) as usize),
            _ => 0xFFFF,
        }
    }

    fn write_zingzipbl(&mut self, a: u32, data: u16, mask: u16) {
        match a {
            0x200000..=0x20FFFE => {
                write_be16(&mut self.main_ram, (a - 0x200000) as usize, data, mask)
            }
            0x500002 => {
                if (mask & 0x00FF) != 0 {
                    self.seta_vregs_w((data & 0xFF) as u8);
                }
            }
            0x700400..=0x700FFE => {
                let idx = ((a - 0x700400) >> 1) as usize;
                self.pal1[idx] = (self.pal1[idx] & !mask) | (data & mask);
            }
            0x800000..=0x803FFE => self.layer0.vram_w(((a - 0x800000) >> 1) as usize, data, mask),
            0x880000..=0x883FFE => self.layer1.vram_w(((a - 0x880000) >> 1) as usize, data, mask),
            0x900004 => self.layer0.vctrl_w(2, data, mask),
            0x980004 => self.layer1.vctrl_w(2, data, mask),
            0x902000 => {
                if (mask & 0x00FF) != 0 {
                    self.oki.write((data & 0xFF) as u8, &self.oki_rom_window);
                }
            }
            0x902004 => self.layer1.vctrl_w(1, data, mask),
            0x902006 => self.layer1.vctrl_w(0, data, mask),
            0x902008 => self.layer0.vctrl_w(1, data, mask),
            0x90200A => self.layer0.vctrl_w(0, data, mask),
            0xA00000..=0xA005FE => {
                self.spritegen.spriteylow_w16(((a - 0xA00000) >> 1) as usize, data, mask);
            }
            0xA00600..=0xA00606 => {
                self.spritegen.spritectrl_w16(((a - 0xA00600) >> 1) as usize, data, mask);
            }
            0xB00000..=0xB03FFE => {
                self.spritegen.spritecode_w16(((a - 0xB00000) >> 1) as usize, data, mask);
            }
            _ => {}
        }
    }

    fn read_jjsquawb(&mut self, a: u32) -> u16 {
        match a {
            0x000000..=0x1FFFFE => read_be16(&self.main_rom, a as usize),
            0x200000..=0x21FFFE => read_be16(&self.main_ram, (a - 0x200000) as usize),
            0x300000..=0x30FFFE => read_be16(&self.ram2, (a - 0x300000) as usize),
            0x400000 => self.in_p1,
            0x400002 => self.in_p2,
            0x400004 => self.in_coins,
            0x600000..=0x600002 => self.seta_dsw_r(((a - 0x600000) >> 1) as usize),
            0x70B400..=0x70BFFE => self.pal1[((a - 0x70B400) >> 1) as usize],
            0x700000..=0x70FFFE => self.pal_scratch[((a - 0x700000) >> 1) as usize & 0x7FFF],
            0x800000..=0x803FFE => self.layer0.vram_r(((a - 0x800000) >> 1) as usize),
            0x804000..=0x807FFE => self.layer1.vram_r(((a - 0x804000) >> 1) as usize),
            0x908000..=0x908004 => self.layer0.vctrl_r(((a - 0x908000) >> 1) as usize),
            0x909000..=0x909004 => self.layer1.vctrl_r(((a - 0x909000) >> 1) as usize),
            0xA0A000..=0xA0A5FE => self.spritegen.spriteylow_r16(((a - 0xA0A000) >> 1) as usize),
            0xA0A600..=0xA0A606 => self.spritegen.spritectrl_r16(((a - 0xA0A600) >> 1) as usize),
            0xB0C000..=0xB0FFFE => self.spritegen.spritecode_r16(((a - 0xB0C000) >> 1) as usize),
            0xC00000..=0xC03FFE => self.x1snd.word_r(((a - 0xC00000) >> 1) as usize),
            _ => 0xFFFF,
        }
    }

    fn write_jjsquawb(&mut self, a: u32, data: u16, mask: u16) {
        match a {
            0x200000..=0x21FFFE => {
                write_be16(&mut self.main_ram, (a - 0x200000) as usize, data, mask)
            }
            0x300000..=0x30FFFE => write_be16(&mut self.ram2, (a - 0x300000) as usize, data, mask),
            0x500002 => {
                if (mask & 0x00FF) != 0 {
                    self.seta_vregs_w((data & 0xFF) as u8);
                }
            }
            0x70B400..=0x70BFFE => {
                let idx = ((a - 0x70B400) >> 1) as usize;
                self.pal1[idx] = (self.pal1[idx] & !mask) | (data & mask);
            }
            0x700000..=0x70FFFE => {
                let idx = ((a - 0x700000) >> 1) as usize & 0x7FFF;
                self.pal_scratch[idx] = (self.pal_scratch[idx] & !mask) | (data & mask);
            }
            0x800000..=0x803FFE => self.layer0.vram_w(((a - 0x800000) >> 1) as usize, data, mask),
            0x804000..=0x807FFE => self.layer1.vram_w(((a - 0x804000) >> 1) as usize, data, mask),
            0x908000..=0x908004 => self.layer0.vctrl_w(((a - 0x908000) >> 1) as usize, data, mask),
            0x909000..=0x909004 => self.layer1.vctrl_w(((a - 0x909000) >> 1) as usize, data, mask),
            0xA0A000..=0xA0A5FE => {
                self.spritegen.spriteylow_w16(((a - 0xA0A000) >> 1) as usize, data, mask);
            }
            0xA0A600..=0xA0A606 => {
                self.spritegen.spritectrl_w16(((a - 0xA0A600) >> 1) as usize, data, mask);
            }
            0xB0C000..=0xB0FFFE => {
                self.spritegen.spritecode_w16(((a - 0xB0C000) >> 1) as usize, data, mask);
            }
            0xC00000..=0xC03FFE => self.x1snd.word_w(((a - 0xC00000) >> 1) as usize, data, mask),
            _ => {}
        }
    }

    fn read_extdwnhl(&mut self, a: u32) -> u16 {
        match a {
            0x000000..=0x0FFFFE => read_be16(&self.main_rom, a as usize),
            0x200000..=0x23FFFE => read_be16(&self.main_ram, (a - 0x200000) as usize),
            0x400000 => self.in_p1,
            0x400002 => self.in_p2,
            0x400004 => self.in_coins,
            0x400008..=0x40000A => self.seta_dsw_r(((a - 0x400008) >> 1) as usize),
            0x40000C => 0xFFFF,
            0x600400..=0x600FFE => self.pal1[((a - 0x600400) >> 1) as usize],
            0x800000..=0x803FFE => self.layer0.vram_r(((a - 0x800000) >> 1) as usize),
            0x880000..=0x883FFE => self.layer1.vram_r(((a - 0x880000) >> 1) as usize),
            0x900000..=0x900004 => self.layer0.vctrl_r(((a - 0x900000) >> 1) as usize),
            0x980000..=0x980004 => self.layer1.vctrl_r(((a - 0x980000) >> 1) as usize),
            0xA00000..=0xA005FE => self.spritegen.spriteylow_r16(((a - 0xA00000) >> 1) as usize),
            0xA00600..=0xA00606 => self.spritegen.spritectrl_r16(((a - 0xA00600) >> 1) as usize),
            0xB00000..=0xB03FFE => self.spritegen.spritecode_r16(((a - 0xB00000) >> 1) as usize),
            0xE00000..=0xE03FFE => self.x1snd.word_r(((a - 0xE00000) >> 1) as usize),
            _ => 0xFFFF,
        }
    }

    fn write_extdwnhl(&mut self, a: u32, data: u16, mask: u16) {
        match a {
            0x200000..=0x23FFFE => {
                write_be16(&mut self.main_ram, (a - 0x200000) as usize, data, mask)
            }
            0x500002 => {
                if (mask & 0x00FF) != 0 {
                    self.seta_vregs_w((data & 0xFF) as u8);
                }
            }
            0x600400..=0x600FFE => {
                let idx = ((a - 0x600400) >> 1) as usize;
                self.pal1[idx] = (self.pal1[idx] & !mask) | (data & mask);
            }
            0x800000..=0x803FFE => self.layer0.vram_w(((a - 0x800000) >> 1) as usize, data, mask),
            0x880000..=0x883FFE => self.layer1.vram_w(((a - 0x880000) >> 1) as usize, data, mask),
            0x900000..=0x900004 => self.layer0.vctrl_w(((a - 0x900000) >> 1) as usize, data, mask),
            0x980000..=0x980004 => self.layer1.vctrl_w(((a - 0x980000) >> 1) as usize, data, mask),
            0xA00000..=0xA005FE => {
                self.spritegen.spriteylow_w16(((a - 0xA00000) >> 1) as usize, data, mask);
            }
            0xA00600..=0xA00606 => {
                self.spritegen.spritectrl_w16(((a - 0xA00600) >> 1) as usize, data, mask);
            }
            0xB00000..=0xB03FFE => {
                self.spritegen.spritecode_w16(((a - 0xB00000) >> 1) as usize, data, mask);
            }
            0xE00000..=0xE03FFE => self.x1snd.word_w(((a - 0xE00000) >> 1) as usize, data, mask),
            _ => {}
        }
    }

    fn read_pit_board(&mut self, a: u32) -> u16 {
        let is_kamen = self.spec.map == MapKind::Kamenrid;
        match a {
            0x000000..=0x0FFFFE => read_be16(&self.main_rom, a as usize),
            0x100000 if self.spec.map == MapKind::Madsharkbl => u16::from(self.oki.read_status()),
            0x200000..=0x20FFFE => read_be16(&self.main_ram, (a - 0x200000) as usize),
            0x500000 => self.in_p1,
            0x500002 => self.in_p2,
            0x500004 => {
                if is_kamen {
                    self.seta_dsw_r(0)
                } else {
                    self.in_coins
                }
            }
            0x500006 if is_kamen => self.seta_dsw_r(1),
            0x500008 => {
                if is_kamen {
                    self.in_coins
                } else {
                    self.seta_dsw_r(0)
                }
            }
            0x50000A if !is_kamen => self.seta_dsw_r(1),
            0x50000C => 0xFFFF,
            0x700400..=0x700FFE => self.pal1[((a - 0x700400) >> 1) as usize],
            0x700000..=0x703FFE => self.pal_scratch[((a - 0x700000) >> 1) as usize],
            0x800000..=0x803FFE => self.layer0.vram_r(((a - 0x800000) >> 1) as usize),
            0x804000..=0x807FFE => self.spr_scratch[((a - 0x804000) >> 1) as usize],
            0x880000..=0x883FFE => self.layer1.vram_r(((a - 0x880000) >> 1) as usize),
            0x884000..=0x887FFE => self.spr_scratch[0x2000 + (((a - 0x884000) >> 1) as usize)],
            0x900000..=0x900004 => self.layer0.vctrl_r(((a - 0x900000) >> 1) as usize),
            0x980000..=0x980004 => self.layer1.vctrl_r(((a - 0x980000) >> 1) as usize),
            0xA00000..=0xA005FE => self.spritegen.spriteylow_r16(((a - 0xA00000) >> 1) as usize),
            0xA00600..=0xA00606 => self.spritegen.spritectrl_r16(((a - 0xA00600) >> 1) as usize),
            0xB00000..=0xB03FFE => self.spritegen.spritecode_r16(((a - 0xB00000) >> 1) as usize),
            0xB04000..=0xB07FFE => self.spr_scratch[0x4000 + (((a - 0xB04000) >> 1) as usize)],
            0xC00000..=0xC00006 if self.spec.map != MapKind::Madsharkbl => {
                u16::from(self.pit.read(((a - 0xC00000) >> 1) as usize))
            }
            0xD00000..=0xD03FFE if self.spec.map != MapKind::Madsharkbl => {
                self.x1snd.word_r(((a - 0xD00000) >> 1) as usize)
            }
            _ => 0xFFFF,
        }
    }

    fn write_pit_board(&mut self, a: u32, data: u16, mask: u16) {
        let is_mag = self.spec.map == MapKind::Magspeed;
        match a {
            0x100000 if self.spec.map == MapKind::Madsharkbl => {
                if (mask & 0x00FF) != 0 {
                    self.oki.write((data & 0xFF) as u8, &self.oki_rom_window);
                }
            }
            0x200000..=0x20FFFE => {
                write_be16(&mut self.main_ram, (a - 0x200000) as usize, data, mask)
            }
            0x50000C if self.spec.map == MapKind::Madsharkbl => {
                if (mask & 0x00FF) != 0 {
                    self.set_madsharkbl_oki_bank((data & 0xFF) as u8);
                }
            }
            0x500014 if is_mag => {
                if (mask & 0x00FF) != 0 {
                    self.seta_vregs_w((data & 0xFF) as u8);
                }
            }
            0x500018 if is_mag => self.clear_irq(2),
            0x50001C if is_mag => self.clear_irq(4),
            0x600002 if !is_mag => {
                if (mask & 0x00FF) != 0 {
                    self.seta_vregs_w((data & 0xFF) as u8);
                }
            }
            0x600004 if !is_mag => self.clear_irq(2),
            0x600006 if !is_mag => self.clear_irq(4),
            0x700400..=0x700FFE => {
                let idx = ((a - 0x700400) >> 1) as usize;
                self.pal1[idx] = (self.pal1[idx] & !mask) | (data & mask);
            }
            0x700000..=0x703FFE => {
                let idx = ((a - 0x700000) >> 1) as usize;
                self.pal_scratch[idx] = (self.pal_scratch[idx] & !mask) | (data & mask);
            }
            0x800000..=0x803FFE => self.layer0.vram_w(((a - 0x800000) >> 1) as usize, data, mask),
            0x804000..=0x807FFE => {
                let idx = ((a - 0x804000) >> 1) as usize;
                self.spr_scratch[idx] = (self.spr_scratch[idx] & !mask) | (data & mask);
            }
            0x880000..=0x883FFE => self.layer1.vram_w(((a - 0x880000) >> 1) as usize, data, mask),
            0x884000..=0x887FFE => {
                let idx = 0x2000 + (((a - 0x884000) >> 1) as usize);
                self.spr_scratch[idx] = (self.spr_scratch[idx] & !mask) | (data & mask);
            }
            0x900000..=0x900004 => self.layer0.vctrl_w(((a - 0x900000) >> 1) as usize, data, mask),
            0x980000..=0x980004 => self.layer1.vctrl_w(((a - 0x980000) >> 1) as usize, data, mask),
            0xA00000..=0xA005FE => {
                self.spritegen.spriteylow_w16(((a - 0xA00000) >> 1) as usize, data, mask);
            }
            0xA00600..=0xA00606 => {
                self.spritegen.spritectrl_w16(((a - 0xA00600) >> 1) as usize, data, mask);
            }
            0xB00000..=0xB03FFE => {
                self.spritegen.spritecode_w16(((a - 0xB00000) >> 1) as usize, data, mask);
            }
            0xB04000..=0xB07FFE => {
                let idx = 0x4000 + (((a - 0xB04000) >> 1) as usize);
                self.spr_scratch[idx] = (self.spr_scratch[idx] & !mask) | (data & mask);
            }
            0xC00000..=0xC00006 if self.spec.map != MapKind::Madsharkbl => {
                if (mask & 0x00FF) != 0 {
                    self.pit.write(((a - 0xC00000) >> 1) as usize, (data & 0xFF) as u8);
                }
            }
            0xD00000..=0xD03FFE if self.spec.map != MapKind::Madsharkbl => {
                self.x1snd.word_w(((a - 0xD00000) >> 1) as usize, data, mask);
            }
            _ => {}
        }
    }

    fn read_msgundam(&mut self, a: u32) -> u16 {
        let is_bl = self.spec.map == MapKind::Msgundamb;
        match a {
            0x000000..=0x07FFFE | 0x100000..=0x1FFFFE => read_be16(&self.main_rom, a as usize),
            0x200000..=0x27FFFE => read_be16(&self.main_ram, (a & 0xFFFE) as usize),
            0x400000 => self.in_p1,
            0x400002 => self.in_p2,
            0x400004 => self.in_coins,
            0x600000..=0x600002 => self.seta_dsw_r(((a - 0x600000) >> 1) as usize),
            0x700400..=0x700FFE => self.pal1[((a - 0x700400) >> 1) as usize],
            0x800000..=0x8005FE if !is_bl => {
                self.spritegen.spriteylow_r16(((a - 0x800000) >> 1) as usize)
            }
            0x800600..=0x800606 if !is_bl => {
                self.spritegen.spritectrl_r16(((a - 0x800600) >> 1) as usize)
            }
            0x900000..=0x903FFE if !is_bl => {
                self.spritegen.spritecode_r16(((a - 0x900000) >> 1) as usize)
            }
            0xA00000..=0xA03FFE if !is_bl => self.layer0.vram_r(((a - 0xA00000) >> 1) as usize),
            0xA80000..=0xA83FFE if !is_bl => self.layer1.vram_r(((a - 0xA80000) >> 1) as usize),
            0xB00000..=0xB00004 if !is_bl => self.layer0.vctrl_r(((a - 0xB00000) >> 1) as usize),
            0xB80000..=0xB80004 if !is_bl => self.layer1.vctrl_r(((a - 0xB80000) >> 1) as usize),
            0x800000..=0x803FFE if is_bl => self.layer0.vram_r(((a - 0x800000) >> 1) as usize),
            0x880000..=0x883FFE if is_bl => self.layer1.vram_r(((a - 0x880000) >> 1) as usize),
            0x900000..=0x900004 if is_bl => self.layer0.vctrl_r(((a - 0x900000) >> 1) as usize),
            0x980000..=0x980004 if is_bl => self.layer1.vctrl_r(((a - 0x980000) >> 1) as usize),
            0xA00000..=0xA005FE if is_bl => {
                self.spritegen.spriteylow_r16(((a - 0xA00000) >> 1) as usize)
            }
            0xA00600..=0xA00606 if is_bl => {
                self.spritegen.spritectrl_r16(((a - 0xA00600) >> 1) as usize)
            }
            0xB00000..=0xB03FFE if is_bl => {
                self.spritegen.spritecode_r16(((a - 0xB00000) >> 1) as usize)
            }
            0xC00000..=0xC03FFE => self.x1snd.word_r(((a - 0xC00000) >> 1) as usize),
            0xD00000..=0xD00006 => u16::from(self.pit.read(((a - 0xD00000) >> 1) as usize)),
            _ => 0xFFFF,
        }
    }

    fn write_msgundam(&mut self, a: u32, data: u16, mask: u16) {
        let is_bl = self.spec.map == MapKind::Msgundamb;
        match a {
            0x200000..=0x27FFFE => {
                write_be16(&mut self.main_ram, (a & 0xFFFE) as usize, data, mask)
            }
            0x400000 => self.clear_irq(2),
            0x400004 => self.clear_irq(4),
            0x500004 if !is_bl => {
                if (mask & 0x00FF) != 0 {
                    self.seta_vregs_w((data & 0xFF) as u8);
                }
            }
            0x500002 if is_bl => {
                if (mask & 0x00FF) != 0 {
                    self.seta_vregs_w((data & 0xFF) as u8);
                }
            }
            0x700400..=0x700FFE => {
                let idx = ((a - 0x700400) >> 1) as usize;
                self.pal1[idx] = (self.pal1[idx] & !mask) | (data & mask);
            }
            0x800000..=0x8005FE if !is_bl => {
                self.spritegen.spriteylow_w16(((a - 0x800000) >> 1) as usize, data, mask);
            }
            0x800600..=0x800606 if !is_bl => {
                self.spritegen.spritectrl_w16(((a - 0x800600) >> 1) as usize, data, mask);
            }
            0x900000..=0x903FFE if !is_bl => {
                self.spritegen.spritecode_w16(((a - 0x900000) >> 1) as usize, data, mask);
            }
            0xA00000..=0xA03FFE if !is_bl => {
                self.layer0.vram_w(((a - 0xA00000) >> 1) as usize, data, mask)
            }
            0xA80000..=0xA83FFE if !is_bl => {
                self.layer1.vram_w(((a - 0xA80000) >> 1) as usize, data, mask)
            }
            0xB00000..=0xB00004 if !is_bl => {
                self.layer0.vctrl_w(((a - 0xB00000) >> 1) as usize, data, mask)
            }
            0xB80000..=0xB80004 if !is_bl => {
                self.layer1.vctrl_w(((a - 0xB80000) >> 1) as usize, data, mask)
            }
            0x800000..=0x803FFE if is_bl => {
                self.layer0.vram_w(((a - 0x800000) >> 1) as usize, data, mask)
            }
            0x880000..=0x883FFE if is_bl => {
                self.layer1.vram_w(((a - 0x880000) >> 1) as usize, data, mask)
            }
            0x900000..=0x900004 if is_bl => {
                self.layer0.vctrl_w(((a - 0x900000) >> 1) as usize, data, mask)
            }
            0x980000..=0x980004 if is_bl => {
                self.layer1.vctrl_w(((a - 0x980000) >> 1) as usize, data, mask)
            }
            0xA00000..=0xA005FE if is_bl => {
                self.spritegen.spriteylow_w16(((a - 0xA00000) >> 1) as usize, data, mask);
            }
            0xA00600..=0xA00606 if is_bl => {
                self.spritegen.spritectrl_w16(((a - 0xA00600) >> 1) as usize, data, mask);
            }
            0xB00000..=0xB03FFE if is_bl => {
                self.spritegen.spritecode_w16(((a - 0xB00000) >> 1) as usize, data, mask);
            }
            0xC00000..=0xC03FFE => self.x1snd.word_w(((a - 0xC00000) >> 1) as usize, data, mask),
            0xD00000..=0xD00006 if (mask & 0x00FF) != 0 => {
                self.pit.write(((a - 0xD00000) >> 1) as usize, (data & 0xFF) as u8);
            }
            _ => {}
        }
    }

    fn read_oisipuzl(&mut self, a: u32) -> u16 {
        match a {
            0x000000..=0x07FFFE | 0x100000..=0x17FFFE => read_be16(&self.main_rom, a as usize),
            0x200000..=0x20FFFE => read_be16(&self.main_ram, (a - 0x200000) as usize),
            0x300000..=0x300002 => self.seta_dsw_r(((a - 0x300000) >> 1) as usize),
            0x400000 => self.in_p1,
            0x400002 => self.in_p2,
            0x400004 => self.in_coins,
            0x500006 if self.spec.map == MapKind::Triplfun => u16::from(self.oki.read_status()),
            0x700000..=0x703FFE if self.spec.map == MapKind::Oisipuzl => {
                self.x1snd.word_r(((a - 0x700000) >> 1) as usize)
            }
            0x800000..=0x803FFE => self.layer0.vram_r(((a - 0x800000) >> 1) as usize),
            0x880000..=0x883FFE => self.layer1.vram_r(((a - 0x880000) >> 1) as usize),
            0x900000..=0x900004 => self.layer0.vctrl_r(((a - 0x900000) >> 1) as usize),
            0x980000..=0x980004 => self.layer1.vctrl_r(((a - 0x980000) >> 1) as usize),
            0xA00000..=0xA005FE => self.spritegen.spriteylow_r16(((a - 0xA00000) >> 1) as usize),
            0xA00600..=0xA00606 => self.spritegen.spritectrl_r16(((a - 0xA00600) >> 1) as usize),
            0xB00000..=0xB03FFE => self.spritegen.spritecode_r16(((a - 0xB00000) >> 1) as usize),
            0xC00400..=0xC00FFE => self.pal1[((a - 0xC00400) >> 1) as usize],
            _ => 0xFFFF,
        }
    }

    fn write_oisipuzl(&mut self, a: u32, data: u16, mask: u16) {
        match a {
            0x200000..=0x20FFFE => {
                write_be16(&mut self.main_ram, (a - 0x200000) as usize, data, mask)
            }
            0x500002 => {
                if (mask & 0x00FF) != 0 {
                    self.seta_vregs_w((data & 0xFF) as u8);
                }
            }
            0x500006 if self.spec.map == MapKind::Triplfun => {
                if (mask & 0x00FF) != 0 {
                    self.oki.write((data & 0xFF) as u8, &self.oki_rom_window);
                }
            }
            0x700000..=0x703FFE if self.spec.map == MapKind::Oisipuzl => {
                self.x1snd.word_w(((a - 0x700000) >> 1) as usize, data, mask);
            }
            0x800000..=0x803FFE => self.layer0.vram_w(((a - 0x800000) >> 1) as usize, data, mask),
            0x880000..=0x883FFE => self.layer1.vram_w(((a - 0x880000) >> 1) as usize, data, mask),
            0x900000..=0x900004 => self.layer0.vctrl_w(((a - 0x900000) >> 1) as usize, data, mask),
            0x980000..=0x980004 => self.layer1.vctrl_w(((a - 0x980000) >> 1) as usize, data, mask),
            0xA00000..=0xA005FE => {
                self.spritegen.spriteylow_w16(((a - 0xA00000) >> 1) as usize, data, mask);
            }
            0xA00600..=0xA00606 => {
                self.spritegen.spritectrl_w16(((a - 0xA00600) >> 1) as usize, data, mask);
            }
            0xB00000..=0xB03FFE => {
                self.spritegen.spritecode_w16(((a - 0xB00000) >> 1) as usize, data, mask);
            }
            0xC00400..=0xC00FFE => {
                let idx = ((a - 0xC00400) >> 1) as usize;
                self.pal1[idx] = (self.pal1[idx] & !mask) | (data & mask);
            }
            _ => {}
        }
    }

    fn read_utoukond(&mut self, a: u32) -> u16 {
        match a {
            0x000000..=0x0FFFFE => read_be16(&self.main_rom, a as usize),
            0x200000..=0x20FFFE => read_be16(&self.main_ram, (a - 0x200000) as usize),
            0x400000 => self.in_p1,
            0x400002 => self.in_p2,
            0x400004 => self.in_coins,
            0x600000..=0x600002 => self.seta_dsw_r(((a - 0x600000) >> 1) as usize),
            0x700400..=0x700FFE => self.pal1[((a - 0x700400) >> 1) as usize],
            0x800000..=0x803FFE => self.layer0.vram_r(((a - 0x800000) >> 1) as usize),
            0x880000..=0x883FFE => self.layer1.vram_r(((a - 0x880000) >> 1) as usize),
            0xA00000..=0xA005FE => self.spritegen.spriteylow_r16(((a - 0xA00000) >> 1) as usize),
            0xA00600..=0xA00606 => self.spritegen.spritectrl_r16(((a - 0xA00600) >> 1) as usize),
            0xB00000..=0xB03FFE => self.spritegen.spritecode_r16(((a - 0xB00000) >> 1) as usize),
            _ => 0xFFFF,
        }
    }

    fn write_utoukond(&mut self, a: u32, data: u16, mask: u16) {
        match a {
            0x200000..=0x20FFFE => {
                write_be16(&mut self.main_ram, (a - 0x200000) as usize, data, mask)
            }
            0x500002 => {
                if (mask & 0x00FF) != 0 {
                    self.seta_vregs_w((data & 0xFF) as u8);
                }
            }
            0x700400..=0x700FFE => {
                let idx = ((a - 0x700400) >> 1) as usize;
                self.pal1[idx] = (self.pal1[idx] & !mask) | (data & mask);
            }
            0x800000..=0x803FFE => self.layer0.vram_w(((a - 0x800000) >> 1) as usize, data, mask),
            0x880000..=0x883FFE => self.layer1.vram_w(((a - 0x880000) >> 1) as usize, data, mask),
            0x900000..=0x900004 => self.layer0.vctrl_w(((a - 0x900000) >> 1) as usize, data, mask),
            0x980000..=0x980004 => self.layer1.vctrl_w(((a - 0x980000) >> 1) as usize, data, mask),
            0xA00000..=0xA005FE => {
                self.spritegen.spriteylow_w16(((a - 0xA00000) >> 1) as usize, data, mask);
            }
            0xA00600..=0xA00606 => {
                self.spritegen.spritectrl_w16(((a - 0xA00600) >> 1) as usize, data, mask);
            }
            0xB00000..=0xB03FFE => {
                self.spritegen.spritecode_w16(((a - 0xB00000) >> 1) as usize, data, mask);
            }
            0xC00000 if (mask & 0x00FF) != 0 => {
                self.soundlatch = (data & 0xFF) as u8;
                self.z80_int_line = true;
            }
            _ => {}
        }
    }

    fn read_drgnunit_family(&mut self, a: u32) -> u16 {
        let m = self.spec.map;
        match a {
            0x000000..=0x0BFFFE => read_be16(&self.main_rom, a as usize),
            0x100000..=0x103FFE if !matches!(m, MapKind::Thunderlbl | MapKind::Wiggie) => {
                self.x1snd.word_r(((a - 0x100000) >> 1) as usize)
            }
            0x200000
                if matches!(
                    m,
                    MapKind::Thunderl | MapKind::Thunderlbl | MapKind::Wits | MapKind::Wiggie
                ) =>
            {
                self.clear_irq(2);
                0
            }
            0x600000..=0x600002 => self.seta_dsw_r(((a - 0x600000) >> 1) as usize),
            0x700000..=0x7003FE => self.pal1[((a - 0x700000) >> 1) as usize],
            0x800000..=0x800004 if m == MapKind::Drgnunit => {
                self.layer0.vctrl_r(((a - 0x800000) >> 1) as usize)
            }
            0x900000..=0x903FFE if m == MapKind::Drgnunit => {
                self.layer0.vram_r(((a - 0x900000) >> 1) as usize)
            }
            0xB00000 => self.in_p1,
            0xB00002 => self.in_p2,
            0xB00004 => self.in_coins,
            0xB00008 if m == MapKind::Wits => self.in_p3,
            0xB0000A if m == MapKind::Wits => self.in_p4,
            0xB0000C if m == MapKind::Thunderl => self.thunderl_prot,
            0xD00000..=0xD005FE => self.spritegen.spriteylow_r16(((a - 0xD00000) >> 1) as usize),
            0xD00600..=0xD00606 => self.spritegen.spritectrl_r16(((a - 0xD00600) >> 1) as usize),
            0xE00000..=0xE03FFE => self.spritegen.spritecode_r16(((a - 0xE00000) >> 1) as usize),
            0xE04000..=0xE07FFE if m == MapKind::Wits => {
                self.spr_scratch[((a - 0xE04000) >> 1) as usize]
            }
            0xF00000..=0xF0FFFE if m == MapKind::Drgnunit => {
                read_be16(&self.main_ram, (a - 0xF00000) as usize)
            }
            0xFFC000..=0xFFFFFE => read_be16(&self.ram2, (a - 0xFFC000) as usize),
            _ => 0xFFFF,
        }
    }

    fn write_drgnunit_family(&mut self, a: u32, data: u16, mask: u16) {
        let m = self.spec.map;
        match a {
            0x100000..=0x103FFE if !matches!(m, MapKind::Thunderlbl | MapKind::Wiggie) => {
                self.x1snd.word_w(((a - 0x100000) >> 1) as usize, data, mask);
            }
            0x200000
                if matches!(
                    m,
                    MapKind::Thunderl | MapKind::Thunderlbl | MapKind::Wits | MapKind::Wiggie
                ) =>
            {
                self.clear_irq(2);
            }
            0x400000..=0x41FFFE if m == MapKind::Thunderl => {
                let addr = a - 0x400000;
                let b = |bit: u32| -> u16 { ((addr >> bit) & 1) as u16 };
                let nb = |bit: u32| -> u16 { b(bit) ^ 1 };
                self.thunderl_prot = b(2)
                    | ((b(2) & nb(3)) << 1)
                    | ((b(2) | nb(6)) << 2)
                    | ((b(2) | nb(6) | nb(8)) << 3)
                    | ((b(3) & nb(11) & b(15)) << 4)
                    | ((b(6) & b(13)) << 5)
                    | (((b(6) & b(13)) | nb(16)) << 6)
                    | ((((b(6) & b(13)) | nb(16)) & (b(2) | nb(6) | nb(8))) << 7);
            }
            0x500002 if m == MapKind::Drgnunit => {
                if (mask & 0x00FF) != 0 {
                    self.seta_vregs_w((data & 0xFF) as u8);
                }
            }
            0x700000..=0x7003FE => {
                let idx = ((a - 0x700000) >> 1) as usize;
                self.pal1[idx] = (self.pal1[idx] & !mask) | (data & mask);
            }
            0x800000..=0x800004 if m == MapKind::Drgnunit => {
                self.layer0.vctrl_w(((a - 0x800000) >> 1) as usize, data, mask);
            }
            0x900000..=0x903FFE if m == MapKind::Drgnunit => {
                self.layer0.vram_w(((a - 0x900000) >> 1) as usize, data, mask);
            }
            0xB00008 if matches!(m, MapKind::Thunderlbl | MapKind::Wiggie) => {
                if (mask & 0xFF00) != 0 {
                    self.soundlatch = (data >> 8) as u8;
                    if m == MapKind::Wiggie {
                        self.z80_int_line = true;
                    } else {
                        self.z80_nmi_pending = true;
                    }
                }
            }
            0xB0000C if m == MapKind::Thunderlbl => {
                if (mask & 0xFF00) != 0 {
                    self.spritegen.spritectrl_w8(0, (data >> 8) as u8);
                }
            }
            0xD00000..=0xD005FE => {
                self.spritegen.spriteylow_w16(((a - 0xD00000) >> 1) as usize, data, mask);
            }
            0xD00600..=0xD00606 => {
                self.spritegen.spritectrl_w16(((a - 0xD00600) >> 1) as usize, data, mask);
            }
            0xE00000..=0xE03FFE => {
                self.spritegen.spritecode_w16(((a - 0xE00000) >> 1) as usize, data, mask);
            }
            0xE04000..=0xE07FFE if m == MapKind::Wits => {
                let idx = ((a - 0xE04000) >> 1) as usize;
                self.spr_scratch[idx] = (self.spr_scratch[idx] & !mask) | (data & mask);
            }
            0xF00000..=0xF0FFFE if m == MapKind::Drgnunit => {
                write_be16(&mut self.main_ram, (a - 0xF00000) as usize, data, mask);
            }
            0xFFC000..=0xFFFFFE => write_be16(&mut self.ram2, (a - 0xFFC000) as usize, data, mask),
            _ => {}
        }
    }

    fn read_atehate(&mut self, a: u32) -> u16 {
        match a {
            0x000000..=0x0FFFFE => read_be16(&self.main_rom, a as usize),
            0x100000..=0x103FFE => self.x1snd.word_r(((a - 0x100000) >> 1) as usize),
            0x600000..=0x600002 => self.seta_dsw_r(((a - 0x600000) >> 1) as usize),
            0x700000..=0x7003FE => self.pal1[((a - 0x700000) >> 1) as usize],
            0x900000..=0x9FFFFE => read_be16(&self.main_ram, (a - 0x900000) as usize),
            0xA00000..=0xA005FE => self.spritegen.spriteylow_r16(((a - 0xA00000) >> 1) as usize),
            0xA00600..=0xA00606 => self.spritegen.spritectrl_r16(((a - 0xA00600) >> 1) as usize),
            0xB00000 => self.in_p1,
            0xB00002 => self.in_p2,
            0xB00004 => self.in_coins,
            0xE00000..=0xE03FFE => self.spritegen.spritecode_r16(((a - 0xE00000) >> 1) as usize),
            _ => 0xFFFF,
        }
    }

    fn write_atehate(&mut self, a: u32, data: u16, mask: u16) {
        match a {
            0x100000..=0x103FFE => self.x1snd.word_w(((a - 0x100000) >> 1) as usize, data, mask),
            0x700000..=0x7003FE => {
                let idx = ((a - 0x700000) >> 1) as usize;
                self.pal1[idx] = (self.pal1[idx] & !mask) | (data & mask);
            }
            0x900000..=0x9FFFFE => {
                write_be16(&mut self.main_ram, (a - 0x900000) as usize, data, mask)
            }
            0xA00000..=0xA005FE => {
                self.spritegen.spriteylow_w16(((a - 0xA00000) >> 1) as usize, data, mask);
            }
            0xA00600..=0xA00606 => {
                self.spritegen.spritectrl_w16(((a - 0xA00600) >> 1) as usize, data, mask);
            }
            0xE00000..=0xE03FFE => {
                self.spritegen.spritecode_w16(((a - 0xE00000) >> 1) as usize, data, mask);
            }
            _ => {}
        }
    }

    fn read_orbs_family(&mut self, a: u32) -> u16 {
        const KEROPPI_PROT: [u16; 16] = [
            0x0000, 0x0000, 0x0000, 0x0000, 0x2000, 0x2000, 0x2000, 0x2000, 0x2000, 0x2000, 0x0400,
            0x0400, 0x0400, 0x0000, 0x0000, 0x0000,
        ];
        let m = self.spec.map;
        match a {
            0x000000..=0x07FFFE => read_be16(&self.main_rom, a as usize),
            0x100000 if m == MapKind::Keroppi => {
                let res = KEROPPI_PROT[self.keroppi_prot_cnt.min(15)];
                if self.keroppi_prot_cnt < 15 {
                    self.keroppi_prot_cnt += 1;
                }
                res
            }
            0x200000 if m == MapKind::Keroppi => {
                self.keroppi_prot_cnt = 0;
                0
            }
            0x300000..=0x300002 => self.seta_dsw_r(((a - 0x300000) >> 1) as usize),
            0x500000 => self.in_p1,
            0x500002 => self.in_p2,
            0x500004 => self.in_coins,
            0x600000..=0x600006 if m == MapKind::Krzybowl => {
                u16::from(self.upd1.read_xy(((a - 0x600000) >> 1) as usize))
            }
            0x600008..=0x60000E if m == MapKind::Krzybowl => {
                u16::from(self.upd2.read_xy(((a - 0x600008) >> 1) as usize))
            }
            0x8000F0..=0x8001FE => read_be16(&self.nvram, (a - 0x800000) as usize),
            0x900000..=0x9001FE if m == MapKind::Pairlove => {
                let off = ((a - 0x900000) >> 1) as usize;
                let res = self.pairlove_prot[off];
                self.pairlove_prot[off] = self.pairlove_prot_old[off];
                res
            }
            0xA00000..=0xA03FFE if m != MapKind::Blockcarb => {
                self.x1snd.word_r(((a - 0xA00000) >> 1) as usize)
            }
            0xB00000..=0xB00FFE => {
                let idx = ((a - 0xB00000) >> 1) as usize;
                match self.pal1.get(idx) {
                    Some(v) => *v,
                    // Pair Love's palette RAM is 4 KiB (MAME `pairlove_map`); the rest is RAM.
                    None if self.spec.map == MapKind::Pairlove => self.pal_scratch[idx],
                    None => 0,
                }
            }
            0xC00000..=0xC03FFE => self.spritegen.spritecode_r16(((a - 0xC00000) >> 1) as usize),
            0xE00000..=0xE005FE => self.spritegen.spriteylow_r16(((a - 0xE00000) >> 1) as usize),
            0xE00600..=0xE00606 => self.spritegen.spritectrl_r16(((a - 0xE00600) >> 1) as usize),
            0xF00000..=0xF0FFFE => read_be16(&self.main_ram, (a - 0xF00000) as usize),
            _ => 0xFFFF,
        }
    }

    fn write_orbs_family(&mut self, a: u32, data: u16, mask: u16) {
        let m = self.spec.map;
        match a {
            0x200000 if matches!(m, MapKind::Blockcar | MapKind::Blockcarb) => {
                if (mask & 0x00FF) != 0 && (data & 1) == 0 {
                    self.clear_irq(3);
                }
            }
            0x500008 if m == MapKind::Blockcarb => {
                if (mask & 0x00FF) != 0 {
                    self.oki.write((data & 0xFF) as u8, &self.oki_rom_window);
                }
            }
            0x50000C if m == MapKind::Blockcarb => {
                if (mask & 0x00FF) != 0 {
                    self.soundlatch = (data & 0xFF) as u8;
                    self.z80_nmi_pending = true;
                }
            }
            0x8000F0..=0x8001FE => write_be16(&mut self.nvram, (a - 0x800000) as usize, data, mask),
            0x900000..=0x9001FE if m == MapKind::Pairlove => {
                let off = ((a - 0x900000) >> 1) as usize;
                self.pairlove_prot_old[off] = self.pairlove_prot[off];
                self.pairlove_prot[off] = data;
            }
            0xA00000..=0xA03FFE if m != MapKind::Blockcarb => {
                self.x1snd.word_w(((a - 0xA00000) >> 1) as usize, data, mask);
            }
            0xB00000..=0xB00FFE => {
                let idx = ((a - 0xB00000) >> 1) as usize;
                if idx < self.pal1.len() {
                    self.pal1[idx] = (self.pal1[idx] & !mask) | (data & mask);
                } else if self.spec.map == MapKind::Pairlove {
                    self.pal_scratch[idx] = (self.pal_scratch[idx] & !mask) | (data & mask);
                }
            }
            0xC00000..=0xC03FFE => {
                self.spritegen.spritecode_w16(((a - 0xC00000) >> 1) as usize, data, mask);
            }
            0xE00000..=0xE005FE => {
                self.spritegen.spriteylow_w16(((a - 0xE00000) >> 1) as usize, data, mask);
            }
            0xE00600..=0xE00606 => {
                self.spritegen.spritectrl_w16(((a - 0xE00600) >> 1) as usize, data, mask);
            }
            0xF00000..=0xF0FFFE => {
                write_be16(&mut self.main_ram, (a - 0xF00000) as usize, data, mask)
            }
            _ => {}
        }
    }

    fn read_umanclub(&mut self, a: u32) -> u16 {
        match a {
            0x000000..=0x03FFFE => read_be16(&self.main_rom, a as usize),
            0x200000..=0x20FFFE => read_be16(&self.main_ram, (a - 0x200000) as usize),
            0x300000..=0x3003FE => self.pal1[((a - 0x300000) >> 1) as usize],
            // RAM after the palette (MAME `umanclub_map`), tested at boot.
            0x300400..=0x300FFE => self.pal_scratch[((a - 0x300400) >> 1) as usize],
            0x400000 => self.in_p1,
            0x400002 => self.in_p2,
            0x400004 => self.in_coins,
            0x600000..=0x600002 => self.seta_dsw_r(((a - 0x600000) >> 1) as usize),
            0xA00000..=0xA005FE => self.spritegen.spriteylow_r16(((a - 0xA00000) >> 1) as usize),
            0xA00600..=0xA00606 => self.spritegen.spritectrl_r16(((a - 0xA00600) >> 1) as usize),
            0xB00000..=0xB03FFE => self.spritegen.spritecode_r16(((a - 0xB00000) >> 1) as usize),
            0xC00000..=0xC03FFE => self.x1snd.word_r(((a - 0xC00000) >> 1) as usize),
            _ => 0xFFFF,
        }
    }

    fn write_umanclub(&mut self, a: u32, data: u16, mask: u16) {
        match a {
            0x200000..=0x20FFFE => {
                write_be16(&mut self.main_ram, (a - 0x200000) as usize, data, mask)
            }
            0x300000..=0x3003FE => {
                let idx = ((a - 0x300000) >> 1) as usize;
                self.pal1[idx] = (self.pal1[idx] & !mask) | (data & mask);
            }
            0x300400..=0x300FFE => {
                let idx = ((a - 0x300400) >> 1) as usize;
                self.pal_scratch[idx] = (self.pal_scratch[idx] & !mask) | (data & mask);
            }
            0xA00000..=0xA005FE => {
                self.spritegen.spriteylow_w16(((a - 0xA00000) >> 1) as usize, data, mask);
            }
            0xA00600..=0xA00606 => {
                self.spritegen.spritectrl_w16(((a - 0xA00600) >> 1) as usize, data, mask);
            }
            0xB00000..=0xB03FFE => {
                self.spritegen.spritecode_w16(((a - 0xB00000) >> 1) as usize, data, mask);
            }
            0xC00000..=0xC03FFE => self.x1snd.word_w(((a - 0xC00000) >> 1) as usize, data, mask),
            _ => {}
        }
    }

    fn read_crazyfgt(&mut self, a: u32) -> u16 {
        match a {
            0x000000..=0x07FFFE => read_be16(&self.main_rom, a as usize),
            0x400000..=0x40FFFE => read_be16(&self.main_ram, (a - 0x400000) as usize),
            0x610000 => {
                let mut v = self.in_coins & 0x007F;
                if self.ds2430a.read_line(self.m68k_at) {
                    v |= 0x0080;
                }
                v
            }
            0x610002 => 0xFFFF,
            0x610004 => self.in_p1,
            0x630000..=0x630002 => self.seta_dsw_r(((a - 0x630000) >> 1) as usize),
            0x670000 => {
                self.clear_irq(1);
                0
            }
            0x900000..=0x900004 => self.layer1.vctrl_r(((a - 0x900000) >> 1) as usize),
            0x980000..=0x980004 => self.layer0.vctrl_r(((a - 0x980000) >> 1) as usize),
            0xA00000..=0xA005FE => self.spritegen.spriteylow_r16(((a - 0xA00000) >> 1) as usize),
            0xA00600..=0xA00606 => self.spritegen.spritectrl_r16(((a - 0xA00600) >> 1) as usize),
            0xB00000..=0xB03FFE => self.spritegen.spritecode_r16(((a - 0xB00000) >> 1) as usize),
            _ => 0xFFFF,
        }
    }

    fn write_crazyfgt(&mut self, a: u32, data: u16, mask: u16) {
        match a {
            0x400000..=0x40FFFE => {
                write_be16(&mut self.main_ram, (a - 0x400000) as usize, data, mask)
            }
            0x620002 => {
                if (mask & 0x00FF) != 0 {
                    // Bit 5 active-high pulls the open-drain DS2430A 1-wire line low.
                    self.ds2430a.write_line((data & 0x20) == 0, self.m68k_at);
                }
            }
            0x640400..=0x640FFE => {
                let idx = ((a - 0x640400) >> 1) as usize;
                self.pal1[idx] = (self.pal1[idx] & !mask) | (data & mask);
            }
            0x650000..=0x650002 => {
                if (mask & 0x00FF) != 0 {
                    self.ym3812.write_port(((a - 0x650000) >> 1) as u8, (data & 0xFF) as u8);
                }
            }
            0x658000 => {
                if (mask & 0x00FF) != 0 {
                    self.oki.write((data & 0xFF) as u8, &self.oki_rom_window);
                }
            }
            0x800000..=0x803FFE => self.layer1.vram_w(((a - 0x800000) >> 1) as usize, data, mask),
            0x880000..=0x883FFE => self.layer0.vram_w(((a - 0x880000) >> 1) as usize, data, mask),
            0x900000..=0x900004 => self.layer1.vctrl_w(((a - 0x900000) >> 1) as usize, data, mask),
            0x980000..=0x980004 => self.layer0.vctrl_w(((a - 0x980000) >> 1) as usize, data, mask),
            0xA00000..=0xA005FE => {
                self.spritegen.spriteylow_w16(((a - 0xA00000) >> 1) as usize, data, mask);
            }
            0xA00600..=0xA00606 => {
                self.spritegen.spritectrl_w16(((a - 0xA00600) >> 1) as usize, data, mask);
            }
            0xA80000 => {
                if (mask & 0xFF00) != 0 {
                    self.spritegen.spritebgflag_w8((data >> 8) as u8);
                }
            }
            0xB00000..=0xB03FFE => {
                self.spritegen.spritecode_w16(((a - 0xB00000) >> 1) as usize, data, mask);
            }
            _ => {}
        }
    }

    fn read_setaroul(&mut self, a: u32) -> u16 {
        match a {
            0x000000..=0x01FFFE => read_be16(&self.main_rom, a as usize),
            0xC00000..=0xC03FFE => read_be16(&self.nvram, (a - 0xC00000) as usize),
            0xCC0000..=0xCC001E => 0,
            0xD40000..=0xD40018 => 0xFFFF,
            0xDC0000..=0xDC3FFE => self.x1snd.word_r(((a - 0xDC0000) >> 1) as usize),
            0xE00000..=0xE03FFE => self.layer0.vram_r(((a - 0xE00000) >> 1) as usize),
            0xE40000..=0xE40004 => self.layer0.vctrl_r(((a - 0xE40000) >> 1) as usize),
            0xF00000..=0xF03FFE => self.spritegen.spritecode_r16(((a - 0xF00000) >> 1) as usize),
            _ => 0xFFFF,
        }
    }

    fn write_setaroul(&mut self, a: u32, data: u16, mask: u16) {
        match a {
            0xC00000..=0xC03FFE => write_be16(&mut self.nvram, (a - 0xC00000) as usize, data, mask),
            0xD40008 => {
                if (mask & 0x00FF) != 0 {
                    self.setaroul_led = (data & 0xFF) as u8;
                }
            }
            0xD40010 => self.setaroul_mux = (data & 0xFF) as u8,
            0xDC0000..=0xDC3FFE => self.x1snd.word_w(((a - 0xDC0000) >> 1) as usize, data, mask),
            0xE00000..=0xE03FFE => self.layer0.vram_w(((a - 0xE00000) >> 1) as usize, data, mask),
            0xE40000..=0xE40004 => self.layer0.vctrl_w(((a - 0xE40000) >> 1) as usize, data, mask),
            0xF00000..=0xF03FFE => {
                self.spritegen.spritecode_w16(((a - 0xF00000) >> 1) as usize, data, mask);
            }
            0xF40000..=0xF40BFE => {
                let off = ((a - 0xF40000) >> 2) as usize;
                self.spritegen.spriteylow_w16(off, data, mask);
            }
            0xF40C00..=0xF40C10 => {
                let off = ((a - 0xF40C00) >> 2) as usize;
                if off < 4 {
                    self.spritegen.spritectrl_w16(off, data, mask);
                }
            }
            _ => {}
        }
    }

    fn read_jockeyc(&mut self, a: u32) -> u16 {
        match a {
            0x000000..=0x1FFFFE => read_be16(&self.main_rom, a as usize),
            0x200000 => self.in_p1,
            0x200002 => self.in_coins,
            0x200010 => 0xFFFF,
            0x500000..=0x500002 => 0xFFFF,
            0x600000..=0x600002 => 0x0071,
            0x700000..=0x700100 if self.spec.map == MapKind::Inttoote => {
                let idx = ((a - 0x700000) >> 1) as usize;
                if idx == 0 { 0x0000 } else { self.inttoote_700000.get(idx).copied().unwrap_or(0) }
            }
            0x800000..=0x80001E => 0,
            0x900000..=0x903FFE => self.x1snd.word_r(((a - 0x900000) >> 1) as usize),
            0xB00000..=0xB03FFE => self.layer0.vram_r(((a - 0xB00000) >> 1) as usize),
            0xD00000..=0xD005FE => self.spritegen.spriteylow_r16(((a - 0xD00000) >> 1) as usize),
            0xD00600..=0xD00606 => self.spritegen.spritectrl_r16(((a - 0xD00600) >> 1) as usize),
            0xE00000..=0xE03FFE => self.spritegen.spritecode_r16(((a - 0xE00000) >> 1) as usize),
            0xFFC000..=0xFFFFFE => read_be16(&self.nvram, (a - 0xFFC000) as usize),
            _ => 0xFFFF,
        }
    }

    fn write_jockeyc(&mut self, a: u32, data: u16, mask: u16) {
        match a {
            0x200000 => self.jockeyc_mux = data,
            0x700000..=0x700100 if self.spec.map == MapKind::Inttoote => {
                let idx = ((a - 0x700000) >> 1) as usize;
                if idx < self.inttoote_700000.len() {
                    self.inttoote_700000[idx] = (self.inttoote_700000[idx] & !mask) | (data & mask);
                }
            }
            0x900000..=0x903FFE => self.x1snd.word_w(((a - 0x900000) >> 1) as usize, data, mask),
            0xA00000..=0xA00004 => self.layer0.vctrl_w(((a - 0xA00000) >> 1) as usize, data, mask),
            0xB00000..=0xB03FFE => self.layer0.vram_w(((a - 0xB00000) >> 1) as usize, data, mask),
            0xD00000..=0xD005FE => {
                self.spritegen.spriteylow_w16(((a - 0xD00000) >> 1) as usize, data, mask);
            }
            0xD00600..=0xD00606 => {
                self.spritegen.spritectrl_w16(((a - 0xD00600) >> 1) as usize, data, mask);
            }
            0xE00000..=0xE03FFE => {
                self.spritegen.spritecode_w16(((a - 0xE00000) >> 1) as usize, data, mask);
            }
            0xFFC000..=0xFFFFFE => write_be16(&mut self.nvram, (a - 0xFFC000) as usize, data, mask),
            _ => {}
        }
    }

    fn step_audio(&mut self, main_cycles: u64, render_audio: bool) {
        let main_hz = u64::from(self.spec.main_hz);
        match self.spec.sound {
            SoundKind::X1010Direct | SoundKind::X1010Bank256k | SoundKind::X1010Bank512k => {
                let x1_rate = u64::from(self.spec.snd_hz) / 512;
                self.audio_frac_x1 += main_cycles * x1_rate;
                let n = self.audio_frac_x1 / main_hz;
                self.audio_frac_x1 %= main_hz;
                for _ in 0..n {
                    let (l, r) = self.x1snd.step_sample();
                    if render_audio {
                        self.x1_buf.push(l);
                        self.x1_buf.push(r);
                    }
                }
            }
            SoundKind::OkiDirect | SoundKind::Z80Oki => {
                let oki_rate = u64::from(self.spec.oki_hz) / 132;
                self.audio_frac_oki += main_cycles * oki_rate;
                let n = self.audio_frac_oki / main_hz;
                self.audio_frac_oki %= main_hz;
                for _ in 0..n {
                    let s = self.oki.step_sample(&self.oki_rom_window);
                    if render_audio {
                        self.oki_buf.push(s);
                    }
                }
            }
            SoundKind::Ym3812OkiDirect => {
                let fm_rate = 4_000_000u64 / 72;
                self.audio_frac_fm += main_cycles * fm_rate;
                let nf = self.audio_frac_fm / main_hz;
                self.audio_frac_fm %= main_hz;
                if render_audio {
                    for _ in 0..nf {
                        let s = self.ym3812.step_sample();
                        self.fm_buf.push(s);
                        self.fm_buf.push(s);
                    }
                } else if nf > 0 {
                    self.ym3812.step_timers_only(nf as u32);
                }
                let oki_rate = u64::from(self.spec.oki_hz) / 132;
                self.audio_frac_oki += main_cycles * oki_rate;
                let no = self.audio_frac_oki / main_hz;
                self.audio_frac_oki %= main_hz;
                for _ in 0..no {
                    let s = self.oki.step_sample(&self.oki_rom_window);
                    if render_audio {
                        self.oki_buf.push(s);
                    }
                }
            }
            SoundKind::Z80Ym3438X1010 => {
                let x1_rate = u64::from(self.spec.snd_hz) / 512;
                self.audio_frac_x1 += main_cycles * x1_rate;
                let nx = self.audio_frac_x1 / main_hz;
                self.audio_frac_x1 %= main_hz;
                for _ in 0..nx {
                    let (l, r) = self.x1snd.step_sample();
                    if render_audio {
                        self.x1_buf.push(l);
                        self.x1_buf.push(r);
                    }
                }
                // YM3438 @ 8 MHz -> 8_000_000 / 144 = 55_555 Hz; timer IRQ drives Z80 /NMI
                let fm_rate = 8_000_000u64 / 144;
                self.audio_frac_fm += main_cycles * fm_rate;
                let nf = self.audio_frac_fm / main_hz;
                self.audio_frac_fm %= main_hz;
                let prev_irq = (self.ym3438.status & 0x03) != 0;
                if render_audio {
                    for _ in 0..nf {
                        let (l, r) = self.ym3438.step_sample_stereo();
                        self.fm_buf.push(l);
                        self.fm_buf.push(r);
                    }
                } else if nf > 0 {
                    self.ym3438.step_timers_only(nf as u32);
                }
                let now_irq = (self.ym3438.status & 0x03) != 0;
                if !prev_irq && now_irq {
                    self.z80_nmi_pending = true;
                }
            }
            SoundKind::Z80Ym2151 | SoundKind::Z80Ym2151Oki => {
                // YM2151 @ 4 MHz -> 4_000_000 / 64 = 62_500 Hz
                let fm_rate = 4_000_000u64 / 64;
                self.audio_frac_fm += main_cycles * fm_rate;
                let nf = self.audio_frac_fm / main_hz;
                self.audio_frac_fm %= main_hz;
                if render_audio {
                    for _ in 0..nf {
                        let (l, r) = self.ym2151.step_sample();
                        self.fm_buf.push(l);
                        self.fm_buf.push(r);
                    }
                } else if nf > 0 {
                    self.ym2151.step_timers_only(nf as u32);
                }
                if self.spec.sound == SoundKind::Z80Ym2151Oki {
                    let oki_rate = u64::from(self.spec.oki_hz) / 132;
                    self.audio_frac_oki += main_cycles * oki_rate;
                    let no = self.audio_frac_oki / main_hz;
                    self.audio_frac_oki %= main_hz;
                    for _ in 0..no {
                        let s = self.oki.step_sample(&self.oki_rom_window);
                        if render_audio {
                            self.oki_buf.push(s);
                        }
                    }
                }
            }
        }
    }
}

impl Bus68k for Seta1Hw {
    fn read_byte(&mut self, addr: u32, at: u64) -> u8 {
        self.m68k_at = at;
        let w = self.read_68k_word(addr & !1);
        if (addr & 1) == 0 { (w >> 8) as u8 } else { (w & 0xFF) as u8 }
    }

    fn read_word(&mut self, addr: u32, at: u64) -> u16 {
        self.m68k_at = at;
        self.read_68k_word(addr)
    }

    fn write_byte(&mut self, addr: u32, val: u8, at: u64) {
        self.m68k_at = at;
        if (addr & 1) == 0 {
            self.write_68k_word(addr & !1, u16::from(val) << 8, 0xFF00);
        } else {
            self.write_68k_word(addr & !1, u16::from(val), 0x00FF);
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, at: u64) {
        self.m68k_at = at;
        self.write_68k_word(addr, val, 0xFFFF);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        self.highest_irq()
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        // Clear HOLD_LINE interrupt on acknowledge; ASSERT_LINE interrupts stay until explicit ack.
        if (1..=7).contains(&level) {
            self.irq_hold_mask &= !(1 << level);
        }
        None
    }
}

impl BusZ80 for Seta1Hw {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match self.spec.sound {
            SoundKind::Z80Ym3438X1010 => match address {
                0x0000..=0xDFFF => self.z80_rom.get(usize::from(address)).copied().unwrap_or(0xFF),
                0xE000..=0xEFFF => self.z80_ram[usize::from(address - 0xE000)],
                0xF000..=0xFFFF => self.x1snd.byte_r(usize::from(address - 0xF000)),
            },
            SoundKind::Z80Ym2151Oki => match address {
                0x0000..=0x7FFF => self.z80_rom.get(usize::from(address)).copied().unwrap_or(0xFF),
                0xD000..=0xD7FF => self.z80_ram[usize::from(address - 0xD000)],
                0xF000..=0xF001 => 0,
                0xF008 => self.soundlatch,
                _ => 0xFF,
            },
            SoundKind::Z80Ym2151 => match address {
                0x0000..=0xDFFF => self.z80_rom.get(usize::from(address)).copied().unwrap_or(0xFF),
                0xF800..=0xFFFF => self.z80_ram[usize::from(address - 0xF800)],
                _ => 0xFF,
            },
            SoundKind::Z80Oki => match address {
                0x0000..=0x7FFF => self.z80_rom.get(usize::from(address)).copied().unwrap_or(0xFF),
                0x8000..=0x87FF => self.z80_ram[usize::from(address - 0x8000)],
                0x9800 => self.oki.read_status(),
                0xA000 => {
                    self.z80_int_line = false;
                    self.soundlatch
                }
                _ => 0xFF,
            },
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match self.spec.sound {
            SoundKind::Z80Ym3438X1010 => match address {
                0xE000..=0xEFFF => self.z80_ram[usize::from(address - 0xE000)] = value,
                0xF000..=0xFFFF => self.x1snd.byte_w(usize::from(address - 0xF000), value),
                _ => {}
            },
            SoundKind::Z80Ym2151Oki => match address {
                0xD000..=0xD7FF => self.z80_ram[usize::from(address - 0xD000)] = value,
                0xF000..=0xF001 => self.ym2151.write_port((address & 1) as u8, value),
                _ => {}
            },
            SoundKind::Z80Ym2151 => {
                if (0xF800..=0xFFFF).contains(&address) {
                    self.z80_ram[usize::from(address - 0xF800)] = value;
                }
            }
            SoundKind::Z80Oki => match address {
                0x8000..=0x87FF => self.z80_ram[usize::from(address - 0x8000)] = value,
                0x9800 => self.oki.write(value, &self.oki_rom_window),
                _ => {}
            },
            _ => {}
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        let p = (port & 0xFF) as u8;
        match self.spec.sound {
            SoundKind::Z80Ym3438X1010 => match p {
                0x00..=0x03 => self.ym3438.status & 0x03,
                0xC0 => self.soundlatch,
                _ => 0xFF,
            },
            SoundKind::Z80Ym2151 => match p {
                0x00..=0x01 => 0,
                0x02 => self.soundlatch,
                _ => 0xFF,
            },
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        let p = (port & 0xFF) as u8;
        match self.spec.sound {
            SoundKind::Z80Ym3438X1010 => match p {
                0x00..=0x03 => self.ym3438.write_port(p, value),
                0x80 if (value & 0x20) == 0 => self.z80_int_line = false,
                _ => {}
            },
            SoundKind::Z80Ym2151 if p <= 1 => {
                self.ym2151.write_port(p, value);
            }
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.z80_int_line
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.z80_int_line { at } else { u64::MAX }
    }

    fn nmi(&mut self, _at: u64) -> bool {
        let p = self.z80_nmi_pending;
        self.z80_nmi_pending = false;
        p
    }

    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.z80_nmi_pending { at } else { u64::MAX }
    }
}

impl Stateful for Seta1Hw {
    fn state(&mut self, io: &mut StateIo) {
        self.main_ram.state(io);
        self.ram2.state(io);
        self.nvram.state(io);
        self.z80_ram.state(io);
        self.pal1.state(io);
        self.pal2.state(io);
        self.pal_scratch.state(io);
        self.spr_scratch.state(io);
        self.spritegen.state(io);
        self.layer0.state(io);
        self.layer1.state(io);
        self.x1snd.state(io);
        self.oki.state(io);
        self.ym3438.state(io);
        self.ym2151.state(io);
        self.ym3812.state(io);
        self.pit.state(io);
        self.upd1.state(io);
        self.upd2.state(io);
        self.adc.state(io);
        self.ds2430a.state(io);
        self.m68k_at.state(io);
        self.vregs.state(io);
        self.samples_bank.state(io);
        self.oki_bank.state(io);
        self.tilemaps_flip.state(io);
        self.setaroul_led.state(io);
        self.setaroul_mux.state(io);
        self.jockeyc_mux.state(io);
        self.inttoote_700000.state(io);
        self.thunderl_prot.state(io);
        self.keroppi_prot_cnt.state(io);
        self.pairlove_prot.state(io);
        self.pairlove_prot_old.state(io);
        self.soundlatch.state(io);
        self.z80_nmi_pending.state(io);
        self.z80_int_line.state(io);
        self.irq_assert_mask.state(io);
        self.irq_hold_mask.state(io);
        self.track1.state(io);
        self.track2.state(io);
        self.audio_frac_x1.state(io);
        self.audio_frac_oki.state(io);
        self.audio_frac_fm.state(io);

        if io.loading() {
            match self.spec.sound {
                SoundKind::X1010Bank256k => {
                    self.x1snd.set_bank_256k_hi(self.samples_bank, &self.x1_rom_full);
                }
                SoundKind::X1010Bank512k => {
                    let eff = if self.samples_bank == 0 { 1 } else { self.samples_bank };
                    self.x1snd.set_bank_512k_hi(eff, &self.x1_rom_full);
                }
                _ => {}
            }
            if self.spec.map == MapKind::Madsharkbl {
                let bank = self.oki_bank;
                self.set_madsharkbl_oki_bank((bank << 2) & 0x0C);
            }
        }
    }
}

/// Complete Seta 1 family arcade board driver.
pub struct Seta1Driver {
    rom_set: &'static RomSetDesc,
    config: DriverConfig,
    maincpu: Cpu68k,
    z80: Option<CpuZ80>,
    hw: Seta1Hw,
    sprites_gfx: TileSet,
    layer0_gfx0: Option<TileSet>,
    layer0_gfx1: Option<TileSet>,
    layer1_gfx0: Option<TileSet>,
    layer1_gfx1: Option<TileSet>,
    coins: CoinImpulse,
    mixer: AudioMixer,
    audio_frac_out: u64,
    indexed_fb: Vec<u16>,
    palette_rgba: Vec<[u8; 4]>,
    rgba_fb: Vec<u8>,
}

impl Seta1Driver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Self {
        let spec = BoardSpec::from_shortname(rom_set.desc.shortname);
        let hw = Seta1Hw::new(spec, rom_set);

        let mut sprites_rom = reconstruct_region(
            rom_set,
            "gfx1",
            seta1_roms::continue_chunks(rom_set.desc.shortname),
        );
        // These boards store their sprite ROMs inverted (MAME `ROMREGION_INVERT`).
        if matches!(rom_set.desc.shortname, "oisipuzl" | "utoukond") {
            sprites_rom.iter_mut().for_each(|b| *b = !*b);
        }
        let sprites_gfx = decode_seta1_sprites(spec, &sprites_rom);
        let (layer0_gfx0, layer0_gfx1, layer1_gfx0, layer1_gfx1) =
            decode_seta1_layers(spec, rom_set);

        let pal_entries = match spec.pal {
            PalKind::Direct512 | PalKind::Prom512 => 0x200,
            PalKind::Direct1024 => 0x400,
            PalKind::Direct1536 => 0x600,
            PalKind::Blandia => 0x4400,
            PalKind::Gundhara | PalKind::Jjsquawk => 0x2200,
            PalKind::Zingzip => 0x1400,
        };

        let has_z80 = matches!(
            spec.sound,
            SoundKind::Z80Ym3438X1010
                | SoundKind::Z80Ym2151Oki
                | SoundKind::Z80Ym2151
                | SoundKind::Z80Oki
        );

        let w = rom_set.desc.screen.width as usize;
        let h = rom_set.desc.screen.height as usize;

        let mut drv = Self {
            rom_set: rom_set.desc,
            config: *config,
            maincpu: Cpu68k::new(),
            z80: if has_z80 { Some(crate::z80::power_on()) } else { None },
            hw,
            sprites_gfx,
            layer0_gfx0,
            layer0_gfx1,
            layer1_gfx0,
            layer1_gfx1,
            coins: CoinImpulse::default(),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_frac_out: 0,
            indexed_fb: vec![0; 512 * 256],
            palette_rgba: vec![[0, 0, 0, 0xFF]; pal_entries],
            rgba_fb: vec![0; w * h * 4],
        };
        drv.apply_config(config);
        drv.reset();
        drv
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        self.coins.update(
            [
                input.pads[0].has(ArcadePad::COIN),
                input.pads[1].has(ArcadePad::COIN),
                input.service_active || input.pads[0].has(ArcadePad::SERVICE),
                false,
            ],
            5,
        );

        let spec = self.hw.spec;
        let pack_joy = |pad: ArcadePad, type1: bool| -> u16 {
            let mut b = 0xFFFFu16;
            if type1 {
                if pad.has(ArcadePad::LEFT) {
                    b &= !0x01;
                }
                if pad.has(ArcadePad::RIGHT) {
                    b &= !0x02;
                }
                if pad.has(ArcadePad::UP) {
                    b &= !0x04;
                }
                if pad.has(ArcadePad::DOWN) {
                    b &= !0x08;
                }
            } else {
                if pad.has(ArcadePad::UP) {
                    b &= !0x01;
                }
                if pad.has(ArcadePad::DOWN) {
                    b &= !0x02;
                }
                if pad.has(ArcadePad::LEFT) {
                    b &= !0x04;
                }
                if pad.has(ArcadePad::RIGHT) {
                    b &= !0x08;
                }
            }
            if pad.has(ArcadePad::BTN1) {
                b &= !0x10;
            }
            if pad.has(ArcadePad::BTN2) {
                b &= !0x20;
            }
            if pad.has(ArcadePad::BTN3) {
                b &= !0x40;
            }
            if pad.has(ArcadePad::START) {
                b &= !0x80;
            }
            b
        };

        let mut p1 = pack_joy(input.pads[0], spec.joy_type1);
        let mut p2 = pack_joy(input.pads[1], spec.joy_type1);

        // Gundhara: modern gamepad twin-stick / rotary assist alongside native 8-way + 3 buttons!
        // Deflecting Right Stick steers firing/facing direction while firing (BTN1) or aim-locking,
        // and L1/R1 (BTN5/BTN6) provide quick diagonal aim/lock support without breaking standard play.
        if spec.is_gundhara {
            for (player, out_port) in [(0usize, &mut p1), (1usize, &mut p2)] {
                let rx = input.axes[player][2];
                let ry = input.axes[player][3];
                if let Some(dir12) = right_stick_to_rotary12(rx, ry) {
                    // Map 12-way right stick to 8-way aim + fire on Gundhara
                    let (u, d, l, r) = match dir12 {
                        0 => (true, false, false, false),
                        1 => (true, false, false, true),
                        2 | 3 => (false, false, false, true),
                        4 | 5 => (false, true, false, true),
                        6 => (false, true, false, false),
                        7 | 8 => (false, true, true, false),
                        9 => (false, false, true, false),
                        _ => (true, false, true, false),
                    };
                    if (*out_port & 0x0F) == 0x0F {
                        if l {
                            *out_port &= !0x01;
                        }
                        if r {
                            *out_port &= !0x02;
                        }
                        if u {
                            *out_port &= !0x04;
                        }
                        if d {
                            *out_port &= !0x08;
                        }
                    }
                    *out_port &= !0x10; // fire while aiming with right stick
                }
            }
        }

        // Krazy Bowl: dual NEC uPD4701A trackballs (mouse pointer + Left/Right analog sticks + D-pad)
        if spec.is_krzybowl {
            let (dx1, dy1) = self.hw.track1.sample_delta(input, 0, 14);
            let (dx2, dy2) = self.hw.track2.sample_delta(input, 1, 14);
            self.hw.upd1.x_add(dx1);
            self.hw.upd1.y_add(dy1);
            self.hw.upd2.x_add(dx2);
            self.hw.upd2.y_add(dy2);
            if input.pointer.left {
                p1 &= !0x10;
            }
            if input.pointer.right {
                p1 &= !0x20;
            }
        }

        // Zombie Raid: ADC0834 4-channel analog lightguns (P1 X/Y, P2 X/Y)
        // from the shared aim, X falling to the right (`PORT_REVERSE` in MAME `seta.cpp`).
        if spec.is_zombraid {
            let [g1, g2] = [input.guns[0], input.guns[1]];
            self.hw.adc.channels = [
                g1.scale_x(255, 0) as u8,
                g1.scale_y(0, 255) as u8,
                g2.scale_x(255, 0) as u8,
                g2.scale_y(0, 255) as u8,
            ];
            for (port, g) in [(&mut p1, g1), (&mut p2, g2)] {
                if g.fire {
                    *port &= !0x10;
                }
                if g.second {
                    *port &= !0x20;
                }
            }
        }

        self.hw.in_p1 = p1;
        self.hw.in_p2 = p2;
        self.hw.in_p3 = pack_joy(input.pads[2], spec.joy_type1);
        self.hw.in_p4 = pack_joy(input.pads[3], spec.joy_type1);

        let mut c = 0xFFFFu16;
        if self.coins.active(0) {
            c &= !0x01;
        }
        if self.coins.active(1) {
            c &= !0x02;
        }
        if self.coins.active(2) {
            c &= !0x04;
        }
        self.hw.in_coins = c;

        if spec.is_daioh {
            let mut ex = 0xFFFFu16;
            if input.pads[0].has(ArcadePad::BTN4) {
                ex &= !0x01;
            }
            if input.pads[0].has(ArcadePad::BTN5) {
                ex &= !0x02;
            }
            if input.pads[0].has(ArcadePad::BTN6) {
                ex &= !0x04;
            }
            if input.pads[1].has(ArcadePad::BTN4) {
                ex &= !0x08;
            }
            if input.pads[1].has(ArcadePad::BTN5) {
                ex &= !0x10;
            }
            if input.pads[1].has(ArcadePad::BTN6) {
                ex &= !0x20;
            }
            self.hw.in_extra = ex;
        }
    }

    fn rebuild_palette(&mut self) {
        match self.hw.spec.pal {
            PalKind::Direct512 | PalKind::Direct1024 | PalKind::Direct1536 => {
                for (i, &w) in self.hw.pal1.iter().enumerate() {
                    if i < self.palette_rgba.len() {
                        self.palette_rgba[i] = xrgb555_to_rgba(w);
                    }
                }
            }
            PalKind::Prom512 => {
                for x in 0..0x200usize {
                    let hi = self.hw.proms.get(x * 2).copied().unwrap_or(0);
                    let lo = self.hw.proms.get(x * 2 + 1).copied().unwrap_or(0);
                    self.palette_rgba[x] = xrgb555_to_rgba(u16::from_be_bytes([hi, lo]));
                }
            }
            PalKind::Blandia => {
                // Indirect palette: 0x000..0x5FF from pal1, 0x600..0xBFF from pal2
                let mut ind = [[0u8, 0, 0, 0xFF]; 0xC00];
                for (i, &w) in self.hw.pal1.iter().enumerate().take(0x600) {
                    ind[i] = xrgb555_to_rgba(w);
                }
                for (i, &w) in self.hw.pal2.iter().enumerate().take(0x600) {
                    ind[0x600 + i] = xrgb555_to_rgba(w);
                }
                self.palette_rgba[..0x200].copy_from_slice(&ind[..0x200]);
                for color in 0..0x20usize {
                    for pen in 0..0x40usize {
                        let off = (color << 6) | pen;
                        self.palette_rgba[0x0200 + off] =
                            ind[0x200 + ((color << 4) | (pen & 0x0F))];
                        self.palette_rgba[0x1200 + off] = ind[0x200 + pen];
                        self.palette_rgba[0x0A00 + off] =
                            ind[0x400 + ((color << 4) | (pen & 0x0F))];
                        self.palette_rgba[0x1A00 + off] = ind[0x400 + pen];
                    }
                }
                for i in 0..0x2200usize {
                    self.palette_rgba[0x2200 + i] = ind[0x600 + (i & 0x1FF)];
                }
            }
            PalKind::Gundhara => {
                let mut ind = [[0u8, 0, 0, 0xFF]; 0x600];
                for (i, &w) in self.hw.pal1.iter().enumerate().take(0x600) {
                    ind[i] = xrgb555_to_rgba(w);
                }
                self.palette_rgba[..0x200].copy_from_slice(&ind[..0x200]);
                for color in 0..0x20usize {
                    for pen in 0..0x40usize {
                        let off = (color << 6) | pen;
                        let idx_hi = 0x400 + ((((color & !3) << 4) + pen) & 0x1FF);
                        let idx_lo = 0x200 + ((((color & !3) << 4) + pen) & 0x1FF);
                        self.palette_rgba[0x0200 + off] = ind[idx_hi];
                        self.palette_rgba[0x1200 + off] = ind[idx_hi];
                        self.palette_rgba[0x0A00 + off] = ind[idx_lo];
                        self.palette_rgba[0x1A00 + off] = ind[idx_lo];
                    }
                }
            }
            PalKind::Jjsquawk => {
                let mut ind = [[0u8, 0, 0, 0xFF]; 0x600];
                for (i, &w) in self.hw.pal1.iter().enumerate().take(0x600) {
                    ind[i] = xrgb555_to_rgba(w);
                }
                self.palette_rgba[..0x200].copy_from_slice(&ind[..0x200]);
                for color in 0..0x20usize {
                    for pen in 0..0x40usize {
                        let off = (color << 6) | pen;
                        let idx_hi = 0x400 + (((color << 4) + pen) & 0x1FF);
                        let idx_lo = 0x200 + (((color << 4) + pen) & 0x1FF);
                        self.palette_rgba[0x0200 + off] = ind[idx_hi];
                        self.palette_rgba[0x1200 + off] = ind[idx_hi];
                        self.palette_rgba[0x0A00 + off] = ind[idx_lo];
                        self.palette_rgba[0x1A00 + off] = ind[idx_lo];
                    }
                }
            }
            PalKind::Zingzip => {
                let mut ind = [[0u8, 0, 0, 0xFF]; 0x600];
                for (i, &w) in self.hw.pal1.iter().enumerate().take(0x600) {
                    ind[i] = xrgb555_to_rgba(w);
                }
                self.palette_rgba[..0x400].copy_from_slice(&ind[..0x400]);
                for color in 0..0x20usize {
                    for pen in 0..0x40usize {
                        let off = (color << 6) | pen;
                        let idx = 0x400 + ((((color & !3) << 4) + pen) & 0x1FF);
                        self.palette_rgba[0x400 + off] = ind[idx];
                        self.palette_rgba[0xC00 + off] = ind[idx];
                    }
                }
            }
        }
    }

    fn render_frame(&mut self) {
        self.rebuild_palette();

        let spec = self.hw.spec;
        let (vx0, vx1) = spec.vis_x;
        let (vy0, vy1) = spec.vis_y;
        let vis_w = vx1 - vx0 + 1;
        let vis_h = vy1 - vy0 + 1;
        let clip =
            ClipRect { min_x: vx0 as i32, max_x: vx1 as i32, min_y: vy0 as i32, max_y: vy1 as i32 };
        let sprite_bank_size = if spec.map == MapKind::Setaroul { 0x800 } else { 0x1000 };
        let draw_spr = |hw: &Seta1Hw, spr_gfx: &TileSet, fb: &mut [u16]| {
            hw.spritegen.draw_sprites(
                spr_gfx,
                fb,
                512,
                256,
                vy1 as i32,
                clip,
                sprite_bank_size,
                |code, color_hi| {
                    let bank = usize::from((color_hi & 0x06) >> 1);
                    (code & 0x3FFF) + bank * 0x4000
                },
            );
        };

        if self.layer0_gfx0.is_none() {
            self.indexed_fb.fill(0x1F0);
            draw_spr(&self.hw, &self.sprites_gfx, &mut self.indexed_fb);
        } else {
            let flip = self.hw.spritegen.flip_screen() ^ self.hw.tilemaps_flip;
            self.hw.layer0.update_scroll(vis_h as i32, flip);
            if self.layer1_gfx0.is_some() {
                self.hw.layer1.update_scroll(vis_h as i32, flip);
            }
            self.indexed_fb.fill(0);

            let has_l1 = self.layer1_gfx0.is_some();
            let order = if has_l1 { self.hw.vregs } else { 0 };
            let pal_len = self.palette_rgba.len();
            let has_pal2 = !self.hw.pal2.is_empty();

            if (order & 1) != 0 {
                if let Some(ref g1) = self.layer1_gfx0 {
                    self.hw.layer1.draw(
                        g1,
                        self.layer1_gfx1.as_ref(),
                        &mut self.indexed_fb,
                        512,
                        clip,
                        flip,
                        true,
                        false,
                        pal_len,
                        |c| c,
                    );
                }
                if (order & 2) != 0 {
                    draw_spr(&self.hw, &self.sprites_gfx, &mut self.indexed_fb);
                    if let Some(ref g0) = self.layer0_gfx0 {
                        self.hw.layer0.draw(
                            g0,
                            self.layer0_gfx1.as_ref(),
                            &mut self.indexed_fb,
                            512,
                            clip,
                            flip,
                            false,
                            false,
                            pal_len,
                            |c| c,
                        );
                    }
                } else {
                    if let Some(ref g0) = self.layer0_gfx0 {
                        self.hw.layer0.draw(
                            g0,
                            self.layer0_gfx1.as_ref(),
                            &mut self.indexed_fb,
                            512,
                            clip,
                            flip,
                            false,
                            false,
                            pal_len,
                            |c| c,
                        );
                    }
                    draw_spr(&self.hw, &self.sprites_gfx, &mut self.indexed_fb);
                }
            } else {
                if let Some(ref g0) = self.layer0_gfx0 {
                    self.hw.layer0.draw(
                        g0,
                        self.layer0_gfx1.as_ref(),
                        &mut self.indexed_fb,
                        512,
                        clip,
                        flip,
                        true,
                        false,
                        pal_len,
                        |c| c,
                    );
                }
                let eff = (order & 4) != 0 && has_pal2;
                if (order & 2) != 0 {
                    draw_spr(&self.hw, &self.sprites_gfx, &mut self.indexed_fb);
                    if let Some(ref g1) = self.layer1_gfx0 {
                        self.hw.layer1.draw(
                            g1,
                            self.layer1_gfx1.as_ref(),
                            &mut self.indexed_fb,
                            512,
                            clip,
                            flip,
                            false,
                            eff,
                            pal_len,
                            |c| c,
                        );
                    }
                } else {
                    if let Some(ref g1) = self.layer1_gfx0 {
                        self.hw.layer1.draw(
                            g1,
                            self.layer1_gfx1.as_ref(),
                            &mut self.indexed_fb,
                            512,
                            clip,
                            flip,
                            false,
                            eff,
                            pal_len,
                            |c| c,
                        );
                    }
                    draw_spr(&self.hw, &self.sprites_gfx, &mut self.indexed_fb);
                }
            }
        }

        // Slice visible window into RGBA8888 output
        let pal_len = self.palette_rgba.len();
        for y in 0..vis_h {
            let src = &self.indexed_fb[(vy0 + y) * 512 + vx0..(vy0 + y) * 512 + vx0 + vis_w];
            let dst = &mut self.rgba_fb[y * vis_w * 4..(y + 1) * vis_w * 4];
            for (x, &pen) in src.iter().enumerate() {
                let c = self.palette_rgba[(pen as usize) % pal_len];
                let o = x * 4;
                dst[o] = c[0];
                dst[o + 1] = c[1];
                dst[o + 2] = c[2];
                dst[o + 3] = c[3];
            }
        }
    }
}

impl ArcadeDriver for Seta1Driver {
    /// Gundhara moves with one joystick and aims with another.
    fn left_stick_is_pad(&self) -> bool {
        matches!(self.rom_set().canonical_parent(), "gundhara")
    }

    fn light_guns(&self) -> usize {
        if self.hw.spec.is_zombraid { 2 } else { 0 }
    }

    fn rom_set(&self) -> &'static RomSetDesc {
        self.rom_set
    }

    fn hardware_summary(&self) -> String {
        let s = self.hw.spec;
        let mhz = f64::from(s.main_hz) / 1_000_000.0;
        let snd = match s.sound {
            SoundKind::X1010Direct | SoundKind::X1010Bank256k | SoundKind::X1010Bank512k => {
                "X1-010"
            }
            SoundKind::OkiDirect => "OKI M6295",
            SoundKind::Ym3812OkiDirect => "YM3812 + OKI M6295",
            SoundKind::Z80Ym3438X1010 => "Z80 + YM3438 + X1-010",
            SoundKind::Z80Ym2151Oki => "Z80 + YM2151 + OKI M6295",
            SoundKind::Z80Ym2151 => "Z80 + YM2151",
            SoundKind::Z80Oki => "Z80 + OKI M6295",
        };
        format!("M68000 ({mhz:.2} MHz) | Seta X1-001 + X1-012 | {snd}")
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);

        self.hw.x1_buf.clear();
        self.hw.oki_buf.clear();
        self.hw.fm_buf.clear();

        let spec = self.hw.spec;
        let refresh = self.rom_set.screen.refresh_hz;
        let speed = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        const SCANLINES: usize = 256;
        // Frames on the 68000's clock, from VBLANK (the line after the visible area), as
        // MAME's screen (`crate::frame`); refresh rates are given to 1/10000 Hz.
        let (start, end) = crate::frame::bounds_rate(
            self.maincpu.cycles(),
            u64::from(spec.main_hz) * speed / 100,
            (refresh * 10_000.0).round() as u64,
            10_000,
        );
        let frame_cycles = end - (start + 1) as u64;
        let vblank = spec.vis_y.1 + 1;
        let mut prev = start.max(0) as u64;

        for i in 0..SCANLINES {
            let line = (vblank + i) % SCANLINES;
            match spec.irq {
                IrqKind::Int1And2Hold => {
                    if line == 112 {
                        self.hw.hold_irq(2);
                    }
                    if line == 240 {
                        self.hw.hold_irq(1);
                    }
                }
                IrqKind::Int2And4Assert => {
                    if line == 112 {
                        self.hw.assert_irq(4);
                    }
                    if line == 240 {
                        self.hw.assert_irq(2);
                    }
                }
                IrqKind::Vbl2Assert => {
                    if line == 240 {
                        self.hw.assert_irq(2);
                    }
                }
                IrqKind::Vbl2Hold => {
                    if line == 240 {
                        self.hw.hold_irq(2);
                    }
                }
                IrqKind::Vbl3Assert => {
                    if line == 240 {
                        self.hw.assert_irq(3);
                    }
                }
                IrqKind::Vbl3Hold => {
                    if line == 240 {
                        self.hw.hold_irq(3);
                    }
                }
                IrqKind::Vbl6Hold => {
                    if line == 240 {
                        self.hw.hold_irq(6);
                    }
                }
                IrqKind::Vbl1Assert => {
                    if line == 240 {
                        self.hw.assert_irq(1);
                    }
                }
                IrqKind::Setaroul => {
                    if line.is_multiple_of(32) {
                        self.hw.hold_irq(1);
                    }
                    if line == 248 {
                        self.hw.hold_irq(2);
                    }
                }
                IrqKind::Jockeyc => {
                    if line == 15 {
                        self.hw.hold_irq(4);
                    }
                    if line == 38 {
                        self.hw.hold_irq(1);
                    }
                    if line == 61 {
                        self.hw.hold_irq(2);
                    }
                    if line >= 85 && line.is_multiple_of(23) {
                        self.hw.hold_irq(6);
                    }
                }
            }

            let target = if i + 1 == SCANLINES {
                end
            } else {
                crate::frame::at(start, frame_cycles * (i as u64 + 1) / SCANLINES as u64)
            };
            let cyc = target.saturating_sub(prev);
            prev = target;

            if let Some(ref mut z80) = self.z80 {
                // Z80 sound CPU @ 4 MHz (stepped before 68k so reset SP setup runs before early NMIs)
                let z_cyc = (cyc * 4_000_000) / u64::from(spec.main_hz);
                let z_target = z80.cycles() + z_cyc;
                z80.run(&mut self.hw, z_target);
            }

            crate::trace::run_m68k(&mut self.maincpu, &mut self.hw, target, |_| true);

            if spec.has_pit {
                // PIT channel 0 @ 1 MHz (16 MHz / 16) -> asserts 68k IPL 4
                let fires =
                    self.hw.pit.step_channel_scaled(0, cyc, u64::from(spec.main_hz), 1_000_000);
                if fires > 0 {
                    self.hw.assert_irq(4);
                }
            }

            self.hw.step_audio(cyc, render_audio);
        }

        if render_video {
            self.render_frame();
        }

        if spec.tnzs_eof {
            self.hw.spritegen.tnzs_eof();
        } else if spec.buffer_sprites_eof {
            self.hw.spritegen.setac_eof();
        }

        // Mix native audio into 44,100 Hz stereo output
        let rate_num = u64::from(DEFAULT_SAMPLE_RATE) * 10_000;
        let rate_den = (refresh * 10_000.0).round() as u64;
        self.audio_frac_out += rate_num;
        let out_frames = (self.audio_frac_out / rate_den) as usize;
        self.audio_frac_out %= rate_den;

        self.mixer.begin_frame(out_frames);
        if render_audio {
            if !self.hw.x1_buf.is_empty() {
                // The boards with two speakers take each side at 1.0, those with one both at 0.5.
                let name = self.rom_set.parent.unwrap_or(self.rom_set.shortname);
                if matches!(
                    name,
                    "extdwnhl"
                        | "jockeyc"
                        | "keroppi"
                        | "oisipuzl"
                        | "orbs"
                        | "setaroul"
                        | "sokonuke"
                ) {
                    self.mixer.mix_resampled_stereo(&self.hw.x1_buf, route(1.0, X1_010));
                } else {
                    self.mixer.mix_resampled_sum(&self.hw.x1_buf, route(0.50, X1_010));
                }
            }
            if !self.hw.fm_buf.is_empty() {
                match self.hw.spec.sound {
                    SoundKind::Ym3812OkiDirect => {
                        self.mixer.mix_resampled_stereo(&self.hw.fm_buf, route(0.50, OPL));
                    }
                    SoundKind::Z80Ym3438X1010 => {
                        self.mixer.mix_resampled_sum(&self.hw.fm_buf, route(0.30, YM3438));
                    }
                    _ => self.mixer.mix_resampled_stereo(&self.hw.fm_buf, route(0.50, YM2151)),
                }
            }
            if !self.hw.oki_buf.is_empty() {
                let oki = if self.hw.fm_buf.is_empty() { 1.0 } else { 0.50 };
                self.mixer.mix_resampled_mono(&self.hw.oki_buf, route(oki, MSM6295));
            }
        }
        let _ = self.mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        self.hw.reset_preserve_nvram();
        crate::m68k::reset(&mut self.maincpu, &mut self.hw);
        if let Some(ref mut z80) = self.z80 {
            *z80 = crate::z80::power_on();
        }
        self.coins = CoinImpulse::default();
        self.mixer.reset();
        self.audio_frac_out = 0;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame {
            width: self.rom_set.screen.width,
            height: self.rom_set.screen.height,
            rgba: &self.rgba_fb,
        }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
        let mut dsw = self.hw.spec.default_dsw;
        if self.hw.spec.is_daioh && config.difficulty != Difficulty::Default {
            let bits = match config.difficulty {
                Difficulty::Easiest | Difficulty::Easy => 0x0800,
                Difficulty::Normal => 0x0C00,
                Difficulty::Hard => 0x0400,
                Difficulty::Hardest => 0x0000,
                Difficulty::Default => 0x0C00,
            };
            dsw = (dsw & !0x0C00) | bits;
        }
        self.hw.in_dsw = dsw;
    }

    fn state(&mut self, io: &mut StateIo) {
        self.maincpu.state(io);
        if let Some(ref mut z80) = self.z80 {
            z80.state(io);
        }
        self.hw.state(io);
        self.coins.state(io);
        self.mixer.state(io);
        self.audio_frac_out.state(io);
    }

    fn nvram(&self) -> Option<&[u8]> {
        match self.hw.spec.map {
            MapKind::Zingzip
            | MapKind::Wrofaero
            | MapKind::Zombraid
            | MapKind::Orbs
            | MapKind::Keroppi
            | MapKind::Krzybowl
            | MapKind::Setaroul
            | MapKind::Jockeyc
            | MapKind::Inttoote => Some(&self.hw.nvram),
            _ => None,
        }
    }

    fn load_nvram(&mut self, data: &[u8]) {
        let len = data.len().min(self.hw.nvram.len());
        self.hw.nvram[..len].copy_from_slice(&data[..len]);
    }

    /// The work RAM each map's game runs from (MAME `seta.cpp`): $FFC000 on the Dragon Unit
    /// family but for the quiz games ($F00000), the NVRAM at $C00000 or $FFC000 on the roulette
    /// and Jockey Club boards.
    fn system_ram(&mut self) -> Option<&mut [u8]> {
        let hw = &mut self.hw;
        if self.rom_set.shortname.starts_with("qzkkl") {
            return Some(&mut hw.main_ram);
        }
        Some(match hw.spec.map {
            MapKind::Drgnunit
            | MapKind::Thunderl
            | MapKind::Thunderlbl
            | MapKind::Wits
            | MapKind::Wiggie => &mut hw.ram2[..0x4000],
            MapKind::Setaroul | MapKind::Jockeyc | MapKind::Inttoote => &mut hw.nvram[..0x4000],
            _ => &mut hw.main_ram,
        })
    }
}

/// Reconstructs a hardware region by combining any base region with `ROM_CONTINUE` chunks.
fn reconstruct_region(rom_set: &LoadedRomSet, name: &str, conts: &[ContinueChunk]) -> Vec<u8> {
    let mut out = rom_set.region(name).map(<[u8]>::to_vec).unwrap_or_default();
    for cc in conts {
        if cc.dst_region != name {
            continue;
        }
        if out.len() < cc.dst_total_size {
            out.resize(cc.dst_total_size, 0);
        }
        if let Some(src) = rom_set.region(cc.src_region) {
            for &(src_off, dst_off, len) in cc.chunks {
                for i in 0..len {
                    let s_idx = src_off + i;
                    let d_idx = dst_off + i * cc.stride;
                    if s_idx < src.len() && d_idx < out.len() {
                        out[d_idx] = src[s_idx];
                    }
                }
            }
        }
    }
    out
}

/// Reassembles a 24-bit 6bpp GFX region from either `_b0` + `_w1` or `_p0` + `_p1` + `_p2` or plain region.
/// Falls back to `user1` when a board (e.g. `kamenrid`, `magspeed`, `madshark`, `madsharkbl`)
/// shares a single tilemap ROM region across both X1-012 layers.
fn load_layer_rom(rom_set: &LoadedRomSet, base: &str) -> Vec<u8> {
    for prefix in [base, "user1"] {
        let b0_name = format!("{prefix}_b0");
        let w1_name = format!("{prefix}_w1");
        if let (Some(b0), Some(w1)) = (rom_set.region(&b0_name), rom_set.region(&w1_name)) {
            return interleave_24bit_byte_word_swap(b0, w1);
        }
        let p0_name = format!("{prefix}_p0");
        let p1_name = format!("{prefix}_p1");
        let p2_name = format!("{prefix}_p2");
        if let (Some(p0), Some(p1), Some(p2)) =
            (rom_set.region(&p0_name), rom_set.region(&p1_name), rom_set.region(&p2_name))
        {
            return interleave_24bit_three_bytes(p0, p1, p2);
        }
        if let Some(plain) = rom_set.region(prefix) {
            return plain.to_vec();
        }
    }
    if let Some(gt) = rom_set.region("gfxtemp") {
        return gt.to_vec();
    }
    Vec::new()
}

fn decode_seta1_sprites(spec: BoardSpec, rom: &[u8]) -> TileSet {
    if spec.is_wiggie || spec.is_superbar {
        let q = rom.len() / 4;
        let planes = [0, q * 8, q * 16, q * 24];
        let x_offs: [usize; 16] = [0, 1, 2, 3, 4, 5, 6, 7, 64, 65, 66, 67, 68, 69, 70, 71];
        let y_offs: [usize; 16] = if spec.is_wiggie {
            [0, 128, 32, 160, 16, 144, 48, 176, 8, 136, 40, 168, 24, 152, 56, 184]
        } else {
            [0, 16, 128, 144, 8, 24, 136, 152, 32, 48, 160, 176, 40, 56, 168, 184]
        };
        return decode_tiles_bitplanes(rom, 16, 16, &planes, &x_offs, &y_offs, 256, 16, 32, 0);
    }
    if spec.map == MapKind::Zingzipbl {
        let half = rom.len() / 2;
        let planes = [half * 8 + 8, half * 8, 8, 0];
        let x_offs: [usize; 16] = [0, 1, 2, 3, 4, 5, 6, 7, 256, 257, 258, 259, 260, 261, 262, 263];
        let mut y_offs = [0usize; 16];
        for (i, y) in y_offs.iter_mut().enumerate() {
            *y = i * 16;
        }
        return decode_tiles_bitplanes(rom, 16, 16, &planes, &x_offs, &y_offs, 512, 16, 32, 0);
    }
    if spec.map == MapKind::Setaroul {
        return decode_seta_16x16_4bpp_split(rom, 16, 0x100);
    }
    if spec.is_pairlove {
        return decode_seta_16x16_4bpp_split(rom, 32, 0x200);
    }
    decode_seta_16x16_4bpp_split(rom, 32, 0)
}

fn decode_seta1_layers(
    spec: BoardSpec,
    rom_set: &LoadedRomSet,
) -> (Option<TileSet>, Option<TileSet>, Option<TileSet>, Option<TileSet>) {
    match spec.layers {
        LayerGfxKind::None => (None, None, None, None),
        LayerGfxKind::Single4bpp => {
            let r2 = load_layer_rom(rom_set, "gfx2");
            (Some(decode_seta_tilemap_4bpp(&r2, 32, 0)), None, None, None)
        }
        LayerGfxKind::Single8bpp => {
            let r2 = load_layer_rom(rom_set, "gfx2");
            const PLANES: [usize; 8] = [0, 4, 8, 12, 16, 20, 24, 28];
            const X_OFFS: [usize; 16] =
                [768, 769, 770, 771, 512, 513, 514, 515, 256, 257, 258, 259, 0, 1, 2, 3];
            const Y_OFFS: [usize; 16] =
                [0, 32, 64, 96, 128, 160, 192, 224, 1024, 1056, 1088, 1120, 1152, 1184, 1216, 1248];
            let g0 =
                decode_tiles_bitplanes(&r2, 16, 16, &PLANES, &X_OFFS, &Y_OFFS, 2048, 16, 32, 0);
            (Some(g0), None, None, None)
        }
        LayerGfxKind::Dual4bppMsgundam => {
            let r2 = load_layer_rom(rom_set, "gfx2");
            let r3 = load_layer_rom(rom_set, "gfx3");
            (
                Some(decode_seta_tilemap_4bpp(&r2, 32, 0x400)),
                None,
                Some(decode_seta_tilemap_4bpp(&r3, 32, 0x200)),
                None,
            )
        }
        LayerGfxKind::Dual6bppBlandia => {
            let r2 = load_layer_rom(rom_set, "gfx2");
            let r3 = load_layer_rom(rom_set, "gfx3");
            (
                Some(decode_seta_tilemap_6bpp(&r2, 32, 16 * 32 + 64 * 32)),
                Some(decode_seta_tilemap_6bpp(&r2, 32, 16 * 32 + 64 * 32 * 3)),
                Some(decode_seta_tilemap_6bpp(&r3, 32, 16 * 32)),
                Some(decode_seta_tilemap_6bpp(&r3, 32, 16 * 32 + 64 * 32 * 2)),
            )
        }
        LayerGfxKind::Dual6bppJjsquawk => {
            let r2 = load_layer_rom(rom_set, "gfx2");
            let r3 = load_layer_rom(rom_set, "gfx3");
            (
                Some(decode_seta_tilemap_6bpp(&r2, 32, 16 * 32)),
                Some(decode_seta_tilemap_6bpp(&r2, 32, 16 * 32 + 64 * 32 * 2)),
                Some(decode_seta_tilemap_6bpp(&r3, 32, 16 * 32 + 64 * 32)),
                Some(decode_seta_tilemap_6bpp(&r3, 32, 16 * 32 + 64 * 32 * 3)),
            )
        }
        LayerGfxKind::Dual6bppJjsquawkb => {
            let r2 = load_layer_rom(rom_set, "gfx2");
            let r3 = load_layer_rom(rom_set, "gfx3");
            let decode_jjb = |rom: &[u8], colorbase: usize| -> TileSet {
                let half = rom.len() / 2;
                let planes = [half * 8, half * 8 + 4, 8, 12, 0, 4];
                const X_OFFS: [usize; 16] =
                    [384, 385, 386, 387, 256, 257, 258, 259, 128, 129, 130, 131, 0, 1, 2, 3];
                const Y_OFFS: [usize; 16] =
                    [0, 16, 32, 48, 64, 80, 96, 112, 512, 528, 544, 560, 576, 592, 608, 624];
                decode_tiles_bitplanes(
                    rom, 16, 16, &planes, &X_OFFS, &Y_OFFS, 1024, 64, 32, colorbase,
                )
            };
            (
                Some(decode_jjb(&r2, 16 * 32)),
                Some(decode_jjb(&r2, 16 * 32 + 64 * 32 * 2)),
                Some(decode_jjb(&r3, 16 * 32 + 64 * 32)),
                Some(decode_jjb(&r3, 16 * 32 + 64 * 32 * 3)),
            )
        }
        LayerGfxKind::DualZingzip => {
            let r2 = load_layer_rom(rom_set, "gfx2");
            let r3 = load_layer_rom(rom_set, "gfx3");
            (
                Some(decode_seta_tilemap_6bpp(&r2, 32, 16 * 32 * 2)),
                Some(decode_seta_tilemap_6bpp(&r2, 32, 16 * 32 * 2 + 64 * 32)),
                Some(decode_seta_tilemap_4bpp(&r3, 32, 16 * 32)),
                None,
            )
        }
        LayerGfxKind::DualZingzipbl => {
            let tmp = rom_set.region("gfxtemp").unwrap_or(&[]);
            let mut r2 = vec![0u8; 0x180000];
            let mut r3 = vec![0u8; 0x100000];
            if tmp.len() >= 0x200000 {
                r2[0x000000..0x080000].copy_from_slice(&tmp[0x000000..0x080000]);
                r2[0x080000..0x100000].copy_from_slice(&tmp[0x100000..0x180000]);
                r3[0x000000..0x080000].copy_from_slice(&tmp[0x080000..0x100000]);
                r3[0x080000..0x100000].copy_from_slice(&tmp[0x180000..0x200000]);
            }
            if let Some(extra) = rom_set.region("gfx2") {
                let n = extra.len().min(0x80000);
                r2[0x100000..0x100000 + n].copy_from_slice(&extra[..n]);
            }
            let third = r2.len() / 3;
            let planes6 = [third * 16 + 8, third * 16, third * 8 + 8, third * 8, 8, 0];
            const X6: [usize; 16] =
                [256, 257, 258, 259, 260, 261, 262, 263, 0, 1, 2, 3, 4, 5, 6, 7];
            let mut y16 = [0usize; 16];
            for (i, y) in y16.iter_mut().enumerate() {
                *y = i * 16;
            }
            let g0a = decode_tiles_bitplanes(&r2, 16, 16, &planes6, &X6, &y16, 512, 64, 32, 0x400);
            let g0b = decode_tiles_bitplanes(
                &r2,
                16,
                16,
                &planes6,
                &X6,
                &y16,
                512,
                64,
                32,
                0x400 + 0x800,
            );
            let half3 = r3.len() / 2;
            let planes4 = [half3 * 8 + 8, half3 * 8, 8, 0];
            const X4: [usize; 16] =
                [0, 1, 2, 3, 4, 5, 6, 7, 256, 257, 258, 259, 260, 261, 262, 263];
            let g1 = decode_tiles_bitplanes(&r3, 16, 16, &planes4, &X4, &y16, 512, 16, 32, 0x200);
            (Some(g0a), Some(g0b), Some(g1), None)
        }
    }
}

fn descramble_wiggie(rom: &mut [u8]) {
    const CONV: [usize; 16] =
        [0x0, 0x1, 0x8, 0x9, 0x2, 0x3, 0xA, 0xB, 0x4, 0x5, 0xC, 0xD, 0x6, 0x7, 0xE, 0xF];
    let mut tmp = [0u8; 16];
    let mut i = 0;
    while i + 16 <= rom.len() {
        tmp.copy_from_slice(&rom[i..i + 16]);
        for j in 0..16 {
            rom[i + j] = tmp[CONV[j]];
        }
        i += 16;
    }
}

#[inline]
fn read_be16(mem: &[u8], off: usize) -> u16 {
    if off + 1 < mem.len() { u16::from_be_bytes([mem[off], mem[off + 1]]) } else { 0xFFFF }
}

#[inline]
fn write_be16(mem: &mut [u8], off: usize, data: u16, mask: u16) {
    if off + 1 < mem.len() {
        let cur = u16::from_be_bytes([mem[off], mem[off + 1]]);
        let next = (cur & !mask) | (data & mask);
        let b = next.to_be_bytes();
        mem[off] = b[0];
        mem[off + 1] = b[1];
    }
}

/// Minimal Dallas DS2430A 1-Wire 256-bit EEPROM for `crazyfgt` protection.
///
/// Timings are in 16 MHz 68000 cycles (1 us = 16 cycles):
/// - Reset pulse: master pulls line low for >= 250 us (>= 4000 cycles).
/// - Presence pulse: slave pulls line low from +15..+240 us (+240..+3840 cycles) after release.
/// - Write bit: low < 30 us (< 480 cycles) = 1, low >= 30 us = 0 (LSB first).
/// - Read bit: master pulls low briefly and releases; slave returns the next output bit (LSB first).
struct Ds2430a {
    eeprom: [u8; 32],
    rom_id: [u8; 8],
    scratchpad: [u8; 32],
    line_high: bool,
    low_at: u64,
    presence_start: u64,
    presence_end: u64,
    phase: u8, // 0=idle, 1=rom_cmd, 2=mem_cmd, 3=recv_addr, 4=send_rom, 5=send_mem, 6=send_scratch, 7=write_scratch, 8=send_app
    shift_byte: u8,
    bit_idx: u8,
    addr: u8,
    out_bit: bool,
}

impl Ds2430a {
    fn new(init: &[u8]) -> Self {
        let mut eeprom = [0xFFu8; 32];
        let mut rom_id = [0x14, b'S', b'B', b'S', b'I', b'N', b'O', 0xBD];
        if init.len() >= 32 {
            eeprom.copy_from_slice(&init[..32]);
        }
        if init.len() >= 40 {
            rom_id.copy_from_slice(&init[32..40]);
        }
        Self {
            eeprom,
            rom_id,
            scratchpad: [0xFF; 32],
            line_high: true,
            low_at: 0,
            presence_start: 0,
            presence_end: 0,
            phase: 0,
            shift_byte: 0,
            bit_idx: 0,
            addr: 0,
            out_bit: true,
        }
    }

    fn reset_protocol(&mut self) {
        self.line_high = true;
        self.low_at = 0;
        self.presence_start = 0;
        self.presence_end = 0;
        self.phase = 0;
        self.shift_byte = 0;
        self.bit_idx = 0;
        self.addr = 0;
        self.out_bit = true;
    }

    fn write_line(&mut self, high: bool, at: u64) {
        if high == self.line_high {
            return;
        }
        self.line_high = high;
        if !high {
            self.low_at = at;
            // In send phases, latch the current output bit when master starts the read slot.
            match self.phase {
                4 => {
                    let b = self.rom_id.get(usize::from(self.addr)).copied().unwrap_or(0xFF);
                    self.out_bit = ((b >> self.bit_idx) & 1) != 0;
                    self.advance_send(8);
                }
                5 => {
                    let b = self.eeprom.get(usize::from(self.addr & 0x1F)).copied().unwrap_or(0xFF);
                    self.out_bit = ((b >> self.bit_idx) & 1) != 0;
                    self.advance_send(32);
                }
                6 => {
                    let b =
                        self.scratchpad.get(usize::from(self.addr & 0x1F)).copied().unwrap_or(0xFF);
                    self.out_bit = ((b >> self.bit_idx) & 1) != 0;
                    self.advance_send(32);
                }
                8 => {
                    self.out_bit = true;
                    self.advance_send(8);
                }
                _ => {}
            }
            return;
        }

        // Rising edge (master released line).
        let low_dur = at.saturating_sub(self.low_at);
        if low_dur >= 4_000 {
            // 1-Wire reset pulse (>= 250 us): schedule presence pulse and await ROM command.
            self.presence_start = at + 240;
            self.presence_end = at + 3_840;
            self.phase = 1;
            self.shift_byte = 0;
            self.bit_idx = 0;
            self.addr = 0;
            self.out_bit = true;
            return;
        }

        // Write slot for receive phases: short low (< 30 us) = 1, long low = 0.
        if matches!(self.phase, 1 | 2 | 3 | 7) {
            let bit = u8::from(low_dur < 480);
            self.shift_byte |= bit << self.bit_idx;
            self.bit_idx += 1;
            if self.bit_idx == 8 {
                let byte = self.shift_byte;
                self.shift_byte = 0;
                self.bit_idx = 0;
                match self.phase {
                    1 => match byte {
                        0x33 => {
                            // Read ROM (8 bytes)
                            self.addr = 0;
                            self.phase = 4;
                        }
                        0xCC => {
                            // Skip ROM -> memory function command
                            self.phase = 2;
                        }
                        _ => self.phase = 0,
                    },
                    2 => match byte {
                        0xF0 => self.phase = 3, // Read Memory (follows 1-byte address)
                        0xAA => self.phase = 3, // Read Scratchpad (follows 1-byte address)
                        0x0F => self.phase = 3, // Write Scratchpad
                        0xC3 => self.phase = 3, // Read Application Register
                        0x55 => {
                            // Copy Scratchpad (validation key follows, accept any)
                            self.eeprom.copy_from_slice(&self.scratchpad);
                            self.phase = 0;
                        }
                        _ => self.phase = 0,
                    },
                    3 => {
                        self.addr = byte;
                        // Determine target phase based on last mem cmd? Default to Read Memory (5).
                        self.phase = 5;
                    }
                    7 => {
                        self.scratchpad[usize::from(self.addr & 0x1F)] = byte;
                        self.addr = self.addr.wrapping_add(1);
                    }
                    _ => {}
                }
            }
        }
    }

    fn advance_send(&mut self, limit: u8) {
        self.bit_idx += 1;
        if self.bit_idx == 8 {
            self.bit_idx = 0;
            self.addr = self.addr.wrapping_add(1);
            if self.addr >= limit {
                self.phase = 0;
            }
        }
    }

    fn read_line(&self, at: u64) -> bool {
        if !self.line_high {
            return false;
        }
        if at >= self.presence_start && at < self.presence_end {
            return false;
        }
        self.out_bit
    }
}

impl Stateful for Ds2430a {
    fn state(&mut self, io: &mut StateIo) {
        self.eeprom.state(io);
        self.rom_id.state(io);
        self.scratchpad.state(io);
        self.line_high.state(io);
        self.low_at.state(io);
        self.presence_start.state(io);
        self.presence_end.state(io);
        self.phase.state(io);
        self.shift_byte.state(io);
        self.bit_idx.state(io);
        self.addr.state(io);
        self.out_bit.state(io);
    }
}

fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(Seta1Driver::new(rom_set, config)))
}
