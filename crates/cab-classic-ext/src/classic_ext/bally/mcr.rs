//! Bally Midway MCR 1, MCR 2, MCR 3, MCR Monoboard, and MCR Scrolling (`spyhunt`,
//! `crater`, `turbotag`) arcade board driver.
//!
//! Hardware architecture follows audited BSD-3-Clause MAME `mame0289` sources
//! (`src/mame/bally/mcr.cpp`, `src/mame/bally/mcr_m.cpp`, `src/mame/bally/mcr_v.cpp`,
//! `src/mame/bally/mcr3.cpp`, `src/mame/bally/mcr3_v.cpp`).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::mcr_common::{
    Adc0844, Z80Ctc, decode_mcr_bg_tiles, decode_mcr_sprites, decode_spyhunt_alpha_tiles,
    decode_spyhunt_bg_tiles, mcr_rbg333_to_rgba, mcr_rbg444_to_rgba, racing_brake, racing_gas,
    racing_steer, spinner_delta, trackball_delta,
};
use super::sound::{
    M68K_SOUND_CPU_HZ, M68kDacBoard, SNT_CPU_HZ, SSIO_CPU_HZ, SquawkAndTalk, SsioBoard, TCS_CPU_HZ,
    TurboChipSqueak,
};
use crate::drive::{Drive, LowHigh, Shifter};
use crate::{ArcadeDriver, ArcadePad, ControlHint, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Bally Midway MCR 1/2/3/Mono/Scrolling systems.
pub const DRIVER_ID: &str = "bally_mcr";

const MCR_I_CPU_HZ: u64 = 19_968_000 / 8; // 2,496,000 Hz
const MCR_III_CPU_HZ: u64 = 5_000_000;
const REFRESH_HZ: f64 = 30.0;
const SCANLINES: usize = 480;

/// CPU/video board hardware generation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum McrBoard {
    /// 90009 CPU + 91399 sprites (Solar Fox, Kick, Draw Poker).
    Mcr90009,
    /// 90010 CPU + 91399 sprites (Satan's Hollow, Tron, Domino Man, Wacko, Two Tigers, Kozmik Krooz'r).
    Mcr90010,
    /// 91475 CPU + 91464 sprites (Journey).
    Mcr91475,
    /// 91490 CPU + 91464 sprites (Tapper, Timber, Discs of Tron, NFL Football, Demolition Derby).
    Mcr91490,
    /// MCR-III Monoboard (Demolition Derby Mono, Sarge, Max RPM, Rampage, Power Drive, Star Guards).
    McrMono,
    /// MCR-III Scrolling (Spy Hunter, Crater Raider, Turbo Tag).
    McrScroll,
}

/// Per-game I/O and video quirk profile derived strictly from board/ROM wiring.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum McrGameProfile {
    SolarFox,
    Kick,
    KickCocktail,
    DrawPoker,
    SatansHollow,
    Tron,
    Domino,
    Wacko,
    TwoTigerDedicated,
    TwoTigerConversion,
    Kroozr,
    Journey,
    Tapper,
    Timber,
    Dotron,
    DotronEnv,
    NflFoot,
    DemoDerb,
    DemoDerbMono,
    Sarge,
    MaxRpm,
    Rampage,
    PowerDrv,
    StarGrds,
    SpyHunt,
    Crater,
    TurboTag,
}

impl McrGameProfile {
    fn from_shortname(name: &str) -> Self {
        match name {
            "solarfox" => Self::SolarFox,
            "kick" | "kickman" => Self::Kick,
            "kickc" => Self::KickCocktail,
            "dpoker" => Self::DrawPoker,
            "shollow" | "shollow2" => Self::SatansHollow,
            "tron" | "tron2" | "tron3" | "tron4" | "tron5" | "tronger" => Self::Tron,
            "domino" | "dominoa" => Self::Domino,
            "wacko" => Self::Wacko,
            "twotiger" => Self::TwoTigerDedicated,
            "twotigerc" => Self::TwoTigerConversion,
            "kroozr" => Self::Kroozr,
            "journey" => Self::Journey,
            "tapper" | "tapperg" | "tappera" | "tapperb" | "sutapper" | "rbtapper" => Self::Tapper,
            "timber" => Self::Timber,
            "dotron" | "dotrona" => Self::Dotron,
            "dotrone" | "dotronep" => Self::DotronEnv,
            "nflfoot" => Self::NflFoot,
            "demoderb" | "demoderbc" => Self::DemoDerb,
            "demoderm" => Self::DemoDerbMono,
            "sarge" => Self::Sarge,
            "maxrpm" => Self::MaxRpm,
            "rampage" | "rampage2" => Self::Rampage,
            "powerdrv" => Self::PowerDrv,
            "stargrds" => Self::StarGrds,
            "spyhunt" | "spyhuntp" => Self::SpyHunt,
            "crater" => Self::Crater,
            "turbotag" => Self::TurboTag,
            _ => Self::Tapper,
        }
    }

    const fn board(self) -> McrBoard {
        match self {
            Self::SolarFox | Self::Kick | Self::KickCocktail | Self::DrawPoker => {
                McrBoard::Mcr90009
            }
            Self::SatansHollow
            | Self::Tron
            | Self::Domino
            | Self::Wacko
            | Self::TwoTigerDedicated
            | Self::TwoTigerConversion
            | Self::Kroozr => McrBoard::Mcr90010,
            Self::Journey => McrBoard::Mcr91475,
            Self::Tapper
            | Self::Timber
            | Self::Dotron
            | Self::DotronEnv
            | Self::NflFoot
            | Self::DemoDerb => McrBoard::Mcr91490,
            Self::DemoDerbMono
            | Self::Sarge
            | Self::MaxRpm
            | Self::Rampage
            | Self::PowerDrv
            | Self::StarGrds => McrBoard::McrMono,
            Self::SpyHunt | Self::Crater | Self::TurboTag => McrBoard::McrScroll,
        }
    }

    const fn cpu_hz(self) -> u64 {
        match self.board() {
            McrBoard::Mcr90009 | McrBoard::Mcr90010 | McrBoard::Mcr91475 => MCR_I_CPU_HZ,
            McrBoard::Mcr91490 | McrBoard::McrMono | McrBoard::McrScroll => MCR_III_CPU_HZ,
        }
    }

    const fn flip_x_output(self) -> bool {
        // Pre-rotation X flip: stays X flip on horizontal games (ORIENTATION_FLIP_X),
        // and becomes post-rotation Y flip under Orientation::Rotate90 (Solar Fox: ROT90 ^ FLIP_Y).
        matches!(self, Self::Dotron | Self::DotronEnv | Self::Crater | Self::SolarFox)
    }

    const fn flip_y_output(self) -> bool {
        // Pre-rotation Y flip becomes post-rotation X flip under Orientation::Rotate90
        // (Kick upright: ORIENTATION_SWAP_XY = ROT90 ^ FLIP_X).
        matches!(self, Self::Kick)
    }

    const fn default_nvram_fill(self) -> u8 {
        match self.board() {
            McrBoard::McrMono | McrBoard::McrScroll => 0x00,
            _ => 0xFF,
        }
    }
}

/// Optional secondary sound board paired with (or replacing) SSIO.
#[derive(Clone)]
enum SecondarySound {
    None,
    Csd(Box<M68kDacBoard>),
    SoundsGood(Box<M68kDacBoard>),
    TurboCs(Box<TurboChipSqueak>),
    SquawkNTalk(Box<SquawkAndTalk>),
}

impl SecondarySound {
    fn reset(&mut self) {
        match self {
            Self::None => {}
            Self::Csd(b) | Self::SoundsGood(b) => b.reset(),
            Self::TurboCs(b) => b.reset(),
            Self::SquawkNTalk(b) => b.reset(),
        }
    }

    fn begin_frame(&mut self) {
        match self {
            Self::None => {}
            Self::Csd(b) | Self::SoundsGood(b) => b.begin_frame(),
            Self::TurboCs(b) => b.begin_frame(),
            Self::SquawkNTalk(b) => b.begin_frame(),
        }
    }

    const fn clock_hz(&self) -> u64 {
        match self {
            Self::None => 0,
            Self::Csd(_) | Self::SoundsGood(_) => M68K_SOUND_CPU_HZ,
            Self::TurboCs(_) => TCS_CPU_HZ,
            Self::SquawkNTalk(_) => SNT_CPU_HZ,
        }
    }

    fn step_cycles(&mut self, cycles: u32, render_audio: bool) {
        match self {
            Self::None => {}
            Self::Csd(b) | Self::SoundsGood(b) => b.step_cycles(cycles, render_audio),
            Self::TurboCs(b) => b.step_cycles(cycles, render_audio),
            Self::SquawkNTalk(b) => b.step_cycles(cycles, render_audio),
        }
    }

    fn mix_into(&self, mixer: &mut AudioMixer, gain_q8: i32) {
        match self {
            Self::None => {}
            Self::Csd(b) | Self::SoundsGood(b) => b.mix_into(mixer, gain_q8),
            Self::TurboCs(b) => b.mix_into(mixer, gain_q8),
            Self::SquawkNTalk(b) => b.mix_into(mixer, gain_q8),
        }
    }

    fn status(&self) -> u8 {
        match self {
            Self::None => 0,
            Self::Csd(b) | Self::SoundsGood(b) => b.read_status(),
            Self::TurboCs(b) => b.read_status(),
            Self::SquawkNTalk(_) => 0,
        }
    }
}

impl Stateful for SecondarySound {
    fn state(&mut self, io: &mut StateIo) {
        match self {
            Self::None => {}
            Self::Csd(b) | Self::SoundsGood(b) => b.state(io),
            Self::TurboCs(b) => b.state(io),
            Self::SquawkNTalk(b) => b.state(io),
        }
    }
}

/// Bally Midway MCR 1/2/3/Mono/Scrolling board driver.
pub struct McrDriver {
    desc: &'static RomSetDesc,
    profile: McrGameProfile,
    board: McrBoard,
    main_cpu: Z80Cpu,
    main_rom: Vec<u8>,
    nvram: [u8; 0x800],
    extra_ram: [u8; 0x200],
    spriteram: [u8; 0x200],
    videoram: [u8; 0x800],
    alpharam: [u8; 0x400],
    palette_raw: [u16; 128],
    palette_rgba: [[u8; 4]; 128],
    bg_tiles: Vec<u8>,
    bg_tile_count: usize,
    sprites: Vec<u8>,
    sprite_count: usize,
    alpha_tiles: Vec<u8>,
    alpha_tile_count: usize,
    ctc: Z80Ctc,
    ssio: Option<SsioBoard>,
    secondary_sound: SecondarySound,
    adc: Adc0844,
    cocktail_flip: bool,
    input_mux: u8,
    last_op4: u8,
    latched_input: u8,
    maxrpm_adc_ctrl: u8,
    maxrpm_shift: [u8; 2],
    maxrpm_prev_shift_btn: [u8; 2],
    /// Spy Hunter's and Turbo Tag's Gear Shift lever.
    gear: LowHigh,
    spyhunt_scrollx: u16,
    spyhunt_scrolly: u16,
    spyhunt_scroll_offset: i32,
    spyhunt_sprite_color_mask: u8,
    sprite_xoffs: i32,
    sprite_xoffs_flip: i32,
    dial_pos: [f32; 4],
    tb_x: f32,
    tb_y: f32,
    steer_pos: [f32; 2],
    gas_pos: [f32; 2],
    dpoker_coin_status: u8,
    dpoker_coin_timer: u8,
    dpoker_prev_coin: bool,
    frame_counter: u64,
    config: DriverConfig,
    mixer: AudioMixer,
    frame_rgba: Vec<u8>,
    pri_buf: Vec<u8>,
    width: usize,
    height: usize,
}

/// Creates a Bally Midway MCR 1/2/3/Mono/Scrolling board driver from a loaded ROM set.
///
/// # Errors
/// Returns an error if the main CPU ROM region is missing or empty.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let mut main_rom = rom_set
        .region("maincpu")
        .ok_or_else(|| format!("MCR set '{}' missing 'maincpu' region", rom_set.desc.shortname))?
        .to_vec();
    let profile = McrGameProfile::from_shortname(rom_set.desc.shortname);
    let board = profile.board();

    // Spy Hunter's 16 KiB pg5 ROM maps its first 8 KiB to 0xC000 and second 8 KiB to 0xA000.
    if profile == McrGameProfile::SpyHunt && main_rom.len() >= 0xE000 {
        let (lo, hi) = main_rom.split_at_mut(0xC000);
        lo[0xA000..0xC000].swap_with_slice(&mut hi[..0x2000]);
    }

    let gfx1_raw = rom_set.region("gfx1").unwrap_or(&[]);
    let gfx1_inv: Vec<u8> = if board == McrBoard::McrMono {
        gfx1_raw.iter().map(|&b| !b).collect()
    } else {
        Vec::new()
    };
    let gfx1 = if board == McrBoard::McrMono { gfx1_inv.as_slice() } else { gfx1_raw };
    let gfx2 = rom_set.region("gfx2").unwrap_or(&[]);
    let gfx3 = rom_set.region("gfx3").unwrap_or(&[]);

    let (bg_tiles, bg_tile_count) = if board == McrBoard::McrScroll {
        decode_spyhunt_bg_tiles(gfx1)
    } else {
        decode_mcr_bg_tiles(gfx1)
    };
    let (sprites, sprite_count) = decode_mcr_sprites(gfx2);
    let (alpha_tiles, alpha_tile_count) =
        if !gfx3.is_empty() { decode_spyhunt_alpha_tiles(gfx3) } else { (Vec::new(), 0) };

    let ssio = match board {
        McrBoard::McrMono => None,
        _ => {
            let ssio_rom = rom_set.region("ssio:cpu").unwrap_or(&[]).to_vec();
            let suspended = profile == McrGameProfile::DemoDerb || ssio_rom.is_empty();
            Some(SsioBoard::new(ssio_rom, suspended))
        }
    };

    let secondary_sound = match profile {
        McrGameProfile::SpyHunt => {
            let rom = rom_set.region("csd:cpu").unwrap_or(&[]).to_vec();
            SecondarySound::Csd(Box::new(M68kDacBoard::new_csd(rom, false)))
        }
        McrGameProfile::TurboTag => {
            let rom = rom_set.region("csd:cpu").unwrap_or(&[]).to_vec();
            SecondarySound::Csd(Box::new(M68kDacBoard::new_csd(rom, true)))
        }
        McrGameProfile::Rampage | McrGameProfile::PowerDrv | McrGameProfile::StarGrds => {
            let rom = rom_set.region("sg:cpu").unwrap_or(&[]).to_vec();
            SecondarySound::SoundsGood(Box::new(M68kDacBoard::new_sounds_good(rom)))
        }
        McrGameProfile::DemoDerb
        | McrGameProfile::DemoDerbMono
        | McrGameProfile::Sarge
        | McrGameProfile::MaxRpm => {
            let rom = rom_set.region("tcs:cpu").unwrap_or(&[]).to_vec();
            SecondarySound::TurboCs(Box::new(TurboChipSqueak::new(rom)))
        }
        McrGameProfile::DotronEnv | McrGameProfile::NflFoot => {
            let rom = rom_set.region("snt:cpu").unwrap_or(&[]).to_vec();
            SecondarySound::SquawkNTalk(Box::new(SquawkAndTalk::new(rom)))
        }
        _ => SecondarySound::None,
    };

    let width = rom_set.desc.screen.width as usize;
    let height = rom_set.desc.screen.height as usize;

    let (spyhunt_sprite_color_mask, spyhunt_scroll_offset) = match profile {
        McrGameProfile::SpyHunt => (0x00, 16),
        McrGameProfile::Crater => (0x03, 96),
        McrGameProfile::TurboTag => (0x00, 88),
        _ => (0x03, 0),
    };
    let sprite_xoffs = if profile == McrGameProfile::SolarFox { 16 } else { 0 };
    let sprite_xoffs_flip = match profile {
        McrGameProfile::Kick | McrGameProfile::KickCocktail | McrGameProfile::DrawPoker => 16,
        _ => 0,
    };

    let mut drv = McrDriver {
        desc: rom_set.desc,
        profile,
        board,
        main_cpu: crate::z80::power_on(),
        main_rom,
        nvram: [profile.default_nvram_fill(); 0x800],
        extra_ram: [0; 0x200],
        spriteram: [0; 0x200],
        videoram: [0; 0x800],
        alpharam: [0; 0x400],
        palette_raw: [0; 128],
        palette_rgba: [[0, 0, 0, 0xFF]; 128],
        bg_tiles,
        bg_tile_count,
        sprites,
        sprite_count,
        alpha_tiles,
        alpha_tile_count,
        ctc: Z80Ctc::new(true),
        ssio,
        secondary_sound,
        adc: Adc0844::default(),
        cocktail_flip: false,
        input_mux: 0,
        last_op4: 0,
        latched_input: 0x80,
        maxrpm_adc_ctrl: 0,
        maxrpm_shift: [0; 2],
        maxrpm_prev_shift_btn: [0; 2],
        gear: LowHigh::default(),
        spyhunt_scrollx: 0,
        spyhunt_scrolly: 0,
        spyhunt_scroll_offset,
        spyhunt_sprite_color_mask,
        sprite_xoffs,
        sprite_xoffs_flip,
        dial_pos: [0.0; 4],
        tb_x: 0.0,
        tb_y: 0.0,
        steer_pos: [0.0; 2],
        gas_pos: [0.0; 2],
        dpoker_coin_status: 0,
        dpoker_coin_timer: 0,
        dpoker_prev_coin: false,
        frame_counter: 0,
        config: *config,
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        frame_rgba: vec![0; width * height * 4],
        pri_buf: vec![0; width * height],
        width,
        height,
    };
    drv.init_fixed_palette();
    drv.reset();
    Ok(Box::new(drv))
}

impl McrDriver {
    fn init_fixed_palette(&mut self) {
        if self.board == McrBoard::McrScroll {
            // Spy Hunter hard-coded alpha overlay colors at entries 64..=67.
            self.palette_rgba[64] = [0x00, 0x00, 0x00, 0xFF];
            self.palette_rgba[65] = [0x00, 0xFF, 0x00, 0xFF];
            self.palette_rgba[66] = [0x00, 0x00, 0xFF, 0xFF];
            self.palette_rgba[67] = [0xFF, 0xFF, 0xFF, 0xFF];
        }
    }

    fn set_mcr_color(&mut self, index: usize, data: u16) {
        let idx = index & 0x3F;
        self.palette_raw[idx] = data;
        if self.board == McrBoard::Mcr91475 {
            // Journey 3-bit RGB with odd upper-bank low-bit boost for grayscales.
            let r3 = ((data >> 6) & 7) as u8;
            let g3 = (data & 7) as u8;
            let b3 = ((data >> 3) & 7) as u8;
            let mut r = (r3 << 5) | (r3 << 1);
            let mut g = (g3 << 5) | (g3 << 1);
            let mut b = (b3 << 5) | (b3 << 1);
            self.palette_rgba[idx] = [r, g, b, 0xFF];
            if (idx & 0x31) == 0x31 {
                r |= 0x11;
                g |= 0x11;
                b |= 0x11;
            }
            self.palette_rgba[idx + 64] = [r, g, b, 0xFF];
        } else {
            self.palette_rgba[idx] = mcr_rbg333_to_rgba(data);
        }
    }

    fn update_analog_controls(&mut self, input: &FrameInput) {
        let sens = f32::from(self.config.analog_sensitivity_pct).clamp(25.0, 300.0) / 100.0;
        match self.profile {
            McrGameProfile::Tron | McrGameProfile::Dotron | McrGameProfile::DotronEnv => {
                // Tron / Discs of Tron spinner: L1/R1 + Right Stick + Mouse/Pointer.
                let d0 = spinner_delta(input, 0, false, sens * 1.4);
                self.dial_pos[0] = (self.dial_pos[0] + d0).rem_euclid(256.0);
                let d1 = spinner_delta(input, 1, false, sens * 1.4);
                self.dial_pos[1] = (self.dial_pos[1] + d1).rem_euclid(256.0);
            }
            McrGameProfile::Kick
            | McrGameProfile::KickCocktail
            | McrGameProfile::Crater
            | McrGameProfile::TwoTigerConversion => {
                let d0 = spinner_delta(input, 0, true, sens * 1.3);
                self.dial_pos[0] = (self.dial_pos[0] + d0).rem_euclid(256.0);
                let d1 = spinner_delta(input, 1, true, sens * 1.3);
                self.dial_pos[1] = (self.dial_pos[1] + d1).rem_euclid(256.0);
            }
            McrGameProfile::Kroozr => {
                let d0 = spinner_delta(input, 0, false, sens * 1.5);
                self.dial_pos[0] = (self.dial_pos[0] + d0).rem_euclid(256.0);
            }
            McrGameProfile::Wacko => {
                let (dx, dy) = trackball_delta(input, 0, false);
                self.tb_x = (self.tb_x + dx * sens * 1.6).rem_euclid(256.0);
                self.tb_y = (self.tb_y + dy * sens * 1.6).rem_euclid(256.0);
            }
            McrGameProfile::DemoDerb | McrGameProfile::DemoDerbMono => {
                for (p, dial) in self.dial_pos.iter_mut().enumerate() {
                    let steer = racing_steer(input, p);
                    *dial = (*dial + steer * 3.5 * sens).rem_euclid(64.0);
                }
            }
            McrGameProfile::SpyHunt | McrGameProfile::TurboTag => {
                // The Gear Shift lever (`PORT_TOGGLE`) and the gas pedal; neither has a brake.
                self.gear.step(Drive::read(input, 0));
                self.steer_pos[0] = racing_steer(input, 0);
                self.gas_pos[0] = racing_gas(input, 0);
            }
            McrGameProfile::MaxRpm => {
                for p in 0..2 {
                    let pad = input.pads[p];
                    let drive = Drive::read(input, p);
                    self.steer_pos[p] = racing_steer(input, p);
                    self.gas_pos[p] = racing_gas(input, p);
                    // Shift up and down through neutral and four gears (`mcr3.cpp` "SHIFT").
                    let cur_mask = u8::from(drive.gear_up) | (u8::from(drive.gear_down) << 1);
                    if (cur_mask & 1) != 0 && (self.maxrpm_prev_shift_btn[p] & 1) == 0 {
                        self.maxrpm_shift[p] = (self.maxrpm_shift[p] + 1).min(4);
                    }
                    if (cur_mask & 2) != 0 && (self.maxrpm_prev_shift_btn[p] & 2) == 0 {
                        self.maxrpm_shift[p] = self.maxrpm_shift[p].saturating_sub(1);
                    }
                    if pad.has(ArcadePad::START) {
                        self.maxrpm_shift[p] = 0;
                    }
                    self.maxrpm_prev_shift_btn[p] = cur_mask;
                }
            }
            McrGameProfile::DrawPoker => {
                let coin = input.pads[0].has(ArcadePad::COIN);
                if coin && !self.dpoker_prev_coin {
                    // MAME dpoker coin chute: Coin-in Hit (bit 0) asserts first, then Coin-in
                    // Release (bit 1) asserts ~100 ms later. Drive both phases on a coin edge.
                    self.dpoker_coin_status = 0x01;
                    self.dpoker_coin_timer = 6;
                } else if self.dpoker_coin_timer > 0 {
                    self.dpoker_coin_timer -= 1;
                    self.dpoker_coin_status = match self.dpoker_coin_timer {
                        4..=6 => 0x01,
                        1..=3 => 0x02,
                        _ => 0x00,
                    };
                }
                self.dpoker_prev_coin = coin;
            }
            _ => {}
        }
    }

    fn build_input_ports(&self, input: &FrameInput) -> [u8; 5] {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let p3 = input.pads[2];
        let p4 = input.pads[3];
        let free_play = self.config.free_play;
        let service = input.service_active || p1.has(ArcadePad::TEST);

        let mut ip = [0xFFu8; 5];

        // Common active-low helpers for IP0 (Coin1/2, Start1/2, Service1, Service mode).
        let coin1 = p1.has(ArcadePad::COIN);
        let coin2 = p2.has(ArcadePad::COIN);
        let start1 = p1.has(ArcadePad::START);
        let start2 = p2.has(ArcadePad::START);
        let svc1 = p1.has(ArcadePad::SERVICE);

        match self.profile {
            McrGameProfile::SolarFox => {
                if coin1 {
                    ip[0] &= !0x01;
                }
                if coin2 {
                    ip[0] &= !0x02;
                }
                if p1.has(ArcadePad::BTN2) || start1 {
                    ip[0] &= !0x04;
                }
                if p2.has(ArcadePad::BTN2) || start2 {
                    ip[0] &= !0x08;
                }
                if p1.has(ArcadePad::BTN1) {
                    ip[0] &= !0x10;
                }
                if svc1 {
                    ip[0] &= !0x40;
                }
                if service {
                    ip[0] &= !0x80;
                }
                // IP1: P1 4-way + P2 4-way
                if p1.has(ArcadePad::RIGHT) {
                    ip[1] &= !0x01;
                }
                if p1.has(ArcadePad::LEFT) {
                    ip[1] &= !0x02;
                }
                if p1.has(ArcadePad::DOWN) {
                    ip[1] &= !0x04;
                }
                if p1.has(ArcadePad::UP) {
                    ip[1] &= !0x08;
                }
                if p2.has(ArcadePad::RIGHT) {
                    ip[1] &= !0x10;
                }
                if p2.has(ArcadePad::LEFT) {
                    ip[1] &= !0x20;
                }
                if p2.has(ArcadePad::DOWN) {
                    ip[1] &= !0x40;
                }
                if p2.has(ArcadePad::UP) {
                    ip[1] &= !0x80;
                }
                if p2.has(ArcadePad::BTN1) {
                    ip[2] &= !0x01;
                }
                // Apply solarfox_ip0/ip1 fake-mux from mcr.cpp
                if self.cocktail_flip {
                    ip[0] |= 0x08;
                    ip[1] |= 0xF0;
                } else {
                    let p0 = ip[0];
                    ip[0] = ((p0 & !0x14) | 0x08) | ((p0 & 0x08) >> 1) | ((ip[2] & 0x01) << 4);
                    // Keep P1 directions directly readable when upright
                    ip[1] = (ip[1] & 0x0F) | 0xF0;
                }
                // DIP: demo sounds on (bit 4 = 0), upright (bit 7 = 1)
                ip[3] = 0xEF;
            }
            McrGameProfile::Kick | McrGameProfile::KickCocktail => {
                if coin1 {
                    ip[0] &= !0x01;
                }
                if coin2 {
                    ip[0] &= !0x02;
                }
                if start1 {
                    ip[0] &= !0x04;
                }
                if start2 {
                    ip[0] &= !0x08;
                }
                if p1.has(ArcadePad::BTN1) {
                    ip[0] &= !0x10;
                }
                if svc1 {
                    ip[0] &= !0x40;
                }
                if service {
                    ip[0] &= !0x80;
                }
                let d1 = (256.0 - self.dial_pos[0]) as u8;
                let d2 = (256.0 - self.dial_pos[1]) as u8;
                ip[1] = (d1 & 0x0F) | ((d2 << 4) & 0xF0);
                if p2.has(ArcadePad::BTN1) {
                    ip[2] &= !0x01;
                }
                ip[3] = if self.profile == McrGameProfile::KickCocktail { 0xBE } else { 0xFE };
            }
            McrGameProfile::DrawPoker => {
                // Idle IP0 = 0xFF (active-low COIN1 bit 0, coin release bit 1, COIN2 bit 6).
                if (self.dpoker_coin_status & 0x02) != 0 {
                    ip[0] &= !0x02;
                } else if (self.dpoker_coin_status & 0x01) != 0 || coin1 {
                    ip[0] &= !0x01;
                }
                if coin2 {
                    ip[0] &= !0x40;
                }
                if p1.has(ArcadePad::BTN1) || start1 {
                    ip[1] &= !0x20;
                } // Deal
                if p1.has(ArcadePad::BTN2) {
                    ip[1] &= !0x80;
                } // Stand
                if p1.has(ArcadePad::BTN3) {
                    ip[1] &= !0x01;
                } // Hold 1
                if p1.has(ArcadePad::BTN4) {
                    ip[1] &= !0x02;
                } // Hold 2
                if p1.has(ArcadePad::BTN5) {
                    ip[1] &= !0x04;
                } // Hold 3
                if p1.has(ArcadePad::BTN6) {
                    ip[1] &= !0x08;
                } // Hold 4
                ip[3] = 0x67;
            }
            McrGameProfile::SatansHollow => {
                if coin1 {
                    ip[0] &= !0x01;
                }
                if coin2 {
                    ip[0] &= !0x02;
                }
                if start1 {
                    ip[0] &= !0x04;
                }
                if start2 {
                    ip[0] &= !0x08;
                }
                if svc1 {
                    ip[0] &= !0x40;
                }
                if service {
                    ip[0] &= !0x80;
                }
                if p1.has(ArcadePad::LEFT) {
                    ip[1] &= !0x01;
                }
                if p1.has(ArcadePad::RIGHT) {
                    ip[1] &= !0x02;
                }
                if p1.has(ArcadePad::BTN2) {
                    ip[1] &= !0x04;
                }
                if p1.has(ArcadePad::BTN1) {
                    ip[1] &= !0x08;
                }
                if p2.has(ArcadePad::LEFT) {
                    ip[1] &= !0x10;
                }
                if p2.has(ArcadePad::RIGHT) {
                    ip[1] &= !0x20;
                }
                if p2.has(ArcadePad::BTN2) {
                    ip[1] &= !0x40;
                }
                if p2.has(ArcadePad::BTN1) {
                    ip[1] &= !0x80;
                }
                ip[3] = 0xFD;
            }
            McrGameProfile::Tron => {
                if coin1 {
                    ip[0] &= !0x01;
                }
                if coin2 {
                    ip[0] &= !0x02;
                }
                if start1 {
                    ip[0] &= !0x04;
                }
                if start2 {
                    ip[0] &= !0x08;
                }
                if p1.has(ArcadePad::BTN1) || input.pointer.left {
                    ip[0] &= !0x10;
                }
                if svc1 {
                    ip[0] &= !0x40;
                }
                if service {
                    ip[0] &= !0x80;
                }
                ip[1] = self.dial_pos[0] as u8;
                if p1.has(ArcadePad::LEFT) {
                    ip[2] &= !0x01;
                }
                if p1.has(ArcadePad::RIGHT) {
                    ip[2] &= !0x02;
                }
                if p1.has(ArcadePad::UP) {
                    ip[2] &= !0x04;
                }
                if p1.has(ArcadePad::DOWN) {
                    ip[2] &= !0x08;
                }
                if p2.has(ArcadePad::LEFT) {
                    ip[2] &= !0x10;
                }
                if p2.has(ArcadePad::RIGHT) {
                    ip[2] &= !0x20;
                }
                if p2.has(ArcadePad::UP) {
                    ip[2] &= !0x40;
                }
                if p2.has(ArcadePad::DOWN) {
                    ip[2] &= !0x80;
                }
                ip[3] = 0xF8;
                if p2.has(ArcadePad::BTN1) {
                    ip[3] &= !0x80;
                }
                ip[4] = (256.0 - self.dial_pos[1]) as u8;
            }
            McrGameProfile::Domino | McrGameProfile::Journey => {
                if coin1 {
                    ip[0] &= !0x01;
                }
                if coin2 {
                    ip[0] &= !0x02;
                }
                if start1 {
                    ip[0] &= !0x04;
                }
                if start2 {
                    ip[0] &= !0x08;
                }
                if p1.has(ArcadePad::BTN1) {
                    ip[0] &= !0x10;
                }
                if svc1 {
                    ip[0] &= !0x40;
                }
                if service {
                    ip[0] &= !0x80;
                }
                if p1.has(ArcadePad::LEFT) {
                    ip[1] &= !0x01;
                }
                if p1.has(ArcadePad::RIGHT) {
                    ip[1] &= !0x02;
                }
                if p1.has(ArcadePad::UP) {
                    ip[1] &= !0x04;
                }
                if p1.has(ArcadePad::DOWN) {
                    ip[1] &= !0x08;
                }
                if p2.has(ArcadePad::LEFT) {
                    ip[2] &= !0x01;
                }
                if p2.has(ArcadePad::RIGHT) {
                    ip[2] &= !0x02;
                }
                if p2.has(ArcadePad::UP) {
                    ip[2] &= !0x04;
                }
                if p2.has(ArcadePad::DOWN) {
                    ip[2] &= !0x08;
                }
                if p2.has(ArcadePad::BTN1) {
                    ip[2] &= !0x10;
                }
                ip[3] = if self.profile == McrGameProfile::Domino { 0x3E } else { 0xFD };
            }
            McrGameProfile::Wacko => {
                if coin1 {
                    ip[0] &= !0x01;
                }
                if coin2 {
                    ip[0] &= !0x02;
                }
                if start1 {
                    ip[0] &= !0x04;
                }
                if start2 {
                    ip[0] &= !0x08;
                }
                if svc1 {
                    ip[0] &= !0x40;
                }
                if service {
                    ip[0] &= !0x80;
                }
                ip[1] = self.tb_x as u8;
                ip[2] = (256.0 - self.tb_y) as u8;
                ip[3] = 0x3F;
                if p1.has(ArcadePad::RIGHT) {
                    ip[4] &= !0x01;
                }
                if p1.has(ArcadePad::LEFT) {
                    ip[4] &= !0x02;
                }
                if p1.has(ArcadePad::DOWN) {
                    ip[4] &= !0x04;
                }
                if p1.has(ArcadePad::UP) {
                    ip[4] &= !0x08;
                }
                if p2.has(ArcadePad::RIGHT) {
                    ip[4] &= !0x10;
                }
                if p2.has(ArcadePad::LEFT) {
                    ip[4] &= !0x20;
                }
                if p2.has(ArcadePad::DOWN) {
                    ip[4] &= !0x40;
                }
                if p2.has(ArcadePad::UP) {
                    ip[4] &= !0x80;
                }
            }
            McrGameProfile::TwoTigerDedicated => {
                if coin1 {
                    ip[0] &= !0x01;
                }
                if coin2 {
                    ip[0] &= !0x02;
                }
                if start2 {
                    ip[0] &= !0x04;
                }
                if p3.has(ArcadePad::START) {
                    ip[0] &= !0x08;
                }
                if start1 {
                    ip[0] &= !0x10;
                }
                if svc1 {
                    ip[0] &= !0x40;
                }
                if service {
                    ip[0] &= !0x80;
                }
                let x2 = (103.0 + racing_steer(input, 1) * 100.0).clamp(0.0, 206.0) as u8;
                let x1 = (103.0 + racing_steer(input, 0) * 100.0).clamp(0.0, 206.0) as u8;
                ip[1] = x2;
                ip[2] = x1;
                ip[3] = 0xFC;
                if p1.has(ArcadePad::BTN3) {
                    ip[4] &= !0x01;
                }
                if p1.has(ArcadePad::BTN2) {
                    ip[4] &= !0x02;
                }
                if p1.has(ArcadePad::BTN1) {
                    ip[4] &= !0x04;
                }
                if p2.has(ArcadePad::BTN3) {
                    ip[4] &= !0x08;
                }
                if p2.has(ArcadePad::BTN2) {
                    ip[4] &= !0x10;
                }
                if p2.has(ArcadePad::BTN1) {
                    ip[4] &= !0x20;
                }
            }
            McrGameProfile::TwoTigerConversion => {
                if coin1 {
                    ip[0] &= !0x01;
                }
                if coin2 {
                    ip[0] &= !0x02;
                }
                if start1 {
                    ip[0] &= !0x04;
                }
                if start2 {
                    ip[0] &= !0x08;
                }
                if svc1 {
                    ip[0] &= !0x40;
                }
                if service {
                    ip[0] &= !0x80;
                }
                ip[1] = (256.0 - self.dial_pos[0]) as u8;
                if p1.has(ArcadePad::BTN1) {
                    ip[2] &= !0x01;
                }
                if p1.has(ArcadePad::BTN2) {
                    ip[2] &= !0x02;
                }
                if p2.has(ArcadePad::BTN1) {
                    ip[2] &= !0x04;
                }
                if p2.has(ArcadePad::BTN2) {
                    ip[2] &= !0x08;
                }
                ip[3] = 0xFF;
                ip[4] = (256.0 - self.dial_pos[1]) as u8;
            }
            McrGameProfile::Kroozr => {
                if coin1 {
                    ip[0] &= !0x01;
                }
                if coin2 {
                    ip[0] &= !0x02;
                }
                if start1 {
                    ip[0] &= !0x04;
                }
                if start2 {
                    ip[0] &= !0x08;
                }
                if p1.has(ArcadePad::BTN1) || input.pointer.left {
                    ip[0] &= !0x10;
                }
                if svc1 {
                    ip[0] &= !0x40;
                }
                if service {
                    ip[0] &= !0x80;
                }
                let dial = self.dial_pos[0] as u8;
                let mut ip1 = ((dial & 0x80) >> 1) | ((dial & 0x70) >> 4);
                if !(p1.has(ArcadePad::BTN2) || input.pointer.right) {
                    ip1 |= 0x80;
                }
                ip[1] = ip1;
                // AD stick X / Y (48..152, center 100)
                let sx = racing_steer(input, 0);
                let sy = {
                    let ly = f32::from(input.axes[0][1]) / 32767.0;
                    if ly.abs() > 0.12 {
                        -ly
                    } else if p1.has(ArcadePad::UP) {
                        -1.0
                    } else if p1.has(ArcadePad::DOWN) {
                        1.0
                    } else {
                        0.0
                    }
                };
                ip[2] = (100.0 + sx * 52.0).clamp(48.0, 152.0) as u8;
                ip[3] = 0xBF;
                ip[4] = (100.0 + sy * 52.0).clamp(48.0, 152.0) as u8;
            }
            McrGameProfile::Tapper => {
                if coin1 {
                    ip[0] &= !0x01;
                }
                if coin2 {
                    ip[0] &= !0x02;
                }
                if start1 {
                    ip[0] &= !0x04;
                }
                if start2 {
                    ip[0] &= !0x08;
                }
                if svc1 {
                    ip[0] &= !0x40;
                }
                if service {
                    ip[0] &= !0x80;
                }
                if p1.has(ArcadePad::RIGHT) {
                    ip[1] &= !0x01;
                }
                if p1.has(ArcadePad::LEFT) {
                    ip[1] &= !0x02;
                }
                if p1.has(ArcadePad::DOWN) {
                    ip[1] &= !0x04;
                }
                if p1.has(ArcadePad::UP) {
                    ip[1] &= !0x08;
                }
                if p1.has(ArcadePad::BTN1) {
                    ip[1] &= !0x10;
                }
                if p2.has(ArcadePad::RIGHT) {
                    ip[2] &= !0x01;
                }
                if p2.has(ArcadePad::LEFT) {
                    ip[2] &= !0x02;
                }
                if p2.has(ArcadePad::DOWN) {
                    ip[2] &= !0x04;
                }
                if p2.has(ArcadePad::UP) {
                    ip[2] &= !0x08;
                }
                if p2.has(ArcadePad::BTN1) {
                    ip[2] &= !0x10;
                }
                // Demo sounds ON (bit 2 = 0), Upright (bit 6 = 1), Coin Meters (bit 7 = 1)
                ip[3] = 0xFB;
            }
            McrGameProfile::Timber => {
                if coin1 {
                    ip[0] &= !0x01;
                }
                if coin2 {
                    ip[0] &= !0x02;
                }
                if start1 {
                    ip[0] &= !0x04;
                }
                if start2 {
                    ip[0] &= !0x08;
                }
                if svc1 {
                    ip[0] &= !0x40;
                }
                if service {
                    ip[0] &= !0x80;
                }
                if p1.has(ArcadePad::RIGHT) {
                    ip[1] &= !0x01;
                }
                if p1.has(ArcadePad::LEFT) {
                    ip[1] &= !0x02;
                }
                if p1.has(ArcadePad::DOWN) {
                    ip[1] &= !0x04;
                }
                if p1.has(ArcadePad::UP) {
                    ip[1] &= !0x08;
                }
                if p1.has(ArcadePad::BTN1) {
                    ip[1] &= !0x10;
                }
                if p1.has(ArcadePad::BTN2) {
                    ip[1] &= !0x20;
                }
                if p2.has(ArcadePad::RIGHT) {
                    ip[2] &= !0x01;
                }
                if p2.has(ArcadePad::LEFT) {
                    ip[2] &= !0x02;
                }
                if p2.has(ArcadePad::DOWN) {
                    ip[2] &= !0x04;
                }
                if p2.has(ArcadePad::UP) {
                    ip[2] &= !0x08;
                }
                if p2.has(ArcadePad::BTN1) {
                    ip[2] &= !0x10;
                }
                if p2.has(ArcadePad::BTN2) {
                    ip[2] &= !0x20;
                }
                ip[3] = 0xFB;
            }
            McrGameProfile::Dotron | McrGameProfile::DotronEnv => {
                if coin1 {
                    ip[0] &= !0x01;
                }
                if coin2 {
                    ip[0] &= !0x02;
                }
                if start1 {
                    ip[0] &= !0x04;
                }
                if start2 {
                    ip[0] &= !0x08;
                }
                if p1.has(ArcadePad::BTN1) || input.pointer.left {
                    ip[0] &= !0x10;
                }
                if svc1 {
                    ip[0] &= !0x40;
                }
                if service {
                    ip[0] &= !0x80;
                }
                // 7-bit reverse dial
                ip[1] = 0x80 | (((256.0 - self.dial_pos[0]) as u8) & 0x7F);
                if p1.has(ArcadePad::LEFT) {
                    ip[2] &= !0x01;
                }
                if p1.has(ArcadePad::RIGHT) {
                    ip[2] &= !0x02;
                }
                if p1.has(ArcadePad::UP) {
                    ip[2] &= !0x04;
                }
                if p1.has(ArcadePad::DOWN) {
                    ip[2] &= !0x08;
                }
                if p1.has(ArcadePad::BTN3) || input.axes[0][3] < -12_000 {
                    ip[2] &= !0x10;
                }
                if p1.has(ArcadePad::BTN4) || input.axes[0][3] > 12_000 {
                    ip[2] &= !0x20;
                }
                if p1.has(ArcadePad::BTN2) || input.pointer.right {
                    ip[2] &= !0x40;
                }
                if self.profile == McrGameProfile::DotronEnv {
                    ip[2] &= !0x80; // Environmental cabinet
                }
                ip[3] = 0xFF;
            }
            McrGameProfile::NflFoot => {
                if coin1 {
                    ip[0] &= !0x01;
                }
                if coin2 {
                    ip[0] &= !0x02;
                }
                if start2 {
                    ip[0] &= !0x04;
                }
                if svc1 {
                    ip[0] &= !0x08;
                }
                if start1 {
                    ip[0] &= !0x10;
                }
                if service {
                    ip[0] &= !0x80;
                }
                if p1.has(ArcadePad::BTN1) {
                    ip[1] &= !0x01;
                }
                if p1.has(ArcadePad::BTN2) {
                    ip[1] &= !0x02;
                }
                if p1.has(ArcadePad::BTN3) {
                    ip[1] &= !0x04;
                }
                if p1.has(ArcadePad::BTN4) {
                    ip[1] &= !0x08;
                }
                if p2.has(ArcadePad::BTN1) {
                    ip[2] &= !0x01;
                }
                ip[3] = 0xFF;
            }
            McrGameProfile::DemoDerb | McrGameProfile::DemoDerbMono => {
                if coin1 {
                    ip[0] &= !0x01;
                }
                if coin2 {
                    ip[0] &= !0x02;
                }
                if start1 {
                    ip[0] &= !0x04;
                }
                if start2 {
                    ip[0] &= !0x08;
                }
                if service {
                    ip[0] &= !0x20;
                }
                let gas1 = racing_gas(input, 0) > 0.25;
                let rev1 = racing_brake(input, 0) > 0.25;
                let gas2 = racing_gas(input, 1) > 0.25;
                let rev2 = racing_brake(input, 1) > 0.25;
                let mut p1_btn = 0x03u8;
                if gas1 {
                    p1_btn &= !0x01;
                }
                if rev1 {
                    p1_btn &= !0x02;
                }
                let mut p2_btn = 0x03u8;
                if gas2 {
                    p2_btn &= !0x01;
                }
                if rev2 {
                    p2_btn &= !0x02;
                }
                let d1 = if self.input_mux != 0 { self.dial_pos[2] } else { self.dial_pos[0] };
                let d2 = if self.input_mux != 0 { self.dial_pos[3] } else { self.dial_pos[1] };
                let w1 = (!(d1 as u8) & 0x3F) << 2;
                let w2 = (!(d2 as u8) & 0x3F) << 2;
                ip[1] = p1_btn | w1;
                ip[2] = p2_btn | w2;
                ip[3] = if free_play { 0xFB } else { 0xFF };
                if p3.has(ArcadePad::COIN) {
                    ip[4] &= !0x01;
                }
                if p4.has(ArcadePad::COIN) {
                    ip[4] &= !0x02;
                }
                if p3.has(ArcadePad::START) {
                    ip[4] &= !0x04;
                }
                if p4.has(ArcadePad::START) {
                    ip[4] &= !0x08;
                }
                if racing_gas(input, 2) > 0.25 {
                    ip[4] &= !0x10;
                }
                if racing_brake(input, 2) > 0.25 {
                    ip[4] &= !0x20;
                }
                if racing_gas(input, 3) > 0.25 {
                    ip[4] &= !0x40;
                }
                if racing_brake(input, 3) > 0.25 {
                    ip[4] &= !0x80;
                }
            }
            McrGameProfile::Sarge => {
                if coin1 {
                    ip[0] &= !0x01;
                }
                if coin2 {
                    ip[0] &= !0x02;
                }
                if start1 {
                    ip[0] &= !0x04;
                }
                if start2 {
                    ip[0] &= !0x08;
                }
                if service {
                    ip[0] &= !0x20;
                }
                // Tank controls: map D-pad / Left stick to dual-tread forward/back/turn.
                for (slot, pad) in [(1usize, p1), (2usize, p2)] {
                    let mut b = 0xFFu8;
                    if pad.has(ArcadePad::UP) {
                        b &= !0x05;
                    }
                    if pad.has(ArcadePad::DOWN) {
                        b &= !0x0A;
                    }
                    if pad.has(ArcadePad::LEFT) {
                        b &= !0x06;
                    }
                    if pad.has(ArcadePad::RIGHT) {
                        b &= !0x09;
                    }
                    if pad.has(ArcadePad::BTN1) {
                        b &= !0x30;
                    }
                    if pad.has(ArcadePad::BTN2) {
                        b &= !0xC0;
                    }
                    ip[slot] = b;
                }
                ip[3] = if free_play { 0xF7 } else { 0xFF };
            }
            McrGameProfile::MaxRpm => {
                if coin1 {
                    ip[0] &= !0x01;
                }
                if coin2 {
                    ip[0] &= !0x02;
                }
                if start2 {
                    ip[0] &= !0x04;
                }
                if start1 {
                    ip[0] &= !0x08;
                }
                if svc1 {
                    ip[0] &= !0x40;
                }
                if service {
                    ip[0] &= !0x80;
                }
                ip[1] = self.latched_input;
                const SHIFT_BITS: [u8; 5] = [0x00, 0x05, 0x06, 0x01, 0x02];
                let s1 = SHIFT_BITS[usize::from(self.maxrpm_shift[0].min(4))];
                let s2 = SHIFT_BITS[usize::from(self.maxrpm_shift[1].min(4))];
                ip[2] = !((s1 << 4) | s2);
                ip[3] = if free_play { 0xF7 } else { 0xFF };
            }
            McrGameProfile::Rampage => {
                if coin1 {
                    ip[0] &= !0x01;
                }
                if coin2 {
                    ip[0] &= !0x02;
                }
                if service {
                    ip[0] &= !0x20;
                }
                if svc1 {
                    ip[0] &= !0x40;
                }
                for (slot, pad) in [(1usize, p1), (2usize, p2), (4usize, p3)] {
                    let mut b = 0xFFu8;
                    if pad.has(ArcadePad::UP) {
                        b &= !0x01;
                    }
                    if pad.has(ArcadePad::RIGHT) {
                        b &= !0x02;
                    }
                    if pad.has(ArcadePad::DOWN) {
                        b &= !0x04;
                    }
                    if pad.has(ArcadePad::LEFT) {
                        b &= !0x08;
                    }
                    // Rampage joins via Punch/Jump; allow Start to also pulse Punch for gamepad ease.
                    if pad.has(ArcadePad::BTN1) || pad.has(ArcadePad::START) {
                        b &= !0x10;
                    }
                    if pad.has(ArcadePad::BTN2) {
                        b &= !0x20;
                    }
                    ip[slot] = b;
                }
                ip[3] = if free_play { 0xFC } else { 0xFF };
                ip[4] = (ip[4] & 0x7F) | ((self.secondary_sound.status() & 1) << 7);
            }
            McrGameProfile::PowerDrv => {
                if coin1 {
                    ip[0] &= !0x01;
                }
                if coin2 {
                    ip[0] &= !0x02;
                }
                if p3.has(ArcadePad::COIN) {
                    ip[0] &= !0x04;
                }
                if service {
                    ip[0] &= !0x20;
                }
                if svc1 {
                    ip[0] &= !0x40;
                }
                let enc_pd = |p: usize| -> u8 {
                    let pad = input.pads[p];
                    let mut nib = 0x0Fu8;
                    if pad.has(ArcadePad::BTN3) || pad.has(ArcadePad::BTN5) {
                        nib &= !0x01;
                    } // Gear
                    if pad.has(ArcadePad::BTN4) || pad.has(ArcadePad::BTN6) {
                        nib &= !0x02;
                    } // Boost/Gear2
                    if racing_gas(input, p) > 0.25 || pad.has(ArcadePad::START) {
                        nib &= !0x04;
                    }
                    if racing_brake(input, p) > 0.25 {
                        nib &= !0x08;
                    }
                    nib
                };
                ip[1] = enc_pd(0) | (enc_pd(1) << 4);
                ip[2] = enc_pd(2) | 0x70 | ((self.secondary_sound.status() & 1) << 7);
                ip[3] = 0xFF; // Demo sounds on (bit 6 = 1)
                ip[4] = 0x00;
            }
            McrGameProfile::StarGrds => {
                if coin1 {
                    ip[0] &= !0x01;
                }
                if coin2 {
                    ip[0] &= !0x02;
                }
                if start1 {
                    ip[0] &= !0x04;
                }
                if start2 {
                    ip[0] &= !0x08;
                }
                if svc1 {
                    ip[0] &= !0x40;
                }
                if service {
                    ip[0] &= !0x80;
                }
                if self.input_mux != 0 {
                    ip[0] = (ip[0] & !0x0A)
                        | if p3.has(ArcadePad::COIN) { 0x00 } else { 0x02 }
                        | if p3.has(ArcadePad::START) { 0x00 } else { 0x08 };
                }
                ip[0] = (ip[0] & !0x10) | ((self.secondary_sound.status() & 1) << 4);
                // Twin-stick: Left stick / D-pad = Move, Right stick / face diamond = Fire.
                for (slot, p) in [(1usize, 0usize), (2usize, 1usize), (4usize, 2usize)] {
                    let pad = input.pads[p];
                    let axes = input.axes[p];
                    let mut b = 0xFFu8;
                    if pad.has(ArcadePad::BTN4) || axes[3] > 12_000 {
                        b &= !0x01;
                    }
                    if pad.has(ArcadePad::BTN1) || axes[3] < -12_000 {
                        b &= !0x02;
                    }
                    if pad.has(ArcadePad::BTN3) || axes[2] < -12_000 {
                        b &= !0x04;
                    }
                    if pad.has(ArcadePad::BTN2) || axes[2] > 12_000 {
                        b &= !0x08;
                    }
                    if pad.has(ArcadePad::UP) || axes[1] > 12_000 {
                        b &= !0x10;
                    }
                    if pad.has(ArcadePad::DOWN) || axes[1] < -12_000 {
                        b &= !0x20;
                    }
                    if pad.has(ArcadePad::LEFT) || axes[0] < -12_000 {
                        b &= !0x40;
                    }
                    if pad.has(ArcadePad::RIGHT) || axes[0] > 12_000 {
                        b &= !0x80;
                    }
                    ip[slot] = b;
                }
                ip[3] = 0xFF;
            }
            McrGameProfile::SpyHunt | McrGameProfile::TurboTag => {
                if coin1 {
                    ip[0] &= !0x01;
                }
                if coin2 {
                    ip[0] &= !0x02;
                }
                if self.gear.high() {
                    ip[0] &= !0x10;
                }
                if svc1 {
                    ip[0] &= !0x40;
                }
                if service {
                    ip[0] &= !0x80;
                }
                // IP1: the cabinet's buttons on the driving layout's extras, and CSD status
                // bits 5..6 (`mcr3.cpp`).
                let drive = Drive::read(input, 0);
                let mut ip1 = 0x9Fu8;
                if self.profile == McrGameProfile::SpyHunt {
                    // X machine guns, Y missiles, B oil slick, L2 smoke screen, Start the van.
                    let [guns, missiles, oil, smoke] = drive.extra;
                    for (held, bit) in
                        [(oil, 0x01), (missiles, 0x02), (start1, 0x04), (smoke, 0x08), (guns, 0x10)]
                    {
                        if held {
                            ip1 &= !bit;
                        }
                    }
                } else {
                    // X right trigger, Y left trigger, B center button.
                    let [right, left, center, _] = drive.extra;
                    for (held, bit) in [
                        (start1, 0x01),
                        (left, 0x02),
                        (center, 0x04),
                        (start2, 0x08),
                        (right, 0x10),
                    ] {
                        if held {
                            ip1 &= !bit;
                        }
                    }
                }
                ip1 |= (self.secondary_sound.status() & 0x03) << 5;
                ip[1] = ip1;
                // IP2: multiplexed ADC0804 steering wheel / gas pedal
                ip[2] = if self.input_mux != 0 {
                    // Steering wheel (0x34..=0xB4, center 0x74)
                    (116.0 + self.steer_pos[0] * 64.0).clamp(52.0, 180.0) as u8
                } else {
                    // Gas pedal (0x30..=0xFF)
                    (48.0 + self.gas_pos[0] * 207.0).clamp(48.0, 255.0) as u8
                };
                // Demo sounds ON (bit 1 = 0)
                ip[3] = 0xFD;
            }
            McrGameProfile::Crater => {
                if coin1 {
                    ip[0] &= !0x01;
                }
                if coin2 {
                    ip[0] &= !0x02;
                }
                if start1 {
                    ip[0] &= !0x04;
                }
                if start2 {
                    ip[0] &= !0x08;
                }
                if p1.has(ArcadePad::BTN1) {
                    ip[0] &= !0x10;
                }
                if svc1 {
                    ip[0] &= !0x40;
                }
                if service {
                    ip[0] &= !0x80;
                }
                ip[1] = self.dial_pos[0] as u8;
                if p1.has(ArcadePad::UP) {
                    ip[2] &= !0x04;
                }
                if p1.has(ArcadePad::DOWN) {
                    ip[2] &= !0x08;
                }
                if p1.has(ArcadePad::BTN3) {
                    ip[2] &= !0x10;
                }
                if p1.has(ArcadePad::BTN2) {
                    ip[2] &= !0x40;
                }
                ip[3] = 0xFF;
            }
        }
        ip
    }

    fn maxrpm_adc_inputs(&self) -> [u8; 4] {
        let g1 = 0xFFu8.saturating_sub((self.gas_pos[0] * 207.0) as u8).max(0x30);
        let g2 = 0xFFu8.saturating_sub((self.gas_pos[1] * 207.0) as u8).max(0x30);
        let s1 = (116.0 - self.steer_pos[0] * 64.0).clamp(52.0, 180.0) as u8;
        let s2 = (116.0 - self.steer_pos[1] * 64.0).clamp(52.0, 180.0) as u8;
        // ch1 player 2's pedal, ch2 player 1's, ch3 player 2's wheel, ch4 player 1's
        // (`mcr3.cpp` MONO.IP1 and ALT1..3).
        [g2, g1, s2, s1]
    }

    fn render_frame(&mut self) {
        self.pri_buf.fill(0);
        match self.board {
            McrBoard::McrScroll => self.render_spyhunt_frame(),
            McrBoard::McrMono => self.render_mcrmono_frame(),
            _ => self.render_mcr123_frame(),
        }

        if self.profile.flip_x_output() {
            for y in 0..self.height {
                let row = &mut self.frame_rgba[y * self.width * 4..(y + 1) * self.width * 4];
                for x in 0..(self.width / 2) {
                    let rx = self.width - 1 - x;
                    for c in 0..4 {
                        row.swap(x * 4 + c, rx * 4 + c);
                    }
                }
            }
        }
        if self.profile.flip_y_output() {
            let row_bytes = self.width * 4;
            for y in 0..(self.height / 2) {
                let ry = self.height - 1 - y;
                let (top, bot) = self.frame_rgba.split_at_mut(ry * row_bytes);
                top[y * row_bytes..(y + 1) * row_bytes].swap_with_slice(&mut bot[..row_bytes]);
            }
        }
    }

    fn render_mcr123_frame(&mut self) {
        let flip = self.cocktail_flip;
        let w = self.width;
        let h = self.height;

        let bg_mask = if self.bg_tile_count.is_power_of_two() { self.bg_tile_count - 1 } else { 0 };
        let has_bg = !self.bg_tiles.is_empty() && self.bg_tile_count > 0;

        // 1. Background 32x30 tilemap (8x8 tiles scaled 2x2 -> 16x16).
        for row in 0..30usize {
            for col in 0..32usize {
                let tile_idx = row * 32 + col;
                let (code, color, flipx, flipy, category) = match self.board {
                    McrBoard::Mcr90009 => {
                        let c = usize::from(self.videoram[tile_idx]);
                        (c, 0usize, false, false, 1u8)
                    }
                    McrBoard::Mcr90010 | McrBoard::Mcr91475 => {
                        let d = u16::from(self.videoram[tile_idx * 2])
                            | (u16::from(self.videoram[tile_idx * 2 + 1]) << 8);
                        (
                            usize::from(d & 0x1FF),
                            usize::from((d >> 11) & 3),
                            (d & 0x0200) != 0,
                            (d & 0x0400) != 0,
                            ((d >> 14) & 3) as u8,
                        )
                    }
                    _ => {
                        let d = u16::from(self.videoram[tile_idx * 2])
                            | (u16::from(self.videoram[tile_idx * 2 + 1]) << 8);
                        (
                            usize::from(d & 0x3FF),
                            usize::from((d >> 12) & 3),
                            (d & 0x0400) != 0,
                            (d & 0x0800) != 0,
                            ((d >> 14) & 3) as u8,
                        )
                    }
                };
                let dst_col = if flip { 31 - col } else { col };
                let dst_row = if flip { 29 - row } else { row };
                let fx = flipx ^ flip;
                let fy = flipy ^ flip;
                let pri_val = category << 4;
                let pal_base = color * 16;
                let tile_base = if has_bg {
                    let t = if bg_mask != 0 { code & bg_mask } else { code % self.bg_tile_count };
                    t * 64
                } else {
                    0
                };
                let bx = dst_col * 16;
                let by = dst_row * 16;

                if bx + 16 <= w && by + 16 <= h {
                    for ty in 0..8usize {
                        let sy = if fy { 7 - ty } else { ty };
                        let y0 = by + ty * 2;
                        let p0 = y0 * w + bx;
                        let p1 = p0 + w;
                        self.pri_buf[p0..p0 + 16].fill(pri_val);
                        self.pri_buf[p1..p1 + 16].fill(pri_val);
                        let row_off = p0 * 4;
                        if has_bg {
                            let trow = &self.bg_tiles[tile_base + sy * 8..tile_base + sy * 8 + 8];
                            for tx in 0..8usize {
                                let pen = usize::from(trow[if fx { 7 - tx } else { tx }]);
                                let rgba = self.palette_rgba[(pal_base + pen) & 0x7F];
                                let o = row_off + tx * 8;
                                self.frame_rgba[o..o + 4].copy_from_slice(&rgba);
                                self.frame_rgba[o + 4..o + 8].copy_from_slice(&rgba);
                            }
                        } else {
                            let rgba = self.palette_rgba[pal_base & 0x7F];
                            for tx in 0..16usize {
                                let o = row_off + tx * 4;
                                self.frame_rgba[o..o + 4].copy_from_slice(&rgba);
                            }
                        }
                        self.frame_rgba.copy_within(row_off..row_off + 64, p1 * 4);
                    }
                } else {
                    for ty in 0..8usize {
                        let sy = if fy { 7 - ty } else { ty };
                        for tx in 0..8usize {
                            let sx = if fx { 7 - tx } else { tx };
                            let pen = if has_bg {
                                usize::from(self.bg_tiles[tile_base + sy * 8 + sx])
                            } else {
                                0
                            };
                            let rgba = self.palette_rgba[(pal_base + pen) & 0x7F];
                            let px = bx + tx * 2;
                            let py = by + ty * 2;
                            for dy in 0..2usize {
                                let y = py + dy;
                                if y >= h {
                                    continue;
                                }
                                for dx in 0..2usize {
                                    let x = px + dx;
                                    if x >= w {
                                        continue;
                                    }
                                    let p_idx = y * w + x;
                                    self.pri_buf[p_idx] = pri_val;
                                    self.frame_rgba[p_idx * 4..p_idx * 4 + 4]
                                        .copy_from_slice(&rgba);
                                }
                            }
                        }
                    }
                }
            }
        }

        if self.sprite_count == 0 {
            return;
        }
        let spr_mask = if self.sprite_count.is_power_of_two() { self.sprite_count - 1 } else { 0 };

        // 2. Sprites: 91399 (MCR-I/II) or 91464 (MCR-III / Journey).
        match self.board {
            McrBoard::Mcr90009 | McrBoard::Mcr90010 => {
                // 91399 renderer: forward pass, ORing sprite pixels with pri_buf.
                for offs in (0..0x200).step_by(4) {
                    let raw_code = usize::from(self.spriteram[offs + 1] & 0x3F);
                    let code = if spr_mask != 0 {
                        raw_code & spr_mask
                    } else {
                        raw_code % self.sprite_count
                    };
                    let mut hflip = if (self.spriteram[offs + 1] & 0x40) != 0 { 31 } else { 0 };
                    let mut vflip = if (self.spriteram[offs + 1] & 0x80) != 0 { 31 } else { 0 };
                    let mut sx = (i32::from(self.spriteram[offs + 2]) - 4) * 2;
                    let mut sy = (240 - i32::from(self.spriteram[offs])) * 2;
                    if flip {
                        hflip ^= 31;
                        vflip ^= 31;
                        sx = 466 - sx + self.sprite_xoffs_flip;
                        sy = 450 - sy;
                    } else {
                        sx += self.sprite_xoffs;
                    }
                    sx &= 0x1FF;
                    sy &= 0x1FF;
                    let spr_base = code * 1024;
                    for y in 0..32usize {
                        let py = ((sy + y as i32) & 0x1FF) as usize;
                        if py < h {
                            let row_off = spr_base + (y ^ vflip) * 32;
                            let row_pix = &self.sprites[row_off..row_off + 32];
                            let row_base = py * w;
                            for x in 0..32usize {
                                let sp = row_pix[x ^ hflip];
                                if sp == 0 {
                                    continue;
                                }
                                let px = ((sx + x as i32) & 0x1FF) as usize;
                                if px < w {
                                    let p_idx = row_base + px;
                                    let pix = self.pri_buf[p_idx] | sp;
                                    self.pri_buf[p_idx] = pix;
                                    if (pix & 0x07) != 0 {
                                        let rgba = self.palette_rgba[usize::from(pix & 0x7F)];
                                        self.frame_rgba[p_idx * 4..p_idx * 4 + 4]
                                            .copy_from_slice(&rgba);
                                    }
                                }
                            }
                        }
                    }
                }
            }
            _ => {
                // 91464 Super Video Gen renderer: reverse pass (topmost to bottommost).
                let colormask = if self.board == McrBoard::Mcr91475 { 0x40u8 } else { 0x00u8 };
                for offs in (0..0x200).step_by(4).rev() {
                    let flags = self.spriteram[offs + 1];
                    let raw_code =
                        usize::from(self.spriteram[offs + 2]) + 256 * usize::from((flags >> 3) & 1);
                    let code = if spr_mask != 0 {
                        raw_code & spr_mask
                    } else {
                        raw_code % self.sprite_count
                    };
                    let color = (((!flags & 3) << 4) & 0x30) | colormask;
                    let mut hflip = if (flags & 0x10) != 0 { 31 } else { 0 };
                    let mut vflip = if (flags & 0x20) != 0 { 31 } else { 0 };
                    let mut sx = (i32::from(self.spriteram[offs + 3]) - 3) * 2;
                    let mut sy = (241 - i32::from(self.spriteram[offs])) * 2;
                    if flip {
                        hflip ^= 31;
                        vflip ^= 31;
                        sx = 480 - sx;
                        sy = 452 - sy;
                    }
                    sx &= 0x1FF;
                    sy &= 0x1FF;
                    let spr_base = code * 1024;
                    for y in 0..32usize {
                        let py = ((sy + y as i32) & 0x1FF) as usize;
                        if (2..h).contains(&py) {
                            let row_off = spr_base + (y ^ vflip) * 32;
                            let row_pix = &self.sprites[row_off..row_off + 32];
                            let row_base = py * w;
                            for x in 0..32usize {
                                let pen = row_pix[x ^ hflip];
                                if pen == 0 {
                                    continue;
                                }
                                let px = ((sx + x as i32) & 0x1FF) as usize;
                                if px < w {
                                    let p_idx = row_base + px;
                                    if self.pri_buf[p_idx] != 0xFF {
                                        let pix = color | pen;
                                        if (pix & 0x0F) != 0 {
                                            self.pri_buf[p_idx] = 0xFF;
                                            if (pix & 0x07) != 0 {
                                                let rgba =
                                                    self.palette_rgba[usize::from(pix & 0x7F)];
                                                self.frame_rgba[p_idx * 4..p_idx * 4 + 4]
                                                    .copy_from_slice(&rgba);
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    fn render_mcrmono_frame(&mut self) {
        let flip = self.cocktail_flip;
        let w = self.width;
        let h = self.height;

        // 1. Monoboard 32x30 tilemap (color = ((data >> 12) & 3) ^ 3).
        for row in 0..30usize {
            for col in 0..32usize {
                let tile_idx = row * 32 + col;
                let d = u16::from(self.videoram[tile_idx * 2])
                    | (u16::from(self.videoram[tile_idx * 2 + 1]) << 8);
                let code = usize::from((d & 0x3FF) | ((d >> 4) & 0x400));
                let color = usize::from(((d >> 12) & 3) ^ 3);
                let fx = ((d & 0x0400) != 0) ^ flip;
                let fy = ((d & 0x0800) != 0) ^ flip;
                let dst_col = if flip { 31 - col } else { col };
                let dst_row = if flip { 29 - row } else { row };
                let pal_base = color * 16;
                let tile_base =
                    if self.bg_tile_count > 0 { (code % self.bg_tile_count) * 64 } else { 0 };

                for ty in 0..8usize {
                    let sy = if fy { 7 - ty } else { ty };
                    for tx in 0..8usize {
                        let sx = if fx { 7 - tx } else { tx };
                        let pen = if !self.bg_tiles.is_empty() {
                            usize::from(self.bg_tiles[tile_base + sy * 8 + sx])
                        } else {
                            0
                        };
                        let rgba = self.palette_rgba[(pal_base + pen) & 0x3F];
                        let px = dst_col * 16 + tx * 2;
                        let py = dst_row * 16 + ty * 2;
                        for dy in 0..2usize {
                            let y = py + dy;
                            if y >= h {
                                continue;
                            }
                            for dx in 0..2usize {
                                let x = px + dx;
                                if x >= w {
                                    continue;
                                }
                                let p_idx = y * w + x;
                                self.frame_rgba[p_idx * 4..p_idx * 4 + 4].copy_from_slice(&rgba);
                            }
                        }
                    }
                }
            }
        }

        self.render_mcr3_sprites(0x03, 0, 0);
    }

    fn render_spyhunt_frame(&mut self) {
        let w = self.width;
        let h = self.height;
        let scrollx = i32::from(self.spyhunt_scrollx) * 2 + self.spyhunt_scroll_offset;
        let scrolly = i32::from(self.spyhunt_scrolly) * 2;
        let bg_mask = if self.bg_tile_count.is_power_of_two() { self.bg_tile_count - 1 } else { 0 };
        let has_bg = self.bg_tile_count > 0;
        let bg_pal = &self.palette_rgba[48..64];

        // 1. 64x32 scrolling background (tiles are 64x32 pixels -> 4096x1024 map, 2x2 doubled).
        for y in 0..h {
            let map_y = (y as i32).wrapping_add(scrolly) as usize & 1023;
            let row_off = y * w * 4;
            if y > 0 && (map_y & 1) == 1 {
                let prev_off = (y - 1) * w * 4;
                self.frame_rgba.copy_within(prev_off..prev_off + w * 4, row_off);
                continue;
            }
            let tile_row = map_y >> 5;
            let in_ty = (map_y & 31) >> 1;
            let vram_row_bits = (tile_row & 0x0F) | ((tile_row & 0x10) << 6);

            let mut x = 0usize;
            while x < w {
                let map_x = (x as i32).wrapping_add(scrollx) as usize & 4095;
                let tile_col = map_x >> 6;
                let fine_x = map_x & 63;
                let run = (64 - fine_x).min(w - x);

                if has_bg {
                    let vram_off = (vram_row_bits | ((tile_col & 0x3F) << 4)) & 0x7FF;
                    let data = self.videoram[vram_off];
                    let code = usize::from((data & 0x3F) | ((data >> 1) & 0x40));
                    let flipy = (data & 0x40) != 0;
                    let sy = if flipy { 15 - in_ty } else { in_ty };
                    let t = if bg_mask != 0 { code & bg_mask } else { code % self.bg_tile_count };
                    let trow = &self.bg_tiles[t * 512 + sy * 32..t * 512 + sy * 32 + 32];
                    for k in 0..run {
                        let pen = usize::from(trow[(fine_x + k) >> 1]);
                        let dst = row_off + (x + k) * 4;
                        self.frame_rgba[dst..dst + 4].copy_from_slice(&bg_pal[pen]);
                    }
                } else {
                    let rgba = bg_pal[0];
                    for k in 0..run {
                        let dst = row_off + (x + k) * 4;
                        self.frame_rgba[dst..dst + 4].copy_from_slice(&rgba);
                    }
                }
                x += run;
            }
        }

        // 2. Sprites (dx = -12).
        self.render_mcr3_sprites(self.spyhunt_sprite_color_mask, -12, 0);

        // 3. 32x32 column-major 16x16 alpha overlay (scrollx = 16, transparent pen 0).
        if self.alpha_tile_count > 0 {
            let alpha_mask =
                if self.alpha_tile_count.is_power_of_two() { self.alpha_tile_count - 1 } else { 0 };
            let alpha_pal = &self.palette_rgba[64..80];
            for y in 0..h {
                let tile_row = (y >> 4) & 31;
                let in_ty = (y & 15) >> 1;
                let row_off = y * w * 4;
                let mut x = 0usize;
                while x < w {
                    let ax = (x + 16) & 511;
                    let tile_col = (ax >> 4) & 31;
                    let fine_x = ax & 15;
                    let run = (16 - fine_x).min(w - x);
                    let a_off = (tile_col * 32 + tile_row) & 0x3FF;
                    let raw = usize::from(self.alpharam[a_off]);
                    let code = if alpha_mask != 0 {
                        raw & alpha_mask
                    } else {
                        raw % self.alpha_tile_count
                    };
                    let trow = &self.alpha_tiles[code * 64 + in_ty * 8..code * 64 + in_ty * 8 + 8];
                    for k in 0..run {
                        let pen = usize::from(trow[(fine_x + k) >> 1]);
                        if pen != 0 {
                            let dst = row_off + (x + k) * 4;
                            self.frame_rgba[dst..dst + 4].copy_from_slice(&alpha_pal[pen]);
                        }
                    }
                    x += run;
                }
            }
        }
    }

    fn render_mcr3_sprites(&mut self, color_mask: u8, dx: i32, dy: i32) {
        if self.sprite_count == 0 {
            return;
        }
        let w = self.width;
        let h = self.height;
        let flip = self.cocktail_flip;

        for offs in (0..0x200).step_by(4).rev() {
            if self.spriteram[offs] == 0 {
                continue;
            }
            let flags = self.spriteram[offs + 1];
            let code = (usize::from(self.spriteram[offs + 2])
                + 256 * usize::from((flags >> 3) & 1))
                % self.sprite_count;
            let color = usize::from(!flags & color_mask);
            let mut hflip = if (flags & 0x10) != 0 { 31 } else { 0 };
            let mut vflip = if (flags & 0x20) != 0 { 31 } else { 0 };
            let mut sx = (i32::from(self.spriteram[offs + 3]) - 3) * 2 + dx;
            let mut sy = (241 - i32::from(self.spriteram[offs])) * 2 + dy;
            if flip {
                hflip ^= 31;
                vflip ^= 31;
                sx = 480 - sx;
                sy = 452 - sy;
            }
            let spr_base = code * 1024;
            let pal_base = color * 16;
            for y in 0..32usize {
                let py = sy + y as i32;
                if py < 0 || py >= h as i32 {
                    continue;
                }
                let py_u = py as usize;
                let row_off = spr_base + (y ^ vflip) * 32;
                for x in 0..32usize {
                    let px = sx + x as i32;
                    if px < 0 || px >= w as i32 {
                        continue;
                    }
                    let p_idx = py_u * w + px as usize;
                    if self.pri_buf[p_idx] != 0 {
                        continue;
                    }
                    let pen = self.sprites[row_off + (x ^ hflip)];
                    if pen == 0 {
                        continue;
                    }
                    self.pri_buf[p_idx] = 1;
                    if pen != 8 {
                        let rgba = self.palette_rgba[(pal_base + usize::from(pen)) & 0x3F];
                        self.frame_rgba[p_idx * 4..p_idx * 4 + 4].copy_from_slice(&rgba);
                    }
                }
            }
        }
    }
}

struct McrMainBus<'a> {
    drv: &'a mut McrDriver,
    ip: [u8; 5],
    adc_inputs: [u8; 4],
    render_audio: bool,
    cpu_hz: u64,
    last_ctc_cycle: u64,
    last_ssio_cycle: u64,
    ssio_rem: u64,
    last_sec_cycle: u64,
    sec_rem: u64,
    /// The last opcode fetch read `ED`: a `4D` next is `RETI`, which the CTC watches for.
    after_ed: bool,
}

impl McrMainBus<'_> {
    fn sync_ctc(&mut self, at: u64) {
        if at > self.last_ctc_cycle {
            let delta = (at - self.last_ctc_cycle) as u32;
            self.last_ctc_cycle = at;
            self.drv.ctc.step(delta);
        }
    }

    fn sync_audio(&mut self, at: u64) {
        if let Some(ssio) = self.drv.ssio.as_mut()
            && at > self.last_ssio_cycle
        {
            let delta = at - self.last_ssio_cycle;
            self.last_ssio_cycle = at;
            let num = delta * SSIO_CPU_HZ + self.ssio_rem;
            let cycles = (num / self.cpu_hz) as u32;
            self.ssio_rem = num % self.cpu_hz;
            if cycles > 0 {
                ssio.step_cycles(cycles, self.render_audio);
            }
        }
        let sec_hz = self.drv.secondary_sound.clock_hz();
        if sec_hz > 0 && at > self.last_sec_cycle {
            let delta = at - self.last_sec_cycle;
            self.last_sec_cycle = at;
            let num = delta * sec_hz + self.sec_rem;
            let cycles = (num / self.cpu_hz) as u32;
            self.sec_rem = num % self.cpu_hz;
            if cycles > 0 {
                self.drv.secondary_sound.step_cycles(cycles, self.render_audio);
            }
        }
    }

    fn handle_op4(&mut self, data: u8, at: u64) {
        self.sync_audio(at);
        match self.drv.profile {
            McrGameProfile::Wacko => {
                self.drv.input_mux = data & 1;
            }
            McrGameProfile::DemoDerb => {
                if (data & 0x40) != 0 {
                    self.drv.input_mux = 1;
                }
                if (data & 0x80) != 0 {
                    self.drv.input_mux = 0;
                }
                if let SecondarySound::TurboCs(tcs) = &mut self.drv.secondary_sound {
                    tcs.write(data);
                }
            }
            McrGameProfile::DotronEnv | McrGameProfile::NflFoot => {
                if let SecondarySound::SquawkNTalk(snt) = &mut self.drv.secondary_sound {
                    snt.sound_select(data & 0x0F);
                    snt.sound_int((data & 0x10) != 0);
                }
                self.drv.last_op4 = data;
            }
            McrGameProfile::SpyHunt | McrGameProfile::TurboTag => {
                self.drv.input_mux = (data >> 7) & 1;
                self.drv.last_op4 = data;
                if let SecondarySound::Csd(csd) = &mut self.drv.secondary_sound {
                    csd.write_csd_data(data & 0x0F);
                    csd.write_csd_sirq((data & 0x10) != 0);
                }
            }
            _ => {
                self.drv.last_op4 = data;
            }
        }
    }
}

impl McrMainBus<'_> {
    /// Spy Hunter's and Turbo Tag's ADC0804 on IP2: the wheel with the mux set, else the gas
    /// (`mcr3.cpp`: Spy Hunter's wheel 0x34..0xB4 centred on 0x74 and gas 0x30..0xFF; Turbo
    /// Tag's wheel 0x00..0xFF centred on 0x60 and gas 60..180, 5 more on odd frames).
    fn spyhunt_ip2(&self) -> u8 {
        let (steer, gas) = (self.drv.steer_pos[0], self.drv.gas_pos[0]);
        match (self.drv.profile, self.drv.input_mux != 0) {
            (McrGameProfile::TurboTag, true) if steer < 0.0 => (96.0 + steer * 96.0).max(0.0) as u8,
            (McrGameProfile::TurboTag, true) => (96.0 + steer * 159.0).min(255.0) as u8,
            (McrGameProfile::TurboTag, false) => {
                let odd = if self.drv.frame_counter & 1 != 0 { 5.0 } else { 0.0 };
                (60.0 + gas * 120.0 + odd).min(255.0) as u8
            }
            (_, true) => (116.0 + steer * 64.0).clamp(52.0, 180.0) as u8,
            (_, false) => (48.0 + gas * 207.0).clamp(48.0, 255.0) as u8,
        }
    }

    /// Demolition Derby's port 1 or 2: the buttons of the frame and the wheel of the pair that
    /// the mux selects as it is read (`mcr.cpp` demoderb_ip1_r/ip2_r, `mcr3.cpp` demoderm):
    /// players 1 and 2, or 3 and 4 with the mux set.
    fn demoderb_wheel_port(&self, n: usize) -> u8 {
        let dial = self.drv.dial_pos[if self.drv.input_mux != 0 { n + 1 } else { n - 1 }];
        (self.ip[n] & 0x03) | ((!(dial as u8) & 0x3F) << 2)
    }
}

impl Z80Bus for McrMainBus<'_> {
    fn fetch(&mut self, address: u16, at: u64) -> u8 {
        let v = self.read(address, at);
        if self.after_ed && v == 0x4D {
            self.sync_ctc(at);
            self.drv.ctc.reti();
        }
        self.after_ed = v == 0xED && !self.after_ed;
        v
    }
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match self.drv.board {
            McrBoard::Mcr90009 => match address {
                0x0000..=0x6FFF => {
                    self.drv.main_rom.get(usize::from(address)).copied().unwrap_or(0xFF)
                }
                0x7000..=0x7FFF => self.drv.nvram[usize::from(address & 0x7FF)],
                0x8000..=0x81FF if self.drv.profile == McrGameProfile::DrawPoker => {
                    self.drv.extra_ram[usize::from(address & 0x1FF)]
                }
                0xF000..=0xF3FF => self.drv.spriteram[usize::from(address & 0x1FF)],
                0xFC00..=0xFFFF => self.drv.videoram[usize::from(address & 0x3FF)],
                _ => 0xFF,
            },
            McrBoard::Mcr90010 | McrBoard::Mcr91475 => match address {
                0x0000..=0xBFFF => {
                    self.drv.main_rom.get(usize::from(address)).copied().unwrap_or(0xFF)
                }
                0xC000..=0xDFFF => self.drv.nvram[usize::from(address & 0x7FF)],
                // MAME cpu_90010_map: 0xE000..=0xE1FF mirror 0x1600 -> 0xE000..=0xE7FF & 0xF000..=0xF7FF.
                0xE000..=0xE7FF | 0xF000..=0xF7FF => {
                    self.drv.spriteram[usize::from(address & 0x1FF)]
                }
                // MAME cpu_90010_map: 0xE800..=0xEFFF mirror 0x1000 -> 0xE800..=0xEFFF & 0xF800..=0xFFFF.
                0xE800..=0xEFFF | 0xF800..=0xFFFF => {
                    let off = usize::from(address & 0x7FF);
                    if self.drv.profile == McrGameProfile::TwoTigerDedicated {
                        let eff = ((off << 1) & 0x7FE) | ((off >> 10) & 1);
                        self.drv.videoram[eff]
                    } else {
                        self.drv.videoram[off]
                    }
                }
            },
            McrBoard::Mcr91490 => match address {
                0x0000..=0xDFFF => {
                    self.drv.main_rom.get(usize::from(address)).copied().unwrap_or(0xFF)
                }
                0xE000..=0xE7FF => self.drv.nvram[usize::from(address & 0x7FF)],
                0xE800..=0xEBFF => self.drv.spriteram[usize::from(address & 0x1FF)],
                0xF000..=0xF7FF => self.drv.videoram[usize::from(address & 0x7FF)],
                _ => 0xFF,
            },
            McrBoard::McrMono => match address {
                0x0000..=0xDFFF => {
                    self.drv.main_rom.get(usize::from(address)).copied().unwrap_or(0xFF)
                }
                0xE000..=0xE7FF => self.drv.nvram[usize::from(address & 0x7FF)],
                0xE800..=0xE9FF => self.drv.spriteram[usize::from(address & 0x1FF)],
                0xEA00..=0xEBFF => self.drv.extra_ram[usize::from(address & 0x1FF)],
                0xF000..=0xF7FF => self.drv.videoram[usize::from(address & 0x7FF)],
                0xF800..=0xFFFF => {
                    self.drv.main_rom.get(usize::from(address)).copied().unwrap_or(0xFF)
                }
                _ => 0xFF,
            },
            McrBoard::McrScroll => match address {
                0x0000..=0xDFFF => {
                    if self.drv.profile == McrGameProfile::TurboTag && address == 0x0B53 {
                        return 0x92;
                    }
                    self.drv.main_rom.get(usize::from(address)).copied().unwrap_or(0xFF)
                }
                0xE000..=0xE7FF => self.drv.videoram[usize::from(address & 0x7FF)],
                0xE800..=0xEFFF => self.drv.alpharam[usize::from(address & 0x3FF)],
                0xF000..=0xF7FF => self.drv.nvram[usize::from(address & 0x7FF)],
                0xF800..=0xF9FF => self.drv.spriteram[usize::from(address & 0x1FF)],
                _ => 0xFF,
            },
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match self.drv.board {
            McrBoard::Mcr90009 => match address {
                0x7000..=0x7FFF => self.drv.nvram[usize::from(address & 0x7FF)] = value,
                0x8000..=0x81FF if self.drv.profile == McrGameProfile::DrawPoker => {
                    self.drv.extra_ram[usize::from(address & 0x1FF)] = value;
                }
                0xF000..=0xF3FF => self.drv.spriteram[usize::from(address & 0x1FF)] = value,
                0xF400..=0xF7FF => {
                    let idx = usize::from(address & 0x1F);
                    self.drv.palette_raw[idx] =
                        (self.drv.palette_raw[idx] & 0xFF00) | u16::from(value);
                    self.drv.palette_rgba[idx] = mcr_rbg444_to_rgba(self.drv.palette_raw[idx]);
                }
                0xF800..=0xFBFF => {
                    let idx = usize::from(address & 0x1F);
                    self.drv.palette_raw[idx] =
                        (self.drv.palette_raw[idx] & 0x00FF) | (u16::from(value) << 8);
                    self.drv.palette_rgba[idx] = mcr_rbg444_to_rgba(self.drv.palette_raw[idx]);
                }
                0xFC00..=0xFFFF => self.drv.videoram[usize::from(address & 0x3FF)] = value,
                _ => {}
            },
            McrBoard::Mcr90010 | McrBoard::Mcr91475 => match address {
                0xC000..=0xDFFF => self.drv.nvram[usize::from(address & 0x7FF)] = value,
                // MAME cpu_90010_map: 0xE000..=0xE1FF mirror 0x1600 -> 0xE000..=0xE7FF & 0xF000..=0xF7FF.
                0xE000..=0xE7FF | 0xF000..=0xF7FF => {
                    self.drv.spriteram[usize::from(address & 0x1FF)] = value;
                }
                // MAME cpu_90010_map: 0xE800..=0xEFFF mirror 0x1000 -> 0xE800..=0xEFFF & 0xF800..=0xFFFF.
                0xE800..=0xEFFF | 0xF800..=0xFFFF => {
                    let off = usize::from(address & 0x7FF);
                    if self.drv.profile == McrGameProfile::TwoTigerDedicated {
                        let eff = ((off << 1) & 0x7FE) | ((off >> 10) & 1);
                        self.drv.videoram[eff] = value;
                        if (eff & 0x780) == 0x780 {
                            let idx = ((off & 0x400) >> 5) | ((off >> 1) & 0x1F);
                            self.drv
                                .set_mcr_color(idx, u16::from(value) | (((off & 1) as u16) << 8));
                        }
                    } else {
                        self.drv.videoram[off] = value;
                        if (off & 0x780) == 0x780 {
                            self.drv.set_mcr_color(
                                (off >> 1) & 0x3F,
                                u16::from(value) | (((off & 1) as u16) << 8),
                            );
                        }
                    }
                }
                _ => {}
            },
            McrBoard::Mcr91490 => match address {
                0xE000..=0xE7FF => self.drv.nvram[usize::from(address & 0x7FF)] = value,
                0xE800..=0xEBFF => self.drv.spriteram[usize::from(address & 0x1FF)] = value,
                0xF000..=0xF7FF => self.drv.videoram[usize::from(address & 0x7FF)] = value,
                0xF800..=0xFFFF => {
                    let off = usize::from(address & 0x7F);
                    self.drv.set_mcr_color(off >> 1, u16::from(value) | (((off & 1) as u16) << 8));
                }
                _ => {}
            },
            McrBoard::McrMono => match address {
                0xE000..=0xE7FF => self.drv.nvram[usize::from(address & 0x7FF)] = value,
                0xE800..=0xE9FF => self.drv.spriteram[usize::from(address & 0x1FF)] = value,
                0xEA00..=0xEBFF => self.drv.extra_ram[usize::from(address & 0x1FF)] = value,
                0xEC00..=0xEFFF => {
                    let off = usize::from(address & 0x7F);
                    self.drv.set_mcr_color(off >> 1, u16::from(value) | (((off & 1) as u16) << 8));
                }
                0xF000..=0xF7FF => self.drv.videoram[usize::from(address & 0x7FF)] = value,
                _ => {}
            },
            McrBoard::McrScroll => match address {
                0xE000..=0xE7FF => self.drv.videoram[usize::from(address & 0x7FF)] = value,
                0xE800..=0xEFFF => self.drv.alpharam[usize::from(address & 0x3FF)] = value,
                0xF000..=0xF7FF => self.drv.nvram[usize::from(address & 0x7FF)] = value,
                0xF800..=0xF9FF => self.drv.spriteram[usize::from(address & 0x1FF)] = value,
                0xFA00..=0xFBFF => {
                    let off = usize::from(address & 0x7F);
                    self.drv.set_mcr_color(off >> 1, u16::from(value) | (((off & 1) as u16) << 8));
                }
                _ => {}
            },
        }
    }

    fn input(&mut self, port: u16, at: u64) -> u8 {
        let p = (port & 0xFF) as u8;
        if self.drv.board == McrBoard::McrMono {
            if p >= 0xF0 {
                self.sync_ctc(at);
                return self.drv.ctc.read(p & 3);
            }
            if p < 0x80 {
                let idx = usize::from(p & 7);
                if idx < 5 {
                    if matches!(
                        self.drv.profile,
                        McrGameProfile::Rampage
                            | McrGameProfile::PowerDrv
                            | McrGameProfile::StarGrds
                    ) {
                        self.sync_audio(at);
                        let mut v = self.ip[idx];
                        let st = self.drv.secondary_sound.status() & 1;
                        if (self.drv.profile == McrGameProfile::Rampage && idx == 4)
                            || (self.drv.profile == McrGameProfile::PowerDrv && idx == 2)
                        {
                            v = (v & 0x7F) | (st << 7);
                        } else if self.drv.profile == McrGameProfile::StarGrds && idx == 0 {
                            v = (v & !0x10) | (st << 4);
                        }
                        return v;
                    }
                    if self.drv.profile == McrGameProfile::MaxRpm && idx == 1 {
                        return self.drv.latched_input;
                    }
                    if self.drv.profile == McrGameProfile::DemoDerbMono && (idx == 1 || idx == 2) {
                        return self.demoderb_wheel_port(idx);
                    }
                    return self.ip[idx];
                }
            }
            return 0xFF;
        }

        // Standard SSIO + CTC port map (MCR 1/2/3 & MCR Scrolling).
        match p {
            0x00..=0x1F => {
                let low = p & 7;
                if low < 5 {
                    if self.drv.profile == McrGameProfile::SpyHunt
                        || self.drv.profile == McrGameProfile::TurboTag
                    {
                        if low == 1 {
                            self.sync_audio(at);
                            let st = self.drv.secondary_sound.status() & 3;
                            return (self.ip[1] & !0x60) | (st << 5);
                        }
                        if low == 2 {
                            return self.spyhunt_ip2();
                        }
                    }
                    if self.drv.profile == McrGameProfile::DemoDerb && (low == 1 || low == 2) {
                        return self.demoderb_wheel_port(usize::from(low));
                    }
                    self.ip[usize::from(low)]
                } else if low == 7 {
                    self.sync_audio(at);
                    self.drv.ssio.as_ref().map_or(0xFF, SsioBoard::read_status)
                } else {
                    0xFF
                }
            }
            0x24 | 0x28 | 0x2C if self.drv.profile == McrGameProfile::DrawPoker => 0xFF,
            0xF0..=0xF3 => {
                self.sync_ctc(at.saturating_sub(2));
                self.drv.ctc.read(p & 3)
            }
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        let p = (port & 0xFF) as u8;
        if self.drv.board == McrBoard::McrMono {
            if p >= 0xF0 {
                self.sync_ctc(at.saturating_sub(2));
                self.drv.ctc.write(p & 3, value);
                return 0;
            }
            if p < 0x80 {
                match p & 7 {
                    5 => {
                        self.drv.cocktail_flip = (value & 0x40) != 0;
                        match self.drv.profile {
                            McrGameProfile::MaxRpm => {
                                self.drv.maxrpm_adc_ctrl = (value >> 1) & 0x0F;
                            }
                            McrGameProfile::StarGrds => {
                                self.drv.input_mux = (value >> 1) & 1;
                            }
                            _ => {}
                        }
                    }
                    6 => {
                        self.sync_audio(at);
                        match self.drv.profile {
                            McrGameProfile::DemoDerbMono => {
                                if (value & 0x80) != 0 {
                                    self.drv.input_mux = 0;
                                }
                                if (value & 0x40) != 0 {
                                    self.drv.input_mux = 1;
                                }
                                if let SecondarySound::TurboCs(tcs) = &mut self.drv.secondary_sound
                                {
                                    tcs.write(value);
                                }
                            }
                            McrGameProfile::Sarge => {
                                if let SecondarySound::TurboCs(tcs) = &mut self.drv.secondary_sound
                                {
                                    tcs.write(value);
                                }
                            }
                            McrGameProfile::MaxRpm => {
                                if (value & 0x80) == 0 {
                                    self.drv.latched_input = self.drv.adc.read();
                                }
                                if (value & 0x40) == 0 && (value & 0x20) == 0 {
                                    let c = self.drv.maxrpm_adc_ctrl;
                                    // bitswap<4>(c, 2, 3, 1, 0)
                                    let mux = ((c & 0x04) << 1) | ((c & 0x08) >> 1) | (c & 0x03);
                                    self.drv.adc.write(mux, self.adc_inputs);
                                }
                                if let SecondarySound::TurboCs(tcs) = &mut self.drv.secondary_sound
                                {
                                    tcs.write(value);
                                }
                            }
                            McrGameProfile::Rampage | McrGameProfile::PowerDrv => {
                                if let SecondarySound::SoundsGood(sg) =
                                    &mut self.drv.secondary_sound
                                {
                                    sg.set_reset(((value >> 5) & 1) == 0);
                                    sg.write_sounds_good(value);
                                }
                            }
                            McrGameProfile::StarGrds => {
                                if let SecondarySound::SoundsGood(sg) =
                                    &mut self.drv.secondary_sound
                                {
                                    sg.set_reset(((value >> 6) & 1) == 0);
                                    sg.write_sounds_good(value.rotate_left(1));
                                }
                            }
                            _ => {}
                        }
                    }
                    _ => {}
                }
            }
            return 0;
        }

        // Standard SSIO + CTC + Spy Hunter scroll port map.
        match p {
            0x00..=0x03 => {
                // Control port (SSIO custom output 0).
                self.drv.cocktail_flip = (value & 0x40) != 0;
            }
            0x04..=0x07 => {
                self.handle_op4(value, at);
            }
            0x1C..=0x1F => {
                self.sync_audio(at);
                if let Some(ssio) = self.drv.ssio.as_mut() {
                    ssio.write_latch(p & 3, value);
                }
            }
            0x84..=0x86 if self.drv.board == McrBoard::McrScroll => match p {
                0x84 => {
                    self.drv.spyhunt_scrollx =
                        (self.drv.spyhunt_scrollx & !0xFF) | u16::from(value);
                }
                0x85 => {
                    self.drv.spyhunt_scrollx =
                        (self.drv.spyhunt_scrollx & 0xFF) | (u16::from(value & 7) << 8);
                    self.drv.spyhunt_scrolly =
                        (self.drv.spyhunt_scrolly & 0xFF) | (u16::from(value & 0x80) << 1);
                }
                0x86 => {
                    self.drv.spyhunt_scrolly =
                        (self.drv.spyhunt_scrolly & !0xFF) | u16::from(value);
                }
                _ => {}
            },
            0xF0..=0xF3 => {
                self.sync_ctc(at.saturating_sub(2));
                self.drv.ctc.write(p & 3, value);
            }
            _ => {}
        }
        0
    }

    fn int(&mut self, at: u64) -> bool {
        // A CTC interrupt due at T is taken by an instruction that ends at T, as MAME's timer
        // falls just below the whole cycle (frame rule 3).
        self.sync_ctc(at + 1);
        self.drv.ctc.irq_pending()
    }

    fn acknowledge(&mut self, at: u64) -> u8 {
        self.sync_ctc(at);
        self.drv.ctc.acknowledge()
    }
}

impl ArcadeDriver for McrDriver {
    /// Tron and Discs of Tron have a joystick beside the dial.
    fn left_stick_is_pad(&self) -> bool {
        matches!(self.rom_set().canonical_parent(), "tron" | "dotron")
    }

    fn control_hints(&self) -> Vec<ControlHint> {
        use crate::drive::hints;
        match self.profile {
            McrGameProfile::SpyHunt => hints(
                Shifter::LowHigh,
                false,
                &["machine guns", "missiles", "oil slick", "smoke screen"],
            ),
            McrGameProfile::TurboTag => {
                hints(Shifter::LowHigh, false, &["right trigger", "left trigger", "center button"])
            }
            McrGameProfile::MaxRpm => hints(Shifter::UpDown, false, &[]),
            McrGameProfile::DemoDerb | McrGameProfile::DemoDerbMono => {
                vec![crate::drive::STEER_HINT, ("R2 or A", "forward"), ("L2 or B", "reverse")]
            }
            _ => Vec::new(),
        }
    }

    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        let board_name = match self.board {
            McrBoard::Mcr90009 => "Bally Midway MCR-I (90009 Z80 + SSIO)",
            McrBoard::Mcr90010 => "Bally Midway MCR-II (90010 Z80 + SSIO)",
            McrBoard::Mcr91475 => "Bally Midway MCR-II/III (91475 Z80 + SSIO)",
            McrBoard::Mcr91490 => "Bally Midway MCR-III (91490 Z80 + SSIO)",
            McrBoard::McrMono => "Bally Midway MCR-III Monoboard (Z80 + SG/TCS)",
            McrBoard::McrScroll => "Bally Midway MCR-III Scrolling (Z80 + SSIO/CSD)",
        };
        board_name.to_owned()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_analog_controls(input);
        let ip = self.build_input_ports(input);
        let adc_inputs = self.maxrpm_adc_inputs();

        if let Some(ssio) = self.ssio.as_mut() {
            ssio.begin_frame();
        }
        self.secondary_sound.begin_frame();

        let base_hz = self.profile.cpu_hz();
        let scaled_hz = (base_hz * u64::from(self.config.cpu_speed_percent.clamp(25, 400))) / 100;
        let frame_cycles = (scaled_hz as f64 / REFRESH_HZ).round() as u64;

        // Frames lie on the clock's grid and start with the beam at line 0, where VBLANK's
        // CTC triggers fire (`mcr.cpp`: 480 lines, all shown, at 30 Hz).
        let start_cycle = self.main_cpu.cycles();
        let (fstart, fend) = crate::frame::bounds(start_cycle, frame_cycles);
        let mut bus = McrMainBus {
            drv: self,
            ip,
            adc_inputs,
            render_audio,
            cpu_hz: scaled_hz.max(1),
            last_ctc_cycle: start_cycle,
            last_ssio_cycle: start_cycle,
            ssio_rem: 0,
            last_sec_cycle: start_cycle,
            sec_rem: 0,
            after_ed: false,
        };

        // Run in 480 scanline slices, pulsing CTC TRG2 at scanline 0 & 240 and TRG3 at scanline 0.
        for scanline in 0..SCANLINES {
            if scanline == 0 || scanline == 240 {
                bus.drv.ctc.pulse_trigger(2);
            }
            if scanline == 0 {
                bus.drv.ctc.pulse_trigger(3);
            }
            let target = if scanline + 1 == SCANLINES {
                fend
            } else {
                crate::frame::at(fstart, (scanline as u64 + 1) * frame_cycles / (SCANLINES as u64))
            };
            // Execute main CPU up to scanline target.
            let mut cpu = core::mem::replace(&mut bus.drv.main_cpu, crate::z80::power_on());
            crate::trace::run_z80(&mut cpu, &mut bus, target);
            bus.drv.main_cpu = cpu;
            bus.sync_ctc(target);
            bus.sync_audio(target);
        }

        // The next frame counts from where the Z80 stopped, past the frame's end: the CTC and
        // the sound boards catch up to it here, or those cycles would be lost.
        let end_cycle = fend.max(bus.drv.main_cpu.cycles());
        bus.sync_ctc(end_cycle);
        bus.sync_audio(end_cycle);

        if render_video {
            self.render_frame();
        }

        let stereo_frames = (f64::from(self.mixer.sample_rate()) / REFRESH_HZ).round() as usize;
        self.mixer.begin_frame(stereo_frames);
        if render_audio {
            if let Some(ssio) = &self.ssio {
                ssio.mix_into(&mut self.mixer, 256);
            }
            let sec_gain = if self.ssio.is_some() { 220 } else { 256 };
            self.secondary_sound.mix_into(&mut self.mixer, sec_gain);
        }
        let _ = self.mixer.finish_frame(false);
        self.frame_counter = self.frame_counter.wrapping_add(1);
    }

    fn reset(&mut self) {
        self.main_cpu = crate::z80::power_on();
        self.extra_ram.fill(0);
        self.spriteram.fill(0);
        self.videoram.fill(0);
        self.alpharam.fill(0);
        self.palette_raw.fill(0);
        self.palette_rgba.fill([0, 0, 0, 0xFF]);
        self.init_fixed_palette();
        self.ctc.reset();
        if let Some(ssio) = self.ssio.as_mut() {
            ssio.reset();
        }
        self.secondary_sound.reset();
        self.adc.reset();
        self.cocktail_flip = false;
        self.input_mux = 0;
        self.last_op4 = 0;
        self.latched_input = 0x80;
        self.maxrpm_adc_ctrl = 0;
        self.maxrpm_shift = [0; 2];
        self.maxrpm_prev_shift_btn = [0; 2];
        self.gear.reset();
        self.spyhunt_scrollx = 0;
        self.spyhunt_scrolly = 0;
        self.dial_pos = [0.0; 4];
        self.tb_x = 0.0;
        self.tb_y = 0.0;
        self.steer_pos = [0.0; 2];
        self.gas_pos = [0.0; 2];
        self.dpoker_coin_status = 0;
        self.dpoker_coin_timer = 0;
        self.dpoker_prev_coin = false;
        self.frame_counter = 0;
        self.mixer.reset();
        self.frame_rgba.fill(0);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.width as u32, height: self.height as u32, rgba: &self.frame_rgba }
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
        io.section(*b"BMCR", 2, |io, v| {
            self.main_cpu.state(io);
            self.nvram.state(io);
            self.extra_ram.state(io);
            self.spriteram.state(io);
            self.videoram.state(io);
            self.alpharam.state(io);
            self.palette_raw.state(io);
            self.ctc.state(io);
            if let Some(ssio) = self.ssio.as_mut() {
                ssio.state(io);
            }
            self.secondary_sound.state(io);
            self.adc.state(io);
            self.cocktail_flip.state(io);
            self.input_mux.state(io);
            self.last_op4.state(io);
            self.latched_input.state(io);
            self.maxrpm_adc_ctrl.state(io);
            self.maxrpm_shift.state(io);
            self.maxrpm_prev_shift_btn.state(io);
            self.gear.state(io);
            self.spyhunt_scrollx.state(io);
            self.spyhunt_scrolly.state(io);
            for d in &mut self.dial_pos {
                let mut bits = d.to_bits();
                bits.state(io);
                if io.loading() {
                    *d = f32::from_bits(bits);
                }
            }
            for f in [&mut self.tb_x, &mut self.tb_y] {
                let mut bits = f.to_bits();
                bits.state(io);
                if io.loading() {
                    *f = f32::from_bits(bits);
                }
            }
            for f in self.steer_pos.iter_mut().chain(self.gas_pos.iter_mut()) {
                let mut bits = f.to_bits();
                bits.state(io);
                if io.loading() {
                    *f = f32::from_bits(bits);
                }
            }
            self.dpoker_coin_status.state(io);
            if v >= 2 {
                self.dpoker_coin_timer.state(io);
            }
            self.dpoker_prev_coin.state(io);
            self.frame_counter.state(io);
            self.mixer.state(io);
            if io.loading() {
                // Rebuild RGBA palette from saved raw palette entries.
                for i in 0..64 {
                    let raw = self.palette_raw[i];
                    if self.board == McrBoard::Mcr90009 {
                        if i < 32 {
                            self.palette_rgba[i] = mcr_rbg444_to_rgba(raw);
                        }
                    } else {
                        self.set_mcr_color(i, raw);
                    }
                }
                self.init_fixed_palette();
            }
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
        Some(&mut self.nvram)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::classic_ext::bally::mcr_roms;

    fn make_dummy_mcr_driver(shortname: &str) -> McrDriver {
        let desc = mcr_roms::ROM_SETS
            .iter()
            .copied()
            .find(|s| s.shortname == shortname)
            .expect("known MCR shortname");
        let profile = McrGameProfile::from_shortname(shortname);
        let board = profile.board();
        let width = desc.screen.width as usize;
        let height = desc.screen.height as usize;
        McrDriver {
            desc,
            profile,
            board,
            main_cpu: crate::z80::power_on(),
            main_rom: vec![0; 0x10000],
            nvram: [0; 0x800],
            extra_ram: [0; 0x200],
            spriteram: [0; 0x200],
            videoram: [0; 0x800],
            alpharam: [0; 0x400],
            palette_raw: [0; 128],
            palette_rgba: [[0, 0, 0, 0xFF]; 128],
            bg_tiles: Vec::new(),
            bg_tile_count: 0,
            sprites: Vec::new(),
            sprite_count: 0,
            alpha_tiles: Vec::new(),
            alpha_tile_count: 0,
            ctc: Z80Ctc::new(true),
            ssio: None,
            secondary_sound: SecondarySound::None,
            adc: Adc0844::default(),
            cocktail_flip: false,
            input_mux: 0,
            last_op4: 0,
            latched_input: 0x80,
            maxrpm_adc_ctrl: 0,
            maxrpm_shift: [0; 2],
            maxrpm_prev_shift_btn: [0; 2],
            gear: LowHigh::default(),
            spyhunt_scrollx: 0,
            spyhunt_scrolly: 0,
            spyhunt_scroll_offset: 0,
            spyhunt_sprite_color_mask: 0x03,
            sprite_xoffs: 0,
            sprite_xoffs_flip: 0,
            dial_pos: [0.0; 4],
            tb_x: 0.0,
            tb_y: 0.0,
            steer_pos: [0.0; 2],
            gas_pos: [0.0; 2],
            dpoker_coin_status: 0,
            dpoker_coin_timer: 0,
            dpoker_prev_coin: false,
            frame_counter: 0,
            config: DriverConfig::default(),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            frame_rgba: vec![0; width * height * 4],
            pri_buf: vec![0; width * height],
            width,
            height,
        }
    }

    #[test]
    fn mcr_90010_and_91475_mirror_spriteram_and_videoram_cleanly() {
        for shortname in ["tron", "journey"] {
            let mut drv = make_dummy_mcr_driver(shortname);
            {
                let mut bus = McrMainBus {
                    drv: &mut drv,
                    ip: [0xFF; 5],
                    adc_inputs: [0x80; 4],
                    render_audio: false,
                    cpu_hz: MCR_I_CPU_HZ,
                    last_ctc_cycle: 0,
                    last_ssio_cycle: 0,
                    ssio_rem: 0,
                    last_sec_cycle: 0,
                    sec_rem: 0,
                    after_ed: false,
                };
                // Writes to 0xF000..=0xF7FF must land in spriteram (0x1600 mirror of 0xE000..=0xE1FF),
                // never in videoram.
                bus.write(0xF000, 0xA5, 0);
                bus.write(0xE201, 0x5A, 0);
                bus.write(0xF7FF, 0x3C, 0);
                assert_eq!(bus.read(0xE000, 0), 0xA5);
                assert_eq!(bus.read(0xF600, 0), 0xA5);
                assert_eq!(bus.read(0xF001, 0), 0x5A);
                assert_eq!(bus.read(0xE1FF, 0), 0x3C);

                // Writes to 0xE800..=0xEFFF and 0xF800..=0xFFFF mirror videoram[0..=0x7FF].
                bus.write(0xE800, 0x11, 0);
                bus.write(0xF801, 0x22, 0);
                assert_eq!(bus.read(0xF800, 0), 0x11);
                assert_eq!(bus.read(0xE801, 0), 0x22);
            }
            assert_eq!(drv.spriteram[0x000], 0xA5);
            assert_eq!(drv.spriteram[0x001], 0x5A);
            assert_eq!(drv.spriteram[0x1FF], 0x3C);
            assert_eq!(drv.videoram[0x000], 0x11);
            assert_eq!(drv.videoram[0x001], 0x22);
            assert!(
                drv.videoram[0x002..0x200].iter().all(|&b| b == 0),
                "{shortname}: spriteram writes must not corrupt videoram"
            );
        }
    }

    #[test]
    fn mcr_output_flip_orientation_matches_mame() {
        assert!(McrGameProfile::SolarFox.flip_x_output());
        assert!(!McrGameProfile::SolarFox.flip_y_output());
        assert!(!McrGameProfile::Kick.flip_x_output());
        assert!(McrGameProfile::Kick.flip_y_output());
        assert!(McrGameProfile::Dotron.flip_x_output());
        assert!(McrGameProfile::Crater.flip_x_output());
        assert!(!McrGameProfile::Tron.flip_x_output());
        assert!(!McrGameProfile::Tron.flip_y_output());
    }
}
