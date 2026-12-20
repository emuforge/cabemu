//! Taito F3 Package System (`taito_f3`) arcade board driver.
//!
//! Covers all 100 audited MAME `mame0289` sets (`src/mame/taito/taito_f3.cpp`,
//! `taito_f3.h`, `taito_f3_v.cpp`, `taito_en.cpp`, BSD-3-Clause), including
//! Bubble Bobble II / Bubble Symphony, Puzzle Bobble 2/3/4, Darius Gaiden,
//! RayForce / Gunlock, Elevator Action Returns, Light Bringer, Kaiser Knuckle,
//! Arabian Magic, Grid Seeker, Twin Cobra II, Gekirindan, Arkanoid Returns,
//! Puchi Carat, Pop'n Pop, Kirameki Star Road, Cleopatra Fortune, Land Maker,
//! and the OKI6295-based `bubsymphb`/`bubsymphba` bootlegs.
//!
//! Hardware:
//! - Main CPU: Motorola MC68EC020 @ 16 MHz, VBlank IRQ 2 (`58.97 Hz`).
//! - Sound: `taito_en` subsystem (MC68000 @ 15.238 MHz + Ensoniq ES5505 OTIS +
//!   Ensoniq ES5510 ESP + MC68681 DUART + 2 KiB MB8421 DPRAM + MB87078 volume),
//!   or banked OKI MSM6295 on `bubsymphb`/`bubsymphba`.
//! - Video: TC0630FDP 4-playfield + VRAM text + Pivot pixel + line-effects +
//!   double-buffered zoomed sprite + alpha-blend span renderer (`320x224` or
//!   `320x232`, horizontal or TATE `Rotate90`/`Rotate270`).
//! - NVRAM: 93C46 16-bit Microwire serial EEPROM.
//! - Controls: Standard 2P/4P JVS/JAMMA inputs, 6-button layout for Kaiser
//!   Knuckle / Global Champion / Dan-Ku-Ga, and pointer + gamepad spinner/dial
//!   adaptation for Arkanoid Returns and Puchi Carat.

use cab_board::frame;
use cab_cps1::cps1::eeprom::Eeprom93c46;
use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{MSM6295, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_m68020::{Bus as M68020Bus, Cpu as M68020Cpu, Model};
use forge_oki6295::Oki6295;
use forge_state::{StateIo, Stateful};

use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

use super::shared::{read_be16, read_be32, write_be16, write_be32};
use super::taito_en::{TAITO_EN_CLOCK_HZ, TaitoEn};
use super::taito_f3_manifests::ROM_SETS;
use super::taito_f3_video::{F3_HEIGHT_224, F3_HEIGHT_232, F3VideoConfig, TaitoF3Video};

const MAIN_CLOCK_HZ: u64 = 16_000_000;
const FRAME_HZ_NUM: u64 = 5897;
const FRAME_HZ_DEN: u64 = 100;
const AUDIO_FRAMES_PER_VIDEO_FRAME: usize =
    ((DEFAULT_SAMPLE_RATE as u64) * FRAME_HZ_DEN / FRAME_HZ_NUM) as usize;
const OKI_SAMPLE_HZ: u64 = 1_000_000 / 132; // ~7,575 Hz (pin7 high)

/// Per-set hardware quirks derived from `RomSetDesc::shortname`.
#[derive(Clone, Copy, Debug)]
struct F3GameProfile {
    video: F3VideoConfig,
    is_kaiserkn: bool,
    is_kirameki: bool,
    is_bootleg_oki: bool,
    has_dial: bool,
}

impl F3GameProfile {
    fn from_shortname(name: &str) -> Self {
        let is_bootleg_oki = matches!(name, "bubsymphb" | "bubsymphba");
        let is_kaiserkn = name.starts_with("kaiserkn") || name == "gblchmp" || name == "dankuga";
        let is_kirameki = name == "kirameki";
        let has_dial = name.starts_with("arkretrn") || name.starts_with("puchicar");

        let palette_12bit = name.starts_with("ringrage")
            || name.starts_with("arabianm")
            || name.starts_with("ridingf")
            || name == "spcinvdj";

        let (extend, sprite_lag) = if name.starts_with("ringrage") || name.starts_with("arabianm") {
            (false, 2)
        } else if name.starts_with("ridingf") || name == "commandw" {
            (true, 1)
        } else if name.starts_with("gseeker")
            || name.starts_with("cupfinal")
            || name.starts_with("hthero93")
            || name.starts_with("scfinals")
            || name == "intcup94"
            || name == "hthero94"
        {
            (false, 1)
        } else if name.starts_with("trstar") || name.starts_with("prmtmfgt") {
            (true, 0)
        } else if name.starts_with("gunlock")
            || name.starts_with("rayforce")
            || name.starts_with("lightbr")
            || name.starts_with("dungeonm")
            || name.starts_with("elvact")
        {
            (true, 2)
        } else if is_kaiserkn || name.starts_with("dariusg") {
            (false, 2)
        } else if name.starts_with("bublbob2")
            || name.starts_with("bubsymph")
            || name == "spcinvdj"
            || name == "qtheater"
            || name == "recalh"
            || name == "twinqix"
            || name == "quizhuhu"
            || name.starts_with("bubblem")
            || name.starts_with("arkretrn")
            || name.starts_with("puchicar")
            || name.starts_with("popnpop")
            || name.starts_with("landmakr")
        {
            (true, 1)
        } else if name.starts_with("tcobra2") || name == "ktiger2" {
            (false, 0)
        } else {
            // pwrgoal/hthero95, spcinv95/akkanvdr, pbobble2/3/4, gekiridn, cleopatr, kirameki
            (false, 1)
        };

        let is_224 = name.starts_with("ringrage")
            || name.starts_with("arabianm")
            || name.starts_with("ridingf")
            || name.starts_with("gseeker")
            || name == "commandw"
            || name.starts_with("cupfinal")
            || name.starts_with("hthero93")
            || name.starts_with("gunlock")
            || name.starts_with("rayforce")
            || name.starts_with("scfinals")
            || name.starts_with("lightbr")
            || name.starts_with("dungeonm")
            || name == "intcup94"
            || name == "hthero94"
            || is_kaiserkn
            || name.starts_with("bublbob2")
            || name.starts_with("bubsymph")
            || name == "pwrgoal"
            || name.starts_with("hthero95")
            || name == "qtheater"
            || name.starts_with("spcinv95")
            || name == "akkanvdr"
            || name == "twinqix"
            || name.starts_with("bubblem")
            || name.starts_with("cleopatr")
            || is_kirameki;

        let (vis_height, vis_top) = if is_224 { (F3_HEIGHT_224, 31) } else { (F3_HEIGHT_232, 24) };

        Self {
            video: F3VideoConfig {
                extend,
                sprite_lag,
                palette_12bit,
                vis_height,
                vis_top,
                bootleg_sprites: is_bootleg_oki,
            },
            is_kaiserkn,
            is_kirameki,
            is_bootleg_oki,
            has_dial,
        }
    }
}

/// Sound backend: standard `taito_en` or bootleg banked `Oki6295`.
enum F3Sound {
    TaitoEn(Box<TaitoEn>),
    BootlegOki {
        oki: Oki6295,
        rom: Vec<u8>,
        view: Vec<u8>,
        bank: u8,
        dpram_dummy: Box<[u8; 0x800]>,
    },
}

fn refresh_oki_view(rom: &[u8], view: &mut [u8], bank: u8) {
    if rom.is_empty() {
        view.fill(0);
        return;
    }
    let fixed_n = 0x30000.min(rom.len());
    view[..fixed_n].copy_from_slice(&rom[..fixed_n]);
    if fixed_n < 0x30000 {
        view[fixed_n..0x30000].fill(0);
    }
    let b_off = 0x30000 + usize::from(bank) * 0x10000;
    for i in 0..0x10000 {
        view[0x30000 + i] = rom[(b_off + i) % rom.len()];
    }
}

/// Main-CPU bus state for Taito F3.
struct F3Bus {
    profile: F3GameProfile,
    main_rom: Vec<u8>,
    main_ram: Vec<u8>,
    video: TaitoF3Video,
    sound: F3Sound,
    eeprom: Eeprom93c46,
    coin_word: [u16; 2],
    timer_ctrl: u16,
    watchdog_armed: bool,
    watchdog_frames: u16,
    vblank_irq: bool,
    irq3_pending: bool,
    input: FrameInput,
    config: DriverConfig,
    /// 12-bit dial counters for P1 and P2 (`arkretrn*`, `puchicar*`).
    dial: [u16; 2],
    dial_frac: [f32; 2],
    /// Ports `0x4A0000..=0x4A0017` from this frame's inputs ([`F3Bus::input_word`]); not saved.
    in_words: [u32; 6],
}

impl F3Bus {
    fn new(desc: &'static RomSetDesc, roms: &LoadedRomSet, config: DriverConfig) -> Self {
        let profile = F3GameProfile::from_shortname(desc.shortname);
        let mut main_rom = roms.region("maincpu").unwrap_or(&[]).to_vec();

        // Apply audited MAME init patches:
        // - `pbobble2` (init_pbobbl2p): bypasses protection branch at 0x40092.
        if desc.shortname == "pbobble2" && main_rom.len() >= 0x40098 {
            main_rom[0x40092] = 0x4E;
            main_rom[0x40093] = 0x71;
            main_rom[0x40094] = 0x4E;
            main_rom[0x40095] = 0x71;
            main_rom[0x40096] = 0x4E;
            main_rom[0x40097] = 0x71;
        }
        // - `landmakrp` (init_landmkrp): swaps prototype board security bytes at 0x1FFFF8..=0x1FFFFF.
        if desc.shortname == "landmakrp" && main_rom.len() >= 0x200000 {
            write_be32(&mut main_rom, 0x1FFFF8, 0xFFFF_FFFF);
            write_be32(&mut main_rom, 0x1FFFFC, 0xFFFF_0003);
        }

        // Assemble sprites region (applying Grid Seeker d40_04.rom odd-byte patch if present).
        let mut spr_lo = roms.region("sprites").unwrap_or(&[]).to_vec();
        if let Some(patch) = roms.region("sprites_patch") {
            let count = patch.len().min(0x80000);
            for (i, &b) in patch[..count].iter().enumerate() {
                let dst = 0x100001 + i * 2;
                if dst < spr_lo.len() {
                    spr_lo[dst] = b;
                }
            }
        }
        let spr_hi = roms.region("sprites_hi").unwrap_or(&[]);
        let tile_lo = roms.region("tilemap").unwrap_or(&[]);
        let tile_hi = roms.region("tilemap_hi").unwrap_or(&[]);

        let video = TaitoF3Video::new(profile.video, tile_lo, tile_hi, &spr_lo, spr_hi);

        let sound = if profile.is_bootleg_oki {
            let raw_oki = roms.region("oki").unwrap_or(&[]);
            let mut rom = Vec::with_capacity(0x100000);
            rom.extend_from_slice(raw_oki);
            rom.extend_from_slice(raw_oki);
            let mut view = vec![0u8; 0x40000];
            refresh_oki_view(&rom, &mut view, 0);
            F3Sound::BootlegOki {
                oki: Oki6295::new(true),
                rom,
                view,
                bank: 0,
                dpram_dummy: Box::new([0; 0x800]),
            }
        } else {
            let aud_rom = roms.region("taito_en:audiocpu").unwrap_or(&[]).to_vec();
            let en_rom = roms.region("taito_en:ensoniq").unwrap_or(&[]).to_vec();
            F3Sound::TaitoEn(Box::new(TaitoEn::new(aud_rom, en_rom)))
        };

        let mut eeprom = Eeprom93c46::new(true);
        // Programming times of MAME eeprom.cpp (BSD-3-Clause) at the 16 MHz main clock.
        eeprom.set_timing(
            MAIN_CLOCK_HZ * 1750 / 1_000_000,
            MAIN_CLOCK_HZ / 1000,
            MAIN_CLOCK_HZ * 8 / 1000,
        );
        if let Some(nv) = roms.region("eeprom")
            && !nv.is_empty()
        {
            eeprom.load(nv);
        }

        Self {
            profile,
            main_rom,
            main_ram: vec![0u8; 0x20000],
            video,
            sound,
            eeprom,
            coin_word: [0; 2],
            timer_ctrl: 0,
            watchdog_armed: false,
            watchdog_frames: 0,
            vblank_irq: false,
            irq3_pending: false,
            input: FrameInput::default(),
            config,
            dial: [0; 2],
            dial_frac: [0.0; 2],
            in_words: [0xFFFF_FFFF; 6],
        }
    }

    fn reset(&mut self) {
        self.main_ram.fill(0);
        self.video.reset();
        match &mut self.sound {
            F3Sound::TaitoEn(en) => en.reset(),
            F3Sound::BootlegOki { oki, rom, view, bank, dpram_dummy } => {
                oki.reset();
                *bank = 0;
                refresh_oki_view(rom, view, 0);
                dpram_dummy.fill(0);
            }
        }
        self.eeprom.reset_bus();
        self.coin_word = [0; 2];
        self.timer_ctrl = 0;
        self.watchdog_armed = false;
        self.watchdog_frames = 0;
        self.vblank_irq = false;
        self.irq3_pending = false;
        self.dial = [0; 2];
        self.dial_frac = [0.0; 2];
    }

    fn update_dials(&mut self) {
        if !self.profile.has_dial {
            return;
        }
        let sens = (f32::from(self.config.analog_sensitivity_pct.max(25)) / 100.0).clamp(0.25, 3.0);

        let p1 = self.input.pads[0];
        let p1_ax = f32::from(self.input.axes[0][0]) / 32767.0;
        let d0 = self.input.pointer.dx * 2.0 * sens
            + p1_ax * 18.0 * sens
            + (if p1.has(ArcadePad::RIGHT) { 14.0 * sens } else { 0.0 })
            - (if p1.has(ArcadePad::LEFT) { 14.0 * sens } else { 0.0 });

        let p2 = self.input.pads[1];
        let p2_ax = f32::from(self.input.axes[1][0]) / 32767.0;
        let d1 = p2_ax * 18.0 * sens + (if p2.has(ArcadePad::RIGHT) { 14.0 * sens } else { 0.0 })
            - (if p2.has(ArcadePad::LEFT) { 14.0 * sens } else { 0.0 });

        for (i, delta) in [d0, d1].into_iter().enumerate() {
            let v = self.dial_frac[i] + delta;
            let step = v.trunc() as i16;
            self.dial_frac[i] = v - f32::from(step);
            self.dial[i] = self.dial[i].wrapping_add(step as u16) & 0x0FFF;
        }
    }

    // -----------------------------------------------------------------------
    // Control / I/O ports (`0x4A0000..=0x4A001F`)
    // -----------------------------------------------------------------------

    /// The `eeprom_in` byte with `DO` high; [`Self::read_control_u32`] clears it when `DO` is low.
    fn read_eeprom_in(&self) -> u8 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let p3 = self.input.pads[2];
        let p4 = self.input.pads[3];
        let mut v = 0xFFu8;
        if p1.has(ArcadePad::TEST) || self.input.service_active {
            v &= !0x02;
        }
        if p1.has(ArcadePad::COIN) {
            v &= !0x10;
        }
        if p2.has(ArcadePad::COIN) {
            v &= !0x20;
        }
        if p3.has(ArcadePad::COIN) {
            v &= !0x40;
        }
        if p4.has(ArcadePad::COIN) {
            v &= !0x80;
        }
        v
    }

    /// Recomputes [`F3Bus::in_words`] after the frame's inputs and dials are set.
    fn latch_inputs(&mut self) {
        for reg in 0..6 {
            self.in_words[reg] = self.input_word(reg);
        }
    }

    /// Port `reg` at time `at`: the latched inputs, the coin words and the EEPROM `DO` bit.
    #[inline]
    fn read_control_u32(&self, reg: usize, at: u64) -> u32 {
        match reg {
            0 if !self.eeprom.output_at(at) => self.in_words[0] & !0x0101_0000,
            1 => (u32::from(self.coin_word[0]) << 16) | (self.in_words[1] & 0xFFFF),
            5 => (u32::from(self.coin_word[1]) << 16) | (self.in_words[5] & 0xFFFF),
            0..=4 => self.in_words[reg],
            _ => 0xFFFF_FFFF,
        }
    }

    /// Port `reg` as the frame's inputs set it, with `DO` high and the coin words 0.
    fn input_word(&self, reg: usize) -> u32 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let p3 = self.input.pads[2];
        let p4 = self.input.pads[3];

        match reg {
            // IN.0: MSW = eeprom_in repeated, LSW = P1/P2 buttons + service + start 1..4
            0 => {
                let ee = u32::from(self.read_eeprom_in());
                let mut lo = 0xFFFFu32;
                if p1.has(ArcadePad::BTN1) || (self.profile.has_dial && self.input.pointer.left) {
                    lo &= !0x0001;
                }
                if p1.has(ArcadePad::BTN2) || (self.profile.has_dial && self.input.pointer.right) {
                    lo &= !0x0002;
                }
                if p1.has(ArcadePad::BTN3) {
                    lo &= !0x0004;
                }
                if !self.profile.is_kaiserkn && p1.has(ArcadePad::BTN4) {
                    lo &= !0x0008;
                }
                if p2.has(ArcadePad::BTN1) {
                    lo &= !0x0010;
                }
                if p2.has(ArcadePad::BTN2) {
                    lo &= !0x0020;
                }
                if p2.has(ArcadePad::BTN3) {
                    lo &= !0x0040;
                }
                if !self.profile.is_kaiserkn && p2.has(ArcadePad::BTN4) {
                    lo &= !0x0080;
                }
                if p1.has(ArcadePad::SERVICE) {
                    lo &= !0x0200;
                }
                if p1.has(ArcadePad::START) {
                    lo &= !0x1000;
                }
                if p2.has(ArcadePad::START) {
                    lo &= !0x2000;
                }
                if p3.has(ArcadePad::START) {
                    lo &= !0x4000;
                }
                if p4.has(ArcadePad::START) {
                    lo &= !0x8000;
                }
                (ee << 24) | (ee << 16) | lo
            }
            // IN.1: MSW = coin_word[0], LSW = 0xFF00 | P1/P2 joysticks
            1 => {
                let mut lo = 0xFFFFu32;
                if p1.has(ArcadePad::UP) {
                    lo &= !0x0001;
                }
                if p1.has(ArcadePad::DOWN) {
                    lo &= !0x0002;
                }
                if p1.has(ArcadePad::LEFT) {
                    lo &= !0x0004;
                }
                if p1.has(ArcadePad::RIGHT) {
                    lo &= !0x0008;
                }
                if p2.has(ArcadePad::UP) {
                    lo &= !0x0010;
                }
                if p2.has(ArcadePad::DOWN) {
                    lo &= !0x0020;
                }
                if p2.has(ArcadePad::LEFT) {
                    lo &= !0x0040;
                }
                if p2.has(ArcadePad::RIGHT) {
                    lo &= !0x0080;
                }
                lo
            }
            // IN.2 / IN.3: Analog dials 0 & 1
            2 | 3 => {
                let d = self.dial[reg - 2];
                let enc = ((d & 0x000F) << 12) | ((d & 0x0FF0) >> 4);
                0xFFFF_0000 | u32::from(enc)
            }
            // IN.4: P3/P4 buttons (or P2 BTN4..6 on Kaiser Knuckle)
            4 => {
                let mut lo = 0xFFFFu32;
                if self.profile.is_kaiserkn {
                    if p2.has(ArcadePad::BTN4) {
                        lo &= !0x0100;
                    }
                    if p2.has(ArcadePad::BTN5) {
                        lo &= !0x0200;
                    }
                    if p2.has(ArcadePad::BTN6) {
                        lo &= !0x0400;
                    }
                } else {
                    if p3.has(ArcadePad::BTN1) {
                        lo &= !0x0100;
                    }
                    if p3.has(ArcadePad::BTN2) {
                        lo &= !0x0200;
                    }
                    if p3.has(ArcadePad::BTN3) {
                        lo &= !0x0400;
                    }
                    if p3.has(ArcadePad::BTN4) {
                        lo &= !0x0800;
                    }
                    if p4.has(ArcadePad::BTN1) {
                        lo &= !0x1000;
                    }
                    if p4.has(ArcadePad::BTN2) {
                        lo &= !0x2000;
                    }
                    if p4.has(ArcadePad::BTN3) {
                        lo &= !0x4000;
                    }
                    if p4.has(ArcadePad::BTN4) {
                        lo &= !0x8000;
                    }
                }
                0xFFFF_0000 | lo
            }
            // IN.5: P3/P4 joysticks (or P1 BTN4..6 on Kaiser Knuckle) + coin_word[1]
            5 => {
                let mut lo = 0xFFFFu32;
                if self.profile.is_kaiserkn {
                    if p1.has(ArcadePad::BTN4) {
                        lo &= !0x0001;
                    }
                    if p1.has(ArcadePad::BTN5) {
                        lo &= !0x0002;
                    }
                    if p1.has(ArcadePad::BTN6) {
                        lo &= !0x0004;
                    }
                } else {
                    if p3.has(ArcadePad::UP) {
                        lo &= !0x0001;
                    }
                    if p3.has(ArcadePad::DOWN) {
                        lo &= !0x0002;
                    }
                    if p3.has(ArcadePad::LEFT) {
                        lo &= !0x0004;
                    }
                    if p3.has(ArcadePad::RIGHT) {
                        lo &= !0x0008;
                    }
                    if p4.has(ArcadePad::UP) {
                        lo &= !0x0010;
                    }
                    if p4.has(ArcadePad::DOWN) {
                        lo &= !0x0020;
                    }
                    if p4.has(ArcadePad::LEFT) {
                        lo &= !0x0040;
                    }
                    if p4.has(ArcadePad::RIGHT) {
                        lo &= !0x0080;
                    }
                }
                lo
            }
            _ => 0xFFFF_FFFF,
        }
    }

    #[inline(never)]
    fn write_control_u32(&mut self, reg: usize, data: u32, byte_mask: u32, at: u64) {
        match reg {
            0 => {
                // Hardware watchdog reset (taito_f3.cpp f3_control_w reg 0).
                self.watchdog_armed = true;
                self.watchdog_frames = 0;
            }
            1 => {
                if (byte_mask & 0xFF00_0000) != 0 {
                    self.coin_word[0] = (data >> 16) as u16;
                }
            }
            4 => {
                if (byte_mask & 0x0000_00FF) != 0 {
                    let cs = (data & 0x10) != 0;
                    let clk = (data & 0x08) != 0;
                    let di = (data & 0x04) != 0;
                    self.eeprom.wire_at(cs, clk, di, at);
                }
            }
            5 if (byte_mask & 0xFF00_0000) != 0 => {
                self.coin_word[1] = (data >> 16) as u16;
            }
            _ => {}
        }
    }

    fn write_sound_bankswitch(&mut self, off: usize, is_lo16: bool) {
        if !self.profile.is_kirameki {
            return;
        }
        let mut idx = ((off >> 2) << 1) & 0x1E;
        if is_lo16 {
            idx += 1;
        }
        if idx >= 8 {
            idx -= 8;
        }
        if let F3Sound::TaitoEn(en) = &mut self.sound {
            en.set_bank(1, idx as u32);
        }
    }
}

impl M68020Bus for F3Bus {
    #[inline]
    fn read_u8(&mut self, addr: u32, at: u64) -> u8 {
        let a = (addr & 0x00FF_FFFF) as usize;
        match a {
            0x000000..=0x1FFFFF => self.main_rom.get(a).copied().unwrap_or(0xFF),
            0x400000..=0x43FFFF => self.main_ram[a & 0x1FFFF],
            0x440000..=0x447FFF => self.video.read_palette_u8(a - 0x440000),
            0x4A0000..=0x4A001F => {
                if self.profile.is_bootleg_oki
                    && a == 0x4A001F
                    && let F3Sound::BootlegOki { oki, .. } = &self.sound
                {
                    return oki.read_status();
                }
                let reg = (a - 0x4A0000) >> 2;
                let w = self.read_control_u32(reg, at);
                (w >> ((3 - (a & 3)) * 8)) as u8
            }
            0x600000..=0x60FFFF => TaitoF3Video::read_ram_u8(&self.video.spriteram, a - 0x600000),
            0x610000..=0x61BFFF => TaitoF3Video::read_ram_u8(&self.video.pf_ram, a - 0x610000),
            0x61C000..=0x61DFFF => TaitoF3Video::read_ram_u8(&self.video.textram, a - 0x61C000),
            0x61E000..=0x61FFFF => TaitoF3Video::read_ram_u8(&self.video.charram, a - 0x61E000),
            0x620000..=0x62FFFF => TaitoF3Video::read_ram_u8(&self.video.line_ram, a - 0x620000),
            0x630000..=0x63FFFF => TaitoF3Video::read_ram_u8(&self.video.pivot_ram, a - 0x630000),
            0xC00000..=0xC007FF => match &mut self.sound {
                F3Sound::TaitoEn(en) => en.dpram_left_r(a - 0xC00000),
                F3Sound::BootlegOki { dpram_dummy, .. } => dpram_dummy[a - 0xC00000],
            },
            _ => 0xFF,
        }
    }

    #[inline]
    fn read_u16(&mut self, addr: u32, at: u64) -> u16 {
        let a = (addr & 0x00FF_FFFF) as usize;
        if (a & 1) == 0 {
            match a {
                0x000000..=0x1FFFFE => return read_be16(&self.main_rom, a),
                0x400000..=0x43FFFE => return read_be16(&self.main_ram, a & 0x1FFFE),
                0x440000..=0x447FFE => return self.video.read_palette_u16(a - 0x440000),
                0x600000..=0x60FFFE => {
                    return TaitoF3Video::read_ram_u16(&self.video.spriteram, a - 0x600000);
                }
                0x610000..=0x61BFFE => {
                    return TaitoF3Video::read_ram_u16(&self.video.pf_ram, a - 0x610000);
                }
                0x61C000..=0x61DFFE => {
                    return TaitoF3Video::read_ram_u16(&self.video.textram, a - 0x61C000);
                }
                0x61E000..=0x61FFFE => {
                    return TaitoF3Video::read_ram_u16(&self.video.charram, a - 0x61E000);
                }
                0x620000..=0x62FFFE => {
                    return TaitoF3Video::read_ram_u16(&self.video.line_ram, a - 0x620000);
                }
                0x630000..=0x63FFFE => {
                    return TaitoF3Video::read_ram_u16(&self.video.pivot_ram, a - 0x630000);
                }
                _ => {}
            }
        }
        let hi = self.read_u8(addr, at);
        let lo = self.read_u8(addr.wrapping_add(1), at);
        u16::from_be_bytes([hi, lo])
    }

    #[inline]
    fn read_u32(&mut self, addr: u32, at: u64) -> u32 {
        let a = (addr & 0x00FF_FFFF) as usize;
        if (a & 3) == 0 {
            match a {
                0x000000..=0x1FFFFC => return read_be32(&self.main_rom, a),
                0x400000..=0x43FFFC => return read_be32(&self.main_ram, a & 0x1FFFC),
                0x440000..=0x447FFC => return self.video.read_palette_u32(a - 0x440000),
                0x4A0000..=0x4A001C if !(self.profile.is_bootleg_oki && a == 0x4A001C) => {
                    return self.read_control_u32((a - 0x4A0000) >> 2, at);
                }
                _ => {}
            }
        }
        let hi = self.read_u16(addr, at);
        let lo = self.read_u16(addr.wrapping_add(2), at);
        (u32::from(hi) << 16) | u32::from(lo)
    }

    #[inline]
    fn fetch_u16(&mut self, addr: u32, at: u64) -> u16 {
        let a = (addr & 0x00FF_FFFF) as usize;
        if a + 1 < self.main_rom.len() {
            read_be16(&self.main_rom, a)
        } else {
            self.read_u16(addr, at)
        }
    }

    #[inline]
    fn fetch_u32(&mut self, addr: u32, at: u64) -> u32 {
        let a = (addr & 0x00FF_FFFF) as usize;
        if a + 3 < self.main_rom.len() {
            read_be32(&self.main_rom, a)
        } else {
            self.read_u32(addr, at)
        }
    }

    #[inline]
    fn write_u8(&mut self, addr: u32, val: u8, at: u64) {
        let a = (addr & 0x00FF_FFFF) as usize;
        match a {
            0x300000..=0x30007F => self.write_sound_bankswitch(a - 0x300000, (a & 2) != 0),
            0x400000..=0x43FFFF => self.main_ram[a & 0x1FFFF] = val,
            0x440000..=0x447FFF => self.video.write_palette_u8(a - 0x440000, val),
            0x4A0000..=0x4A001F => {
                if self.profile.is_bootleg_oki {
                    if a == 0x4A001D {
                        if let F3Sound::BootlegOki { rom, view, bank, .. } = &mut self.sound {
                            let b = val & 0x0F;
                            if b < 5 {
                                *bank = b;
                                refresh_oki_view(rom, view, b);
                            }
                        }
                        return;
                    } else if a == 0x4A001F {
                        if let F3Sound::BootlegOki { oki, view, .. } = &mut self.sound {
                            oki.write(val, view);
                        }
                        return;
                    }
                }
                let reg = (a - 0x4A0000) >> 2;
                let shift = (3 - (a & 3)) * 8;
                self.write_control_u32(reg, u32::from(val) << shift, 0xFFu32 << shift, at);
            }
            0x4C0000..=0x4C0003 => {
                if (a & 2) == 0 {
                    if (a & 1) == 0 {
                        self.timer_ctrl = (self.timer_ctrl & 0x00FF) | (u16::from(val) << 8);
                    } else {
                        self.timer_ctrl = (self.timer_ctrl & 0xFF00) | u16::from(val);
                    }
                }
            }
            0x600000..=0x60FFFF => {
                TaitoF3Video::write_ram_u8(&mut self.video.spriteram, a - 0x600000, val);
            }
            0x610000..=0x61BFFF => {
                TaitoF3Video::write_ram_u8(&mut self.video.pf_ram, a - 0x610000, val);
            }
            0x61C000..=0x61DFFF => {
                TaitoF3Video::write_ram_u8(&mut self.video.textram, a - 0x61C000, val);
            }
            0x61E000..=0x61FFFF => {
                TaitoF3Video::write_ram_u8(&mut self.video.charram, a - 0x61E000, val);
            }
            0x620000..=0x62FFFF => {
                TaitoF3Video::write_ram_u8(&mut self.video.line_ram, a - 0x620000, val);
            }
            0x630000..=0x63FFFF => {
                TaitoF3Video::write_ram_u8(&mut self.video.pivot_ram, a - 0x630000, val);
            }
            0x660000..=0x66000F => {
                TaitoF3Video::write_ram_u8(&mut self.video.control_0, a - 0x660000, val);
            }
            0x660010..=0x66001F => {
                TaitoF3Video::write_ram_u8(&mut self.video.control_1, a - 0x660010, val);
            }
            0xC00000..=0xC007FF => match &mut self.sound {
                F3Sound::TaitoEn(en) => en.dpram_left_w(a - 0xC00000, val),
                F3Sound::BootlegOki { dpram_dummy, .. } => dpram_dummy[a - 0xC00000] = val,
            },
            0xC80000..=0xC80003 => {
                if let F3Sound::TaitoEn(en) = &mut self.sound {
                    en.set_reset_line(false);
                }
            }
            0xC80100..=0xC80103 => {
                if let F3Sound::TaitoEn(en) = &mut self.sound {
                    en.set_reset_line(true);
                }
            }
            _ => {}
        }
    }

    #[inline]
    fn write_u16(&mut self, addr: u32, val: u16, at: u64) {
        let a = (addr & 0x00FF_FFFF) as usize;
        if (a & 1) == 0 {
            match a {
                0x300000..=0x30007E => {
                    self.write_sound_bankswitch(a - 0x300000, (a & 2) != 0);
                    return;
                }
                0x400000..=0x43FFFE => {
                    write_be16(&mut self.main_ram, a & 0x1FFFE, val);
                    return;
                }
                0x440000..=0x447FFE => {
                    self.video.write_palette_u16(a - 0x440000, val);
                    return;
                }
                0x600000..=0x60FFFE => {
                    TaitoF3Video::write_ram_u16(&mut self.video.spriteram, a - 0x600000, val);
                    return;
                }
                0x610000..=0x61BFFE => {
                    TaitoF3Video::write_ram_u16(&mut self.video.pf_ram, a - 0x610000, val);
                    return;
                }
                0x61C000..=0x61DFFE => {
                    TaitoF3Video::write_ram_u16(&mut self.video.textram, a - 0x61C000, val);
                    return;
                }
                0x61E000..=0x61FFFE => {
                    TaitoF3Video::write_ram_u16(&mut self.video.charram, a - 0x61E000, val);
                    return;
                }
                0x620000..=0x62FFFE => {
                    TaitoF3Video::write_ram_u16(&mut self.video.line_ram, a - 0x620000, val);
                    return;
                }
                0x630000..=0x63FFFE => {
                    TaitoF3Video::write_ram_u16(&mut self.video.pivot_ram, a - 0x630000, val);
                    return;
                }
                0x660000..=0x66000E => {
                    TaitoF3Video::write_ram_u16(&mut self.video.control_0, a - 0x660000, val);
                    return;
                }
                0x660010..=0x66001E => {
                    TaitoF3Video::write_ram_u16(&mut self.video.control_1, a - 0x660010, val);
                    return;
                }
                _ => {}
            }
        }
        let [hi, lo] = val.to_be_bytes();
        self.write_u8(addr, hi, at);
        self.write_u8(addr.wrapping_add(1), lo, at);
    }

    #[inline]
    fn write_u32(&mut self, addr: u32, val: u32, at: u64) {
        let a = (addr & 0x00FF_FFFF) as usize;
        if (a & 3) == 0 {
            match a {
                0x400000..=0x43FFFC => {
                    write_be32(&mut self.main_ram, a & 0x1FFFC, val);
                    return;
                }
                0x440000..=0x447FFC => {
                    self.video.write_palette_u32(a - 0x440000, val);
                    return;
                }
                0x4A0000..=0x4A001C if !(self.profile.is_bootleg_oki && a == 0x4A001C) => {
                    self.write_control_u32((a - 0x4A0000) >> 2, val, 0xFFFF_FFFF, at);
                    return;
                }
                _ => {}
            }
        }
        self.write_u16(addr, (val >> 16) as u16, at);
        self.write_u16(addr.wrapping_add(2), val as u16, at);
    }

    #[inline]
    fn ipl(&mut self, _at: u64) -> u8 {
        if self.irq3_pending {
            3
        } else if self.vblank_irq {
            2
        } else {
            0
        }
    }

    #[inline]
    fn acknowledge_irq(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level == 3 {
            self.irq3_pending = false;
        } else if level == 2 {
            self.vblank_irq = false;
        }
        None
    }

    #[inline]
    fn next_interrupt(&mut self, _at: u64) -> u64 {
        // The levels change only between runs (with `invalidate_irq_cache`) and on acknowledge; a
        // masked level is looked at again when `SR` changes.
        u64::MAX
    }

    #[inline]
    fn write_may_affect_ipl(&self, _addr: u32) -> bool {
        false
    }

    /// The program ROM and the main RAM (MAME `taito_f3.cpp` `f3_map`).
    fn read_is_pure(&self, addr: u32) -> bool {
        matches!(addr & 0x00FF_FFFF, 0x000000..=0x1FFFFF | 0x400000..=0x43FFFF)
    }

    fn write_is_plain(&self, addr: u32) -> bool {
        matches!(addr & 0x00FF_FFFF, 0x400000..=0x43FFFF)
    }
}

/// Taito F3 Package System arcade board driver (`taito_f3`).
pub struct TaitoF3Driver {
    desc: &'static RomSetDesc,
    main_cpu: M68020Cpu,
    bus: F3Bus,
    mixer: AudioMixer,
    raw_audio: Vec<i16>,
    sound_cycle_frac: u64,
    audio_sample_frac: u64,
}

impl TaitoF3Driver {
    /// Creates a new `taito_f3` driver instance from a loaded ROM set and configuration.
    ///
    /// # Errors
    /// Returns an error if the required `"maincpu"` ROM region is missing.
    pub fn new(roms: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let _ = roms.require_region("maincpu")?;
        let bus = F3Bus::new(roms.desc, roms, *config);
        let mut drv = Self {
            desc: roms.desc,
            main_cpu: M68020Cpu::new(Model::Mc68ec020),
            bus,
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            raw_audio: Vec::with_capacity(2048),
            sound_cycle_frac: 0,
            audio_sample_frac: 0,
        };
        drv.reset();
        Ok(drv)
    }

    /// Returns all 100 audited Taito F3 ROM set descriptors.
    #[must_use]
    pub fn rom_sets() -> &'static [RomSetDesc] {
        ROM_SETS
    }

    fn step_sound_cpu(&mut self, main_cycles: u64, eff_main_hz: u64) {
        let denom = eff_main_hz.max(1);
        if let F3Sound::TaitoEn(en) = &mut self.bus.sound {
            let snd_num = main_cycles * (TAITO_EN_CLOCK_HZ as u64) + self.sound_cycle_frac;
            let snd_cyc = (snd_num / denom) as u32;
            self.sound_cycle_frac = snd_num % denom;
            if snd_cyc > 0 {
                en.step_cycles(snd_cyc);
            }
        }
    }

    fn render_audio_frame(&mut self, main_cycles: u64, eff_main_hz: u64, render_audio: bool) {
        let denom = eff_main_hz.max(1);
        match &mut self.bus.sound {
            F3Sound::TaitoEn(en) => {
                let sample_hz = en.sample_rate_hz().round() as u64;
                let samp_num = main_cycles * sample_hz + self.audio_sample_frac;
                let samples = (samp_num / denom) as usize;
                self.audio_sample_frac = samp_num % denom;

                if render_audio {
                    self.raw_audio.clear();
                    for _ in 0..samples {
                        let (l, r) = en.step_sample();
                        self.raw_audio.push(l);
                        self.raw_audio.push(r);
                    }
                    self.mixer.begin_frame(AUDIO_FRAMES_PER_VIDEO_FRAME);
                    self.mixer.mix_resampled_stereo(&self.raw_audio, 256);
                    self.mixer.finish_frame(false);
                } else {
                    for _ in 0..samples {
                        let _ = en.step_sample();
                    }
                }
            }
            F3Sound::BootlegOki { .. } => {
                let samp_num = main_cycles * OKI_SAMPLE_HZ + self.audio_sample_frac;
                let samples = (samp_num / denom) as usize;
                self.audio_sample_frac = samp_num % denom;

                if render_audio {
                    self.raw_audio.clear();
                    for _ in 0..samples {
                        let s = self.step_oki_sample();
                        self.raw_audio.push(s);
                        self.raw_audio.push(s);
                    }
                    self.mixer.begin_frame(AUDIO_FRAMES_PER_VIDEO_FRAME);
                    self.mixer.mix_resampled_stereo(&self.raw_audio, route(1.0, MSM6295));
                    self.mixer.finish_frame(false);
                } else {
                    for _ in 0..samples {
                        let _ = self.step_oki_sample();
                    }
                }
            }
        }
    }

    fn step_oki_sample(&mut self) -> i16 {
        if let F3Sound::BootlegOki { oki, view, .. } = &mut self.bus.sound {
            oki.step_sample(view)
        } else {
            0
        }
    }
}

impl ArcadeDriver for TaitoF3Driver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        let (w, h) = self.bus.video.visible_size();
        if self.bus.profile.is_bootleg_oki {
            format!("MC68EC020 @ 16 MHz, OKI MSM6295, TC0630FDP, 93C46 EEPROM, {w}x{h} @ 58.97 Hz")
        } else {
            format!(
                "MC68EC020 @ 16 MHz, taito_en (MC68000 + ES5505 + ES5510 + MC68681), TC0630FDP, 93C46 EEPROM, {w}x{h} @ 58.97 Hz"
            )
        }
    }

    fn reset(&mut self) {
        self.bus.reset();
        self.main_cpu.reset(&mut self.bus);
        self.mixer.reset();
        self.sound_cycle_frac = 0;
        self.audio_sample_frac = 0;
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.bus.input = *input;
        self.bus.update_dials();
        self.bus.latch_inputs();

        let speed_pct = self.bus.config.cpu_speed_percent.clamp(25, 400);
        let eff_hz = (MAIN_CLOCK_HZ * u64::from(speed_pct)) / 100;
        let (start, end) =
            frame::bounds_rate(self.main_cpu.cycles(), eff_hz, FRAME_HZ_NUM, FRAME_HZ_DEN);

        if start >= 0 {
            self.bus.video.vblank_latch_sprites();
            self.bus.vblank_irq = true;
            self.main_cpu.invalidate_irq_cache();
        }

        let start_cyc = self.main_cpu.cycles();
        let irq3_at = start_cyc.saturating_add(10_000).min(end);
        let mut irq3_fired = false;

        // Interleave main 68EC020 and taito_en 68000 in 8 slices per frame, firing IRQ 3
        // at +10,000 cycles after VBlank IRQ 2 (taito_f3.cpp interrupt2 / trigger_int3).
        let slices = 8u64;
        let span = end.saturating_sub(start_cyc);
        for s in 1..=slices {
            let slice_end = if s == slices { end } else { start_cyc + (span * s) / slices };
            if !irq3_fired && slice_end >= irq3_at {
                let sub_start = self.main_cpu.cycles();
                super::shared::run_m68020_traced(
                    cab_board::trace::MAIN,
                    &mut self.main_cpu,
                    &mut self.bus,
                    irq3_at,
                );
                let ran1 = self.main_cpu.cycles().saturating_sub(sub_start);
                self.step_sound_cpu(ran1, eff_hz);
                self.bus.irq3_pending = true;
                self.main_cpu.invalidate_irq_cache();
                irq3_fired = true;
            }
            let sub_start = self.main_cpu.cycles();
            super::shared::run_m68020_traced(
                cab_board::trace::MAIN,
                &mut self.main_cpu,
                &mut self.bus,
                slice_end,
            );
            let ran_sub = self.main_cpu.cycles().saturating_sub(sub_start);
            self.step_sound_cpu(ran_sub, eff_hz);
        }
        let ran = self.main_cpu.cycles().saturating_sub(start_cyc).max(1);

        self.render_audio_frame(ran, eff_hz, render_audio);

        if render_video {
            self.bus.video.render_frame();
        }

        // Hardware watchdog timeout (MAME default WATCHDOG_TIMER = 3 seconds = ~177 frames).
        // Preserves formatted EEPROM data across the reset (needed by dariusg cold boot).
        if self.bus.watchdog_armed {
            self.bus.watchdog_frames = self.bus.watchdog_frames.saturating_add(1);
            if self.bus.watchdog_frames >= 177 {
                self.reset();
            }
        }
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        let (width, height) = self.bus.video.visible_size();
        VideoFrame { width, height, rgba: &self.bus.video.fb }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.bus.config = *config;
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.bus.eeprom.data)
    }

    fn load_nvram(&mut self, data: &[u8]) {
        self.bus.eeprom.load(data);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TF3S", 2, |io, _| {
            self.main_cpu.state(io);
            io.bytes(&mut self.bus.main_ram);
            self.bus.video.state(io);
            match &mut self.bus.sound {
                F3Sound::TaitoEn(en) => en.state(io),
                F3Sound::BootlegOki { oki, rom, view, bank, dpram_dummy } => {
                    oki.state(io);
                    bank.state(io);
                    io.bytes(dpram_dummy.as_mut_slice());
                    if io.loading() {
                        refresh_oki_view(rom, view, *bank);
                    }
                }
            }
            self.bus.eeprom.state(io);
            self.bus.coin_word[0].state(io);
            self.bus.coin_word[1].state(io);
            self.bus.timer_ctrl.state(io);
            self.bus.watchdog_armed.state(io);
            self.bus.watchdog_frames.state(io);
            self.bus.vblank_irq.state(io);
            self.bus.irq3_pending.state(io);
            self.bus.dial[0].state(io);
            self.bus.dial[1].state(io);
            self.sound_cycle_frac.state(io);
            self.audio_sample_frac.state(io);
            if io.loading() {
                self.bus.dial_frac = [0.0; 2];
            }
        });
    }
}
