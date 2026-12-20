//! Unified extended Galaxian, Scramble, and Super Cobra arcade board driver.
//!
//! Ported from audited MAME `mame0289` BSD-3-Clause `galaxian/galaxian.cpp`,
//! `galaxian/galaxian_v.cpp`, `galaxian/galaxian_a.cpp`, `galaxian/scramble.cpp`,
//! `galaxian/scramble_m.cpp`, and `galaxian/scobra.cpp`.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{DOUBLE, SSG, half};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_s2650::{Bus as S2650Bus, Cpu as S2650Cpu};
use forge_state::{StateIo, Stateful};
use forge_ym2149::Ym2149;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::audio::{
    GalaxianDiscreteAudio, KINGBALL_SPEECH_CYCLES_PER_FRAME, KONAMI_AY_NATIVE_RATE_HZ,
    KONAMI_SOUND_CYCLES_PER_FRAME, KingballSpeech, KonamiSoundBoard, KonamiSoundKind, Ppi8255,
    SfxSampleBoard, state_f64,
};
use super::decrypt;
use super::meta::{GameMeta, load_patched_region};
use super::roms_galaxian::find_meta as find_galaxian_meta;
use super::roms_scramble::find_meta as find_scramble_meta;
use super::video::{
    BackgroundMode, ExtBulletMode, ExtendMode, VideoRenderParams, decode_darkplnt_palette,
    decode_extended_palette, decode_galaxold_palette, render_extended_galaxian_frame,
};
use crate::golden::galaxian::{
    GALAXIAN_CYCLES_PER_FRAME, GALAXIAN_SAMPLES_PER_FRAME, GalaxianStarTable, STAR_RNG_PERIOD,
    decode_galaxian_gfx,
};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for extended Galaxian-family sets (`galaxian.cpp`).
pub const GALAXIAN_EXT_DRIVER_ID: &str = "galaxian_ext";
/// Board driver identifier for extended Scramble-family sets (`scramble.cpp`).
pub const SCRAMBLE_EXT_DRIVER_ID: &str = "scramble_ext";
/// Board driver identifier for extended Super Cobra-family sets (`scobra.cpp`).
pub const SCOBRA_EXT_DRIVER_ID: &str = "scobra_ext";

/// Signetics S2650 processor cycles per frame (`3.072 MHz / 3 / 60.606061 = 16,896`).
const S2650_CYCLES_PER_FRAME: u64 = 16_896;
const S2650_VBLANK_CYCLES: u64 = 14_336;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MemMapKind {
    Galaxian,
    Pisces,
    Mooncrst,
    Froggermc,
    Scorpnmc,
    Bongo,
    Ckongg,
    Ckongmc,
    Bagmanmc,
    Fantastc,
    Zigzag,
    Gmgalax,
    Ozon1,
    TheEnd,
    Namenayo,
    Explorer,
    Scobra,
    ScobraType2,
    Tazmani3,
    Mimonkey,
    Mimonscr,
    Scorpion,
    Ckongs,
    Turtles,
    Turpinnv,
    Amigo2,
    Turpins,
    Sfx,
    Monsterz,
    Jumpbug,
    Mshuttle,
    Fourplay,
    Videight,
    Guttangt,
    Victoryc,
    Bmxstunts,
    Mars,
    Newsin7,
    Mrkougar,
    Hotshock,
    Ad2083,
    Triplep,
    Cavelon,
    Harem,
    Hustler,
    Hustlerb,
    Hustlerb6,
    Hunchbks,
    Frogger,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SoundMode {
    GalaxianDiscrete,
    Konami(KonamiSoundKind),
    MainAy,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum InputStyle {
    GalaxianActiveHigh,
    PiscesActiveHigh,
    MooncrstActiveHigh,
    JumpbugActiveHigh,
    MshuttleMixed,
    KonamiActiveLow,
    AmidarActiveLow,
    ScobraActiveLow,
    TurtlesActiveLow,
    DarkplntDial,
    MoonwarDial,
}

#[derive(Clone, Copy, Debug)]
struct BoardProfile {
    mem_map: MemMapKind,
    sound_mode: SoundMode,
    extend: ExtendMode,
    bg_mode: BackgroundMode,
    bullet_mode: ExtBulletMode,
    input_style: InputStyle,
    is_s2650: bool,
    frogger_adjust: bool,
    sfx_adjust: bool,
    has_theend_prot: bool,
    has_mariner_prot: bool,
    has_cavelon_bank: bool,
    irq_at_b001: bool,
    checkman_io_sound: bool,
    checkmaj_mmio_sound: bool,
    dingo_prot: bool,
    dingoe_prot: bool,
    /// King & Balloon: sound bits and the speech DIP at `0xB000..0xB003`, a speech CPU.
    kingball: bool,
    /// Time Fighter: 4x sprite RAM pages at `0x9800..=0x9BFF` and flip latches at `0xB004..=0xB005`.
    timefgtr: bool,
    /// The work RAM address bits the board decodes.
    ram_mask: usize,
}

impl BoardProfile {
    fn from_meta(driver_id: &str, meta: &GameMeta) -> Self {
        let m = meta.machine;
        let inp = meta.input;
        let init = meta.init;

        let mem_map = match m {
            "pisces" | "ladybugg2" => MemMapKind::Pisces,
            "mooncrst" | "eagle" | "moonqsr" | "porter" | "skybase" | "kong" | "thepitm"
            | "checkman" | "dingo" | "dingoe" | "sbhoei" | "kingball" => MemMapKind::Mooncrst,
            "froggermc" => MemMapKind::Froggermc,
            "scorpnmc" => MemMapKind::Scorpnmc,
            "bongo" | "bongog" => MemMapKind::Bongo,
            "ckongg" | "bigkonggx" => MemMapKind::Ckongg,
            "ckongmc" => MemMapKind::Ckongmc,
            "bagmanmc" => MemMapKind::Bagmanmc,
            "fantastc" | "timefgtr" => MemMapKind::Fantastc,
            "zigzag" => MemMapKind::Zigzag,
            "gmgalax" => MemMapKind::Gmgalax,
            "ozon1" => MemMapKind::Ozon1,
            "theend" | "scramble" | "mariner" | "froggervd" => MemMapKind::TheEnd,
            "namenayo" => MemMapKind::Namenayo,
            "explorer" | "takeoff" => MemMapKind::Explorer,
            // Anteater is a Super Cobra board (`galaxian.cpp` anteater).
            "scobra" | "moonwar" | "rescue" | "rescueb" | "minefld" | "type1" | "anteater" => {
                MemMapKind::Scobra
            }
            "type2" | "stratgyx" | "darkplnt" => MemMapKind::ScobraType2,
            "tazmani3" => MemMapKind::Tazmani3,
            "mimonkey" | "mimonkeyug" => MemMapKind::Mimonkey,
            "mimonscr" => MemMapKind::Mimonscr,
            "scorpion" => MemMapKind::Scorpion,
            "ckongs" => MemMapKind::Ckongs,
            "turtles" => MemMapKind::Turtles,
            "turpinnv" => MemMapKind::Turpinnv,
            "amigo2" => MemMapKind::Amigo2,
            "turpins" => MemMapKind::Turpins,
            "sfx" => MemMapKind::Sfx,
            "monsterz" => MemMapKind::Monsterz,
            "jumpbug" | "jumpbugbrf" => MemMapKind::Jumpbug,
            "mshuttle" => MemMapKind::Mshuttle,
            "fourplay" => MemMapKind::Fourplay,
            "videight" => MemMapKind::Videight,
            "guttangt" | "guttangts3" => MemMapKind::Guttangt,
            "victoryc" => MemMapKind::Victoryc,
            "bmxstunts" => MemMapKind::Bmxstunts,
            "mars" | "devilfsh" => MemMapKind::Mars,
            "newsin7" => MemMapKind::Newsin7,
            "mrkougar" | "mrkougb" => MemMapKind::Mrkougar,
            "hotshock" => MemMapKind::Hotshock,
            "ad2083" => MemMapKind::Ad2083,
            "triplep" => MemMapKind::Triplep,
            "cavelon" => MemMapKind::Cavelon,
            "harem" => MemMapKind::Harem,
            "hustler" => MemMapKind::Hustler,
            "hustlerb" | "hustlerb4" => MemMapKind::Hustlerb,
            "hustlerb6" => MemMapKind::Hustlerb6,
            "hunchbks" | "hncholms" => MemMapKind::Hunchbks,
            "frogger" | "frogf" => MemMapKind::Frogger,
            _ => {
                if driver_id == SCOBRA_EXT_DRIVER_ID {
                    MemMapKind::Scobra
                } else if driver_id == SCRAMBLE_EXT_DRIVER_ID {
                    MemMapKind::TheEnd
                } else {
                    MemMapKind::Galaxian
                }
            }
        };

        // Mariner is a Triple Punch board: one AY-3-8910 on the main CPU's ports and no sound
        // CPU (`scramble.cpp` mariner, triplep).
        let sound_mode = match mem_map {
            _ if m == "mariner" => SoundMode::MainAy,
            MemMapKind::Scobra
            | MemMapKind::ScobraType2
            | MemMapKind::Tazmani3
            | MemMapKind::Turtles
            | MemMapKind::Turpinnv
            | MemMapKind::Amigo2
            | MemMapKind::Turpins
            | MemMapKind::TheEnd
            | MemMapKind::Namenayo
            | MemMapKind::Explorer
            | MemMapKind::Mimonkey
            | MemMapKind::Mimonscr
            | MemMapKind::Ckongs
            | MemMapKind::Sfx
            | MemMapKind::Mars
            | MemMapKind::Newsin7
            | MemMapKind::Mrkougar
            | MemMapKind::Cavelon
            | MemMapKind::Hunchbks => SoundMode::Konami(KonamiSoundKind::DualAy),
            MemMapKind::Ad2083 => SoundMode::Konami(KonamiSoundKind::Ad2083DualAy),
            MemMapKind::Monsterz => SoundMode::Konami(KonamiSoundKind::MonsterzDualAy),
            MemMapKind::Scorpion => SoundMode::Konami(KonamiSoundKind::ScorpionTripleAy),
            MemMapKind::Harem => SoundMode::Konami(KonamiSoundKind::HaremTripleAy),
            MemMapKind::Hotshock => SoundMode::Konami(KonamiSoundKind::HotshockDualAy),
            MemMapKind::Hustler | MemMapKind::Frogger | MemMapKind::Froggermc => {
                SoundMode::Konami(KonamiSoundKind::FroggerSingleAy)
            }
            MemMapKind::Hustlerb | MemMapKind::Hustlerb6 => {
                SoundMode::Konami(KonamiSoundKind::HustlerBootlegSingleAy)
            }
            MemMapKind::Jumpbug
            | MemMapKind::Mshuttle
            | MemMapKind::Triplep
            | MemMapKind::Zigzag
            | MemMapKind::Fantastc
            | MemMapKind::Ozon1 => SoundMode::MainAy,
            MemMapKind::Bongo => {
                if m == "bongog" {
                    SoundMode::GalaxianDiscrete
                } else {
                    SoundMode::MainAy
                }
            }
            _ => {
                if init == "init_checkman" || init == "init_dingoe" {
                    SoundMode::Konami(KonamiSoundKind::CheckmanSingleAy)
                } else if init == "init_checkmaj" || init == "init_dingo" {
                    SoundMode::Konami(KonamiSoundKind::CheckmajSingleAy)
                } else {
                    SoundMode::GalaxianDiscrete
                }
            }
        };

        let extend = match init {
            // Hunchback Olympic draws only the upper 64 sprites (`galaxold_v.cpp` scorpion video,
            // batman2_modify_spritecode).
            _ if m == "hncholms" => ExtendMode::UpperSprites,
            "init_mooncrst" | "init_mooncrsu" | "init_mooncrgx" | "init_checkman"
            | "init_dingoe" => ExtendMode::Mooncrst,
            "init_moonqsr" => ExtendMode::Moonqsr,
            "init_pisces" | "init_fourplay" | "init_videight" => ExtendMode::Pisces,
            "init_batman2" | "init_ladybugg2" | "init_scorpion" => ExtendMode::Batman2,
            "init_jumpbug" | "init_jumpbugbc" => ExtendMode::Jumpbug,
            "init_mshuttle" | "init_mshuttlj" => ExtendMode::Mshuttle,
            "init_mimonkey" | "init_mimonkeyb" => ExtendMode::Mimonkey,
            "init_bagmanmc" | "init_gmgalax" => ExtendMode::Bagmanmc,
            "init_calipso" => ExtendMode::Calipso,
            "init_frogg" | "init_frogger" | "init_froggers" | "init_froggermc" | "init_froggrs"
            | "init_quaak" => ExtendMode::Frogger,
            "init_kong" | "init_fantastc" | "init_timefgtr" | "init_crazym" | "init_devilfsh" => {
                ExtendMode::UpperSprites
            }
            "init_sfx" | "init_monsterz" => ExtendMode::Sfx,
            "init_ckongs" | "init_bigkonggx" => ExtendMode::Ckongs,
            "init_namenayo" => ExtendMode::Namenayo,
            "init_guttangt" | "init_guttangts3" => ExtendMode::Guttangt,
            "init_sbhoei" => ExtendMode::Sbhoei,
            "init_bmxstunts" => ExtendMode::Bmxstunts,
            "init_harem" => ExtendMode::Harem,
            _ => {
                if mem_map == MemMapKind::Hotshock {
                    ExtendMode::Pisces
                } else if mem_map == MemMapKind::Ad2083 {
                    ExtendMode::Ad2083
                } else {
                    ExtendMode::None
                }
            }
        };

        let bg_mode = match init {
            "init_turtles" => BackgroundMode::TurtlesRgb,
            "init_stratgyx" => BackgroundMode::StratgyxProm,
            "init_sfx" => BackgroundMode::SfxRgbStars,
            "init_jumpbug" | "init_jumpbugbc" => BackgroundMode::JumpbugBlueStars,
            "init_anteater" | "init_anteateruk" => BackgroundMode::AnteaterSplitStars,
            "init_frogg" | "init_frogger" | "init_froggers" | "init_froggermc" | "init_froggrs"
            | "init_quaak" => BackgroundMode::FroggerRiver,
            "init_explorer" => BackgroundMode::Black,
            "init_minefld" => BackgroundMode::MinefldGradient,
            "init_rescue" => BackgroundMode::RescueGradient,
            "init_mariner" => BackgroundMode::MarinerOcean,
            "init_scobra" | "init_scobrae" | "init_losttomb" | "init_scramble"
            | "init_atlantis" | "init_scorpion" | "init_ckongs" | "init_calipso"
            | "init_superbon" | "init_mimonkey" | "init_mimonkeyb" | "init_tazmani2"
            | "init_tazmaniet" | "init_jungsub" | "init_mandinga" | "init_mandingaeg" => {
                BackgroundMode::ScrambleBlueStars
            }
            _ => match mem_map {
                MemMapKind::Turtles
                | MemMapKind::Turpinnv
                | MemMapKind::Amigo2
                | MemMapKind::Turpins
                | MemMapKind::Ad2083 => BackgroundMode::TurtlesRgb,
                MemMapKind::Scobra | MemMapKind::ScobraType2 | MemMapKind::Tazmani3 => {
                    BackgroundMode::ScrambleBlueStars
                }
                MemMapKind::Victoryc => BackgroundMode::Black,
                _ => BackgroundMode::GalaxianStars,
            },
        };

        let bullet_mode = match init {
            "init_theend" => ExtBulletMode::TheEnd,
            "init_mshuttle" | "init_mshuttlj" => ExtBulletMode::Mshuttle,
            "init_sfx" | "init_monsterz" => ExtBulletMode::Sfx,
            "init_darkplnt" => ExtBulletMode::Darkplnt,
            "init_turtles" | "init_zigzag" | "init_frogger" | "init_froggers"
            | "init_froggermc" | "init_froggrs" | "init_quaak" => ExtBulletMode::None,
            "init_rescue" | "init_minefld" => ExtBulletMode::Rescue,
            "init_scobra" | "init_scobrae" | "init_losttomb" | "init_scramble"
            | "init_atlantis" | "init_azurian" | "init_jumpbug" | "init_jumpbugbc"
            | "init_anteater" | "init_anteateruk" | "init_calipso" | "init_superbon"
            | "init_mimonkey" | "init_mimonkeyb" | "init_scorpion" | "init_ckongs"
            | "init_explorer" | "init_stratgyx" | "init_tazmani2" | "init_tazmaniet"
            | "init_namenayo" | "init_jungsub" | "init_mandinga" | "init_mandingaeg" => {
                ExtBulletMode::Scramble
            }
            _ => match mem_map {
                MemMapKind::Turtles
                | MemMapKind::Frogger
                | MemMapKind::Hustler
                | MemMapKind::Hustlerb
                | MemMapKind::Hustlerb6 => ExtBulletMode::None,
                MemMapKind::Scobra
                | MemMapKind::ScobraType2
                | MemMapKind::Tazmani3
                | MemMapKind::TheEnd
                | MemMapKind::Mars
                | MemMapKind::Newsin7
                | MemMapKind::Mrkougar
                | MemMapKind::Hotshock
                | MemMapKind::Ad2083
                | MemMapKind::Cavelon => ExtBulletMode::Scramble,
                _ => ExtBulletMode::Galaxian,
            },
        };

        let input_style = if inp.starts_with("amidar") || inp.starts_with("amigo") {
            InputStyle::AmidarActiveLow
        } else if inp == "darkplnt" {
            InputStyle::DarkplntDial
        } else if inp.starts_with("moonwar") {
            InputStyle::MoonwarDial
        } else if inp.starts_with("scobra")
            || inp == "rescue"
            || inp == "minefld"
            || inp == "losttomb"
            || inp == "stratgyx"
            || inp.starts_with("tazmani")
            || inp == "calipso"
            || inp == "anteater"
            || inp == "armorcar"
            || inp == "superbon"
        {
            InputStyle::ScobraActiveLow
        } else if inp.starts_with("turtles") || inp.starts_with("turpin") || inp == "600" {
            InputStyle::TurtlesActiveLow
        } else if inp.starts_with("mshuttle") {
            InputStyle::MshuttleMixed
        } else if inp.starts_with("jumpbug") || inp == "levers" || inp == "olibug" {
            InputStyle::JumpbugActiveHigh
        } else if inp.starts_with("pisces") || inp.starts_with("uniwar") {
            InputStyle::PiscesActiveHigh
        } else if matches!(
            mem_map,
            MemMapKind::Scobra
                | MemMapKind::ScobraType2
                | MemMapKind::Tazmani3
                | MemMapKind::Turtles
                | MemMapKind::Turpinnv
                | MemMapKind::Amigo2
                | MemMapKind::Turpins
                | MemMapKind::TheEnd
                | MemMapKind::Namenayo
                | MemMapKind::Explorer
                | MemMapKind::Mimonkey
                | MemMapKind::Mimonscr
                | MemMapKind::Scorpion
                | MemMapKind::Ckongs
                | MemMapKind::Sfx
                | MemMapKind::Monsterz
                | MemMapKind::Mars
                | MemMapKind::Newsin7
                | MemMapKind::Mrkougar
                | MemMapKind::Hotshock
                | MemMapKind::Ad2083
                | MemMapKind::Triplep
                | MemMapKind::Cavelon
                | MemMapKind::Harem
                | MemMapKind::Hustler
                | MemMapKind::Hustlerb
                | MemMapKind::Hustlerb6
                | MemMapKind::Hunchbks
                | MemMapKind::Frogger
                | MemMapKind::Ozon1
        ) {
            InputStyle::KonamiActiveLow
        } else if mem_map == MemMapKind::Mooncrst {
            InputStyle::MooncrstActiveHigh
        } else {
            InputStyle::GalaxianActiveHigh
        };

        Self {
            mem_map,
            sound_mode,
            extend,
            bg_mode,
            bullet_mode,
            input_style,
            is_s2650: mem_map == MemMapKind::Hunchbks,
            frogger_adjust: init == "init_frogger",
            sfx_adjust: matches!(init, "init_sfx" | "init_monsterz"),
            has_theend_prot: m == "theend" || m == "scramble",
            has_mariner_prot: init == "init_mariner",
            has_cavelon_bank: init == "init_cavelon",
            irq_at_b001: matches!(
                m,
                "thepitm" | "scorpnmc" | "bongo" | "bongog" | "ckongmc" | "bagmanmc" | "kingball"
            ) || matches!(init, "init_checkman" | "init_dingoe"),
            checkman_io_sound: matches!(init, "init_checkman" | "init_dingoe"),
            checkmaj_mmio_sound: matches!(init, "init_checkmaj" | "init_dingo"),
            dingo_prot: init == "init_dingo",
            dingoe_prot: init == "init_dingoe",
            kingball: m == "kingball",
            timefgtr: m == "timefgtr",
            // galaxian_map_base and mooncrst_map_base give 1 KiB mirrored once; the machines
            // that map RAM over the mirror have 2 KiB (`galaxian.cpp`).
            ram_mask: match mem_map {
                MemMapKind::Galaxian
                | MemMapKind::Pisces
                | MemMapKind::Gmgalax
                | MemMapKind::Victoryc
                | MemMapKind::Mooncrst
                | MemMapKind::Bongo
                    if !matches!(m, "frogg" | "mandingarf" | "porter" | "skybase" | "kong") =>
                {
                    0x3FF
                }
                _ => 0x7FF,
            },
        }
    }
}

struct MainState {
    profile: BoardProfile,
    rom: Vec<u8>,
    decrypted_opcodes: Option<Vec<u8>>,
    work_ram: [u8; 0x1000],
    vram: [u8; 0x0400],
    objram: [u8; 0x0100],
    exattrram: [u8; 32],
    extra_ram: [u8; 0x0800],
    harem_data_banks: [Vec<u8>; 3],
    harem_op_banks: [Vec<u8>; 3],
    harem_bank: usize,
    harem_decrypt_mode: u8,
    harem_decrypt_bit: u8,
    harem_decrypt_clk: u8,
    harem_decrypt_count: u8,
    harem_tbank: u8,
    cavelon_bank: usize,
    rom_bank: usize,
    zigzag_swap: bool,
    gfxbank: [u8; 5],
    irq_enable: bool,
    /// New Sinbad 7's IRQ, held from VBLANK until acknowledged.
    irq0_pending: bool,
    /// The VBLANK interrupt flip-flop's output: set at VBLANK while enabled, cleared only by
    /// writing 0 to the enable (`galaxian.cpp` vblank_interrupt_w, irq_enable_w). The Z80 takes
    /// the NMI on its rising edge, so a handler that never clears it gets no further NMI.
    nmi_line: bool,
    flip_x: bool,
    flip_y: bool,
    stars_enabled: bool,
    bg_enable: bool,
    bg_rgb: [bool; 3],
    darkplnt_bullet_color: bool,
    ppi: [Ppi8255; 2],
    prot_state: u32,
    prot_result: u8,
    in0: u8,
    in1: u8,
    in2: u8,
    in3: u8,
    discrete: GalaxianDiscreteAudio,
    main_ay: [Ym2149; 2],
    main_ay_addr: [u8; 2],
    mshuttle_ay_cs: bool,
    sound_latch_out: u8,
    sound_ctrl_out: u8,
    /// King & Balloon's two sound bits, the speech DIP select and its NOISE line generator.
    kb_sound: u8,
    kb_speech_dip: u8,
    kb_noise: u16,
    sound_irq_pulse: bool,
    sound_ctrl_changed: bool,
    monsterz_shift_in: u32,
    last_code_pc: u16,
    s2650_vblank: bool,
    s2650_irq: bool,
    is_hncholms: bool,
}

impl MainState {
    fn read_in_port(&self, idx: usize) -> u8 {
        match idx {
            0 => self.in0,
            1 => self.in1,
            2 => {
                if self.profile.has_theend_prot {
                    let prot_bit = (self.prot_result >> 7) & 1;
                    (self.in2 & 0x5F) | (prot_bit << 5) | (prot_bit << 7)
                } else {
                    self.in2
                }
            }
            _ => self.in3,
        }
    }

    fn ppi0_read(&self, reg: usize) -> u8 {
        self.ppi[0].read(reg, self.read_in_port(0), self.read_in_port(1), self.read_in_port(2))
    }

    fn ppi0_write(&mut self, reg: usize, value: u8) {
        self.ppi[0].write(reg, value);
    }

    fn ppi1_read(&self, reg: usize) -> u8 {
        let in_c = if self.profile.has_theend_prot {
            self.prot_result
        } else if self.profile.mem_map == MemMapKind::Scorpion {
            self.scorpion_parity()
        } else {
            self.read_in_port(3)
        };
        self.ppi[1].read(reg, 0xFF, 0xFF, in_c)
    }

    /// King & Balloon's IN0: bit 6 is the service switch or the speech DIP, chosen by the
    /// write to `0xB003` (`galaxian.cpp` kingball muxbit_r; speech on, service off).
    fn kingball_in0(&self) -> u8 {
        let fake = 0x02u8;
        let bit = if self.kb_speech_dip < 8 { (fake >> self.kb_speech_dip) & 1 } else { 0 };
        (self.read_in_port(0) & !0x40) | (bit << 6)
    }

    /// King & Balloon's IN1: bit 5 is the NOISE line of the sound board, which the program
    /// only checks for changing; a 16-bit LFSR stands in for it.
    fn kingball_in1(&mut self) -> u8 {
        let n = self.kb_noise;
        self.kb_noise = (n >> 1) ^ (0u16.wrapping_sub(n & 1) & 0xB400);
        (self.read_in_port(1) & !0x20) | (((n & 1) as u8) << 5)
    }

    /// King & Balloon's writes at `0xB000..0xB7FF` (`galaxian.cpp` kingball_map): bit 0 and
    /// bit 1 of the speech command (latched as `sound | 0xF0` on the second), the IRQ enable,
    /// the speech DIP select, and no stars.
    fn kingball_write(&mut self, reg: u16, value: u8) {
        match reg {
            0 => self.kb_sound = (self.kb_sound & !0x01) | value,
            1 => self.irq_enable = (value & 1) != 0,
            2 => {
                self.kb_sound = (self.kb_sound & !0x02) | (value << 1);
                self.sound_latch_out = self.kb_sound | 0xF0;
            }
            3 => self.kb_speech_dip = value,
            6 => self.flip_x = (value & 1) != 0,
            7 => self.flip_y = (value & 1) != 0,
            _ => {}
        }
    }

    fn write_konami_sound_control(&mut self, val: u8) {
        let old = self.sound_ctrl_out;
        self.sound_ctrl_out = val;
        if (old & 0x08) != 0 && (val & 0x08) == 0 {
            self.sound_irq_pulse = true;
        }
    }

    fn ppi1_write(&mut self, reg: usize, value: u8) {
        if let Some((port, val)) = self.ppi[1].write(reg, value) {
            match port {
                0 => self.sound_latch_out = val,
                1 => self.write_konami_sound_control(val),
                2 if self.profile.has_theend_prot => {
                    self.theend_protection_w(val);
                }
                2 if self.profile.mem_map == MemMapKind::Scorpion => {
                    self.scorpion_protection_w(val);
                }
                _ => {}
            }
        }
    }

    /// Scorpion's protection: the number of set bits of its shift register under 0xCE29, read
    /// on port C of the second 8255 (`galaxian.cpp` zac_scorpion_state::protection_r).
    fn scorpion_parity(&self) -> u8 {
        (self.prot_state & 0xCE29).count_ones() as u8
    }

    /// Port C written: bit 5 low clears the register, bit 4 low shifts in the parity's inverse
    /// (`protection_w`).
    fn scorpion_protection_w(&mut self, data: u8) {
        if data & 0x20 == 0 {
            self.prot_state = 0;
        }
        if data & 0x10 == 0 {
            let bit = u32::from(!self.scorpion_parity() & 1);
            self.prot_state = ((self.prot_state << 1) | bit) & 0xFFFF;
        }
    }

    fn theend_protection_w(&mut self, data: u8) {
        self.prot_state = (self.prot_state << 4) | u32::from(data & 0x0F);
        let num1 = ((self.prot_state >> 8) & 0x0F) as i32;
        let num2 = ((self.prot_state >> 4) & 0x0F) as i32;
        let op = self.prot_state & 0x0F;
        match op {
            0x6 => self.prot_result ^= 0x80,
            0x9 => self.prot_result = ((num1 + 1).min(0x0F) as u8) << 4,
            0xB => self.prot_result = ((num2 - num1).max(0) as u8) << 4,
            0xA => self.prot_result = 0x00,
            0xF => self.prot_result = ((num1 - num2).max(0) as u8) << 4,
            _ => {}
        }
    }

    fn read_rom_byte(&self, addr: usize, is_opcode: bool) -> u8 {
        if self.profile.has_cavelon_bank && addr < 0x4000 {
            let off = self.cavelon_bank * 0x10000 + addr;
            return self.rom.get(off).copied().unwrap_or(0xFF);
        }
        if self.profile.mem_map == MemMapKind::Zigzag && (0x2000..0x4000).contains(&addr) {
            let swapped = if self.zigzag_swap { addr ^ 0x1000 } else { addr };
            return self.rom.get(swapped).copied().unwrap_or(0xFF);
        }
        if matches!(
            self.profile.mem_map,
            MemMapKind::Gmgalax | MemMapKind::Fourplay | MemMapKind::Videight
        ) && addr < 0x4000
        {
            let off = self.rom_bank * 0x4000 + addr;
            return self.rom.get(off).copied().unwrap_or(0xFF);
        }
        if self.profile.mem_map == MemMapKind::Guttangt && (0x2000..0x4000).contains(&addr) {
            let off = 0x2000 + self.rom_bank * 0x2000 + (addr - 0x2000);
            return self.rom.get(off).copied().unwrap_or(0xFF);
        }
        if self.profile.mem_map == MemMapKind::Harem && (0x8000..0xA000).contains(&addr) {
            let idx = addr - 0x8000;
            return if is_opcode {
                self.harem_op_banks[self.harem_bank][idx]
            } else {
                self.harem_data_banks[self.harem_bank][idx]
            };
        }
        if is_opcode
            && let Some(dec) = &self.decrypted_opcodes
            && addr < dec.len()
        {
            return dec[addr];
        }
        self.rom.get(addr).copied().unwrap_or(0xFF)
    }

    fn read_mem(&mut self, addr: u16, is_opcode: bool) -> u8 {
        let a = usize::from(addr);
        match self.profile.mem_map {
            MemMapKind::Galaxian
            | MemMapKind::Pisces
            | MemMapKind::Gmgalax
            | MemMapKind::Victoryc
            | MemMapKind::Fourplay
            | MemMapKind::Videight
            | MemMapKind::Guttangt => match addr {
                0x0000..=0x3FFF => {
                    if self.profile.dingo_prot && addr == 0x3000 {
                        return 0xAA;
                    }
                    if self.profile.dingo_prot && addr == 0x3035 {
                        return 0x55;
                    }
                    if self.profile.dingoe_prot && addr == 0x3001 {
                        return 0xAA;
                    }
                    self.read_rom_byte(a, is_opcode)
                }
                0x4000..=0x47FF => self.work_ram[a & self.profile.ram_mask],
                0x5000..=0x57FF => self.vram[a & 0x03FF],
                0x5800..=0x5FFF => self.objram[a & 0x00FF],
                0x6000..=0x67FF => self.read_in_port(0),
                0x6800..=0x6FFF => self.read_in_port(1),
                0x7000..=0x77FF => self.read_in_port(2),
                0x7800..=0x7FFF => 0xFF,
                0x8000..=0x87FF if self.profile.mem_map == MemMapKind::Victoryc => {
                    self.extra_ram[a - 0x8000]
                }
                0xC000..=0xC7FF => self.read_rom_byte(a, is_opcode),
                _ => 0xFF,
            },
            MemMapKind::Bmxstunts => match addr {
                0x0000..=0x07FF => self.work_ram[a & 0x03FF],
                0x1000..=0x17FF => self.vram[a & 0x03FF],
                0x1800..=0x1FFF => self.objram[a & 0x00FF],
                0x2000..=0x27FF => self.read_in_port(0),
                0x2800..=0x2FFF => self.read_in_port(1),
                0x3000..=0x37FF => self.read_in_port(2),
                0xC000..=0xFFFF => self.read_rom_byte(a - 0xC000, is_opcode),
                _ => 0xFF,
            },
            MemMapKind::Mooncrst
            | MemMapKind::Froggermc
            | MemMapKind::Scorpnmc
            | MemMapKind::Bongo => match addr {
                0x0000..=0x7FFF => {
                    if self.profile.mem_map == MemMapKind::Scorpnmc
                        && (0x4000..=0x47FF).contains(&addr)
                    {
                        return self.extra_ram[a - 0x4000];
                    }
                    if self.profile.dingoe_prot && addr == 0x3001 {
                        return 0xAA;
                    }
                    self.read_rom_byte(a, is_opcode)
                }
                0x8000..=0x87FF => self.work_ram[a & self.profile.ram_mask],
                0x9000..=0x97FF => self.vram[a & 0x03FF],
                0x9800..=0x9FFF => self.objram[a & 0x00FF],
                0xA000..=0xA7FF if self.profile.kingball => self.kingball_in0(),
                0xA800..=0xAFFF if self.profile.kingball => self.kingball_in1(),
                0xA000..=0xA7FF => self.read_in_port(0),
                0xA800..=0xAFFF => self.read_in_port(1),
                0xB000..=0xB7FF => self.read_in_port(2),
                _ => 0xFF,
            },
            MemMapKind::Ckongg | MemMapKind::Ckongmc | MemMapKind::Bagmanmc => match addr {
                0x0000..=0x5FFF => self.read_rom_byte(a, is_opcode),
                0x6000..=0x6BFF => self.work_ram[a - 0x6000],
                0x9000..=0x93FF => self.vram[a & 0x03FF],
                0x9800..=0x9BFF => self.objram[a & 0x00FF],
                0xA000 if self.profile.mem_map != MemMapKind::Ckongg => self.read_in_port(0),
                0xA800 if self.profile.mem_map != MemMapKind::Ckongg => self.read_in_port(1),
                0xB000 if self.profile.mem_map != MemMapKind::Ckongg => self.read_in_port(2),
                0xC000 if self.profile.mem_map == MemMapKind::Ckongg => self.read_in_port(0),
                0xC400 if self.profile.mem_map == MemMapKind::Ckongg => self.read_in_port(1),
                0xC800 if self.profile.mem_map == MemMapKind::Ckongg => self.read_in_port(2),
                0xD400..=0xE3FF if self.profile.mem_map == MemMapKind::Ckongg => {
                    self.read_rom_byte(a, is_opcode)
                }
                _ => 0xFF,
            },
            MemMapKind::Fantastc => match addr {
                0x0000..=0x7FFF => self.read_rom_byte(a, is_opcode),
                0x8000..=0x87FF => self.work_ram[a & 0x07FF],
                0x8807 => self.main_ay[0].read(self.main_ay_addr[0]),
                0x880D => self.main_ay[1].read(self.main_ay_addr[1]),
                0x9000..=0x97FF => self.vram[a & 0x03FF],
                0x9900..=0x9BFF if self.profile.timefgtr => self.extra_ram[a - 0x9900],
                0x9800..=0x9FFF => self.objram[a & 0x00FF],
                0xA000..=0xA7FF => self.read_in_port(0),
                0xA800..=0xAFFF => self.read_in_port(1),
                0xB000..=0xB7FF => self.read_in_port(2),
                _ => 0xFF,
            },
            MemMapKind::Zigzag => match addr {
                0x0000..=0x3FFF => self.read_rom_byte(a, is_opcode),
                0x4000..=0x47FF => self.work_ram[a & 0x07FF],
                0x5000..=0x57FF => self.vram[a & 0x03FF],
                0x5800..=0x5FFF => self.objram[a & 0x00FF],
                0x6000..=0x67FF => self.read_in_port(0),
                0x6800..=0x6FFF => self.read_in_port(1),
                0x7000..=0x77FF => self.read_in_port(2),
                _ => 0xFF,
            },
            MemMapKind::Jumpbug => match addr {
                0x0000..=0x3FFF | 0x8000..=0xAFFF => self.read_rom_byte(a, is_opcode),
                0x4000..=0x47FF => self.work_ram[a & 0x07FF],
                0x4800..=0x4FFF => self.vram[a & 0x03FF],
                0x5000..=0x57FF => self.objram[a & 0x00FF],
                0x6000..=0x67FF => self.read_in_port(0),
                0x6800..=0x6FFF => self.read_in_port(1),
                0x7000..=0x77FF => self.read_in_port(2),
                0xB000..=0xBFFF => match addr - 0xB000 {
                    0x0114 => 0x4F,
                    0x0118 => 0xD3,
                    0x0214 => 0xCF,
                    0x0235 => 0x02,
                    _ => 0xFF,
                },
                _ => 0xFF,
            },
            MemMapKind::Mshuttle => match addr {
                0x0000..=0x7FFF => self.read_rom_byte(a, is_opcode),
                0x8000..=0x83FF => self.work_ram[a & 0x03FF],
                0x9000..=0x97FF => self.vram[a & 0x03FF],
                0x9800..=0x9FFF => self.objram[a & 0x00FF],
                0xA000 => self.read_in_port(0),
                0xA800 => self.read_in_port(1),
                0xB000 => self.read_in_port(2),
                _ => 0xFF,
            },
            MemMapKind::Ozon1 => match addr {
                0x0000..=0x2FFF => self.read_rom_byte(a, is_opcode),
                0x4000..=0x43FF => self.work_ram[a & 0x03FF],
                0x4800..=0x4FFF => self.vram[a & 0x03FF],
                0x5000..=0x50FF => self.objram[a & 0x00FF],
                0x8100..=0x8103 => self.ppi0_read(a & 3),
                _ => 0xFF,
            },
            MemMapKind::TheEnd | MemMapKind::Scorpion => match addr {
                0x0000..=0x3FFF => self.read_rom_byte(a, is_opcode),
                0x4000..=0x47FF => self.work_ram[a & 0x07FF],
                0x4800..=0x4FFF => self.vram[a & 0x03FF],
                0x5000..=0x57FF => self.objram[a & 0x00FF],
                0x5800..=0x67FF
                    if self.profile.mem_map == MemMapKind::Scorpion
                        || self.profile.has_mariner_prot =>
                {
                    self.read_rom_byte(a, is_opcode)
                }
                0x9008 if self.profile.has_mariner_prot => 3,
                0xB401 if self.profile.has_mariner_prot => 7,
                0x8000..=0xFFFF => {
                    let mut res = 0xFF;
                    if (addr & 0x0100) != 0 {
                        res &= self.ppi0_read(a & 3);
                    }
                    if (addr & 0x0200) != 0 {
                        res &= self.ppi1_read(a & 3);
                    }
                    res
                }
                _ => 0xFF,
            },
            MemMapKind::Cavelon => match addr {
                0x0000..=0x3FFF => self.read_rom_byte(a, is_opcode),
                0x4000..=0x47FF => self.work_ram[a & 0x07FF],
                0x4800..=0x4FFF => self.vram[a & 0x03FF],
                0x5000..=0x57FF => self.objram[a & 0x00FF],
                0x8000..=0xFFFF => {
                    self.cavelon_bank ^= 1;
                    let off = addr - 0x8000;
                    if (0x0100..=0x0103).contains(&off) {
                        self.ppi0_read(usize::from(off - 0x0100))
                    } else if (0x0200..=0x0203).contains(&off) {
                        self.ppi1_read(usize::from(off - 0x0200))
                    } else {
                        0xFF
                    }
                }
                _ => 0xFF,
            },
            MemMapKind::Explorer => match addr {
                0x0000..=0x3FFF => self.read_rom_byte(a, is_opcode),
                0x4000..=0x47FF => self.work_ram[a & 0x07FF],
                0x4800..=0x4FFF => self.vram[a & 0x03FF],
                0x5000..=0x57FF => self.objram[a & 0x00FF],
                0x8000..=0x8FFF => self.read_in_port(a & 3),
                _ => 0xFF,
            },
            MemMapKind::Namenayo => match addr {
                0x0000..=0x3FFF | 0x5000..=0x6FFF => self.read_rom_byte(a, is_opcode),
                0x4000..=0x4FFF => self.work_ram[a - 0x4000],
                0xC800..=0xC8FF => self.objram[a & 0x00FF],
                0xD000..=0xD3FF => self.vram[a & 0x03FF],
                0xE000..=0xE01F => self.exattrram[a & 0x1F],
                0xF900..=0xF903 => self.ppi0_read(a & 3),
                0xFA00..=0xFA03 => self.ppi1_read(a & 3),
                _ => 0xFF,
            },
            MemMapKind::Scobra => {
                if addr < 0x8000 {
                    return self.read_rom_byte(a, is_opcode);
                }
                let m = addr & 0xBFFF;
                match m {
                    0x8000..=0x87FF => self.work_ram[usize::from(m & 0x07FF)],
                    0x8800..=0x8FFF => self.vram[usize::from(m & 0x03FF)],
                    0x9000..=0x97FF => self.objram[usize::from(m & 0x00FF)],
                    0x9800..=0x9FFF => self.ppi0_read(usize::from(m & 3)),
                    0xA000..=0xA7FF => self.ppi1_read(usize::from(m & 3)),
                    _ => 0xFF,
                }
            }
            MemMapKind::ScobraType2 | MemMapKind::Tazmani3 => match addr {
                0x0000..=0x7FFF => self.read_rom_byte(a, is_opcode),
                0x8000..=0x87FF => self.work_ram[a & 0x07FF],
                0x8800..=0x88FF => self.objram[a & 0x00FF],
                0x9000..=0x97FF => self.vram[a & 0x03FF],
                0xA000..=0xA00F => {
                    let reg = if self.profile.mem_map == MemMapKind::ScobraType2 {
                        (a >> 2) & 3
                    } else {
                        a & 3
                    };
                    self.ppi0_read(reg)
                }
                0xA800..=0xA80F => {
                    let reg = if self.profile.mem_map == MemMapKind::ScobraType2 {
                        (a >> 2) & 3
                    } else {
                        a & 3
                    };
                    self.ppi1_read(reg)
                }
                _ => 0xFF,
            },
            MemMapKind::Mimonkey => match addr {
                0x0000..=0x3FFF | 0xC000..=0xFFFF => self.read_rom_byte(a, is_opcode),
                0x8000..=0x87FF => self.work_ram[a & 0x07FF],
                0x8800..=0x8FFF => self.vram[a & 0x03FF],
                0x9000..=0x90FF => self.objram[a & 0x00FF],
                0x9800..=0x9803 => self.ppi0_read(a & 3),
                0xA000..=0xA003 => self.ppi1_read(a & 3),
                _ => 0xFF,
            },
            MemMapKind::Mimonscr => match addr {
                0x0000..=0x3FFF | 0xC000..=0xFFFF => self.read_rom_byte(a, is_opcode),
                0x4000..=0x47FF => self.work_ram[a & 0x07FF],
                0x4800..=0x4FFF => self.vram[a & 0x03FF],
                0x5000..=0x50FF => self.objram[a & 0x00FF],
                0x8100..=0x8103 => self.ppi0_read(a & 3),
                0x8200..=0x8203 => self.ppi1_read(a & 3),
                _ => 0xFF,
            },
            MemMapKind::Ckongs => match addr {
                0x0000..=0x5FFF => self.read_rom_byte(a, is_opcode),
                0x6000..=0x6BFF => self.work_ram[a - 0x6000],
                0x7000..=0x7003 => self.ppi0_read(a & 3),
                0x7800..=0x7803 => self.ppi1_read(a & 3),
                0x9000..=0x93FF => self.vram[a & 0x03FF],
                0x9800..=0x9BFF => self.objram[a & 0x00FF],
                _ => 0xFF,
            },
            MemMapKind::Turtles => {
                if addr < 0x8000 {
                    return self.read_rom_byte(a, is_opcode);
                }
                let m = addr & 0xBFFF;
                match m {
                    0x8000..=0x87FF => self.work_ram[usize::from(m & 0x07FF)],
                    0x9000..=0x97FF => self.vram[usize::from(m & 0x03FF)],
                    0x9800..=0x9FFF => self.objram[usize::from(m & 0x00FF)],
                    0xB000..=0xB7FF => self.ppi0_read(usize::from((m >> 4) & 3)),
                    0xB800..=0xBFFF => self.ppi1_read(usize::from((m >> 4) & 3)),
                    _ => 0xFF,
                }
            }
            MemMapKind::Turpinnv => match addr {
                0x0000..=0x3FFF => self.read_rom_byte(a, is_opcode),
                0x4000..=0x47FF => self.work_ram[a & 0x07FF],
                0x4800..=0x4FFF => self.vram[a & 0x03FF],
                0x5000..=0x57FF => self.objram[a & 0x00FF],
                0x8100..=0x8103 => self.ppi0_read(a & 3),
                0x8200..=0x8203 => self.ppi1_read(a & 3),
                0xC000..=0xCFFF => self.read_rom_byte(0x4000 + (a - 0xC000), is_opcode),
                _ => 0xFF,
            },
            MemMapKind::Amigo2 => match addr {
                0x0000..=0x3FFF => self.read_rom_byte(a, is_opcode),
                0x4000..=0x4003 => self.read_in_port(a & 3),
                0x8000..=0x87FF => self.work_ram[a & 0x07FF],
                0x8800..=0x8BFF => self.vram[a & 0x03FF],
                0x9000..=0x90FF => self.objram[a & 0x00FF],
                _ => 0xFF,
            },
            MemMapKind::Turpins => match addr {
                0x0000..=0x7FFF => self.read_rom_byte(a, is_opcode),
                0x8000..=0x87FF => self.work_ram[a & 0x07FF],
                0x9000..=0x97FF => self.vram[a & 0x03FF],
                0x9800..=0x98FF => self.objram[a & 0x00FF],
                0xA000..=0xA003 => self.ppi0_read(a & 3),
                0xC000..=0xC003 => self.ppi1_read(a & 3),
                _ => 0xFF,
            },
            MemMapKind::Sfx | MemMapKind::Monsterz => match addr {
                0x0000..=0x37FF => self.read_rom_byte(a, is_opcode),
                0x3800..=0x3FFF => {
                    if self.profile.mem_map == MemMapKind::Monsterz {
                        self.extra_ram[a - 0x3800]
                    } else {
                        self.read_rom_byte(a, is_opcode)
                    }
                }
                0x4000..=0x47FF => self.work_ram[a & 0x07FF],
                0x4800..=0x4FFF => self.vram[a & 0x03FF],
                0x5000..=0x57FF => self.objram[a & 0x00FF],
                0x7000..=0x7FFF if self.profile.mem_map == MemMapKind::Sfx => {
                    self.read_rom_byte(a, is_opcode)
                }
                0x8000..=0xBFFF => {
                    let mut res = 0xFF;
                    if (addr & 0x0100) != 0 {
                        res &= self.ppi0_read(a & 3);
                    }
                    if (addr & 0x0200) != 0 {
                        res &= self.ppi1_read(a & 3);
                    }
                    res
                }
                0xC000..=0xEFFF => {
                    if self.profile.mem_map == MemMapKind::Monsterz && addr >= 0xD800 {
                        let s = self.monsterz_shift_in ^ 0x40050;
                        let bit = |k: u32| ((s >> k) & 1) as u8;
                        (bit(7) << 7)
                            | (bit(18) << 6)
                            | (bit(0) << 5)
                            | (bit(1) << 4)
                            | (bit(4) << 3)
                            | (bit(6) << 2)
                            | (bit(5) << 1)
                            | bit(3)
                    } else {
                        self.read_rom_byte(a, is_opcode)
                    }
                }
                _ => 0xFF,
            },
            MemMapKind::Mars | MemMapKind::Mrkougar => match addr {
                0x0000..=0x3FFF => self.read_rom_byte(a, is_opcode),
                0x4000..=0x47FF => self.work_ram[a & 0x07FF],
                0x4800..=0x4FFF => self.vram[a & 0x03FF],
                0x5000..=0x50FF => self.objram[a & 0x00FF],
                0x8100..=0x810F => self.ppi0_read(((a >> 2) & 2) | ((a >> 1) & 1)),
                0x8200..=0x820F => self.ppi1_read(((a >> 2) & 2) | ((a >> 1) & 1)),
                _ => 0xFF,
            },
            MemMapKind::Newsin7 => match addr {
                0x0000..=0x3FFF | 0xA000..=0xAFFF => self.read_rom_byte(a, is_opcode),
                0x4000..=0x47FF => self.work_ram[a & 0x07FF],
                0x4800..=0x4FFF => self.vram[a & 0x03FF],
                0x5000..=0x50FF => self.objram[a & 0x00FF],
                0x8200..=0x820F | 0xC200..=0xC20F => {
                    self.ppi1_read(((a >> 2) & 2) | ((a >> 1) & 1))
                }
                0xC100..=0xC10F => self.ppi0_read(((a >> 2) & 2) | ((a >> 1) & 1)),
                _ => 0xFF,
            },
            MemMapKind::Hotshock | MemMapKind::Ad2083 => match addr {
                0x0000..=0x3FFF => self.read_rom_byte(a, is_opcode),
                0x4000..=0x47FF => self.work_ram[a & 0x07FF],
                0x4800..=0x4FFF => self.vram[a & 0x03FF],
                0x5000..=0x50FF => self.objram[a & 0x00FF],
                0x8000..=0x8003 => self.read_in_port(a & 3),
                0xA000..=0xDFFF if self.profile.mem_map == MemMapKind::Ad2083 => {
                    self.read_rom_byte(a, is_opcode)
                }
                0xE800..=0xEBFF if self.profile.mem_map == MemMapKind::Ad2083 => {
                    self.extra_ram[a - 0xE800]
                }
                _ => 0xFF,
            },
            MemMapKind::Triplep => match addr {
                0x0000..=0x3FFF | 0x5800..=0x67FF => self.read_rom_byte(a, is_opcode),
                0x4000..=0x47FF => self.work_ram[a & 0x07FF],
                0x4800..=0x4FFF => self.vram[a & 0x03FF],
                0x5000..=0x50FF => self.objram[a & 0x00FF],
                0x8100..=0x8103 => self.ppi0_read(a & 3),
                _ => 0xFF,
            },
            MemMapKind::Harem => match addr {
                0x0000..=0x1FFF | 0x8000..=0x9FFF => self.read_rom_byte(a, is_opcode),
                0x2000..=0x27FF => self.work_ram[a & 0x07FF],
                0x4000..=0x40FF => self.objram[a & 0x00FF],
                0x4100..=0x47FF => self.extra_ram[a - 0x4000],
                0x4800..=0x4FFF => self.vram[a & 0x03FF],
                0x5000 => self.harem_tbank,
                0x6100..=0x6103 => self.ppi0_read(a & 3),
                0x6200..=0x6203 => self.ppi1_read(a & 3),
                _ => 0xFF,
            },
            MemMapKind::Hustler | MemMapKind::Hustlerb | MemMapKind::Hustlerb6 => match addr {
                0x0000..=0x7FFF => {
                    if self.profile.mem_map == MemMapKind::Hustlerb6
                        && (0x4800..=0x4803).contains(&addr)
                    {
                        return match addr {
                            0x4800 => self.read_in_port(0),
                            0x4801 => self.read_in_port(1),
                            0x4803 => self.read_in_port(2),
                            _ => 0xFF,
                        };
                    }
                    self.read_rom_byte(a, is_opcode)
                }
                0x8000..=0x87FF => self.work_ram[a & 0x07FF],
                0x8800..=0x8BFF => self.vram[a & 0x03FF],
                0x9000..=0x90FF => self.objram[a & 0x00FF],
                0xC100..=0xC103 if self.profile.mem_map == MemMapKind::Hustlerb => {
                    self.ppi0_read(a & 3)
                }
                0xC200..=0xC203 if self.profile.mem_map == MemMapKind::Hustlerb => {
                    self.ppi1_read(a & 3)
                }
                0xD000..=0xD01F if self.profile.mem_map == MemMapKind::Hustler => {
                    self.ppi0_read((a >> 3) & 3)
                }
                0xE000..=0xE01F if self.profile.mem_map == MemMapKind::Hustler => {
                    self.ppi1_read((a >> 3) & 3)
                }
                _ => 0xFF,
            },
            MemMapKind::Frogger => match addr {
                0x0000..=0x3FFF => self.read_rom_byte(a, is_opcode),
                0x8000..=0x87FF => self.work_ram[a & 0x07FF],
                0xA800..=0xAFFF => self.vram[a & 0x03FF],
                0xB000..=0xB7FF => self.objram[a & 0x00FF],
                0xC000..=0xFFFF => {
                    let mut res = 0xFF;
                    if (addr & 0x2000) != 0 {
                        res &= self.ppi0_read((a >> 1) & 3);
                    }
                    if (addr & 0x1000) != 0 {
                        res &= self.ppi1_read((a >> 1) & 3);
                    }
                    res
                }
                _ => 0xFF,
            },
            MemMapKind::Hunchbks => {
                // Handled through S2650Bus; fallback here for safety
                self.read_hunchbks(addr)
            }
        }
    }

    fn read_hunchbks(&self, addr: u16) -> u8 {
        let a = addr & 0x7FFF;
        // Odd 4 KB pages 0x3000..0x3FFF, 0x5000..0x5FFF, 0x7000..0x7FFF mirror 0x1000..0x1FFF
        let eff = if (a & 0x1000) != 0 { 0x1000 | (a & 0x0FFF) } else { a };
        match eff {
            0x0000..=0x0FFF | 0x2000..=0x2FFF | 0x4000..=0x4FFF | 0x6000..=0x6FFF => {
                self.rom.get(usize::from(eff)).copied().unwrap_or(0xFF)
            }
            0x1210..=0x1213 => self.ppi1_read(usize::from(eff & 3)),
            0x1400..=0x14FF => self.objram[usize::from(eff & 0xFF)],
            0x1500..=0x1503 => self.ppi0_read(usize::from(eff & 3)),
            0x1800..=0x1BFF => self.vram[usize::from(eff & 0x03FF)],
            0x1C00..=0x1FFF => self.work_ram[usize::from(eff & 0x03FF)],
            _ => 0xFF,
        }
    }

    fn write_hunchbks(&mut self, addr: u16, value: u8) {
        let a = addr & 0x7FFF;
        let eff = if (a & 0x1000) != 0 { 0x1000 | (a & 0x0FFF) } else { a };
        match eff {
            0x1210..=0x1213 => self.ppi1_write(usize::from(eff & 3), value),
            0x1400..=0x14FF => self.objram[usize::from(eff & 0xFF)] = value,
            0x1500..=0x1503 => self.ppi0_write(usize::from(eff & 3), value),
            0x1606 => self.flip_x = (value & 1) != 0,
            0x1607 => self.flip_y = (value & 1) != 0,
            0x1800..=0x1BFF => self.vram[usize::from(eff & 0x03FF)] = value,
            0x1C00..=0x1FFF => self.work_ram[usize::from(eff & 0x03FF)] = value,
            _ => {}
        }
    }

    fn write_mem(&mut self, addr: u16, value: u8) {
        let a = usize::from(addr);
        match self.profile.mem_map {
            MemMapKind::Galaxian
            | MemMapKind::Pisces
            | MemMapKind::Gmgalax
            | MemMapKind::Victoryc
            | MemMapKind::Fourplay
            | MemMapKind::Videight
            | MemMapKind::Guttangt => match addr {
                0x4000..=0x47FF => self.work_ram[a & self.profile.ram_mask] = value,
                0x5000..=0x57FF => self.vram[a & 0x03FF] = value,
                0x5800..=0x5FFF => self.objram[a & 0x00FF] = value,
                0x6000..=0x67FF => match addr & 7 {
                    0..=2 if self.profile.mem_map == MemMapKind::Videight => {
                        let off = usize::from(addr & 7);
                        if value < 2 && self.gfxbank[4] == 3 {
                            const MAP: [u8; 8] = [8, 12, 8, 14, 8, 13, 8, 15];
                            let mask = !(1u8 << off);
                            self.gfxbank[3] = (self.gfxbank[3] & mask) | ((value & 1) << off);
                            self.gfxbank[0] = MAP[usize::from(self.gfxbank[3] & 7)];
                        } else if value < 2 && off == 2 && self.gfxbank[4] == 2 {
                            self.gfxbank[0] = value + 2;
                        } else if value < 2 && off == 2 && self.gfxbank[4] == 6 {
                            self.gfxbank[0] = value + 4;
                        }
                    }
                    2 if self.profile.mem_map == MemMapKind::Pisces => {
                        self.gfxbank[0] = value & 1;
                    }
                    0..=2 if self.profile.extend == ExtendMode::Mooncrst => {
                        self.gfxbank[usize::from(addr & 7)] = value & 1;
                    }
                    4..=7 => self.discrete.write_lfo(usize::from((addr & 7) - 4), value),
                    _ => {}
                },
                0x6800..=0x6FFF => self.discrete.write_sound_reg(usize::from(addr & 7), value),
                0x7000..=0x77FF => match addr & 7 {
                    1 => self.irq_enable = (value & 1) != 0,
                    2..=3 if self.profile.mem_map == MemMapKind::Fourplay => {
                        let off = usize::from((addr & 7) - 2);
                        let mask = 2u8.saturating_sub(off as u8);
                        self.gfxbank[4] = (self.gfxbank[4] & mask) | ((value & 1) << off);
                        self.gfxbank[0] = u8::from(self.gfxbank[4] == 3);
                        self.rom_bank = usize::from(self.gfxbank[4] & 3);
                    }
                    2..=5 if self.profile.mem_map == MemMapKind::Videight => {
                        let off = usize::from((addr & 7) - 2);
                        if off == 2 {
                            self.stars_enabled = (value & 1) != 0;
                        } else {
                            const MAP: [u8; 8] = [0, 10, 2, 8, 1, 9, 4, 11];
                            let shift = (off + 1) >> 1;
                            self.gfxbank[4] = (self.gfxbank[4] & (6u8.saturating_sub(off as u8)))
                                | ((value & 1) << shift);
                            let idx = usize::from(self.gfxbank[4] & 7);
                            self.gfxbank[0] = MAP[idx];
                            self.rom_bank = idx;
                        }
                    }
                    4 if self.profile.mem_map != MemMapKind::Victoryc => {
                        self.stars_enabled = (value & 1) != 0;
                    }
                    6 => self.flip_x = (value & 1) != 0,
                    7 => self.flip_y = (value & 1) != 0,
                    _ => {}
                },
                0x7800..=0x7FFF => {
                    if self.profile.checkmaj_mmio_sound {
                        self.sound_latch_out = value;
                        self.sound_irq_pulse = true;
                    } else {
                        self.discrete.write_pitch(value);
                    }
                }
                0x8000..=0x87FF if self.profile.mem_map == MemMapKind::Victoryc => {
                    self.extra_ram[a - 0x8000] = value;
                }
                _ => {}
            },
            MemMapKind::Bmxstunts => match addr {
                0x0000..=0x07FF => self.work_ram[a & 0x03FF] = value,
                0x1000..=0x17FF => self.vram[a & 0x03FF] = value,
                0x1800..=0x1FFF => self.objram[a & 0x00FF] = value,
                0x3000..=0x37FF => match addr & 7 {
                    1 => self.irq_enable = (value & 1) != 0,
                    6 => self.flip_x = (value & 1) != 0,
                    7 => self.flip_y = (value & 1) != 0,
                    _ => {}
                },
                _ => {}
            },
            MemMapKind::Mooncrst
            | MemMapKind::Froggermc
            | MemMapKind::Scorpnmc
            | MemMapKind::Bongo => match addr {
                0x4000..=0x47FF if self.profile.mem_map == MemMapKind::Scorpnmc => {
                    self.extra_ram[a - 0x4000] = value;
                }
                0x8000..=0x87FF => self.work_ram[a & self.profile.ram_mask] = value,
                0x9000..=0x97FF => self.vram[a & 0x03FF] = value,
                0x9800..=0x9FFF => self.objram[a & 0x00FF] = value,
                0xA000..=0xA7FF => match addr & 7 {
                    // Pisces-style boards on Moon Cresta hardware latch a whole tile bank byte
                    // where the coin lockout was (`galaxian.cpp` porter_map, skybase_map).
                    2 if self.profile.extend == ExtendMode::Pisces => self.gfxbank[0] = value,
                    0..=2 => self.gfxbank[usize::from(addr & 7)] = value & 1,
                    4..=7 => self.discrete.write_lfo(usize::from((addr & 7) - 4), value),
                    _ => {}
                },
                0xA800..=0xAFFF => {
                    if self.profile.mem_map == MemMapKind::Froggermc {
                        self.sound_latch_out = value;
                    } else {
                        self.discrete.write_sound_reg(usize::from(addr & 7), value);
                    }
                }
                0xB000..=0xB7FF if self.profile.kingball => self.kingball_write(addr & 7, value),
                0xB000..=0xB7FF => match addr & 7 {
                    0 if !self.profile.irq_at_b001 => self.irq_enable = (value & 1) != 0,
                    1 if self.profile.irq_at_b001 => self.irq_enable = (value & 1) != 0,
                    1 if self.profile.mem_map == MemMapKind::Froggermc => {
                        self.write_konami_sound_control(if (value & 1) != 0 { 0x08 } else { 0x00 });
                    }
                    4 => self.stars_enabled = (value & 1) != 0,
                    6 => self.flip_x = (value & 1) != 0,
                    7 => self.flip_y = (value & 1) != 0,
                    _ => {}
                },
                0xB800..=0xBFFF => self.discrete.write_pitch(value),
                _ => {}
            },
            MemMapKind::Ckongg | MemMapKind::Ckongmc | MemMapKind::Bagmanmc => match addr {
                0x6000..=0x6BFF => self.work_ram[a - 0x6000] = value,
                0x9000..=0x93FF => self.vram[a & 0x03FF] = value,
                0x9800..=0x9BFF => self.objram[a & 0x00FF] = value,
                0xA004..=0xA007 if self.profile.mem_map != MemMapKind::Ckongg => {
                    self.discrete.write_lfo(usize::from(addr - 0xA004), value);
                }
                0xA800..=0xA807 if self.profile.mem_map != MemMapKind::Ckongg => {
                    self.discrete.write_sound_reg(usize::from(addr - 0xA800), value);
                }
                0xB001 if self.profile.mem_map != MemMapKind::Ckongg => {
                    self.irq_enable = (value & 1) != 0;
                    if !self.irq_enable && self.profile.mem_map == MemMapKind::Bagmanmc {
                        self.irq0_pending = false;
                    }
                }
                0xB002 if self.profile.mem_map == MemMapKind::Bagmanmc => {
                    self.gfxbank[0] = value & 1;
                }
                0xB006 if self.profile.mem_map != MemMapKind::Ckongg => {
                    self.flip_x = (value & 1) != 0;
                }
                0xB007 if self.profile.mem_map != MemMapKind::Ckongg => {
                    self.flip_y = (value & 1) != 0;
                }
                0xB800 if self.profile.mem_map != MemMapKind::Ckongg => {
                    self.discrete.write_pitch(value);
                }
                0xC004..=0xC007 if self.profile.mem_map == MemMapKind::Ckongg => {
                    self.discrete.write_lfo(usize::from(addr - 0xC004), value);
                }
                0xC400..=0xC407 if self.profile.mem_map == MemMapKind::Ckongg => {
                    self.discrete.write_sound_reg(usize::from(addr - 0xC400), value);
                }
                0xC801 if self.profile.mem_map == MemMapKind::Ckongg => {
                    self.irq_enable = (value & 1) != 0;
                }
                0xC806 if self.profile.mem_map == MemMapKind::Ckongg => {
                    self.flip_x = (value & 1) != 0;
                }
                0xC807 if self.profile.mem_map == MemMapKind::Ckongg => {
                    self.flip_y = (value & 1) != 0;
                }
                0xCC00 if self.profile.mem_map == MemMapKind::Ckongg => {
                    self.discrete.write_pitch(value);
                }
                _ => {}
            },
            MemMapKind::Fantastc => match addr {
                0x8000..=0x87FF => self.work_ram[a & 0x07FF] = value,
                0x8803 => self.main_ay_addr[0] = value & 0x0F,
                0x880B => self.main_ay[0].write(self.main_ay_addr[0], value),
                0x880C => self.main_ay_addr[1] = value & 0x0F,
                0x880E => self.main_ay[1].write(self.main_ay_addr[1], value),
                0x9000..=0x97FF => self.vram[a & 0x03FF] = value,
                0x9900..=0x9BFF if self.profile.timefgtr => {
                    self.extra_ram[a - 0x9900] = value;
                }
                0x9800..=0x9FFF => self.objram[a & 0x00FF] = value,
                0xB000..=0xB7FF if (addr & 7) == 0 => self.irq_enable = (value & 1) != 0,
                _ => {}
            },
            MemMapKind::Zigzag => match addr {
                0x4000..=0x47FF => self.work_ram[a & 0x07FF] = value,
                0x4800..=0x4FFF => {
                    // Zigzag AY8910 address/data on A8..A9
                    if (addr & 0x0100) != 0 {
                        self.main_ay_addr[0] = value & 0x0F;
                    } else if (addr & 0x0200) != 0 {
                        self.main_ay[0].write(self.main_ay_addr[0], value);
                    }
                }
                0x5000..=0x57FF => self.vram[a & 0x03FF] = value,
                0x5800..=0x5FFF => self.objram[a & 0x00FF] = value,
                0x7000..=0x77FF => match addr & 7 {
                    1 => self.irq_enable = (value & 1) != 0,
                    2 => self.zigzag_swap = (value & 1) != 0,
                    4 => self.stars_enabled = (value & 1) != 0,
                    6 => self.flip_x = (value & 1) != 0,
                    7 => self.flip_y = (value & 1) != 0,
                    _ => {}
                },
                _ => {}
            },
            MemMapKind::Jumpbug => match addr {
                0x4000..=0x47FF => self.work_ram[a & 0x07FF] = value,
                0x4800..=0x4FFF => self.vram[a & 0x03FF] = value,
                0x5000..=0x57FF => self.objram[a & 0x00FF] = value,
                0x5800..=0x58FF => self.main_ay[0].write(self.main_ay_addr[0], value),
                0x5900..=0x59FF => self.main_ay_addr[0] = value & 0x0F,
                0x6000..=0x67FF => {
                    let reg = usize::from(addr & 7);
                    if (2..=6).contains(&reg) {
                        self.gfxbank[reg - 2] = value & 1;
                    }
                }
                0x7000..=0x77FF => match addr & 7 {
                    1 => self.irq_enable = (value & 1) != 0,
                    3 => self.bg_enable = (value & 1) != 0,
                    4 => self.stars_enabled = (value & 1) != 0,
                    6 => self.flip_x = (value & 1) != 0,
                    7 => self.flip_y = (value & 1) != 0,
                    _ => {}
                },
                _ => {}
            },
            MemMapKind::Mshuttle => match addr {
                0x8000..=0x83FF => self.work_ram[a & 0x03FF] = value,
                0x9000..=0x97FF => self.vram[a & 0x03FF] = value,
                0x9800..=0x9FFF => self.objram[a & 0x00FF] = value,
                0xA000 => {
                    self.irq_enable = (value & 1) != 0;
                    if !self.irq_enable {
                        self.irq0_pending = false;
                    }
                }
                0xA001 => self.stars_enabled = (value & 1) != 0,
                0xA002 => {
                    self.flip_x = (value & 1) != 0;
                    self.flip_y = (value & 1) != 0;
                }
                0xA007 => self.mshuttle_ay_cs = (value & 1) != 0,
                _ => {}
            },
            MemMapKind::Ozon1 => match addr {
                0x4000..=0x43FF => self.work_ram[a & 0x03FF] = value,
                0x4800..=0x4FFF => self.vram[a & 0x03FF] = value,
                0x5000..=0x50FF => self.objram[a & 0x00FF] = value,
                0x6801 => self.irq_enable = (value & 1) != 0,
                0x6806 => self.flip_x = (value & 1) != 0,
                0x6807 => self.flip_y = (value & 1) != 0,
                0x8100..=0x8103 => self.ppi0_write(a & 3, value),
                _ => {}
            },
            MemMapKind::TheEnd | MemMapKind::Scorpion => match addr {
                0x4000..=0x47FF => self.work_ram[a & 0x07FF] = value,
                0x4800..=0x4FFF => self.vram[a & 0x03FF] = value,
                0x5000..=0x57FF => self.objram[a & 0x00FF] = value,
                0x6800..=0x6FFF => match addr & 7 {
                    1 => self.irq_enable = (value & 1) != 0,
                    3 => self.bg_enable = (value & 1) != 0,
                    4 => self.stars_enabled = (value & 1) != 0,
                    6 => self.flip_x = (value & 1) != 0,
                    7 => self.flip_y = (value & 1) != 0,
                    _ => {}
                },
                0x8000..=0xFFFF => {
                    if (addr & 0x0100) != 0 {
                        self.ppi0_write(a & 3, value);
                    }
                    if (addr & 0x0200) != 0 {
                        self.ppi1_write(a & 3, value);
                    }
                }
                _ => {}
            },
            MemMapKind::Cavelon => match addr {
                0x4000..=0x47FF => self.work_ram[a & 0x07FF] = value,
                0x4800..=0x4FFF => self.vram[a & 0x03FF] = value,
                0x5000..=0x57FF => self.objram[a & 0x00FF] = value,
                0x6800..=0x6FFF => match addr & 7 {
                    1 => self.irq_enable = (value & 1) != 0,
                    3 => self.bg_enable = (value & 1) != 0,
                    4 => self.stars_enabled = (value & 1) != 0,
                    6 => self.flip_x = (value & 1) != 0,
                    7 => self.flip_y = (value & 1) != 0,
                    _ => {}
                },
                0x8000..=0xFFFF => {
                    self.cavelon_bank ^= 1;
                    let off = addr - 0x8000;
                    if (0x0100..=0x0103).contains(&off) {
                        self.ppi0_write(usize::from(off - 0x0100), value);
                    } else if (0x0200..=0x0203).contains(&off) {
                        self.ppi1_write(usize::from(off - 0x0200), value);
                    }
                }
                _ => {}
            },
            MemMapKind::Explorer => match addr {
                0x4000..=0x47FF => self.work_ram[a & 0x07FF] = value,
                0x4800..=0x4FFF => self.vram[a & 0x03FF] = value,
                0x5000..=0x57FF => self.objram[a & 0x00FF] = value,
                0x6800..=0x6FFF => match addr & 7 {
                    1 => self.irq_enable = (value & 1) != 0,
                    6 => self.flip_x = (value & 1) != 0,
                    7 => self.flip_y = (value & 1) != 0,
                    _ => {}
                },
                0x8000..=0x8FFF => self.sound_latch_out = value,
                0x9000..=0x9FFF => self.sound_irq_pulse = true,
                _ => {}
            },
            MemMapKind::Namenayo => match addr {
                0x4000..=0x4FFF => self.work_ram[a - 0x4000] = value,
                0xC800..=0xC8FF => self.objram[a & 0x00FF] = value,
                0xD000..=0xD3FF => self.vram[a & 0x03FF] = value,
                0xE000..=0xE01F => self.exattrram[a & 0x1F] = value,
                0xE800..=0xEFFF => match addr & 7 {
                    1 => self.irq_enable = (value & 1) != 0,
                    6 => self.flip_x = (value & 1) != 0,
                    7 => self.flip_y = (value & 1) != 0,
                    _ => {}
                },
                0xF900..=0xF903 => self.ppi0_write(a & 3, value),
                0xFA00..=0xFA03 => self.ppi1_write(a & 3, value),
                _ => {}
            },
            MemMapKind::Scobra => {
                if addr < 0x8000 {
                    return;
                }
                let m = addr & 0xBFFF;
                match m {
                    0x8000..=0x87FF => self.work_ram[usize::from(m & 0x07FF)] = value,
                    0x8800..=0x8FFF => self.vram[usize::from(m & 0x03FF)] = value,
                    0x9000..=0x97FF => self.objram[usize::from(m & 0x00FF)] = value,
                    0x9800..=0x9FFF => self.ppi0_write(usize::from(m & 3), value),
                    0xA000..=0xA7FF => self.ppi1_write(usize::from(m & 3), value),
                    0xA800..=0xAFFF => match m & 7 {
                        1 => self.irq_enable = (value & 1) != 0,
                        3 => self.bg_enable = (value & 1) != 0,
                        4 => self.stars_enabled = (value & 1) != 0,
                        6 => self.flip_x = (value & 1) != 0,
                        7 => self.flip_y = (value & 1) != 0,
                        _ => {}
                    },
                    _ => {}
                }
            }
            MemMapKind::ScobraType2 | MemMapKind::Tazmani3 => match addr {
                0x8000..=0x87FF => self.work_ram[a & 0x07FF] = value,
                0x8800..=0x88FF => self.objram[a & 0x00FF] = value,
                0x9000..=0x97FF => self.vram[a & 0x03FF] = value,
                0xA000..=0xA00F => {
                    let reg = if self.profile.mem_map == MemMapKind::ScobraType2 {
                        (a >> 2) & 3
                    } else {
                        a & 3
                    };
                    self.ppi0_write(reg, value);
                }
                0xA800..=0xA80F => {
                    let reg = if self.profile.mem_map == MemMapKind::ScobraType2 {
                        (a >> 2) & 3
                    } else {
                        a & 3
                    };
                    self.ppi1_write(reg, value);
                }
                0xB000 => {
                    if matches!(
                        self.profile.bg_mode,
                        BackgroundMode::TurtlesRgb | BackgroundMode::StratgyxProm
                    ) {
                        self.bg_rgb[1] = (value & 1) != 0;
                    } else {
                        self.stars_enabled = (value & 1) != 0;
                    }
                }
                0xB001 if self.profile.mem_map == MemMapKind::Tazmani3 => {
                    self.irq_enable = (value & 1) != 0;
                }
                0xB002 => {
                    if matches!(
                        self.profile.bg_mode,
                        BackgroundMode::TurtlesRgb | BackgroundMode::StratgyxProm
                    ) {
                        self.bg_rgb[2] = (value & 1) != 0;
                    } else {
                        self.bg_enable = (value & 1) != 0;
                    }
                }
                0xB004 if self.profile.mem_map == MemMapKind::ScobraType2 => {
                    self.irq_enable = (value & 1) != 0;
                }
                0xB00A => {
                    if self.profile.bullet_mode == ExtBulletMode::Darkplnt {
                        self.darkplnt_bullet_color = (value & 1) != 0;
                    } else if matches!(
                        self.profile.bg_mode,
                        BackgroundMode::TurtlesRgb | BackgroundMode::StratgyxProm
                    ) {
                        self.bg_rgb[0] = (value & 1) != 0;
                    }
                }
                0xB00C => self.flip_y = (value & 1) != 0,
                0xB00E => self.flip_x = (value & 1) != 0,
                _ => {}
            },
            MemMapKind::Mimonkey => match addr {
                0x8000..=0x87FF => self.work_ram[a & 0x07FF] = value,
                0x8800..=0x8FFF => self.vram[a & 0x03FF] = value,
                0x9000..=0x90FF => self.objram[a & 0x00FF] = value,
                0x9800..=0x9803 => self.ppi0_write(a & 3, value),
                0xA000..=0xA003 => self.ppi1_write(a & 3, value),
                0xA800 => self.gfxbank[0] = value & 1,
                0xA801 => {
                    self.gfxbank[1] = value & 1;
                    self.irq_enable = (value & 1) != 0;
                }
                0xA802 => self.gfxbank[2] = value & 1,
                0xA804 => self.bg_enable = (value & 1) != 0,
                0xA806 => self.flip_x = (value & 1) != 0,
                0xA807 => self.flip_y = (value & 1) != 0,
                _ => {}
            },
            MemMapKind::Mimonscr => match addr {
                0x4000..=0x47FF => self.work_ram[a & 0x07FF] = value,
                0x4800..=0x4FFF => self.vram[a & 0x03FF] = value,
                0x5000..=0x50FF => self.objram[a & 0x00FF] = value,
                0x6800 => self.gfxbank[0] = value & 1,
                0x6801 => {
                    self.gfxbank[1] = value & 1;
                    self.irq_enable = (value & 1) != 0;
                }
                0x6802 => self.gfxbank[2] = value & 1,
                0x6804 => self.bg_enable = (value & 1) != 0,
                0x6806 => self.flip_x = (value & 1) != 0,
                0x6807 => self.flip_y = (value & 1) != 0,
                0x8100..=0x8103 => self.ppi0_write(a & 3, value),
                0x8200..=0x8203 => self.ppi1_write(a & 3, value),
                _ => {}
            },
            MemMapKind::Ckongs => match addr {
                0x6000..=0x6BFF => self.work_ram[a - 0x6000] = value,
                0x7000..=0x7003 => self.ppi0_write(a & 3, value),
                0x7800..=0x7803 => self.ppi1_write(a & 3, value),
                0x9000..=0x93FF => self.vram[a & 0x03FF] = value,
                0x9800..=0x9BFF => self.objram[a & 0x00FF] = value,
                0xA801 => self.irq_enable = (value & 1) != 0,
                0xA806 => self.flip_x = (value & 1) != 0,
                0xA807 => self.flip_y = (value & 1) != 0,
                _ => {}
            },
            MemMapKind::Turtles => {
                if addr < 0x8000 {
                    return;
                }
                let m = addr & 0xBFFF;
                match m {
                    0x8000..=0x87FF => self.work_ram[usize::from(m & 0x07FF)] = value,
                    0x9000..=0x97FF => self.vram[usize::from(m & 0x03FF)] = value,
                    0x9800..=0x9FFF => self.objram[usize::from(m & 0x00FF)] = value,
                    0xA000..=0xA7FF => match (m >> 3) & 7 {
                        0 => self.bg_rgb[0] = (value & 1) != 0,
                        1 => self.irq_enable = (value & 1) != 0,
                        2 => self.flip_y = (value & 1) != 0,
                        3 => self.flip_x = (value & 1) != 0,
                        4 => self.bg_rgb[1] = (value & 1) != 0,
                        5 => self.bg_rgb[2] = (value & 1) != 0,
                        _ => {}
                    },
                    0xB000..=0xB7FF => self.ppi0_write(usize::from((m >> 4) & 3), value),
                    0xB800..=0xBFFF => self.ppi1_write(usize::from((m >> 4) & 3), value),
                    _ => {}
                }
            }
            MemMapKind::Turpinnv => match addr {
                0x4000..=0x47FF => self.work_ram[a & 0x07FF] = value,
                0x4800..=0x4FFF => self.vram[a & 0x03FF] = value,
                0x5000..=0x57FF => self.objram[a & 0x00FF] = value,
                0x6800..=0x6FFF => match addr & 7 {
                    1 => self.irq_enable = (value & 1) != 0,
                    3 => self.bg_rgb[2] = (value & 1) != 0,
                    4 => self.bg_rgb[1] = (value & 1) != 0,
                    5 => self.bg_rgb[0] = (value & 1) != 0,
                    6 => self.flip_x = (value & 1) != 0,
                    7 => self.flip_y = (value & 1) != 0,
                    _ => {}
                },
                0x8100..=0x8103 => self.ppi0_write(a & 3, value),
                0x8200..=0x8203 => self.ppi1_write(a & 3, value),
                _ => {}
            },
            MemMapKind::Amigo2 => match addr {
                0x4000 => self.sound_latch_out = value,
                0x5000 => self.write_konami_sound_control(value),
                0x8000..=0x87FF => self.work_ram[a & 0x07FF] = value,
                0x8800..=0x8BFF => self.vram[a & 0x03FF] = value,
                0x9000..=0x90FF => self.objram[a & 0x00FF] = value,
                0xA000 => self.bg_rgb[0] = (value & 1) != 0,
                0xA008 => self.irq_enable = (value & 1) != 0,
                0xA010 => self.flip_y = (value & 1) != 0,
                0xA018 => self.flip_x = (value & 1) != 0,
                0xA020 => self.bg_rgb[1] = (value & 1) != 0,
                0xA028 => self.bg_rgb[2] = (value & 1) != 0,
                _ => {}
            },
            MemMapKind::Turpins => match addr {
                0x8000..=0x87FF => self.work_ram[a & 0x07FF] = value,
                0x9000..=0x97FF => self.vram[a & 0x03FF] = value,
                0x9800..=0x98FF => self.objram[a & 0x00FF] = value,
                0xA000..=0xA003 => self.ppi0_write(a & 3, value),
                0xA801 => self.irq_enable = (value & 1) != 0,
                0xA806 => self.flip_x = (value & 1) != 0,
                0xA807 => self.flip_y = (value & 1) != 0,
                0xC000..=0xC003 => self.ppi1_write(a & 3, value),
                _ => {}
            },
            MemMapKind::Sfx | MemMapKind::Monsterz => match addr {
                0x3800..=0x3FFF if self.profile.mem_map == MemMapKind::Monsterz => {
                    self.extra_ram[a - 0x3800] = value;
                }
                0x4000..=0x47FF => self.work_ram[a & 0x07FF] = value,
                0x4800..=0x4FFF => self.vram[a & 0x03FF] = value,
                0x5000..=0x57FF => self.objram[a & 0x00FF] = value,
                0x6800..=0x6FFF => match addr & 7 {
                    0 => self.bg_rgb[0] = (value & 1) != 0,
                    1 => self.irq_enable = (value & 1) != 0,
                    3 => self.bg_rgb[2] = (value & 1) != 0,
                    4 => self.stars_enabled = (value & 1) != 0,
                    5 => self.bg_rgb[1] = (value & 1) != 0,
                    6 => self.flip_x = (value & 1) != 0,
                    7 => self.flip_y = (value & 1) != 0,
                    _ => {}
                },
                0x8000..=0xBFFF => {
                    if (addr & 0x0100) != 0 {
                        self.ppi0_write(a & 3, value);
                    }
                    if (addr & 0x0200) != 0 {
                        self.ppi1_write(a & 3, value);
                    }
                }
                _ => {}
            },
            MemMapKind::Mars | MemMapKind::Newsin7 | MemMapKind::Mrkougar => match addr {
                0x4000..=0x47FF => self.work_ram[a & 0x07FF] = value,
                0x4800..=0x4FFF => self.vram[a & 0x03FF] = value,
                0x5000..=0x50FF => self.objram[a & 0x00FF] = value,
                0x6801 => {
                    if self.profile.mem_map == MemMapKind::Mrkougar {
                        self.irq_enable = (value & 1) != 0;
                    } else {
                        self.stars_enabled = (value & 1) != 0;
                    }
                }
                0x6802 if self.profile.mem_map == MemMapKind::Mars => {
                    self.irq_enable = (value & 1) != 0;
                }
                0x6809 => self.flip_x = (value & 1) != 0,
                0x680B => self.flip_y = (value & 1) != 0,
                0x8100..=0x810F if self.profile.mem_map != MemMapKind::Newsin7 => {
                    self.ppi0_write(((a >> 2) & 2) | ((a >> 1) & 1), value);
                }
                0xC100..=0xC10F if self.profile.mem_map == MemMapKind::Newsin7 => {
                    self.ppi0_write(((a >> 2) & 2) | ((a >> 1) & 1), value);
                }
                0x8200..=0x820F | 0xC200..=0xC20F => {
                    self.ppi1_write(((a >> 2) & 2) | ((a >> 1) & 1), value);
                }
                _ => {}
            },
            MemMapKind::Hotshock | MemMapKind::Ad2083 => match addr {
                0x4000..=0x47FF => self.work_ram[a & 0x07FF] = value,
                0x4800..=0x4FFF => self.vram[a & 0x03FF] = value,
                0x5000..=0x50FF => self.objram[a & 0x00FF] = value,
                0x6004 => {
                    self.flip_x = (value & 1) != 0;
                    self.flip_y = (value & 1) != 0;
                }
                0x6006 if self.profile.mem_map == MemMapKind::Hotshock => {
                    self.gfxbank[0] = value & 1;
                }
                0x6801 => self.irq_enable = (value & 1) != 0,
                0x6803 if self.profile.mem_map == MemMapKind::Ad2083 => {
                    self.bg_rgb[2] = (value & 1) != 0;
                }
                0x6806 if self.profile.mem_map == MemMapKind::Ad2083 => {
                    self.bg_rgb[0] = (value & 1) != 0;
                }
                0x6807 if self.profile.mem_map == MemMapKind::Ad2083 => {
                    self.bg_rgb[1] = (value & 1) != 0;
                }
                0x8000 => self.sound_latch_out = value,
                0x9000 => self.sound_irq_pulse = true,
                0xE800..=0xEBFF if self.profile.mem_map == MemMapKind::Ad2083 => {
                    self.extra_ram[a - 0xE800] = value;
                }
                _ => {}
            },
            MemMapKind::Triplep => match addr {
                0x4000..=0x47FF => self.work_ram[a & 0x07FF] = value,
                0x4800..=0x4FFF => self.vram[a & 0x03FF] = value,
                0x5000..=0x50FF => self.objram[a & 0x00FF] = value,
                0x6801 => self.irq_enable = (value & 1) != 0,
                0x6804 => self.stars_enabled = (value & 1) != 0,
                0x6806 => self.flip_x = (value & 1) != 0,
                0x6807 => self.flip_y = (value & 1) != 0,
                0x8100..=0x8103 => self.ppi0_write(a & 3, value),
                _ => {}
            },
            MemMapKind::Harem => match addr {
                0x2000..=0x27FF => self.work_ram[a & 0x07FF] = value,
                0x4000..=0x40FF => self.objram[a & 0x00FF] = value,
                0x4100..=0x47FF => self.extra_ram[a - 0x4000] = value,
                0x4800..=0x4FFF => self.vram[a & 0x03FF] = value,
                0x5000 => self.harem_tbank = value,
                0x5800 => self.irq_enable = (value & 1) != 0,
                0x5801 => {
                    if (value & 1) != 0 && (self.harem_decrypt_clk & 1) == 0 {
                        self.harem_decrypt_mode = ((self.harem_decrypt_mode >> 1)
                            | ((self.harem_decrypt_bit & 1) << 3))
                            & 0x0F;
                        self.harem_decrypt_count = self.harem_decrypt_count.wrapping_add(1);
                    }
                    self.harem_decrypt_clk = value;
                    if self.harem_decrypt_count == 4 {
                        self.harem_bank = match self.harem_decrypt_mode {
                            0x09 => 1,
                            0x0A => 2,
                            _ => 0,
                        };
                        self.harem_decrypt_mode = 0;
                        self.harem_decrypt_count = 0;
                    }
                }
                0x5802 => self.harem_decrypt_bit = value,
                0x5803 => {
                    self.harem_decrypt_mode = 0;
                    self.harem_decrypt_count = 0;
                }
                0x5805 => self.gfxbank[0] = value & 1,
                0x5806 => self.flip_x = (value & 1) != 0,
                0x5807 => self.flip_y = (value & 1) != 0,
                0x6100..=0x6103 => self.ppi0_write(a & 3, value),
                0x6200..=0x6203 => self.ppi1_write(a & 3, value),
                _ => {}
            },
            MemMapKind::Hustler | MemMapKind::Hustlerb | MemMapKind::Hustlerb6 => match addr {
                0x4800 if self.profile.mem_map == MemMapKind::Hustlerb6 => {
                    self.sound_latch_out = value;
                }
                0x5000 if self.profile.mem_map == MemMapKind::Hustlerb6 => {
                    self.write_konami_sound_control(value);
                }
                0x8000..=0x87FF => self.work_ram[a & 0x07FF] = value,
                0x8800..=0x8BFF => self.vram[a & 0x03FF] = value,
                0x9000..=0x90FF => self.objram[a & 0x00FF] = value,
                0xA801 if self.profile.mem_map != MemMapKind::Hustler => {
                    self.irq_enable = (value & 1) != 0;
                }
                0xA802 if self.profile.mem_map != MemMapKind::Hustlerb => {
                    self.flip_x = (value & 1) != 0;
                }
                0xA804 if self.profile.mem_map == MemMapKind::Hustler => {
                    self.irq_enable = (value & 1) != 0;
                }
                0xA806 => self.flip_y = (value & 1) != 0,
                0xA807 if self.profile.mem_map == MemMapKind::Hustlerb => {
                    self.flip_x = (value & 1) != 0;
                }
                0xC100..=0xC103 if self.profile.mem_map == MemMapKind::Hustlerb => {
                    self.ppi0_write(a & 3, value);
                }
                0xC200..=0xC203 if self.profile.mem_map == MemMapKind::Hustlerb => {
                    self.ppi1_write(a & 3, value);
                }
                0xD000..=0xD01F if self.profile.mem_map == MemMapKind::Hustler => {
                    self.ppi0_write((a >> 3) & 3, value);
                }
                0xE000..=0xE01F if self.profile.mem_map == MemMapKind::Hustler => {
                    self.ppi1_write((a >> 3) & 3, value);
                }
                _ => {}
            },
            MemMapKind::Frogger => match addr {
                0x8000..=0x87FF => self.work_ram[a & 0x07FF] = value,
                0xA800..=0xAFFF => self.vram[a & 0x03FF] = value,
                0xB000..=0xB7FF => self.objram[a & 0x00FF] = value,
                0xB800..=0xBFFF => match addr & 0x1C {
                    0x08 => self.irq_enable = (value & 1) != 0,
                    0x0C => self.flip_y = (value & 1) != 0,
                    0x10 => self.flip_x = (value & 1) != 0,
                    _ => {}
                },
                0xC000..=0xFFFF => {
                    if (addr & 0x2000) != 0 {
                        self.ppi0_write((a >> 1) & 3, value);
                    }
                    if (addr & 0x1000) != 0 {
                        self.ppi1_write((a >> 1) & 3, value);
                    }
                }
                _ => {}
            },
            MemMapKind::Hunchbks => self.write_hunchbks(addr, value),
        }
    }
}

impl Z80Bus for MainState {
    fn fetch(&mut self, address: u16, _at: u64) -> u8 {
        self.last_code_pc = address.wrapping_add(1);
        self.read_mem(address, true)
    }

    fn read(&mut self, address: u16, _at: u64) -> u8 {
        if address < 0x4000 {
            self.last_code_pc = address.wrapping_add(1);
        }
        self.read_mem(address, false)
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        self.write_mem(address, value);
        if !self.irq_enable {
            self.nmi_line = false;
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        let p = (port & 0xFF) as u8;
        match self.profile.mem_map {
            MemMapKind::Mshuttle => {
                if (p & 0x0F) == 0x0C && !self.mshuttle_ay_cs {
                    self.main_ay[0].read(self.main_ay_addr[0])
                } else {
                    0xFF
                }
            }
            MemMapKind::Triplep => match p {
                0x01 => self.main_ay[0].read(self.main_ay_addr[0]),
                0x02 => match self.last_code_pc {
                    0x015A => 0xFF,
                    0x0886 => 0x05,
                    _ => 0x00,
                },
                0x03 => {
                    if self.last_code_pc == 0x015D {
                        0x04
                    } else {
                        0x00
                    }
                }
                _ => 0xFF,
            },
            _ if self.profile.has_mariner_prot && p == 0x01 => {
                self.main_ay[0].read(self.main_ay_addr[0])
            }
            MemMapKind::Bongo if p == 0x02 => self.main_ay[0].read(self.main_ay_addr[0]),
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        let p = (port & 0xFF) as u8;
        if self.profile.checkman_io_sound {
            self.sound_latch_out = value;
            self.sound_irq_pulse = true;
            return 0;
        }
        match self.profile.mem_map {
            MemMapKind::Mshuttle => match p & 0x0F {
                0x08 if !self.mshuttle_ay_cs => self.main_ay_addr[0] = value & 0x0F,
                0x09 if !self.mshuttle_ay_cs => self.main_ay[0].write(self.main_ay_addr[0], value),
                _ => {}
            },
            MemMapKind::Triplep | MemMapKind::Ozon1 => match p {
                0x00 => self.main_ay[0].write(self.main_ay_addr[0], value),
                0x01 => self.main_ay_addr[0] = value & 0x0F,
                _ => {}
            },
            _ if self.profile.has_mariner_prot => match p {
                0x00 => self.main_ay[0].write(self.main_ay_addr[0], value),
                0x01 => self.main_ay_addr[0] = value & 0x0F,
                _ => {}
            },
            MemMapKind::Bongo => match p {
                0x00 => self.main_ay_addr[0] = value & 0x0F,
                0x01 => self.main_ay[0].write(self.main_ay_addr[0], value),
                _ => {}
            },
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.irq0_pending
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.irq0_pending = false;
        0xFF
    }
}

impl S2650Bus for MainState {
    fn fetch(&mut self, address: u16, _at: u64) -> u8 {
        self.last_code_pc = address;
        self.read_hunchbks(address)
    }

    fn read(&mut self, address: u16, _at: u64) -> u8 {
        self.read_hunchbks(address)
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        self.write_hunchbks(address, value);
    }

    fn read_ext(&mut self, port: u8, _at: u64) -> u8 {
        // The protection answers 1 to the REDE at 0x0029 and 0x0A25 (`scramble.cpp`
        // hncholms_prot_r, which sees the address after the instruction).
        if port == 0 && self.is_hncholms && matches!(self.last_code_pc, 0x0029 | 0x0A25) {
            1
        } else {
            0
        }
    }

    fn sense(&mut self, _at: u64) -> bool {
        self.s2650_vblank
    }

    fn int(&mut self, _at: u64) -> bool {
        self.s2650_irq
    }

    fn int_vector(&mut self, _at: u64) -> u8 {
        self.s2650_irq = false;
        0x03
    }
}

/// Unified driver for extended Galaxian, Scramble, and Super Cobra boards.
pub struct GalaxianExtDriver {
    desc: &'static RomSetDesc,
    /// Three bit planes, eight pens a colour (New Sinbad 7).
    pens8: bool,
    z80: Z80Cpu,
    s2650: S2650Cpu,
    main: MainState,
    sound_board: Option<KonamiSoundBoard>,
    /// 3rd Z80 sample/protection board for Nihon `sfx` and `monsterz`.
    audio2: Option<SfxSampleBoard>,
    /// King & Balloon's speech board, and its samples for the frame.
    speech: Option<KingballSpeech>,
    speech_audio: Vec<i16>,
    tiles: Vec<[u8; 64]>,
    sprites: Vec<[u8; 256]>,
    palette: [[u8; 4]; 64],
    bg_prom: Vec<u8>,
    stars: GalaxianStarTable,
    star_origin: u32,
    star_blink: u8,
    star_blink_accum: u32,
    dial_pos: u8,
    /// The game's input ports as MAME defines them (`input_ports.tsv`).
    layout: Option<Layout>,
    fb: Framebuffer,
    /// Cropped `216 x 224` output framebuffer for SF-X / Monster Zero (`x = 24..240`).
    crop_fb: Option<Framebuffer>,
    mixer: AudioMixer,
    native_audio: Vec<i16>,
    main_ay_dc_in: f64,
    main_ay_dc_out: f64,
}

impl GalaxianExtDriver {
    /// Creates a new extended Galaxian / Scramble / Super Cobra driver instance.
    ///
    /// # Errors
    /// Returns an error if the ROM set is missing required regions.
    pub fn new(rom_set: &LoadedRomSet, _config: &DriverConfig) -> Result<Self, String> {
        let meta = find_galaxian_meta(rom_set.desc.shortname)
            .or_else(|| find_scramble_meta(rom_set.desc.shortname))
            .ok_or_else(|| {
                format!("no Wave 1 Galaxian/Scramble metadata for '{}'", rom_set.desc.shortname)
            })?;

        let profile = BoardProfile::from_meta(rom_set.desc.driver_id, meta);

        let mut main_rom = load_patched_region(rom_set, meta.patches, "maincpu");
        if main_rom.is_empty() {
            return Err(format!("'{}' is missing region 'maincpu'", rom_set.desc.shortname));
        }
        let mut sound_rom = load_patched_region(rom_set, meta.patches, "audiocpu");
        let mut gfx1 = load_patched_region(rom_set, meta.patches, "gfx1");
        let mut proms = load_patched_region(rom_set, meta.patches, "proms");
        // A colour PROM nobody has dumped (Kong's) reads as zeros, which leaves every pen black.
        // Each pen then shows its own index as BBGGGRRR, so the picture can be seen; the true
        // colours are not known (MAME marks the set as having wrong colours).
        if !proms.is_empty() && proms.iter().all(|&b| b == 0) {
            for (i, b) in proms.iter_mut().enumerate() {
                *b = i as u8;
            }
        }

        // Apply audited MAME decryption / descrambling per init tag
        let mut decrypted_opcodes: Option<Vec<u8>> = None;
        let mut harem_banks =
            ([Vec::new(), Vec::new(), Vec::new()], [Vec::new(), Vec::new(), Vec::new()]);

        match meta.init {
            "init_mooncrst" | "init_jungsub" => {
                let src = main_rom.clone();
                decrypt::decode_mooncrst(&src, &mut main_rom, 0x4000);
            }
            "init_moonqsr" => {
                let mut dec = main_rom.clone();
                decrypt::decode_mooncrst(&main_rom, &mut dec, 0x4000);
                decrypted_opcodes = Some(dec);
            }
            "init_scobrae" => decrypt::decode_scobrae(&mut main_rom),
            "init_mshuttle" => decrypted_opcodes = Some(decrypt::decode_mshuttle(&main_rom, false)),
            "init_mshuttlj" => decrypted_opcodes = Some(decrypt::decode_mshuttle(&main_rom, true)),
            "init_losttomb" => decrypt::decode_losttomb_gfx(&mut gfx1),
            "init_anteater" => decrypt::decode_anteater_gfx(&mut gfx1),
            "init_rescue" => decrypt::decode_rescue_gfx(&mut gfx1),
            "init_minefld" => decrypt::decode_minefld_gfx(&mut gfx1),
            "init_devilfsh" | "init_mars" | "init_mrkougar" | "init_newsin7a" => {
                decrypt::decode_devilfsh_addr(&mut main_rom);
            }
            "init_hotshock" => {
                if main_rom.len() > 0x2EF9 {
                    main_rom[0x2EF9] = 0xC9; // RET (matches MAME init_hotshock)
                }
            }
            "init_ad2083" => decrypt::decode_ad2083(&mut main_rom),
            "init_hustler" => decrypt::decode_hustler(&mut main_rom, &mut sound_rom),
            "init_hustlerd" => decrypt::decode_frogger_sound(&mut sound_rom, 0x0800),
            "init_billiard" => decrypt::decode_billiard(&mut main_rom, &mut sound_rom),
            "init_victoryc" => decrypt::decode_victoryc(&mut main_rom),
            "init_checkman" => decrypt::decode_checkman(&mut main_rom),
            "init_dingoe" => decrypt::decode_dingoe(&mut main_rom),
            "init_superbon" => decrypt::decode_superbon(&mut main_rom),
            "init_mimonkey" => decrypt::decode_mimonkey(&mut main_rom),
            "init_crazym" => decrypt::decode_crazym(&mut main_rom),
            "init_warofbugg" => decrypt::decode_reverse_256(&mut main_rom, 0x4000),
            "init_ladybugg2" | "init_jumpbugbc" => {
                decrypt::decode_reverse_256(&mut main_rom, 0x10000);
            }
            "init_bigkonggx" => {
                let len = main_rom.len();
                decrypt::decode_reverse_256(&mut main_rom, len);
            }
            "init_guttangts3" => decrypt::decode_reverse_256(&mut main_rom, 0x4800),
            "init_devilfshg" => decrypt::decode_devilfshg(&mut main_rom),
            "init_fantastc" => decrypt::decode_fantastc(&mut main_rom),
            "init_highroll" => decrypted_opcodes = Some(decrypt::decode_highroll(&mut main_rom)),
            "init_tazmaniet" => decrypt::decode_tazmaniet(&mut main_rom),
            "init_frogger" | "init_froggrs" => {
                decrypt::decode_frogger_sound(&mut sound_rom, 0x0800);
                decrypt::decode_frogger_gfx(&mut gfx1);
            }
            "init_froggers" => decrypt::decode_frogger_sound(&mut sound_rom, 0x0800),
            "init_froggermc" => decrypt::decode_frogger_sound(&mut sound_rom, 0x1000),
            "init_harem" => harem_banks = decrypt::decode_harem_banks(&main_rom),
            _ => {}
        }

        let pens8 = meta.machine == "newsin7";
        let (tiles, sprites) = if pens8 {
            decrypt::decode_newsin7_gfx(&gfx1)
        } else if meta.machine == "mrkougar" || meta.machine == "mrkougb" {
            decrypt::decode_mrkougar_gfx(&gfx1)
        } else {
            decode_galaxian_gfx(&gfx1)
        };
        let bg_prom = if matches!(meta.init, "init_mariner" | "init_stratgyx") {
            load_patched_region(rom_set, meta.patches, "user1")
        } else {
            Vec::new()
        };
        let palette = if meta.init == "init_darkplnt" {
            decode_darkplnt_palette(&proms)
        } else if rom_set.desc.driver_id == SCOBRA_EXT_DRIVER_ID
            || rom_set.desc.driver_id == SCRAMBLE_EXT_DRIVER_ID
            || meta.machine == "ad2083"
        {
            decode_galaxold_palette(&proms)
        } else {
            decode_extended_palette(&proms)
        };

        let speech = profile.kingball.then(|| KingballSpeech::new(sound_rom.clone()));
        let audio2 = matches!(profile.mem_map, MemMapKind::Sfx | MemMapKind::Monsterz).then(|| {
            let rom2 = load_patched_region(rom_set, meta.patches, "audio2");
            SfxSampleBoard::new(rom2, profile.mem_map == MemMapKind::Monsterz)
        });
        let sound_board = match profile.sound_mode {
            SoundMode::Konami(kind) => {
                let mut board = KonamiSoundBoard::new(kind, sound_rom);
                if rom_set.desc.driver_id == SCOBRA_EXT_DRIVER_ID {
                    let single = kind == KonamiSoundKind::FroggerSingleAy
                        || kind == KonamiSoundKind::HustlerBootlegSingleAy;
                    board.set_ay_route(if single { 0.33 } else { 0.16 });
                } else if matches!(
                    kind,
                    KonamiSoundKind::CheckmanSingleAy | KonamiSoundKind::CheckmajSingleAy
                ) {
                    board.set_ay_route(0.50);
                } else if rom_set.desc.driver_id == SCRAMBLE_EXT_DRIVER_ID {
                    // `scramble.cpp`: each AY at 0.16, Hot Shock's at 0.33, A. D. 2083's at 1.0.
                    board.set_ay_route(match kind {
                        KonamiSoundKind::HotshockDualAy => 0.33,
                        KonamiSoundKind::Ad2083DualAy => 1.0,
                        _ => 0.16,
                    });
                }
                Some(board)
            }
            _ => None,
        };

        let mut drv = Self {
            desc: rom_set.desc,
            pens8,
            z80: crate::z80::power_on(),
            s2650: S2650Cpu::new(),
            main: MainState {
                profile,
                rom: main_rom,
                decrypted_opcodes,
                work_ram: [0; 0x1000],
                vram: [0; 0x0400],
                objram: [0; 0x0100],
                exattrram: [0; 32],
                extra_ram: [0; 0x0800],
                harem_data_banks: harem_banks.0,
                harem_op_banks: harem_banks.1,
                harem_bank: 0,
                harem_decrypt_mode: 0,
                harem_decrypt_bit: 0,
                harem_decrypt_clk: 0,
                harem_decrypt_count: 0,
                harem_tbank: 0,
                cavelon_bank: 1,
                rom_bank: 0,
                zigzag_swap: false,
                gfxbank: [0; 5],
                irq_enable: false,
                irq0_pending: false,
                nmi_line: false,
                flip_x: false,
                flip_y: false,
                stars_enabled: false,
                bg_enable: false,
                bg_rgb: [false; 3],
                darkplnt_bullet_color: false,
                ppi: [Ppi8255::default(); 2],
                prot_state: 0,
                prot_result: 0,
                in0: 0,
                in1: 0,
                in2: 0,
                in3: 0,
                discrete: GalaxianDiscreteAudio::new(),
                main_ay: [Ym2149::ay38910(), Ym2149::ay38910()],
                main_ay_addr: [0; 2],
                mshuttle_ay_cs: false,
                sound_latch_out: 0,
                sound_ctrl_out: 0,
                kb_sound: 0,
                kb_speech_dip: 0,
                kb_noise: 1,
                sound_irq_pulse: false,
                sound_ctrl_changed: false,
                monsterz_shift_in: 0,
                last_code_pc: 0,
                s2650_vblank: false,
                s2650_irq: false,
                is_hncholms: meta.machine == "hncholms",
            },
            sound_board,
            audio2,
            speech,
            speech_audio: vec![0; GALAXIAN_SAMPLES_PER_FRAME],
            tiles,
            sprites,
            palette,
            bg_prom,
            stars: GalaxianStarTable::build(),
            star_origin: 0,
            star_blink: 0,
            star_blink_accum: 0,
            dial_pos: 0,
            layout: layout(rom_set.desc.shortname),
            fb: Framebuffer::new(256, 224),
            crop_fb: profile.sfx_adjust.then(|| Framebuffer::new(216, 224)),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            native_audio: Vec::with_capacity(4096),
            main_ay_dc_in: 0.0,
            main_ay_dc_out: 0.0,
        };
        drv.reset();
        Ok(drv)
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let left = p1.has(ArcadePad::LEFT) || input.axes[0][0] < -10_000;
        let right = p1.has(ArcadePad::RIGHT) || input.axes[0][0] > 10_000;
        let up = p1.has(ArcadePad::UP) || input.axes[0][1] > 10_000;
        let down = p1.has(ArcadePad::DOWN) || input.axes[0][1] < -10_000;
        // Spinner / dial update for Dark Planet / Moon War
        let dial_delta = (input.pointer.dx * 2.0) as i32
            + (i32::from(input.axes[0][0]) / 4096)
            + if right { 3 } else { 0 }
            - if left { 3 } else { 0 };
        self.dial_pos = self.dial_pos.wrapping_add(dial_delta as u8);

        let darkplnt_dial = self.main.profile.input_style == InputStyle::DarkplntDial;
        if let (Some(l), false) = (&self.layout, darkplnt_dial) {
            let held = |tok: &str| match tok {
                "P1_JOYSTICK_UP" | "P1_JOYSTICKLEFT_UP" => up,
                "P1_JOYSTICK_DOWN" | "P1_JOYSTICKLEFT_DOWN" => down,
                "P1_JOYSTICK_LEFT" | "P1_JOYSTICKLEFT_LEFT" => left,
                "P1_JOYSTICK_RIGHT" | "P1_JOYSTICKLEFT_RIGHT" => right,
                "P1_BUTTON1" => p1.has(ArcadePad::BTN1),
                "P1_BUTTON2" => p1.has(ArcadePad::BTN2),
                "P1_BUTTON3" => p1.has(ArcadePad::BTN3),
                "P2_JOYSTICK_UP" => p2.has(ArcadePad::UP),
                "P2_JOYSTICK_DOWN" => p2.has(ArcadePad::DOWN),
                "P2_JOYSTICK_LEFT" => p2.has(ArcadePad::LEFT),
                "P2_JOYSTICK_RIGHT" => p2.has(ArcadePad::RIGHT),
                "P2_BUTTON1" => p2.has(ArcadePad::BTN1),
                "P2_BUTTON2" => p2.has(ArcadePad::BTN2),
                "START1" => p1.has(ArcadePad::START),
                "START2" => p2.has(ArcadePad::START),
                "COIN1" => p1.has(ArcadePad::COIN),
                "COIN2" => p2.has(ArcadePad::COIN),
                "SERVICE" | "SERVICE1" => p1.has(ArcadePad::SERVICE) || input.service_active,
                _ => false,
            };
            let mut ports = l.idle;
            for (port, mask, active_low, tok) in &l.fields {
                if held(tok) {
                    if *active_low {
                        ports[*port] &= !mask;
                    } else {
                        ports[*port] |= mask;
                    }
                }
            }
            if self.main.profile.input_style == InputStyle::MoonwarDial && dial_delta != 0 {
                let dir = if dial_delta < 0 { 0x00u8 } else { 0x10u8 };
                let cnt = (self.dial_pos & 0x0F) | dir;
                ports[0] = (ports[0] & 0xE0) | cnt;
            }
            self.main.in0 = ports[0];
            self.main.in1 = ports[1];
            self.main.in2 = ports[2];
            self.main.in3 = ports[3];
            return;
        }

        match self.main.profile.input_style {
            InputStyle::GalaxianActiveHigh
            | InputStyle::PiscesActiveHigh
            | InputStyle::MooncrstActiveHigh => {
                let mut in0 = 0u8;
                if self.main.profile.input_style == InputStyle::PiscesActiveHigh {
                    if p1.has(ArcadePad::COIN) {
                        in0 |= 0x02;
                    }
                    if p2.has(ArcadePad::COIN) {
                        in0 |= 0x01;
                    }
                } else {
                    if p1.has(ArcadePad::COIN) {
                        in0 |= 0x01;
                    }
                    if p2.has(ArcadePad::COIN) {
                        in0 |= 0x02;
                    }
                }
                if left {
                    in0 |= 0x04;
                }
                if right {
                    in0 |= 0x08;
                }
                if p1.has(ArcadePad::BTN1) {
                    in0 |= 0x10;
                }
                if up {
                    in0 |= 0x80;
                }
                if down {
                    in0 |= 0x40;
                }

                let mut in1 = if self.main.profile.input_style == InputStyle::MooncrstActiveHigh {
                    0x80 // English language default on Moon Cresta
                } else {
                    0x00
                };
                if p1.has(ArcadePad::START) {
                    in1 |= 0x01;
                }
                if p2.has(ArcadePad::START) {
                    in1 |= 0x02;
                }
                if p2.has(ArcadePad::LEFT) {
                    in1 |= 0x04;
                }
                if p2.has(ArcadePad::RIGHT) {
                    in1 |= 0x08;
                }
                if p2.has(ArcadePad::BTN1) {
                    in1 |= 0x10;
                }

                self.main.in0 = in0;
                self.main.in1 = in1;
                self.main.in2 = 0x00;
                self.main.in3 = 0x00;
            }
            InputStyle::JumpbugActiveHigh => {
                let mut in0 = 0u8;
                if p1.has(ArcadePad::COIN) {
                    in0 |= 0x01;
                }
                if p2.has(ArcadePad::UP) {
                    in0 |= 0x02;
                }
                if left {
                    in0 |= 0x04;
                }
                if right {
                    in0 |= 0x08;
                }
                if p1.has(ArcadePad::BTN1) {
                    in0 |= 0x10;
                }
                if down {
                    in0 |= 0x40;
                }
                if up {
                    in0 |= 0x80;
                }

                let mut in1 = 0u8;
                if p1.has(ArcadePad::START) {
                    in1 |= 0x01;
                }
                if p2.has(ArcadePad::START) {
                    in1 |= 0x02;
                }
                if p2.has(ArcadePad::LEFT) {
                    in1 |= 0x04;
                }
                if p2.has(ArcadePad::RIGHT) {
                    in1 |= 0x08;
                }
                if p2.has(ArcadePad::BTN1) {
                    in1 |= 0x10;
                }
                if p2.has(ArcadePad::COIN) {
                    in1 |= 0x20;
                }

                self.main.in0 = in0;
                self.main.in1 = in1;
                self.main.in2 = 0x01; // 3 lives, 1C_1C
                self.main.in3 = 0x00;
            }
            InputStyle::MshuttleMixed => {
                let mut in0 = 0x03u8; // COIN1/COIN2 active LOW
                if p1.has(ArcadePad::COIN) {
                    in0 &= !0x01;
                }
                if p2.has(ArcadePad::COIN) {
                    in0 &= !0x02;
                }
                if up {
                    in0 |= 0x04;
                }
                if down {
                    in0 |= 0x08;
                }
                if p1.has(ArcadePad::BTN1) {
                    in0 |= 0x10;
                }
                if right {
                    in0 |= 0x20;
                }

                let mut in1 = 0x80u8; // Upright
                if p1.has(ArcadePad::START) {
                    in1 |= 0x01;
                }
                if p2.has(ArcadePad::START) {
                    in1 |= 0x02;
                }
                if p2.has(ArcadePad::UP) {
                    in1 |= 0x04;
                }
                if p2.has(ArcadePad::DOWN) {
                    in1 |= 0x08;
                }
                if p2.has(ArcadePad::BTN1) {
                    in1 |= 0x10;
                }
                if p2.has(ArcadePad::RIGHT) {
                    in1 |= 0x20;
                }
                if p1.has(ArcadePad::SERVICE) || input.service_active {
                    in1 |= 0x40;
                }

                self.main.in0 = in0;
                self.main.in1 = in1;
                self.main.in2 = 0x00;
                self.main.in3 = 0x00;
            }
            InputStyle::KonamiActiveLow
            | InputStyle::AmidarActiveLow
            | InputStyle::ScobraActiveLow
            | InputStyle::TurtlesActiveLow
            | InputStyle::DarkplntDial
            | InputStyle::MoonwarDial => {
                let mut in0 = 0xFFu8;
                if p2.has(ArcadePad::UP) {
                    in0 &= !0x01;
                }
                if p1.has(ArcadePad::BTN2) {
                    in0 &= !0x02;
                }
                if p1.has(ArcadePad::SERVICE) || input.service_active {
                    in0 &= !0x04;
                }
                if p1.has(ArcadePad::BTN1) {
                    in0 &= !0x08;
                }
                if right {
                    in0 &= !0x10;
                }
                if left {
                    in0 &= !0x20;
                }
                if p2.has(ArcadePad::COIN) {
                    in0 &= !0x40;
                }
                if p1.has(ArcadePad::COIN) {
                    in0 &= !0x80;
                }

                // Active-low P1/P2 inputs in upper 6 bits; game-specific DIPs in bits 0..1
                let dip_in1 = match self.main.profile.input_style {
                    InputStyle::AmidarActiveLow => 0x03, // 3 lives
                    InputStyle::ScobraActiveLow | InputStyle::TurtlesActiveLow => 0x01,
                    _ => 0x00,
                };
                let mut in1 = 0xFC | dip_in1;
                if p2.has(ArcadePad::BTN2) {
                    in1 &= !0x04;
                }
                if p2.has(ArcadePad::BTN1) {
                    in1 &= !0x08;
                }
                if p2.has(ArcadePad::RIGHT) {
                    in1 &= !0x10;
                }
                if p2.has(ArcadePad::LEFT) {
                    in1 &= !0x20;
                }
                if p2.has(ArcadePad::START) {
                    in1 &= !0x40;
                }
                if p1.has(ArcadePad::START) {
                    in1 &= !0x80;
                }

                // Dark Planet encodes 6-bit Gray-code dial in IN1 bits 0..5 if needed
                if self.main.profile.input_style == InputStyle::DarkplntDial {
                    const REMAP: [u8; 64] = [
                        0x03, 0x02, 0x00, 0x01, 0x21, 0x20, 0x22, 0x23, 0x33, 0x32, 0x30, 0x31,
                        0x11, 0x10, 0x12, 0x13, 0x17, 0x16, 0x14, 0x15, 0x35, 0x34, 0x36, 0x37,
                        0x3F, 0x3E, 0x3C, 0x3D, 0x1D, 0x1C, 0x1E, 0x1F, 0x1B, 0x1A, 0x18, 0x19,
                        0x39, 0x38, 0x3A, 0x3B, 0x2B, 0x2A, 0x28, 0x29, 0x09, 0x08, 0x0A, 0x0B,
                        0x0F, 0x0E, 0x0C, 0x0D, 0x2D, 0x2C, 0x2E, 0x2F, 0x27, 0x26, 0x24, 0x25,
                        0x05, 0x04, 0x06, 0x07,
                    ];
                    let dial = REMAP[usize::from(self.dial_pos >> 2)];
                    in1 = (in1 & 0xC0) | (dial & 0x3F);
                }

                let dip_in2 = match self.main.profile.input_style {
                    InputStyle::ScobraActiveLow => 0x02, // 1C_1C, Upright
                    _ => 0x00,                           // 1C_1C, Upright, Demo Sounds ON
                };
                let mut in2 = 0xF1 | dip_in2;
                if p2.has(ArcadePad::DOWN) {
                    in2 &= !0x01;
                }
                if up {
                    in2 &= !0x10;
                }
                if down {
                    in2 &= !0x40;
                }

                let in3 = match self.main.profile.input_style {
                    InputStyle::AmidarActiveLow => 0xFF, // 1C_1C Coin A & Coin B (0x00 disables coins!)
                    _ => 0x00,
                };

                self.main.in0 = in0;
                self.main.in1 = in1;
                self.main.in2 = in2;
                self.main.in3 = in3;
            }
        }
    }

    fn render_frame(&mut self) {
        let params = VideoRenderParams {
            vram: &self.main.vram,
            objram: &self.main.objram,
            tiles: &self.tiles,
            sprites: &self.sprites,
            palette: &self.palette,
            stars: &self.stars,
            extend: self.main.profile.extend,
            bg_mode: self.main.profile.bg_mode,
            bullet_mode: self.main.profile.bullet_mode,
            gfxbank: self.main.gfxbank,
            flip_x: self.main.flip_x,
            flip_y: self.main.flip_y,
            stars_enabled: self.main.stars_enabled,
            star_origin: self.star_origin,
            star_blink: self.star_blink,
            bg_enable: self.main.bg_enable,
            bg_rgb: self.main.bg_rgb,
            darkplnt_bullet_color: self.main.darkplnt_bullet_color,
            exattrram: &self.main.exattrram,
            harem_tbank: self.main.harem_tbank,
            frogger_adjust: self.main.profile.frogger_adjust,
            sfx_adjust: self.main.profile.sfx_adjust,
            pens8: self.pens8,
            bg_prom: &self.bg_prom,
            extra_objram: if self.main.profile.timefgtr {
                &self.main.extra_ram[..0x300]
            } else {
                &[]
            },
        };
        render_extended_galaxian_frame(&mut self.fb, &params);
        if let Some(crop) = &mut self.crop_fb {
            let src = self.fb.rgba();
            let dst = crop.rgba_mut();
            for y in 0..224usize {
                let src_off = (y * 256 + 24) * 4;
                let dst_off = y * 216 * 4;
                dst[dst_off..dst_off + 216 * 4].copy_from_slice(&src[src_off..src_off + 216 * 4]);
            }
        }
    }
}

impl ArcadeDriver for GalaxianExtDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        if self.main.profile.is_s2650 {
            "Scramble S2650 Sub-Board (Signetics 2650 + Z80 + 2x AY-3-8910)".to_string()
        } else {
            match self.main.profile.sound_mode {
                SoundMode::GalaxianDiscrete => {
                    "Namco Galaxian Extended (Z80 @ 3.072 MHz, Discrete Analog Audio)".to_string()
                }
                SoundMode::Konami(_) => {
                    "Konami Scramble / Super Cobra Extended (2x Z80, AY-3-8910)".to_string()
                }
                SoundMode::MainAy => "Galaxian Extended (Z80 @ 3.072 MHz, AY-3-8910)".to_string(),
            }
        }
    }

    fn reset(&mut self) {
        self.z80 = crate::z80::power_on();
        self.s2650 = S2650Cpu::new();
        self.main.work_ram.fill(0);
        self.main.vram.fill(0);
        self.main.objram.fill(0);
        self.main.exattrram.fill(0);
        self.main.extra_ram.fill(0);
        self.main.harem_bank = 0;
        self.main.harem_decrypt_mode = 0;
        self.main.harem_decrypt_bit = 0;
        self.main.harem_decrypt_clk = 0;
        self.main.harem_decrypt_count = 0;
        self.main.harem_tbank = 0;
        self.main.cavelon_bank = 1;
        self.main.rom_bank = 0;
        self.main.zigzag_swap = false;
        self.main.gfxbank = [0; 5];
        self.main.irq_enable = false;
        self.main.nmi_line = false;
        self.main.flip_x = false;
        self.main.flip_y = false;
        self.main.stars_enabled = false;
        self.main.bg_enable = false;
        self.main.bg_rgb = [false; 3];
        self.main.darkplnt_bullet_color = false;
        self.main.ppi[0].reset();
        self.main.ppi[1].reset();
        self.main.prot_state = 0;
        self.main.prot_result = 0;
        self.main.discrete.reset();
        self.main.main_ay[0] = Ym2149::ay38910();
        self.main.main_ay[1] = Ym2149::ay38910();
        self.main.main_ay_addr = [0; 2];
        self.main.mshuttle_ay_cs = false;
        self.main.sound_latch_out = 0;
        self.main.sound_ctrl_out = 0;
        self.main.sound_irq_pulse = false;
        self.main.sound_ctrl_changed = false;
        self.main.monsterz_shift_in = 0;
        self.main.last_code_pc = 0;
        self.main.s2650_vblank = false;
        self.main.s2650_irq = false;
        if let Some(sp) = &mut self.speech {
            sp.reset();
        }
        self.main.kb_sound = 0;
        self.main.kb_speech_dip = 0;
        if let Some(sb) = &mut self.sound_board {
            sb.reset();
        }
        if let Some(a2) = &mut self.audio2 {
            a2.reset();
        }
        self.star_origin = 0;
        self.star_blink = 0;
        self.star_blink_accum = 0;
        self.dial_pos = 0;
        self.main_ay_dc_in = 0.0;
        self.main_ay_dc_out = 0.0;
        self.mixer.reset();
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);

        let slices: u64 = if self.audio2.is_some() { 256 } else { 64 };
        let native_per_frame = (KONAMI_AY_NATIVE_RATE_HZ / 60.606_061).round() as usize; // 3691
        let ay_base = native_per_frame / (slices as usize);
        let ay_rem = native_per_frame % (slices as usize);
        let snd_base = KONAMI_SOUND_CYCLES_PER_FRAME / slices;
        let snd_rem = KONAMI_SOUND_CYCLES_PER_FRAME % slices;

        self.native_audio.clear();
        self.speech_audio.fill(0);

        if self.main.profile.is_s2650 {
            // Hunchback Olympic's 2650 runs at a quarter of Hunchback's clock (`scramble.cpp`
            // hncholms: 18432000/6/2/2).
            let div = if self.main.is_hncholms { 4 } else { 1 };
            let start = self.s2650.cycles();
            let vblank_at = start + S2650_VBLANK_CYCLES / div;
            let mut vblank_fired = false;

            for slice in 0..slices {
                let target = start + S2650_CYCLES_PER_FRAME / div * (slice + 1) / slices;
                if !vblank_fired && target >= vblank_at {
                    self.s2650.run(&mut self.main, vblank_at);
                    self.main.s2650_vblank = true;
                    self.main.s2650_irq = true;
                    vblank_fired = true;
                }
                self.s2650.run(&mut self.main, target);

                if let Some(sb) = &mut self.sound_board {
                    sb.bus.soundlatch = self.main.sound_latch_out;
                    if self.main.sound_irq_pulse {
                        sb.bus.trigger_irq();
                        self.main.sound_irq_pulse = false;
                    }
                    let snd_cyc = snd_base + u64::from(slice < snd_rem);
                    let ticks = ay_base + usize::from((slice as usize) < ay_rem);
                    sb.step_slice(snd_cyc, ticks, &mut self.native_audio);
                }
            }
            self.main.s2650_vblank = false;
        } else {
            let (start, end) = crate::frame::bounds(self.z80.cycles(), GALAXIAN_CYCLES_PER_FRAME);
            // New Sinbad 7 takes an unconditional IRQ every VBLANK (`scramble.cpp` newsin7);
            // Bagman MC and Moon Shuttle use INT gated by `irq_enable` (`galaxian.cpp` set_irq_line(0)).
            if start >= 0 && self.main.profile.mem_map == MemMapKind::Newsin7 {
                self.main.irq0_pending = true;
            } else if start >= 0
                && matches!(self.main.profile.mem_map, MemMapKind::Bagmanmc | MemMapKind::Mshuttle)
            {
                if self.main.irq_enable {
                    self.main.irq0_pending = true;
                }
            } else if start >= 0 && self.main.irq_enable && !self.main.nmi_line {
                self.main.nmi_line = true;
                self.z80.nmi();
            }

            for slice in 0..slices {
                let target = if slice + 1 == slices {
                    end
                } else {
                    crate::frame::at(start, GALAXIAN_CYCLES_PER_FRAME * (slice + 1) / slices)
                };
                crate::trace::run_z80(&mut self.z80, &mut self.main, target);

                let ticks = ay_base + usize::from((slice as usize) < ay_rem);
                match self.main.profile.sound_mode {
                    SoundMode::Konami(_) => {
                        if let Some(sb) = &mut self.sound_board {
                            sb.bus.soundlatch = self.main.sound_latch_out;
                            let pulse = std::mem::take(&mut self.main.sound_irq_pulse);
                            match sb.bus.kind {
                                // Checkman: a command pulses the sound CPU's NMI, and VBLANK
                                // holds its IRQ (`galaxian.cpp` checkman_sound_command_w,
                                // checkman).
                                KonamiSoundKind::CheckmanSingleAy => {
                                    sb.bus.nmi_pending |= pulse;
                                    if slice == 0 && start >= 0 {
                                        sb.bus.trigger_irq();
                                    }
                                }
                                // Checkmaj and Dingo: the same command NMI, the latch read through
                                // the AY's port A, and an IRQ every 8 lines (checkmaj_irq0_gen).
                                KonamiSoundKind::CheckmajSingleAy => {
                                    sb.bus.nmi_pending |= pulse;
                                    let lines = |s: u64| s * 264 / slices;
                                    if (lines(slice)..lines(slice + 1)).any(|l| l % 8 == 0) {
                                        sb.bus.trigger_irq();
                                    }
                                }
                                _ if pulse => sb.bus.trigger_irq(),
                                _ => {}
                            }
                            let snd_cyc = snd_base + u64::from(slice < snd_rem);
                            let out_start = self.native_audio.len();
                            sb.step_slice(snd_cyc, ticks, &mut self.native_audio);
                            self.main.monsterz_shift_in = sb.bus.monsterz_shift;
                            if std::mem::take(&mut sb.bus.monsterz_main_irq_pulse) {
                                self.main.irq0_pending = true;
                            }
                            if let Some(a2) = &mut self.audio2 {
                                a2.bus.soundlatch2 = sb.bus.soundlatch2;
                                if std::mem::take(&mut sb.bus.audio2_irq_pulse) {
                                    a2.bus.irq_pending = true;
                                }
                                a2.step_slice(snd_cyc, &mut self.native_audio[out_start..]);
                                sb.bus.monsterz_shift2 = a2.bus.monsterz_shift2;
                                if std::mem::take(&mut a2.bus.audiocpu_irq_pulse) {
                                    sb.bus.trigger_irq();
                                }
                            }
                        }
                    }
                    SoundMode::MainAy => {
                        let two_ay = self.main.profile.mem_map == MemMapKind::Fantastc;
                        // *Triple Punch* and *Mariner* have it at 1.0, the others at 0.5.
                        let route =
                            if self.desc.driver_id == SCRAMBLE_EXT_DRIVER_ID { 1.0 } else { 0.50 };
                        for _ in 0..ticks {
                            self.main.main_ay[0].clock_many(8);
                            let x = if two_ay {
                                self.main.main_ay[1].clock_many(8);
                                (f64::from(self.main.main_ay[0].output())
                                    + f64::from(self.main.main_ay[1].output()))
                                    * 0.25
                                    * SSG
                            } else {
                                f64::from(self.main.main_ay[0].output()) * route * SSG
                            };
                            let y = x - self.main_ay_dc_in + 0.9992 * self.main_ay_dc_out;
                            self.main_ay_dc_in = x;
                            self.main_ay_dc_out = y;
                            self.native_audio.push(half(y as i32));
                        }
                    }
                    SoundMode::GalaxianDiscrete => {}
                }
                if let Some(sp) = &mut self.speech {
                    sp.bus.latch = self.main.sound_latch_out;
                    let n = GALAXIAN_SAMPLES_PER_FRAME as u64;
                    let (a, b) =
                        ((n * slice / slices) as usize, (n * (slice + 1) / slices) as usize);
                    let cyc = KINGBALL_SPEECH_CYCLES_PER_FRAME * (slice + 1) / slices
                        - KINGBALL_SPEECH_CYCLES_PER_FRAME * slice / slices;
                    sp.step_slice(cyc, &mut self.speech_audio[a..b]);
                }
            }
        }

        // Advance starfield origin & Scramble 555 blink timer (~1.1 Hz)
        if self.main.flip_x {
            self.star_origin = (self.star_origin + 1) % STAR_RNG_PERIOD;
        } else {
            self.star_origin = (self.star_origin + STAR_RNG_PERIOD - 1) % STAR_RNG_PERIOD;
        }
        self.star_blink_accum += 1;
        if self.star_blink_accum >= 54 {
            self.star_blink_accum = 0;
            self.star_blink = self.star_blink.wrapping_add(1) & 3;
        }

        if render_video {
            self.render_frame();
        }

        if render_audio {
            self.mixer.begin_frame(GALAXIAN_SAMPLES_PER_FRAME);
            match self.main.profile.sound_mode {
                SoundMode::GalaxianDiscrete => {
                    self.native_audio.resize(GALAXIAN_SAMPLES_PER_FRAME, 0);
                    self.main.discrete.render_mono(&mut self.native_audio);
                    if self.speech.is_some() {
                        for (d, s) in self.native_audio.iter_mut().zip(&self.speech_audio) {
                            *d = d.saturating_add(*s);
                        }
                    }
                    self.mixer.mix_mono(&self.native_audio, 256);
                }
                SoundMode::Konami(_) | SoundMode::MainAy => {
                    self.mixer.mix_resampled_mono(&self.native_audio, DOUBLE);
                }
            }
            let _ = self.mixer.finish_frame(false);
        } else {
            self.mixer.begin_frame(0);
            let _ = self.mixer.finish_frame(false);
        }
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        let fb = self.crop_fb.as_ref().unwrap_or(&self.fb);
        VideoFrame { width: fb.width(), height: fb.height(), rgba: fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn state(&mut self, io: &mut StateIo) {
        Stateful::state(self, io);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        // As much of the buffer as the board's map reaches (`read_mem`).
        let len = match self.main.profile.mem_map {
            _ if self.main.profile.ram_mask == 0x3FF => 0x400,
            MemMapKind::Bmxstunts | MemMapKind::Mshuttle | MemMapKind::Ozon1 => 0x400,
            MemMapKind::Ckongg
            | MemMapKind::Ckongmc
            | MemMapKind::Bagmanmc
            | MemMapKind::Ckongs => 0xC00,
            MemMapKind::Namenayo => 0x1000,
            _ => 0x800,
        };
        Some(&mut self.main.work_ram[..len])
    }
}

impl Stateful for GalaxianExtDriver {
    fn state(&mut self, io: &mut StateIo) {
        self.z80.state(io);
        self.s2650.state(io);
        self.main.work_ram.state(io);
        self.main.vram.state(io);
        self.main.objram.state(io);
        self.main.exattrram.state(io);
        self.main.extra_ram.state(io);
        let mut harem_bank = self.main.harem_bank as u8;
        harem_bank.state(io);
        self.main.harem_bank = usize::from(harem_bank % 3);
        self.main.harem_decrypt_mode.state(io);
        self.main.harem_decrypt_bit.state(io);
        self.main.harem_decrypt_clk.state(io);
        self.main.harem_decrypt_count.state(io);
        self.main.harem_tbank.state(io);
        let mut cav = self.main.cavelon_bank as u8;
        cav.state(io);
        self.main.cavelon_bank = usize::from(cav & 1);
        let mut rb = self.main.rom_bank as u8;
        rb.state(io);
        self.main.rom_bank = usize::from(rb);
        self.main.zigzag_swap.state(io);
        self.main.gfxbank.state(io);
        self.main.irq_enable.state(io);
        self.main.flip_x.state(io);
        self.main.flip_y.state(io);
        self.main.stars_enabled.state(io);
        self.main.bg_enable.state(io);
        self.main.bg_rgb.state(io);
        self.main.darkplnt_bullet_color.state(io);
        self.main.ppi[0].state(io);
        self.main.ppi[1].state(io);
        self.main.prot_state.state(io);
        self.main.prot_result.state(io);
        self.main.discrete.state(io);
        self.main.main_ay[0].state(io);
        self.main.main_ay[1].state(io);
        self.main.main_ay_addr.state(io);
        self.main.mshuttle_ay_cs.state(io);
        self.main.sound_latch_out.state(io);
        self.main.sound_ctrl_out.state(io);
        self.main.sound_irq_pulse.state(io);
        self.main.sound_ctrl_changed.state(io);
        self.main.monsterz_shift_in.state(io);
        self.main.last_code_pc.state(io);
        self.main.s2650_vblank.state(io);
        self.main.s2650_irq.state(io);
        if let Some(sb) = &mut self.sound_board {
            sb.state(io);
        }
        self.star_origin.state(io);
        self.star_blink.state(io);
        self.star_blink_accum.state(io);
        self.dial_pos.state(io);
        state_f64(&mut self.main_ay_dc_in, io);
        state_f64(&mut self.main_ay_dc_out, io);
        self.mixer.state(io);
        // Added later: a state saved before ends here, and the IRQ stays clear.
        if io.has_more() {
            self.main.irq0_pending.state(io);
        }
        if let Some(sp) = &mut self.speech
            && io.has_more()
        {
            sp.state(io);
            self.main.kb_sound.state(io);
            self.main.kb_speech_dip.state(io);
            self.main.kb_noise.state(io);
        }
        if io.has_more() {
            self.main.nmi_line.state(io);
        }
        if let Some(a2) = &mut self.audio2
            && io.has_more()
        {
            a2.state(io);
        }
        if io.loading() {
            self.render_frame();
        }
    }
}

/// Factory constructor for the extended Galaxian / Scramble / Super Cobra board families.
///
/// # Errors
/// Returns an error if the ROM set cannot be instantiated.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(GalaxianExtDriver::new(rom_set, config)?))
}

/// A game's input ports IN0-IN3 as MAME defines them: their values with nothing pressed, and
/// each input as (port, bit mask, active low, MAME's token).
struct Layout {
    idle: [u8; 4],
    fields: Vec<(usize, u8, bool, String)>,
}

/// `game`'s layout from `input_ports.tsv`.
fn layout(game: &str) -> Option<Layout> {
    include_str!("input_ports.tsv").lines().filter(|l| !l.starts_with('#')).find_map(|l| {
        let mut f = l.split('\t');
        if f.next()? != game {
            return None;
        }
        let mut idle = [0u8; 4];
        for v in &mut idle {
            *v = u8::from_str_radix(f.next()?, 16).unwrap_or(0);
        }
        let fields = f
            .next()
            .unwrap_or("")
            .split(' ')
            .filter_map(|x| {
                let mut p = x.split('/');
                let port =
                    p.next()?.strip_prefix("IN")?.parse::<usize>().ok().filter(|&n| n < 4)?;
                let mask = u8::from_str_radix(p.next()?, 16).ok()?;
                let def = u8::from_str_radix(p.next()?, 16).ok()?;
                Some((port, mask, def & mask != 0, p.next()?.to_string()))
            })
            .collect::<Vec<_>>();
        // A board whose inputs sit on other ports (Ghostmuncher's game select) keeps its own code.
        fields.iter().any(|f| f.3 == "COIN1").then_some(Layout { idle, fields })
    })
}
