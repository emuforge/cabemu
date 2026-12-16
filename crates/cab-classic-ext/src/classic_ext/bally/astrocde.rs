//! Bally Astrocade arcade board driver (`seawolf2`, `ebases`, `spacezap`, `wow`, `gorf`,
//! `robby`, `profpac`, `demndrgn`, `tenpindx`).
//!
//! Hardware architecture follows audited BSD-3-Clause MAME `mame0289` sources
//! (`src/mame/bally/astrocde.cpp`, `src/mame/bally/astrocde_v.cpp`,
//! `src/devices/sound/astrocde.cpp`).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::astrocde_sound::{ASTROCADE_SOUND_HZ, AstrocadeSound, Seawolf2Sound, VotraxSc01};
use super::mcr_common::trackball_delta;
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Bally Astrocade arcade systems.
pub const DRIVER_ID: &str = "bally_astrocde";

const ASTROCADE_CLOCK_HZ: f64 = 14_318_181.0 / 2.0;
const CPU_HZ: u64 = ASTROCADE_SOUND_HZ;
const TOTAL_W: usize = 455;
const TOTAL_H: usize = 262;
const VIS_W: usize = 352;
const VIS_H: usize = 240;
const REFRESH_HZ: f64 = ASTROCADE_CLOCK_HZ / ((TOTAL_W * TOTAL_H) as f64);
const VERT_OFFSET: i32 = 22;
const HORZ_OFFSET: i32 = 16;
const RNG_PERIOD: usize = (1 << 17) - 1;

const AC_SOUND_PRESENT: u8 = 0x01;
const AC_LIGHTPEN_INTS: u8 = 0x02;
const AC_STARS: u8 = 0x04;
const AC_MONITOR_BW: u8 = 0x08;

/// Seawolf II Gray-code periscope positional lookup table (`astrocde.cpp`).
const SEAWOLF2_CONTROLLER_TABLE: [u8; 64] = [
    0x20, 0x21, 0x23, 0x22, 0x26, 0x27, 0x25, 0x24, 0x2C, 0x2D, 0x2F, 0x2E, 0x2A, 0x2B, 0x29, 0x28,
    0x38, 0x39, 0x3B, 0x3A, 0x3E, 0x3F, 0x3D, 0x3C, 0x34, 0x35, 0x37, 0x36, 0x32, 0x33, 0x31, 0x30,
    0x10, 0x11, 0x13, 0x12, 0x16, 0x17, 0x15, 0x14, 0x1C, 0x1D, 0x1F, 0x1E, 0x1A, 0x1B, 0x19, 0x18,
    0x08, 0x09, 0x0B, 0x0A, 0x0E, 0x0F, 0x0D, 0x0C, 0x04, 0x05, 0x07, 0x06, 0x02, 0x03, 0x01, 0x00,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AstrocadeGame {
    Seawolf2,
    Ebases,
    SpaceZap,
    Wow,
    WowGerman,
    Gorf,
    GorfForeign,
    Robby,
    ProfPac,
    DemnDrgn,
    TenPinDx,
}

impl AstrocadeGame {
    fn from_shortname(name: &str) -> Self {
        match name {
            "seawolf2" => Self::Seawolf2,
            "ebases" => Self::Ebases,
            "spacezap" => Self::SpaceZap,
            "wow" => Self::Wow,
            "wowg" => Self::WowGerman,
            "gorf" | "gorfpgm1" | "gorfirec" => Self::Gorf,
            "gorfpgm1f" | "gorfpgm1g" => Self::GorfForeign,
            "robby" => Self::Robby,
            "profpac" => Self::ProfPac,
            "demndrgn" => Self::DemnDrgn,
            "tenpindx" => Self::TenPinDx,
            _ => Self::Gorf,
        }
    }

    const fn is_16color(self) -> bool {
        matches!(self, Self::ProfPac | Self::DemnDrgn | Self::TenPinDx)
    }

    const fn has_pattern_board(self) -> bool {
        !matches!(self, Self::Seawolf2 | Self::Ebases)
    }

    const fn has_stereo_sound(self) -> bool {
        matches!(
            self,
            Self::Wow
                | Self::WowGerman
                | Self::Gorf
                | Self::GorfForeign
                | Self::Robby
                | Self::ProfPac
        )
    }

    const fn has_votrax(self) -> bool {
        matches!(self, Self::Wow | Self::WowGerman | Self::Gorf | Self::GorfForeign)
    }

    const fn video_config(self) -> u8 {
        match self {
            Self::Seawolf2 | Self::DemnDrgn | Self::TenPinDx => 0,
            Self::Ebases | Self::SpaceZap => AC_SOUND_PRESENT | AC_MONITOR_BW,
            Self::Wow | Self::WowGerman | Self::Gorf | Self::GorfForeign => {
                AC_SOUND_PRESENT | AC_LIGHTPEN_INTS | AC_STARS
            }
            Self::Robby | Self::ProfPac => AC_SOUND_PRESENT,
        }
    }
}

/// Builds the 512-entry Astrocade YUV palette (32 hues x 16 luminance levels for star/sparkle).
fn build_astrocade_palette() -> [[u8; 4]; 512] {
    let mut pal = [[0u8; 4]; 512];
    for color in 0..32usize {
        let angle = (color as f64 / 32.0) * std::f64::consts::TAU;
        let ry = if color != 0 { (0.75 * angle.sin()) as f32 } else { 0.0 };
        let by = if color != 0 { (1.15 * angle.cos()) as f32 } else { 0.0 };
        for luma in 0..16usize {
            let y = luma as f32 / 15.0;
            let r = ((ry + y) * 255.0).clamp(0.0, 255.0) as u8;
            let g = (((y - 0.299 * (ry + y) - 0.114 * (by + y)) / 0.587) * 255.0).clamp(0.0, 255.0)
                as u8;
            let b = ((by + y) * 255.0).clamp(0.0, 255.0) as u8;
            pal[color * 16 + luma] = [r, g, b, 0xFF];
        }
    }
    pal
}

/// Builds the 4096-entry 12-bit RGB resistor palette used by Professor Pac-Man / Demons & Dragons.
fn build_profpac_palette() -> Vec<[u8; 4]> {
    let mut pal = vec![[0u8; 4]; 4096];
    for (i, entry) in pal.iter_mut().enumerate() {
        let r = (((i >> 8) & 0x0F) * 0x11) as u8;
        let g = (((i >> 4) & 0x0F) * 0x11) as u8;
        let b = ((i & 0x0F) * 0x11) as u8;
        *entry = [r, g, b, 0xFF];
    }
    pal
}

/// Builds the deterministic 17-bit LFSR sparkle/star table (`init_sparklestar` in `astrocde_v.cpp`).
fn build_sparklestar_table() -> Vec<u8> {
    let mut tbl = vec![0u8; RNG_PERIOD];
    let mut shiftreg = 0u32;
    for slot in &mut tbl {
        let newbit = ((shiftreg >> 12) ^ !shiftreg) & 1;
        shiftreg = (shiftreg >> 1) | (newbit << 16);
        let mut v = ((((shiftreg >> 4) & 1) << 3)
            | (((shiftreg >> 12) & 1) << 2)
            | (((shiftreg >> 16) & 1) << 1)
            | ((shiftreg >> 8) & 1)) as u8;
        if (shiftreg & 0xFF) == 0xFE {
            v |= 0x10;
        }
        *slot = v;
    }
    tbl
}

/// Bally Astrocade arcade board driver.
pub struct AstrocadeDriver {
    desc: &'static RomSetDesc,
    game: AstrocadeGame,
    video_config: u8,
    main_cpu: Z80Cpu,
    main_rom: Vec<u8>,
    banks_rom: Vec<u8>,
    eprom_rom: Vec<u8>,
    videoram: Vec<u8>,
    profpac_vram: Vec<u16>,
    work_ram: [u8; 0x4000],
    nvram: [u8; 0x800],
    ram_write_enable: bool,
    bank4000: u8,
    bank8000: u8,
    // Video & interrupt registers
    colors: [u8; 8],
    colorsplit: i32,
    bgdata: u8,
    vblank: i32,
    video_mode: u8,
    interrupt_enable: u8,
    interrupt_vector: u8,
    interrupt_scanline: u8,
    vertical_feedback: u8,
    horizontal_feedback: u8,
    irq_pending: bool,
    irq_vector: u8,
    // Function generator (Magic chip)
    fg_expand_color: [u8; 2],
    fg_control: u8,
    fg_expand_count: u8,
    fg_rotate_count: u8,
    fg_rotate_data: [u8; 4],
    fg_shift_prev: u8,
    fg_intercept: u8,
    // Pattern board blitter
    pat_source: u16,
    pat_mode: u8,
    pat_dest: u16,
    pat_skip: u8,
    pat_width: u8,
    pat_height: u8,
    // 16-color video board (Prof Pac / Demons & Dragons / Ten Pin)
    pp_palette: [u16; 16],
    pp_colormap: [u8; 4],
    pp_intercept: u8,
    pp_vispage: usize,
    pp_readpage: usize,
    pp_readshift: u8,
    pp_writepage: usize,
    pp_writemode: u8,
    pp_writemask: u16,
    // Sparkle/starfield & audio
    sparkle: [u8; 4],
    sparklestar: Vec<u8>,
    sound0: AstrocadeSound,
    sound1: AstrocadeSound,
    votrax: VotraxSc01,
    seawolf2_snd: Seawolf2Sound,
    // Input / analog state
    input_select: u8,
    trackball_last: u8,
    tb_pos: [f32; 4],
    seawolf_pos: [f32; 2],
    // Palettes & output
    pal_astro: [[u8; 4]; 512],
    pal_profpac: Vec<[u8; 4]>,
    frame_number: u64,
    config: DriverConfig,
    mixer: AudioMixer,
    frame_rgba: Vec<u8>,
}

/// Creates a Bally Astrocade arcade board driver from a loaded ROM set.
///
/// # Errors
/// Returns an error if the `"maincpu"` ROM region is missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let main_rom = rom_set
        .region("maincpu")
        .ok_or_else(|| {
            format!("Astrocade set '{}' missing 'maincpu' region", rom_set.desc.shortname)
        })?
        .to_vec();
    let game = AstrocadeGame::from_shortname(rom_set.desc.shortname);
    let video_config = game.video_config();
    let banks_rom = rom_set.region("banks").unwrap_or(&[]).to_vec();
    let eprom_rom = rom_set.region("epromboard").unwrap_or(&[]).to_vec();

    let sparklestar =
        if (video_config & AC_STARS) != 0 { build_sparklestar_table() } else { Vec::new() };
    let profpac_vram = if game.is_16color() { vec![0u16; 0x4000 * 4] } else { Vec::new() };
    let pal_profpac = if game.is_16color() { build_profpac_palette() } else { Vec::new() };

    let mut drv = AstrocadeDriver {
        desc: rom_set.desc,
        game,
        video_config,
        main_cpu: crate::z80::power_on(),
        main_rom,
        banks_rom,
        eprom_rom,
        videoram: vec![0u8; 0x4000],
        profpac_vram,
        work_ram: [0u8; 0x4000],
        nvram: [0u8; 0x800],
        ram_write_enable: false,
        bank4000: 0,
        bank8000: 0,
        colors: [0; 8],
        colorsplit: 0,
        bgdata: 0,
        vblank: 204,
        video_mode: 1,
        interrupt_enable: 0,
        interrupt_vector: 0,
        interrupt_scanline: 0,
        vertical_feedback: 0,
        horizontal_feedback: 0,
        irq_pending: false,
        irq_vector: 0,
        fg_expand_color: [0; 2],
        fg_control: 0,
        fg_expand_count: 0,
        fg_rotate_count: 0,
        fg_rotate_data: [0; 4],
        fg_shift_prev: 0,
        fg_intercept: 0,
        pat_source: 0,
        pat_mode: 0,
        pat_dest: 0,
        pat_skip: 0,
        pat_width: 0,
        pat_height: 0,
        pp_palette: [0; 16],
        pp_colormap: [0; 4],
        pp_intercept: 0,
        pp_vispage: 0,
        pp_readpage: 0,
        pp_readshift: 0,
        pp_writepage: 0,
        pp_writemode: 0,
        pp_writemask: 0xFFFF,
        sparkle: [0; 4],
        sparklestar,
        sound0: AstrocadeSound::new(),
        sound1: AstrocadeSound::new(),
        votrax: VotraxSc01::new(),
        seawolf2_snd: Seawolf2Sound::default(),
        input_select: 0,
        trackball_last: 0,
        tb_pos: [0.0; 4],
        seawolf_pos: [31.0; 2],
        pal_astro: build_astrocade_palette(),
        pal_profpac,
        frame_number: 0,
        config: *config,
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        frame_rgba: vec![0u8; VIS_W * VIS_H * 4],
    };
    drv.reset();
    Ok(Box::new(drv))
}

impl AstrocadeDriver {
    #[inline]
    fn vpos_to_astrocade(scanline: i32) -> i32 {
        let mut s = scanline - VERT_OFFSET;
        if s < 0 {
            s += TOTAL_H as i32;
        }
        s
    }

    fn update_analog(&mut self, input: &FrameInput) {
        let sens = f32::from(self.config.analog_sensitivity_pct).clamp(25.0, 300.0) / 100.0;
        match self.game {
            AstrocadeGame::Seawolf2 => {
                for p in 0..2 {
                    let pad = input.pads[p];
                    let lx = f32::from(input.axes[p][0]) / 32767.0;
                    let mut d = if lx.abs() > 0.15 { lx * 2.0 } else { 0.0 };
                    if pad.has(ArcadePad::LEFT) {
                        d -= 1.2;
                    }
                    if pad.has(ArcadePad::RIGHT) {
                        d += 1.2;
                    }
                    if p == 0 {
                        d += input.pointer.dx * 0.25;
                    }
                    self.seawolf_pos[p] = (self.seawolf_pos[p] + d * sens).clamp(0.0, 63.0);
                }
            }
            AstrocadeGame::Ebases | AstrocadeGame::DemnDrgn => {
                let (dx0, dy0) = trackball_delta(input, 0, true);
                let (dx1, dy1) = trackball_delta(input, 1, true);
                self.tb_pos[0] = (self.tb_pos[0] + dx0 * sens).rem_euclid(256.0);
                self.tb_pos[1] = (self.tb_pos[1] + dy0 * sens).rem_euclid(256.0);
                self.tb_pos[2] = (self.tb_pos[2] + dx1 * sens).rem_euclid(256.0);
                self.tb_pos[3] = (self.tb_pos[3] + dy1 * sens).rem_euclid(256.0);
            }
            _ => {}
        }
    }

    fn read_handle(&self, which: usize, input: &FrameInput) -> u8 {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let free = self.config.free_play;
        let service = input.service_active || p1.has(ArcadePad::TEST);

        match self.game {
            AstrocadeGame::Seawolf2 => match which & 3 {
                0 => {
                    let pos = (self.seawolf_pos[1] as usize).min(63);
                    let mut v = SEAWOLF2_CONTROLLER_TABLE[pos];
                    if p2.has(ArcadePad::BTN1) {
                        v |= 0x80;
                    }
                    v
                }
                1 => {
                    let pos = (self.seawolf_pos[0] as usize).min(63);
                    let mut v = SEAWOLF2_CONTROLLER_TABLE[pos];
                    if p1.has(ArcadePad::BTN1) || input.pointer.left {
                        v |= 0x80;
                    }
                    v
                }
                2 => {
                    let mut v = 0x00u8;
                    if p1.has(ArcadePad::COIN) {
                        v |= 0x01;
                    }
                    if p1.has(ArcadePad::START) {
                        v |= 0x02;
                    }
                    if p2.has(ArcadePad::START) {
                        v |= 0x04;
                    }
                    v
                }
                _ => {
                    let mut v = 0x49u8; // 1C_1C, 2P enabled, Color monitor
                    if !service {
                        v |= 0x80;
                    }
                    v
                }
            },
            AstrocadeGame::Ebases => match which & 3 {
                0 => {
                    let mut v = 0x33u8;
                    if p2.has(ArcadePad::BTN1) {
                        v &= !0x01;
                    }
                    if p1.has(ArcadePad::BTN1) {
                        v &= !0x02;
                    }
                    if p1.has(ArcadePad::START) {
                        v &= !0x10;
                    }
                    if p2.has(ArcadePad::START) {
                        v &= !0x20;
                    }
                    v
                }
                1 => {
                    let mut v = 0x07u8;
                    if p1.has(ArcadePad::COIN) {
                        v &= !0x01;
                    }
                    if p2.has(ArcadePad::COIN) {
                        v &= !0x02;
                    }
                    v
                }
                2 => 0x00,
                _ => {
                    let cur = self.tb_pos[usize::from(self.input_select & 3)] as u8;
                    cur.wrapping_sub(self.trackball_last)
                }
            },
            AstrocadeGame::SpaceZap => match which & 3 {
                0 => {
                    let mut v = 0xFFu8;
                    if p1.has(ArcadePad::COIN) {
                        v &= !0x01;
                    }
                    if p2.has(ArcadePad::COIN) {
                        v &= !0x02;
                    }
                    if service {
                        v &= !0x08;
                    }
                    if p1.has(ArcadePad::START) {
                        v &= !0x10;
                    }
                    if p2.has(ArcadePad::START) {
                        v &= !0x20;
                    }
                    v
                }
                1 => {
                    let mut v = 0xFFu8;
                    if p2.has(ArcadePad::UP) {
                        v &= !0x01;
                    }
                    if p2.has(ArcadePad::DOWN) {
                        v &= !0x02;
                    }
                    if p2.has(ArcadePad::LEFT) {
                        v &= !0x04;
                    }
                    if p2.has(ArcadePad::RIGHT) {
                        v &= !0x08;
                    }
                    if p2.has(ArcadePad::BTN1) {
                        v &= !0x10;
                    }
                    v
                }
                2 => {
                    let mut v = 0xFFu8;
                    if p1.has(ArcadePad::UP) {
                        v &= !0x01;
                    }
                    if p1.has(ArcadePad::DOWN) {
                        v &= !0x02;
                    }
                    if p1.has(ArcadePad::LEFT) {
                        v &= !0x04;
                    }
                    if p1.has(ArcadePad::RIGHT) {
                        v &= !0x08;
                    }
                    if p1.has(ArcadePad::BTN1) {
                        v &= !0x10;
                    }
                    v
                }
                _ => 0xFF,
            },
            AstrocadeGame::Wow | AstrocadeGame::WowGerman => match which & 3 {
                0 => {
                    let mut v = 0xFFu8;
                    if p1.has(ArcadePad::COIN) {
                        v &= !0x01;
                    }
                    if p2.has(ArcadePad::COIN) {
                        v &= !0x02;
                    }
                    if service {
                        v &= !0x08;
                    }
                    if p1.has(ArcadePad::START) {
                        v &= !0x20;
                    }
                    if p2.has(ArcadePad::START) {
                        v &= !0x40;
                    }
                    v
                }
                1 => {
                    let mut v = 0xEFu8; // bit 4 BTN2 active high
                    if p2.has(ArcadePad::UP) {
                        v &= !0x01;
                    }
                    if p2.has(ArcadePad::DOWN) {
                        v &= !0x02;
                    }
                    if p2.has(ArcadePad::LEFT) {
                        v &= !0x04;
                    }
                    if p2.has(ArcadePad::RIGHT) {
                        v &= !0x08;
                    }
                    if p2.has(ArcadePad::BTN2) {
                        v |= 0x10;
                    }
                    if p2.has(ArcadePad::BTN1) {
                        v &= !0x20;
                    }
                    v
                }
                2 => {
                    let mut v = 0x6Fu8; // bit 4 active high, bit 7 = Votrax AR (active high)
                    if p1.has(ArcadePad::UP) {
                        v &= !0x01;
                    }
                    if p1.has(ArcadePad::DOWN) {
                        v &= !0x02;
                    }
                    if p1.has(ArcadePad::LEFT) {
                        v &= !0x04;
                    }
                    if p1.has(ArcadePad::RIGHT) {
                        v &= !0x08;
                    }
                    if p1.has(ArcadePad::BTN2) {
                        v |= 0x10;
                    }
                    if p1.has(ArcadePad::BTN1) {
                        v &= !0x20;
                    }
                    if self.votrax.request() {
                        v |= 0x80;
                    }
                    v
                }
                _ => {
                    let mut dsw = 0xEFu8; // 3 lives, bonus, demo sounds always on
                    if self.game == AstrocadeGame::WowGerman {
                        dsw &= !0x08;
                    }
                    if free {
                        dsw &= !0x40;
                    }
                    dsw
                }
            },
            AstrocadeGame::Gorf | AstrocadeGame::GorfForeign => match which & 3 {
                0 => {
                    let mut v = 0xFFu8; // Upright (bit 6 = 1), Speech ON (bit 7 = 1)
                    if p1.has(ArcadePad::COIN) {
                        v &= !0x01;
                    }
                    if p2.has(ArcadePad::COIN) {
                        v &= !0x02;
                    }
                    if service {
                        v &= !0x04;
                    }
                    if p1.has(ArcadePad::START) {
                        v &= !0x10;
                    }
                    if p2.has(ArcadePad::START) {
                        v &= !0x20;
                    }
                    v
                }
                1 => {
                    let mut v = 0xFFu8;
                    if p2.has(ArcadePad::UP) {
                        v &= !0x01;
                    }
                    if p2.has(ArcadePad::DOWN) {
                        v &= !0x02;
                    }
                    if p2.has(ArcadePad::LEFT) {
                        v &= !0x04;
                    }
                    if p2.has(ArcadePad::RIGHT) {
                        v &= !0x08;
                    }
                    if p2.has(ArcadePad::BTN1) {
                        v &= !0x10;
                    }
                    v
                }
                2 => {
                    let mut v = 0x7Fu8; // bit 7 = Votrax AR (active high)
                    if p1.has(ArcadePad::UP) {
                        v &= !0x01;
                    }
                    if p1.has(ArcadePad::DOWN) {
                        v &= !0x02;
                    }
                    if p1.has(ArcadePad::LEFT) {
                        v &= !0x04;
                    }
                    if p1.has(ArcadePad::RIGHT) {
                        v &= !0x08;
                    }
                    if p1.has(ArcadePad::BTN1) {
                        v &= !0x10;
                    }
                    if self.votrax.request() {
                        v |= 0x80;
                    }
                    v
                }
                _ => {
                    let mut dsw = 0xEFu8; // 3 lives, bonus, demo sounds ON
                    if self.game == AstrocadeGame::GorfForeign {
                        dsw &= !0x08;
                    }
                    if free {
                        dsw &= !0x40;
                    }
                    dsw
                }
            },
            AstrocadeGame::Robby => match which & 3 {
                0 => {
                    let mut v = 0xFFu8;
                    if p1.has(ArcadePad::COIN) {
                        v &= !0x01;
                    }
                    if p2.has(ArcadePad::COIN) {
                        v &= !0x02;
                    }
                    if service {
                        v &= !0x08;
                    }
                    if p1.has(ArcadePad::START) {
                        v &= !0x20;
                    }
                    if p2.has(ArcadePad::START) {
                        v &= !0x40;
                    }
                    v
                }
                1 => {
                    let mut v = 0xFFu8;
                    if p2.has(ArcadePad::UP) {
                        v &= !0x01;
                    }
                    if p2.has(ArcadePad::DOWN) {
                        v &= !0x02;
                    }
                    if p2.has(ArcadePad::LEFT) {
                        v &= !0x04;
                    }
                    if p2.has(ArcadePad::RIGHT) {
                        v &= !0x08;
                    }
                    if p2.has(ArcadePad::BTN1) {
                        v &= !0x20;
                    }
                    v
                }
                2 => {
                    let mut v = 0xFFu8;
                    if p1.has(ArcadePad::UP) {
                        v &= !0x01;
                    }
                    if p1.has(ArcadePad::DOWN) {
                        v &= !0x02;
                    }
                    if p1.has(ArcadePad::LEFT) {
                        v &= !0x04;
                    }
                    if p1.has(ArcadePad::RIGHT) {
                        v &= !0x08;
                    }
                    if p1.has(ArcadePad::BTN1) {
                        v &= !0x20;
                    }
                    v
                }
                _ => {
                    let mut dsw = 0xFFu8;
                    if free {
                        dsw &= !0x04;
                    }
                    dsw
                }
            },
            AstrocadeGame::ProfPac => match which & 3 {
                0 => {
                    let mut v = 0x3Fu8;
                    if p1.has(ArcadePad::COIN) {
                        v &= !0x01;
                    }
                    if p2.has(ArcadePad::COIN) {
                        v &= !0x02;
                    }
                    if service {
                        v &= !0x04;
                    }
                    if p1.has(ArcadePad::START) {
                        v &= !0x10;
                    }
                    if p2.has(ArcadePad::START) {
                        v &= !0x20;
                    }
                    v
                }
                1 => {
                    let mut v = 0x77u8;
                    if p2.has(ArcadePad::BTN1) {
                        v &= !0x01;
                    }
                    if p2.has(ArcadePad::BTN2) {
                        v &= !0x02;
                    }
                    if p2.has(ArcadePad::BTN3) {
                        v &= !0x04;
                    }
                    if p1.has(ArcadePad::BTN1) {
                        v &= !0x10;
                    }
                    if p1.has(ArcadePad::BTN2) {
                        v &= !0x20;
                    }
                    if p1.has(ArcadePad::BTN3) {
                        v &= !0x40;
                    }
                    v
                }
                2 => 0x00,
                _ => 0x03,
            },
            AstrocadeGame::DemnDrgn | AstrocadeGame::TenPinDx => match which & 3 {
                0 => {
                    let mut v = 0xFFu8;
                    if p1.has(ArcadePad::COIN) {
                        v &= !0x01;
                    }
                    if p2.has(ArcadePad::COIN) {
                        v &= !0x02;
                    }
                    if service {
                        v &= !0x04;
                    }
                    if p1.has(ArcadePad::START) {
                        v &= !0x10;
                    }
                    if p2.has(ArcadePad::START) {
                        v &= !0x20;
                    }
                    v
                }
                1 => {
                    let cur = self.tb_pos[usize::from(self.input_select & 1)] as u8;
                    cur.wrapping_sub(self.trackball_last)
                }
                _ => 0x00,
            },
        }
    }

    fn profpac_videoram_r(&self, offset: usize) -> u8 {
        let word =
            self.profpac_vram[self.pp_readpage * 0x4000 + (offset & 0x3FFF)] >> self.pp_readshift;
        (((word >> 6) & 0xC0) | ((word >> 4) & 0x30) | ((word >> 2) & 0x0C) | (word & 0x03)) as u8
    }

    fn profpac_videoram_w(&mut self, offset: usize, data: u8) {
        let idx = self.pp_writepage * 0x4000 + (offset & 0x3FFF);
        let oldbits = self.profpac_vram[idx];
        let newbits = (u16::from(self.pp_colormap[usize::from((data >> 6) & 3)]) << 12)
            | (u16::from(self.pp_colormap[usize::from((data >> 4) & 3)]) << 8)
            | (u16::from(self.pp_colormap[usize::from((data >> 2) & 3)]) << 4)
            | u16::from(self.pp_colormap[usize::from(data & 3)]);

        let mut result = match self.pp_writemode & 3 {
            0 => newbits,
            1 => newbits ^ oldbits,
            2 => {
                let mut r = 0u16;
                for shift in [0u32, 4, 8, 12] {
                    let mask = 0xFu16 << shift;
                    r |= if (newbits & mask) == 0 { oldbits & mask } else { newbits & mask };
                }
                r
            }
            _ => {
                let mut r = 0u16;
                for shift in [0u32, 4, 8, 12] {
                    let mask = 0xFu16 << shift;
                    r |= if (oldbits & mask) != 0 { oldbits & mask } else { newbits & mask };
                }
                r
            }
        };

        result = (result & self.pp_writemask) | (oldbits & !self.pp_writemask);
        self.profpac_vram[idx] = result;

        for shift in [0u32, 4, 8, 12] {
            let ob = (oldbits >> shift) & 0x0F;
            let nb = (newbits >> shift) & 0x0F;
            if (ob == 2 && (nb & 8) != 0) || (ob == 3 && (nb & 0xC) == 4) {
                self.pp_intercept |= 0x01;
            }
            if nb != 0 && (ob & 0xC) == 4 {
                self.pp_intercept |= 0x02;
            }
            if nb != 0 && (ob & 8) != 0 {
                self.pp_intercept |= 0x04;
            }
        }
    }

    fn mem_read(&mut self, addr: u16) -> u8 {
        match self.game {
            AstrocadeGame::Seawolf2 => match addr {
                0x0000..=0x1FFF => self.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
                0x4000..=0x7FFF => self.videoram[usize::from(addr - 0x4000)],
                0xC000..=0xC3FF => self.work_ram[usize::from(addr - 0xC000)],
                _ => 0xFF,
            },
            AstrocadeGame::Ebases => match addr {
                0x0000..=0x3FFF => self.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
                0x4000..=0x7FFF => self.videoram[usize::from(addr - 0x4000)],
                _ => 0xFF,
            },
            AstrocadeGame::SpaceZap => match addr {
                0x0000..=0x3FFF => self.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
                0x4000..=0x7FFF => self.videoram[usize::from(addr - 0x4000)],
                0xD000..=0xD03F => {
                    self.ram_write_enable = false;
                    self.nvram[usize::from(addr - 0xD000)]
                }
                0xD040..=0xD7FF => self.work_ram[usize::from(addr - 0xD000)],
                _ => 0xFF,
            },
            AstrocadeGame::Wow
            | AstrocadeGame::WowGerman
            | AstrocadeGame::Gorf
            | AstrocadeGame::GorfForeign => match addr {
                0x0000..=0x3FFF => self.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
                0x4000..=0x7FFF => self.videoram[usize::from(addr - 0x4000)],
                0x8000..=0xCFFF => self.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
                0xD000..=0xD03F => {
                    self.ram_write_enable = false;
                    self.nvram[usize::from(addr - 0xD000)]
                }
                0xD040..=0xDFFF => self.work_ram[usize::from(addr - 0xD000)],
                _ => 0xFF,
            },
            AstrocadeGame::Robby => match addr {
                0x0000..=0x3FFF => self.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
                0x4000..=0x7FFF => self.videoram[usize::from(addr - 0x4000)],
                0x8000..=0xDFFF => self.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
                0xE000..=0xE1FF => {
                    self.ram_write_enable = false;
                    self.nvram[usize::from(addr - 0xE000)]
                }
                0xE200..=0xE7FF => self.nvram[usize::from(addr - 0xE000)],
                0xE800..=0xFFFF => self.work_ram[usize::from(addr - 0xE000)],
            },
            AstrocadeGame::ProfPac | AstrocadeGame::DemnDrgn | AstrocadeGame::TenPinDx => {
                match addr {
                    0x0000..=0x3FFF => {
                        self.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF)
                    }
                    0x4000..=0x7FFF => {
                        let off = usize::from(addr - 0x4000);
                        match self.bank4000 {
                            0 => self.profpac_videoram_r(off),
                            1 => self.banks_rom.get(0x08000 + off).copied().unwrap_or(0xFF),
                            2 => self.banks_rom.get(0x10000 + off).copied().unwrap_or(0xFF),
                            3 => self.banks_rom.get(0x18000 + off).copied().unwrap_or(0xFF),
                            b if (4..44).contains(&b) => {
                                let ep_off = usize::from(b - 4) * 0x4000 + off;
                                self.eprom_rom.get(ep_off).copied().unwrap_or(0xFF)
                            }
                            _ => 0xFF,
                        }
                    }
                    0x8000..=0xBFFF => {
                        let off = usize::from(self.bank8000 & 3) * 0x8000
                            + 0x4000
                            + usize::from(addr - 0x8000);
                        self.banks_rom.get(off).copied().unwrap_or(0xFF)
                    }
                    0xC000..=0xDFFF => {
                        self.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF)
                    }
                    0xE000..=0xE1FF if self.game != AstrocadeGame::DemnDrgn => {
                        self.ram_write_enable = false;
                        self.nvram[usize::from(addr - 0xE000)]
                    }
                    0xE000..=0xE7FF => self.nvram[usize::from(addr - 0xE000)],
                    0xE800..=0xFFFF => self.work_ram[usize::from(addr - 0xE000)],
                }
            }
        }
    }

    fn mem_write(&mut self, addr: u16, val: u8) {
        if addr < 0x4000 {
            self.funcgen_write(usize::from(addr), val);
            return;
        }
        if addr < 0x8000 {
            let off = usize::from(addr - 0x4000);
            if self.game.is_16color() {
                self.profpac_videoram_w(off, val);
            } else {
                self.videoram[off] = val;
            }
            return;
        }
        match self.game {
            AstrocadeGame::Seawolf2 => {
                if (0xC000..=0xC3FF).contains(&addr) {
                    self.work_ram[usize::from(addr - 0xC000)] = val;
                }
            }
            AstrocadeGame::SpaceZap => match addr {
                0xD000..=0xD03F => {
                    if self.ram_write_enable {
                        self.nvram[usize::from(addr - 0xD000)] = val;
                    }
                    self.ram_write_enable = false;
                }
                0xD040..=0xD7FF => self.work_ram[usize::from(addr - 0xD000)] = val,
                _ => {}
            },
            AstrocadeGame::Wow
            | AstrocadeGame::WowGerman
            | AstrocadeGame::Gorf
            | AstrocadeGame::GorfForeign => match addr {
                0xD000..=0xD03F => {
                    if self.ram_write_enable {
                        self.nvram[usize::from(addr - 0xD000)] = val;
                    }
                    self.ram_write_enable = false;
                }
                0xD040..=0xDFFF => self.work_ram[usize::from(addr - 0xD000)] = val,
                _ => {}
            },
            AstrocadeGame::Robby => match addr {
                0xE000..=0xE1FF => {
                    if self.ram_write_enable {
                        self.nvram[usize::from(addr - 0xE000)] = val;
                    }
                    self.ram_write_enable = false;
                }
                0xE200..=0xE7FF => self.nvram[usize::from(addr - 0xE000)] = val,
                0xE800..=0xFFFF => self.work_ram[usize::from(addr - 0xE000)] = val,
                _ => {}
            },
            AstrocadeGame::ProfPac | AstrocadeGame::DemnDrgn | AstrocadeGame::TenPinDx => {
                match addr {
                    0xE000..=0xE1FF if self.game != AstrocadeGame::DemnDrgn => {
                        if self.ram_write_enable {
                            self.nvram[usize::from(addr - 0xE000)] = val;
                        }
                        self.ram_write_enable = false;
                    }
                    0xE000..=0xE7FF => self.nvram[usize::from(addr - 0xE000)] = val,
                    0xE800..=0xFFFF => self.work_ram[usize::from(addr - 0xE000)] = val,
                    _ => {}
                }
            }
            AstrocadeGame::Ebases => {}
        }
    }

    fn funcgen_write(&mut self, offset: usize, mut data: u8) {
        // Expansion
        if (self.fg_control & 0x08) != 0 {
            self.fg_expand_count ^= 1;
            data >>= 4 * self.fg_expand_count;
            data = (self.fg_expand_color[usize::from((data >> 3) & 1)] << 6)
                | (self.fg_expand_color[usize::from((data >> 2) & 1)] << 4)
                | (self.fg_expand_color[usize::from((data >> 1) & 1)] << 2)
                | self.fg_expand_color[usize::from(data & 1)];
        }
        let prev_data = self.fg_shift_prev;
        self.fg_shift_prev = data;

        // Rotate or Shift
        if (self.fg_control & 0x04) != 0 {
            if (self.fg_rotate_count & 4) == 0 {
                let idx = usize::from(self.fg_rotate_count & 3);
                self.fg_rotate_data[idx] = data;
                self.fg_rotate_count = self.fg_rotate_count.wrapping_add(1);
                return;
            }
            let shift = 2 * (!self.fg_rotate_count & 3);
            self.fg_rotate_count = self.fg_rotate_count.wrapping_add(1);
            data = (((self.fg_rotate_data[3] >> shift) & 3) << 6)
                | (((self.fg_rotate_data[2] >> shift) & 3) << 4)
                | (((self.fg_rotate_data[1] >> shift) & 3) << 2)
                | ((self.fg_rotate_data[0] >> shift) & 3);
        } else {
            let shift = 2 * (self.fg_control & 3);
            if shift != 0 {
                data = (data >> shift) | (prev_data << (8 - shift));
            }
        }

        // Flop
        if (self.fg_control & 0x40) != 0 {
            data = (data >> 6) | ((data >> 2) & 0x0C) | ((data << 2) & 0x30) | (data << 6);
        }

        // OR / XOR & Intercept detection
        if (self.fg_control & 0x30) != 0 {
            let olddata = self.mem_read(0x4000 + offset as u16);
            self.fg_intercept &= 0x0F;
            if (olddata & 0xC0) != 0 && (data & 0xC0) != 0 {
                self.fg_intercept |= 0x11;
            }
            if (olddata & 0x30) != 0 && (data & 0x30) != 0 {
                self.fg_intercept |= 0x22;
            }
            if (olddata & 0x0C) != 0 && (data & 0x0C) != 0 {
                self.fg_intercept |= 0x44;
            }
            if (olddata & 0x03) != 0 && (data & 0x03) != 0 {
                self.fg_intercept |= 0x88;
            }
            if (self.fg_control & 0x10) != 0 {
                data |= olddata;
            } else if (self.fg_control & 0x20) != 0 {
                data ^= olddata;
            }
        }

        self.mem_write(0x4000 + offset as u16, data);
    }

    fn execute_blit(&mut self) -> u32 {
        let mut u13ff = if (self.pat_mode & 0x02) == 0 { 1u8 } else { 0u8 };
        let mut cycles = 0u32;

        loop {
            let mut curwidth = self.pat_width;
            loop {
                let read_addr =
                    if (self.pat_mode & 0x01) == 0 { self.pat_source } else { self.pat_dest };
                let busdata = if curwidth == 0 && (self.pat_mode & 0x08) != 0 {
                    0
                } else {
                    self.mem_read(read_addr)
                };

                if (self.pat_mode & 0x01) == 0 {
                    if u13ff != 0
                        && (self.pat_mode & 0x04) != 0
                        && (curwidth != 0 || (self.pat_mode & 0x08) == 0)
                    {
                        self.pat_source = self.pat_source.wrapping_add(1);
                    }
                    if (self.pat_mode & 0x02) != 0 {
                        u13ff ^= 1;
                    }
                } else if curwidth != 0 {
                    if (self.pat_mode & 0x20) != 0 {
                        self.pat_dest = self.pat_dest.wrapping_add(1);
                    } else {
                        self.pat_dest = self.pat_dest.wrapping_sub(1);
                    }
                }

                let write_addr =
                    if (self.pat_mode & 0x01) != 0 { self.pat_source } else { self.pat_dest };
                self.mem_write(write_addr, busdata);

                if (self.pat_mode & 0x01) == 0 {
                    if curwidth != 0 {
                        if (self.pat_mode & 0x20) != 0 {
                            self.pat_dest = self.pat_dest.wrapping_add(1);
                        } else {
                            self.pat_dest = self.pat_dest.wrapping_sub(1);
                        }
                    }
                } else {
                    if u13ff != 0
                        && (self.pat_mode & 0x04) != 0
                        && (curwidth != 0 || (self.pat_mode & 0x08) == 0)
                    {
                        self.pat_source = self.pat_source.wrapping_add(1);
                    }
                    if (self.pat_mode & 0x02) != 0 {
                        u13ff ^= 1;
                    }
                }

                cycles += 4;
                if curwidth == 0 {
                    break;
                }
                curwidth -= 1;
            }

            let sum = (self.pat_dest & 0xFF) + u16::from(self.pat_skip);
            let carry = sum & 0x100;
            self.pat_dest = (self.pat_dest & 0xFF00) | (sum & 0xFF);
            if (self.pat_mode & 0x10) == 0 {
                self.pat_dest = self.pat_dest.wrapping_add(carry);
            } else {
                self.pat_dest = self.pat_dest.wrapping_sub(carry ^ 0x100);
            }

            if self.pat_height == 0 {
                self.pat_height = 0xFF;
                break;
            }
            self.pat_height -= 1;
        }
        cycles
    }

    fn render_scanline(&mut self, y: usize) {
        if y >= VIS_H {
            return;
        }
        let effy = Self::vpos_to_astrocade(y as i32);
        let row_dst = &mut self.frame_rgba[y * VIS_W * 4..(y + 1) * VIS_W * 4];

        if self.game.is_16color() {
            let mut offset = self.pp_vispage * 0x4000 + ((effy.max(0) as usize) * 80);
            let mut px = 0usize;
            for x in 0..(VIS_W / 4) {
                let effx = x as i32 - HORZ_OFFSET / 4;
                let data = if (0..80).contains(&effx) && effy >= 0 && effy < self.vblank {
                    let v = self.profpac_vram[offset & 0xFFFF];
                    offset += 1;
                    v
                } else {
                    0
                };
                for shift in [12u32, 8, 4, 0] {
                    let pal_idx = usize::from(self.pp_palette[((data >> shift) & 0x0F) as usize]);
                    let rgba = self.pal_profpac[pal_idx & 0xFFF];
                    if px < VIS_W {
                        row_dst[px * 4..px * 4 + 4].copy_from_slice(&rgba);
                        px += 1;
                    }
                }
            }
            return;
        }

        let colormask = if (self.video_config & AC_MONITOR_BW) != 0 { 0usize } else { 0x1F0usize };
        let xystep = usize::from(2 - (self.video_mode & 1));
        let mut offset = ((effy.max(0) as usize) / xystep) * (80 / xystep);

        let has_stars = (self.video_config & AC_STARS) != 0 && !self.sparklestar.is_empty();
        let mut staroffs = if has_stars {
            let sy = if effy < 0 { effy + TOTAL_H as i32 } else { effy } as usize;
            (sy * TOTAL_W) % RNG_PERIOD
        } else {
            0
        };
        let mut sparkleoffs = if has_stars {
            let base = ((self.frame_number as usize).wrapping_mul(TOTAL_W * TOTAL_H)) % RNG_PERIOD;
            (base + y * TOTAL_W) % RNG_PERIOD
        } else {
            0
        };

        let mut px = 0usize;
        let mut x = 0usize;
        while x < VIS_W / 4 {
            let effx = x as i32 - HORZ_OFFSET / 4;
            let color_off = if effx < self.colorsplit { 4usize } else { 0usize };
            let mut data = if (0..80).contains(&effx) && effy >= 0 && effy < self.vblank {
                let v = self.videoram[offset & 0x3FFF];
                offset += 1;
                v
            } else {
                self.bgdata
            };

            for _ in 0..4 {
                let pixdata = usize::from((data >> 6) & 3);
                let mut colordata = usize::from(self.colors[color_off + pixdata]) << 1;
                let mut luma = colordata & 0x0F;

                if has_stars {
                    if self.sparkle[pixdata] == 0 {
                        if pixdata != 0 || (self.sparklestar[staroffs] & 0x10) != 0 {
                            luma = usize::from(self.sparklestar[sparkleoffs] & 0x0F);
                        } else {
                            colordata = 0;
                            luma = 0;
                        }
                    }
                    staroffs += 1;
                    if staroffs >= RNG_PERIOD {
                        staroffs = 0;
                    }
                    sparkleoffs += 1;
                    if sparkleoffs >= RNG_PERIOD {
                        sparkleoffs = 0;
                    }
                }

                let rgba = self.pal_astro[(colordata & colormask) | luma];
                if px < VIS_W {
                    row_dst[px * 4..px * 4 + 4].copy_from_slice(&rgba);
                    px += 1;
                }
                if xystep == 2 && px < VIS_W {
                    row_dst[px * 4..px * 4 + 4].copy_from_slice(&rgba);
                    px += 1;
                }
                data <<= 2;
            }
            x += xystep;
        }
    }
}

struct AstrocadeBus<'a> {
    drv: &'a mut AstrocadeDriver,
    input: &'a FrameInput,
    render_audio: bool,
    last_snd_cycle: u64,
}

impl AstrocadeBus<'_> {
    fn sync_audio(&mut self, at: u64) {
        if at <= self.last_snd_cycle {
            return;
        }
        let delta = (at - self.last_snd_cycle) as u32;
        self.last_snd_cycle = at;
        if (self.drv.video_config & AC_SOUND_PRESENT) != 0 {
            self.drv.sound0.step_cycles(delta, self.render_audio);
            if self.drv.game.has_stereo_sound() {
                self.drv.sound1.step_cycles(delta, self.render_audio);
            }
        }
        if self.drv.game.has_votrax() {
            self.drv.votrax.step_cpu_cycles(delta, self.render_audio);
        }
    }

    fn handle_so_strobe(&mut self, which: u8, high_byte: u8, at: u64) {
        match self.drv.game {
            AstrocadeGame::Wow | AstrocadeGame::WowGerman => {
                if which == 5 {
                    let bit_idx = (high_byte >> 1) & 7;
                    let val = high_byte & 1;
                    if (2..=5).contains(&bit_idx) {
                        self.drv.sparkle[usize::from(bit_idx - 2)] = val;
                    }
                } else if which == 7 {
                    self.sync_audio(at);
                    self.drv.votrax.write_astrocade(high_byte);
                }
            }
            AstrocadeGame::Gorf | AstrocadeGame::GorfForeign => {
                if which == 5 {
                    let bit_idx = (high_byte >> 1) & 7;
                    let val = high_byte & 1;
                    if (2..=5).contains(&bit_idx) {
                        self.drv.sparkle[usize::from(bit_idx - 2)] = val;
                    } else if bit_idx == 6 {
                        self.sync_audio(at);
                        let speech_on = val != 0;
                        self.drv.sound0.set_muted(speech_on);
                        self.drv.votrax.set_muted(!speech_on);
                    }
                } else if which == 7 {
                    self.sync_audio(at);
                    self.drv.votrax.write_astrocade(high_byte);
                }
            }
            AstrocadeGame::DemnDrgn if which == 4 => {
                self.drv.input_select = (high_byte >> 4) & 1;
                self.drv.trackball_last =
                    self.drv.tb_pos[usize::from(self.drv.input_select & 1)] as u8;
            }
            _ => {}
        }
    }
}

impl Z80Bus for AstrocadeBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        self.drv.mem_read(address)
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        self.drv.mem_write(address, value);
    }

    fn input(&mut self, port: u16, at: u64) -> u8 {
        let low = (port & 0xFF) as u8;
        let high = (port >> 8) as u8;

        match low {
            0x00..=0x0F => match low {
                0x08 => {
                    let v = self.drv.fg_intercept;
                    self.drv.fg_intercept = 0;
                    v
                }
                0x0E => self.drv.vertical_feedback,
                0x0F => self.drv.horizontal_feedback,
                _ => 0xFF,
            },
            0x10..=0x1F => {
                if self.drv.game == AstrocadeGame::Seawolf2 {
                    return if low <= 0x13 {
                        self.drv.read_handle(usize::from(low & 3), self.input)
                    } else {
                        0xFF
                    };
                }
                let sub = low & 0x0F;
                if sub < 8 {
                    self.handle_so_strobe(sub, high, at);
                    if self.drv.game.has_votrax() {
                        self.sync_audio(at);
                    }
                    self.drv.read_handle(usize::from(sub & 3), self.input)
                } else if sub >= 0x0C && self.drv.game == AstrocadeGame::DemnDrgn {
                    0x80
                } else {
                    0xFF
                }
            }
            0xC3 if self.drv.game.is_16color() => self.drv.pp_intercept,
            0x60 if self.drv.game == AstrocadeGame::TenPinDx => self.drv.read_handle(0, self.input),
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        if port == 0xA55B && self.drv.game.has_pattern_board() {
            self.drv.ram_write_enable = true;
            return 0;
        }
        let low = (port & 0xFF) as u8;
        let high = (port >> 8) as u8;

        match low {
            0x00..=0x07 => self.drv.colors[usize::from(low)] = value,
            0x08 => self.drv.video_mode = value & 1,
            0x09 => {
                self.drv.colorsplit = 2 * i32::from(value & 0x3F);
                self.drv.bgdata = ((value & 0xC0) >> 6).wrapping_mul(0x55);
            }
            0x0A => self.drv.vblank = i32::from(value),
            0x0B => self.drv.colors[usize::from(high & 7)] = value,
            0x0C => {
                self.drv.fg_control = value;
                self.drv.fg_expand_count = 0;
                self.drv.fg_rotate_count = 0;
                self.drv.fg_shift_prev = 0;
            }
            0x0D => {
                self.drv.interrupt_vector = value;
                self.drv.irq_pending = false;
            }
            0x0E => {
                self.drv.interrupt_enable = value;
                self.drv.irq_pending = false;
            }
            0x0F => {
                self.drv.interrupt_scanline = value;
                self.drv.irq_pending = false;
            }
            0x10..=0x18 if (self.drv.video_config & AC_SOUND_PRESENT) != 0 => {
                self.sync_audio(at);
                self.drv.sound0.write(port, value);
            }
            0x19 => {
                self.drv.fg_expand_color[0] = value & 3;
                self.drv.fg_expand_color[1] = (value >> 2) & 3;
            }
            0x28..=0x2F if self.drv.game == AstrocadeGame::Ebases => {
                self.drv.input_select = value & 3;
                self.drv.trackball_last = self.drv.tb_pos[usize::from(self.drv.input_select)] as u8;
            }
            0x40..=0x5F if self.drv.game == AstrocadeGame::Seawolf2 => match low & 7 {
                0 => self.drv.seawolf2_snd.write_port1(value),
                1 => self.drv.seawolf2_snd.write_port2(value),
                _ => {}
            },
            0x50..=0x58 if self.drv.game.has_stereo_sound() => {
                self.sync_audio(at);
                self.drv.sound1.write(port, value);
            }
            0x78..=0x7E if self.drv.game.has_pattern_board() => match low - 0x78 {
                0 => self.drv.pat_source = (self.drv.pat_source & 0xFF00) | u16::from(value),
                1 => {
                    self.drv.pat_source = (self.drv.pat_source & 0x00FF) | (u16::from(value) << 8);
                }
                2 => {
                    self.drv.pat_mode = value & 0x3F;
                    self.drv.pat_dest &= 0xFF00;
                }
                3 => self.drv.pat_skip = value,
                4 => {
                    let lo = (self.drv.pat_dest.wrapping_add(u16::from(self.drv.pat_skip))) & 0xFF;
                    self.drv.pat_dest = lo | (u16::from(value) << 8);
                }
                5 => self.drv.pat_width = value,
                6 => {
                    self.drv.pat_height = value;
                    return self.drv.execute_blit();
                }
                _ => {}
            },
            0xBF if self.drv.game.is_16color() => {
                self.drv.pp_readpage = usize::from(value & 3);
                self.drv.pp_writepage = usize::from((value >> 2) & 3);
                self.drv.pp_vispage = usize::from((value >> 4) & 3);
            }
            0xC0..=0xC5 if self.drv.game.is_16color() => match low - 0xC0 {
                0 => {
                    let idx = usize::from(value >> 4);
                    self.drv.pp_palette[idx] =
                        (self.drv.pp_palette[idx] & !0x0F00) | (u16::from(value & 0x0F) << 8);
                }
                1 => {
                    let idx = usize::from(value >> 4);
                    self.drv.pp_palette[idx] =
                        (self.drv.pp_palette[idx] & !0x00F0) | (u16::from(value & 0x0F) << 4);
                }
                2 => {
                    let idx = usize::from(value >> 4);
                    self.drv.pp_palette[idx] =
                        (self.drv.pp_palette[idx] & !0x000F) | u16::from(value & 0x0F);
                }
                3 => {
                    self.drv.pp_colormap[usize::from((value >> 4) & 3)] = value & 0x0F;
                    self.drv.pp_intercept = 0;
                }
                4 => {
                    self.drv.pp_readshift = 2 * ((value >> 4) & 1);
                }
                5 => {
                    let m = u16::from(value & 0x0F);
                    self.drv.pp_writemask = (m << 12) | (m << 8) | (m << 4) | m;
                    self.drv.pp_writemode = (value >> 4) & 3;
                }
                _ => {}
            },
            0xF3 if self.drv.game.is_16color() => {
                let bank = (value >> 5) & 3;
                self.drv.bank8000 = bank;
                if self.drv.game == AstrocadeGame::ProfPac && (value & 0x80) != 0 {
                    let ep = value - 0x80;
                    self.drv.bank4000 = if ep < 0x28 { 4 + ep } else { 44 };
                } else {
                    self.drv.bank4000 = bank;
                }
            }
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.drv.irq_pending
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.drv.irq_pending = false;
        self.drv.irq_vector
    }
}

impl ArcadeDriver for AstrocadeDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        if self.game.has_votrax() {
            "Bally Astrocade (Z80 + Magic/Pattern Blitter + Dual Astrocade Audio + Votrax SC-01)"
                .to_owned()
        } else if self.game.is_16color() {
            "Bally Astrocade 16-Color (Z80 + Magic/Pattern Blitter + Dual Astrocade Audio)"
                .to_owned()
        } else {
            "Bally Astrocade (Z80 + Magic Blitter + Astrocade Audio)".to_owned()
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_analog(input);
        self.sound0.begin_frame();
        self.sound1.begin_frame();
        self.votrax.begin_frame();
        self.seawolf2_snd.begin_frame();

        let scaled_hz = (CPU_HZ * u64::from(self.config.cpu_speed_percent.clamp(25, 400))) / 100;
        let frame_cycles = (scaled_hz as f64 / REFRESH_HZ).round() as u64;
        let start_cycle = self.main_cpu.cycles();

        let mut bus = AstrocadeBus { drv: self, input, render_audio, last_snd_cycle: start_cycle };

        for scanline in 0..TOTAL_H {
            if render_video && scanline < VIS_H {
                bus.drv.render_scanline(scanline);
            }

            let astro_line = Self::vpos_to_astrocade(scanline as i32) as u8;
            if astro_line == bus.drv.interrupt_scanline && (bus.drv.interrupt_enable & 0x08) != 0 {
                bus.drv.irq_pending = true;
                bus.drv.irq_vector = bus.drv.interrupt_vector;
            } else if (bus.drv.video_config & AC_LIGHTPEN_INTS) != 0
                && (bus.drv.interrupt_enable & 0x12) != 0
            {
                bus.drv.vertical_feedback = astro_line;
                bus.drv.horizontal_feedback = 8;
                bus.drv.irq_pending = true;
                bus.drv.irq_vector = bus.drv.interrupt_vector & 0xF0;
            }

            let target = start_cycle + ((scanline as u64 + 1) * frame_cycles) / (TOTAL_H as u64);
            let mut cpu = core::mem::replace(&mut bus.drv.main_cpu, crate::z80::power_on());
            cpu.run(&mut bus, target);
            bus.drv.main_cpu = cpu;
            bus.sync_audio(target);

            // Clear one-instruction mode-1 interrupts after scanline slice.
            if (bus.drv.interrupt_enable & 0x04) != 0 || (bus.drv.interrupt_enable & 0x01) != 0 {
                bus.drv.irq_pending = false;
            }
        }

        let end_cycle = start_cycle + frame_cycles;
        bus.sync_audio(end_cycle);

        let stereo_frames = (f64::from(self.mixer.sample_rate()) / REFRESH_HZ).round() as usize;
        self.mixer.begin_frame(stereo_frames);
        if render_audio {
            if self.game == AstrocadeGame::Seawolf2 {
                self.seawolf2_snd.render(stereo_frames, self.mixer.sample_rate());
                self.seawolf2_snd.mix_into(&mut self.mixer, 256);
            } else {
                if (self.video_config & AC_SOUND_PRESENT) != 0 {
                    let gain = if self.game.has_stereo_sound() { 160 } else { 220 };
                    self.sound0.mix_into_panned(&mut self.mixer, gain);
                    if self.game.has_stereo_sound() {
                        self.sound1.mix_into_panned(&mut self.mixer, gain);
                    }
                }
                if self.game.has_votrax() {
                    self.votrax.mix_into(&mut self.mixer, 220);
                }
            }
        }
        let _ = self.mixer.finish_frame(false);
        self.frame_number = self.frame_number.wrapping_add(1);
    }

    fn reset(&mut self) {
        self.main_cpu.reset();
        self.videoram.fill(0);
        self.profpac_vram.fill(0);
        self.work_ram.fill(0);
        self.ram_write_enable = false;
        self.bank4000 = 0;
        self.bank8000 = 0;
        self.colors = [0; 8];
        self.colorsplit = 0;
        self.bgdata = 0;
        self.vblank = 204;
        self.video_mode = 1;
        self.interrupt_enable = 0;
        self.interrupt_vector = 0;
        self.interrupt_scanline = 0;
        self.vertical_feedback = 0;
        self.horizontal_feedback = 0;
        self.irq_pending = false;
        self.irq_vector = 0;
        self.fg_expand_color = [0; 2];
        self.fg_control = 0;
        self.fg_expand_count = 0;
        self.fg_rotate_count = 0;
        self.fg_rotate_data = [0; 4];
        self.fg_shift_prev = 0;
        self.fg_intercept = 0;
        self.pat_source = 0;
        self.pat_mode = 0;
        self.pat_dest = 0;
        self.pat_skip = 0;
        self.pat_width = 0;
        self.pat_height = 0;
        self.pp_palette = [0; 16];
        self.pp_colormap = [0; 4];
        self.pp_intercept = 0;
        self.pp_vispage = 0;
        self.pp_readpage = 0;
        self.pp_readshift = 0;
        self.pp_writepage = 0;
        self.pp_writemode = 0;
        self.pp_writemask = 0xFFFF;
        self.sparkle = [0; 4];
        self.sound0.reset();
        self.sound1.reset();
        self.votrax.reset();
        self.seawolf2_snd.reset();
        self.input_select = 0;
        self.trackball_last = 0;
        self.tb_pos = [0.0; 4];
        self.seawolf_pos = [31.0; 2];
        self.frame_number = 0;
        self.mixer.reset();
        self.frame_rgba.fill(0);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: VIS_W as u32, height: VIS_H as u32, rgba: &self.frame_rgba }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn fast_boot_frames(&self) -> usize {
        30
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"BAST", 1, |io, _| {
            self.main_cpu.state(io);
            for b in &mut self.videoram {
                b.state(io);
            }
            for w in &mut self.profpac_vram {
                w.state(io);
            }
            self.work_ram.state(io);
            self.nvram.state(io);
            self.ram_write_enable.state(io);
            self.bank4000.state(io);
            self.bank8000.state(io);
            self.colors.state(io);
            self.colorsplit.state(io);
            self.bgdata.state(io);
            self.vblank.state(io);
            self.video_mode.state(io);
            self.interrupt_enable.state(io);
            self.interrupt_vector.state(io);
            self.interrupt_scanline.state(io);
            self.vertical_feedback.state(io);
            self.horizontal_feedback.state(io);
            self.irq_pending.state(io);
            self.irq_vector.state(io);
            self.fg_expand_color.state(io);
            self.fg_control.state(io);
            self.fg_expand_count.state(io);
            self.fg_rotate_count.state(io);
            self.fg_rotate_data.state(io);
            self.fg_shift_prev.state(io);
            self.fg_intercept.state(io);
            self.pat_source.state(io);
            self.pat_mode.state(io);
            self.pat_dest.state(io);
            self.pat_skip.state(io);
            self.pat_width.state(io);
            self.pat_height.state(io);
            self.pp_palette.state(io);
            self.pp_colormap.state(io);
            self.pp_intercept.state(io);
            let mut pages =
                [self.pp_vispage as u8, self.pp_readpage as u8, self.pp_writepage as u8];
            pages.state(io);
            if io.loading() {
                self.pp_vispage = usize::from(pages[0] & 3);
                self.pp_readpage = usize::from(pages[1] & 3);
                self.pp_writepage = usize::from(pages[2] & 3);
            }
            self.pp_readshift.state(io);
            self.pp_writemode.state(io);
            self.pp_writemask.state(io);
            self.sparkle.state(io);
            self.sound0.state(io);
            self.sound1.state(io);
            self.votrax.state(io);
            self.seawolf2_snd.state(io);
            self.input_select.state(io);
            self.trackball_last.state(io);
            for f in self.tb_pos.iter_mut().chain(self.seawolf_pos.iter_mut()) {
                let mut bits = f.to_bits();
                bits.state(io);
                if io.loading() {
                    *f = f32::from_bits(bits);
                }
            }
            self.frame_number.state(io);
            self.mixer.state(io);
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.nvram)
    }

    fn load_nvram(&mut self, data: &[u8]) {
        let len = data.len().min(self.nvram.len());
        self.nvram[..len].copy_from_slice(&data[..len]);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram)
    }
}
