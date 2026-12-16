//! Extended Williams 1st-Generation and 2nd-Generation arcade board driver.
//!
//! Supports all remaining sets in audited MAME `mame0289`
//! `src/mame/williams/williams.cpp`, `williams_m.cpp`, `williams_v.cpp`,
//! `williamsblitter.cpp`, and `src/mame/shared/s11c_bg.cpp` (`BSD-3-Clause`):
//! - Sinistar (upright & cockpit + clones): SC1 blitter with `$7400` clip
//!   window, `$D000..=$DFFF` SRAM, 49-way optical stick, HC55516 CVSD speech,
//!   and dual-board cockpit sound.
//! - Blaster (+ location test & conversion kit): SC2 blitter with `$9700` clip
//!   window and `blaster.col` PROM color remapping, 16-bank `$0000..=$3FFF`
//!   ROM, per-scanline color 0 latch and erase-behind, 49-way stick, and stereo
//!   dual 6808 sound boards.
//! - Splat!: SC2 blitter and CB2-muxed 2-player twin-stick controls.
//! - PlayBall!: SC1 blitter, 292x232 `ROT270` video, HC55516 CVSD speech.
//! - Defender-derived boards: Mayday (+ protection), Colony 7 (`ROT270`),
//!   Jin (`316x240`, `ROT90`), Next Century (3.12 MHz sound XTAL), Jeutel
//!   bit-swapped bootlegs (`defndjeu`, `tornado1`, `tornado2`), `defenderom`.
//! - Standard 1st-Gen boards: Conquest (`ROT270` dial), Robotron R3, Speed Ball
//!   (trackballs + extra PIA3), Alien Arena, Lotto Fun (ticket dispenser).
//! - Williams 2nd-Gen boards: Mystic Marathon, Turkey Shoot (light gun),
//!   Inferno (twin-stick), and Joust 2 (with S11 OBG YM2151 + HC55516 board).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m6809::{Bus as Bus6809, Cpu as Cpu6809};
use forge_state::{StateIo, Stateful};

use crate::classic_ext::wave1::williams_ext::blitter::{BlitterBus, WilliamsBlitter};
use crate::classic_ext::wave1::williams_ext::pia::{ExtPia6821, PiaEvent};
use crate::classic_ext::wave1::williams_ext::sound::{
    S11_OBG_CPU_CLOCK_HZ, S11ObgSoundBoard, SOUND_CLOCK_GEN2_HZ, SOUND_CLOCK_NEXTCENT_HZ,
    SOUND_CLOCK_STANDARD_HZ, SoundBoardConfig, SoundMapKind, WilliamsExtSoundBoard,
};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Main MC6809E clock frequency in Hz (`12_000_000 / 3 / 4`).
const MAIN_CLOCK_HZ: u64 = 1_000_000;
/// Exact 6809 E-cycles per scanline (`512 / 8 = 64`).
const CYCLES_PER_SCANLINE: u32 = 64;
/// VRAM / Work RAM size (48 KiB at `$0000..=$BFFF`).
const VRAM_SIZE: usize = 0xC000;
/// Extra `$D000..=$DFFF` SRAM size (Sinistar, Mystic Marathon, Inferno).
const D000_RAM_SIZE: usize = 0x1000;
/// Williams 2nd-Gen tilemap RAM size (`$C000..=$C7FF`, 128x16 tiles).
const GEN2_TILERAM_SIZE: usize = 0x0800;
/// Williams 2nd-Gen palette RAM size (`$8000..=$87FF`, 1024 x 16-bit entries).
const GEN2_PALRAM_SIZE: usize = 0x0800;
/// Defender CMOS NVRAM size (256 x 4-bit).
const DEFENDER_CMOS_SIZE: usize = 0x0100;
/// Standard Williams CMOS NVRAM size (1024 x 4-bit).
const STANDARD_CMOS_SIZE: usize = 0x0400;

/// Hardware sub-variant handled by [`WilliamsExtBoard`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WilliamsExtVariant {
    /// Defender bootlegs (`defndjeu`, `tornado1`, `tornado2`, `defenderom`, `nextcent`).
    DefenderBootleg,
    /// Hoei Mayday (`mayday`, `maydaya`, `maydayb`, `batlzone`).
    Mayday,
    /// Taito Colony 7 (`colony7`, `colony7a`).
    Colony7,
    /// Falcon Jin (`jin`, 316x240, ROT90).
    Jin,
    /// Conquest prototype (`conquest`, ROT270, dial).
    Conquest,
    /// Robotron: 2084 Release 3 prototype (`robotronr3`).
    Robotron,
    /// Splat! (`splat`, SC2 blitter, muxed twin-stick).
    Splat,
    /// Sinistar upright (`sinistar`, `sinistar2`, `sinistarp`).
    SinistarUpright,
    /// Sinistar cockpit (`sinistarc`, `sinistarc2`, dual sound boards).
    SinistarCockpit,
    /// PlayBall! prototype (`playball`, 292x232, HC55516 CVSD).
    Playball,
    /// Blaster stereo (`blaster`, `blastero`).
    Blaster,
    /// Blaster mono conversion kit (`blasterkit`).
    BlasterKit,
    /// Speed Ball prototype (`spdball`, trackballs + PIA3).
    Spdball,
    /// Alien Arena (`alienar`, `alienaru`).
    Alienar,
    /// Lotto Fun (`lottofun`, ticket dispenser).
    Lottofun,
    /// Mystic Marathon (`mysticm`, `mysticmp`, Williams 2nd-Gen).
    MysticM,
    /// Turkey Shoot (`tshoot`, Williams 2nd-Gen light gun).
    Tshoot,
    /// Inferno (`inferno`, Williams 2nd-Gen twin-stick).
    Inferno,
    /// Joust 2 (`joust2`, `joust2r1`, Williams 2nd-Gen + S11 OBG sound).
    Joust2,
}

impl WilliamsExtVariant {
    /// Detects the hardware sub-variant from a ROM set descriptor.
    #[must_use]
    pub fn from_rom_set(desc: &RomSetDesc) -> Self {
        match desc.shortname {
            "defndjeu" | "tornado1" | "tornado2" | "defenderom" | "nextcent" => {
                Self::DefenderBootleg
            }
            "mayday" | "maydaya" | "maydayb" | "batlzone" => Self::Mayday,
            "colony7" | "colony7a" => Self::Colony7,
            "jin" => Self::Jin,
            "conquest" => Self::Conquest,
            "robotronr3" => Self::Robotron,
            "splat" => Self::Splat,
            "sinistar" | "sinistar2" | "sinistarp" => Self::SinistarUpright,
            "sinistarc" | "sinistarc2" => Self::SinistarCockpit,
            "playball" => Self::Playball,
            "blaster" | "blastero" => Self::Blaster,
            "blasterkit" => Self::BlasterKit,
            "spdball" => Self::Spdball,
            "alienar" | "alienaru" => Self::Alienar,
            "lottofun" => Self::Lottofun,
            "mysticm" | "mysticmp" => Self::MysticM,
            "tshoot" => Self::Tshoot,
            "inferno" => Self::Inferno,
            "joust2" | "joust2r1" => Self::Joust2,
            _ => Self::SinistarUpright,
        }
    }

    #[inline]
    const fn is_defender_family(self) -> bool {
        matches!(self, Self::DefenderBootleg | Self::Mayday | Self::Colony7 | Self::Jin)
    }

    #[inline]
    const fn is_blaster(self) -> bool {
        matches!(self, Self::Blaster | Self::BlasterKit)
    }

    #[inline]
    const fn is_sinistar(self) -> bool {
        matches!(self, Self::SinistarUpright | Self::SinistarCockpit)
    }

    #[inline]
    const fn is_gen2(self) -> bool {
        matches!(self, Self::MysticM | Self::Tshoot | Self::Inferno | Self::Joust2)
    }

    #[inline]
    const fn has_blitter(self) -> bool {
        !self.is_defender_family()
    }

    #[inline]
    const fn is_sc2_blitter(self) -> bool {
        matches!(
            self,
            Self::Splat
                | Self::Blaster
                | Self::BlasterKit
                | Self::MysticM
                | Self::Tshoot
                | Self::Inferno
                | Self::Joust2
        )
    }

    #[inline]
    const fn blitter_clip_addr(self) -> u16 {
        match self {
            Self::SinistarUpright | Self::SinistarCockpit => 0x7400,
            Self::Blaster | Self::BlasterKit => 0x9700,
            Self::MysticM | Self::Tshoot | Self::Inferno | Self::Joust2 => 0x9000,
            _ => 0xC000,
        }
    }

    #[inline]
    const fn has_d000_ram(self) -> bool {
        matches!(
            self,
            Self::SinistarUpright | Self::SinistarCockpit | Self::MysticM | Self::Inferno
        )
    }

    #[inline]
    const fn has_cvsd(self) -> bool {
        matches!(self, Self::SinistarUpright | Self::SinistarCockpit | Self::Playball)
    }

    #[inline]
    const fn has_second_sound_board(self) -> bool {
        matches!(self, Self::SinistarCockpit | Self::Blaster)
    }

    #[inline]
    const fn cmos_size(self) -> usize {
        if self.is_defender_family() { DEFENDER_CMOS_SIZE } else { STANDARD_CMOS_SIZE }
    }

    #[inline]
    const fn total_scanlines(self) -> u16 {
        if matches!(self, Self::MysticM) { 256 } else { 260 }
    }

    #[inline]
    const fn vis_rect(self) -> (usize, usize, usize, usize) {
        // (x0, width, y0, height)
        match self {
            Self::Jin => (0, 316, 7, 240),
            Self::DefenderBootleg | Self::Mayday | Self::Colony7 => (12, 292, 7, 240),
            Self::Playball => (6, 292, 8, 232),
            Self::MysticM | Self::Tshoot | Self::Inferno | Self::Joust2 => (8, 276, 8, 240),
            _ => (6, 292, 7, 240),
        }
    }
}

/// 49-way optical joystick nibble translation table (`williams_m.cpp::port_0_49way_r`).
///
/// Index `0..=6` maps negative-full -> negative-2/3 -> negative-1/3 -> center ->
/// positive-1/3 -> positive-2/3 -> positive-full.
const TRANSLATE_49WAY: [u8; 7] = [0x0, 0x4, 0x6, 0x7, 0xB, 0x9, 0x8];

/// Quantizes a signed 16-bit analog axis (`-32767..=32767`) into a 7-step index (`0..=6`).
#[inline]
#[must_use]
pub const fn quantize_49way_axis(axis: i16) -> usize {
    if axis <= -24_000 {
        0
    } else if axis <= -14_000 {
        1
    } else if axis <= -4_500 {
        2
    } else if axis < 4_500 {
        3
    } else if axis < 14_000 {
        4
    } else if axis < 24_000 {
        5
    } else {
        6
    }
}

/// Encodes a Williams 49-way optical joystick byte from analog stick axes
/// (`+X` = right, `+Y` = up) with digital D-pad fallback.
///
/// High nibble (`bits 7..4`) = X axis (`0x0` full left, `0x7` center, `0x8` full right).
/// Low nibble (`bits 3..0`) = Y axis (`0x0` full down, `0x7` center, `0x8` full up,
/// matching `PORT_REVERSE` on `49WAYY` in `williams.cpp`).
#[inline]
#[must_use]
pub const fn encode_49way_joystick(pad: ArcadePad, axis_x: i16, axis_y: i16) -> u8 {
    let left = pad.has(ArcadePad::LEFT);
    let right = pad.has(ArcadePad::RIGHT);
    let down = pad.has(ArcadePad::DOWN);
    let up = pad.has(ArcadePad::UP);

    let x_idx = if left && !right {
        0
    } else if right && !left {
        6
    } else {
        quantize_49way_axis(axis_x)
    };

    let y_idx = if down && !up {
        0
    } else if up && !down {
        6
    } else {
        quantize_49way_axis(axis_y)
    };

    (TRANSLATE_49WAY[x_idx] << 4) | TRANSLATE_49WAY[y_idx]
}

/// Builds the 256-entry Williams 1st-Gen resistor-weighted `BBGGGRRR` RGBA8888 LUT.
///
/// Resistor network from `williams_v.cpp`: R/G = 1200/560/330 ohm, B = 560/330 ohm.
fn build_gen1_palette_lut() -> [[u8; 4]; 256] {
    let rg_cond = [1.0 / 1200.0_f64, 1.0 / 560.0_f64, 1.0 / 330.0_f64];
    let rg_sum = rg_cond[0] + rg_cond[1] + rg_cond[2];
    let rg_w = [
        (rg_cond[0] / rg_sum) * 255.0,
        (rg_cond[1] / rg_sum) * 255.0,
        (rg_cond[2] / rg_sum) * 255.0,
    ];

    let b_cond = [1.0 / 560.0_f64, 1.0 / 330.0_f64];
    let b_sum = b_cond[0] + b_cond[1];
    let b_w = [(b_cond[0] / b_sum) * 255.0, (b_cond[1] / b_sum) * 255.0];

    let mut lut = [[0, 0, 0, 0xFF]; 256];
    for (i, slot) in lut.iter_mut().enumerate() {
        let mut r = 0.0;
        let mut g = 0.0;
        let mut b = 0.0;
        if (i & 0x01) != 0 {
            r += rg_w[0];
        }
        if (i & 0x02) != 0 {
            r += rg_w[1];
        }
        if (i & 0x04) != 0 {
            r += rg_w[2];
        }
        if (i & 0x08) != 0 {
            g += rg_w[0];
        }
        if (i & 0x10) != 0 {
            g += rg_w[1];
        }
        if (i & 0x20) != 0 {
            g += rg_w[2];
        }
        if (i & 0x40) != 0 {
            b += b_w[0];
        }
        if (i & 0x80) != 0 {
            b += b_w[1];
        }
        *slot = [
            (r.round() as u32).min(255) as u8,
            (g.round() as u32).min(255) as u8,
            (b.round() as u32).min(255) as u8,
            0xFF,
        ];
    }
    lut
}

/// Netlist-derived Williams 2nd-Gen color DAC voltage lookup table (`williams_v.cpp::calc_col`).
#[allow(clippy::excessive_precision)]
#[rustfmt::skip]
const GEN2_FRGB: [f32; 256] = [
    0.001889, 0.002456, 0.003196, 0.004384, 0.005272, 0.007672, 0.011345, 0.017759,
    0.018643, 0.031030, 0.051912, 0.087251, 0.125600, 0.204967, 0.331644, 0.529628,
    0.002524, 0.003306, 0.004371, 0.006072, 0.007386, 0.010812, 0.016096, 0.025090,
    0.026870, 0.043747, 0.070899, 0.114042, 0.159992, 0.250108, 0.391104, 0.607433,
    0.003522, 0.004666, 0.006254, 0.008766, 0.010795, 0.015856, 0.023585, 0.036228,
    0.039487, 0.062206, 0.096916, 0.148811, 0.203380, 0.305447, 0.462741, 0.700199,
    0.004941, 0.006607, 0.008950, 0.012619, 0.015683, 0.022944, 0.033832, 0.050765,
    0.056018, 0.085033, 0.127452, 0.187886, 0.251120, 0.364998, 0.538790, 0.797876,

    0.006857, 0.009233, 0.012592, 0.017771, 0.022172, 0.032120, 0.046615, 0.068110,
    0.075696, 0.110906, 0.160678, 0.229149, 0.300735, 0.425930, 0.615840, 0.896241,
    0.010113, 0.013680, 0.018726, 0.026250, 0.032735, 0.046462, 0.065809, 0.092996,
    0.103803, 0.146292, 0.204648, 0.282479, 0.364084, 0.502781, 0.712244, 1.018759,
    0.015744, 0.021251, 0.028944, 0.039945, 0.049446, 0.068127, 0.093445, 0.127285,
    0.142310, 0.193004, 0.261153, 0.349656, 0.443068, 0.597642, 0.830444, 1.168267,
    0.024223, 0.032378, 0.043467, 0.058612, 0.071646, 0.095630, 0.127147, 0.167588,
    0.187237, 0.246001, 0.323980, 0.423282, 0.528958, 0.699986, 0.957283, 1.328146,

    0.034290, 0.045182, 0.059626, 0.078588, 0.094882, 0.123449, 0.160233, 0.206173,
    0.230031, 0.295596, 0.382005, 0.490617, 0.607092, 0.792615, 1.071663, 1.471949,
    0.053106, 0.068185, 0.087712, 0.112105, 0.132967, 0.167685, 0.211656, 0.265082,
    0.295044, 0.369837, 0.467993, 0.589720, 0.721623, 0.927771, 1.237990, 1.680648,
    0.083576, 0.103924, 0.129726, 0.160516, 0.186838, 0.228722, 0.281144, 0.343382,
    0.381103, 0.467080, 0.579500, 0.717377, 0.868590, 1.100548, 1.449999, 1.946101,
    0.124032, 0.149904, 0.182177, 0.219335, 0.251408, 0.300484, 0.361692, 0.433113,
    0.479348, 0.577076, 0.704911, 0.860274, 1.032601, 1.292736, 1.685276, 2.240223,

    0.175706, 0.207011, 0.245689, 0.289706, 0.327912, 0.384501, 0.455038, 0.536297,
    0.592068, 0.702442, 0.847309, 1.021943, 1.217772, 1.509243, 1.949852, 2.570528,
    0.249270, 0.287025, 0.333877, 0.385984, 0.431717, 0.497443, 0.579727, 0.673464,
    0.741572, 0.868017, 1.034559, 1.234123, 1.460333, 1.792070, 2.295118, 3.001228,
    0.357357, 0.403448, 0.460931, 0.523750, 0.579557, 0.656404, 0.754715, 0.865436,
    0.950203, 1.097887, 1.293872, 1.527752, 1.795589, 2.182008, 2.770169, 3.593798,
    0.494255, 0.549094, 0.618840, 0.693823, 0.760527, 0.851544, 0.968276, 1.098965,
    1.203912, 1.377026, 1.608183, 1.882244, 2.200036, 2.652345, 3.342626, 4.215708,
];

/// Converts a Williams 2nd-Gen 16-bit palette pair `(lo, hi)` into RGBA8888.
fn calc_gen2_color(lo: u8, hi: u8, gain: [f32; 3], offset: [f32; 3]) -> [u8; 4] {
    let i = usize::from((hi >> 4) & 0x0F);
    let ub = usize::from(hi & 0x0F);
    let ug = usize::from((lo >> 4) & 0x0F);
    let ur = usize::from(lo & 0x0F);

    let r = (((GEN2_FRGB[i * 16 + ur] / 4.22) + offset[0]).max(0.0) * gain[0] / 0.25).min(1.0);
    let g = (((GEN2_FRGB[i * 16 + ug] / 4.22) + offset[1]).max(0.0) * gain[1] / 0.25).min(1.0);
    let b = (((GEN2_FRGB[i * 16 + ub] / 4.22) + offset[2]).max(0.0) * gain[2] / 0.25).min(1.0);
    [(r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8, 0xFF]
}

/// Decodes Williams 2nd-Gen 24x16 4bpp background tiles from the 3-plane `"tiles"` region.
fn decode_gen2_tiles(rom: &[u8]) -> (usize, Vec<u8>) {
    let frac = rom.len() / 3;
    let num_tiles = frac / 64;
    let mut decoded = vec![0u8; num_tiles * 24 * 16];
    for t in 0..num_tiles {
        let dst_tile = t * 24 * 16;
        for y in 0..16usize {
            let dst_row = dst_tile + y * 24;
            for g in 0..4usize {
                let off = t * 64 + y * 4 + g;
                let b0 = rom[off];
                let b1 = rom[frac + off];
                let b2 = rom[frac * 2 + off];
                let x = g * 6;
                decoded[dst_row + x] = b0 >> 4;
                decoded[dst_row + x + 1] = b0 & 0x0F;
                decoded[dst_row + x + 2] = b1 >> 4;
                decoded[dst_row + x + 3] = b1 & 0x0F;
                decoded[dst_row + x + 4] = b2 >> 4;
                decoded[dst_row + x + 5] = b2 & 0x0F;
            }
        }
    }
    (num_tiles, decoded)
}

/// Mystic Marathon vertical comparator color decode (`williams_v.cpp::color_decode`).
#[inline]
const fn mysticm_color_decode(base_col: u8, sig_j1: u8, y: u16) -> usize {
    let v = (y as u32) << 6;
    let sig_w11 = (v >> 11) & 1;
    let sig_w12 = (v >> 12) & 1;
    let sig_w13 = (v >> 13) & 1;
    let bit0 = (base_col & 1) as u32;
    let a = 1 | (bit0 << 2) | (bit0 << 3);
    let b = sig_w12 | (sig_w13 << 1) | ((sig_j1 as u32) << 3);
    let color = if a > b || (a == b && sig_w11 == 0) { 1u8 } else { 0u8 };
    ((base_col & 0x3E) | color) as usize
}

/// Swaps bits 0 and 7 of every byte in `buf` (Jeutel Defender bootlegs `defndjeu`/`tornado1`/`tornado2`).
fn decrypt_defndjeu(buf: &mut [u8]) {
    for b in buf.iter_mut() {
        let v = *b;
        *b = ((v & 0x01) << 7) | (v & 0x7E) | ((v & 0x80) >> 7);
    }
}

/// Extended Williams 1st-Generation and 2nd-Generation arcade board driver.
pub struct WilliamsExtBoard {
    rom_set: &'static RomSetDesc,
    variant: WilliamsExtVariant,
    config: DriverConfig,

    // Immutable ROM images and lookup tables
    main_rom: Vec<u8>,
    banked_rom: Vec<u8>,
    palette_lut: [[u8; 4]; 256],
    gen2_tiles: Vec<u8>,
    gen2_tile_count: usize,
    gen2_gain: [f32; 3],
    gen2_offset: [f32; 3],

    // CPUs, PIAs, blitter, and sound boards
    cpu: Cpu6809,
    pia0: ExtPia6821,
    pia1: ExtPia6821,
    pia3: ExtPia6821,
    blitter: WilliamsBlitter,
    sound: WilliamsExtSoundBoard,
    sound_b: Option<WilliamsExtSoundBoard>,
    s11_obg: Option<S11ObgSoundBoard>,

    // Memory and video registers
    vram: Vec<u8>,
    d000_ram: Vec<u8>,
    cmos: Vec<u8>,
    palette_ram: [u8; 16],
    gen2_tileram: Vec<u8>,
    gen2_palram: Vec<u8>,
    gen2_palette_rgba: Vec<[u8; 4]>,
    defender_bank: u8,
    rom_bank: u8,
    rom_enable: bool,
    gen2_palette_enable: bool,
    cocktail: bool,
    blaster_video_control: u8,
    blaster_color0: [u8; 4],
    gen2_fg_color: u8,
    gen2_bg_color: u8,
    gen2_xscroll: u16,
    scanline: u16,

    // Analog / mechanical cabinet state
    dial_pos: i32,
    trackball_pos: [i32; 4],
    gun_pos: [f32; 2],
    ticket_motor: bool,
    ticket_timer: u32,
    ticket_line: bool,

    // Per-frame synchronization state
    main_cycles_in_frame: u32,
    sound_cycles_in_frame: u32,
    sound_b_cycles_in_frame: u32,
    s11_cycles_in_frame: u32,
    blitter_halt_cycles: u32,
    main_cycle_debt: i32,
    /// The 6809's E-cycles since power on, for the frame grid.
    total_cycles: u64,
    audio_sample_frac: u64,
    stereo_scratch: Vec<i16>,

    // Cached input snapshot
    input: FrameInput,

    // Video and audio outputs
    framebuffer: Framebuffer,
    audio_mixer: AudioMixer,
    frame_count: u64,
}

impl WilliamsExtBoard {
    /// Creates a new extended Williams board from a loaded ROM set and configuration.
    ///
    /// # Errors
    /// Returns an error string if required ROM regions are missing.
    pub fn new(roms: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let variant = WilliamsExtVariant::from_rom_set(roms.desc);
        let main_slice = roms.require_region("maincpu")?;
        let sound_slice = roms.require_region("soundcpu")?;

        let mut main_rom = main_slice.to_vec();
        let mut banked_rom = if variant.is_defender_family() {
            roms.require_region("banked")?.to_vec()
        } else {
            Vec::new()
        };

        if matches!(roms.desc.shortname, "defndjeu" | "tornado1" | "tornado2") {
            decrypt_defndjeu(&mut main_rom);
            decrypt_defndjeu(&mut banked_rom);
        }

        let remap_prom = if variant.is_blaster() { roms.region("proms") } else { None };
        let blitter =
            WilliamsBlitter::new(variant.is_sc2_blitter(), variant.blitter_clip_addr(), remap_prom);

        let sound_clock_hz = if roms.desc.shortname == "nextcent" {
            SOUND_CLOCK_NEXTCENT_HZ
        } else if variant.is_gen2() {
            SOUND_CLOCK_GEN2_HZ
        } else {
            SOUND_CLOCK_STANDARD_HZ
        };

        let sound_cfg = SoundBoardConfig {
            clock_hz: sound_clock_hz,
            extended_ram: !variant.is_defender_family(),
            has_cvsd: variant.has_cvsd(),
            map_kind: if variant.is_gen2() { SoundMapKind::Gen2 } else { SoundMapKind::Gen1 },
            pia_pa_input_override: matches!(variant, WilliamsExtVariant::Inferno),
        };
        let sound = WilliamsExtSoundBoard::new(sound_slice, sound_cfg);

        let sound_b = if variant.has_second_sound_board() {
            let b_slice = roms.require_region("soundcpu_b")?;
            let b_cfg = SoundBoardConfig {
                clock_hz: SOUND_CLOCK_STANDARD_HZ,
                extended_ram: true,
                has_cvsd: false,
                map_kind: SoundMapKind::Gen1,
                pia_pa_input_override: false,
            };
            Some(WilliamsExtSoundBoard::new(b_slice, b_cfg))
        } else {
            None
        };

        let s11_obg = if matches!(variant, WilliamsExtVariant::Joust2) {
            let bg_slice = roms.require_region("bg:cpu")?;
            Some(S11ObgSoundBoard::new(bg_slice))
        } else {
            None
        };

        let (gen2_tile_count, gen2_tiles) = if variant.is_gen2() {
            let tiles_slice = roms.require_region("tiles")?;
            decode_gen2_tiles(tiles_slice)
        } else {
            (0, Vec::new())
        };

        let (gen2_gain, gen2_offset) = if matches!(variant, WilliamsExtVariant::MysticM) {
            ([0.8, 0.73, 0.81], [-0.27, 0.0, -0.22])
        } else {
            ([0.25, 0.25, 0.25], [0.0, 0.0, 0.0])
        };

        let (_, vis_w, _, vis_h) = variant.vis_rect();
        let d000_ram = if variant.has_d000_ram() { vec![0u8; D000_RAM_SIZE] } else { Vec::new() };
        let gen2_tileram =
            if variant.is_gen2() { vec![0u8; GEN2_TILERAM_SIZE] } else { Vec::new() };
        let gen2_palram = if variant.is_gen2() { vec![0u8; GEN2_PALRAM_SIZE] } else { Vec::new() };
        let gen2_palette_rgba =
            if variant.is_gen2() { vec![[0, 0, 0, 0xFF]; 1024] } else { Vec::new() };

        let mut board = Self {
            rom_set: roms.desc,
            variant,
            config: *config,
            main_rom,
            banked_rom,
            palette_lut: build_gen1_palette_lut(),
            gen2_tiles,
            gen2_tile_count,
            gen2_gain,
            gen2_offset,
            cpu: Cpu6809::new(),
            pia0: ExtPia6821::new(),
            pia1: ExtPia6821::new(),
            pia3: ExtPia6821::new(),
            blitter,
            sound,
            sound_b,
            s11_obg,
            vram: vec![0u8; VRAM_SIZE],
            d000_ram,
            cmos: vec![0u8; variant.cmos_size()],
            palette_ram: [0u8; 16],
            gen2_tileram,
            gen2_palram,
            gen2_palette_rgba,
            defender_bank: 0,
            rom_bank: 0,
            rom_enable: false,
            gen2_palette_enable: false,
            cocktail: false,
            blaster_video_control: 0,
            blaster_color0: [0, 0, 0, 0xFF],
            gen2_fg_color: 0,
            gen2_bg_color: 0,
            gen2_xscroll: 0,
            scanline: 0,
            dial_pos: 0,
            trackball_pos: [0; 4],
            gun_pos: [32.0, 32.0],
            ticket_motor: false,
            ticket_timer: 0,
            ticket_line: false,
            main_cycles_in_frame: 0,
            sound_cycles_in_frame: 0,
            sound_b_cycles_in_frame: 0,
            s11_cycles_in_frame: 0,
            blitter_halt_cycles: 0,
            main_cycle_debt: 0,
            total_cycles: 0,
            audio_sample_frac: 0,
            stereo_scratch: Vec::with_capacity(2048),
            input: FrameInput::default(),
            framebuffer: Framebuffer::new(vis_w as u32, vis_h as u32),
            audio_mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            frame_count: 0,
        };
        board.reset();
        board.init_factory_cmos();
        Ok(board)
    }

    /// Returns the total number of CVSD speech bits clocked into the primary sound board.
    #[inline]
    #[must_use]
    pub const fn cvsd_bits_clocked(&self) -> u64 {
        self.sound.cvsd_bits_clocked()
    }

    /// Deterministic initial power cycle so Williams ROMs write factory defaults
    /// into blank CMOS NVRAM instead of halting on "FACTORY SETTINGS RESTORED".
    fn init_factory_cmos(&mut self) {
        let blank = FrameInput::default();
        for _ in 0..16 {
            self.step_frame(&blank, false, false);
        }
        if self.vram.iter().all(|&b| b == 0) {
            self.reset();
            return;
        }

        let mut cmos_written = false;
        let mut settle_frames = 0u32;
        let min_check_frame = if self.variant.is_blaster() { 1000 } else { 16 };
        let max_frames = if self.variant.is_blaster() { 1600 } else { 900 };
        let mut prev_cmos = self.cmos.clone();
        for frame in 16..max_frames {
            self.step_frame(&blank, false, false);
            if frame < min_check_frame {
                continue;
            }
            if !cmos_written {
                if self.cmos.iter().any(|&b| (b & 0x0F) != 0) {
                    cmos_written = true;
                    prev_cmos.copy_from_slice(&self.cmos);
                }
            } else if self.cmos != prev_cmos {
                prev_cmos.copy_from_slice(&self.cmos);
                settle_frames = 0;
            } else {
                settle_frames += 1;
                if settle_frames >= 60 {
                    break;
                }
            }
        }
        self.reset();
    }

    /// Synchronizes all sound CPUs up to the current main 6809 cycle within the frame.
    fn sync_sound(&mut self) {
        let total_main = u64::from(self.variant.total_scanlines()) * u64::from(CYCLES_PER_SCANLINE);
        let sound_per_frame = (self.sound.clock_hz() * total_main) / MAIN_CLOCK_HZ;
        let target = ((u64::from(self.main_cycles_in_frame) * sound_per_frame) / total_main) as u32;
        if target > self.sound_cycles_in_frame {
            let delta = target - self.sound_cycles_in_frame;
            self.sound_cycles_in_frame = target;
            self.sound.run_cycles(delta);
            if self.variant.is_gen2() {
                self.pia1.set_port_b_input(self.sound.gen2_reply_pa());
                let _ = self.pia1.set_cb1(self.sound.gen2_reply_ca2());
            }
        }

        if let Some(sb) = self.sound_b.as_mut() {
            let sb_per_frame = (sb.clock_hz() * total_main) / MAIN_CLOCK_HZ;
            let sb_target =
                ((u64::from(self.main_cycles_in_frame) * sb_per_frame) / total_main) as u32;
            if sb_target > self.sound_b_cycles_in_frame {
                let delta = sb_target - self.sound_b_cycles_in_frame;
                self.sound_b_cycles_in_frame = sb_target;
                sb.run_cycles(delta);
            }
        }

        if let Some(obg) = self.s11_obg.as_mut() {
            let obg_per_frame = (S11_OBG_CPU_CLOCK_HZ * total_main) / MAIN_CLOCK_HZ;
            let obg_target =
                ((u64::from(self.main_cycles_in_frame) * obg_per_frame) / total_main) as u32;
            if obg_target > self.s11_cycles_in_frame {
                let delta = obg_target - self.s11_cycles_in_frame;
                self.s11_cycles_in_frame = obg_target;
                obg.run_cycles(delta);
                let cb2 = obg.cb2_out();
                self.sound.write_gen2_cb1(cb2);
            }
        }
    }

    /// Updates analog dial, trackball, light-gun, and mechanical ticket-dispenser state once per frame.
    fn update_frame_peripherals(&mut self) {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let sens = f32::from(self.config.analog_sensitivity_pct.clamp(25, 300)) / 100.0;

        match self.variant {
            WilliamsExtVariant::Conquest => {
                let mut delta = (self.input.pointer.dx * 0.4 * sens).round() as i32;
                let ax = i32::from(self.input.axes[0][0]);
                let rx = i32::from(self.input.axes[0][2]);
                let stick = if ax.abs() >= rx.abs() { ax } else { rx };
                if stick.abs() > 4000 {
                    delta += stick / 8192;
                }
                if p1.has(ArcadePad::LEFT) {
                    delta -= 1;
                }
                if p1.has(ArcadePad::RIGHT) {
                    delta += 1;
                }
                self.dial_pos = self.dial_pos.wrapping_sub(delta) & 0x0F;
            }
            WilliamsExtVariant::Spdball => {
                // AN0=P1 Y (reverse), AN1=P1 X, AN2=P2 Y (reverse), AN3=P2 X
                let mut p1_dx = (self.input.pointer.dx * sens).round() as i32;
                let mut p1_dy = -(self.input.pointer.dy * sens).round() as i32;
                let lx1 = i32::from(self.input.axes[0][0]);
                let ly1 = i32::from(self.input.axes[0][1]);
                if lx1.abs() > 4000 {
                    p1_dx += lx1 / 4096;
                }
                if ly1.abs() > 4000 {
                    p1_dy += ly1 / 4096;
                }
                if p1.has(ArcadePad::LEFT) {
                    p1_dx -= 4;
                }
                if p1.has(ArcadePad::RIGHT) {
                    p1_dx += 4;
                }
                if p1.has(ArcadePad::UP) {
                    p1_dy += 4;
                }
                if p1.has(ArcadePad::DOWN) {
                    p1_dy -= 4;
                }
                self.trackball_pos[0] = self.trackball_pos[0].wrapping_add(p1_dy) & 0xFF;
                self.trackball_pos[1] = self.trackball_pos[1].wrapping_add(p1_dx) & 0xFF;

                let mut p2_dx = 0i32;
                let mut p2_dy = 0i32;
                let lx2 = i32::from(self.input.axes[1][0]);
                let ly2 = i32::from(self.input.axes[1][1]);
                if lx2.abs() > 4000 {
                    p2_dx += lx2 / 4096;
                }
                if ly2.abs() > 4000 {
                    p2_dy += ly2 / 4096;
                }
                if p2.has(ArcadePad::LEFT) {
                    p2_dx -= 4;
                }
                if p2.has(ArcadePad::RIGHT) {
                    p2_dx += 4;
                }
                if p2.has(ArcadePad::UP) {
                    p2_dy += 4;
                }
                if p2.has(ArcadePad::DOWN) {
                    p2_dy -= 4;
                }
                self.trackball_pos[2] = self.trackball_pos[2].wrapping_add(p2_dy) & 0xFF;
                self.trackball_pos[3] = self.trackball_pos[3].wrapping_add(p2_dx) & 0xFF;
            }
            WilliamsExtVariant::Tshoot => {
                if self.input.pointer.on_screen {
                    // GUNX is Y-axis and GUNY is X-axis in williams.cpp tshoot port defs.
                    self.gun_pos[0] =
                        (self.input.pointer.y.clamp(0.0, 1.0) * 63.0).clamp(0.0, 63.0);
                    self.gun_pos[1] =
                        (self.input.pointer.x.clamp(0.0, 1.0) * 63.0).clamp(0.0, 63.0);
                } else {
                    let lx = f32::from(self.input.axes[0][0]) / 32767.0;
                    let ly = f32::from(self.input.axes[0][1]) / 32767.0;
                    let mut dx = if lx.abs() > 0.15 { lx * 2.0 * sens } else { 0.0 };
                    let mut dy = if ly.abs() > 0.15 { -ly * 2.0 * sens } else { 0.0 };
                    if p1.has(ArcadePad::LEFT) {
                        dx -= 1.5;
                    }
                    if p1.has(ArcadePad::RIGHT) {
                        dx += 1.5;
                    }
                    if p1.has(ArcadePad::UP) {
                        dy -= 1.5;
                    }
                    if p1.has(ArcadePad::DOWN) {
                        dy += 1.5;
                    }
                    self.gun_pos[0] = (self.gun_pos[0] + dy).clamp(0.0, 63.0);
                    self.gun_pos[1] = (self.gun_pos[1] + dx).clamp(0.0, 63.0);
                }
            }
            WilliamsExtVariant::Lottofun => {
                if self.ticket_motor {
                    self.ticket_timer += 1;
                    // ~70 ms period at 60 Hz (~4 frames).
                    if self.ticket_timer >= 4 {
                        self.ticket_timer = 0;
                        self.ticket_line = !self.ticket_line;
                    }
                } else {
                    self.ticket_timer = 0;
                }
            }
            _ => {}
        }
    }

    /// Reads PIA0 Port A (`IN0`) for the active variant.
    fn read_in0(&self) -> u8 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let t1 = self.input.triggers[0];
        let mut v = 0u8;

        match self.variant {
            WilliamsExtVariant::DefenderBootleg => {
                if p1.has(ArcadePad::BTN1) || t1[1] > 64 {
                    v |= 0x01;
                }
                if p1.has(ArcadePad::BTN2) || p1.has(ArcadePad::RIGHT) {
                    v |= 0x02;
                }
                if p1.has(ArcadePad::BTN3) || t1[0] > 64 {
                    v |= 0x04;
                }
                if p1.has(ArcadePad::BTN4) {
                    v |= 0x08;
                }
                if p2.has(ArcadePad::START) {
                    v |= 0x10;
                }
                if p1.has(ArcadePad::START) {
                    v |= 0x20;
                }
                if p1.has(ArcadePad::BTN5) || p1.has(ArcadePad::LEFT) {
                    v |= 0x40;
                }
                if p1.has(ArcadePad::DOWN) {
                    v |= 0x80;
                }
            }
            WilliamsExtVariant::Mayday => {
                if p1.has(ArcadePad::BTN1) || t1[1] > 64 {
                    v |= 0x01;
                }
                if p1.has(ArcadePad::RIGHT) || self.input.axes[0][0] > 8000 {
                    v |= 0x02;
                }
                if p1.has(ArcadePad::BTN2) || t1[0] > 64 {
                    v |= 0x04;
                }
                if p1.has(ArcadePad::BTN3) || p1.has(ArcadePad::LEFT) {
                    v |= 0x08;
                }
                if p2.has(ArcadePad::START) {
                    v |= 0x10;
                }
                if p1.has(ArcadePad::START) {
                    v |= 0x20;
                }
                if p1.has(ArcadePad::DOWN) || self.input.axes[0][1] < -8000 {
                    v |= 0x80;
                }
            }
            WilliamsExtVariant::Colony7 => {
                if p1.has(ArcadePad::DOWN) || self.input.axes[0][1] < -8000 {
                    v |= 0x01;
                }
                if p1.has(ArcadePad::RIGHT) || self.input.axes[0][0] > 8000 {
                    v |= 0x02;
                }
                if p1.has(ArcadePad::LEFT) || self.input.axes[0][0] < -8000 {
                    v |= 0x04;
                }
                if p1.has(ArcadePad::UP) || self.input.axes[0][1] > 8000 {
                    v |= 0x08;
                }
                if p2.has(ArcadePad::START) {
                    v |= 0x10;
                }
                if p1.has(ArcadePad::START) {
                    v |= 0x20;
                }
                if p1.has(ArcadePad::BTN1) || t1[1] > 64 {
                    v |= 0x40;
                }
                if p1.has(ArcadePad::BTN2) || t1[0] > 64 {
                    v |= 0x80;
                }
            }
            WilliamsExtVariant::Jin => {
                if p1.has(ArcadePad::UP) || self.input.axes[0][1] > 8000 {
                    v |= 0x01;
                }
                if p1.has(ArcadePad::DOWN) || self.input.axes[0][1] < -8000 {
                    v |= 0x02;
                }
                if p1.has(ArcadePad::LEFT) || self.input.axes[0][0] < -8000 {
                    v |= 0x04;
                }
                if p1.has(ArcadePad::RIGHT) || self.input.axes[0][0] > 8000 {
                    v |= 0x08;
                }
                if p2.has(ArcadePad::START) {
                    v |= 0x10;
                }
                if p1.has(ArcadePad::START) {
                    v |= 0x20;
                }
                if p1.has(ArcadePad::BTN1) || t1[1] > 64 {
                    v |= 0x40;
                }
                if p1.has(ArcadePad::BTN2) || t1[0] > 64 {
                    v |= 0x80;
                }
            }
            WilliamsExtVariant::Conquest => {
                if p1.has(ArcadePad::BTN1) || t1[1] > 64 {
                    v |= 0x01;
                }
                if p1.has(ArcadePad::BTN2) || t1[0] > 64 || p1.has(ArcadePad::UP) {
                    v |= 0x02;
                }
                v |= (((self.dial_pos >> 2) & 0x03) as u8) << 2;
                if p2.has(ArcadePad::START) {
                    v |= 0x10;
                }
                if p1.has(ArcadePad::START) {
                    v |= 0x20;
                }
            }
            WilliamsExtVariant::Robotron => {
                let lx = i32::from(self.input.axes[0][0]);
                let ly = i32::from(self.input.axes[0][1]);
                let ry = i32::from(self.input.axes[0][3]);
                if p1.has(ArcadePad::UP) || ly > 8000 {
                    v |= 0x01;
                }
                if p1.has(ArcadePad::DOWN) || ly < -8000 {
                    v |= 0x02;
                }
                if p1.has(ArcadePad::LEFT) || lx < -8000 {
                    v |= 0x04;
                }
                if p1.has(ArcadePad::RIGHT) || lx > 8000 {
                    v |= 0x08;
                }
                if p1.has(ArcadePad::START) {
                    v |= 0x10;
                }
                if p2.has(ArcadePad::START) {
                    v |= 0x20;
                }
                if p1.has(ArcadePad::BTN4) || p2.has(ArcadePad::UP) || ry > 8000 {
                    v |= 0x40;
                }
                if p1.has(ArcadePad::BTN1) || p2.has(ArcadePad::DOWN) || ry < -8000 {
                    v |= 0x80;
                }
            }
            WilliamsExtVariant::Splat => {
                // CB2 selects B=P1 (true) or A=P2 (false) via LS157 mux_0 & mux_1.
                let idx = usize::from(!self.pia0.cb2_out());
                let pad = self.input.pads[idx];
                let ax = self.input.axes[idx];
                let mut mux0 = 0u8;
                if pad.has(ArcadePad::UP) || ax[1] > 8000 {
                    mux0 |= 0x01;
                }
                if pad.has(ArcadePad::DOWN) || ax[1] < -8000 {
                    mux0 |= 0x02;
                }
                if pad.has(ArcadePad::LEFT) || ax[0] < -8000 {
                    mux0 |= 0x04;
                }
                if pad.has(ArcadePad::RIGHT) || ax[0] > 8000 {
                    mux0 |= 0x08;
                }
                let mut mux1 = 0u8;
                if pad.has(ArcadePad::BTN4) || ax[3] > 8000 {
                    mux1 |= 0x01;
                }
                if pad.has(ArcadePad::BTN1) || ax[3] < -8000 {
                    mux1 |= 0x02;
                }
                v |= mux0 & 0x0F;
                if p1.has(ArcadePad::START) {
                    v |= 0x10;
                }
                if p2.has(ArcadePad::START) {
                    v |= 0x20;
                }
                v |= (mux1 & 0x03) << 6;
            }
            WilliamsExtVariant::SinistarUpright | WilliamsExtVariant::SinistarCockpit => {
                v = encode_49way_joystick(p1, self.input.axes[0][0], self.input.axes[0][1]);
            }
            WilliamsExtVariant::Playball => {
                if p1.has(ArcadePad::START) {
                    v |= 0x01;
                }
                if p1.has(ArcadePad::LEFT) || self.input.axes[0][0] < -8000 {
                    v |= 0x02;
                }
                if p1.has(ArcadePad::RIGHT) || self.input.axes[0][0] > 8000 {
                    v |= 0x04;
                }
                if p2.has(ArcadePad::START) {
                    v |= 0x08;
                }
            }
            WilliamsExtVariant::Blaster => {
                // Blaster mux_a: CB2=0 (A) -> 49-way stick; CB2=1 (B) -> IN3 (unused = 0).
                if !self.pia0.cb2_out() {
                    v = encode_49way_joystick(p1, self.input.axes[0][0], self.input.axes[0][1]);
                }
            }
            WilliamsExtVariant::BlasterKit => {
                // Blastkit mux_a: CB2=0 (A) -> IN3 (Btn1/Btn3/Start1/Start2); CB2=1 (B) -> 49-way.
                if self.pia0.cb2_out() {
                    v = encode_49way_joystick(p1, self.input.axes[0][0], self.input.axes[0][1]);
                } else {
                    if p1.has(ArcadePad::BTN1) || t1[1] > 64 {
                        v |= 0x01;
                    }
                    if p1.has(ArcadePad::BTN3) {
                        v |= 0x02;
                    }
                    if p1.has(ArcadePad::START) {
                        v |= 0x04;
                    }
                    if p2.has(ArcadePad::START) {
                        v |= 0x08;
                    }
                }
            }
            WilliamsExtVariant::Spdball => {
                v = 0x00;
            }
            WilliamsExtVariant::Alienar => {
                let idx = usize::from(!self.pia0.cb2_out());
                let pad = self.input.pads[idx];
                let ax = self.input.axes[idx];
                let tr = self.input.triggers[idx];
                let mut mux0 = 0u8;
                if pad.has(ArcadePad::UP) || ax[1] > 8000 {
                    mux0 |= 0x01;
                }
                if pad.has(ArcadePad::DOWN) || ax[1] < -8000 {
                    mux0 |= 0x02;
                }
                if pad.has(ArcadePad::LEFT) || ax[0] < -8000 {
                    mux0 |= 0x04;
                }
                if pad.has(ArcadePad::RIGHT) || ax[0] > 8000 {
                    mux0 |= 0x08;
                }
                let mut mux1 = 0u8;
                if pad.has(ArcadePad::BTN1) || tr[1] > 64 {
                    mux1 |= 0x01;
                }
                if pad.has(ArcadePad::BTN2) || tr[0] > 64 {
                    mux1 |= 0x02;
                }
                v |= mux0 & 0x0F;
                if p1.has(ArcadePad::START) {
                    v |= 0x10;
                }
                if p2.has(ArcadePad::START) {
                    v |= 0x20;
                }
                v |= (mux1 & 0x03) << 6;
            }
            WilliamsExtVariant::Lottofun => {
                if p1.has(ArcadePad::UP) || self.input.axes[0][1] > 8000 {
                    v |= 0x01;
                }
                if p1.has(ArcadePad::DOWN) || self.input.axes[0][1] < -8000 {
                    v |= 0x02;
                }
                if p1.has(ArcadePad::LEFT) || self.input.axes[0][0] < -8000 {
                    v |= 0x04;
                }
                if p1.has(ArcadePad::RIGHT) || self.input.axes[0][0] > 8000 {
                    v |= 0x08;
                }
                if p1.has(ArcadePad::START) || p1.has(ArcadePad::BTN1) {
                    v |= 0x10;
                }
                if self.ticket_line {
                    v |= 0x80;
                }
            }
            WilliamsExtVariant::MysticM => {
                if p1.has(ArcadePad::UP) || self.input.axes[0][1] > 8000 {
                    v |= 0x01;
                }
                if p1.has(ArcadePad::RIGHT) || self.input.axes[0][0] > 8000 {
                    v |= 0x02;
                }
                if p1.has(ArcadePad::DOWN) || self.input.axes[0][1] < -8000 {
                    v |= 0x04;
                }
                if p1.has(ArcadePad::LEFT) || self.input.axes[0][0] < -8000 {
                    v |= 0x08;
                }
                if p1.has(ArcadePad::START) {
                    v |= 0x10;
                }
                if p2.has(ArcadePad::START) {
                    v |= 0x20;
                }
                if p1.has(ArcadePad::BTN1) || t1[1] > 64 {
                    v |= 0x80;
                }
            }
            WilliamsExtVariant::Tshoot => {
                // CA2=0 -> INP1 (Gun X gray code + Fire active-low on bit 7); CA2=1 -> INP2 (Gun Y gray code).
                let idx = usize::from(self.pia0.ca2_out());
                let raw = (self.gun_pos[idx].round() as u8) & 0x3F;
                let gray = raw ^ (raw >> 1);
                if idx == 0 {
                    let fire = p1.has(ArcadePad::BTN1) || t1[1] > 64 || self.input.pointer.left;
                    v = gray | 0x40 | if fire { 0x00 } else { 0x80 };
                } else {
                    v = gray | 0xC0;
                }
            }
            WilliamsExtVariant::Inferno => {
                // CA2=0 -> INP1 (P1 active-low twin-stick), CA2=1 -> INP2 (P2 active-low twin-stick).
                let idx = usize::from(self.pia0.ca2_out());
                let pad = self.input.pads[idx];
                let ax = self.input.axes[idx];
                v = 0xFF;
                if pad.has(ArcadePad::UP) || ax[1] > 8000 {
                    v &= !0x01;
                }
                if pad.has(ArcadePad::LEFT) || ax[0] < -8000 {
                    v &= !0x02;
                }
                if pad.has(ArcadePad::RIGHT) || ax[0] > 8000 {
                    v &= !0x04;
                }
                if pad.has(ArcadePad::DOWN) || ax[1] < -8000 {
                    v &= !0x08;
                }
                if pad.has(ArcadePad::BTN4) || ax[3] > 8000 {
                    v &= !0x10;
                }
                if pad.has(ArcadePad::BTN3) || ax[2] < -8000 {
                    v &= !0x20;
                }
                if pad.has(ArcadePad::BTN2) || ax[2] > 8000 {
                    v &= !0x40;
                }
                if pad.has(ArcadePad::BTN1) || ax[3] < -8000 {
                    v &= !0x80;
                }
            }
            WilliamsExtVariant::Joust2 => {
                // Active-low controls; CA2=0 -> INP1 (P1), CA2=1 -> INP2 (P2).
                let idx = usize::from(self.pia0.ca2_out());
                let pad = self.input.pads[idx];
                let ax = self.input.axes[idx];
                v = 0xFF;
                if pad.has(ArcadePad::LEFT) || ax[0] < -8000 {
                    v &= !0x01;
                }
                if pad.has(ArcadePad::RIGHT) || ax[0] > 8000 {
                    v &= !0x02;
                }
                if pad.has(ArcadePad::BTN1) || pad.has(ArcadePad::UP) {
                    v &= !0x04;
                }
                if p2.has(ArcadePad::START) || p2.has(ArcadePad::BTN2) {
                    v &= !0x10;
                }
                if p1.has(ArcadePad::START) || p1.has(ArcadePad::BTN2) {
                    v &= !0x20;
                }
            }
        }
        v
    }

    /// Reads PIA0 Port B (`IN1`) for the active variant.
    fn read_in1(&self) -> u8 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let t1 = self.input.triggers[0];
        let mut v = 0u8;

        match self.variant {
            WilliamsExtVariant::DefenderBootleg | WilliamsExtVariant::Mayday => {
                if p1.has(ArcadePad::UP) || self.input.axes[0][1] > 8000 {
                    v |= 0x01;
                }
            }
            WilliamsExtVariant::Colony7 => {
                if p1.has(ArcadePad::BTN3) {
                    v |= 0x01;
                }
            }
            WilliamsExtVariant::Jin => {
                // Default DIP switches: 1C/1C, 3 lives, 85% completion (`0x60`).
                v = 0x60;
            }
            WilliamsExtVariant::Conquest => {
                v = (self.dial_pos & 0x03) as u8;
            }
            WilliamsExtVariant::Robotron => {
                let rx = i32::from(self.input.axes[0][2]);
                if p1.has(ArcadePad::BTN3) || p2.has(ArcadePad::LEFT) || rx < -8000 {
                    v |= 0x01;
                }
                if p1.has(ArcadePad::BTN2) || p2.has(ArcadePad::RIGHT) || rx > 8000 {
                    v |= 0x02;
                }
            }
            WilliamsExtVariant::Splat => {
                let idx = usize::from(!self.pia0.cb2_out());
                let pad = self.input.pads[idx];
                let ax = self.input.axes[idx];
                if pad.has(ArcadePad::BTN3) || ax[2] < -8000 {
                    v |= 0x01;
                }
                if pad.has(ArcadePad::BTN2) || ax[2] > 8000 {
                    v |= 0x02;
                }
            }
            WilliamsExtVariant::SinistarUpright | WilliamsExtVariant::SinistarCockpit => {
                if p1.has(ArcadePad::BTN1) || t1[1] > 64 {
                    v |= 0x01;
                }
                if p1.has(ArcadePad::BTN2) || t1[0] > 64 {
                    v |= 0x02;
                }
                if p1.has(ArcadePad::START) {
                    v |= 0x10;
                }
                if p2.has(ArcadePad::START) {
                    v |= 0x20;
                }
            }
            WilliamsExtVariant::Blaster => {
                // Low nibble: mux_b (CB2=0 -> INP1, CB2=1 -> INP2=0). High nibble: Start1/Start2.
                if !self.pia0.cb2_out() {
                    if p1.has(ArcadePad::BTN2) || t1[0] > 64 {
                        v |= 0x01;
                    }
                    if p1.has(ArcadePad::BTN1) || t1[1] > 64 {
                        v |= 0x02;
                    }
                    if p1.has(ArcadePad::BTN3) {
                        v |= 0x04;
                    }
                }
                if p1.has(ArcadePad::START) {
                    v |= 0x10;
                }
                if p2.has(ArcadePad::START) {
                    v |= 0x20;
                }
            }
            WilliamsExtVariant::BlasterKit => {
                if p1.has(ArcadePad::BTN2) || t1[0] > 64 {
                    v |= 0x01;
                }
            }
            WilliamsExtVariant::Tshoot => {
                if p1.has(ArcadePad::BTN2) || t1[0] > 64 || self.input.pointer.right {
                    v |= 0x01;
                }
                if p1.has(ArcadePad::BTN3) {
                    v |= 0x02;
                }
                if p1.has(ArcadePad::START) {
                    v |= 0x40;
                }
                if p2.has(ArcadePad::START) {
                    v |= 0x80;
                }
            }
            WilliamsExtVariant::Inferno => {
                if p1.has(ArcadePad::BTN5) || t1[1] > 64 {
                    v |= 0x01;
                }
                if p2.has(ArcadePad::BTN5) || self.input.triggers[1][1] > 64 {
                    v |= 0x02;
                }
                if p1.has(ArcadePad::START) {
                    v |= 0x40;
                }
                if p2.has(ArcadePad::START) {
                    v |= 0x80;
                }
            }
            _ => {}
        }
        v
    }

    /// Reads PIA1 Port A (`IN2`: coins, service, test, DIPs).
    fn read_in2(&self) -> u8 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut v = 0u8;

        match self.variant {
            WilliamsExtVariant::Mayday => {
                // Bit 0 is IP_ACTIVE_LOW (default Auto Up = 1 when inactive).
                if !(self.input.service_active || p1.has(ArcadePad::TEST)) {
                    v |= 0x01;
                }
                if self.input.service_active || p1.has(ArcadePad::TEST) {
                    v |= 0x02;
                }
                if p1.has(ArcadePad::SERVICE) {
                    v |= 0x04;
                }
                if p1.has(ArcadePad::COIN) {
                    v |= 0x10;
                }
                if p2.has(ArcadePad::COIN) {
                    v |= 0x20;
                }
            }
            WilliamsExtVariant::Colony7 => {
                // Bit 0 = 3 lives DIP default.
                v |= 0x01;
                if p1.has(ArcadePad::COIN) || p2.has(ArcadePad::COIN) {
                    v |= 0x10;
                }
            }
            WilliamsExtVariant::Jin => {
                // Bits 5..7 default high per williams.cpp `jin` DIPs.
                v |= 0xE0;
                if p1.has(ArcadePad::COIN) {
                    v |= 0x04;
                }
                if p2.has(ArcadePad::COIN) {
                    v |= 0x10;
                }
            }
            WilliamsExtVariant::MysticM
            | WilliamsExtVariant::Tshoot
            | WilliamsExtVariant::Inferno
            | WilliamsExtVariant::Joust2 => {
                if self.input.service_active || p1.has(ArcadePad::TEST) {
                    v |= 0x03;
                }
                if p1.has(ArcadePad::COIN) {
                    v |= 0x08;
                }
                if p2.has(ArcadePad::COIN) {
                    v |= 0x10;
                }
                if p1.has(ArcadePad::SERVICE) {
                    v |= 0x20;
                }
            }
            WilliamsExtVariant::Lottofun => {
                // Bit 0 is Memory Protect switch: high = down (normal play), low = up (CMOS init).
                if !(self.input.service_active || p1.has(ArcadePad::TEST))
                    && self.cmos.iter().any(|&b| (b & 0x0F) != 0)
                {
                    v |= 0x01;
                }
                if self.input.service_active || p1.has(ArcadePad::TEST) {
                    v |= 0x02;
                }
                if p2.has(ArcadePad::COIN) {
                    v |= 0x04;
                }
                if p1.has(ArcadePad::COIN) {
                    v |= 0x10;
                }
            }
            _ => {
                if self.input.service_active || p1.has(ArcadePad::TEST) {
                    v |= 0x03;
                }
                if p1.has(ArcadePad::SERVICE) {
                    v |= 0x04;
                }
                if p1.has(ArcadePad::COIN) {
                    v |= 0x10;
                }
                if p2.has(ArcadePad::COIN) {
                    v |= 0x20;
                }
            }
        }
        v
    }

    /// Reads Speed Ball extra PIA3 Port A (`IN3`) and Port B (`IN4`).
    fn read_spdball_in3_in4(&self) -> (u8, u8) {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut in3 = 0u8;
        let mut in4 = 0u8;
        if p1.has(ArcadePad::UP) || self.input.axes[0][1] > 8000 {
            in3 |= 0x01;
        }
        if p1.has(ArcadePad::DOWN) || self.input.axes[0][1] < -8000 {
            in3 |= 0x02;
        }
        if p2.has(ArcadePad::UP) || self.input.axes[1][1] > 8000 {
            in3 |= 0x04;
        }
        if p2.has(ArcadePad::DOWN) || self.input.axes[1][1] < -8000 {
            in3 |= 0x08;
        }
        if p1.has(ArcadePad::BTN1) || self.input.triggers[0][1] > 64 {
            in3 |= 0x10;
        }
        if p2.has(ArcadePad::BTN1) || self.input.triggers[1][1] > 64 {
            in3 |= 0x40;
        }

        if p1.has(ArcadePad::LEFT) || self.input.axes[0][0] < -8000 {
            in4 |= 0x01;
        }
        if p1.has(ArcadePad::RIGHT) || self.input.axes[0][0] > 8000 {
            in4 |= 0x02;
        }
        if p2.has(ArcadePad::LEFT) || self.input.axes[1][0] < -8000 {
            in4 |= 0x04;
        }
        if p2.has(ArcadePad::RIGHT) || self.input.axes[1][0] > 8000 {
            in4 |= 0x08;
        }
        if p1.has(ArcadePad::START) {
            in4 |= 0x40;
        }
        if p2.has(ArcadePad::START) {
            in4 |= 0x80;
        }
        (in3, in4)
    }

    #[inline]
    fn video_counter_r(&self) -> u8 {
        if self.variant.is_gen2() {
            self.scanline as u8
        } else if self.scanline < 256 {
            (self.scanline as u8) & 0xFC
        } else {
            0xFC
        }
    }

    #[inline]
    fn read_cmos(&self, offset: usize) -> u8 {
        self.cmos[offset % self.cmos.len()] | 0xF0
    }

    #[inline]
    fn write_cmos(&mut self, offset: usize, val: u8) {
        let len = self.cmos.len();
        self.cmos[offset % len] = val | 0xF0;
    }

    fn dispatch_sound_write(&mut self, ev: PiaEvent) {
        if self.variant.is_gen2() {
            if let Some(cmd) = ev.port_b {
                self.sync_sound();
                self.sound.write_command_gen2_pa(cmd);
                if let Some(obg) = self.s11_obg.as_mut() {
                    obg.write_data(cmd);
                }
            }
            if let Some(cb2) = ev.cb2 {
                self.sync_sound();
                self.sound.write_gen2_ca1(cb2);
            }
            if let Some(ca2) = ev.ca2
                && self.s11_obg.is_some()
            {
                self.sync_sound();
                if let Some(obg) = self.s11_obg.as_mut() {
                    obg.write_ctrl(ca2);
                }
            }
            return;
        }

        if let Some(cmd) = ev.port_b {
            self.sync_sound();
            match self.variant {
                WilliamsExtVariant::Playball => {
                    self.sound.write_command_raw_pb(cmd);
                }
                WilliamsExtVariant::SinistarCockpit => {
                    self.sound.write_command_gen1(cmd);
                    if let Some(sb) = self.sound_b.as_mut() {
                        sb.write_command_gen1(cmd);
                    }
                }
                WilliamsExtVariant::Blaster => {
                    let l_data = cmd | 0x80;
                    let r_data = ((cmd >> 1) & 0x40) | (cmd & 0x3F) | 0x80;
                    self.sound.write_command_raw_pb(l_data);
                    if let Some(sb) = self.sound_b.as_mut() {
                        sb.write_command_raw_pb(r_data);
                    }
                }
                _ => {
                    self.sound.write_command_gen1(cmd);
                }
            }
        }
    }

    fn cpu_read(&mut self, addr: u16) -> u8 {
        if self.variant.is_defender_family() {
            self.defender_read(addr)
        } else if self.variant.is_blaster() {
            self.blaster_read(addr)
        } else if self.variant.is_gen2() {
            self.gen2_read(addr)
        } else {
            self.standard_read(addr)
        }
    }

    fn cpu_write(&mut self, addr: u16, val: u8) {
        if self.variant.is_defender_family() {
            self.defender_write(addr, val);
        } else if self.variant.is_blaster() {
            self.blaster_write(addr, val);
        } else if self.variant.is_gen2() {
            self.gen2_write(addr, val);
        } else {
            self.standard_write(addr, val);
        }
    }

    fn defender_read(&mut self, addr: u16) -> u8 {
        if matches!(self.variant, WilliamsExtVariant::Mayday) && (addr == 0xA190 || addr == 0xA191)
        {
            return self.vram[0xA193 + usize::from(addr - 0xA190)];
        }
        match addr {
            0x0000..=0xBFFF => self.vram[usize::from(addr)],
            0xC000..=0xCFFF => {
                if self.defender_bank == 0 {
                    match addr {
                        0xC400..=0xC7FF => self.read_cmos(usize::from(addr & 0x00FF)),
                        0xC800..=0xCBFF => self.video_counter_r(),
                        0xCC00..=0xCFFF => {
                            let masked = addr & 0x001F;
                            if masked < 4 {
                                let in2 = self.read_in2();
                                self.pia1.read(masked, Some(in2), None).0
                            } else if masked < 8 {
                                let in0 = self.read_in0();
                                let in1 = self.read_in1();
                                self.pia0.read(masked - 4, Some(in0), Some(in1)).0
                            } else {
                                0xFF
                            }
                        }
                        _ => 0xFF,
                    }
                } else {
                    let bank_idx = usize::from(self.defender_bank - 1);
                    let rom_off = bank_idx * 0x1000 + usize::from(addr & 0x0FFF);
                    if bank_idx < 9 && rom_off < self.banked_rom.len() {
                        self.banked_rom[rom_off]
                    } else {
                        0xFF
                    }
                }
            }
            0xD000..=0xFFFF => {
                let off = usize::from(addr - 0xD000);
                if off < self.main_rom.len() { self.main_rom[off] } else { 0xFF }
            }
        }
    }

    fn defender_write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0xBFFF => self.vram[usize::from(addr)] = val,
            0xC000..=0xCFFF => {
                if self.defender_bank == 0 {
                    match addr {
                        0xC000..=0xC3FF => {
                            if addr == 0xC3FF {
                                // Watchdog reset (0x39).
                            } else if (addr & 0x0010) == 0 {
                                self.palette_ram[usize::from(addr & 0x000F)] = val;
                            } else {
                                self.cocktail = (val & 0x01) != 0;
                            }
                        }
                        0xC400..=0xC7FF => self.write_cmos(usize::from(addr & 0x00FF), val),
                        0xCC00..=0xCFFF => {
                            let masked = addr & 0x001F;
                            if masked < 4 {
                                let ev = self.pia1.write(masked, val);
                                self.dispatch_sound_write(ev);
                            } else if masked < 8 {
                                let _ = self.pia0.write(masked - 4, val);
                            }
                        }
                        _ => {}
                    }
                }
            }
            0xD000..=0xDFFF => {
                self.defender_bank = val & 0x0F;
            }
            _ => {}
        }
    }

    fn standard_read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x8FFF => {
                if self.rom_enable {
                    self.main_rom[usize::from(addr)]
                } else {
                    self.vram[usize::from(addr)]
                }
            }
            0x9000..=0xBFFF => self.vram[usize::from(addr)],
            0xC800..=0xC803 if matches!(self.variant, WilliamsExtVariant::Spdball) => {
                self.trackball_pos[usize::from(addr - 0xC800)] as u8
            }
            0xC800..=0xC8FF => {
                let masked = addr & 0x000F;
                if (4..=7).contains(&masked) {
                    let in0 = self.read_in0();
                    let in1 = self.read_in1();
                    self.pia0.read(masked - 4, Some(in0), Some(in1)).0
                } else if (8..=11).contains(&masked)
                    && matches!(self.variant, WilliamsExtVariant::Spdball)
                {
                    let (in3, in4) = self.read_spdball_in3_in4();
                    self.pia3.read(masked - 8, Some(in3), Some(in4)).0
                } else if (12..=15).contains(&masked) {
                    let in2 = self.read_in2();
                    self.pia1.read(masked - 12, Some(in2), None).0
                } else {
                    0xFF
                }
            }
            0xCB00..=0xCBFF => self.video_counter_r(),
            0xCC00..=0xCFFF => self.read_cmos(usize::from(addr - 0xCC00)),
            0xD000..=0xDFFF => {
                if self.variant.has_d000_ram() {
                    self.d000_ram[usize::from(addr - 0xD000)]
                } else {
                    self.main_rom[usize::from(addr)]
                }
            }
            0xE000..=0xFFFF => self.main_rom[usize::from(addr)],
            _ => 0xFF,
        }
    }

    fn standard_write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0xBFFF => self.vram[usize::from(addr)] = val,
            0xC000..=0xC3FF => {
                self.palette_ram[usize::from(addr & 0x000F)] = val;
            }
            0xC800..=0xC8FF => {
                let masked = addr & 0x000F;
                if (4..=7).contains(&masked) {
                    let ev = self.pia0.write(masked - 4, val);
                    if matches!(self.variant, WilliamsExtVariant::Lottofun)
                        && let Some(pb) = ev.port_b
                    {
                        self.ticket_motor = (pb & 0x80) == 0;
                    }
                } else if (8..=11).contains(&masked)
                    && matches!(self.variant, WilliamsExtVariant::Spdball)
                {
                    let _ = self.pia3.write(masked - 8, val);
                } else if (12..=15).contains(&masked) {
                    let ev = self.pia1.write(masked - 12, val);
                    self.dispatch_sound_write(ev);
                }
            }
            0xC900..=0xC9FF => {
                self.rom_enable = (val & 0x01) != 0;
                self.cocktail = (val & 0x02) != 0;
                if self.variant.is_sinistar() {
                    self.blitter.set_window_enable((val & 0x04) != 0);
                }
            }
            0xCA00..=0xCAFF if self.variant.has_blitter() => {
                let reg = (addr & 0x07) as u8;
                if reg == 0 {
                    let mut blitter = std::mem::replace(
                        &mut self.blitter,
                        WilliamsBlitter::new(false, 0xC000, None),
                    );
                    let halt = blitter.execute(val, self);
                    self.blitter = blitter;
                    self.blitter_halt_cycles = self.blitter_halt_cycles.saturating_add(halt);
                } else {
                    self.blitter.write_reg(reg, val);
                }
            }
            0xCC00..=0xCFFF => self.write_cmos(usize::from(addr - 0xCC00), val),
            0xD000..=0xDFFF if self.variant.has_d000_ram() => {
                self.d000_ram[usize::from(addr - 0xD000)] = val;
            }
            _ => {}
        }
    }

    fn blaster_read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x3FFF => {
                if self.rom_enable {
                    let off =
                        0x10000 + usize::from(self.rom_bank & 0x0F) * 0x4000 + usize::from(addr);
                    if off < self.main_rom.len() { self.main_rom[off] } else { 0xFF }
                } else {
                    self.vram[usize::from(addr)]
                }
            }
            0x4000..=0x8FFF => {
                if self.rom_enable {
                    self.main_rom[usize::from(addr)]
                } else {
                    self.vram[usize::from(addr)]
                }
            }
            0x9000..=0xBFFF => self.vram[usize::from(addr)],
            0xC800..=0xC8FF => {
                let masked = addr & 0x000F;
                if (4..=7).contains(&masked) {
                    let in0 = self.read_in0();
                    let in1 = self.read_in1();
                    self.pia0.read(masked - 4, Some(in0), Some(in1)).0
                } else if (12..=15).contains(&masked) {
                    let in2 = self.read_in2();
                    self.pia1.read(masked - 12, Some(in2), None).0
                } else {
                    0xFF
                }
            }
            0xCB00..=0xCBFF => self.video_counter_r(),
            0xCC00..=0xCFFF => self.read_cmos(usize::from(addr - 0xCC00)),
            0xD000..=0xFFFF => self.main_rom[usize::from(addr)],
            _ => 0xFF,
        }
    }

    fn blaster_write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0xBFFF => self.vram[usize::from(addr)] = val,
            0xC000..=0xC3FF => {
                self.palette_ram[usize::from(addr & 0x000F)] = val;
            }
            0xC800..=0xC8FF => {
                let masked = addr & 0x000F;
                if (4..=7).contains(&masked) {
                    let _ = self.pia0.write(masked - 4, val);
                } else if (12..=15).contains(&masked) {
                    let ev = self.pia1.write(masked - 12, val);
                    self.dispatch_sound_write(ev);
                }
            }
            0xC900..=0xC93F => {
                self.rom_enable = (val & 0x01) != 0;
                self.cocktail = (val & 0x02) != 0;
                self.blitter.set_window_enable((val & 0x04) != 0);
            }
            0xC940..=0xC97F => {
                self.blitter.set_remap_index(val);
            }
            0xC980..=0xC9BF => {
                self.rom_bank = val & 0x0F;
            }
            0xC9C0..=0xC9FF => {
                self.blaster_video_control = val;
            }
            0xCA00..=0xCAFF => {
                let reg = (addr & 0x07) as u8;
                if reg == 0 {
                    let mut blitter = std::mem::replace(
                        &mut self.blitter,
                        WilliamsBlitter::new(true, 0x9700, None),
                    );
                    let halt = blitter.execute(val, self);
                    self.blitter = blitter;
                    self.blitter_halt_cycles = self.blitter_halt_cycles.saturating_add(halt);
                } else {
                    self.blitter.write_reg(reg, val);
                }
            }
            0xCC00..=0xCFFF => self.write_cmos(usize::from(addr - 0xCC00), val),
            _ => {}
        }
    }

    fn gen2_read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x7FFF => {
                if self.rom_enable {
                    let off =
                        0x10000 + usize::from(self.rom_bank & 0x03) * 0x8000 + usize::from(addr);
                    if off < self.main_rom.len() { self.main_rom[off] } else { 0xFF }
                } else {
                    self.vram[usize::from(addr)]
                }
            }
            0x8000..=0x87FF => {
                if self.gen2_palette_enable {
                    self.gen2_palram[usize::from(addr - 0x8000)]
                } else {
                    self.vram[usize::from(addr)]
                }
            }
            0x8800..=0xBFFF => self.vram[usize::from(addr)],
            0xC000..=0xC7FF => self.gen2_tileram[usize::from(addr - 0xC000)],
            0xC980..=0xC9FF => {
                let masked = addr & 0x000F;
                if masked < 4 {
                    let in2 = self.read_in2();
                    self.pia1.read(masked, Some(in2), None).0
                } else if masked < 8 {
                    let in0 = self.read_in0();
                    let in1 = self.read_in1();
                    self.pia0.read(masked - 4, Some(in0), Some(in1)).0
                } else {
                    0xFF
                }
            }
            0xCBE0..=0xCBEF => self.video_counter_r(),
            0xCC00..=0xCFFF => self.read_cmos(usize::from(addr - 0xCC00)),
            0xD000..=0xDFFF => {
                if self.variant.has_d000_ram() {
                    self.d000_ram[usize::from(addr - 0xD000)]
                } else {
                    self.main_rom[usize::from(addr)]
                }
            }
            0xE000..=0xFFFF => self.main_rom[usize::from(addr)],
            _ => 0xFF,
        }
    }

    fn gen2_write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x7FFF => self.vram[usize::from(addr)] = val,
            0x8000..=0x87FF => {
                if self.gen2_palette_enable {
                    let off = usize::from(addr - 0x8000);
                    self.gen2_palram[off] = val;
                    let lo = self.gen2_palram[off & !1];
                    let hi = self.gen2_palram[off | 1];
                    self.gen2_palette_rgba[off / 2] =
                        calc_gen2_color(lo, hi, self.gen2_gain, self.gen2_offset);
                } else {
                    self.vram[usize::from(addr)] = val;
                }
            }
            0x8800..=0xBFFF => self.vram[usize::from(addr)] = val,
            0xC000..=0xC7FF => self.gen2_tileram[usize::from(addr - 0xC000)] = val,
            0xC800..=0xC87F => match val & 0x03 {
                0 => {
                    self.rom_enable = false;
                    self.gen2_palette_enable = false;
                }
                1 | 2 => {
                    self.rom_bank = (val & 0x06) >> 1;
                    self.rom_enable = true;
                    self.gen2_palette_enable = false;
                }
                _ => {
                    self.rom_bank = (val & 0x04) >> 1;
                    self.rom_enable = true;
                    self.gen2_palette_enable = true;
                }
            },
            0xC880..=0xC8FF => {
                let reg = (addr & 0x07) as u8;
                if reg == 0 {
                    let mut blitter = std::mem::replace(
                        &mut self.blitter,
                        WilliamsBlitter::new(true, 0x9000, None),
                    );
                    let halt = blitter.execute(val, self);
                    self.blitter = blitter;
                    self.blitter_halt_cycles = self.blitter_halt_cycles.saturating_add(halt);
                } else {
                    self.blitter.write_reg(reg, val);
                }
            }
            0xC980..=0xC9FF => {
                let masked = addr & 0x000F;
                if masked < 4 {
                    let ev = self.pia1.write(masked, val);
                    self.dispatch_sound_write(ev);
                } else if masked < 8 {
                    let _ = self.pia0.write(masked - 4, val);
                }
            }
            0xCB00..=0xCB1F => self.gen2_fg_color = val & 0x3F,
            0xCB20..=0xCB3F => self.gen2_bg_color = val,
            0xCB40..=0xCB5F => {
                self.gen2_xscroll = (self.gen2_xscroll & !0x000F)
                    | u16::from((val & 0x80) >> 4)
                    | u16::from(val & 0x07);
            }
            0xCB60..=0xCB7F => {
                self.gen2_xscroll = (self.gen2_xscroll & 0x000F) | (u16::from(val) << 4);
            }
            0xCB80..=0xCB9F => self.cocktail = (val & 0x01) != 0,
            0xCBA0..=0xCBBF => self.blitter.set_window_enable((val & 0x01) != 0),
            0xCC00..=0xCFFF => self.write_cmos(usize::from(addr - 0xCC00), val),
            0xD000..=0xDFFF if self.variant.has_d000_ram() => {
                self.d000_ram[usize::from(addr - 0xD000)] = val;
            }
            _ => {}
        }
    }

    /// Rebuilds the 1024-entry Williams 2nd-Gen RGBA palette after loading a savestate.
    fn rebuild_gen2_palette(&mut self) {
        if !self.variant.is_gen2() {
            return;
        }
        for i in 0..1024usize {
            let lo = self.gen2_palram[i * 2];
            let hi = self.gen2_palram[i * 2 + 1];
            self.gen2_palette_rgba[i] = calc_gen2_color(lo, hi, self.gen2_gain, self.gen2_offset);
        }
    }

    /// Processes one scanline (including Blaster hardware erase-behind even when `render_video` is false).
    fn render_scanline(&mut self, scanline: u16, render_video: bool) {
        let (x0, vis_w, y0, vis_h) = self.variant.vis_rect();
        let src_y = usize::from(scanline);
        if src_y < y0 || src_y >= y0 + vis_h {
            return;
        }
        let dst_y = src_y - y0;

        if self.variant.is_blaster() {
            if src_y == y0 || (self.blaster_video_control & 1) == 0 {
                self.blaster_color0 = self.palette_lut[usize::from(self.vram[0xBB00] ^ 0xFF)];
            }
            let ctrl = self.vram[0xBC00 + src_y];
            if (self.blaster_video_control & ctrl & 1) != 0 {
                self.blaster_color0 =
                    self.palette_lut[usize::from(self.vram[0xBB00 + src_y] ^ 0xFF)];
            }
            let erase_behind = (self.blaster_video_control & ctrl & 2) != 0;

            let col_start = x0 / 2;
            let pair_count = vis_w / 2;

            if !render_video {
                if erase_behind {
                    for pair in 0..pair_count {
                        let vram_off = (col_start + pair) * 256 + src_y;
                        self.vram[vram_off] = 0;
                    }
                }
                return;
            }

            let mut pens = [[0u8; 4]; 16];
            for i in 0..16 {
                pens[i] = self.palette_lut[usize::from(self.palette_ram[i])];
            }
            let bg = [
                self.blaster_color0[0] | pens[0][0],
                self.blaster_color0[1] | pens[0][1],
                self.blaster_color0[2] | pens[0][2],
                0xFF,
            ];

            let rgba = self.framebuffer.rgba_mut();
            let row_base = dst_y * vis_w * 4;
            for pair in 0..pair_count {
                let vram_off = (col_start + pair) * 256 + src_y;
                let pix = self.vram[vram_off];
                if erase_behind {
                    self.vram[vram_off] = 0;
                }
                let p0 = if (pix & 0xF0) != 0 { pens[usize::from(pix >> 4)] } else { bg };
                let p1 = if (pix & 0x0F) != 0 { pens[usize::from(pix & 0x0F)] } else { bg };
                let off = row_base + pair * 8;
                rgba[off..off + 4].copy_from_slice(&p0);
                rgba[off + 4..off + 8].copy_from_slice(&p1);
            }
            return;
        }

        if !render_video {
            return;
        }

        if self.variant.is_gen2() {
            self.render_gen2_scanline(src_y, dst_y, x0, vis_w);
            return;
        }

        let mut pens = [[0u8; 4]; 16];
        for i in 0..16 {
            pens[i] = self.palette_lut[usize::from(self.palette_ram[i])];
        }

        let rgba = self.framebuffer.rgba_mut();
        let row_base = dst_y * vis_w * 4;
        let col_start = x0 / 2;
        let pair_count = vis_w / 2;

        for pair in 0..pair_count {
            let vram_off = (col_start + pair) * 256 + src_y;
            let pix = self.vram[vram_off];
            let p0 = pens[usize::from(pix >> 4)];
            let p1 = pens[usize::from(pix & 0x0F)];
            let off = row_base + pair * 8;
            rgba[off..off + 4].copy_from_slice(&p0);
            rgba[off + 4..off + 8].copy_from_slice(&p1);
        }
    }

    fn render_gen2_scanline(&mut self, src_y: usize, dst_y: usize, x0: usize, vis_w: usize) {
        let scroll_x =
            usize::from((self.gen2_xscroll & 7) + ((self.gen2_xscroll >> 3) * 6)).wrapping_sub(2);
        let tile_row = (src_y >> 4) & 15;
        let tile_y = src_y & 15;
        let mask = self.gen2_tile_count.saturating_sub(1);
        let fg_bank = if matches!(self.variant, WilliamsExtVariant::MysticM) {
            mysticm_color_decode(self.gen2_fg_color, 1, src_y as u16)
        } else {
            usize::from(self.gen2_fg_color & 0x3F)
        };

        let rgba = self.framebuffer.rgba_mut();
        let row_base = dst_y * vis_w * 4;

        // 1. Background 24x16 tilemap layer
        if self.gen2_tile_count > 0 {
            for dx in 0..vis_w {
                let map_x = (x0 + dx + scroll_x) % (128 * 24);
                let col = map_x / 24;
                let tx_raw = map_x % 24;
                let tile_idx = col * 16 + tile_row;
                let data = usize::from(self.gen2_tileram[tile_idx]);
                let code = data & mask;
                let flip_x = (data & !mask) != 0;
                let tx = if flip_x { 23 - tx_raw } else { tx_raw };
                let pix = self.gen2_tiles[code * 24 * 16 + tile_y * 24 + tx];

                let color_bank = match self.variant {
                    WilliamsExtVariant::MysticM => {
                        mysticm_color_decode(self.gen2_bg_color, 0, ((tile_idx << 4) & 0xFF) as u16)
                            & 0x3F
                    }
                    WilliamsExtVariant::Joust2 => usize::from(self.gen2_bg_color & 0x3F),
                    _ => usize::from(self.gen2_bg_color & 0x38) | ((tile_idx >> 1) & 7),
                };
                let pal_idx = (color_bank * 16 + usize::from(pix)) & 1023;
                let off = row_base + dx * 4;
                rgba[off..off + 4].copy_from_slice(&self.gen2_palette_rgba[pal_idx]);
            }
        }

        // 2. Foreground 4bpp VRAM layer (color 0 transparent)
        let col_start = x0 / 2;
        let pair_count = vis_w / 2;
        for pair in 0..pair_count {
            let vram_off = (col_start + pair) * 256 + src_y;
            let pix = self.vram[vram_off];
            let hi = pix >> 4;
            let lo = pix & 0x0F;
            let off = row_base + pair * 8;
            if hi != 0 {
                let idx = (fg_bank * 16 + usize::from(hi)) & 1023;
                rgba[off..off + 4].copy_from_slice(&self.gen2_palette_rgba[idx]);
            }
            if lo != 0 {
                let idx = (fg_bank * 16 + usize::from(lo)) & 1023;
                rgba[off + 4..off + 8].copy_from_slice(&self.gen2_palette_rgba[idx]);
            }
        }
    }

    fn render_full_frame(&mut self) {
        let (_, _, y0, vis_h) = self.variant.vis_rect();
        // Avoid triggering Blaster erase-behind during savestate reload re-render.
        let saved_ctrl = self.blaster_video_control;
        self.blaster_video_control &= !0x02;
        for line in y0..(y0 + vis_h) {
            self.render_scanline(line as u16, true);
        }
        self.blaster_video_control = saved_ctrl;
    }

    fn update_main_cpu_interrupts(&self, cpu: &mut Cpu6809) {
        match self.variant {
            WilliamsExtVariant::MysticM => {
                cpu.set_firq(self.pia0.irq_a());
                cpu.set_irq(self.pia0.irq_b() || self.pia1.irq());
            }
            WilliamsExtVariant::Tshoot => {
                cpu.set_firq(false);
                cpu.set_irq(self.pia0.irq() || self.pia1.irq());
            }
            _ => {
                cpu.set_firq(false);
                cpu.set_irq(self.pia1.irq());
            }
        }
    }
}

struct WilliamsExtBus<'a> {
    board: &'a mut WilliamsExtBoard,
}

impl BlitterBus for WilliamsExtBoard {
    fn read_cpu(&mut self, addr: u16) -> u8 {
        self.cpu_read(addr)
    }

    fn read_vram(&self, addr: u16) -> u8 {
        self.vram[usize::from(addr)]
    }

    fn write_cpu(&mut self, addr: u16, val: u8) {
        self.cpu_write(addr, val);
    }
}

impl Bus6809 for WilliamsExtBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        self.board.cpu_read(addr)
    }

    fn write(&mut self, addr: u16, val: u8) {
        self.board.cpu_write(addr, val);
    }

    fn idle(&mut self, _cycles: u32) {}
}

impl ArcadeDriver for WilliamsExtBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.rom_set
    }

    fn hardware_summary(&self) -> String {
        let (_, w, _, h) = self.variant.vis_rect();
        let blitter = if self.variant.is_sc2_blitter() {
            " + SC2 Blitter"
        } else if self.variant.has_blitter() {
            " + SC1 Blitter"
        } else {
            ""
        };
        let audio = if self.s11_obg.is_some() {
            " + S11 OBG (YM2151 + HC55516)"
        } else if self.variant.has_cvsd() && self.sound_b.is_some() {
            " + HC55516 CVSD + Dual 6808 Cockpit Audio"
        } else if self.variant.has_cvsd() {
            " + HC55516 CVSD Speech"
        } else if self.sound_b.is_some() {
            " + Dual 6808 Stereo Audio"
        } else {
            ""
        };
        format!(
            "Williams Extended: MC6809E @ 1 MHz + MC6808 + MC1408 DAC{audio}{blitter} ({w}x{h})"
        )
    }

    fn reset(&mut self) {
        self.vram.fill(0);
        self.d000_ram.fill(0);
        self.palette_ram.fill(0);
        self.gen2_tileram.fill(0);
        self.gen2_palram.fill(0);
        self.gen2_palette_rgba.fill([0, 0, 0, 0xFF]);
        self.defender_bank = 0;
        self.rom_bank = 0;
        self.rom_enable = false;
        self.gen2_palette_enable = false;
        self.cocktail = false;
        self.blaster_video_control = 0;
        self.blaster_color0 = [0, 0, 0, 0xFF];
        self.gen2_fg_color = 0;
        self.gen2_bg_color = 0;
        self.gen2_xscroll = 0;
        self.scanline = 0;
        self.dial_pos = 0;
        self.trackball_pos = [0; 4];
        self.gun_pos = [32.0, 32.0];
        self.ticket_motor = false;
        self.ticket_timer = 0;
        self.ticket_line = false;
        self.main_cycles_in_frame = 0;
        self.sound_cycles_in_frame = 0;
        self.sound_b_cycles_in_frame = 0;
        self.s11_cycles_in_frame = 0;
        self.blitter_halt_cycles = 0;
        self.main_cycle_debt = 0;
        self.total_cycles = 0;
        self.audio_sample_frac = 0;

        self.pia0.reset();
        self.pia1.reset();
        self.pia3.reset();
        self.blitter.reset();
        self.sound.reset();
        if let Some(sb) = self.sound_b.as_mut() {
            sb.reset();
        }
        if let Some(obg) = self.s11_obg.as_mut() {
            obg.reset();
        }

        let mut cpu = std::mem::take(&mut self.cpu);
        {
            let mut bus = WilliamsExtBus { board: self };
            cpu.reset(&mut bus);
        }
        self.cpu = cpu;

        self.framebuffer.clear([0, 0, 0, 0xFF]);
        self.audio_mixer.reset();
        self.frame_count = 0;
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.input = *input;
        self.update_frame_peripherals();

        self.main_cycles_in_frame = 0;
        self.sound_cycles_in_frame = 0;
        self.sound_b_cycles_in_frame = 0;
        self.s11_cycles_in_frame = 0;
        self.sound.begin_frame();
        if let Some(sb) = self.sound_b.as_mut() {
            sb.begin_frame();
        }
        if let Some(obg) = self.s11_obg.as_mut() {
            obg.begin_frame();
        }

        let total_scanlines = self.variant.total_scanlines();
        let main_cycles_per_frame = u32::from(total_scanlines) * CYCLES_PER_SCANLINE;
        self.audio_sample_frac += u64::from(DEFAULT_SAMPLE_RATE) * u64::from(main_cycles_per_frame);
        let samples_this_frame = (self.audio_sample_frac / MAIN_CLOCK_HZ) as usize;
        self.audio_sample_frac %= MAIN_CLOCK_HZ;

        let speed_pct = u32::from(self.config.cpu_speed_percent.clamp(50, 400) as u16);
        let line_cycles = u64::from((CYCLES_PER_SCANLINE * speed_pct) / 100);
        // The frame starts as VBLANK starts (`williams.cpp` set_raw: line 247, 248 on the second
        // generation), on the E-clock's grid; the scan line timers fire as the beam reaches them.
        let vblank_start = if self.variant.is_gen2() { 248 } else { 247 };
        let (fstart, fend) =
            crate::frame::bounds(self.total_cycles, line_cycles * u64::from(total_scanlines));
        for i in 0..total_scanlines {
            let line = (vblank_start + i) % total_scanlines;
            self.scanline = line;

            if self.variant.is_gen2() {
                if (line & 31) == 0 && line != 256 {
                    let bit5 = (line & 32) != 0;
                    let _ = self.pia0.set_cb1(bit5);
                    let _ = self.pia1.set_ca1(bit5);
                }
                // /ENDSCREEN: high from line 8, low from line 254 (`endscreen_callback`).
                if line == 8 {
                    let _ = self.pia0.set_ca1(true);
                } else if line == 254 {
                    let _ = self.pia0.set_ca1(false);
                }
            } else {
                // VA11 timer fires every 32 scanlines (except 256) into PIA1 CB1.
                if (line & 31) == 0 && line != 256 {
                    let _ = self.pia1.set_cb1((line & 32) != 0);
                }
                // COUNT240 timer sets PIA1 CA1 high at line 240 and clears at line 0.
                if line == 0 {
                    let _ = self.pia1.set_ca1(false);
                } else if line == 240 {
                    let _ = self.pia1.set_ca1(true);
                }
            }

            let target = if i + 1 == total_scanlines {
                fend
            } else {
                crate::frame::at(fstart, u64::from(i + 1) * line_cycles)
            };
            let mut cpu = std::mem::take(&mut self.cpu);
            while self.total_cycles < target {
                self.update_main_cpu_interrupts(&mut cpu);
                self.blitter_halt_cycles = 0;
                let ran = {
                    let mut bus = WilliamsExtBus { board: self };
                    cpu.step(&mut bus)
                };
                let total_ran = ran.saturating_add(self.blitter_halt_cycles);
                self.total_cycles += u64::from(total_ran);
            }
            self.update_main_cpu_interrupts(&mut cpu);
            self.cpu = cpu;
            self.main_cycles_in_frame =
                u32::try_from(self.total_cycles as i64 - fstart - 1).unwrap_or(0);
            self.sync_sound();

            self.render_scanline(line, render_video);
        }

        // Flush remaining sound cycles to the exact frame boundary.
        self.main_cycles_in_frame = main_cycles_per_frame;
        self.sync_sound();

        if render_audio {
            self.audio_mixer.begin_frame(samples_this_frame);
            if let Some(sb) = self.sound_b.as_ref() {
                let left = self.sound.audio();
                let right = sb.audio();
                let frames = left.len().min(right.len());
                self.stereo_scratch.clear();
                self.stereo_scratch.reserve(frames * 2);
                if matches!(self.variant, WilliamsExtVariant::SinistarCockpit) {
                    // Sinistar cockpit: primary board (DAC + CVSD speech) front + secondary board rear.
                    for i in 0..frames {
                        let f = i32::from(left[i]);
                        let r = i32::from(right[i]);
                        let l = ((f * 200 + r * 120) >> 8).clamp(-32768, 32767) as i16;
                        let ri = ((f * 160 + r * 160) >> 8).clamp(-32768, 32767) as i16;
                        self.stereo_scratch.push(l);
                        self.stereo_scratch.push(ri);
                    }
                } else {
                    // Blaster: true stereo left + right 6808 boards.
                    for i in 0..frames {
                        self.stereo_scratch.push(left[i]);
                        self.stereo_scratch.push(right[i]);
                    }
                }
                self.audio_mixer.mix_resampled_stereo(&self.stereo_scratch, 256);
            } else {
                self.audio_mixer.mix_resampled_mono(self.sound.audio(), 256);
            }
            if let Some(obg) = self.s11_obg.as_ref() {
                self.audio_mixer.mix_resampled_stereo(obg.audio_stereo(), 220);
            }
            let _ = self.audio_mixer.finish_frame(false);
        }
        self.frame_count += 1;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame {
            width: self.framebuffer.width(),
            height: self.framebuffer.height(),
            rgba: self.framebuffer.rgba(),
        }
    }

    fn audio_samples(&self) -> &[i16] {
        self.audio_mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn fast_boot_frames(&self) -> usize {
        420
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.vram)
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.cmos)
    }

    fn load_nvram(&mut self, data: &[u8]) {
        let len = data.len().min(self.cmos.len());
        self.cmos[..len].copy_from_slice(&data[..len]);
        for b in &mut self.cmos {
            *b |= 0xF0;
        }
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"WLEX", 2, |io, v| {
            self.cpu.state(io);
            self.pia0.state(io);
            self.pia1.state(io);
            self.pia3.state(io);
            self.blitter.state(io);
            self.sound.state(io);
            if let Some(sb) = self.sound_b.as_mut() {
                sb.state(io);
            }
            if let Some(obg) = self.s11_obg.as_mut() {
                obg.state(io);
            }
            self.vram.state(io);
            self.d000_ram.state(io);
            self.cmos.state(io);
            self.palette_ram.state(io);
            self.gen2_tileram.state(io);
            self.gen2_palram.state(io);
            self.defender_bank.state(io);
            self.rom_bank.state(io);
            self.rom_enable.state(io);
            self.gen2_palette_enable.state(io);
            self.cocktail.state(io);
            self.blaster_video_control.state(io);
            self.blaster_color0.state(io);
            self.gen2_fg_color.state(io);
            self.gen2_bg_color.state(io);
            self.gen2_xscroll.state(io);
            self.scanline.state(io);
            self.dial_pos.state(io);
            self.trackball_pos.state(io);
            self.gun_pos[0].state(io);
            self.gun_pos[1].state(io);
            self.ticket_motor.state(io);
            self.ticket_timer.state(io);
            self.ticket_line.state(io);
            self.main_cycles_in_frame.state(io);
            self.sound_cycles_in_frame.state(io);
            self.sound_b_cycles_in_frame.state(io);
            self.s11_cycles_in_frame.state(io);
            self.blitter_halt_cycles.state(io);
            self.main_cycle_debt.state(io);
            self.audio_sample_frac.state(io);
            self.audio_mixer.state(io);
            self.frame_count.state(io);
            if v >= 2 {
                self.total_cycles.state(io);
            }
        });
        if io.loading() {
            self.rebuild_gen2_palette();
            self.render_full_frame();
        }
    }
}
