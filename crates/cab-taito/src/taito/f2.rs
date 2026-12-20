//! Taito F2 System 68000 arcade board driver (29 parents / 40 clones = 69 ROM sets).
//!
//! Hardware architecture, sub-board memory maps, sprite banking/zooming/buffering,
//! and TC0100SCN / TC0480SCP / TC0280GRD / TC0430GRW / TC0360PRI priority mixing
//! are derived from audited MAME `mame0289` (`src/mame/taito/taito_f2.cpp`,
//! `taito_f2.h`, and `taito_f2_v.cpp`, `BSD-3-Clause`).

use std::cell::Cell;

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{DOUBLE, MSM6295, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_state::{StateIo, Stateful};

use crate::taito::chips::{
    CChipGame, CChipHle, PaletteFormat, TaitoSoundChip, TaitoZ80Sound, Tc0100Scn, Tc0110Pcr,
    Tc0220Ioc, Tc0280Grd, Tc0360Pri, Tc0480Scp, blit_indexed_to_fb, decode_8x8_1bpp,
    decode_8x8_4bpp_packed_msb, decode_16x16_4bpp_packed_lsb, decode_16x16_6bpp_f2, sext,
    state_u16_slice,
};
use crate::taito::f2_roms::{F2Machine, f2_machine_for};
use crate::taito::ports::Ports;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Driver family identifier registered in `cab-drivers`.
pub const DRIVER_ID: &str = "taito_f2";

const SCREEN_W: usize = 320;
const SCREEN_H: usize = 224;
const VIS_Y: i32 = 16;

/// Master 68000 clock (12 MHz standard; 14 MHz on `driveout`).
const F2_M68K_CLOCK_HZ: u64 = 12_000_000;
const F2_DRIVEOUT_M68K_CLOCK_HZ: u64 = 14_000_000;
const F2_Z80_CLOCK_HZ: u64 = 4_000_000;
const F2_YM2610_CLOCK_HZ: u64 = 8_000_000;
const F2_REFRESH_HZ: u64 = 60;
const F2_INT6_DELAY_CYCLES: u64 = 500;

/// The input ports `f2_input_ports.tsv` lists, in its column order.
const F2_PORT_TAGS: [&str; 7] = ["DSWA", "DSWB", "IN0", "IN1", "IN2", "IN3", "IN4"];
const F2_PORTS: &str = include_str!("f2_input_ports.tsv");

/// Registry constructor for [`TaitoF2Board`].
///
/// # Errors
/// Returns an error if required ROM regions (`maincpu`, `sprites`) are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(TaitoF2Board::new(rom_set, config)?))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SpriteBufferMode {
    None,
    PartialDelayed,
    PartialDelayedThundfox,
    PartialDelayedQzchikyu,
    FullDelayed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum F2VideoMode {
    Standard,
    Pri,
    PriRoz,
    Thundfox,
    Ssi,
    Yesnoj,
    Metalb,
    Deadconx,
}

#[derive(Clone, Copy)]
struct F2Profile {
    m68k_clock_hz: u64,
    z80_clock_hz: u64,
    synth_clock_hz: u64,
    sound_chip: TaitoSoundChip,
    has_oki: bool,
    oki_clock_hz: u64,
    oki_pin7_high: bool,
    oki_gain_q8: i32,
    f2_sound_map: bool,
    pal_format: PaletteFormat,
    pal_entries: usize,
    use_tc0110pcr: bool,
    has_tc0480scp: bool,
    has_second_scn: bool,
    scn_1bpp: bool,
    has_tc0280grd: bool,
    has_tc0430grw: bool,
    has_cchip: bool,
    sprite_type: u8,
    hide_pixels: i32,
    flip_hide_pixels: i32,
    is_footchmp: bool,
    pivot_xdisp: i32,
    pivot_ydisp: i32,
    scn0_xoff: i32,
    scn0_yoff: i32,
    /// TC0100SCN flipped offsets: layers (x, y) and text (x, y) (`set_offsets_flip`, `_fliptx`).
    scn0_flip: [i32; 4],
    scp_xoff: i32,
    scp_yoff: i32,
    scp_tx_xoff: i32,
    scp_col_base: u16,
    buf_mode: SpriteBufferMode,
    video_mode: F2VideoMode,
}

impl F2Profile {
    fn for_machine(m: F2Machine) -> Self {
        let mut p = Self {
            m68k_clock_hz: F2_M68K_CLOCK_HZ,
            z80_clock_hz: F2_Z80_CLOCK_HZ,
            synth_clock_hz: F2_YM2610_CLOCK_HZ,
            sound_chip: TaitoSoundChip::Ym2610,
            has_oki: false,
            oki_clock_hz: 1_000_000,
            oki_pin7_high: true,
            oki_gain_q8: 128,
            f2_sound_map: true,
            pal_format: PaletteFormat::Rgbx444,
            pal_entries: 4096,
            use_tc0110pcr: false,
            has_tc0480scp: false,
            has_second_scn: false,
            scn_1bpp: false,
            has_tc0280grd: false,
            has_tc0430grw: false,
            has_cchip: false,
            sprite_type: 0,
            hide_pixels: 3,
            flip_hide_pixels: 3,
            is_footchmp: false,
            pivot_xdisp: -16,
            pivot_ydisp: 0,
            scn0_xoff: 3,
            scn0_yoff: 0,
            scn0_flip: [0; 4],
            scp_xoff: 0,
            scp_yoff: 0,
            scp_tx_xoff: 0,
            scp_col_base: 0,
            buf_mode: SpriteBufferMode::None,
            video_mode: F2VideoMode::Pri,
        };
        match m {
            F2Machine::Finalb => {
                p.use_tc0110pcr = true;
                p.pal_format = PaletteFormat::Xbgr555;
                p.hide_pixels = 1;
                p.flip_hide_pixels = 1;
                p.scn0_xoff = 1;
                p.buf_mode = SpriteBufferMode::PartialDelayed;
                p.video_mode = F2VideoMode::Standard;
            }
            F2Machine::Dondokod => {
                p.has_tc0280grd = true;
                p.buf_mode = SpriteBufferMode::PartialDelayed;
                p.video_mode = F2VideoMode::PriRoz;
            }
            F2Machine::Megab => {
                p.has_cchip = true;
                p.buf_mode = SpriteBufferMode::PartialDelayed;
                p.video_mode = F2VideoMode::Pri;
            }
            F2Machine::Thundfox => {
                p.scn0_flip = [5, 0, 4, 1];
                p.has_second_scn = true;
                p.flip_hide_pixels = -3;
                p.buf_mode = SpriteBufferMode::PartialDelayedThundfox;
                p.video_mode = F2VideoMode::Thundfox;
            }
            F2Machine::Cameltry => {
                p.has_tc0280grd = true;
                p.buf_mode = SpriteBufferMode::PartialDelayed;
                p.video_mode = F2VideoMode::PriRoz;
            }
            F2Machine::Cameltrya => {
                p.has_tc0280grd = true;
                p.z80_clock_hz = 6_000_000;
                p.synth_clock_hz = 3_000_000;
                p.sound_chip = TaitoSoundChip::Ym2203;
                p.has_oki = true;
                p.oki_clock_hz = 1_056_000; // 4.224 MHz XTAL / 4, Pin 7 HIGH -> 8,000 Hz
                p.oki_pin7_high = true;
                p.oki_gain_q8 = route(0.10, MSM6295);
                p.f2_sound_map = false;
                p.buf_mode = SpriteBufferMode::PartialDelayed;
                p.video_mode = F2VideoMode::PriRoz;
            }
            F2Machine::Qtorimon => {
                p.use_tc0110pcr = true;
                p.pal_format = PaletteFormat::Xbgr555;
                p.scn_1bpp = true;
                p.hide_pixels = 0;
                p.flip_hide_pixels = 0;
                p.scn0_xoff = 0;
                p.buf_mode = SpriteBufferMode::PartialDelayed;
                p.video_mode = F2VideoMode::Standard;
            }
            F2Machine::Liquidk => {
                p.buf_mode = SpriteBufferMode::PartialDelayed;
                p.video_mode = F2VideoMode::Pri;
            }
            F2Machine::Quizhq => {
                p.use_tc0110pcr = true;
                p.pal_format = PaletteFormat::Xbgr555;
                p.scn_1bpp = true;
                p.hide_pixels = 0;
                p.flip_hide_pixels = 0;
                p.scn0_xoff = 0;
                p.buf_mode = SpriteBufferMode::PartialDelayed;
                p.video_mode = F2VideoMode::Standard;
            }
            F2Machine::Ssi => {
                p.pal_format = PaletteFormat::Rgbx444;
                p.buf_mode = SpriteBufferMode::PartialDelayedThundfox;
                p.video_mode = F2VideoMode::Ssi;
            }
            F2Machine::Gunfront => {
                p.pal_format = PaletteFormat::Rgbx444;
                p.buf_mode = SpriteBufferMode::PartialDelayed;
                p.video_mode = F2VideoMode::Pri;
            }
            F2Machine::Growl => {
                p.pal_format = PaletteFormat::Rrrrggggbbbbrgbx;
                p.video_mode = F2VideoMode::Pri;
            }
            F2Machine::Mjnquest => {
                p.use_tc0110pcr = true;
                p.pal_format = PaletteFormat::Xbgr555;
                p.hide_pixels = 0;
                p.flip_hide_pixels = 0;
                p.scn0_xoff = 0;
                p.video_mode = F2VideoMode::Standard;
            }
            F2Machine::Footchmp => {
                p.has_tc0480scp = true;
                p.is_footchmp = true;
                p.scp_xoff = 0x1D + 3;
                p.scp_yoff = 0x08;
                p.scp_tx_xoff = -1;
                p.buf_mode = SpriteBufferMode::FullDelayed;
                p.video_mode = F2VideoMode::Deadconx;
            }
            F2Machine::Hthero => {
                p.has_tc0480scp = true;
                p.is_footchmp = true;
                p.scp_xoff = 0x33 + 3;
                p.scp_yoff = -0x04;
                p.scp_tx_xoff = -1;
                p.buf_mode = SpriteBufferMode::FullDelayed;
                p.video_mode = F2VideoMode::Deadconx;
            }
            F2Machine::Koshien => {
                p.scn0_flip = [2, 0, 0, 0];
                p.pal_format = PaletteFormat::Rrrrggggbbbbrgbx;
                p.hide_pixels = 1;
                p.flip_hide_pixels = -1;
                p.scn0_xoff = 1;
                p.video_mode = F2VideoMode::Pri;
            }
            F2Machine::Yuyugogo => {
                p.pal_format = PaletteFormat::Rgbx444;
                p.scn_1bpp = true;
                p.sprite_type = 1;
                p.video_mode = F2VideoMode::Yesnoj;
            }
            F2Machine::Ninjak => {
                p.hide_pixels = 0;
                p.flip_hide_pixels = 0;
                p.scn0_xoff = 1;
                p.video_mode = F2VideoMode::Pri;
            }
            F2Machine::Solfigtr => {
                p.scn0_flip = [6, 0, 6, 0];
                p.flip_hide_pixels = -3;
                p.video_mode = F2VideoMode::Pri;
            }
            F2Machine::Qzquest => {
                p.pal_format = PaletteFormat::Xrgb555;
                p.hide_pixels = 0;
                p.flip_hide_pixels = 0;
                p.scn0_xoff = 0;
                p.buf_mode = SpriteBufferMode::PartialDelayed;
                p.video_mode = F2VideoMode::Standard;
            }
            F2Machine::Pulirula => {
                p.pal_format = PaletteFormat::Xrgb555;
                p.has_tc0430grw = true;
                p.sprite_type = 2;
                p.pivot_xdisp = -10;
                p.pivot_ydisp = 16;
                p.video_mode = F2VideoMode::PriRoz;
            }
            F2Machine::Metalb => {
                p.pal_format = PaletteFormat::Rrrrggggbbbbrgbx;
                p.pal_entries = 8192;
                p.has_tc0480scp = true;
                p.scp_xoff = 0x32 + 3;
                p.scp_yoff = -0x04;
                p.scp_tx_xoff = 1;
                p.scp_col_base = 256; // 4096 / 16 palettes
                p.video_mode = F2VideoMode::Metalb;
            }
            F2Machine::Qzchikyu => {
                p.pal_format = PaletteFormat::Xrgb555;
                p.hide_pixels = 0;
                p.flip_hide_pixels = 4;
                p.scn0_xoff = 0;
                p.buf_mode = SpriteBufferMode::PartialDelayedQzchikyu;
                p.video_mode = F2VideoMode::Standard;
            }
            F2Machine::Yesnoj => {
                p.pal_format = PaletteFormat::Rrrrggggbbbbrgbx;
                p.scn_1bpp = true;
                p.video_mode = F2VideoMode::Yesnoj;
            }
            F2Machine::Deadconx => {
                p.pal_format = PaletteFormat::Rrrrggggbbbbrgbx;
                p.has_tc0480scp = true;
                p.scp_xoff = 0x1E + 3;
                p.scp_yoff = 0x08;
                p.scp_tx_xoff = -1;
                p.video_mode = F2VideoMode::Deadconx;
            }
            F2Machine::Deadconxj => {
                p.pal_format = PaletteFormat::Rrrrggggbbbbrgbx;
                p.has_tc0480scp = true;
                p.scp_xoff = 0x34 + 3;
                p.scp_yoff = -0x05;
                p.scp_tx_xoff = -1;
                p.video_mode = F2VideoMode::Deadconx;
            }
            F2Machine::Dinorex | F2Machine::Qjinsei | F2Machine::Qcrayon | F2Machine::Qcrayon2 => {
                p.pal_format = PaletteFormat::Rrrrggggbbbbrgbx;
                p.sprite_type = 3;
                p.video_mode = F2VideoMode::Pri;
            }
            F2Machine::Driftout => {
                p.pal_format = PaletteFormat::Xrgb555;
                p.has_tc0430grw = true;
                p.pivot_xdisp = -16;
                p.pivot_ydisp = 16;
                p.video_mode = F2VideoMode::PriRoz;
            }
            F2Machine::Driveout => {
                p.m68k_clock_hz = F2_DRIVEOUT_M68K_CLOCK_HZ;
                p.pal_format = PaletteFormat::Xrgb555;
                p.has_tc0430grw = true;
                p.has_oki = true;
                p.oki_clock_hz = 1_000_000; // 8 MHz XTAL / 8, Pin 7 LOW -> 6,060.6 Hz
                p.oki_pin7_high = false;
                p.oki_gain_q8 = route(1.0, MSM6295);
                p.pivot_xdisp = -16;
                p.pivot_ydisp = 16;
                p.video_mode = F2VideoMode::PriRoz;
            }
        }
        p
    }
}

#[derive(Clone, Copy, Default)]
struct F2TempSprite {
    code: usize,
    color: u16,
    flipx: bool,
    flipy: bool,
    x: i32,
    y: i32,
    zx: i32,
    zy: i32,
    primask: u64,
}

struct F2State {
    machine: F2Machine,
    profile: F2Profile,

    main_rom: Vec<u8>,
    extra_rom: Vec<u8>,
    sprite_gfx: Vec<u8>,
    sprite_tile_count: usize,
    sprite_6bpp: bool,

    // Work RAM (64 KiB; `mjnquest` uses 2 x 64 KiB, `yuyugogo` 68 KiB).
    main_ram: Vec<u8>,
    sram: Vec<u8>,
    spriteram: Vec<u16>,
    spriteram_delayed: Vec<u16>,
    spriteram_buffered: Vec<u16>,
    sprite_ext: Vec<u16>,

    // Custom chips
    palette: Tc0110Pcr,
    scn0: Tc0100Scn,
    scn1: Option<Tc0100Scn>,
    scp: Option<Tc0480Scp>,
    roz: Option<Tc0280Grd>,
    pri: Tc0360Pri,
    ioc: Tc0220Ioc,
    cchip: Option<CChipHle>,
    sound: TaitoZ80Sound,

    // Sprite state
    spritebank: [u16; 8],
    spritebank_buffered: [u16; 8],
    sprites_disabled: bool,
    sprites_active_area: usize,
    sprites_master_scrollx: i32,
    sprites_master_scrolly: i32,
    sprites_flipscreen: bool,
    prepare_sprites: bool,

    // Priority mixer scratch
    tilepri: [u8; 6],
    spritepri: [u8; 4],
    spriteblendmode: u8,

    // Interrupt & misc state
    /// 68000 interrupt lines held until acknowledged.
    irqs: crate::m68k::Irqs,
    /// Set by a `TC0140SYT` comm access: the sound CPU catches up before the 68000 goes on.
    sync_req: bool,
    mjnquest_input: u8,
    te7750_latch: [u8; 16],
    rtc_ram: [u8; 16],
    paddle: [u16; 2],

    // Input & config
    input: FrameInput,
    driver_cfg: DriverConfig,
    /// The game's input ports as MAME defines them (`f2_input_ports.tsv`), when listed.
    ports: Option<Ports>,
}

impl F2State {
    fn reset(&mut self) {
        self.main_ram.fill(0);
        self.spriteram.fill(0);
        self.spriteram_delayed.fill(0);
        self.spriteram_buffered.fill(0);
        self.sprite_ext.fill(0);
        self.palette.reset();
        self.scn0.reset();
        if let Some(scn1) = &mut self.scn1 {
            scn1.reset();
        }
        if let Some(scp) = &mut self.scp {
            scp.reset();
        }
        if let Some(roz) = &mut self.roz {
            roz.reset();
        }
        self.pri.reset();
        self.ioc.reset();
        if let Some(cchip) = &mut self.cchip {
            cchip.reset();
        }
        self.sound.reset();
        for i in 0..8 {
            self.spritebank[i] = (i as u16) * 0x400;
            self.spritebank_buffered[i] = (i as u16) * 0x400;
        }
        self.sprites_disabled = true;
        self.sprites_active_area = 0;
        self.sprites_master_scrollx = 0;
        self.sprites_master_scrolly = 0;
        self.sprites_flipscreen = false;
        self.prepare_sprites = false;
        self.irqs = crate::m68k::Irqs::default();
        self.sync_req = false;
        self.mjnquest_input = 0;
        self.te7750_latch = [0; 16];
        self.paddle = [0; 2];
    }

    // --- Input port builders (active-low Taito F2 JAMMA wiring) ---

    fn read_dswa(&self) -> u8 {
        let mut v = self.ports.as_ref().map_or(0xFF, |p| p.read(0, &self.input));
        if self.driver_cfg.dip_a != 0 {
            v ^= self.driver_cfg.dip_a;
        }
        if self.input.service_active || self.input.pads[0].has(ArcadePad::TEST) {
            v &= !0x04; // Standard Taito Test Mode DIP (SW1:3)
        }
        v
    }

    fn read_dswb(&self) -> u8 {
        let mut v = self.ports.as_ref().map_or(0xFF, |p| p.read(1, &self.input));
        if self.driver_cfg.dip_b != 0 {
            v ^= self.driver_cfg.dip_b;
        }
        let diff = match self.driver_cfg.difficulty {
            Difficulty::Default => None,
            Difficulty::Easiest | Difficulty::Easy => Some(0x02),
            Difficulty::Normal => Some(0x03),
            Difficulty::Hard => Some(0x01),
            Difficulty::Hardest => Some(0x00),
        };
        if let Some(bits) = diff {
            v = (v & !0x03) | bits;
        }
        v
    }

    fn read_player(&self, player: usize) -> u8 {
        // MAME's IN0, IN1, IN3, IN4.
        let port = if player < 2 { 2 + player } else { 3 + player };
        if let Some(p) = self.ports.as_ref().filter(|p| p.has(port)) {
            return p.read(port, &self.input);
        }
        let p = self.input.pads[player.min(3)];
        let mut v = 0xFFu8;
        if p.has(ArcadePad::UP) {
            v &= !0x01;
        }
        if p.has(ArcadePad::DOWN) {
            v &= !0x02;
        }
        if p.has(ArcadePad::LEFT) {
            v &= !0x04;
        }
        if p.has(ArcadePad::RIGHT) {
            v &= !0x08;
        }
        if p.has(ArcadePad::BTN1) {
            v &= !0x10;
        }
        if p.has(ArcadePad::BTN2) {
            v &= !0x20;
        }
        if p.has(ArcadePad::BTN3) {
            v &= !0x40;
        }
        if p.has(ArcadePad::START) {
            v &= !0x80;
        }
        v
    }

    fn read_in2(&self) -> u8 {
        if let Some(p) = self.ports.as_ref().filter(|p| p.has(4)) {
            return p.read(4, &self.input);
        }
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut v = 0xFFu8;
        if p1.has(ArcadePad::SERVICE) || p2.has(ArcadePad::SERVICE) {
            v &= !0x02;
        }
        if p1.has(ArcadePad::COIN) {
            v &= !0x04;
        }
        if p2.has(ArcadePad::COIN) {
            v &= !0x08;
        }
        if p1.has(ArcadePad::BTN4) {
            v &= !0x10;
        }
        if p1.has(ArcadePad::BTN5) {
            v &= !0x20;
        }
        if p2.has(ArcadePad::BTN4) {
            v &= !0x40;
        }
        if p2.has(ArcadePad::BTN5) {
            v &= !0x80;
        }
        v
    }

    fn read_ioc(&self, offset: usize, wordswap: bool) -> u16 {
        let reg = if wordswap { offset ^ 1 } else { offset };
        let b = self.ioc.read(
            reg,
            self.read_dswa(),
            self.read_dswb(),
            self.read_player(0),
            self.read_player(1),
            self.read_in2(),
        );
        u16::from(b)
    }

    fn write_ioc(&mut self, offset: usize, data: u16, mask: u16, wordswap: bool) {
        let reg = if wordswap { offset ^ 1 } else { offset };
        let byte = if (mask & 0x00FF) != 0 { data as u8 } else { (data >> 8) as u8 };
        self.ioc.write(reg, byte);
    }

    fn read_te7750(&self, offset: usize, is_ninjak: bool) -> u8 {
        if is_ninjak {
            match offset {
                0 => self.read_dswa(),
                1 => self.read_dswb(),
                2 => self.read_player(0),
                3 => self.read_player(1),
                4 => self.read_player(2),
                5 => self.read_player(3),
                6 => self.read_in2(),
                _ => self.te7750_latch[offset & 15],
            }
        } else {
            // footchmp / deadconx TE7750 pin assignment
            match offset {
                0 => self.read_dswa(),
                1 => self.read_dswb(),
                2 => self.read_in2(),
                5 => self.read_player(0),
                6 => self.read_player(1),
                7 => self.read_player(2),
                8 => self.read_player(3),
                _ => self.te7750_latch[offset & 15],
            }
        }
    }

    fn spritebank_w(&mut self, offset: usize, data: u16) {
        if offset < 2 {
            return;
        }
        if offset < 4 {
            let j = (offset & 1) << 1;
            let base = data << 11;
            self.spritebank_buffered[j] = base;
            self.spritebank_buffered[j + 1] = base.wrapping_add(0x400);
        } else if offset < 8 {
            self.spritebank_buffered[offset] = data << 10;
        }
    }

    fn koshien_spritebank_w(&mut self, data: u16) {
        self.spritebank_buffered[0] = 0x0000;
        self.spritebank_buffered[1] = 0x0400;
        self.spritebank_buffered[2] = ((data & 0x000F) + 1) * 0x800;
        self.spritebank_buffered[4] = (((data & 0x00F0) >> 4) + 1) * 0x800;
        self.spritebank_buffered[6] = (((data & 0x0F00) >> 8) + 1) * 0x800;
        self.spritebank_buffered[3] = self.spritebank_buffered[2].wrapping_add(0x400);
        self.spritebank_buffered[5] = self.spritebank_buffered[4].wrapping_add(0x400);
        self.spritebank_buffered[7] = self.spritebank_buffered[6].wrapping_add(0x400);
    }

    fn read_rom_word(&self, a: u32) -> u16 {
        let idx = a as usize;
        if idx + 1 < self.main_rom.len() {
            u16::from_be_bytes([self.main_rom[idx], self.main_rom[idx + 1]])
        } else {
            0xFFFF
        }
    }

    fn read_extra_word(&self, off: usize) -> u16 {
        if off + 1 < self.extra_rom.len() {
            u16::from_be_bytes([self.extra_rom[off], self.extra_rom[off + 1]])
        } else {
            0xFFFF
        }
    }

    fn read_ram_word(&self, off: usize) -> u16 {
        let i = off & 0xFFFE;
        if i + 1 < self.main_ram.len() {
            u16::from_be_bytes([self.main_ram[i], self.main_ram[i + 1]])
        } else {
            0
        }
    }

    fn write_ram_word(&mut self, off: usize, data: u16, mask: u16) {
        let i = off & 0xFFFE;
        if i + 1 < self.main_ram.len() {
            if (mask & 0xFF00) != 0 {
                self.main_ram[i] = (data >> 8) as u8;
            }
            if (mask & 0x00FF) != 0 {
                self.main_ram[i + 1] = data as u8;
            }
        }
    }

    fn read_spriteram(&self, off: usize) -> u16 {
        self.spriteram[(off >> 1) & 0x7FFF]
    }

    fn write_spriteram(&mut self, off: usize, data: u16, mask: u16) {
        let idx = (off >> 1) & 0x7FFF;
        self.spriteram[idx] = (self.spriteram[idx] & !mask) | (data & mask);
    }

    /// `TC0140SYT` comm read: MAME lets the sound CPU catch up after it (`taitosnd.cpp`).
    fn syt_comm_r(&mut self) -> u8 {
        self.sync_req = true;
        self.sound.syt.master_comm_r()
    }

    fn write_syt(&mut self, is_comm: bool, data: u8) {
        if is_comm {
            self.sync_req = true;
            if self.sound.syt.master_comm_w(data) {
                self.sound.pulse_z80_reset();
            }
        } else {
            self.sound.syt.master_port_w(data);
        }
    }

    fn read_word(&mut self, addr: u32) -> u16 {
        let a = addr & 0x00FF_FFFE;
        match self.machine {
            F2Machine::Finalb => match a {
                0x00_0000..=0x03_FFFE => self.read_rom_word(a),
                0x10_0000..=0x10_FFFE => self.read_ram_word((a - 0x10_0000) as usize),
                0x20_0000..=0x20_0006 => self.palette.word_r(((a - 0x20_0000) >> 1) as usize),
                0x30_0000..=0x30_000E => self.read_ioc(((a - 0x30_0000) >> 1) as usize, false),
                0x32_0002 => u16::from(self.syt_comm_r()),
                0x80_0000..=0x80_FFFE => self.scn0.ram_r(((a - 0x80_0000) >> 1) as usize),
                0x82_0000..=0x82_000E => self.scn0.ctrl_r(((a - 0x82_0000) >> 1) as usize),
                0x90_0000..=0x90_FFFE => self.read_spriteram((a - 0x90_0000) as usize),
                _ => 0xFFFF,
            },
            F2Machine::Dondokod | F2Machine::Cameltry | F2Machine::Cameltrya => match a {
                0x00_0000..=0x07_FFFE => self.read_rom_word(a),
                0x10_0000..=0x10_FFFE => self.read_ram_word((a - 0x10_0000) as usize),
                0x20_0000..=0x20_1FFE => self.palette.direct_r(((a - 0x20_0000) >> 1) as usize),
                0x30_0000..=0x30_000E => self.read_ioc(((a - 0x30_0000) >> 1) as usize, false),
                0x30_0018..=0x30_001E => {
                    let ch = (((a - 0x30_0018) >> 1) & 1) as usize;
                    self.paddle[ch]
                }
                0x32_0002 => u16::from(self.syt_comm_r()) << 8,
                0x80_0000..=0x81_3FFE => self.scn0.ram_r(((a - 0x80_0000) >> 1) as usize),
                0x82_0000..=0x82_000E => self.scn0.ctrl_r(((a - 0x82_0000) >> 1) as usize),
                0x90_0000..=0x90_FFFE => self.read_spriteram((a - 0x90_0000) as usize),
                0xA0_0000..=0xA0_1FFE => {
                    self.roz.as_ref().map_or(0, |r| r.ram_r(((a - 0xA0_0000) >> 1) as usize))
                }
                _ => 0xFFFF,
            },
            F2Machine::Megab => match a {
                0x00_0000..=0x07_FFFE => self.read_rom_word(a),
                0x10_0002 => u16::from(self.syt_comm_r()) << 8,
                0x12_0000..=0x12_000E => self.read_ioc(((a - 0x12_0000) >> 1) as usize, false),
                0x18_0000..=0x18_07FE => {
                    let b = self
                        .cchip
                        .as_ref()
                        .map_or(0, |c| c.mem68_r(((a - 0x18_0000) >> 1) as usize));
                    u16::from(b)
                }
                0x18_0800..=0x18_0FFE => {
                    let b = self
                        .cchip
                        .as_ref()
                        .map_or(0, |c| c.asic_r(((a - 0x18_0800) >> 1) as usize));
                    u16::from(b)
                }
                0x20_0000..=0x20_FFFE => self.read_ram_word((a - 0x20_0000) as usize),
                0x30_0000..=0x30_1FFE => self.palette.direct_r(((a - 0x30_0000) >> 1) as usize),
                0x60_0000..=0x60_FFFE => self.scn0.ram_r(((a - 0x60_0000) >> 1) as usize),
                0x62_0000..=0x62_000E => self.scn0.ctrl_r(((a - 0x62_0000) >> 1) as usize),
                0x80_0000..=0x80_FFFE => self.read_spriteram((a - 0x80_0000) as usize),
                _ => 0xFFFF,
            },
            F2Machine::Thundfox => match a {
                0x00_0000..=0x07_FFFE => self.read_rom_word(a),
                0x10_0000..=0x10_1FFE => self.palette.direct_r(((a - 0x10_0000) >> 1) as usize),
                0x20_0000..=0x20_000E => self.read_ioc(((a - 0x20_0000) >> 1) as usize, false),
                0x22_0002 => u16::from(self.syt_comm_r()) << 8,
                0x30_0000..=0x30_FFFE => self.read_ram_word((a - 0x30_0000) as usize),
                0x40_0000..=0x40_FFFE => self.scn0.ram_r(((a - 0x40_0000) >> 1) as usize),
                0x42_0000..=0x42_000E => self.scn0.ctrl_r(((a - 0x42_0000) >> 1) as usize),
                0x50_0000..=0x50_FFFE => {
                    self.scn1.as_ref().map_or(0, |s| s.ram_r(((a - 0x50_0000) >> 1) as usize))
                }
                0x52_0000..=0x52_000E => {
                    self.scn1.as_ref().map_or(0, |s| s.ctrl_r(((a - 0x52_0000) >> 1) as usize))
                }
                0x60_0000..=0x60_FFFE => self.read_spriteram((a - 0x60_0000) as usize),
                _ => 0xFFFF,
            },
            F2Machine::Qtorimon => match a {
                0x00_0000..=0x07_FFFE => self.read_rom_word(a),
                0x10_0000..=0x10_FFFE => self.read_ram_word((a - 0x10_0000) as usize),
                0x20_0000..=0x20_0006 => self.palette.word_r(((a - 0x20_0000) >> 1) as usize),
                0x50_0000..=0x50_000E => self.read_ioc(((a - 0x50_0000) >> 1) as usize, false),
                0x60_0002 => u16::from(self.syt_comm_r()) << 8,
                0x80_0000..=0x80_FFFE => self.scn0.ram_r(((a - 0x80_0000) >> 1) as usize),
                0x82_0000..=0x82_000E => self.scn0.ctrl_r(((a - 0x82_0000) >> 1) as usize),
                0x90_0000..=0x90_FFFE => self.read_spriteram((a - 0x90_0000) as usize),
                _ => 0xFFFF,
            },
            F2Machine::Liquidk => match a {
                0x00_0000..=0x07_FFFE => self.read_rom_word(a),
                0x10_0000..=0x10_FFFE => self.read_ram_word((a - 0x10_0000) as usize),
                0x20_0000..=0x20_1FFE => self.palette.direct_r(((a - 0x20_0000) >> 1) as usize),
                0x30_0000..=0x30_000E => self.read_ioc(((a - 0x30_0000) >> 1) as usize, false),
                0x32_0002 => u16::from(self.syt_comm_r()),
                0x80_0000..=0x80_FFFE => self.scn0.ram_r(((a - 0x80_0000) >> 1) as usize),
                0x82_0000..=0x82_000E => self.scn0.ctrl_r(((a - 0x82_0000) >> 1) as usize),
                0x90_0000..=0x90_FFFE => self.read_spriteram((a - 0x90_0000) as usize),
                _ => 0xFFFF,
            },
            F2Machine::Quizhq => match a {
                0x00_0000..=0x0B_FFFE => self.read_rom_word(a),
                0x10_0000..=0x10_FFFE => self.read_ram_word((a - 0x10_0000) as usize),
                0x20_0000..=0x20_0006 => self.palette.word_r(((a - 0x20_0000) >> 1) as usize),
                0x50_0000 => u16::from(self.read_dswb()),
                0x50_0002 => u16::from(self.read_player(0)),
                0x58_0000 => u16::from(self.read_dswa()),
                0x58_0002 => u16::from(self.read_player(1)),
                0x58_0004 => u16::from(self.read_in2()),
                0x60_0002 => u16::from(self.syt_comm_r()),
                0x80_0000..=0x80_FFFE => self.scn0.ram_r(((a - 0x80_0000) >> 1) as usize),
                0x82_0000..=0x82_000E => self.scn0.ctrl_r(((a - 0x82_0000) >> 1) as usize),
                0x90_0000..=0x90_FFFE => self.read_spriteram((a - 0x90_0000) as usize),
                _ => 0xFFFF,
            },
            F2Machine::Ssi => match a {
                0x00_0000..=0x07_FFFE => self.read_rom_word(a),
                0x10_0000..=0x10_000E => self.read_ioc(((a - 0x10_0000) >> 1) as usize, false),
                0x20_0000..=0x20_FFFE => self.read_ram_word((a - 0x20_0000) as usize),
                0x30_0000..=0x30_1FFE => self.palette.direct_r(((a - 0x30_0000) >> 1) as usize),
                0x40_0002 => u16::from(self.syt_comm_r()) << 8,
                0x60_0000..=0x60_FFFE => self.scn0.ram_r(((a - 0x60_0000) >> 1) as usize),
                0x62_0000..=0x62_000E => self.scn0.ctrl_r(((a - 0x62_0000) >> 1) as usize),
                0x80_0000..=0x80_FFFE => self.read_spriteram((a - 0x80_0000) as usize),
                _ => 0xFFFF,
            },
            F2Machine::Gunfront => match a {
                0x00_0000..=0x0B_FFFE => self.read_rom_word(a),
                0x10_0000..=0x10_FFFE => self.read_ram_word((a - 0x10_0000) as usize),
                0x20_0000..=0x20_1FFE => self.palette.direct_r(((a - 0x20_0000) >> 1) as usize),
                0x30_0000..=0x30_000E => self.read_ioc(((a - 0x30_0000) >> 1) as usize, true),
                0x32_0002 => u16::from(self.syt_comm_r()) << 8,
                0x80_0000..=0x80_FFFE => self.scn0.ram_r(((a - 0x80_0000) >> 1) as usize),
                0x82_0000..=0x82_000E => self.scn0.ctrl_r(((a - 0x82_0000) >> 1) as usize),
                0x90_0000..=0x90_FFFE => self.read_spriteram((a - 0x90_0000) as usize),
                _ => 0xFFFF,
            },
            F2Machine::Growl | F2Machine::Solfigtr => match a {
                0x00_0000..=0x0F_FFFE => self.read_rom_word(a),
                0x10_0000..=0x10_FFFE => self.read_ram_word((a - 0x10_0000) as usize),
                0x20_0000..=0x20_1FFE => self.palette.direct_r(((a - 0x20_0000) >> 1) as usize),
                0x30_0000 => u16::from(self.read_dswa()),
                0x30_0002 => u16::from(self.read_dswb()),
                0x32_0000 => u16::from(self.read_player(0)),
                0x32_0002 => u16::from(self.read_player(1)),
                0x32_0004 => u16::from(self.read_in2()),
                0x40_0002 => u16::from(self.syt_comm_r()) << 8,
                0x50_8000..=0x50_800E => u16::from(self.read_player(2)),
                0x50_C000..=0x50_C00E => u16::from(self.read_player(3)),
                0x80_0000..=0x80_FFFE => self.scn0.ram_r(((a - 0x80_0000) >> 1) as usize),
                0x82_0000..=0x82_000E => self.scn0.ctrl_r(((a - 0x82_0000) >> 1) as usize),
                0x90_0000..=0x90_FFFE => self.read_spriteram((a - 0x90_0000) as usize),
                _ => 0xFFFF,
            },
            F2Machine::Mjnquest => match a {
                0x00_0000..=0x0F_FFFE => self.read_rom_word(a),
                0x11_0000..=0x11_FFFE => {
                    let i = (a - 0x11_0000) as usize;
                    u16::from_be_bytes([self.sram[i], self.sram[i + 1]])
                }
                0x12_0000..=0x12_FFFE => self.read_ram_word((a - 0x12_0000) as usize),
                0x20_0000..=0x20_0006 => self.palette.word_r(((a - 0x20_0000) >> 1) as usize),
                0x30_0000..=0x30_000E => {
                    if ((a >> 1) & 1) == 0 {
                        u16::from(self.read_dswa())
                    } else {
                        u16::from(self.read_dswb())
                    }
                }
                0x31_0000 => u16::from(self.read_in2()),
                0x36_0002 => u16::from(self.syt_comm_r()) << 8,
                0x40_0000..=0x40_FFFE => self.scn0.ram_r(((a - 0x40_0000) >> 1) as usize),
                0x42_0000..=0x42_000E => self.scn0.ctrl_r(((a - 0x42_0000) >> 1) as usize),
                0x50_0000..=0x50_FFFE => self.read_spriteram((a - 0x50_0000) as usize),
                _ => 0xFFFF,
            },
            F2Machine::Footchmp
            | F2Machine::Hthero
            | F2Machine::Deadconx
            | F2Machine::Deadconxj => match a {
                0x00_0000..=0x0F_FFFE => self.read_rom_word(a),
                0x10_0000..=0x10_FFFE => self.read_ram_word((a - 0x10_0000) as usize),
                0x20_0000..=0x20_FFFE => self.read_spriteram((a - 0x20_0000) as usize),
                0x40_0000..=0x40_FFFE => {
                    self.scp.as_ref().map_or(0, |s| s.ram_r(((a - 0x40_0000) >> 1) as usize))
                }
                0x43_0000..=0x43_002E => {
                    self.scp.as_ref().map_or(0, |s| s.ctrl_r(((a - 0x43_0000) >> 1) as usize))
                }
                0x60_0000..=0x60_1FFE => self.palette.direct_r(((a - 0x60_0000) >> 1) as usize),
                0x70_0000..=0x70_001E => {
                    u16::from(self.read_te7750(((a - 0x70_0000) >> 1) as usize, false))
                }
                0x80_0000 => 0,
                0xA0_0002 => {
                    let b = self.syt_comm_r();
                    if matches!(self.machine, F2Machine::Deadconx | F2Machine::Deadconxj) {
                        u16::from(b) << 8
                    } else {
                        u16::from(b)
                    }
                }
                _ => 0xFFFF,
            },
            F2Machine::Koshien => match a {
                0x00_0000..=0x0F_FFFE => self.read_rom_word(a),
                0x10_0000..=0x10_FFFE => self.read_ram_word((a - 0x10_0000) as usize),
                0x20_0000..=0x20_1FFE => self.palette.direct_r(((a - 0x20_0000) >> 1) as usize),
                0x30_0000..=0x30_000E => self.read_ioc(((a - 0x30_0000) >> 1) as usize, false),
                0x32_0002 => u16::from(self.syt_comm_r()) << 8,
                0x80_0000..=0x80_FFFE => self.scn0.ram_r(((a - 0x80_0000) >> 1) as usize),
                0x82_0000..=0x82_000E => self.scn0.ctrl_r(((a - 0x82_0000) >> 1) as usize),
                0x90_0000..=0x90_FFFE => self.read_spriteram((a - 0x90_0000) as usize),
                _ => 0xFFFF,
            },
            F2Machine::Yuyugogo => match a {
                0x00_0000..=0x03_FFFE => self.read_rom_word(a),
                0x20_0000..=0x20_000E => self.read_ioc(((a - 0x20_0000) >> 1) as usize, false),
                0x40_0002 => u16::from(self.syt_comm_r()) << 8,
                0x80_0000..=0x80_FFFE => self.scn0.ram_r(((a - 0x80_0000) >> 1) as usize),
                0x82_0000..=0x82_000E => self.scn0.ctrl_r(((a - 0x82_0000) >> 1) as usize),
                0x90_0000..=0x90_FFFE => self.read_spriteram((a - 0x90_0000) as usize),
                0xA0_0000..=0xA0_1FFE => self.palette.direct_r(((a - 0xA0_0000) >> 1) as usize),
                0xB0_0000..=0xB1_0FFE => self.read_ram_word((a - 0xB0_0000) as usize),
                0xD0_0000..=0xDF_FFFE => self.read_extra_word((a - 0xD0_0000) as usize),
                _ => 0xFFFF,
            },
            F2Machine::Ninjak => match a {
                0x00_0000..=0x07_FFFE => self.read_rom_word(a),
                0x10_0000..=0x10_FFFE => self.read_ram_word((a - 0x10_0000) as usize),
                0x20_0000..=0x20_1FFE => self.palette.direct_r(((a - 0x20_0000) >> 1) as usize),
                0x30_0000..=0x30_001E => {
                    u16::from(self.read_te7750(((a - 0x30_0000) >> 1) as usize, true)) << 8
                }
                0x40_0002 => u16::from(self.syt_comm_r()) << 8,
                0x80_0000..=0x80_FFFE => self.scn0.ram_r(((a - 0x80_0000) >> 1) as usize),
                0x82_0000..=0x82_000E => self.scn0.ctrl_r(((a - 0x82_0000) >> 1) as usize),
                0x90_0000..=0x90_FFFE => self.read_spriteram((a - 0x90_0000) as usize),
                _ => 0xFFFF,
            },
            F2Machine::Qzquest | F2Machine::Qzchikyu => match a {
                0x00_0000..=0x17_FFFE => self.read_rom_word(a),
                0x20_0000..=0x20_000E => self.read_ioc(((a - 0x20_0000) >> 1) as usize, false),
                0x30_0002 => u16::from(self.syt_comm_r()),
                0x40_0000..=0x40_1FFE => self.palette.direct_r(((a - 0x40_0000) >> 1) as usize),
                0x50_0000..=0x50_FFFE => self.read_ram_word((a - 0x50_0000) as usize),
                0x60_0000..=0x60_FFFE => self.read_spriteram((a - 0x60_0000) as usize),
                0x70_0000..=0x70_FFFE => self.scn0.ram_r(((a - 0x70_0000) >> 1) as usize),
                0x72_0000..=0x72_000E => self.scn0.ctrl_r(((a - 0x72_0000) >> 1) as usize),
                _ => 0xFFFF,
            },
            F2Machine::Pulirula | F2Machine::Driftout | F2Machine::Driveout => match a {
                0x00_0000..=0x0F_FFFE => self.read_rom_word(a),
                0x20_0002 => u16::from(self.syt_comm_r()) << 8,
                0x30_0000..=0x30_FFFE => self.read_ram_word((a - 0x30_0000) as usize),
                0x40_0000..=0x40_1FFE => {
                    self.roz.as_ref().map_or(0, |r| r.ram_r(((a - 0x40_0000) >> 1) as usize))
                }
                0x70_0000..=0x70_1FFE => self.palette.direct_r(((a - 0x70_0000) >> 1) as usize),
                0x80_0000..=0x80_FFFE => self.scn0.ram_r(((a - 0x80_0000) >> 1) as usize),
                0x82_0000..=0x82_000E => self.scn0.ctrl_r(((a - 0x82_0000) >> 1) as usize),
                0x90_0000..=0x90_FFFE => self.read_spriteram((a - 0x90_0000) as usize),
                0xB0_0000..=0xB0_000E => self.read_ioc(((a - 0xB0_0000) >> 1) as usize, false),
                0xB0_0018 => self.paddle[0],
                0xB0_001A => self.paddle[1],
                _ => 0xFFFF,
            },
            F2Machine::Metalb => match a {
                0x00_0000..=0x0B_FFFE => self.read_rom_word(a),
                0x10_0000..=0x10_FFFE => self.read_ram_word((a - 0x10_0000) as usize),
                0x30_0000..=0x30_FFFE => self.read_spriteram((a - 0x30_0000) as usize),
                0x50_0000..=0x50_FFFE => {
                    self.scp.as_ref().map_or(0, |s| s.ram_r(((a - 0x50_0000) >> 1) as usize))
                }
                0x53_0000..=0x53_002E => {
                    self.scp.as_ref().map_or(0, |s| s.ctrl_r(((a - 0x53_0000) >> 1) as usize))
                }
                0x70_0000..=0x70_3FFE => self.palette.direct_r(((a - 0x70_0000) >> 1) as usize),
                0x80_0000..=0x80_000E => self.read_ioc(((a - 0x80_0000) >> 1) as usize, true),
                0x90_0002 => u16::from(self.syt_comm_r()) << 8,
                _ => 0xFFFF,
            },
            F2Machine::Yesnoj => match a {
                0x00_0000..=0x07_FFFE => self.read_rom_word(a),
                0x20_0000..=0x20_FFFE => self.read_ram_word((a - 0x20_0000) as usize),
                0x40_0000..=0x40_FFFE => self.read_spriteram((a - 0x40_0000) as usize),
                0x50_0000..=0x50_FFFE => self.scn0.ram_r(((a - 0x50_0000) >> 1) as usize),
                0x52_0000..=0x52_000E => self.scn0.ctrl_r(((a - 0x52_0000) >> 1) as usize),
                0x60_0000..=0x60_1FFE => self.palette.direct_r(((a - 0x60_0000) >> 1) as usize),
                0x70_0000..=0x70_001E => {
                    u16::from(self.rtc_ram[((a - 0x70_0000) >> 1) as usize & 15])
                }
                0x80_0002 => u16::from(self.syt_comm_r()) << 8,
                0xA0_0000 => u16::from(self.read_player(0)),
                0xA0_0002 => u16::from(self.read_player(1)),
                0xA0_0004 => u16::from(self.read_in2()),
                0xB0_0000 => u16::from(self.read_dswa()),
                _ => 0xFFFF,
            },
            F2Machine::Dinorex => match a {
                0x00_0000..=0x2F_FFFE => self.read_rom_word(a),
                0x30_0000..=0x30_000E => self.read_ioc(((a - 0x30_0000) >> 1) as usize, false),
                0x50_0000..=0x50_1FFE => self.palette.direct_r(((a - 0x50_0000) >> 1) as usize),
                0x60_0000..=0x60_FFFE => self.read_ram_word((a - 0x60_0000) as usize),
                0x80_0000..=0x80_FFFE => self.read_spriteram((a - 0x80_0000) as usize),
                0x90_0000..=0x90_FFFE => self.scn0.ram_r(((a - 0x90_0000) >> 1) as usize),
                0x92_0000..=0x92_000E => self.scn0.ctrl_r(((a - 0x92_0000) >> 1) as usize),
                0xA0_0002 => u16::from(self.syt_comm_r()) << 8,
                _ => 0xFFFF,
            },
            F2Machine::Qjinsei => match a {
                0x00_0000..=0x1F_FFFE => self.read_rom_word(a),
                0x20_0002 => u16::from(self.syt_comm_r()) << 8,
                0x30_0000..=0x30_FFFE => self.read_ram_word((a - 0x30_0000) as usize),
                0x70_0000..=0x70_1FFE => self.palette.direct_r(((a - 0x70_0000) >> 1) as usize),
                0x80_0000..=0x80_FFFE => self.scn0.ram_r(((a - 0x80_0000) >> 1) as usize),
                0x82_0000..=0x82_000E => self.scn0.ctrl_r(((a - 0x82_0000) >> 1) as usize),
                0x90_0000..=0x90_FFFE => self.read_spriteram((a - 0x90_0000) as usize),
                0xB0_0000..=0xB0_000E => self.read_ioc(((a - 0xB0_0000) >> 1) as usize, false),
                _ => 0xFFFF,
            },
            F2Machine::Qcrayon => match a {
                0x00_0000..=0x07_FFFE => self.read_rom_word(a),
                0x10_0000..=0x10_FFFE => self.read_ram_word((a - 0x10_0000) as usize),
                0x30_0000..=0x3F_FFFE => self.read_extra_word((a - 0x30_0000) as usize),
                0x50_0002 => u16::from(self.syt_comm_r()) << 8,
                0x70_0000..=0x70_1FFE => self.palette.direct_r(((a - 0x70_0000) >> 1) as usize),
                0x80_0000..=0x80_FFFE => self.read_spriteram((a - 0x80_0000) as usize),
                0x90_0000..=0x90_FFFE => self.scn0.ram_r(((a - 0x90_0000) >> 1) as usize),
                0x92_0000..=0x92_000E => self.scn0.ctrl_r(((a - 0x92_0000) >> 1) as usize),
                0xA0_0000..=0xA0_000E => self.read_ioc(((a - 0xA0_0000) >> 1) as usize, false),
                _ => 0xFFFF,
            },
            F2Machine::Qcrayon2 => match a {
                0x00_0000..=0x07_FFFE => self.read_rom_word(a),
                0x20_0000..=0x20_FFFE => self.read_ram_word((a - 0x20_0000) as usize),
                0x30_0000..=0x30_1FFE => self.palette.direct_r(((a - 0x30_0000) >> 1) as usize),
                0x40_0000..=0x40_FFFE => self.read_spriteram((a - 0x40_0000) as usize),
                0x50_0000..=0x50_FFFE => self.scn0.ram_r(((a - 0x50_0000) >> 1) as usize),
                0x52_0000..=0x52_000E => self.scn0.ctrl_r(((a - 0x52_0000) >> 1) as usize),
                0x60_0000..=0x67_FFFE => self.read_extra_word((a - 0x60_0000) as usize),
                0x70_0000..=0x70_000E => self.read_ioc(((a - 0x70_0000) >> 1) as usize, false),
                0xA0_0002 => u16::from(self.syt_comm_r()) << 8,
                _ => 0xFFFF,
            },
        }
    }

    fn write_word(&mut self, addr: u32, data: u16, mask: u16) {
        let a = addr & 0x00FF_FFFE;
        let lo = data as u8;
        let hi = (data >> 8) as u8;

        match self.machine {
            F2Machine::Finalb => match a {
                0x10_0000..=0x10_FFFE => self.write_ram_word((a - 0x10_0000) as usize, data, mask),
                0x20_0000..=0x20_0006 => self.palette.word_w(((a - 0x20_0000) >> 1) as usize, data),
                0x30_0000..=0x30_000E => {
                    self.write_ioc(((a - 0x30_0000) >> 1) as usize, data, mask, false);
                }
                0x32_0000 if (mask & 0x00FF) != 0 => self.write_syt(false, lo),
                0x32_0002 if (mask & 0x00FF) != 0 => self.write_syt(true, lo),
                0x80_0000..=0x80_FFFE => {
                    self.scn0.ram_w(((a - 0x80_0000) >> 1) as usize, data, mask)
                }
                0x82_0000..=0x82_000E => {
                    self.scn0.ctrl_w(((a - 0x82_0000) >> 1) as usize, data, mask)
                }
                0x90_0000..=0x90_FFFE => self.write_spriteram((a - 0x90_0000) as usize, data, mask),
                _ => {}
            },
            F2Machine::Dondokod | F2Machine::Cameltry | F2Machine::Cameltrya => match a {
                0x10_0000..=0x10_FFFE => self.write_ram_word((a - 0x10_0000) as usize, data, mask),
                0x20_0000..=0x20_1FFE => {
                    self.palette.direct_w(((a - 0x20_0000) >> 1) as usize, data, mask);
                }
                0x30_0000..=0x30_000E => {
                    self.write_ioc(((a - 0x30_0000) >> 1) as usize, data, mask, false);
                }
                0x32_0000 if (mask & 0xFF00) != 0 => self.write_syt(false, hi),
                0x32_0002 if (mask & 0xFF00) != 0 => self.write_syt(true, hi),
                0x80_0000..=0x81_3FFE => {
                    self.scn0.ram_w(((a - 0x80_0000) >> 1) as usize, data, mask)
                }
                0x82_0000..=0x82_000E => {
                    self.scn0.ctrl_w(((a - 0x82_0000) >> 1) as usize, data, mask)
                }
                0x90_0000..=0x90_FFFE => self.write_spriteram((a - 0x90_0000) as usize, data, mask),
                0xA0_0000..=0xA0_1FFE => {
                    if let Some(r) = &mut self.roz {
                        r.ram_w(((a - 0xA0_0000) >> 1) as usize, data, mask);
                    }
                }
                0xA0_2000..=0xA0_200E => {
                    if let Some(r) = &mut self.roz {
                        r.ctrl_w(((a - 0xA0_2000) >> 1) as usize, data, mask);
                    }
                }
                0xB0_0000..=0xB0_001E | 0xD0_0000..=0xD0_001E if (mask & 0x00FF) != 0 => {
                    self.pri.write(((a & 0x1E) >> 1) as usize, lo);
                }
                _ => {}
            },
            F2Machine::Megab => match a {
                0x10_0000 if (mask & 0xFF00) != 0 => self.write_syt(false, hi),
                0x10_0002 if (mask & 0xFF00) != 0 => self.write_syt(true, hi),
                0x12_0000..=0x12_000E => {
                    self.write_ioc(((a - 0x12_0000) >> 1) as usize, data, mask, false);
                }
                0x18_0000..=0x18_07FE if (mask & 0x00FF) != 0 => {
                    if let Some(c) = &mut self.cchip {
                        c.mem68_w(((a - 0x18_0000) >> 1) as usize, lo);
                    }
                }
                0x18_0800..=0x18_0FFE if (mask & 0x00FF) != 0 => {
                    if let Some(c) = &mut self.cchip {
                        c.asic68_w(((a - 0x18_0800) >> 1) as usize, lo);
                    }
                }
                0x20_0000..=0x20_FFFE => self.write_ram_word((a - 0x20_0000) as usize, data, mask),
                0x30_0000..=0x30_1FFE => {
                    self.palette.direct_w(((a - 0x30_0000) >> 1) as usize, data, mask);
                }
                0x40_0000..=0x40_001E if (mask & 0x00FF) != 0 => {
                    self.pri.write(((a - 0x40_0000) >> 1) as usize, lo);
                }
                0x60_0000..=0x60_FFFE => {
                    self.scn0.ram_w(((a - 0x60_0000) >> 1) as usize, data, mask)
                }
                0x62_0000..=0x62_000E => {
                    self.scn0.ctrl_w(((a - 0x62_0000) >> 1) as usize, data, mask)
                }
                0x80_0000..=0x80_FFFE => self.write_spriteram((a - 0x80_0000) as usize, data, mask),
                _ => {}
            },
            F2Machine::Thundfox => match a {
                0x10_0000..=0x10_1FFE => {
                    self.palette.direct_w(((a - 0x10_0000) >> 1) as usize, data, mask);
                }
                0x20_0000..=0x20_000E => {
                    self.write_ioc(((a - 0x20_0000) >> 1) as usize, data, mask, false);
                }
                0x22_0000 if (mask & 0xFF00) != 0 => self.write_syt(false, hi),
                0x22_0002 if (mask & 0xFF00) != 0 => self.write_syt(true, hi),
                0x30_0000..=0x30_FFFE => self.write_ram_word((a - 0x30_0000) as usize, data, mask),
                0x40_0000..=0x40_FFFE => {
                    self.scn0.ram_w(((a - 0x40_0000) >> 1) as usize, data, mask)
                }
                0x42_0000..=0x42_000E => {
                    self.scn0.ctrl_w(((a - 0x42_0000) >> 1) as usize, data, mask)
                }
                0x50_0000..=0x50_FFFE => {
                    if let Some(s) = &mut self.scn1 {
                        s.ram_w(((a - 0x50_0000) >> 1) as usize, data, mask);
                    }
                }
                0x52_0000..=0x52_000E => {
                    if let Some(s) = &mut self.scn1 {
                        s.ctrl_w(((a - 0x52_0000) >> 1) as usize, data, mask);
                    }
                }
                0x60_0000..=0x60_FFFE => self.write_spriteram((a - 0x60_0000) as usize, data, mask),
                0x80_0000..=0x80_001E if (mask & 0xFF00) != 0 => {
                    self.pri.write(((a - 0x80_0000) >> 1) as usize, hi);
                }
                _ => {}
            },
            F2Machine::Qtorimon => match a {
                0x10_0000..=0x10_FFFE => self.write_ram_word((a - 0x10_0000) as usize, data, mask),
                0x20_0000..=0x20_0006 => self.palette.word_w(((a - 0x20_0000) >> 1) as usize, data),
                0x50_0000..=0x50_000E => {
                    self.write_ioc(((a - 0x50_0000) >> 1) as usize, data, mask, false);
                }
                0x60_0000 if (mask & 0xFF00) != 0 => self.write_syt(false, hi),
                0x60_0002 if (mask & 0xFF00) != 0 => self.write_syt(true, hi),
                0x80_0000..=0x80_FFFE => {
                    self.scn0.ram_w(((a - 0x80_0000) >> 1) as usize, data, mask)
                }
                0x82_0000..=0x82_000E => {
                    self.scn0.ctrl_w(((a - 0x82_0000) >> 1) as usize, data, mask)
                }
                0x90_0000..=0x90_FFFE => self.write_spriteram((a - 0x90_0000) as usize, data, mask),
                _ => {}
            },
            F2Machine::Liquidk => match a {
                0x10_0000..=0x10_FFFE => self.write_ram_word((a - 0x10_0000) as usize, data, mask),
                0x20_0000..=0x20_1FFE => {
                    self.palette.direct_w(((a - 0x20_0000) >> 1) as usize, data, mask);
                }
                0x30_0000..=0x30_000E => {
                    self.write_ioc(((a - 0x30_0000) >> 1) as usize, data, mask, false);
                }
                0x32_0000 if (mask & 0x00FF) != 0 => self.write_syt(false, lo),
                0x32_0002 if (mask & 0x00FF) != 0 => self.write_syt(true, lo),
                0x80_0000..=0x80_FFFE => {
                    self.scn0.ram_w(((a - 0x80_0000) >> 1) as usize, data, mask)
                }
                0x82_0000..=0x82_000E => {
                    self.scn0.ctrl_w(((a - 0x82_0000) >> 1) as usize, data, mask)
                }
                0x90_0000..=0x90_FFFE => self.write_spriteram((a - 0x90_0000) as usize, data, mask),
                0xB0_0000..=0xB0_001E if (mask & 0x00FF) != 0 => {
                    self.pri.write(((a - 0xB0_0000) >> 1) as usize, lo);
                }
                _ => {}
            },
            F2Machine::Quizhq => match a {
                0x10_0000..=0x10_FFFE => self.write_ram_word((a - 0x10_0000) as usize, data, mask),
                0x20_0000..=0x20_0006 => self.palette.word_w(((a - 0x20_0000) >> 1) as usize, data),
                0x60_0000 if (mask & 0x00FF) != 0 => self.write_syt(false, lo),
                0x60_0002 if (mask & 0x00FF) != 0 => self.write_syt(true, lo),
                0x80_0000..=0x80_FFFE => {
                    self.scn0.ram_w(((a - 0x80_0000) >> 1) as usize, data, mask)
                }
                0x82_0000..=0x82_000E => {
                    self.scn0.ctrl_w(((a - 0x82_0000) >> 1) as usize, data, mask)
                }
                0x90_0000..=0x90_FFFE => self.write_spriteram((a - 0x90_0000) as usize, data, mask),
                _ => {}
            },
            F2Machine::Ssi => match a {
                0x10_0000..=0x10_000E => {
                    self.write_ioc(((a - 0x10_0000) >> 1) as usize, data, mask, false);
                }
                0x20_0000..=0x20_FFFE => self.write_ram_word((a - 0x20_0000) as usize, data, mask),
                0x30_0000..=0x30_1FFE => {
                    self.palette.direct_w(((a - 0x30_0000) >> 1) as usize, data, mask);
                }
                0x40_0000 if (mask & 0xFF00) != 0 => self.write_syt(false, hi),
                0x40_0002 if (mask & 0xFF00) != 0 => self.write_syt(true, hi),
                0x60_0000..=0x60_FFFE => {
                    self.scn0.ram_w(((a - 0x60_0000) >> 1) as usize, data, mask)
                }
                0x62_0000..=0x62_000E => {
                    self.scn0.ctrl_w(((a - 0x62_0000) >> 1) as usize, data, mask)
                }
                0x80_0000..=0x80_FFFE => self.write_spriteram((a - 0x80_0000) as usize, data, mask),
                _ => {}
            },
            F2Machine::Gunfront => match a {
                0x10_0000..=0x10_FFFE => self.write_ram_word((a - 0x10_0000) as usize, data, mask),
                0x20_0000..=0x20_1FFE => {
                    self.palette.direct_w(((a - 0x20_0000) >> 1) as usize, data, mask);
                }
                0x30_0000..=0x30_000E => {
                    self.write_ioc(((a - 0x30_0000) >> 1) as usize, data, mask, true);
                }
                0x32_0000 if (mask & 0xFF00) != 0 => self.write_syt(false, hi),
                0x32_0002 if (mask & 0xFF00) != 0 => self.write_syt(true, hi),
                0x80_0000..=0x80_FFFE => {
                    self.scn0.ram_w(((a - 0x80_0000) >> 1) as usize, data, mask)
                }
                0x82_0000..=0x82_000E => {
                    self.scn0.ctrl_w(((a - 0x82_0000) >> 1) as usize, data, mask)
                }
                0x90_0000..=0x90_FFFE => self.write_spriteram((a - 0x90_0000) as usize, data, mask),
                0xB0_0000..=0xB0_001E if (mask & 0x00FF) != 0 => {
                    self.pri.write(((a - 0xB0_0000) >> 1) as usize, lo);
                }
                _ => {}
            },
            F2Machine::Growl | F2Machine::Solfigtr => match a {
                0x10_0000..=0x10_FFFE => self.write_ram_word((a - 0x10_0000) as usize, data, mask),
                0x20_0000..=0x20_1FFE => {
                    self.palette.direct_w(((a - 0x20_0000) >> 1) as usize, data, mask);
                }
                0x40_0000 if (mask & 0xFF00) != 0 => self.write_syt(false, hi),
                0x40_0002 if (mask & 0xFF00) != 0 => self.write_syt(true, hi),
                0x50_0000..=0x50_000E => self.spritebank_w(((a - 0x50_0000) >> 1) as usize, data),
                0x80_0000..=0x80_FFFE => {
                    self.scn0.ram_w(((a - 0x80_0000) >> 1) as usize, data, mask)
                }
                0x82_0000..=0x82_000E => {
                    self.scn0.ctrl_w(((a - 0x82_0000) >> 1) as usize, data, mask)
                }
                0x90_0000..=0x90_FFFE => self.write_spriteram((a - 0x90_0000) as usize, data, mask),
                0xB0_0000..=0xB0_001E if (mask & 0x00FF) != 0 => {
                    self.pri.write(((a - 0xB0_0000) >> 1) as usize, lo);
                }
                _ => {}
            },
            F2Machine::Mjnquest => match a {
                0x11_0000..=0x11_FFFE => {
                    let i = (a - 0x11_0000) as usize;
                    if (mask & 0xFF00) != 0 {
                        self.sram[i] = hi;
                    }
                    if (mask & 0x00FF) != 0 {
                        self.sram[i + 1] = lo;
                    }
                }
                0x12_0000..=0x12_FFFE => self.write_ram_word((a - 0x12_0000) as usize, data, mask),
                0x20_0000..=0x20_0006 => self.palette.word_w(((a - 0x20_0000) >> 1) as usize, data),
                0x32_0000 => self.mjnquest_input = lo,
                0x36_0000 if (mask & 0xFF00) != 0 => self.write_syt(false, hi),
                0x36_0002 if (mask & 0xFF00) != 0 => self.write_syt(true, hi),
                0x38_0000 if (mask & 0x00FF) != 0 => {
                    self.scn0.tile_bank_hi = u32::from(lo & 1) << 15;
                }
                0x40_0000..=0x40_FFFE => {
                    self.scn0.ram_w(((a - 0x40_0000) >> 1) as usize, data, mask)
                }
                0x42_0000..=0x42_000E => {
                    self.scn0.ctrl_w(((a - 0x42_0000) >> 1) as usize, data, mask)
                }
                0x50_0000..=0x50_FFFE => self.write_spriteram((a - 0x50_0000) as usize, data, mask),
                _ => {}
            },
            F2Machine::Footchmp
            | F2Machine::Hthero
            | F2Machine::Deadconx
            | F2Machine::Deadconxj => match a {
                0x10_0000..=0x10_FFFE => {
                    self.write_ram_word((a - 0x10_0000) as usize, data, mask);
                }
                0x20_0000..=0x20_FFFE => {
                    self.write_spriteram((a - 0x20_0000) as usize, data, mask);
                }
                0x30_0000..=0x30_000E => {
                    self.spritebank_w(((a - 0x30_0000) >> 1) as usize, data);
                }
                0x40_0000..=0x40_FFFE => {
                    if let Some(s) = &mut self.scp {
                        s.ram_w(((a - 0x40_0000) >> 1) as usize, data, mask);
                    }
                }
                0x43_0000..=0x43_002E => {
                    if let Some(s) = &mut self.scp {
                        s.ctrl_w(((a - 0x43_0000) >> 1) as usize, data, mask);
                    }
                }
                0x50_0000..=0x50_001E if (mask & 0x00FF) != 0 => {
                    self.pri.write(((a - 0x50_0000) >> 1) as usize, lo);
                }
                0x60_0000..=0x60_1FFE => {
                    self.palette.direct_w(((a - 0x60_0000) >> 1) as usize, data, mask);
                }
                0x70_0000..=0x70_001E if (mask & 0x00FF) != 0 => {
                    self.te7750_latch[((a - 0x70_0000) >> 1) as usize & 15] = lo;
                }
                0xA0_0000 => {
                    let is_hi = matches!(self.machine, F2Machine::Deadconx | F2Machine::Deadconxj);
                    if is_hi && (mask & 0xFF00) != 0 {
                        self.write_syt(false, hi);
                    } else if !is_hi && (mask & 0x00FF) != 0 {
                        self.write_syt(false, lo);
                    }
                }
                0xA0_0002 => {
                    let is_hi = matches!(self.machine, F2Machine::Deadconx | F2Machine::Deadconxj);
                    if is_hi && (mask & 0xFF00) != 0 {
                        self.write_syt(true, hi);
                    } else if !is_hi && (mask & 0x00FF) != 0 {
                        self.write_syt(true, lo);
                    }
                }
                _ => {}
            },
            F2Machine::Koshien => match a {
                0x10_0000..=0x10_FFFE => self.write_ram_word((a - 0x10_0000) as usize, data, mask),
                0x20_0000..=0x20_1FFE => {
                    self.palette.direct_w(((a - 0x20_0000) >> 1) as usize, data, mask);
                }
                0x30_0000..=0x30_000E => {
                    self.write_ioc(((a - 0x30_0000) >> 1) as usize, data, mask, false);
                }
                0x32_0000 if (mask & 0xFF00) != 0 => self.write_syt(false, hi),
                0x32_0002 if (mask & 0xFF00) != 0 => self.write_syt(true, hi),
                0x80_0000..=0x80_FFFE => {
                    self.scn0.ram_w(((a - 0x80_0000) >> 1) as usize, data, mask)
                }
                0x82_0000..=0x82_000E => {
                    self.scn0.ctrl_w(((a - 0x82_0000) >> 1) as usize, data, mask)
                }
                0x90_0000..=0x90_FFFE => self.write_spriteram((a - 0x90_0000) as usize, data, mask),
                0xA2_0000 => self.koshien_spritebank_w(data),
                0xB0_0000..=0xB0_001E if (mask & 0xFF00) != 0 => {
                    self.pri.write(((a - 0xB0_0000) >> 1) as usize, hi);
                }
                _ => {}
            },
            F2Machine::Yuyugogo => match a {
                0x20_0000..=0x20_000E => {
                    self.write_ioc(((a - 0x20_0000) >> 1) as usize, data, mask, false);
                }
                0x40_0000 if (mask & 0xFF00) != 0 => self.write_syt(false, hi),
                0x40_0002 if (mask & 0xFF00) != 0 => self.write_syt(true, hi),
                0x80_0000..=0x80_FFFE => {
                    self.scn0.ram_w(((a - 0x80_0000) >> 1) as usize, data, mask)
                }
                0x82_0000..=0x82_000E => {
                    self.scn0.ctrl_w(((a - 0x82_0000) >> 1) as usize, data, mask)
                }
                0x90_0000..=0x90_FFFE => self.write_spriteram((a - 0x90_0000) as usize, data, mask),
                0xA0_0000..=0xA0_1FFE => {
                    self.palette.direct_w(((a - 0xA0_0000) >> 1) as usize, data, mask);
                }
                0xB0_0000..=0xB1_0FFE => self.write_ram_word((a - 0xB0_0000) as usize, data, mask),
                0xC0_0000..=0xC0_1FFE => {
                    let idx = ((a - 0xC0_0000) >> 1) as usize;
                    if idx < 0x800 {
                        self.sprite_ext[idx] = (self.sprite_ext[idx] & !mask) | (data & mask);
                    }
                }
                _ => {}
            },
            F2Machine::Ninjak => match a {
                0x10_0000..=0x10_FFFE => self.write_ram_word((a - 0x10_0000) as usize, data, mask),
                0x20_0000..=0x20_1FFE => {
                    self.palette.direct_w(((a - 0x20_0000) >> 1) as usize, data, mask);
                }
                0x30_0000..=0x30_001E if (mask & 0xFF00) != 0 => {
                    self.te7750_latch[((a - 0x30_0000) >> 1) as usize & 15] = hi;
                }
                0x40_0000 if (mask & 0xFF00) != 0 => self.write_syt(false, hi),
                0x40_0002 if (mask & 0xFF00) != 0 => self.write_syt(true, hi),
                0x60_0000..=0x60_000E => self.spritebank_w(((a - 0x60_0000) >> 1) as usize, data),
                0x80_0000..=0x80_FFFE => {
                    self.scn0.ram_w(((a - 0x80_0000) >> 1) as usize, data, mask)
                }
                0x82_0000..=0x82_000E => {
                    self.scn0.ctrl_w(((a - 0x82_0000) >> 1) as usize, data, mask)
                }
                0x90_0000..=0x90_FFFE => self.write_spriteram((a - 0x90_0000) as usize, data, mask),
                0xB0_0000..=0xB0_001E if (mask & 0x00FF) != 0 => {
                    self.pri.write(((a - 0xB0_0000) >> 1) as usize, lo);
                }
                _ => {}
            },
            F2Machine::Qzquest | F2Machine::Qzchikyu => match a {
                0x20_0000..=0x20_000E => {
                    self.write_ioc(((a - 0x20_0000) >> 1) as usize, data, mask, false);
                }
                0x30_0000 if (mask & 0x00FF) != 0 => self.write_syt(false, lo),
                0x30_0002 if (mask & 0x00FF) != 0 => self.write_syt(true, lo),
                0x40_0000..=0x40_1FFE => {
                    self.palette.direct_w(((a - 0x40_0000) >> 1) as usize, data, mask);
                }
                0x50_0000..=0x50_FFFE => self.write_ram_word((a - 0x50_0000) as usize, data, mask),
                0x60_0000..=0x60_FFFE => self.write_spriteram((a - 0x60_0000) as usize, data, mask),
                0x70_0000..=0x70_FFFE => {
                    self.scn0.ram_w(((a - 0x70_0000) >> 1) as usize, data, mask)
                }
                0x72_0000..=0x72_000E => {
                    self.scn0.ctrl_w(((a - 0x72_0000) >> 1) as usize, data, mask)
                }
                _ => {}
            },
            F2Machine::Pulirula | F2Machine::Driftout | F2Machine::Driveout => match a {
                0x20_0000 if (mask & 0xFF00) != 0 => self.write_syt(false, hi),
                0x20_0002 if (mask & 0xFF00) != 0 => self.write_syt(true, hi),
                0x30_0000..=0x30_FFFE => self.write_ram_word((a - 0x30_0000) as usize, data, mask),
                0x40_0000..=0x40_1FFE => {
                    if let Some(r) = &mut self.roz {
                        r.ram_w(((a - 0x40_0000) >> 1) as usize, data, mask);
                    }
                }
                0x40_2000..=0x40_200E => {
                    if let Some(r) = &mut self.roz {
                        r.ctrl_w(((a - 0x40_2000) >> 1) as usize, data, mask);
                    }
                }
                0x60_0000..=0x60_3FFE => {
                    let idx = ((a - 0x60_0000) >> 1) as usize;
                    if idx < 0x800 {
                        self.sprite_ext[idx] = (self.sprite_ext[idx] & !mask) | (data & mask);
                    }
                }
                0x70_0000..=0x70_1FFE => {
                    self.palette.direct_w(((a - 0x70_0000) >> 1) as usize, data, mask);
                }
                0x80_0000..=0x80_FFFE => {
                    self.scn0.ram_w(((a - 0x80_0000) >> 1) as usize, data, mask)
                }
                0x82_0000..=0x82_000E => {
                    self.scn0.ctrl_w(((a - 0x82_0000) >> 1) as usize, data, mask)
                }
                0x90_0000..=0x90_FFFE => self.write_spriteram((a - 0x90_0000) as usize, data, mask),
                0xA0_0000..=0xA0_001E if (mask & 0xFF00) != 0 => {
                    self.pri.write(((a - 0xA0_0000) >> 1) as usize, hi);
                }
                0xB0_0000..=0xB0_000E => {
                    self.write_ioc(((a - 0xB0_0000) >> 1) as usize, data, mask, false);
                }
                _ => {}
            },
            F2Machine::Metalb => match a {
                0x10_0000..=0x10_FFFE => self.write_ram_word((a - 0x10_0000) as usize, data, mask),
                0x30_0000..=0x30_FFFE => self.write_spriteram((a - 0x30_0000) as usize, data, mask),
                0x50_0000..=0x50_FFFE => {
                    if let Some(s) = &mut self.scp {
                        s.ram_w(((a - 0x50_0000) >> 1) as usize, data, mask);
                    }
                }
                0x53_0000..=0x53_002E => {
                    if let Some(s) = &mut self.scp {
                        s.ctrl_w(((a - 0x53_0000) >> 1) as usize, data, mask);
                    }
                }
                0x60_0000..=0x60_001E if (mask & 0x00FF) != 0 => {
                    self.pri.write(((a - 0x60_0000) >> 1) as usize, lo);
                }
                0x70_0000..=0x70_3FFE => {
                    self.palette.direct_w(((a - 0x70_0000) >> 1) as usize, data, mask);
                }
                0x80_0000..=0x80_000E => {
                    self.write_ioc(((a - 0x80_0000) >> 1) as usize, data, mask, true);
                }
                0x90_0000 if (mask & 0xFF00) != 0 => self.write_syt(false, hi),
                0x90_0002 if (mask & 0xFF00) != 0 => self.write_syt(true, hi),
                _ => {}
            },
            F2Machine::Yesnoj => match a {
                0x20_0000..=0x20_FFFE => self.write_ram_word((a - 0x20_0000) as usize, data, mask),
                0x40_0000..=0x40_FFFE => self.write_spriteram((a - 0x40_0000) as usize, data, mask),
                0x50_0000..=0x50_FFFE => {
                    self.scn0.ram_w(((a - 0x50_0000) >> 1) as usize, data, mask)
                }
                0x52_0000..=0x52_000E => {
                    self.scn0.ctrl_w(((a - 0x52_0000) >> 1) as usize, data, mask)
                }
                0x60_0000..=0x60_1FFE => {
                    self.palette.direct_w(((a - 0x60_0000) >> 1) as usize, data, mask);
                }
                0x70_0000..=0x70_001E if (mask & 0x00FF) != 0 => {
                    self.rtc_ram[((a - 0x70_0000) >> 1) as usize & 15] = lo;
                }
                0x80_0000 if (mask & 0xFF00) != 0 => self.write_syt(false, hi),
                0x80_0002 if (mask & 0xFF00) != 0 => self.write_syt(true, hi),
                _ => {}
            },
            F2Machine::Dinorex => match a {
                0x30_0000..=0x30_000E => {
                    self.write_ioc(((a - 0x30_0000) >> 1) as usize, data, mask, false);
                }
                0x40_0000..=0x40_0FFE => {
                    let idx = ((a - 0x40_0000) >> 1) as usize;
                    if idx < 0x800 {
                        self.sprite_ext[idx] = (self.sprite_ext[idx] & !mask) | (data & mask);
                    }
                }
                0x50_0000..=0x50_1FFE => {
                    self.palette.direct_w(((a - 0x50_0000) >> 1) as usize, data, mask);
                }
                0x60_0000..=0x60_FFFE => self.write_ram_word((a - 0x60_0000) as usize, data, mask),
                0x70_0000..=0x70_001E if (mask & 0x00FF) != 0 => {
                    self.pri.write(((a - 0x70_0000) >> 1) as usize, lo);
                }
                0x80_0000..=0x80_FFFE => self.write_spriteram((a - 0x80_0000) as usize, data, mask),
                0x90_0000..=0x90_FFFE => {
                    self.scn0.ram_w(((a - 0x90_0000) >> 1) as usize, data, mask)
                }
                0x92_0000..=0x92_000E => {
                    self.scn0.ctrl_w(((a - 0x92_0000) >> 1) as usize, data, mask)
                }
                0xA0_0000 if (mask & 0xFF00) != 0 => self.write_syt(false, hi),
                0xA0_0002 if (mask & 0xFF00) != 0 => self.write_syt(true, hi),
                _ => {}
            },
            F2Machine::Qjinsei => match a {
                0x20_0000 if (mask & 0xFF00) != 0 => self.write_syt(false, hi),
                0x20_0002 if (mask & 0xFF00) != 0 => self.write_syt(true, hi),
                0x30_0000..=0x30_FFFE => self.write_ram_word((a - 0x30_0000) as usize, data, mask),
                0x60_0000..=0x60_3FFE => {
                    let idx = ((a - 0x60_0000) >> 1) as usize;
                    if idx < 0x800 {
                        self.sprite_ext[idx] = (self.sprite_ext[idx] & !mask) | (data & mask);
                    }
                }
                0x70_0000..=0x70_1FFE => {
                    self.palette.direct_w(((a - 0x70_0000) >> 1) as usize, data, mask);
                }
                0x80_0000..=0x80_FFFE => {
                    self.scn0.ram_w(((a - 0x80_0000) >> 1) as usize, data, mask)
                }
                0x82_0000..=0x82_000E => {
                    self.scn0.ctrl_w(((a - 0x82_0000) >> 1) as usize, data, mask)
                }
                0x90_0000..=0x90_FFFE => self.write_spriteram((a - 0x90_0000) as usize, data, mask),
                0xA0_0000..=0xA0_001E if (mask & 0x00FF) != 0 => {
                    self.pri.write(((a - 0xA0_0000) >> 1) as usize, lo);
                }
                0xB0_0000..=0xB0_000E => {
                    self.write_ioc(((a - 0xB0_0000) >> 1) as usize, data, mask, false);
                }
                _ => {}
            },
            F2Machine::Qcrayon => match a {
                0x10_0000..=0x10_FFFE => self.write_ram_word((a - 0x10_0000) as usize, data, mask),
                0x50_0000 if (mask & 0xFF00) != 0 => self.write_syt(false, hi),
                0x50_0002 if (mask & 0xFF00) != 0 => self.write_syt(true, hi),
                0x60_0000..=0x60_3FFE => {
                    let idx = ((a - 0x60_0000) >> 1) as usize;
                    if idx < 0x800 {
                        self.sprite_ext[idx] = (self.sprite_ext[idx] & !mask) | (data & mask);
                    }
                }
                0x70_0000..=0x70_1FFE => {
                    self.palette.direct_w(((a - 0x70_0000) >> 1) as usize, data, mask);
                }
                0x80_0000..=0x80_FFFE => self.write_spriteram((a - 0x80_0000) as usize, data, mask),
                0x90_0000..=0x90_FFFE => {
                    self.scn0.ram_w(((a - 0x90_0000) >> 1) as usize, data, mask)
                }
                0x92_0000..=0x92_000E => {
                    self.scn0.ctrl_w(((a - 0x92_0000) >> 1) as usize, data, mask)
                }
                0xA0_0000..=0xA0_000E => {
                    self.write_ioc(((a - 0xA0_0000) >> 1) as usize, data, mask, false);
                }
                0xB0_0000..=0xB0_001E if (mask & 0x00FF) != 0 => {
                    self.pri.write(((a - 0xB0_0000) >> 1) as usize, lo);
                }
                _ => {}
            },
            F2Machine::Qcrayon2 => match a {
                0x20_0000..=0x20_FFFE => self.write_ram_word((a - 0x20_0000) as usize, data, mask),
                0x30_0000..=0x30_1FFE => {
                    self.palette.direct_w(((a - 0x30_0000) >> 1) as usize, data, mask);
                }
                0x40_0000..=0x40_FFFE => self.write_spriteram((a - 0x40_0000) as usize, data, mask),
                0x50_0000..=0x50_FFFE => {
                    self.scn0.ram_w(((a - 0x50_0000) >> 1) as usize, data, mask)
                }
                0x52_0000..=0x52_000E => {
                    self.scn0.ctrl_w(((a - 0x52_0000) >> 1) as usize, data, mask)
                }
                0x70_0000..=0x70_000E => {
                    self.write_ioc(((a - 0x70_0000) >> 1) as usize, data, mask, false);
                }
                0x90_0000..=0x90_001E if (mask & 0x00FF) != 0 => {
                    self.pri.write(((a - 0x90_0000) >> 1) as usize, lo);
                }
                0xA0_0000 if (mask & 0xFF00) != 0 => self.write_syt(false, hi),
                0xA0_0002 if (mask & 0xFF00) != 0 => self.write_syt(true, hi),
                0xB0_0000..=0xB0_17FE => {
                    let idx = ((a - 0xB0_0000) >> 1) as usize;
                    if idx < 0x800 {
                        self.sprite_ext[idx] = (self.sprite_ext[idx] & !mask) | (data & mask);
                    }
                }
                _ => {}
            },
        }
    }

    // --- Video rendering & F2 sprite engine ---

    fn handle_sprite_buffering(&mut self) {
        if self.prepare_sprites {
            self.spriteram_buffered.copy_from_slice(&self.spriteram);
            self.prepare_sprites = false;
        }
    }

    fn update_sprites_active_area(&mut self) {
        self.spritebank = self.spritebank_buffered;
        self.handle_sprite_buffering();

        if self.sprites_active_area == 0x8000
            && self.spriteram_buffered[(0x8000 + 6) / 2] == 0
            && self.spriteram_buffered[(0x8000 + 10) / 2] == 0
        {
            self.sprites_active_area = 0;
        }

        let mut off = 0usize;
        while off < 0x4000 {
            let offs = off + self.sprites_active_area;
            let w3 = self.spriteram_buffered[(offs + 6) / 2];
            if (w3 & 0x8000) != 0 {
                let w5 = self.spriteram_buffered[(offs + 10) / 2];
                self.sprites_disabled = (w5 & 0x1000) != 0;
                if self.profile.is_footchmp {
                    self.sprites_active_area = 0x8000 * usize::from(w3 & 1);
                } else {
                    self.sprites_active_area = 0x8000 * usize::from(w5 & 1);
                }
                off += 16;
                continue;
            }
            let w2 = self.spriteram_buffered[(offs + 4) / 2];
            if (w2 & 0xF000) == 0xA000 {
                self.sprites_master_scrollx = sext(w2, 12);
                self.sprites_master_scrolly = sext(w3, 12);
            }
            off += 16;
        }
    }

    fn vblank_sprite_buffer(&mut self) {
        self.update_sprites_active_area();
        match self.profile.buf_mode {
            SpriteBufferMode::None => {
                self.prepare_sprites = true;
            }
            SpriteBufferMode::FullDelayed => {
                self.prepare_sprites = false;
                self.spriteram_buffered.copy_from_slice(&self.spriteram);
                self.spriteram_delayed.copy_from_slice(&self.spriteram);
            }
            SpriteBufferMode::PartialDelayed => {
                self.prepare_sprites = false;
                self.spriteram_buffered.copy_from_slice(&self.spriteram_delayed);
                let mut i = 0;
                while i < self.spriteram.len() {
                    self.spriteram_buffered[i] = self.spriteram[i];
                    i += 4;
                }
                self.spriteram_delayed.copy_from_slice(&self.spriteram);
            }
            SpriteBufferMode::PartialDelayedThundfox => {
                self.prepare_sprites = false;
                self.spriteram_buffered.copy_from_slice(&self.spriteram_delayed);
                let mut i = 0;
                while i + 4 < self.spriteram.len() {
                    self.spriteram_buffered[i] = self.spriteram[i];
                    self.spriteram_buffered[i + 1] = self.spriteram[i + 1];
                    self.spriteram_buffered[i + 4] = self.spriteram[i + 4];
                    i += 8;
                }
                self.spriteram_delayed.copy_from_slice(&self.spriteram);
            }
            SpriteBufferMode::PartialDelayedQzchikyu => {
                self.prepare_sprites = false;
                self.spriteram_buffered.copy_from_slice(&self.spriteram_delayed);
                let mut i = 0;
                while i + 7 < self.spriteram.len() {
                    self.spriteram_buffered[i] = self.spriteram[i];
                    self.spriteram_buffered[i + 1] = self.spriteram[i + 1];
                    self.spriteram_buffered[i + 4] = self.spriteram[i + 4];
                    self.spriteram_buffered[i + 5] = self.spriteram[i + 5];
                    self.spriteram_buffered[i + 6] = self.spriteram[i + 6];
                    self.spriteram_buffered[i + 7] = self.spriteram[i + 7];
                    i += 8;
                }
                self.spriteram_delayed.copy_from_slice(&self.spriteram);
            }
        }
    }

    fn draw_sprites(
        &mut self,
        dest: &mut [u16],
        pri_buf: &mut [u8],
        primasks: Option<[u64; 4]>,
        use_mixer: bool,
    ) {
        let mut big_sprite = false;
        let mut last_cont = false;
        let mut y_no = 0i32;
        let mut x_no = 0i32;
        let mut xlatch = 0i32;
        let mut ylatch = 0i32;
        let mut zoomxlatch = 0i32;
        let mut zoomylatch = 0i32;
        let mut scrollx = 0i32;
        let mut scrolly = 0i32;

        let mut disabled = self.sprites_disabled;
        let mut master_scrollx = self.sprites_master_scrollx;
        let mut master_scrolly = self.sprites_master_scrolly;
        let mut area = self.sprites_active_area;

        let mut scroll1x = 0i32;
        let mut scroll1y = 0i32;
        let mut x = 0i32;
        let mut y = 0i32;
        let mut xcurrent = 0i32;
        let mut ycurrent = 0i32;
        let mut color = 0u16;

        let mut f2_x_offset = if self.sprites_flipscreen {
            -self.profile.flip_hide_pixels
        } else {
            self.profile.hide_pixels
        };

        if area == 0x8000
            && self.spriteram_buffered[(0x8000 + 6) / 2] == 0
            && self.spriteram_buffered[(0x8000 + 10) / 2] == 0
        {
            area = 0;
        }

        let mut list = Vec::with_capacity(256);

        let mut off = 0usize;
        while off < 0x4000 {
            let offs = off + area;
            let w0 = self.spriteram_buffered[offs / 2];
            let w1 = self.spriteram_buffered[(offs + 2) / 2];
            let w2 = self.spriteram_buffered[(offs + 4) / 2];
            let w3 = self.spriteram_buffered[(offs + 6) / 2];
            let w4 = self.spriteram_buffered[(offs + 8) / 2];
            let w5 = self.spriteram_buffered[(offs + 10) / 2];
            off += 16;

            if (w3 & 0x8000) != 0 {
                disabled = (w5 & 0x1000) != 0;
                self.sprites_flipscreen = (w5 & 0x2000) != 0;
                f2_x_offset = if self.sprites_flipscreen {
                    -self.profile.flip_hide_pixels
                } else {
                    self.profile.hide_pixels
                };
                area = if self.profile.is_footchmp {
                    0x8000 * usize::from(w3 & 1)
                } else {
                    0x8000 * usize::from(w5 & 1)
                };
                continue;
            }

            if (w2 & 0xF000) == 0xA000 {
                master_scrollx = sext(w2, 12);
                master_scrolly = sext(w3, 12);
            }
            if (w2 & 0xF000) == 0x5000 {
                scroll1x = sext(w2, 12);
                scroll1y = sext(w3, 12);
            }
            if disabled {
                continue;
            }

            let spritecont = (w4 >> 8) as u8;
            if (spritecont & 0x08) != 0 {
                if !big_sprite {
                    xlatch = i32::from(w2 & 0x0FFF);
                    ylatch = i32::from(w3 & 0x0FFF);
                    x_no = 0;
                    y_no = 0;
                    zoomylatch = i32::from((w1 >> 8) & 0xFF);
                    zoomxlatch = i32::from(w1 & 0xFF);
                    big_sprite = true;
                }
            } else if big_sprite {
                last_cont = true;
            }

            if (spritecont & 0x04) == 0 {
                color = w4 & 0xFF;
            }

            if !big_sprite || (spritecont & 0xF0) == 0 {
                if (w2 & 0x8000) != 0 {
                    scrollx = -f2_x_offset - 0x60;
                    scrolly = 0;
                } else if (w2 & 0x4000) != 0 {
                    scrollx = master_scrollx - f2_x_offset - 0x60;
                    scrolly = master_scrolly;
                } else {
                    scrollx = scroll1x + master_scrollx - f2_x_offset - 0x60;
                    scrolly = scroll1y + master_scrolly;
                }
                x = i32::from(w2 & 0x0FFF);
                y = i32::from(w3 & 0x0FFF);
                xcurrent = x;
                ycurrent = y;
            } else {
                if (spritecont & 0x10) == 0 {
                    y = ycurrent;
                } else if (spritecont & 0x20) != 0 {
                    y += 16;
                    y_no += 1;
                }
                if (spritecont & 0x40) == 0 {
                    x = xcurrent;
                } else if (spritecont & 0x80) != 0 {
                    x += 16;
                    y_no = 0;
                    x_no += 1;
                }
            }

            let (zx, zy) = if big_sprite {
                let zoomx = zoomxlatch;
                let zoomy = zoomylatch;
                if zoomx != 0 || zoomy != 0 {
                    x = xlatch + (x_no * (0xFF - zoomx) + 15) / 16;
                    y = ylatch + (y_no * (0xFF - zoomy) + 15) / 16;
                    let w = xlatch + ((x_no + 1) * (0xFF - zoomx) + 15) / 16 - x;
                    let h = ylatch + ((y_no + 1) * (0xFF - zoomy) + 15) / 16 - y;
                    (w, h)
                } else {
                    (16, 16)
                }
            } else {
                let zoomy = i32::from((w1 >> 8) & 0xFF);
                let zoomx = i32::from(w1 & 0xFF);
                ((0x100 - zoomx) / 16, (0x100 - zoomy) / 16)
            };

            if last_cont {
                big_sprite = false;
                last_cont = false;
            }

            let extoffs = if offs >= 0x8000 { offs - 0x4000 } else { offs };
            let ext_word = self.sprite_ext[(extoffs >> 4) & 0x7FF];
            let code = match self.profile.sprite_type {
                1 => usize::from(w0 & 0x3FF) | (usize::from(ext_word & 0x3F) << 10),
                2 => usize::from(w0 & 0xFF) | usize::from(ext_word & 0xFF00),
                3 => usize::from(w0 & 0xFF) | (usize::from(ext_word & 0xFF) << 8),
                _ => {
                    let raw = w0 & 0x1FFF;
                    let bank_idx = usize::from((raw & 0x1C00) >> 10);
                    usize::from(self.spritebank[bank_idx]) + usize::from(raw & 0x3FF)
                }
            };
            if code == 0 || zx <= 0 || zy <= 0 {
                continue;
            }

            let mut flipx = (spritecont & 0x01) != 0;
            let mut flipy = (spritecont & 0x02) != 0;
            let mut curx = sext((x + scrollx) as u16, 12);
            let mut cury = sext((y + scrolly) as u16, 12);

            if self.sprites_flipscreen {
                curx = 320 - curx - zx;
                cury = 256 - cury - zy;
                flipx = !flipx;
                flipy = !flipy;
            }

            let pal_color = if self.sprite_6bpp { color / 4 } else { color };
            let pmask = if use_mixer {
                u64::from((color & 0xC0) >> 6)
            } else if let Some(pm) = primasks {
                pm[usize::from((color & 0xC0) >> 6)]
            } else {
                0
            };

            list.push(F2TempSprite {
                code: code % self.sprite_tile_count,
                color: pal_color,
                flipx,
                flipy,
                x: curx,
                y: cury - VIS_Y,
                zx,
                zy,
                primask: pmask,
            });
        }

        let gran: u16 = if self.sprite_6bpp { 64 } else { 16 };
        let use_pri = use_mixer || primasks.is_some();

        // Draw back-to-front if no priority mask, or front-to-back (reversed) with pri bit 7 guard.
        let iter_rev = use_pri;
        let len = list.len();
        for idx in 0..len {
            let sp = if iter_rev { list[len - 1 - idx] } else { list[idx] };
            let pal_base = sp.color * gran;
            let sw = sp.zx;
            let sh = sp.zy;
            if sw <= 0 || sh <= 0 {
                continue;
            }
            let step_x = (16 << 16) / sw;
            let step_y = (16 << 16) / sh;
            let mut sy_fp = if sp.flipy { (sh - 1) * step_y } else { 0 };
            let dy_fp = if sp.flipy { -step_y } else { step_y };

            for py in 0..sh {
                let sy = sp.y + py;
                if sy >= 0 && sy < SCREEN_H as i32 {
                    let src_y = ((sy_fp >> 16) & 15) as usize;
                    let dst_row = (sy as usize) * SCREEN_W;
                    let mut sx_fp = if sp.flipx { (sw - 1) * step_x } else { 0 };
                    let dx_fp = if sp.flipx { -step_x } else { step_x };
                    for px in 0..sw {
                        let sx = sp.x + px;
                        if sx >= 0 && sx < SCREEN_W as i32 {
                            let src_x = ((sx_fp >> 16) & 15) as usize;
                            let pen = self.sprite_gfx[sp.code * 256 + src_y * 16 + src_x];
                            if pen != 0 {
                                let p_idx = dst_row + (sx as usize);
                                if use_mixer {
                                    let p = pri_buf[p_idx];
                                    if (p & 0x80) == 0 {
                                        let tilemap_pri = if (p & 0x10) != 0 {
                                            self.tilepri[4]
                                        } else if (p & 0x08) != 0 {
                                            self.tilepri[3]
                                        } else if (p & 0x04) != 0 {
                                            self.tilepri[2]
                                        } else if (p & 0x02) != 0 {
                                            self.tilepri[1]
                                        } else if (p & 0x01) != 0 {
                                            self.tilepri[0]
                                        } else {
                                            0
                                        };
                                        let sp_pri = self.spritepri[(sp.primask & 3) as usize];
                                        let out_pen = pal_base + u16::from(pen);
                                        if (self.spriteblendmode & 0xC0) == 0xC0
                                            && sp_pri + 1 == tilemap_pri
                                        {
                                            dest[p_idx] = (out_pen & 0xFFF0) | (dest[p_idx] & 0x0F);
                                        } else if (self.spriteblendmode & 0xC0) == 0xC0
                                            && sp_pri == tilemap_pri + 1
                                        {
                                            if (dest[p_idx] & 0x0F) != 0 {
                                                dest[p_idx] =
                                                    (dest[p_idx] & 0xFFF0) | (out_pen & 0x0F);
                                            } else {
                                                dest[p_idx] = out_pen;
                                            }
                                        } else if (self.spriteblendmode & 0xC0) == 0x80
                                            && sp_pri + 1 == tilemap_pri
                                        {
                                            dest[p_idx] &= 0xFFEF;
                                        } else if (self.spriteblendmode & 0xC0) == 0x80
                                            && sp_pri == tilemap_pri + 1
                                        {
                                            dest[p_idx] = out_pen & 0xFFEF;
                                        } else if sp_pri > tilemap_pri {
                                            dest[p_idx] = out_pen;
                                        }
                                        pri_buf[p_idx] = p | 0x80;
                                    }
                                } else if use_pri {
                                    let p = pri_buf[p_idx];
                                    if (p & 0x80) == 0 {
                                        if ((1u64 << (p & 0x3F)) & sp.primask) == 0 {
                                            dest[p_idx] = pal_base + u16::from(pen);
                                        }
                                        pri_buf[p_idx] = p | 0x80;
                                    }
                                } else {
                                    dest[p_idx] = pal_base + u16::from(pen);
                                }
                            }
                        }
                        sx_fp += dx_fp;
                    }
                }
                sy_fp += dy_fp;
            }
        }
    }

    fn render_frame(&mut self, fb: &mut Framebuffer) {
        self.handle_sprite_buffering();
        let mut indexed = vec![0u16; SCREEN_W * SCREEN_H];
        let mut pri_buf = vec![0u8; SCREEN_W * SCREEN_H];

        match self.profile.video_mode {
            F2VideoMode::Ssi => {
                self.draw_sprites(&mut indexed, &mut pri_buf, None, false);
            }
            F2VideoMode::Yesnoj => {
                self.draw_sprites(&mut indexed, &mut pri_buf, None, false);
                let bot = self.scn0.bottom_layer();
                self.scn0.draw_layer(
                    &mut indexed,
                    &mut pri_buf,
                    SCREEN_W,
                    SCREEN_H,
                    0,
                    VIS_Y,
                    bot,
                    false,
                    0,
                    0xFF,
                );
                self.scn0.draw_layer(
                    &mut indexed,
                    &mut pri_buf,
                    SCREEN_W,
                    SCREEN_H,
                    0,
                    VIS_Y,
                    bot ^ 1,
                    false,
                    0,
                    0xFF,
                );
                self.scn0.draw_layer(
                    &mut indexed,
                    &mut pri_buf,
                    SCREEN_W,
                    SCREEN_H,
                    0,
                    VIS_Y,
                    2,
                    false,
                    0,
                    0xFF,
                );
            }
            F2VideoMode::Standard => {
                let bot = self.scn0.bottom_layer();
                self.scn0.draw_layer(
                    &mut indexed,
                    &mut pri_buf,
                    SCREEN_W,
                    SCREEN_H,
                    0,
                    VIS_Y,
                    bot,
                    false,
                    0,
                    0xFF,
                );
                self.scn0.draw_layer(
                    &mut indexed,
                    &mut pri_buf,
                    SCREEN_W,
                    SCREEN_H,
                    0,
                    VIS_Y,
                    bot ^ 1,
                    false,
                    0,
                    0xFF,
                );
                self.draw_sprites(&mut indexed, &mut pri_buf, None, false);
                self.scn0.draw_layer(
                    &mut indexed,
                    &mut pri_buf,
                    SCREEN_W,
                    SCREEN_H,
                    0,
                    VIS_Y,
                    2,
                    false,
                    0,
                    0xFF,
                );
            }
            F2VideoMode::Pri => {
                let l0 = self.scn0.bottom_layer();
                let l1 = l0 ^ 1;
                let l2 = 2usize;
                self.tilepri[l0] = self.pri.read(5) & 0x0F;
                self.tilepri[l1] = self.pri.read(5) >> 4;
                self.tilepri[l2] = self.pri.read(4) >> 4;
                self.spritepri[0] = self.pri.read(6) & 0x0F;
                self.spritepri[1] = self.pri.read(6) >> 4;
                self.spritepri[2] = self.pri.read(7) & 0x0F;
                self.spritepri[3] = self.pri.read(7) >> 4;
                self.spriteblendmode = self.pri.read(0) & 0xC0;

                self.scn0.draw_layer(
                    &mut indexed,
                    &mut pri_buf,
                    SCREEN_W,
                    SCREEN_H,
                    0,
                    VIS_Y,
                    l0,
                    false,
                    1,
                    0xFF,
                );
                self.scn0.draw_layer(
                    &mut indexed,
                    &mut pri_buf,
                    SCREEN_W,
                    SCREEN_H,
                    0,
                    VIS_Y,
                    l1,
                    false,
                    2,
                    0xFF,
                );
                self.scn0.draw_layer(
                    &mut indexed,
                    &mut pri_buf,
                    SCREEN_W,
                    SCREEN_H,
                    0,
                    VIS_Y,
                    l2,
                    false,
                    4,
                    0xFF,
                );
                self.draw_sprites(&mut indexed, &mut pri_buf, None, true);
            }
            F2VideoMode::PriRoz => {
                let roz_base_color = u16::from(self.pri.read(1) & 0x3F) << 2;
                let roz_sel = usize::from((self.pri.read(1) & 0xC0) >> 6);
                let rozpri = (self.pri.read(8 + roz_sel / 2) >> (4 * (roz_sel & 1))) & 0x0F;

                let l0 = self.scn0.bottom_layer();
                let l1 = l0 ^ 1;
                let layers = [l0, l1, 2];
                let mut tpri = [0u8; 3];
                tpri[l0] = self.pri.read(5) & 0x0F;
                tpri[l1] = self.pri.read(5) >> 4;
                tpri[2] = self.pri.read(4) >> 4;

                self.spritepri[0] = self.pri.read(6) & 0x0F;
                self.spritepri[1] = self.pri.read(6) >> 4;
                self.spritepri[2] = self.pri.read(7) & 0x0F;
                self.spritepri[3] = self.pri.read(7) >> 4;
                self.spriteblendmode = self.pri.read(0) & 0xC0;

                let mut drawn = 0usize;
                for p in 0..16u8 {
                    if rozpri == p && drawn < 5 {
                        if let Some(roz) = &self.roz {
                            roz.zoom_draw(
                                &mut indexed,
                                &mut pri_buf,
                                SCREEN_W,
                                SCREEN_H,
                                0,
                                VIS_Y,
                                self.profile.pivot_xdisp,
                                self.profile.pivot_ydisp,
                                roz_base_color,
                                1 << drawn,
                                0xFF,
                            );
                        }
                        self.tilepri[drawn] = p;
                        drawn += 1;
                    }
                    for &ly in &layers {
                        if tpri[ly] == p && drawn < 5 {
                            self.scn0.draw_layer(
                                &mut indexed,
                                &mut pri_buf,
                                SCREEN_W,
                                SCREEN_H,
                                0,
                                VIS_Y,
                                ly,
                                false,
                                1 << drawn,
                                0xFF,
                            );
                            self.tilepri[drawn] = p;
                            drawn += 1;
                        }
                    }
                }
                self.draw_sprites(&mut indexed, &mut pri_buf, None, true);
            }
            F2VideoMode::Thundfox => {
                let l0a = self.scn0.bottom_layer();
                let l0 = [l0a, l0a ^ 1, 2];
                let l1a = self.scn1.as_ref().map_or(0, Tc0100Scn::bottom_layer);
                let l1 = [l1a, l1a ^ 1, 2];
                // Priorities by layer number, compared by how many layers each chip has drawn
                // (`screen_update_thundfox`).
                let by_layer = |bottom: usize, lo: u8, hi: u8, text: u8| {
                    let mut t = [0u8; 3];
                    t[bottom] = lo;
                    t[bottom ^ 1] = hi;
                    t[2] = text;
                    t
                };
                let tp0 = by_layer(
                    l0a,
                    self.pri.read(5) & 0x0F,
                    self.pri.read(5) >> 4,
                    self.pri.read(4) >> 4,
                );
                let tp1 = by_layer(
                    l1a,
                    self.pri.read(9) & 0x0F,
                    self.pri.read(9) >> 4,
                    self.pri.read(8) >> 4,
                );
                let sp = [
                    self.pri.read(6) & 0x0F,
                    self.pri.read(6) >> 4,
                    self.pri.read(7) & 0x0F,
                    self.pri.read(7) >> 4,
                ];
                let mut d0 = 0usize;
                let mut d1 = 0usize;
                while d0 < 3 || d1 < 3 {
                    let pick0 = d0 < 3 && (d1 >= 3 || tp0[d0] < tp1[d1]);
                    if pick0 {
                        self.scn0.draw_layer(
                            &mut indexed,
                            &mut pri_buf,
                            SCREEN_W,
                            SCREEN_H,
                            0,
                            VIS_Y,
                            l0[d0],
                            false,
                            1 << d0,
                            0xFF,
                        );
                        d0 += 1;
                    } else {
                        if let Some(s1) = &self.scn1 {
                            s1.draw_layer(
                                &mut indexed,
                                &mut pri_buf,
                                SCREEN_W,
                                SCREEN_H,
                                0,
                                VIS_Y,
                                l1[d1],
                                false,
                                1 << (d1 + 3),
                                0xFF,
                            );
                        }
                        d1 += 1;
                    }
                }
                let mut primasks = [0u64; 4];
                for i in 0..4 {
                    if sp[i] < tp0[0] {
                        primasks[i] |= 0xAAAA_AAAA_AAAA_AAAA;
                    }
                    if sp[i] < tp0[1] {
                        primasks[i] |= 0xCCCC_CCCC_CCCC_CCCC;
                    }
                    if sp[i] < tp0[2] {
                        primasks[i] |= 0xF0F0_F0F0_F0F0_F0F0;
                    }
                    if sp[i] < tp1[0] {
                        primasks[i] |= 0xFF00_FF00_FF00_FF00;
                    }
                    if sp[i] < tp1[1] {
                        primasks[i] |= 0xFFFF_0000_FFFF_0000;
                    }
                    if sp[i] < tp1[2] {
                        primasks[i] |= 0xFFFF_FFFF_0000_0000;
                    }
                }
                self.draw_sprites(&mut indexed, &mut pri_buf, Some(primasks), false);
            }
            F2VideoMode::Metalb => {
                if let Some(scp) = &self.scp {
                    let ord = scp.layer_order();
                    let mut inv = [0usize; 4];
                    for (slot, &ly) in ord.iter().enumerate() {
                        inv[ly] = slot;
                    }
                    self.tilepri[inv[0]] = self.pri.read(4) & 0x0F;
                    self.tilepri[inv[1]] = self.pri.read(4) >> 4;
                    self.tilepri[inv[2]] = self.pri.read(5) & 0x0F;
                    self.tilepri[inv[3]] = self.pri.read(5) >> 4;
                    self.tilepri[4] = self.pri.read(9) & 0x0F;
                    self.spritepri[0] = self.pri.read(6) & 0x0F;
                    self.spritepri[1] = self.pri.read(6) >> 4;
                    self.spritepri[2] = self.pri.read(7) & 0x0F;
                    self.spritepri[3] = self.pri.read(7) >> 4;
                    self.spriteblendmode = self.pri.read(0) & 0xC0;

                    for (slot, &ly) in ord.iter().enumerate() {
                        scp.draw_layer(
                            &mut indexed,
                            &mut pri_buf,
                            SCREEN_W,
                            SCREEN_H,
                            0,
                            VIS_Y,
                            ly,
                            false,
                            1 << slot,
                            0xFF,
                        );
                    }
                    scp.draw_layer(
                        &mut indexed,
                        &mut pri_buf,
                        SCREEN_W,
                        SCREEN_H,
                        0,
                        VIS_Y,
                        4,
                        false,
                        16,
                        0xFF,
                    );
                }
                self.draw_sprites(&mut indexed, &mut pri_buf, None, true);
            }
            F2VideoMode::Deadconx => {
                let mut primasks = [0u64; 4];
                if let Some(scp) = &self.scp {
                    let ord = scp.layer_order();
                    let tpri = [
                        self.pri.read(4) >> 4,
                        self.pri.read(5) & 0x0F,
                        self.pri.read(5) >> 4,
                        self.pri.read(4) & 0x0F,
                        self.pri.read(9) >> 4,
                    ];
                    let sp = [
                        self.pri.read(6) & 0x0F,
                        self.pri.read(6) >> 4,
                        self.pri.read(7) & 0x0F,
                        self.pri.read(7) >> 4,
                    ];
                    for (slot, &ly) in ord.iter().enumerate() {
                        scp.draw_layer(
                            &mut indexed,
                            &mut pri_buf,
                            SCREEN_W,
                            SCREEN_H,
                            0,
                            VIS_Y,
                            ly,
                            false,
                            1 << slot,
                            0xFF,
                        );
                    }
                    scp.draw_layer(
                        &mut indexed,
                        &mut pri_buf,
                        SCREEN_W,
                        SCREEN_H,
                        0,
                        VIS_Y,
                        4,
                        false,
                        16,
                        0xFF,
                    );

                    for i in 0..4 {
                        if sp[i] < tpri[ord[0]] {
                            primasks[i] |= 0xAAAA_AAAA_AAAA_AAAA;
                        }
                        if sp[i] < tpri[ord[1]] {
                            primasks[i] |= 0xCCCC_CCCC_CCCC_CCCC;
                        }
                        if sp[i] < tpri[ord[2]] {
                            primasks[i] |= 0xF0F0_F0F0_F0F0_F0F0;
                        }
                        if sp[i] < tpri[ord[3]] {
                            primasks[i] |= 0xFF00_FF00_FF00_FF00;
                        }
                        if sp[i] < tpri[4] {
                            primasks[i] |= 0xFFFF_0000_FFFF_0000;
                        }
                    }
                }
                self.draw_sprites(&mut indexed, &mut pri_buf, Some(primasks), false);
            }
        }

        blit_indexed_to_fb(&indexed, &self.palette, fb);
    }
}

struct F2M68kBus<'a> {
    st: &'a mut F2State,
    /// Raised after a `TC0140SYT` comm access, to end the run there.
    sync: Option<&'a Cell<bool>>,
}

impl F2M68kBus<'_> {
    fn after_access(&mut self) {
        if self.st.sync_req {
            self.st.sync_req = false;
            if let Some(s) = self.sync {
                s.set(true);
            }
        }
    }
}

impl M68kBus for F2M68kBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let w = self.st.read_word(addr & !1);
        self.after_access();
        if (addr & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        let w = self.st.read_word(addr);
        self.after_access();
        w
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        if (addr & 1) == 0 {
            self.st.write_word(addr & !1, u16::from(val) << 8, 0xFF00);
        } else {
            self.st.write_word(addr & !1, u16::from(val), 0x00FF);
        }
        self.after_access();
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.st.write_word(addr, val, 0xFFFF);
        self.after_access();
    }

    fn ipl(&mut self, at: u64) -> u8 {
        self.st.irqs.ipl(at.saturating_sub(4))
    }

    fn ipl_sampled(&mut self, sample: u64, _at: u64) -> u8 {
        self.st.irqs.ipl(sample)
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        self.st.irqs.next(at)
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        self.st.irqs.clear(level);
        None
    }
}

/// Complete Taito F2 System arcade board driver.
pub struct TaitoF2Board {
    desc: &'static RomSetDesc,
    m68k: M68kCpu,
    state: F2State,
    fb: Framebuffer,
    mixer: AudioMixer,
    frame_count: u64,
    audio_sample_rem: u64,
}

impl TaitoF2Board {
    /// Constructs a Taito F2 board from a validated [`LoadedRomSet`].
    ///
    /// # Errors
    /// Returns an error if required ROM regions (`maincpu`, `sprites`) are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let machine = f2_machine_for(rom_set.desc.shortname);
        let profile = F2Profile::for_machine(machine);

        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let extra_rom = rom_set.region("extra").unwrap_or(&[]).to_vec();

        let sprites_raw = rom_set.require_region("sprites")?;
        let (sprite_gfx, sprite_6bpp) = if let Some(hi) = rom_set.region("sprites_hi") {
            (decode_16x16_6bpp_f2(sprites_raw, hi), true)
        } else {
            // `gfx_16x16x4_packed_lsb` (`taito_f2.cpp` `gfx_taitof2`).
            (decode_16x16_4bpp_packed_lsb(sprites_raw), false)
        };
        let sprite_tile_count = (sprite_gfx.len() / 256).max(1);

        let scn0_raw = rom_set.region("tc0100scn_1").unwrap_or(&[]);
        let scn0_gfx = if profile.scn_1bpp {
            decode_8x8_1bpp(scn0_raw)
        } else {
            decode_8x8_4bpp_packed_msb(scn0_raw)
        };
        let mut scn0 = Tc0100Scn::new(scn0_gfx);
        scn0.x_offset = profile.scn0_xoff;
        if machine == F2Machine::Mjnquest {
            scn0.code_mask = 0x7FFF;
        }
        scn0.y_offset = profile.scn0_yoff;
        [scn0.flip_xoffs, scn0.flip_yoffs, scn0.flip_text_xoffs, scn0.flip_text_yoffs] =
            profile.scn0_flip;

        let scn1 = if profile.has_second_scn {
            let raw1 = rom_set.region("tc0100scn_2").unwrap_or(&[]);
            let mut s = Tc0100Scn::new(decode_8x8_4bpp_packed_msb(raw1));
            s.x_offset = profile.scn0_xoff;
            s.y_offset = profile.scn0_yoff;
            [s.flip_xoffs, s.flip_yoffs, s.flip_text_xoffs, s.flip_text_yoffs] = profile.scn0_flip;
            // Thunder Fox's second chip (`taito_f2.cpp`: `SINGLE_VDU`, `set_multiscr_hack(1)`).
            s.multiscrn_xoffs = 1024;
            s.multiscrn_hack = true;
            Some(s)
        } else {
            None
        };

        let scp = if profile.has_tc0480scp {
            let raw = rom_set.region("tc0480scp").unwrap_or(&[]);
            let mut s = Tc0480Scp::new(decode_16x16_4bpp_packed_lsb(raw));
            s.x_offset = profile.scp_xoff;
            s.y_offset = profile.scp_yoff;
            s.text_xoffs = profile.scp_tx_xoff;
            s.col_base = profile.scp_col_base;
            Some(s)
        } else {
            None
        };

        let roz = if profile.has_tc0280grd {
            let raw = rom_set.region("tc0280grd").unwrap_or(&[]);
            Some(Tc0280Grd::new(decode_8x8_4bpp_packed_msb(raw), false))
        } else if profile.has_tc0430grw {
            let raw = rom_set.region("tc0430grw").unwrap_or(&[]);
            Some(Tc0280Grd::new(decode_8x8_4bpp_packed_msb(raw), true))
        } else {
            None
        };

        let audio_rom = rom_set.region("audiocpu").unwrap_or(&[]).to_vec();
        let adpcm_a = rom_set.region("ymsnd:adpcma").unwrap_or(&[]).to_vec();
        let adpcm_b = rom_set.region("ymsnd:adpcmb").unwrap_or(&[]).to_vec();
        let oki_rom = rom_set.region("oki").unwrap_or(&[]).to_vec();

        let mut sound = TaitoZ80Sound::new(
            profile.sound_chip,
            profile.z80_clock_hz,
            profile.synth_clock_hz,
            audio_rom,
            adpcm_a,
            adpcm_b,
            oki_rom,
            profile.has_oki,
            false,
            profile.f2_sound_map,
        );
        sound.configure_oki(profile.oki_clock_hz, profile.oki_pin7_high);

        let pal_shift = if profile.use_tc0110pcr { 1 } else { 0 };
        let palette = Tc0110Pcr::with_entries(profile.pal_entries, pal_shift, profile.pal_format);
        let cchip = if profile.has_cchip { Some(CChipHle::new(CChipGame::Megablst)) } else { None };

        let state = F2State {
            machine,
            profile,
            main_rom,
            extra_rom,
            sprite_gfx,
            sprite_tile_count,
            sprite_6bpp,
            main_ram: vec![0; 0x1_0000],
            sram: vec![0; 0x1_0000],
            spriteram: vec![0; 0x8000],
            spriteram_delayed: vec![0; 0x8000],
            spriteram_buffered: vec![0; 0x8000],
            sprite_ext: vec![0; 0x800],
            palette,
            scn0,
            scn1,
            scp,
            roz,
            pri: Tc0360Pri::new(),
            ioc: Tc0220Ioc::new(),
            cchip,
            sound,
            spritebank: [0, 0x400, 0x800, 0xC00, 0x1000, 0x1400, 0x1800, 0x1C00],
            spritebank_buffered: [0, 0x400, 0x800, 0xC00, 0x1000, 0x1400, 0x1800, 0x1C00],
            sprites_disabled: true,
            sprites_active_area: 0,
            sprites_master_scrollx: 0,
            sprites_master_scrolly: 0,
            sprites_flipscreen: false,
            prepare_sprites: false,
            tilepri: [0; 6],
            spritepri: [0; 4],
            spriteblendmode: 0,
            irqs: crate::m68k::Irqs::default(),
            sync_req: false,
            mjnquest_input: 0,
            te7750_latch: [0; 16],
            rtc_ram: [0; 16],
            paddle: [0; 2],
            input: FrameInput::default(),
            driver_cfg: *config,
            ports: Ports::find(F2_PORTS, &F2_PORT_TAGS, rom_set.desc.shortname)
                .or_else(|| Ports::find(F2_PORTS, &F2_PORT_TAGS, rom_set.desc.parent?)),
        };

        let mut board = Self {
            desc: rom_set.desc,
            m68k: M68kCpu::new(),
            state,
            fb: Framebuffer::new(SCREEN_W as u32, SCREEN_H as u32),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            frame_count: 0,
            audio_sample_rem: 0,
        };
        board.reset();
        Ok(board)
    }

    fn update_paddles(&mut self, input: &FrameInput) {
        let mut d0 = (input.pointer.dx * 2.0) as i32 + input.axis_turn(0, 0, 6);
        if input.pads[0].has(ArcadePad::LEFT) {
            d0 -= 4;
        }
        if input.pads[0].has(ArcadePad::RIGHT) {
            d0 += 4;
        }
        self.state.paddle[0] = self.state.paddle[0].wrapping_add(d0 as u16) & 0x0FFF;
        let mut d1 = input.axis_turn(1, 0, 6);
        if input.pads[1].has(ArcadePad::LEFT) {
            d1 -= 4;
        }
        if input.pads[1].has(ArcadePad::RIGHT) {
            d1 += 4;
        }
        self.state.paddle[1] = self.state.paddle[1].wrapping_add(d1 as u16) & 0x0FFF;
    }
}

impl TaitoF2Board {
    /// Runs the 68000 to `until`; after each `TC0140SYT` comm access the sound CPU catches up to
    /// it (`tc0140syt_device::master_comm_r/w` synchronize).
    fn run_m68k(&mut self, until: u64, clock: u64) {
        let sync = Cell::new(false);
        while self.m68k.cycles() < until {
            sync.set(false);
            {
                let mut bus = F2M68kBus { st: &mut self.state, sync: Some(&sync) };
                crate::trace::run_m68k(&mut self.m68k, &mut bus, until, |_| !sync.get());
            }
            if sync.get() {
                let z80_at = (u128::from(self.m68k.cycles())
                    * u128::from(self.state.profile.z80_clock_hz)
                    / u128::from(clock)) as u64;
                self.state.sound.run_until(z80_at);
            }
        }
    }
}

impl ArcadeDriver for TaitoF2Board {
    /// Drift Out steers with a joystick.
    fn left_stick_is_pad(&self) -> bool {
        matches!(self.rom_set().canonical_parent(), "driftout")
    }

    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        let vid = if self.state.profile.has_tc0480scp {
            "TC0480SCP"
        } else if self.state.profile.has_tc0430grw {
            "TC0100SCN + TC0430GRW"
        } else if self.state.profile.has_tc0280grd {
            "TC0100SCN + TC0280GRD"
        } else if self.state.profile.has_second_scn {
            "2x TC0100SCN"
        } else {
            "TC0100SCN"
        };
        format!(
            "Taito F2 (MC68000 @ {} MHz + Z80 + YM2610 + {vid})",
            self.state.profile.m68k_clock_hz / 1_000_000
        )
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.input = *input;
        self.update_paddles(input);
        self.state.sound.begin_frame(render_audio);

        // 60 Hz, 256 lines (`taito_f2.cpp`); a frame starts at VBLANK (`crate::frame`).
        let speed = u64::from(self.state.driver_cfg.cpu_speed_percent.clamp(25, 400));
        let clock = self.state.profile.m68k_clock_hz * speed / 100;
        let (start, end) = crate::frame::bounds_rate(self.m68k.cycles(), clock, F2_REFRESH_HZ, 1);

        if start >= 0 {
            self.state.vblank_sprite_buffer();
            if self.state.cchip.is_some() {
                let p0 = self.state.read_player(0);
                let p1 = self.state.read_player(1);
                let p2 = self.state.read_in2();
                let da = self.state.read_dswa();
                let db = self.state.read_dswb();
                if let Some(cchip) = &mut self.state.cchip {
                    cchip.vblank_tick(p0, p1, p2, da, db, 0x80, 0x80);
                }
            }
            // IRQ 5 at VBLANK, IRQ 6 from a timer 500 cycles later (`taitof2_state::interrupt`).
            self.state.irqs.raise_on(&mut self.m68k, 5, crate::frame::at(start, 0));
            self.run_m68k(crate::frame::at(start, F2_INT6_DELAY_CYCLES), clock);
            self.state.irqs.raise_on(
                &mut self.m68k,
                6,
                crate::frame::at(start, F2_INT6_DELAY_CYCLES),
            );
        }
        self.run_m68k(end, clock);
        let z80_end = (u128::from(end + 1) * u128::from(self.state.profile.z80_clock_hz)
            / u128::from(clock)) as u64;
        self.state.sound.run_until(z80_end);

        if render_video {
            self.state.render_frame(&mut self.fb);
        }

        // Resample audio frame to 44.1 kHz stereo.
        let num = u64::from(DEFAULT_SAMPLE_RATE) + self.audio_sample_rem;
        let out_frames = (num / F2_REFRESH_HZ) as usize;
        self.audio_sample_rem = num % F2_REFRESH_HZ;
        self.mixer.begin_frame(out_frames);
        if render_audio {
            if !self.state.sound.stereo_buf.is_empty() {
                let gain = match self.state.profile.sound_chip {
                    TaitoSoundChip::Ym2203 => DOUBLE,
                    _ => 256,
                };
                self.mixer.mix_resampled_stereo(&self.state.sound.stereo_buf, gain);
            }
            if !self.state.sound.oki_buf.is_empty() {
                self.mixer
                    .mix_resampled_mono(&self.state.sound.oki_buf, self.state.profile.oki_gain_q8);
            }
        }
        let _ = self.mixer.finish_frame(false);

        self.frame_count = self.frame_count.wrapping_add(1);
    }

    fn reset(&mut self) {
        self.state.reset();
        let mut bus = F2M68kBus { st: &mut self.state, sync: None };
        crate::m68k::reset(&mut self.m68k, &mut bus);
        self.mixer.reset();
        self.frame_count = 0;
        self.audio_sample_rem = 0;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SCREEN_W as u32, height: SCREEN_H as u32, rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.state.driver_cfg = *config;
    }

    fn fast_boot_frames(&self) -> usize {
        120
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TF2B", 3, |io, v| {
            self.m68k.state(io);
            if v >= 3 {
                io.bytes(&mut self.state.main_ram);
            } else {
                // Versions 1 and 2 kept 4 KiB more that nothing addressed.
                let mut old = vec![0u8; 0x1_1000];
                io.bytes(&mut old);
                self.state.main_ram.copy_from_slice(&old[..0x1_0000]);
            }
            io.bytes(&mut self.state.sram);
            state_u16_slice(io, &mut self.state.spriteram);
            state_u16_slice(io, &mut self.state.spriteram_delayed);
            state_u16_slice(io, &mut self.state.spriteram_buffered);
            state_u16_slice(io, &mut self.state.sprite_ext);
            self.state.palette.state(io);
            self.state.scn0.state(io);
            if let Some(s1) = &mut self.state.scn1 {
                s1.state(io);
            }
            if let Some(scp) = &mut self.state.scp {
                scp.state(io);
            }
            if let Some(roz) = &mut self.state.roz {
                roz.state(io);
            }
            self.state.pri.state(io);
            self.state.ioc.state(io);
            if let Some(cchip) = &mut self.state.cchip {
                cchip.state(io);
            }
            self.state.sound.state(io);
            state_u16_slice(io, &mut self.state.spritebank);
            state_u16_slice(io, &mut self.state.spritebank_buffered);
            self.state.sprites_disabled.state(io);
            let mut active_u32 = self.state.sprites_active_area as u32;
            active_u32.state(io);
            if io.loading() {
                self.state.sprites_active_area = active_u32 as usize;
            }
            self.state.sprites_master_scrollx.state(io);
            self.state.sprites_master_scrolly.state(io);
            self.state.sprites_flipscreen.state(io);
            self.state.prepare_sprites.state(io);
            if v >= 2 {
                self.state.irqs.held.state(io);
                for t in &mut self.state.irqs.at {
                    t.state(io);
                }
            } else {
                let mut level = 0u8;
                level.state(io);
                self.state.irqs = crate::m68k::Irqs::default();
                if level != 0 {
                    self.state.irqs.raise(level, 0);
                }
            }
            self.state.mjnquest_input.state(io);
            io.bytes(&mut self.state.te7750_latch);
            io.bytes(&mut self.state.rtc_ram);
            state_u16_slice(io, &mut self.state.paddle);
            self.frame_count.state(io);
            self.audio_sample_rem.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.state.main_ram)
    }
}
