//! Extended Pac-Man hardware family (`pacman_ext`) arcade board driver.
//!
//! Covers all 104 remaining sets in audited MAME `mame0289` `src/mame/pacman/pacman.cpp`
//! (`BSD-3-Clause`) not already provided by `src/golden/pacman_roms.rs`:
//! - Crush Roller / Make Trax / Korosuke / Magic Brush / Sidam Crush Roller (`crush`, `maketrax`, `crushs`, etc.)
//! - Techstar / Telko / Amenip / Sigma (`eyes`, `mrtnt`, `eggor`, `lizwiz`, `woodpeck`, `nmouse`, `ponpoko`, `candory`)
//! - Bally Midway (`pacplus`, `jumpshot`, `shootbul`)
//! - Sega (`alibaba`, `alibabab`)
//! - Sanritsu (`dremshpr` with AY-3-8910 + VBLANK NMI, `vanvan` with dual SN76496 + VBLANK NMI)
//! - Epos daughterboards (`theglobp`, `sprglobp`, `beastfp`, `bwcasino`, `acitya`, `eeekkp`, `sprglobp2`, `sprglbpg`, `theglobme`)
//! - Signetics S2650 conversions (`drivfrcp`, `8bpm`, `porky` with SN76496 and per-column scroll)
//! - Trivia, multi-game, and bootleg/hack conversions (`bigbucks`, `rocktrv2`, `birdiy`, `cannonbp`,
//!   `numcrash`, `clubpacm`, `mspactwin`, `mschamp`, `superabc`, `piranha`, `mspacii`, `pengojpm`,
//!   and remaining Ms. Pac-Man / Puck Man PCB variants).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_s2650::{Bus as S2650Bus, Cpu as S2650Cpu};
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{
    AyRunner, SAMPLES_PER_FRAME, SnRunner, SpriteRenderParams, WsgRunner, Z80_CYCLES_PER_FRAME,
    assemble_optional_region, assemble_region, decode_alibaba_clock, decode_color_lut,
    decode_crush4_tiles_and_sprites, decode_namco_32_rbg, decode_namco_32_rgb,
    decode_tiles_and_sprites, render_alibaba_clock, render_pacman_sprites, render_s2650_video,
    render_standard_tilemap,
};
use super::decrypt::{
    EposVariant, build_epos_banks, decode_mspactwin, descramble_superabc_gfx, init_8bpm,
    init_alibaba_gfx2, init_clubpacma, init_eyes, init_jumpshot, init_mspackpls, init_mspacmbe,
    init_pacplus, init_pengomc1, init_ponpoko, init_porky, init_rocktrv2, init_sprglobp2,
    init_woodpek,
};
use super::manifests_pacman::PACMAN_EXT_PLANS;
use crate::drive::{Drive, Shifter};
use crate::golden::pacman::{build_mspacman_banks, mspacman_trap};
use crate::{ArcadeDriver, ArcadePad, ControlHint, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for extended Pac-Man hardware sets.
pub const DRIVER_ID: &str = "pacman_ext";

/// Z80 clock frequency in Hz (`18.432 MHz / 6`).
const Z80_CLOCK_HZ: u64 = 3_072_000;
/// S2650 processor cycle rate in Hz (`18.432 MHz / 6 / 2 / 3 = 512,000 Hz`).
const S2650_CYCLE_RATE_HZ: u64 = 512_000;
/// S2650 processor cycles per frame (`512,000 / 60.606061 = 8,448`).
const S2650_CYCLES_PER_FRAME: u64 = 8_448;
/// S2650 processor cycles of VBLANK (`2,500 us` at `512,000 Hz` = `1,280`).
const S2650_VBLANK_LEN: u64 = 1_280;
/// Sound chip clock (`14.318 MHz / 8 ~= 1,789,750 Hz`) used by `dremshpr`, `vanvan`, `crushs`.
const NTSC_SUB_CLOCK_HZ: u64 = 1_789_750;

/// Signetics S2650 board sub-variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum S2650Kind {
    /// Driving Force (`drivfrcp`).
    Drivfrcp,
    /// Eight Ball Action (`8bpm`).
    EightBpm,
    /// Porky (`porky`, 2-bank switched ROM).
    Porky,
}

/// Hardware board sub-architecture within `pacman_ext`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoardKind {
    /// Standard 16 KB mirrored Pac-Man map.
    Pacman,
    /// 32 KB linear Pac-Man map (`0x0000..=0x3FFF` + `0x8000..=0xBFFF`).
    Woodpek,
    /// 32 KB linear map with RBG swapped color PROM (`mspacmanbgf`, `mspacmanbco`).
    WoodpekRbg,
    /// Ms. Pac-Man aux board with two 64 KB banks and trap addresses.
    MsPacman,
    /// Crush Roller set 5 (`crush4` split-half GFX layout).
    Crush4,
    /// Make Trax / Crush Roller with protection chip at `0x5004`/`0x5080..0x50FF`.
    Maketrax,
    /// Magic Brush / Crush Roller bootleg 2 (`mbrush_prot_r` at `0x5080..0x50FF`).
    Mbrush,
    /// Sidam Crush Roller (`crushs`, AY-3-8912 @ 1.78975 MHz on ports 0/1, DSW1 on port 2).
    Crushs,
    /// Piranha (`woodpek` map + `piranha_interrupt_vector_w`).
    Piranha,
    /// Naughty Mouse (`pacman` map + `nmouse_interrupt_vector_w`).
    Nmouse,
    /// Ms. Pac-Man II (`woodpek` map + `mspacii_interrupt_vector_w` + `0x504D..=0x506F` prot).
    MsPacii,
    /// Birdiy (shifted WSG/spriteram2, latch bit 1 IRQ, mirrored sprites, IM 1).
    Birdiy,
    /// Cannon Ball (`0x4800..=0x4BFF` RAM + `0x3000..=0x3FFF` protection).
    Cannonbp,
    /// Ali Baba and 40 Thieves (custom map, two latches, mystery clock overlay).
    Alibaba,
    /// Dream Shopper (VBLANK NMI, AY-3-8910 on ports 6/7).
    Dremshpr,
    /// Van-Van Car (VBLANK NMI, dual SN76496 on ports 1/2).
    Vanvan,
    /// Epos 4-bank daughterboard (`theglobp`, `acitya`, `eeekkp`).
    Epos(EposVariant),
    /// Pacman Club (`clubpacm` / `clubpacma`, sublatch + muxed input on `clubpacm`).
    ClubPacm,
    /// Ms Pac Man Twin (`mspactwin`, separate decrypted opcodes + sublatch).
    MsPacTwin,
    /// Ms. Pacman Champion Edition (`mschamp`, 2-bank 32 KB ROM + port mux).
    MsChamp,
    /// Super ABC multigame kit (8-bank 64 KB ROM + 8-bank GFX + 2 KB NVRAM).
    SuperAbc,
    /// Number Crash (`numcrash`, custom ROM map + active-high `IN0` bit 6).
    NumCrash,
    /// Big Bucks (`bigbucks`, question ROM via 16-bit I/O port + 1200 Hz periodic IRQ).
    BigBucks,
    /// MTV Rock-N-Roll Trivia Part 2 (`rocktrv2`, banked question ROM + prot regs).
    RockTrv2,
    /// Pengo bootleg on Pac-Man hardware (`pengojpm`, custom map at `0x8000`/`0x9000`/`0xF000`).
    PengoJpm,
    /// Signetics S2650 conversion (`drivfrcp`, `8bpm`, `porky`).
    S2650(S2650Kind),
}

/// ROM/GFX initialization transform applied once at load time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InitKind {
    /// No ROM/GFX transform.
    None,
    /// `init_eyes`: CPU D3/D5 swap + GFX eyes decode.
    Eyes,
    /// `init_woodpek`: GFX eyes decode only.
    Woodpek,
    /// `init_ponpoko`: GFX tile/sprite byte reorder.
    Ponpoko,
    /// `init_pacplus`: Pac-Man Plus ROM decryption.
    PacPlus,
    /// `init_jumpshot`: Jump Shot / Shoot the Bull ROM decryption.
    Jumpshot,
    /// `init_mspacmbe`: Ms. Pac-Man bootleg A0/A1 swap.
    MsPacmbe,
    /// `init_mspackpls`: Miss Packman Plus D3/D4 swap.
    MsPackpls,
    /// `init_pengomc1`: 256-byte page byte reversal.
    PengoMc1,
    /// `init_clubpacma`: D6/D7 swap.
    ClubPacma,
    /// `init_mspactwin`: Separate opcode/operand decryption.
    MsPacTwin,
    /// `init_superabc`: Descramble `user1` into `gfx1`.
    SuperAbc,
    /// `init_alibaba`: Reorder mystery clock graphics in `gfx2`.
    Alibaba,
    /// `init_sprglobp2`: Super Glob bootleg XOR table.
    SprGlobp2,
    /// `init_8bpm`: S2650 D0/D6 swap.
    EightBpm,
    /// `init_porky`: S2650 D0/D4 swap.
    Porky,
    /// `init_rocktrv2`: Bad dump checksum byte patch.
    RockTrv2,
}

/// Input port and default DIP switch mapping profile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputProfile {
    /// Standard Pac-Man / Ms. Pac-Man (`dsw1 = 0xC9`, `dsw2 = 0xFF`).
    Pacman,
    /// Crush Roller / Make Trax (`IN1` bits 4 and 7 low, `dsw1 = 0x31`).
    Maketrax,
    /// Korosuke Roller (`IN0` bit 5 = P2 BTN1, bit 6 = COIN1, bit 7 = P1 BTN1, `dsw1 = 0x31`).
    Korosuke,
    /// Magic Brush / Crush Roller bootleg 2 (`IN1` bits 4 and 7 low, `dsw1 = 0x39`).
    Mbrush,
    /// Sidam Crush Roller (`crushs`, `dsw1 = 0xF0`, `dsw2 = 0x00`).
    Crushs,
    /// Eyes / Mr. TNT / Lizard Wizard (`IN0` bit 7 = COIN2, `IN1` bit 4 = P1 BTN1, `dsw1 = 0xFB`).
    Eyes,
    /// Woodpecker / Birdiy (`IN1` bit 4 = P1 BTN1, bit 7 = P2 BTN1, `dsw1 = 0xC9`/`0xE9`).
    Woodpek,
    /// Ponpoko / Candory (active-HIGH controls, `dsw1 = 0xE1`, `dsw2 = 0xB1`).
    Ponpoko,
    /// Ali Baba (`IN0` bit 6 = P1 BTN1, bit 7 = COIN2, `IN1` bit 4 = P2 BTN1, `dsw1 = 0xC9`).
    Alibaba,
    /// Dream Shopper / Van-Van Car (`IN0` bit 4 = P1 BTN1, `IN1` bit 4 = P2 BTN1, `dsw1 = 0xFE`).
    Vanvan,
    /// The Glob / Super Glob / Beastie Feastie (`IN1` bit 5 = BTN1/START1, bit 6 = BTN2/START2, `dsw1 = 0xDF`).
    TheGlobp,
    /// Boardwalk Casino / Atlantic City Action (6 buttons on `IN0`/`IN1`, `dsw1 = 0xDF`).
    BwCasino,
    /// Eeekk! (`IN1` bit 6 = P1 BTN1/START2, `IN0` bit 7 = P2 BTN1, `dsw1 = 0xD3`).
    Eeekkp,
    /// Jump Shot (`IN1` bit 5 = P1 BTN1, bit 6 = P2 BTN1, `dsw1 = 0xDD`).
    Jumpshot,
    /// Shoot the Bull (`IN1` bit 5 = BTN1, bit 6 = START1, `dsw1 = 0xFF`).
    Shootbul,
    /// Cannon Ball (`IN0` bit 7 = P1 BTN1, `IN1` bit 7 = P2 BTN1, `dsw1 = 0xE7`).
    Cannonbp,
    /// Pengo bootleg on Pac-Man hardware (`IN0` bit 7 = P1 BTN1, `IN1` bit 7 = P2 BTN1, `dsw1 = 0xBC`).
    PengoJpm,
    /// Number Crash (`IN0` bit 6 = active-high 1, `IN1` bit 0 = BTN1, bit 5 = COIN1, bit 6 = START1).
    NumCrash,
    /// Big Bucks (`dsw1 = 0x3C`, `dsw2 = 0x00`).
    BigBucks,
    /// Rock-N-Roll Trivia Part 2 (`dsw1 = 0xF3`, `dsw2 = 0xFF`).
    RockTrv2,
    /// Club Pac-Man (muxed `IN0`/`IN1` low nibble via latch q4/q5).
    ClubPacm,
    /// Ms. Pacman Champion Edition (`dsw2 = 0xF9` with Game bit 3 set).
    MsChamp,
    /// Super ABC (`dsw1 = 0xCF`).
    SuperAbc,
    /// Driving Force S2650 (2-way steer + Gas/Brake/Shift, `dsw1 = 0x00`).
    Drivfrcp,
    /// Eight Ball Action S2650 (`IN1` bit 5 = START1/BTN1, bit 6 = START2/BTN2, `dsw1 = 0x00`).
    EightBpm,
    /// Porky S2650 (`IN0` bit 0 = BTN1, bit 3 = BTN2, `dsw1 = 0x00`).
    Porky,
}

/// Complete hardware profile for one `pacman_ext` shortname.
#[derive(Clone, Copy, Debug)]
pub struct BoardProfile {
    /// Board memory map / sound / CPU architecture.
    pub board: BoardKind,
    /// Load-time decryption or GFX descramble step.
    pub init: InitKind,
    /// Input port and default DIP mapping.
    pub input: InputProfile,
}

/// Resolves a `pacman_ext` shortname to its exact MAME [`BoardProfile`].
#[must_use]
pub fn profile_for_shortname(shortname: &str) -> BoardProfile {
    let bp = |board, init, input| BoardProfile { board, init, input };
    match shortname {
        // Standard Pac-Man family
        "pacmansp" => bp(BoardKind::Pacman, InitKind::None, InputProfile::Pacman),
        "pacplus" => bp(BoardKind::Pacman, InitKind::PacPlus, InputProfile::Pacman),
        "jumpshot" | "jumpshotp" => {
            bp(BoardKind::Pacman, InitKind::Jumpshot, InputProfile::Jumpshot)
        }
        "shootbul" => bp(BoardKind::Pacman, InitKind::Jumpshot, InputProfile::Shootbul),
        "eyes" | "eyes2" | "eyesb" | "eyeszac" | "mrtnt" | "eggor" => {
            bp(BoardKind::Pacman, InitKind::Eyes, InputProfile::Eyes)
        }
        "eyeszacb" | "gorkans" => bp(BoardKind::Pacman, InitKind::None, InputProfile::Eyes),

        // Crush Roller / Make Trax / Korosuke / Magic Brush
        "crush" | "crush3" | "maketrax" | "maketrxb" | "crushbl3" => {
            bp(BoardKind::Maketrax, InitKind::None, InputProfile::Maketrax)
        }
        "korosuke" => bp(BoardKind::Maketrax, InitKind::None, InputProfile::Korosuke),
        "crushbl2" | "mbrush" => bp(BoardKind::Mbrush, InitKind::None, InputProfile::Mbrush),
        "crush2" | "crushrlf" | "crushbl" | "paintrlr" | "painter" => {
            bp(BoardKind::Pacman, InitKind::None, InputProfile::Maketrax)
        }
        "crush4" => bp(BoardKind::Pacman, InitKind::Eyes, InputProfile::Maketrax),
        "crush5" => bp(BoardKind::Crush4, InitKind::None, InputProfile::Maketrax),
        "crushs" => bp(BoardKind::Crushs, InitKind::None, InputProfile::Crushs),

        // Ms. Pac-Man aux board clones
        "pacgal2" | "mspacmancr" => bp(BoardKind::MsPacman, InitKind::None, InputProfile::Pacman),

        // Woodpek 32 KB linear ROM family
        "lizwiz" => bp(BoardKind::Woodpek, InitKind::None, InputProfile::Eyes),
        "woodpeck" | "woodpeca" => bp(BoardKind::Woodpek, InitKind::Woodpek, InputProfile::Woodpek),
        "ponpoko" | "ponpokov" | "candory" => {
            bp(BoardKind::Woodpek, InitKind::Ponpoko, InputProfile::Ponpoko)
        }
        "mspacmbe" => bp(BoardKind::Woodpek, InitKind::MsPacmbe, InputProfile::Pacman),
        "mspackpls" => bp(BoardKind::Woodpek, InitKind::MsPackpls, InputProfile::Pacman),
        "mspacmbn" => bp(BoardKind::Woodpek, InitKind::PengoMc1, InputProfile::Pacman),
        "mspacmanbgf" | "mspacmanbco" => {
            bp(BoardKind::WoodpekRbg, InitKind::None, InputProfile::Pacman)
        }
        "mspacmab6" | "mspacmanhnc" | "mspacmanbg" | "mspacmanbg2" | "mspacmanbgd"
        | "mspacmanblt" | "mspacmanblt2" | "mspacmanblt3" | "mspacmanblt4" | "mspacmanbcc"
        | "mspacmanbhe" | "mspacmanbi" | "mspacmanbgc" | "mspacmanbpl" => {
            bp(BoardKind::Woodpek, InitKind::None, InputProfile::Pacman)
        }

        // Vector-scrambling sync bus variants
        "piranha" | "piranhao" | "mspacmab3" | "mspacmab5" | "abscam" | "titanpac" => {
            bp(BoardKind::Piranha, InitKind::Eyes, InputProfile::Pacman)
        }
        "nmouse" | "nmouseb" => bp(BoardKind::Nmouse, InitKind::Eyes, InputProfile::Pacman),
        "mspacii" | "mspacii2" => bp(BoardKind::MsPacii, InitKind::None, InputProfile::Pacman),

        // Distinct Pac-Man PCB conversions
        "birdiy" => bp(BoardKind::Birdiy, InitKind::None, InputProfile::Woodpek),
        "cannonbp" => bp(BoardKind::Cannonbp, InitKind::None, InputProfile::Cannonbp),
        "alibaba" | "alibabab" => bp(BoardKind::Alibaba, InitKind::Alibaba, InputProfile::Alibaba),
        "dremshpr" => bp(BoardKind::Dremshpr, InitKind::None, InputProfile::Vanvan),
        "vanvan" | "vanvank" | "vanvanb" => {
            bp(BoardKind::Vanvan, InitKind::None, InputProfile::Vanvan)
        }
        "theglobp" | "theglobpa" | "sprglobp" | "beastfp" | "beastfpa" => {
            bp(BoardKind::Epos(EposVariant::TheGlobp), InitKind::None, InputProfile::TheGlobp)
        }
        "bwcasino" | "acitya" => {
            bp(BoardKind::Epos(EposVariant::Acitya), InitKind::None, InputProfile::BwCasino)
        }
        "eeekkp" => bp(BoardKind::Epos(EposVariant::Eeekkp), InitKind::None, InputProfile::Eeekkp),
        "sprglbpg" => bp(BoardKind::Pacman, InitKind::None, InputProfile::TheGlobp),
        "sprglobp2" => bp(BoardKind::Pacman, InitKind::SprGlobp2, InputProfile::TheGlobp),
        "theglobme" => bp(BoardKind::Woodpek, InitKind::None, InputProfile::TheGlobp),
        "clubpacm" => bp(BoardKind::ClubPacm, InitKind::None, InputProfile::ClubPacm),
        "clubpacma" => bp(BoardKind::ClubPacm, InitKind::ClubPacma, InputProfile::Pacman),
        "mspactwin" | "mspactwina" => {
            bp(BoardKind::MsPacTwin, InitKind::MsPacTwin, InputProfile::Pacman)
        }
        "mschamp" | "mschamps" => bp(BoardKind::MsChamp, InitKind::None, InputProfile::MsChamp),
        "superabc" | "superabco" => {
            bp(BoardKind::SuperAbc, InitKind::SuperAbc, InputProfile::SuperAbc)
        }
        "numcrash" => bp(BoardKind::NumCrash, InitKind::None, InputProfile::NumCrash),
        "bigbucks" => bp(BoardKind::BigBucks, InitKind::None, InputProfile::BigBucks),
        "rocktrv2" => bp(BoardKind::RockTrv2, InitKind::RockTrv2, InputProfile::RockTrv2),
        "pengojpm" | "pengopac" | "pengomc2" | "pinguinos" => {
            bp(BoardKind::PengoJpm, InitKind::None, InputProfile::PengoJpm)
        }
        "pengomc1" => bp(BoardKind::PengoJpm, InitKind::PengoMc1, InputProfile::PengoJpm),
        "drivfrcp" => {
            bp(BoardKind::S2650(S2650Kind::Drivfrcp), InitKind::None, InputProfile::Drivfrcp)
        }
        "8bpm" => {
            bp(BoardKind::S2650(S2650Kind::EightBpm), InitKind::EightBpm, InputProfile::EightBpm)
        }
        "porky" => bp(BoardKind::S2650(S2650Kind::Porky), InitKind::Porky, InputProfile::Porky),
        _ => bp(BoardKind::Pacman, InitKind::None, InputProfile::Pacman),
    }
}

/// Active sound hardware subsystem for a `pacman_ext` board.
enum SoundChip {
    Wsg(WsgRunner),
    Ay(AyRunner),
    DualSn(SnRunner, SnRunner),
    SingleSn(SnRunner),
}

impl SoundChip {
    fn reset(&mut self) {
        match self {
            Self::Wsg(w) => w.reset(),
            Self::Ay(a) => a.reset(),
            Self::DualSn(s1, s2) => {
                s1.reset();
                s2.reset();
            }
            Self::SingleSn(s) => s.reset(),
        }
    }

    fn begin_frame(&mut self, start_cycle: u64) {
        match self {
            Self::Wsg(w) => w.begin_frame(start_cycle),
            Self::Ay(a) => a.begin_frame(start_cycle),
            Self::DualSn(s1, s2) => {
                s1.begin_frame();
                s2.begin_frame();
            }
            Self::SingleSn(s) => s.begin_frame(),
        }
    }

    fn finish_frame(&mut self, end_cycle: u64, mixer: &mut AudioMixer, render_audio: bool) {
        match self {
            Self::Wsg(w) => w.finish_frame(end_cycle, mixer, render_audio),
            Self::Ay(a) => a.finish_frame(end_cycle, mixer, 192, render_audio),
            Self::DualSn(s1, s2) => {
                s1.finish_frame(end_cycle, mixer, 160, render_audio);
                s2.finish_frame(end_cycle, mixer, 160, render_audio);
            }
            Self::SingleSn(s) => s.finish_frame(end_cycle, mixer, 224, render_audio),
        }
    }
}

impl Stateful for SoundChip {
    fn state(&mut self, io: &mut StateIo) {
        match self {
            Self::Wsg(w) => w.state(io),
            Self::Ay(a) => a.state(io),
            Self::DualSn(s1, s2) => {
                s1.state(io);
                s2.state(io);
            }
            Self::SingleSn(s) => s.state(io),
        }
    }
}

/// Bus implementation for all Z80-based `pacman_ext` boards.
struct PacmanExtZ80Bus<'a> {
    board: BoardKind,
    input_profile: InputProfile,
    rom_main: &'a [u8],
    rom_alt: &'a [u8],
    epos_banks: &'a [[u8; 0x4000]; 4],
    question_rom: &'a [u8],
    vram: &'a mut [u8; 0x0400],
    cram: &'a mut [u8; 0x0400],
    /// `0x0000..0x0400`: `0x4C00..=0x4FFF` work RAM + spriteram;
    /// `0x0400..0x0800`: `0x4800..=0x4BFF` extra RAM (`dremshpr`/`vanvan`/`cannonbp`/`superabc`/`pengojpm`) or Ali Baba `0x9000..=0x93FF`;
    /// `0x0800..0x1800`: `pengojpm` `0xF000..=0xFFFF` extra 4 KB RAM.
    ram: &'a mut [u8; 0x1800],
    spriteram2: &'a mut [u8; 0x0010],
    sound: &'a mut SoundChip,
    irq_enable: &'a mut bool,
    irq_pending: &'a mut bool,
    nmi_pending: &'a mut bool,
    irq_vector: &'a mut u8,
    flip_screen: &'a mut bool,
    charbank: &'a mut u8,
    spritebank: &'a mut u8,
    aux_bank: &'a mut bool,
    epos_counter: &'a mut u8,
    maketrax_counter: &'a mut u8,
    maketrax_offset: &'a mut u8,
    maketrax_disable: &'a mut bool,
    cannonb_bit: &'a mut u8,
    mystery_control: &'a mut u8,
    mystery_clock: &'a mut u8,
    mystery_prescaler: &'a mut u8,
    prng_state: &'a mut u32,
    sublatch: &'a mut u8,
    latch_bits: &'a mut u8,
    mschamp_bank: &'a mut u8,
    mschamp_mux: &'a mut u8,
    mschamp_mux_data: &'a mut u8,
    bigbucks_bank: &'a mut u8,
    rocktrv2_bank: &'a mut u8,
    rocktrv2_prot: &'a mut [u8; 4],
    superabc_bank: &'a mut u8,
    in0: u8,
    in1: u8,
    p1_nibble: u8,
    p2_nibble: u8,
    dsw1: u8,
    dsw2: u8,
}

impl PacmanExtZ80Bus<'_> {
    /// Ali Baba's mystery item: what the board reads there is not documented; MAME 0.289 answers
    /// with its machine's random numbers (`pacman.cpp` mystery_1_r, `machine.cpp` rand), seeded
    /// at power on, and so does this.
    fn next_prng(&mut self) -> u8 {
        let x = self.prng_state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        *self.prng_state = x;
        (x.rotate_left(16) & 0x0F) as u8
    }

    fn read_maketrax_port2(&self, offset: u16) -> u8 {
        const PROT: [u8; 0x1E] = [
            0x00, 0xC0, 0x00, 0x40, 0xC0, 0x40, 0x00, 0xC0, 0x00, 0x40, 0x00, 0xC0, 0x00, 0x40,
            0xC0, 0x40, 0x00, 0xC0, 0x00, 0x40, 0x00, 0xC0, 0x00, 0x40, 0xC0, 0x40, 0x00, 0xC0,
            0x00, 0x40,
        ];
        let base = self.dsw1 & 0x3F;
        if !*self.maketrax_disable {
            return PROT[usize::from(*self.maketrax_offset) % 0x1E] | base;
        }
        match offset {
            0x01 | 0x04 => base | 0x40,
            0x05 | 0x0E | 0x10 => base | 0xC0,
            _ => base,
        }
    }

    fn read_maketrax_port3(&self, offset: u16) -> u8 {
        const PROT: [u8; 0x1E] = [
            0x1F, 0x3F, 0x2F, 0x2F, 0x0F, 0x0F, 0x0F, 0x3F, 0x0F, 0x0F, 0x1C, 0x3C, 0x2C, 0x2C,
            0x0C, 0x0C, 0x0C, 0x3C, 0x0C, 0x0C, 0x11, 0x31, 0x21, 0x21, 0x01, 0x01, 0x01, 0x31,
            0x01, 0x01,
        ];
        if !*self.maketrax_disable {
            return PROT[usize::from(*self.maketrax_offset) % 0x1E];
        }
        match offset {
            0x00 => 0x1F,
            0x09 => 0x30,
            0x0C => 0x00,
            _ => 0x20,
        }
    }

    fn read_mbrush_prot(&self, offset: u16) -> u8 {
        let base = self.dsw1 & 0x3F;
        match offset {
            0x00 | 0x04 | 0x07 | 0x0E | 0x0F => 0xC0 | base,
            0x40 | 0x41 | 0x47 | 0x49 | 0x4D | 0x5D => 0x00,
            0x42 | 0x43 | 0x46 | 0x4C | 0x50 => 0x02,
            0x7F => 0x10,
            _ => base,
        }
    }

    fn clubpacm_in_low(&self) -> u8 {
        let mut data = 0x0Fu8;
        if (*self.latch_bits & (1 << 5)) == 0 {
            data &= self.p1_nibble;
        }
        if (*self.latch_bits & (1 << 4)) == 0 {
            data &= self.p2_nibble;
        }
        data
    }

    fn read_in0(&self) -> u8 {
        if self.board == BoardKind::ClubPacm && self.input_profile == InputProfile::ClubPacm {
            (self.in0 & 0xF0) | (self.clubpacm_in_low() & 0x0F)
        } else {
            self.in0
        }
    }

    fn read_in1(&self) -> u8 {
        if self.board == BoardKind::ClubPacm && self.input_profile == InputProfile::ClubPacm {
            (self.in1 & 0xF0) | (self.clubpacm_in_low() & 0x0F)
        } else {
            self.in1
        }
    }

    fn write_standard_latch(&mut self, reg: u8, value: u8, at: u64) {
        let bit = value & 1;
        if bit != 0 {
            *self.latch_bits |= 1 << (reg & 7);
        } else {
            *self.latch_bits &= !(1 << (reg & 7));
        }
        match self.board {
            BoardKind::Birdiy => match reg & 7 {
                1 => {
                    *self.irq_enable = bit != 0;
                    if !*self.irq_enable {
                        *self.irq_pending = false;
                    }
                }
                3 => *self.flip_screen = bit != 0,
                _ => {}
            },
            BoardKind::Dremshpr | BoardKind::Vanvan => match reg & 7 {
                0 => {
                    *self.irq_enable = bit != 0;
                    if !*self.irq_enable {
                        *self.nmi_pending = false;
                    }
                }
                3 => *self.flip_screen = bit != 0,
                _ => {}
            },
            _ => match reg & 7 {
                0 => {
                    *self.irq_enable = bit != 0;
                    if !*self.irq_enable {
                        *self.irq_pending = false;
                    }
                }
                1 => {
                    if let SoundChip::Wsg(w) = self.sound {
                        w.set_enabled(bit != 0, at);
                    }
                }
                3 if self.board != BoardKind::NumCrash => {
                    *self.flip_screen = bit != 0;
                }
                _ => {}
            },
        }
    }

    fn read_rom(&mut self, addr: u16, is_fetch: bool) -> u8 {
        match self.board {
            BoardKind::MsPacman => {
                if let Some(en) = mspacman_trap(addr) {
                    *self.aux_bank = en;
                }
                let bank = if *self.aux_bank { self.rom_alt } else { self.rom_main };
                bank.get(usize::from(addr)).copied().unwrap_or(0xFF)
            }
            BoardKind::Epos(_) => {
                let bank_idx = usize::from(*self.epos_counter & 3);
                self.epos_banks[bank_idx][usize::from(addr & 0x3FFF)]
            }
            BoardKind::MsPacTwin => {
                let src = if is_fetch { self.rom_alt } else { self.rom_main };
                let eff = if (0x6000..=0x7FFF).contains(&addr) { addr - 0x4000 } else { addr };
                src.get(usize::from(eff)).copied().unwrap_or(0xFF)
            }
            BoardKind::MsChamp => {
                let bank_off = usize::from(*self.mschamp_bank) * 0x8000;
                let idx = if addr < 0x4000 {
                    bank_off + usize::from(addr)
                } else {
                    bank_off + 0x4000 + usize::from(addr - 0x8000)
                };
                self.rom_main.get(idx).copied().unwrap_or(0xFF)
            }
            BoardKind::SuperAbc => {
                let bank_base = usize::from(*self.superabc_bank & 7) * 0x10000;
                let idx = match addr {
                    0x0000..=0x3FFF => bank_base + usize::from(addr),
                    0x8000..=0x9FFF => bank_base + 0x4000 + usize::from(addr - 0x8000),
                    0xA000..=0xBFFF => bank_base + 0xA000 + usize::from(addr - 0xA000),
                    _ => return 0xFF,
                };
                self.rom_main.get(idx).copied().unwrap_or(0xFF)
            }
            BoardKind::Woodpek
            | BoardKind::WoodpekRbg
            | BoardKind::Piranha
            | BoardKind::MsPacii
            | BoardKind::ClubPacm
            | BoardKind::Dremshpr
            | BoardKind::Vanvan
            | BoardKind::NumCrash
            | BoardKind::BigBucks => self.rom_main.get(usize::from(addr)).copied().unwrap_or(0xFF),
            BoardKind::Alibaba => match addr {
                0x0000..=0x3FFF | 0x8000..=0x8FFF => {
                    self.rom_main.get(usize::from(addr)).copied().unwrap_or(0xFF)
                }
                0xA000..=0xBFFF => {
                    let idx = 0xA000 + usize::from(addr & 0x07FF);
                    self.rom_main.get(idx).copied().unwrap_or(0xFF)
                }
                _ => 0xFF,
            },
            BoardKind::RockTrv2 => match addr {
                0x0000..=0x3FFF | 0x6000..=0x7FFF => {
                    self.rom_main.get(usize::from(addr)).copied().unwrap_or(0xFF)
                }
                0x8000..=0xFFFF => {
                    let off =
                        usize::from(addr - 0x8000) | (usize::from(*self.rocktrv2_bank) * 0x8000);
                    self.question_rom.get(off).copied().unwrap_or(0xFF)
                }
                _ => 0xFF,
            },
            BoardKind::PengoJpm => self.rom_main.get(usize::from(addr)).copied().unwrap_or(0xFF),
            BoardKind::Cannonbp => {
                if (0x3000..=0x3FFF).contains(&addr) {
                    let off = addr - 0x3000;
                    return match off {
                        0x0000 | 0x0003 | 0x0012 => 0x00,
                        0x0004 => {
                            *self.cannonb_bit = 7;
                            0x00
                        }
                        0x0001 => {
                            if *self.cannonb_bit <= 7 {
                                let b = ((0x46u8 >> *self.cannonb_bit) & 1) << 7;
                                *self.cannonb_bit = self.cannonb_bit.wrapping_sub(1);
                                b
                            } else {
                                0xFF
                            }
                        }
                        0x0105 => 0x00,
                        0x0107 => 0x40,
                        _ => 0x00,
                    };
                }
                self.rom_main.get(usize::from(addr & 0x3FFF)).copied().unwrap_or(0xFF)
            }
            _ => self.rom_main.get(usize::from(addr & 0x3FFF)).copied().unwrap_or(0xFF),
        }
    }
}

impl Z80Bus for PacmanExtZ80Bus<'_> {
    fn fetch(&mut self, address: u16, at: u64) -> u8 {
        if self.board == BoardKind::MsPacTwin
            && (address < 0x4000
                || (0x6000..=0x7FFF).contains(&address)
                || (0x8000..=0xBFFF).contains(&address))
        {
            return self.read_rom(address, true);
        }
        self.read(address, at)
    }

    fn read(&mut self, address: u16, _at: u64) -> u8 {
        // Dedicated custom memory maps first.
        match self.board {
            BoardKind::PengoJpm => {
                return match address {
                    0x0000..=0x0FFF | 0x4000..=0x7FFF => self.read_rom(address, false),
                    0x8000..=0x83FF => self.vram[usize::from(address - 0x8000)],
                    0x8400..=0x87FF => self.cram[usize::from(address - 0x8400)],
                    0x8800..=0x8BFF => self.ram[0x0400 + usize::from(address - 0x8800)],
                    0x8C00..=0x8FFF => self.ram[usize::from(address - 0x8C00)],
                    0x9000 => self.in0,
                    0x9040 => self.in1,
                    0x9080 => self.dsw1,
                    0x90C0 => self.dsw2,
                    0xF000..=0xFFFF => self.ram[0x0800 + usize::from(address - 0xF000)],
                    _ => 0xFF,
                };
            }
            BoardKind::RockTrv2 => {
                return match address {
                    0x0000..=0x3FFF | 0x6000..=0xFFFF => self.read_rom(address, false),
                    0x4000..=0x43FF => self.vram[usize::from(address - 0x4000)],
                    0x4400..=0x47FF => self.cram[usize::from(address - 0x4400)],
                    0x4C00..=0x4FFF => self.ram[usize::from(address - 0x4C00)],
                    0x5000 => self.in0,
                    0x5040..=0x507F => self.in1,
                    0x5080 => self.dsw1,
                    0x50C0 | 0x5FFF => self.dsw2,
                    0x5FE0 => self.rocktrv2_prot[0] >> 4,
                    0x5FE4 => self.rocktrv2_prot[1] >> 4,
                    0x5FE8 => self.rocktrv2_prot[2] >> 4,
                    0x5FEC => self.rocktrv2_prot[3] >> 4,
                    _ => 0xBF,
                };
            }
            BoardKind::BigBucks => {
                return match address {
                    0x0000..=0x3FFF | 0x8000..=0x9FFF => self.read_rom(address, false),
                    0x4000..=0x43FF => self.vram[usize::from(address - 0x4000)],
                    0x4400..=0x47FF => self.cram[usize::from(address - 0x4400)],
                    0x4C00..=0x4FFF => self.ram[usize::from(address - 0x4C00)],
                    0x5000..=0x503F => self.in0,
                    0x5040..=0x507F => self.in1,
                    0x5080..=0x50BF => self.dsw1,
                    0x50C0..=0x50FF => self.dsw2,
                    _ => 0xBF,
                };
            }
            BoardKind::Alibaba if (0x9000..=0x9FFF).contains(&address) => {
                return self.ram[0x0400 + usize::from(address & 0x03FF)];
            }
            BoardKind::MsPacTwin if (0x6000..=0x7FFF).contains(&address) => {
                return self.read_rom(address, false);
            }
            _ => {}
        }

        // Standard Pac-Man RAM/IO window (A14 high: 0x4000..=0x7FFF mirrored at 0xC000..=0xFFFF).
        if (address & 0x4000) != 0 {
            let low = address & 0x1FFF;
            return match low {
                0x0000..=0x03FF => self.vram[usize::from(low)],
                0x0400..=0x07FF => self.cram[usize::from(low - 0x0400)],
                0x0800..=0x0BFF => match self.board {
                    BoardKind::Dremshpr
                    | BoardKind::Vanvan
                    | BoardKind::Cannonbp
                    | BoardKind::SuperAbc => self.ram[0x0400 + usize::from(low - 0x0800)],
                    _ => 0xBF,
                },
                0x0C00..=0x0FFF => self.ram[usize::from(low - 0x0C00)],
                _ => {
                    // 0x5000..=0x5FFF I/O reads
                    let reg = low & 0x00FF;
                    if self.board == BoardKind::MsPacii && (0x4D..=0x6F).contains(&reg) {
                        let off = reg - 0x4D;
                        return (self.in1 & 0xEF) | (((off as u8) << 4) & 0x10);
                    }
                    if self.board == BoardKind::Maketrax {
                        if (0x80..=0xBF).contains(&reg) {
                            return self.read_maketrax_port2(reg - 0x80);
                        }
                        if (0xC0..=0xFF).contains(&reg) {
                            return self.read_maketrax_port3(reg - 0xC0);
                        }
                    }
                    if self.board == BoardKind::Mbrush && reg >= 0x80 {
                        return self.read_mbrush_prot(reg - 0x80);
                    }
                    if self.board == BoardKind::Alibaba && reg >= 0xC0 {
                        return match reg {
                            0xC0 => self.next_prng(),
                            0xC1 => u8::from(*self.mystery_clock >= 24),
                            _ => 0xBF,
                        };
                    }
                    match reg & 0xC0 {
                        0x00 => self.read_in0(),
                        0x40 => self.read_in1(),
                        0x80 => {
                            if self.board == BoardKind::Crushs {
                                self.in1
                            } else {
                                self.dsw1
                            }
                        }
                        _ => match self.board {
                            BoardKind::ClubPacm | BoardKind::MsPacTwin => *self.sublatch,
                            BoardKind::MsChamp => 0xFF,
                            _ => self.dsw2,
                        },
                    }
                }
            };
        }

        self.read_rom(address, false)
    }

    fn write(&mut self, address: u16, value: u8, at: u64) {
        if self.board == BoardKind::MsPacman
            && let Some(en) = mspacman_trap(address)
        {
            *self.aux_bank = en;
        }

        match self.board {
            BoardKind::PengoJpm => {
                match address {
                    0x8000..=0x83FF => self.vram[usize::from(address - 0x8000)] = value,
                    0x8400..=0x87FF => self.cram[usize::from(address - 0x8400)] = value,
                    0x8800..=0x8BFF => self.ram[0x0400 + usize::from(address - 0x8800)] = value,
                    0x8C00..=0x8FFF => self.ram[usize::from(address - 0x8C00)] = value,
                    0x9000..=0x9007 => self.write_standard_latch((address & 7) as u8, value, at),
                    0x9040..=0x905F => {
                        if let SoundChip::Wsg(w) = self.sound {
                            w.write_reg(usize::from(address - 0x9040), value, at);
                        }
                    }
                    0x9060..=0x906F => self.spriteram2[usize::from(address - 0x9060)] = value,
                    0xF000..=0xFFFF => self.ram[0x0800 + usize::from(address - 0xF000)] = value,
                    _ => {}
                }
                return;
            }
            BoardKind::RockTrv2 => {
                match address {
                    0x4000..=0x43FF => self.vram[usize::from(address - 0x4000)] = value,
                    0x4400..=0x47FF => self.cram[usize::from(address - 0x4400)] = value,
                    0x4C00..=0x4FFF => self.ram[usize::from(address - 0x4C00)] = value,
                    0x5000..=0x5007 => self.write_standard_latch((address & 7) as u8, value, at),
                    0x5040..=0x505F => {
                        if let SoundChip::Wsg(w) = self.sound {
                            w.write_reg(usize::from(address - 0x5040), value, at);
                        }
                    }
                    0x5FE0..=0x5FE3 => self.rocktrv2_prot[usize::from(address - 0x5FE0)] = value,
                    0x5FF0 => *self.rocktrv2_bank = value,
                    _ => {}
                }
                return;
            }
            BoardKind::BigBucks => {
                match address {
                    0x4000..=0x43FF => self.vram[usize::from(address - 0x4000)] = value,
                    0x4400..=0x47FF => self.cram[usize::from(address - 0x4400)] = value,
                    0x4C00..=0x4FFF => self.ram[usize::from(address - 0x4C00)] = value,
                    0x5000..=0x5007 => self.write_standard_latch((address & 7) as u8, value, at),
                    0x5040..=0x505F => {
                        if let SoundChip::Wsg(w) = self.sound {
                            w.write_reg(usize::from(address - 0x5040), value, at);
                        }
                    }
                    0x6000 => *self.bigbucks_bank = value,
                    _ => {}
                }
                return;
            }
            BoardKind::Alibaba if (0x9000..=0x9FFF).contains(&address) => {
                self.ram[0x0400 + usize::from(address & 0x03FF)] = value;
                return;
            }
            _ => {}
        }

        if (address & 0x4000) == 0 {
            return;
        }
        let low = address & 0x1FFF;
        match low {
            0x0000..=0x03FF => self.vram[usize::from(low)] = value,
            0x0400..=0x07FF => self.cram[usize::from(low - 0x0400)] = value,
            0x0800..=0x0BFF => match self.board {
                BoardKind::Dremshpr
                | BoardKind::Vanvan
                | BoardKind::Cannonbp
                | BoardKind::SuperAbc => {
                    self.ram[0x0400 + usize::from(low - 0x0800)] = value;
                }
                _ => {}
            },
            0x0C00..=0x0FFF => self.ram[usize::from(low - 0x0C00)] = value,
            _ => {
                let reg = (low & 0x00FF) as u8;
                match self.board {
                    BoardKind::Alibaba => match reg {
                        0x00..=0x3F => {} // latch1: LEDs/coin counters only
                        0x40..=0x4F | 0x60..=0x6F => {
                            let off = usize::from(((reg - 0x40) >> 1) & 0x10)
                                | usize::from((reg - 0x40) & 0x0F);
                            if let SoundChip::Wsg(w) = self.sound {
                                w.write_reg(off, value, at);
                            }
                        }
                        0x50..=0x5F => self.spriteram2[usize::from(reg - 0x50)] = value,
                        0x80..=0xBF => {
                            if ((*self.mystery_control ^ value) & 1) != 0 {
                                *self.mystery_prescaler = 0;
                                *self.mystery_clock = 0;
                            }
                            *self.mystery_control = value;
                        }
                        0xC0..=0xC7 => {
                            let bit = value & 1;
                            match reg & 7 {
                                0 => {
                                    if let SoundChip::Wsg(w) = self.sound {
                                        w.set_enabled(bit != 0, at);
                                    }
                                }
                                1 => *self.flip_screen = bit != 0,
                                2 => {
                                    *self.irq_enable = bit != 0;
                                    if !*self.irq_enable {
                                        *self.irq_pending = false;
                                    }
                                }
                                _ => {}
                            }
                        }
                        _ => {}
                    },
                    BoardKind::Birdiy => match reg {
                        0x00..=0x3F => self.write_standard_latch(reg & 7, value, at),
                        0x80..=0x9F => {
                            if let SoundChip::Wsg(w) = self.sound {
                                w.write_reg(usize::from(reg - 0x80), value, at);
                            }
                        }
                        0xA0..=0xAF => self.spriteram2[usize::from(reg - 0xA0)] = value,
                        _ => {}
                    },
                    _ => match reg {
                        0x00..=0x3F => {
                            if self.board == BoardKind::Maketrax && address == 0x5004 {
                                if value == 0 {
                                    *self.maketrax_counter = 0;
                                    *self.maketrax_offset = 0;
                                    *self.maketrax_disable = true;
                                } else if value == 1 {
                                    *self.maketrax_disable = false;
                                    *self.maketrax_counter = self.maketrax_counter.wrapping_add(1);
                                    if *self.maketrax_counter == 0x3C {
                                        *self.maketrax_counter = 0;
                                        *self.maketrax_offset =
                                            self.maketrax_offset.wrapping_add(1);
                                        if *self.maketrax_offset == 0x1E {
                                            *self.maketrax_offset = 0;
                                        }
                                    }
                                }
                                return;
                            }
                            if self.board == BoardKind::SuperAbc && (reg & 0x03) == 0x02 {
                                let bank = (value >> 4) & 7;
                                *self.superabc_bank = bank;
                                *self.charbank = bank;
                                *self.spritebank = bank;
                                return;
                            }
                            self.write_standard_latch(reg & 7, value, at);
                        }
                        0x40..=0x5F => {
                            if let SoundChip::Wsg(w) = self.sound {
                                w.write_reg(usize::from(reg - 0x40), value, at);
                            }
                        }
                        0x60..=0x6F => self.spriteram2[usize::from(reg - 0x60)] = value,
                        0x80..=0xBF => {
                            if matches!(self.board, BoardKind::ClubPacm | BoardKind::MsPacTwin) {
                                *self.sublatch = value;
                            }
                        }
                        _ => {}
                    },
                }
            }
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        match self.board {
            BoardKind::Epos(_) => {
                if (port & 1) != 0 {
                    *self.epos_counter = self.epos_counter.wrapping_sub(1) & 0x0F;
                } else {
                    *self.epos_counter = self.epos_counter.wrapping_add(1) & 0x0F;
                }
                0x00
            }
            BoardKind::MsChamp => {
                if (port & 0xFF) == 0 {
                    if *self.mschamp_mux != 0 { *self.mschamp_mux_data } else { self.dsw2 & 0x07 }
                } else {
                    0xFF
                }
            }
            BoardKind::BigBucks => {
                let idx = (usize::from(*self.bigbucks_bank) << 16) | usize::from(port ^ 0xFFFF);
                self.question_rom.get(idx).copied().unwrap_or(0xFF)
            }
            BoardKind::Crushs => match port & 0xFF {
                0x01 => {
                    if let SoundChip::Ay(ay) = self.sound {
                        ay.read_data()
                    } else {
                        0xFF
                    }
                }
                0x02 => self.dsw1,
                _ => 0xFF,
            },
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        let p = (port & 0xFF) as u8;
        match self.board {
            BoardKind::Dremshpr => {
                if let SoundChip::Ay(ay) = self.sound {
                    if p == 0x06 {
                        ay.write_data(value, at);
                    } else if p == 0x07 {
                        ay.write_address(value, at);
                    }
                }
            }
            BoardKind::Crushs => {
                if let SoundChip::Ay(ay) = self.sound {
                    if p == 0x00 {
                        ay.write_data(value, at);
                    } else if p == 0x01 {
                        ay.write_address(value, at);
                    }
                }
            }
            BoardKind::Vanvan => {
                if let SoundChip::DualSn(s1, s2) = self.sound {
                    if p == 0x01 {
                        s1.write(value, at);
                    } else if p == 0x02 {
                        s2.write(value, at);
                    }
                }
            }
            BoardKind::Piranha => {
                if p == 0 {
                    *self.irq_vector = match value {
                        0xFA => 0x78,
                        0xFC => 0xFC,
                        other => other,
                    };
                }
            }
            BoardKind::Nmouse => {
                if p == 0 {
                    *self.irq_vector = match value {
                        0xBF => 0x3C,
                        0xC6 => 0x40,
                        0xFC => 0xFC,
                        other => other,
                    };
                }
            }
            BoardKind::MsPacii => {
                *self.irq_vector = match value {
                    0xFB => 0xFE,
                    0xFC => 0xFC,
                    other => other,
                };
            }
            BoardKind::MsChamp => match p {
                0x00 => *self.irq_vector = value,
                0x10 | 0x11 => {
                    *self.mschamp_mux = p & 1;
                    *self.mschamp_mux_data = value;
                }
                _ => {}
            },
            BoardKind::Birdiy | BoardKind::BigBucks => {}
            _ => {
                if p == 0 {
                    *self.irq_vector = value;
                }
            }
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        *self.irq_pending
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        *self.irq_pending = false;
        match self.board {
            BoardKind::Birdiy
            | BoardKind::Dremshpr
            | BoardKind::Vanvan
            | BoardKind::BigBucks
            | BoardKind::Crushs => 0xFF,
            _ => *self.irq_vector,
        }
    }

    fn nmi(&mut self, _at: u64) -> bool {
        if *self.nmi_pending {
            *self.nmi_pending = false;
            true
        } else {
            false
        }
    }
}

/// Bus implementation for Signetics S2650 Pac-Man conversions (`drivfrcp`, `8bpm`, `porky`).
struct PacmanExtS2650Bus<'a> {
    kind: S2650Kind,
    rom: &'a [u8],
    bank: &'a mut u8,
    vram: &'a mut [u8; 0x0400],
    cram: &'a mut [u8; 0x0020],
    scroll_cols: &'a mut [u8; 0x0020],
    tile_banks: &'a mut [u8; 0x0020],
    s2650_spriteram: &'a mut [u8; 0x0010],
    work_ram: &'a mut [u8; 0x0400],
    spriteram2: &'a mut [u8; 0x0010],
    sn: &'a mut SnRunner,
    flip_screen: &'a mut bool,
    irq_pending: &'a mut bool,
    /// The cycle where this frame's VBLANK ends.
    vblank_end: u64,
    last_fetch_pc: u16,
    in0: u8,
    in1: u8,
    dsw1: u8,
}

impl S2650Bus for PacmanExtS2650Bus<'_> {
    fn fetch(&mut self, address: u16, at: u64) -> u8 {
        self.last_fetch_pc = address & 0x7FFF;
        self.read(address, at)
    }

    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let addr = address & 0x7FFF;
        let bank_off =
            if self.kind == S2650Kind::Porky { usize::from(*self.bank & 1) * 0x8000 } else { 0 };
        match addr {
            0x0000..=0x0FFF => self.rom.get(bank_off + usize::from(addr)).copied().unwrap_or(0xFF),
            0x2000..=0x2FFF => self
                .rom
                .get(bank_off + 0x2000 + usize::from(addr - 0x2000))
                .copied()
                .unwrap_or(0xFF),
            0x4000..=0x4FFF => self
                .rom
                .get(bank_off + 0x4000 + usize::from(addr - 0x4000))
                .copied()
                .unwrap_or(0xFF),
            0x6000..=0x6FFF => self
                .rom
                .get(bank_off + 0x6000 + usize::from(addr - 0x6000))
                .copied()
                .unwrap_or(0xFF),
            _ => {
                // 0x1000..=0x1FFF mirrored every 0x2000
                let low = addr & 0x1FFF;
                match low {
                    0x1500 => self.in0,
                    0x1540 => self.in1,
                    0x1580 => self.dsw1,
                    0x1800..=0x1BFF => self.vram[usize::from(low - 0x1800)],
                    0x1C00..=0x1FFF => self.work_ram[usize::from(low - 0x1C00)],
                    _ => 0xFF,
                }
            }
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        let addr = address & 0x7FFF;
        if (addr & 0x1000) == 0 {
            return;
        }
        let low = addr & 0x1FFF;
        match low {
            0x1000..=0x13FF => self.cram[usize::from(low & 0x1F)] = value,
            0x1400..=0x141F => self.scroll_cols[usize::from(low - 0x1400)] = value,
            0x1490..=0x149F => self.s2650_spriteram[usize::from(low - 0x1490)] = value,
            0x14A0..=0x14BF => self.tile_banks[usize::from(low - 0x14A0)] = value,
            0x1503 => *self.flip_screen = (value & 1) != 0,
            0x1560..=0x156F => self.spriteram2[usize::from(low - 0x1560)] = value,
            0x15C7 => *self.bank = value & 1,
            0x1800..=0x1BFF => self.vram[usize::from(low - 0x1800)] = value,
            0x1C00..=0x1FFF => self.work_ram[usize::from(low - 0x1C00)] = value,
            _ => {}
        }
    }

    fn write_data(&mut self, value: u8, at: u64) {
        self.sn.write(value, at);
    }

    fn read_ext(&mut self, port: u8, _at: u64) -> u8 {
        if port == 0x01 {
            // REDE is 2 bytes: PC at read_ext execution is last_fetch_pc + 2 (within 8 KB page).
            let pc = (self.last_fetch_pc & 0x6000) | (self.last_fetch_pc.wrapping_add(2) & 0x1FFF);
            return match self.kind {
                S2650Kind::Drivfrcp => u8::from(matches!(pc, 0x0030 | 0x0291)),
                S2650Kind::EightBpm => u8::from(matches!(pc, 0x0030 | 0x0466)),
                S2650Kind::Porky => u8::from(pc == 0x0034),
            };
        }
        0x00
    }

    fn sense(&mut self, at: u64) -> bool {
        // Inverted VBLANK: false for the 2,500 us of VBLANK that start each frame
        // (`pacman.cpp` s2650games set_vblank_time).
        at >= self.vblank_end
    }

    fn int(&mut self, _at: u64) -> bool {
        *self.irq_pending
    }

    fn int_vector(&mut self, _at: u64) -> u8 {
        *self.irq_pending = false;
        0x03
    }
}

/// Extended Pac-Man hardware family driver (`pacman_ext`).
pub struct PacmanExtDriver {
    desc: &'static RomSetDesc,
    profile: BoardProfile,
    /// The game's input ports as MAME defines them, when `input_ports.tsv` has them.
    ports: Option<crate::ports::Ports>,
    rom_main: Vec<u8>,
    rom_alt: Vec<u8>,
    epos_banks: [[u8; 0x4000]; 4],
    question_rom: Vec<u8>,
    tiles: Vec<[u8; 64]>,
    sprites: Vec<[u8; 256]>,
    clock_tiles: Vec<[u8; 24 * 16]>,
    palette_32: [[u8; 4]; 32],
    color_lut: [u8; 256],
    z80: Z80Cpu,
    s2650: S2650Cpu,
    vram: [u8; 0x0400],
    cram: [u8; 0x0400],
    ram: [u8; 0x1800],
    spriteram2: [u8; 0x0010],
    s2650_cram: [u8; 0x0020],
    s2650_scroll: [u8; 0x0020],
    s2650_tileram: [u8; 0x0020],
    s2650_spriteram: [u8; 0x0010],
    s2650_bank: u8,
    sound: SoundChip,
    irq_enable: bool,
    irq_pending: bool,
    nmi_pending: bool,
    irq_vector: u8,
    flip_screen: bool,
    charbank: u8,
    spritebank: u8,
    aux_bank: bool,
    epos_counter: u8,
    maketrax_counter: u8,
    maketrax_offset: u8,
    maketrax_disable: bool,
    cannonb_bit: u8,
    mystery_control: u8,
    mystery_clock: u8,
    mystery_prescaler: u8,
    prng_state: u32,
    sublatch: u8,
    latch_bits: u8,
    mschamp_bank: u8,
    mschamp_mux: u8,
    mschamp_mux_data: u8,
    bigbucks_bank: u8,
    rocktrv2_bank: u8,
    rocktrv2_prot: [u8; 4],
    superabc_bank: u8,
    fb: Framebuffer,
    /// Cropped `256 x 224` output framebuffer for Van-Van Car (`set_visarea(2*8, 34*8-1, 0, 28*8-1)`).
    crop_fb: Option<Framebuffer>,
    mixer: AudioMixer,
    config: DriverConfig,
}

impl PacmanExtDriver {
    /// Creates a new `pacman_ext` board driver from a loaded ROM set.
    ///
    /// # Errors
    /// Returns an error if required ROM regions are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let profile = profile_for_shortname(rom_set.desc.shortname);
        let mut raw_main = assemble_region(rom_set, PACMAN_EXT_PLANS, "maincpu")?;
        let mut gfx1 = if profile.init == InitKind::SuperAbc {
            let u1 = assemble_region(rom_set, PACMAN_EXT_PLANS, "user1")?;
            descramble_superabc_gfx(&u1)
        } else {
            assemble_region(rom_set, PACMAN_EXT_PLANS, "gfx1")?
        };
        let proms = assemble_region(rom_set, PACMAN_EXT_PLANS, "proms")?;
        let namco = assemble_optional_region(rom_set, PACMAN_EXT_PLANS, "namco")
            .unwrap_or_else(|| vec![0u8; 0x200]);
        let question_rom =
            assemble_optional_region(rom_set, PACMAN_EXT_PLANS, "user1").unwrap_or_default();
        let mut gfx2 =
            assemble_optional_region(rom_set, PACMAN_EXT_PLANS, "gfx2").unwrap_or_default();

        // Apply load-time ROM/GFX init transforms.
        match profile.init {
            InitKind::None => {}
            InitKind::Eyes => init_eyes(&mut raw_main, &mut gfx1),
            InitKind::Woodpek => init_woodpek(&mut gfx1),
            InitKind::Ponpoko => init_ponpoko(&mut gfx1),
            InitKind::PacPlus => init_pacplus(&mut raw_main),
            InitKind::Jumpshot => init_jumpshot(&mut raw_main),
            InitKind::MsPacmbe => init_mspacmbe(&mut raw_main),
            InitKind::MsPackpls => init_mspackpls(&mut raw_main),
            InitKind::PengoMc1 => init_pengomc1(&mut raw_main),
            InitKind::ClubPacma => init_clubpacma(&mut raw_main),
            InitKind::MsPacTwin => {}
            InitKind::SuperAbc => {}
            InitKind::Alibaba => init_alibaba_gfx2(&mut gfx2),
            InitKind::SprGlobp2 => init_sprglobp2(&mut raw_main),
            InitKind::EightBpm => init_8bpm(&mut raw_main),
            InitKind::Porky => init_porky(&mut raw_main),
            InitKind::RockTrv2 => init_rocktrv2(&mut raw_main),
        }

        let mut epos_banks = [[0xFFu8; 0x4000]; 4];
        let (rom_main, rom_alt) = match profile.board {
            BoardKind::MsPacman => build_mspacman_banks(&raw_main),
            BoardKind::MsPacTwin => {
                let (opcodes, operands) = decode_mspactwin(&raw_main);
                (operands, opcodes)
            }
            BoardKind::Epos(ev) => {
                epos_banks = build_epos_banks(&raw_main, ev);
                (raw_main, Vec::new())
            }
            _ => (raw_main, Vec::new()),
        };

        let (tiles, sprites) = if profile.board == BoardKind::Crush4 {
            decode_crush4_tiles_and_sprites(&gfx1)
        } else {
            decode_tiles_and_sprites(&gfx1)
        };
        let clock_tiles = if profile.board == BoardKind::Alibaba {
            decode_alibaba_clock(&gfx2)
        } else {
            Vec::new()
        };
        let palette_32 = if profile.board == BoardKind::WoodpekRbg {
            decode_namco_32_rbg(&proms)
        } else {
            decode_namco_32_rgb(&proms)
        };
        let color_lut = decode_color_lut(&proms);

        let sound = match profile.board {
            BoardKind::Dremshpr | BoardKind::Crushs => {
                SoundChip::Ay(AyRunner::new(NTSC_SUB_CLOCK_HZ, Z80_CLOCK_HZ))
            }
            BoardKind::Vanvan => SoundChip::DualSn(
                SnRunner::new(NTSC_SUB_CLOCK_HZ, Z80_CLOCK_HZ),
                SnRunner::new(NTSC_SUB_CLOCK_HZ, Z80_CLOCK_HZ),
            ),
            BoardKind::S2650(_) => {
                SoundChip::SingleSn(SnRunner::new(Z80_CLOCK_HZ, S2650_CYCLE_RATE_HZ))
            }
            _ => {
                let mut wsg = WsgRunner::new(&namco);
                if profile.board == BoardKind::Birdiy {
                    wsg.set_enabled(true, 0);
                }
                SoundChip::Wsg(wsg)
            }
        };

        let epos_counter = match profile.board {
            BoardKind::Epos(ev) => ev.reset_counter(),
            _ => 0,
        };

        let (fb_w, fb_h) = match profile.board {
            BoardKind::S2650(_) => (256, 224),
            _ => (288, 224),
        };

        Ok(Self {
            desc: rom_set.desc,
            profile,
            ports: crate::ports::Ports::find(
                include_str!("input_ports.tsv"),
                rom_set.desc.shortname,
                &["IN0", "IN1", "DSW1", "DSW2"],
            ),
            rom_main,
            rom_alt,
            epos_banks,
            question_rom,
            tiles,
            sprites,
            clock_tiles,
            palette_32,
            color_lut,
            z80: crate::z80::power_on(),
            s2650: S2650Cpu::new(),
            vram: [0; 0x0400],
            cram: [0; 0x0400],
            ram: [0; 0x1800],
            spriteram2: [0; 0x0010],
            s2650_cram: [0; 0x0020],
            s2650_scroll: [0; 0x0020],
            s2650_tileram: [0; 0x0020],
            s2650_spriteram: [0; 0x0010],
            s2650_bank: 0,
            sound,
            irq_enable: false,
            irq_pending: false,
            nmi_pending: false,
            irq_vector: 0,
            flip_screen: false,
            charbank: 0,
            spritebank: 0,
            aux_bank: profile.board == BoardKind::MsPacman,
            epos_counter,
            maketrax_counter: 0,
            maketrax_offset: 0,
            maketrax_disable: false,
            cannonb_bit: 0xFF,
            mystery_control: 0,
            mystery_clock: 0,
            mystery_prescaler: 0,
            prng_state: 0x9D14_ABD7,
            sublatch: 0,
            latch_bits: 0,
            mschamp_bank: 1,
            mschamp_mux: 1,
            mschamp_mux_data: 0xFF,
            bigbucks_bank: 0,
            rocktrv2_bank: 0,
            rocktrv2_prot: [0; 4],
            superabc_bank: 0,
            fb: Framebuffer::new(fb_w, fb_h),
            crop_fb: (profile.board == BoardKind::Vanvan).then(|| Framebuffer::new(256, 224)),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            config: *config,
        })
    }

    fn build_inputs(&self, input: &FrameInput) -> (u8, u8, u8, u8, u8, u8) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let ax1 = input.axes[0];
        let ax2 = input.axes[1];

        let p1_up = p1.has(ArcadePad::UP) || ax1[1] > 12_000;
        let p1_down = p1.has(ArcadePad::DOWN) || ax1[1] < -12_000;
        let p1_left = p1.has(ArcadePad::LEFT) || ax1[0] < -12_000;
        let p1_right = p1.has(ArcadePad::RIGHT) || ax1[0] > 12_000;

        let p2_up = p2.has(ArcadePad::UP) || ax2[1] > 12_000;
        let p2_down = p2.has(ArcadePad::DOWN) || ax2[1] < -12_000;
        let p2_left = p2.has(ArcadePad::LEFT) || ax2[0] < -12_000;
        let p2_right = p2.has(ArcadePad::RIGHT) || ax2[0] > 12_000;

        let mut p1_nibble = 0x0Fu8;
        if p1_up {
            p1_nibble &= !0x01;
        }
        if p1_left {
            p1_nibble &= !0x02;
        }
        if p1_right {
            p1_nibble &= !0x04;
        }
        if p1_down {
            p1_nibble &= !0x08;
        }

        let mut p2_nibble = 0x0Fu8;
        if p2_up {
            p2_nibble &= !0x01;
        }
        if p2_left {
            p2_nibble &= !0x02;
        }
        if p2_right {
            p2_nibble &= !0x04;
        }
        if p2_down {
            p2_nibble &= !0x08;
        }

        let mut in0 = 0xF0 | p1_nibble;
        let mut in1 = 0xF0 | p2_nibble;

        // Default coins, service, start
        if p1.has(ArcadePad::COIN) {
            in0 &= !0x20;
        }
        if p2.has(ArcadePad::COIN) {
            in0 &= !0x40;
        }
        if p1.has(ArcadePad::SERVICE) {
            in0 &= !0x80;
        }
        if input.service_active || p1.has(ArcadePad::TEST) {
            in1 &= !0x10;
        }
        if p1.has(ArcadePad::START) {
            in1 &= !0x20;
        }
        if p2.has(ArcadePad::START) {
            in1 &= !0x40;
        }

        let mut dsw1 = 0xC9u8;
        let mut dsw2 = 0xFFu8;

        match self.profile.input {
            InputProfile::Pacman | InputProfile::ClubPacm => {}
            InputProfile::Maketrax => {
                // IN1 bits 0x10 and 0x80 are active-HIGH unused (read 0).
                in1 &= !0x90;
                dsw1 = 0x31;
                dsw2 = 0x00;
            }
            InputProfile::Mbrush => {
                in1 &= !0x90;
                dsw1 = 0x39;
                dsw2 = 0x00;
            }
            InputProfile::Korosuke => {
                in0 = 0xF0 | p1_nibble;
                if p2.has(ArcadePad::BTN1) {
                    in0 &= !0x20;
                }
                if p1.has(ArcadePad::COIN) {
                    in0 &= !0x40;
                }
                if p1.has(ArcadePad::BTN1) {
                    in0 &= !0x80;
                }
                in1 &= !0x90;
                dsw1 = 0x31;
                dsw2 = 0x00;
            }
            InputProfile::Crushs => {
                in1 = 0xF0 | p2_nibble;
                if p1.has(ArcadePad::START) {
                    in1 &= !0x20;
                }
                if p2.has(ArcadePad::START) {
                    in1 &= !0x40;
                }
                if input.service_active || p1.has(ArcadePad::TEST) {
                    in1 &= !0x80;
                }
                dsw1 = 0xF0;
                dsw2 = 0x00;
            }
            InputProfile::Eyes => {
                in0 = 0xF0 | p1_nibble;
                if input.service_active || p1.has(ArcadePad::TEST) {
                    in0 &= !0x10;
                }
                if p1.has(ArcadePad::COIN) {
                    in0 &= !0x20;
                }
                if p2.has(ArcadePad::COIN) {
                    in0 &= !0x80;
                }
                in1 = 0xF0 | p2_nibble;
                if p1.has(ArcadePad::BTN1) {
                    in1 &= !0x10;
                }
                if p1.has(ArcadePad::START) {
                    in1 &= !0x20;
                }
                if p2.has(ArcadePad::START) {
                    in1 &= !0x40;
                }
                if p2.has(ArcadePad::BTN1) {
                    in1 &= !0x80;
                }
                dsw1 = 0xFB;
                dsw2 = 0x00;
            }
            InputProfile::Woodpek => {
                in1 = 0xF0 | p2_nibble;
                if p1.has(ArcadePad::BTN1) {
                    in1 &= !0x10;
                }
                if p1.has(ArcadePad::START) {
                    in1 &= !0x20;
                }
                if p2.has(ArcadePad::START) {
                    in1 &= !0x40;
                }
                if p2.has(ArcadePad::BTN1) {
                    in1 &= !0x80;
                }
                dsw1 = if self.profile.board == BoardKind::Birdiy { 0xE9 } else { 0xC9 };
                dsw2 = 0x00;
            }
            InputProfile::Ponpoko => {
                // Ponpoko: active-HIGH joysticks/buttons/start, active-LOW coins/service.
                in0 = 0xE0;
                if p1_up {
                    in0 |= 0x01;
                }
                if p1_left {
                    in0 |= 0x02;
                }
                if p1_right {
                    in0 |= 0x04;
                }
                if p1_down {
                    in0 |= 0x08;
                }
                if p1.has(ArcadePad::BTN1) {
                    in0 |= 0x10;
                }
                if p1.has(ArcadePad::COIN) {
                    in0 &= !0x20;
                }
                if p2.has(ArcadePad::COIN) {
                    in0 &= !0x40;
                }
                if p1.has(ArcadePad::SERVICE) {
                    in0 &= !0x80;
                }
                in1 = 0x00;
                if p2_up {
                    in1 |= 0x01;
                }
                if p2_left {
                    in1 |= 0x02;
                }
                if p2_right {
                    in1 |= 0x04;
                }
                if p2_down {
                    in1 |= 0x08;
                }
                if p2.has(ArcadePad::BTN1) {
                    in1 |= 0x10;
                }
                if p1.has(ArcadePad::START) {
                    in1 |= 0x20;
                }
                if p2.has(ArcadePad::START) {
                    in1 |= 0x40;
                }
                dsw1 = 0xE1;
                dsw2 = 0xB1;
            }
            InputProfile::Alibaba => {
                in0 = 0xF0 | p1_nibble;
                if p1.has(ArcadePad::COIN) {
                    in0 &= !0x20;
                }
                if p1.has(ArcadePad::BTN1) {
                    in0 &= !0x40;
                }
                if p2.has(ArcadePad::COIN) {
                    in0 &= !0x80;
                }
                in1 = 0xF0 | p2_nibble;
                if p2.has(ArcadePad::BTN1) {
                    in1 &= !0x10;
                }
                if p1.has(ArcadePad::START) {
                    in1 &= !0x20;
                }
                if p2.has(ArcadePad::START) {
                    in1 &= !0x40;
                }
                dsw1 = 0xC9;
                dsw2 = 0xFF;
            }
            InputProfile::Vanvan => {
                in0 = 0xF0 | p1_nibble;
                if p1.has(ArcadePad::BTN1) {
                    in0 &= !0x10;
                }
                if p1.has(ArcadePad::COIN) {
                    in0 &= !0x20;
                }
                if p2.has(ArcadePad::COIN) || p1.has(ArcadePad::SERVICE) {
                    in0 &= !0x80;
                }
                in1 = 0xF0 | p2_nibble;
                if p2.has(ArcadePad::BTN1) {
                    in1 &= !0x10;
                }
                if p1.has(ArcadePad::START) {
                    in1 &= !0x20;
                }
                if p2.has(ArcadePad::START) {
                    in1 &= !0x40;
                }
                dsw1 = if self.profile.board == BoardKind::Dremshpr { 0xFF } else { 0xFE };
                dsw2 = 0x00;
            }
            InputProfile::TheGlobp => {
                in0 = 0xF0 | p1_nibble;
                if p1.has(ArcadePad::COIN) {
                    in0 &= !0x20;
                }
                if p2.has(ArcadePad::BTN2) {
                    in0 &= !0x80;
                }
                in1 = 0xF0 | p2_nibble;
                if p2.has(ArcadePad::BTN1) {
                    in1 &= !0x10;
                }
                if p1.has(ArcadePad::START) || p1.has(ArcadePad::BTN1) {
                    in1 &= !0x20;
                }
                if p2.has(ArcadePad::START) || p1.has(ArcadePad::BTN2) {
                    in1 &= !0x40;
                }
                dsw1 = 0xDF;
                dsw2 = 0x00;
            }
            InputProfile::BwCasino => {
                in0 = 0xFF;
                if p1.has(ArcadePad::BTN1) {
                    in0 &= !0x01;
                }
                if p1.has(ArcadePad::BTN2) {
                    in0 &= !0x02;
                }
                if p1.has(ArcadePad::BTN3) {
                    in0 &= !0x04;
                }
                if p1.has(ArcadePad::BTN4) {
                    in0 &= !0x08;
                }
                if p1.has(ArcadePad::SERVICE) {
                    in0 &= !0x10;
                }
                if p1.has(ArcadePad::COIN) {
                    in0 &= !0x20;
                }
                in1 = 0xFF;
                if p1.has(ArcadePad::START) || p1.has(ArcadePad::BTN5) {
                    in1 &= !0x20;
                }
                if p2.has(ArcadePad::START) || p1.has(ArcadePad::BTN6) {
                    in1 &= !0x40;
                }
                dsw1 = 0xDF;
                dsw2 = 0x00;
            }
            InputProfile::Eeekkp => {
                if p2.has(ArcadePad::BTN1) {
                    in0 &= !0x80;
                }
                if p1.has(ArcadePad::BTN1) {
                    in1 &= !0x40;
                }
                dsw1 = 0xD3;
                dsw2 = 0xFF;
            }
            InputProfile::Jumpshot => {
                if p1.has(ArcadePad::BTN1) || p1.has(ArcadePad::START) {
                    in1 &= !0x20;
                }
                if p2.has(ArcadePad::BTN1) || p2.has(ArcadePad::START) {
                    in1 &= !0x40;
                }
                dsw1 = 0xDD;
                dsw2 = 0x00;
            }
            InputProfile::Shootbul => {
                in0 = 0xFF;
                if p1.has(ArcadePad::COIN) {
                    in0 &= !0x20;
                }
                if p2.has(ArcadePad::COIN) {
                    in0 &= !0x40;
                }
                if p1.has(ArcadePad::SERVICE) {
                    in0 &= !0x80;
                }
                in1 = 0xFF;
                if input.service_active || p1.has(ArcadePad::TEST) {
                    in1 &= !0x10;
                }
                if p1.has(ArcadePad::BTN1) {
                    in1 &= !0x20;
                }
                if p1.has(ArcadePad::START) {
                    in1 &= !0x40;
                }
                dsw1 = 0xFF;
                dsw2 = 0x00;
            }
            InputProfile::Cannonbp => {
                if p1.has(ArcadePad::BTN1) {
                    in0 &= !0x80;
                }
                if p2.has(ArcadePad::BTN1) {
                    in1 &= !0x80;
                }
                dsw1 = 0xE7;
                dsw2 = 0x00;
            }
            InputProfile::PengoJpm => {
                if p1.has(ArcadePad::BTN1) {
                    in0 &= !0x80;
                }
                if p2.has(ArcadePad::BTN1) {
                    in1 &= !0x80;
                }
                dsw1 = 0xBC;
                dsw2 = 0xFF;
            }
            InputProfile::NumCrash => {
                // IN0 bit 1 = RIGHT, bit 2 = LEFT, bit 6 MUST be 1 ("I CAN NOT RUN" check).
                in0 = 0xFF;
                if p1_up {
                    in0 &= !0x01;
                }
                if p1_right {
                    in0 &= !0x02;
                }
                if p1_left {
                    in0 &= !0x04;
                }
                if p1_down {
                    in0 &= !0x08;
                }
                in0 |= 0x40;
                in1 = 0xFF;
                if p1.has(ArcadePad::BTN1) {
                    in1 &= !0x01;
                }
                if p1.has(ArcadePad::COIN) {
                    in1 &= !0x20;
                }
                if p1.has(ArcadePad::START) {
                    in1 &= !0x40;
                }
                dsw1 = 0xF8;
                dsw2 = 0xFF;
            }
            InputProfile::BigBucks => {
                dsw1 = 0x3C;
                dsw2 = 0x00;
            }
            InputProfile::RockTrv2 => {
                dsw1 = 0xF3;
                dsw2 = 0xFF;
            }
            InputProfile::MsChamp => {
                dsw1 = 0xC9;
                dsw2 = 0xF9;
            }
            InputProfile::SuperAbc => {
                dsw1 = 0xCF;
                dsw2 = 0xFF;
            }
            InputProfile::Drivfrcp => {
                // The driving layout (`cab_board::drive`): the stick or the D-pad steers (a
                // two-way joystick here), R2/A is the gas (button 1, which also starts) and L2/B
                // the brake (button 2).
                let drive = Drive::read(input, 0);
                in0 = 0xFF;
                if drive.left_on() {
                    in0 &= !0x02;
                }
                if drive.right_on() {
                    in0 &= !0x04;
                }
                if p1.has(ArcadePad::COIN) {
                    in0 &= !0x20;
                }
                if p2.has(ArcadePad::COIN) {
                    in0 &= !0x40;
                }
                if p1.has(ArcadePad::SERVICE) {
                    in0 &= !0x80;
                }
                in1 = 0xFF;
                let gas = drive.gas_on() || p1.has(ArcadePad::START);
                let brake = drive.brake_on();
                if gas {
                    in1 &= !0x20;
                }
                if brake {
                    in1 &= !0x40;
                }
                dsw1 = 0x00;
                dsw2 = 0x00;
            }
            InputProfile::EightBpm => {
                in1 = 0xF0 | p2_nibble;
                if p2.has(ArcadePad::BTN1) {
                    in1 &= !0x10;
                }
                if p1.has(ArcadePad::START) || p1.has(ArcadePad::BTN1) {
                    in1 &= !0x20;
                }
                if p2.has(ArcadePad::START) || p1.has(ArcadePad::BTN2) {
                    in1 &= !0x40;
                }
                dsw1 = 0x00;
                dsw2 = 0x00;
            }
            InputProfile::Porky => {
                in0 = 0xFF;
                if p1.has(ArcadePad::BTN1) || p1_up {
                    in0 &= !0x01;
                }
                if p1_left {
                    in0 &= !0x02;
                }
                if p1_right {
                    in0 &= !0x04;
                }
                if p1.has(ArcadePad::BTN2) || p1_down {
                    in0 &= !0x08;
                }
                if p1.has(ArcadePad::COIN) {
                    in0 &= !0x20;
                }
                if p2.has(ArcadePad::COIN) {
                    in0 &= !0x40;
                }
                if p1.has(ArcadePad::SERVICE) {
                    in0 &= !0x80;
                }
                in1 = 0xFF;
                if p2.has(ArcadePad::BTN1) || p2_up {
                    in1 &= !0x01;
                }
                if p2_left {
                    in1 &= !0x02;
                }
                if p2_right {
                    in1 &= !0x04;
                }
                if p2.has(ArcadePad::BTN2) || p2_down {
                    in1 &= !0x08;
                }
                if p1.has(ArcadePad::START) {
                    in1 &= !0x20;
                }
                if p2.has(ArcadePad::START) {
                    in1 &= !0x40;
                }
                dsw1 = 0x00;
                dsw2 = 0x00;
            }
        }

        if self.config.dip_a != 0 {
            dsw1 = self.config.dip_a;
        }
        if self.config.dip_b != 0 {
            dsw2 = self.config.dip_b;
        }
        if self.config.free_play
            && matches!(
                self.profile.input,
                InputProfile::Pacman
                    | InputProfile::ClubPacm
                    | InputProfile::MsChamp
                    | InputProfile::SuperAbc
            )
        {
            dsw1 &= !0x03;
        }

        if let Some(p) = &self.ports {
            let v = p.read(input);
            return (v[0], v[1], p1_nibble, p2_nibble, v[2], v[3]);
        }
        (in0, in1, p1_nibble, p2_nibble, dsw1, dsw2)
    }

    fn render_video(&mut self) {
        if matches!(self.profile.board, BoardKind::S2650(_)) {
            let mut spr1 = [0u8; 16];
            spr1.copy_from_slice(&self.ram[0x03F0..0x0400]);
            let mut work_slice = [0u8; 0x0400];
            work_slice.copy_from_slice(&self.vram);
            render_s2650_video(
                &mut self.fb,
                &work_slice,
                &self.s2650_cram,
                &self.s2650_scroll,
                &self.s2650_tileram,
                &spr1,
                &self.spriteram2,
                &self.s2650_spriteram,
                &self.tiles,
                &self.sprites,
                &self.palette_32,
                &self.color_lut,
                self.flip_screen,
            );
            return;
        }

        render_standard_tilemap(
            &mut self.fb,
            &self.vram,
            &self.cram,
            &self.tiles,
            &self.palette_32,
            &self.color_lut,
            self.charbank,
            0,
            0,
            self.flip_screen,
        );

        let mut spr1 = [0u8; 16];
        if self.profile.board == BoardKind::Alibaba {
            // Ali Baba spriteram is at 0x4EF0..=0x4EFF (ram[0x02F0..0x0300]).
            spr1.copy_from_slice(&self.ram[0x02F0..0x0300]);
        } else {
            spr1.copy_from_slice(&self.ram[0x03F0..0x0400]);
        }

        let clip_x = if self.profile.board == BoardKind::Alibaba {
            if self.flip_screen { (48, 272) } else { (16, 240) }
        } else {
            (16, 272)
        };

        render_pacman_sprites(
            &mut self.fb,
            &spr1,
            &self.spriteram2,
            &self.sprites,
            &self.palette_32,
            &self.color_lut,
            SpriteRenderParams {
                spritebank: self.spritebank,
                colortablebank: 0,
                palettebank: 0,
                xoffsethack: if self.profile.board == BoardKind::Birdiy { 0 } else { 1 },
                inv_spr: self.profile.board == BoardKind::Birdiy,
                clip_x,
            },
        );

        if self.profile.board == BoardKind::Alibaba && (self.mystery_control & 2) != 0 {
            render_alibaba_clock(
                &mut self.fb,
                &self.clock_tiles,
                &self.palette_32,
                &self.color_lut,
                self.mystery_clock,
                self.flip_screen,
            );
        }

        if let Some(crop) = &mut self.crop_fb {
            let src = self.fb.rgba();
            let dst = crop.rgba_mut();
            for y in 0..224usize {
                let src_off = (y * 288 + 16) * 4;
                let dst_off = y * 256 * 4;
                dst[dst_off..dst_off + 256 * 4].copy_from_slice(&src[src_off..src_off + 256 * 4]);
            }
        }
    }
}

/// Registry constructor for [`PacmanExtDriver`].
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(PacmanExtDriver::new(rom_set, config)?))
}

impl ArcadeDriver for PacmanExtDriver {
    fn control_hints(&self) -> Vec<ControlHint> {
        if self.profile.input == InputProfile::Drivfrcp {
            crate::drive::hints(Shifter::None, true, &[])
        } else {
            Vec::new()
        }
    }

    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        match self.profile.board {
            BoardKind::S2650(_) => {
                "Signetics S2650 Pac-Man Conversion (S2650 @ 1.536 MHz, SN76496, 256x224 Rotate90)"
                    .to_owned()
            }
            BoardKind::Dremshpr => {
                "Sanritsu Dream Shopper (Z80 @ 3.072 MHz, AY-3-8910, 288x224 Rotate270)".to_owned()
            }
            BoardKind::Vanvan => {
                "Sanritsu Van-Van Car (Z80 @ 3.072 MHz, 2x SN76496, 256x224 Rotate270)".to_owned()
            }
            BoardKind::Crushs => {
                "Sidam Crush Roller (Z80 @ 3.072 MHz, AY-3-8912, 288x224 Rotate90)".to_owned()
            }
            BoardKind::Alibaba => {
                "Sega Ali Baba (Z80 @ 3.072 MHz, Namco WSG 96 kHz, 288x224 Rotate90)".to_owned()
            }
            _ => "Namco Pac-Man Extended Hardware (Z80 @ 3.072 MHz, Namco WSG 96 kHz, 288x224)"
                .to_owned(),
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let (in0, in1, p1_nibble, p2_nibble, dsw1, dsw2) = self.build_inputs(input);
        let speed = u64::from(self.config.cpu_speed_percent.clamp(25, 400));

        if let BoardKind::S2650(s2650_kind) = self.profile.board {
            let vblank_len = (S2650_VBLANK_LEN * speed) / 100;
            let frame_total = (S2650_CYCLES_PER_FRAME * speed) / 100;
            let (fstart, fend) = crate::frame::bounds(self.s2650.cycles(), frame_total);
            self.sound.begin_frame(self.s2650.cycles());

            let SoundChip::SingleSn(ref mut sn) = self.sound else {
                unreachable!("S2650 board always uses SingleSn");
            };
            let mut work_tmp = [0u8; 0x0400];
            work_tmp.copy_from_slice(&self.ram[0..0x0400]);
            {
                let mut bus = PacmanExtS2650Bus {
                    kind: s2650_kind,
                    rom: &self.rom_main,
                    bank: &mut self.s2650_bank,
                    vram: &mut self.vram,
                    cram: &mut self.s2650_cram,
                    scroll_cols: &mut self.s2650_scroll,
                    tile_banks: &mut self.s2650_tileram,
                    s2650_spriteram: &mut self.s2650_spriteram,
                    work_ram: &mut work_tmp,
                    spriteram2: &mut self.spriteram2,
                    sn,
                    flip_screen: &mut self.flip_screen,
                    irq_pending: &mut self.irq_pending,
                    vblank_end: crate::frame::at(fstart, vblank_len),
                    last_fetch_pc: 0,
                    in0,
                    in1,
                    dsw1,
                };
                // The frame starts as VBLANK starts, with its interrupt (`pacman.cpp`
                // s2650_interrupt).
                if fstart >= 0 {
                    *bus.irq_pending = true;
                }
                self.s2650.run(&mut bus, fend);
            }
            self.ram[0..0x0400].copy_from_slice(&work_tmp);

            if render_video {
                self.render_video();
            }
            let end = self.s2650.cycles();
            if render_audio {
                self.mixer.begin_frame(SAMPLES_PER_FRAME);
                self.sound.finish_frame(end, &mut self.mixer, true);
                let _ = self.mixer.finish_frame(false);
            } else {
                self.sound.finish_frame(end, &mut self.mixer, false);
                self.mixer.begin_frame(0);
                let _ = self.mixer.finish_frame(false);
            }
            return;
        }

        // Z80 board execution
        if self.profile.board == BoardKind::Crushs
            && let SoundChip::Ay(ref mut ay) = self.sound
        {
            ay.set_port_a(dsw2);
        }

        let frame_total = (Z80_CYCLES_PER_FRAME * speed) / 100;
        let (fstart, fend) = crate::frame::bounds(self.z80.cycles(), frame_total);
        self.sound.begin_frame(self.z80.cycles());

        {
            let mut bus = PacmanExtZ80Bus {
                board: self.profile.board,
                input_profile: self.profile.input,
                rom_main: &self.rom_main,
                rom_alt: &self.rom_alt,
                epos_banks: &self.epos_banks,
                question_rom: &self.question_rom,
                vram: &mut self.vram,
                cram: &mut self.cram,
                ram: &mut self.ram,
                spriteram2: &mut self.spriteram2,
                sound: &mut self.sound,
                irq_enable: &mut self.irq_enable,
                irq_pending: &mut self.irq_pending,
                nmi_pending: &mut self.nmi_pending,
                irq_vector: &mut self.irq_vector,
                flip_screen: &mut self.flip_screen,
                charbank: &mut self.charbank,
                spritebank: &mut self.spritebank,
                aux_bank: &mut self.aux_bank,
                epos_counter: &mut self.epos_counter,
                maketrax_counter: &mut self.maketrax_counter,
                maketrax_offset: &mut self.maketrax_offset,
                maketrax_disable: &mut self.maketrax_disable,
                cannonb_bit: &mut self.cannonb_bit,
                mystery_control: &mut self.mystery_control,
                mystery_clock: &mut self.mystery_clock,
                mystery_prescaler: &mut self.mystery_prescaler,
                prng_state: &mut self.prng_state,
                sublatch: &mut self.sublatch,
                latch_bits: &mut self.latch_bits,
                mschamp_bank: &mut self.mschamp_bank,
                mschamp_mux: &mut self.mschamp_mux,
                mschamp_mux_data: &mut self.mschamp_mux_data,
                bigbucks_bank: &mut self.bigbucks_bank,
                rocktrv2_bank: &mut self.rocktrv2_bank,
                rocktrv2_prot: &mut self.rocktrv2_prot,
                superabc_bank: &mut self.superabc_bank,
                in0,
                in1,
                p1_nibble,
                p2_nibble,
                dsw1,
                dsw2,
            };

            if self.profile.board == BoardKind::BigBucks {
                // A periodic IRQ at 20 * 60 Hz, apart from the screen (`pacman.cpp` bigbucks):
                // every 2,560 cycles of the 3.072 MHz Z80, raised one cycle early (frame rule 3).
                let period = (Z80_CLOCK_HZ / 1200 * speed) / 100;
                loop {
                    let next = ((self.z80.cycles() + 1) / period + 1) * period - 1;
                    if next > fend {
                        break;
                    }
                    self.z80.run(&mut bus, next);
                    if *bus.irq_enable {
                        *bus.irq_pending = true;
                    }
                }
            } else if fstart >= 0 {
                // The frame starts as VBLANK starts, with its interrupt (`pacman.cpp` vblank_irq,
                // vblank_nmi).
                if matches!(self.profile.board, BoardKind::Dremshpr | BoardKind::Vanvan) {
                    if *bus.irq_enable {
                        *bus.nmi_pending = true;
                    }
                } else if *bus.irq_enable {
                    *bus.irq_pending = true;
                }
                if self.profile.board == BoardKind::Alibaba {
                    *bus.mystery_prescaler = bus.mystery_prescaler.wrapping_add(1) & 0x3F;
                    if *bus.mystery_prescaler == 0 && (*bus.mystery_control & 1) != 0 {
                        *bus.mystery_clock = bus.mystery_clock.wrapping_add(1) & 0x1F;
                    }
                }
            }
            crate::trace::run_z80(&mut self.z80, &mut bus, fend);
        }

        if render_video {
            self.render_video();
        }
        let end = self.z80.cycles();
        if render_audio {
            self.mixer.begin_frame(SAMPLES_PER_FRAME);
            self.sound.finish_frame(end, &mut self.mixer, true);
            let _ = self.mixer.finish_frame(false);
        } else {
            self.sound.finish_frame(end, &mut self.mixer, false);
            self.mixer.begin_frame(0);
            let _ = self.mixer.finish_frame(false);
        }
    }

    fn reset(&mut self) {
        self.z80 = crate::z80::power_on();
        self.s2650 = S2650Cpu::new();
        self.vram.fill(0);
        self.cram.fill(0);
        self.ram.fill(0);
        self.spriteram2.fill(0);
        self.s2650_cram.fill(0);
        self.s2650_scroll.fill(0);
        self.s2650_tileram.fill(0);
        self.s2650_spriteram.fill(0);
        self.s2650_bank = 0;
        self.sound.reset();
        if self.profile.board == BoardKind::Birdiy
            && let SoundChip::Wsg(ref mut w) = self.sound
        {
            w.set_enabled(true, 0);
        }
        self.irq_enable = false;
        self.irq_pending = false;
        self.nmi_pending = false;
        self.irq_vector = 0;
        self.flip_screen = false;
        self.charbank = 0;
        self.spritebank = 0;
        self.aux_bank = self.profile.board == BoardKind::MsPacman;
        self.epos_counter = match self.profile.board {
            BoardKind::Epos(ev) => ev.reset_counter(),
            _ => 0,
        };
        self.maketrax_counter = 0;
        self.maketrax_offset = 0;
        self.maketrax_disable = false;
        self.cannonb_bit = 0xFF;
        self.mystery_control = 0;
        self.mystery_clock = 0;
        self.mystery_prescaler = 0;
        self.prng_state = 0x9D14_ABD7;
        self.sublatch = 0;
        self.latch_bits = 0;
        self.mschamp_bank = 1;
        self.mschamp_mux = 1;
        self.mschamp_mux_data = 0xFF;
        self.bigbucks_bank = 0;
        self.rocktrv2_bank = 0;
        self.rocktrv2_prot = [0; 4];
        self.superabc_bank = 0;
        self.mixer.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        let fb = self.crop_fb.as_ref().unwrap_or(&self.fb);
        VideoFrame { width: fb.width(), height: fb.height(), rgba: fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn fast_boot_frames(&self) -> usize {
        300
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"PMEX", 1, |io, _| {
            self.z80.state(io);
            self.s2650.state(io);
            self.vram.state(io);
            self.cram.state(io);
            self.ram.state(io);
            self.spriteram2.state(io);
            self.s2650_cram.state(io);
            self.s2650_scroll.state(io);
            self.s2650_tileram.state(io);
            self.s2650_spriteram.state(io);
            self.s2650_bank.state(io);
            self.sound.state(io);
            self.irq_enable.state(io);
            self.irq_pending.state(io);
            self.nmi_pending.state(io);
            self.irq_vector.state(io);
            self.flip_screen.state(io);
            self.charbank.state(io);
            self.spritebank.state(io);
            self.aux_bank.state(io);
            self.epos_counter.state(io);
            self.maketrax_counter.state(io);
            self.maketrax_offset.state(io);
            self.maketrax_disable.state(io);
            self.cannonb_bit.state(io);
            self.mystery_control.state(io);
            self.mystery_clock.state(io);
            self.mystery_prescaler.state(io);
            self.prng_state.state(io);
            self.sublatch.state(io);
            self.latch_bits.state(io);
            self.mschamp_bank.state(io);
            self.mschamp_mux.state(io);
            self.mschamp_mux_data.state(io);
            self.bigbucks_bank.state(io);
            self.rocktrv2_bank.state(io);
            self.rocktrv2_prot.state(io);
            self.superabc_bank.state(io);
            self.mixer.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.ram[..0x0400])
    }
}
