//! Seibu Kaihatsu Raiden dual NEC V30 arcade board driver.
//!
//! Hardware:
//! - Main CPU: NEC V30 @ 10 MHz (8 MHz on `raidenkb`)
//! - Sub CPU: NEC V30 @ 10 MHz (8 MHz on `raidenkb`)
//! - Sound CPU: Z80 @ 3.579545 MHz (SEI80BU encrypted on `raiden`, `raidenj`, `raidenu`, `raident`, `raidenua`)
//! - Audio: YM3812 (OPL2) @ 3.579545 MHz + OKI MSM6295 @ 1 MHz (Pin 7 high)
//! - Video: 256x224 vertical (`Rotate270`), BG/FG 16x16 tilemaps, 8x8 TX layer, 16x16 sprites,
//!   2048-entry `xBGR_444` palette.
//!
//! Reference: MAME `seibu/raiden.cpp` (BSD-3-Clause).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_state::{StateIo, Stateful};
use forge_v30::{Bus as V30Bus, Model as V30Model, V30};

use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

use super::raiden_roms::ROM_SETS;
use super::sei80bu::{decrypt_raiden_main_v30, decrypt_raiden_sub_v30};
use super::seibu_crtc::SeibuCrtc;
use super::seibu_sound::{SeibuFmKind, SeibuSound, SeibuSoundConfig};
use super::sprites::{GfxSheet, decode_raiden1_chars, decode_raiden1_tiles, xbgr444_to_rgba};

const SCREEN_W: usize = 256;
const SCREEN_H: usize = 224;
const VIS_Y0: i32 = 16;
const VBLANK_VEC: u8 = 0xC8 / 4; // 0x32
const Z80_CLOCK_HZ: u32 = 3_579_545;
const OKI_CLOCK_HZ: u32 = 1_000_000;
const REFRESH_HZ: f64 = 59.60;
const SLICES_PER_FRAME: usize = 200;

/// Hardware PCB variant among Raiden sets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RaidenVariant {
    /// Common dedicated PCB with encrypted V30s and SEI80BU encrypted Z80 (`raiden`, `raidenj`, `raidenu`, `raident`).
    StandardEncrypted,
    /// Common dedicated PCB with encrypted V30s and unencrypted Z80 (`raidenk`).
    KoreanPlainSound,
    /// Korean bootleg with 8 MHz V30s and unencrypted Z80 (`raidenkb`).
    KoreanBootleg,
    /// SEI8904 alternate PCB with unencrypted V30s and SEI80BU encrypted Z80 (`raidenua`).
    Sei8904,
    /// Newer hardware with Seibu CRTC, unencrypted V30s, unencrypted Z80 (`raidenb`, `raidenub`).
    NewerCrtc,
}

impl RaidenVariant {
    fn from_shortname(name: &str) -> Self {
        match name {
            "raidenk" => Self::KoreanPlainSound,
            "raidenkb" => Self::KoreanBootleg,
            "raidenua" => Self::Sei8904,
            "raidenb" | "raidenub" => Self::NewerCrtc,
            _ => Self::StandardEncrypted,
        }
    }

    const fn v30_clock_hz(self) -> u32 {
        match self {
            Self::KoreanBootleg => 8_000_000,
            _ => 10_000_000,
        }
    }

    const fn decrypt_v30(self) -> bool {
        matches!(self, Self::StandardEncrypted | Self::KoreanPlainSound | Self::KoreanBootleg)
    }

    const fn encrypted_z80(self) -> bool {
        matches!(self, Self::StandardEncrypted | Self::Sei8904)
    }

    const fn text_scan_cols(self) -> bool {
        matches!(self, Self::NewerCrtc)
    }
}

/// Shared memory and hardware state accessed by Main V30 and Sub V30 buses.
struct RaidenBoard {
    variant: RaidenVariant,
    main_rom: Vec<u8>,
    sub_rom: Vec<u8>,

    main_ram: Vec<u8>,       // 0x7000 bytes
    sub_ram: Vec<u8>,        // 0x6000 bytes (0x2000 on std, 0x6000 on raidenu)
    shared_ram: Vec<u8>,     // 0x1000 bytes
    spriteram: Vec<u16>,     // 0x800 words (4 KiB)
    spriteram_buf: Vec<u16>, // 0x800 words (buffered on VBlank)
    textram: Vec<u16>,       // 0x400 words (2 KiB)
    bgram: Vec<u16>,         // 0x400 words (2 KiB)
    fgram: Vec<u16>,         // 0x400 words (2 KiB)
    palram: Vec<u16>,        // 0x800 words (4 KiB)
    palette_rgba: Vec<[u8; 4]>,
    scroll_ram: [u16; 32],
    crtc: SeibuCrtc,

    bg_enabled: bool,
    fg_enabled: bool,
    tx_enabled: bool,
    sp_enabled: bool,
    flipscreen: bool,

    main_irq_pending: bool,
    sub_irq_pending: bool,

    p1_p2: u16,
    dsw: u16,

    sound: SeibuSound,
}

impl RaidenBoard {
    fn reset(&mut self) {
        self.main_ram.fill(0);
        self.sub_ram.fill(0);
        self.shared_ram.fill(0);
        self.spriteram.fill(0);
        self.spriteram_buf.fill(0);
        self.textram.fill(0);
        self.bgram.fill(0);
        self.fgram.fill(0);
        self.palram.fill(0);
        self.palette_rgba.fill([0, 0, 0, 0xFF]);
        self.scroll_ram.fill(0);
        self.crtc.reset();
        self.bg_enabled = false;
        self.fg_enabled = false;
        self.tx_enabled = false;
        self.sp_enabled = false;
        self.flipscreen = false;
        self.main_irq_pending = false;
        self.sub_irq_pending = false;
        self.sound.reset();
    }

    fn rebuild_palette(&mut self) {
        for (i, &val) in self.palram.iter().enumerate() {
            self.palette_rgba[i] = xbgr444_to_rgba(val);
        }
    }

    #[inline]
    fn write_word_byte(slice: &mut [u16], byte_off: usize, val: u8) {
        let idx = byte_off >> 1;
        if let Some(slot) = slice.get_mut(idx) {
            if (byte_off & 1) == 0 {
                *slot = (*slot & 0xFF00) | u16::from(val);
            } else {
                *slot = (*slot & 0x00FF) | (u16::from(val) << 8);
            }
        }
    }

    #[inline]
    fn read_word_byte(slice: &[u16], byte_off: usize) -> u8 {
        let idx = byte_off >> 1;
        let word = slice.get(idx).copied().unwrap_or(0);
        if (byte_off & 1) == 0 { word as u8 } else { (word >> 8) as u8 }
    }

    fn control_w(&mut self, data: u8) {
        if self.variant == RaidenVariant::NewerCrtc {
            self.tx_enabled = (data & 0x08) == 0;
            self.flipscreen = (data & 0x02) != 0;
        } else {
            self.bg_enabled = (data & 0x01) == 0;
            self.fg_enabled = (data & 0x02) == 0;
            self.tx_enabled = (data & 0x04) == 0;
            self.sp_enabled = (data & 0x08) == 0;
            self.flipscreen = (data & 0x40) != 0;
        }
    }

    fn sync_crtc_layer_en(&mut self) {
        let en = self.crtc.layer_en;
        self.bg_enabled = (en & 0x01) == 0;
        self.fg_enabled = (en & 0x02) == 0;
        self.sp_enabled = (en & 0x10) == 0;
    }

    fn main_read_u8(&mut self, addr: u32) -> u8 {
        let a = (addr & 0xF_FFFF) as usize;
        match a {
            0x00000..=0x06FFF => self.main_ram[a],
            0x07000..=0x07FFF => Self::read_word_byte(&self.spriteram, a - 0x07000),
            0xA0000..=0xFFFFF => self.main_rom.get(a - 0xA0000).copied().unwrap_or(0xFF),
            _ => match self.variant {
                RaidenVariant::Sei8904 => match a {
                    0x0A000..=0x0AFFF => self.shared_ram[a - 0x0A000],
                    0x0B000 => self.p1_p2 as u8,
                    0x0B001 => (self.p1_p2 >> 8) as u8,
                    0x0B002 => self.dsw as u8,
                    0x0B003 => (self.dsw >> 8) as u8,
                    0x0C000..=0x0C7FF => Self::read_word_byte(&self.textram, a - 0x0C000),
                    0x0D000..=0x0D00D if (a & 1) == 0 => self.sound.main_read((a - 0x0D000) >> 1),
                    _ => 0xFF,
                },
                RaidenVariant::NewerCrtc => match a {
                    0x0A000..=0x0AFFF => self.shared_ram[a - 0x0A000],
                    0x0B000 => self.p1_p2 as u8,
                    0x0B001 => (self.p1_p2 >> 8) as u8,
                    0x0B002 => self.dsw as u8,
                    0x0B003 => (self.dsw >> 8) as u8,
                    0x0C000..=0x0C7FF => Self::read_word_byte(&self.textram, a - 0x0C000),
                    0x0D000..=0x0D00D => {
                        if (a & 1) == 0 {
                            self.sound.main_read((a - 0x0D000) >> 1)
                        } else {
                            0xFF
                        }
                    }
                    0x0D040..=0x0D08F => self.crtc.read_byte_le(a - 0x0D040, false),
                    _ => 0xFF,
                },
                _ => match a {
                    0x08000..=0x08FFF => self.shared_ram[a - 0x08000],
                    0x0A000..=0x0A00D => {
                        if (a & 1) == 0 {
                            self.sound.main_read((a - 0x0A000) >> 1)
                        } else {
                            0xFF
                        }
                    }
                    0x0C000..=0x0C7FF => Self::read_word_byte(&self.textram, a - 0x0C000),
                    0x0E000 => self.p1_p2 as u8,
                    0x0E001 => (self.p1_p2 >> 8) as u8,
                    0x0E002 => self.dsw as u8,
                    0x0E003 => (self.dsw >> 8) as u8,
                    _ => 0xFF,
                },
            },
        }
    }

    fn main_write_u8(&mut self, addr: u32, val: u8) {
        let a = (addr & 0xF_FFFF) as usize;
        match a {
            0x00000..=0x06FFF => self.main_ram[a] = val,
            0x07000..=0x07FFF => Self::write_word_byte(&mut self.spriteram, a - 0x07000, val),
            _ => match self.variant {
                RaidenVariant::Sei8904 => match a {
                    0x08000..=0x0803F => {
                        Self::write_word_byte(&mut self.scroll_ram, a - 0x08000, val)
                    }
                    0x0A000..=0x0AFFF => self.shared_ram[a - 0x0A000] = val,
                    0x0B006 => self.control_w(val),
                    0x0C000..=0x0C7FF => Self::write_word_byte(&mut self.textram, a - 0x0C000, val),
                    0x0D000..=0x0D00D if (a & 1) == 0 => {
                        self.sound.main_write((a - 0x0D000) >> 1, val);
                    }
                    _ => {}
                },
                RaidenVariant::NewerCrtc => match a {
                    0x0A000..=0x0AFFF => self.shared_ram[a - 0x0A000] = val,
                    0x0B006 => self.control_w(val),
                    0x0C000..=0x0C7FF => Self::write_word_byte(&mut self.textram, a - 0x0C000, val),
                    0x0D000..=0x0D00D => {
                        if (a & 1) == 0 {
                            self.sound.main_write((a - 0x0D000) >> 1, val);
                        }
                    }
                    0x0D040..=0x0D08F => {
                        self.crtc.write_byte_le(a - 0x0D040, val, false);
                        self.sync_crtc_layer_en();
                    }
                    _ => {}
                },
                _ => match a {
                    0x08000..=0x08FFF => self.shared_ram[a - 0x08000] = val,
                    0x0A000..=0x0A00D => {
                        if (a & 1) == 0 {
                            self.sound.main_write((a - 0x0A000) >> 1, val);
                        }
                    }
                    0x0C000..=0x0C7FF => Self::write_word_byte(&mut self.textram, a - 0x0C000, val),
                    0x0E006 => self.control_w(val),
                    0x0F000..=0x0F03F => {
                        Self::write_word_byte(&mut self.scroll_ram, a - 0x0F000, val)
                    }
                    _ => {}
                },
            },
        }
    }

    fn sub_read_u8(&self, addr: u32) -> u8 {
        let a = (addr & 0xF_FFFF) as usize;
        if a >= 0xC0000 {
            return self.sub_rom.get(a - 0xC0000).copied().unwrap_or(0xFF);
        }
        if self.variant == RaidenVariant::Sei8904 {
            match a {
                0x00000..=0x05FFF => self.sub_ram[a],
                0x06000..=0x067FF => Self::read_word_byte(&self.bgram, a - 0x06000),
                0x06800..=0x06FFF => Self::read_word_byte(&self.fgram, a - 0x06800),
                0x07000..=0x07FFF => Self::read_word_byte(&self.palram, a - 0x07000),
                0x08000..=0x08FFF => self.shared_ram[a - 0x08000],
                _ => 0xFF,
            }
        } else {
            match a {
                0x00000..=0x01FFF => self.sub_ram[a],
                0x02000..=0x027FF => Self::read_word_byte(&self.bgram, a - 0x02000),
                0x02800..=0x02FFF => Self::read_word_byte(&self.fgram, a - 0x02800),
                0x03000..=0x03FFF => Self::read_word_byte(&self.palram, a - 0x03000),
                0x04000..=0x04FFF => self.shared_ram[a - 0x04000],
                _ => 0xFF,
            }
        }
    }

    fn sub_write_u8(&mut self, addr: u32, val: u8) {
        let a = (addr & 0xF_FFFF) as usize;
        if self.variant == RaidenVariant::Sei8904 {
            match a {
                0x00000..=0x05FFF => self.sub_ram[a] = val,
                0x06000..=0x067FF => Self::write_word_byte(&mut self.bgram, a - 0x06000, val),
                0x06800..=0x06FFF => Self::write_word_byte(&mut self.fgram, a - 0x06800, val),
                0x07000..=0x07FFF => {
                    let off = a - 0x07000;
                    Self::write_word_byte(&mut self.palram, off, val);
                    let idx = off >> 1;
                    self.palette_rgba[idx] = xbgr444_to_rgba(self.palram[idx]);
                }
                0x08000..=0x08FFF => self.shared_ram[a - 0x08000] = val,
                _ => {}
            }
        } else {
            match a {
                0x00000..=0x01FFF => self.sub_ram[a] = val,
                0x02000..=0x027FF => Self::write_word_byte(&mut self.bgram, a - 0x02000, val),
                0x02800..=0x02FFF => Self::write_word_byte(&mut self.fgram, a - 0x02800, val),
                0x03000..=0x03FFF => {
                    let off = a - 0x03000;
                    Self::write_word_byte(&mut self.palram, off, val);
                    let idx = off >> 1;
                    self.palette_rgba[idx] = xbgr444_to_rgba(self.palram[idx]);
                }
                0x04000..=0x04FFF => self.shared_ram[a - 0x04000] = val,
                _ => {}
            }
        }
    }
}

struct MainV30Bus<'a>(&'a mut RaidenBoard);
impl V30Bus for MainV30Bus<'_> {
    fn read_u8(&mut self, addr: u32) -> u8 {
        self.0.main_read_u8(addr)
    }
    fn write_u8(&mut self, addr: u32, val: u8) {
        self.0.main_write_u8(addr, val);
    }
    fn poll_irq(&mut self) -> Option<u8> {
        if self.0.main_irq_pending { Some(VBLANK_VEC) } else { None }
    }
    fn ack_irq(&mut self, _vec: u8) {
        self.0.main_irq_pending = false;
    }
    /// The main RAM and the program ROM (MAME `raiden.cpp` `main_map`); the sub CPU runs only
    /// between this CPU's runs.
    fn read_is_pure(&self, addr: u32) -> bool {
        matches!(addr & 0xF_FFFF, 0x00000..=0x06FFF | 0xA0000..=0xFFFFF)
    }
}

struct SubV30Bus<'a>(&'a mut RaidenBoard);
impl V30Bus for SubV30Bus<'_> {
    fn read_u8(&mut self, addr: u32) -> u8 {
        self.0.sub_read_u8(addr)
    }
    fn write_u8(&mut self, addr: u32, val: u8) {
        self.0.sub_write_u8(addr, val);
    }
    fn poll_irq(&mut self) -> Option<u8> {
        if self.0.sub_irq_pending { Some(VBLANK_VEC) } else { None }
    }
    fn ack_irq(&mut self, _vec: u8) {
        self.0.sub_irq_pending = false;
    }
    /// The sub CPU's RAM and program ROM (MAME `raiden.cpp` `sub_map`).
    fn read_is_pure(&self, addr: u32) -> bool {
        let ram_end = if self.0.variant == RaidenVariant::Sei8904 { 0x05FFF } else { 0x01FFF };
        let a = addr & 0xF_FFFF;
        a <= ram_end || a >= 0xC0000
    }
}

/// Seibu Raiden arcade board driver implementing [`ArcadeDriver`].
pub struct RaidenDriver {
    desc: &'static RomSetDesc,
    config: DriverConfig,
    main_cpu: V30,
    sub_cpu: V30,
    board: RaidenBoard,

    text_gfx: GfxSheet,
    bg_gfx: GfxSheet,
    fg_gfx: GfxSheet,
    spr_gfx: GfxSheet,

    fb: Framebuffer,
    primap: Vec<u8>,
    mixer: AudioMixer,
    audio_frac: u64,
}

impl RaidenDriver {
    /// Constructs a new [`RaidenDriver`] from a loaded ROM set and configuration.
    ///
    /// # Errors
    /// Returns an error if required ROM regions are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let variant = RaidenVariant::from_shortname(rom_set.desc.shortname);

        let mut main_rom = rom_set.require_region("maincpu")?.to_vec();
        let mut sub_rom = rom_set.require_region("sub")?.to_vec();
        if variant.decrypt_v30() {
            decrypt_raiden_main_v30(&mut main_rom);
            decrypt_raiden_sub_v30(&mut sub_rom);
        }

        let audio_rom = rom_set.require_region("audiocpu")?;
        let oki_rom = rom_set.require_region("oki")?.to_vec();

        let text_gfx = decode_raiden1_chars(rom_set.require_region("text")?);
        let bg_gfx = decode_raiden1_tiles(rom_set.require_region("bgtiles")?);
        let fg_gfx = decode_raiden1_tiles(rom_set.require_region("fgtiles")?);
        let spr_gfx = decode_raiden1_tiles(rom_set.require_region("sprites")?);

        let sound_cfg = SeibuSoundConfig {
            fm_kind: SeibuFmKind::Ym3812,
            z80_clock_hz: Z80_CLOCK_HZ,
            fm_clock_hz: Z80_CLOCK_HZ,
            oki_clock_hz: OKI_CLOCK_HZ,
            has_oki2: false,
            encrypted_z80: variant.encrypted_z80(),
            bank_at_401a: false,
            invert_coins: false,
            coin_impulse_frames: 4,
            godzilla_oki_bank_io: false,
            fm_gain_q8: 220,
            oki_gain_q8: 160,
        };

        let mut main_cpu = V30::with_model(V30Model::V30);
        main_cpu.reset();
        let mut sub_cpu = V30::with_model(V30Model::V30);
        sub_cpu.reset();

        let mut drv = Self {
            desc: rom_set.desc,
            config: *config,
            main_cpu,
            sub_cpu,
            board: RaidenBoard {
                variant,
                main_rom,
                sub_rom,
                main_ram: vec![0; 0x7000],
                sub_ram: vec![0; 0x6000],
                shared_ram: vec![0; 0x1000],
                spriteram: vec![0; 0x800],
                spriteram_buf: vec![0; 0x800],
                textram: vec![0; 0x400],
                bgram: vec![0; 0x400],
                fgram: vec![0; 0x400],
                palram: vec![0; 0x800],
                palette_rgba: vec![[0, 0, 0, 0xFF]; 0x800],
                scroll_ram: [0; 32],
                crtc: SeibuCrtc::new(),
                bg_enabled: false,
                fg_enabled: false,
                tx_enabled: false,
                sp_enabled: false,
                flipscreen: false,
                main_irq_pending: false,
                sub_irq_pending: false,
                p1_p2: 0xFFFF,
                dsw: 0xFFFF,
                sound: SeibuSound::new(sound_cfg, audio_rom, oki_rom, Vec::new()),
            },
            text_gfx,
            bg_gfx,
            fg_gfx,
            spr_gfx,
            fb: Framebuffer::new(SCREEN_W as u32, SCREEN_H as u32),
            primap: vec![0; SCREEN_W * SCREEN_H],
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_frac: 0,
        };
        drv.update_dsw();
        Ok(drv)
    }

    fn update_dsw(&mut self) {
        let mut dsw: u16 = 0xFFFF;
        if self.config.free_play {
            // Coin Mode A (bit 0 = 1), Coinage bits 4..1 = 0000 -> Free Play.
            dsw &= !0x001E;
        }
        match self.config.difficulty {
            Difficulty::Easiest | Difficulty::Easy => {
                dsw = (dsw & !0x3000) | 0x2000;
            }
            Difficulty::Normal | Difficulty::Default => {
                dsw = (dsw & !0x3000) | 0x3000;
            }
            Difficulty::Hard => {
                dsw = (dsw & !0x3000) | 0x1000;
            }
            Difficulty::Hardest => {
                dsw &= !0x3000;
            }
        }
        self.board.dsw = dsw;
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let mut p1p2 = 0xFFFFu16;
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        if p1.has(ArcadePad::UP) {
            p1p2 &= !0x0001;
        }
        if p1.has(ArcadePad::DOWN) {
            p1p2 &= !0x0002;
        }
        if p1.has(ArcadePad::LEFT) {
            p1p2 &= !0x0004;
        }
        if p1.has(ArcadePad::RIGHT) {
            p1p2 &= !0x0008;
        }
        if p1.has(ArcadePad::BTN1) {
            p1p2 &= !0x0010;
        }
        if p1.has(ArcadePad::BTN2) {
            p1p2 &= !0x0020;
        }
        if p1.has(ArcadePad::START) {
            p1p2 &= !0x0080;
        }

        if p2.has(ArcadePad::UP) {
            p1p2 &= !0x0100;
        }
        if p2.has(ArcadePad::DOWN) {
            p1p2 &= !0x0200;
        }
        if p2.has(ArcadePad::LEFT) {
            p1p2 &= !0x0400;
        }
        if p2.has(ArcadePad::RIGHT) {
            p1p2 &= !0x0800;
        }
        if p2.has(ArcadePad::BTN1) {
            p1p2 &= !0x1000;
        }
        if p2.has(ArcadePad::BTN2) {
            p1p2 &= !0x2000;
        }
        if p2.has(ArcadePad::START) {
            p1p2 &= !0x8000;
        }
        self.board.p1_p2 = p1p2;

        let mut coins = 0u8;
        if p1.has(ArcadePad::COIN) {
            coins |= 0x01;
        }
        if p2.has(ArcadePad::COIN) {
            coins |= 0x02;
        }
        self.board.sound.update_coins(coins);
    }

    fn scroll_regs(&self) -> [i32; 4] {
        if self.board.variant == RaidenVariant::NewerCrtc {
            [
                i32::from(self.board.crtc.scroll[0]),
                i32::from(self.board.crtc.scroll[1]),
                i32::from(self.board.crtc.scroll[2]),
                i32::from(self.board.crtc.scroll[3]),
            ]
        } else {
            let sr = &self.board.scroll_ram;
            let dec = |hi_idx: usize, lo_idx: usize| -> i32 {
                let hi = sr[hi_idx];
                let lo = sr[lo_idx];
                i32::from(((hi & 0xF0) << 4) | ((lo & 0x7F) << 1) | ((lo & 0x80) >> 7))
            };
            [dec(0x09, 0x0A), dec(0x01, 0x02), dec(0x19, 0x1A), dec(0x11, 0x12)]
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_tilemap_16x16(
        rgba: &mut [u8],
        primap: &mut [u8],
        vram: &[u16],
        gfx: &GfxSheet,
        palette: &[[u8; 4]],
        pal_offset: usize,
        scroll_x: i32,
        scroll_y: i32,
        transparent: Option<u8>,
        prio_bit: u8,
        flip: bool,
    ) {
        if gfx.count == 0 {
            return;
        }
        let rgba_px = rgba.as_chunks_mut::<4>().0;
        for sy in 0..SCREEN_H {
            let screen_y = sy as i32 + VIS_Y0;
            let map_y = if flip {
                (255 - screen_y).wrapping_add(scroll_y) & 511
            } else {
                screen_y.wrapping_add(scroll_y) & 511
            };
            let tile_row = (map_y >> 4) as usize;
            let fine_y_off = ((map_y & 15) as usize) * 16;
            let row_start = sy * SCREEN_W;
            let dst_row = &mut rgba_px[row_start..row_start + SCREEN_W];
            let pri_row = &mut primap[row_start..row_start + SCREEN_W];

            let mut sx = 0usize;
            if flip {
                while sx < SCREEN_W {
                    let map_x = (255 - sx as i32).wrapping_add(scroll_x) & 511;
                    let tile_col = (map_x >> 4) as usize;
                    let fine_x = (map_x & 15) as usize;
                    let run = (fine_x + 1).min(SCREEN_W - sx);
                    // TILEMAP_SCAN_COLS: 32 cols x 32 rows -> col * 32 + row
                    let entry = vram[tile_col * 32 + tile_row];
                    let code = usize::from(entry & 0x0FFF);
                    let color = usize::from(entry >> 12);
                    let tile = gfx.tile(code);
                    let src_iter =
                        tile[fine_y_off + fine_x + 1 - run..fine_y_off + fine_x + 1].iter().rev();
                    let pal_base = (pal_offset + color * 16) & 0x7FF;
                    let pal = &palette[pal_base..pal_base + 16];
                    if let Some(tpen) = transparent {
                        for ((dst, pri), &pen) in dst_row[sx..sx + run]
                            .iter_mut()
                            .zip(&mut pri_row[sx..sx + run])
                            .zip(src_iter)
                        {
                            if pen != tpen {
                                *pri |= prio_bit;
                                *dst = pal[usize::from(pen)];
                            }
                        }
                    } else {
                        for ((dst, pri), &pen) in dst_row[sx..sx + run]
                            .iter_mut()
                            .zip(&mut pri_row[sx..sx + run])
                            .zip(src_iter)
                        {
                            *pri |= prio_bit;
                            *dst = pal[usize::from(pen)];
                        }
                    }
                    sx += run;
                }
            } else {
                while sx < SCREEN_W {
                    let map_x = (sx as i32).wrapping_add(scroll_x) & 511;
                    let tile_col = (map_x >> 4) as usize;
                    let fine_x = (map_x & 15) as usize;
                    let run = (16 - fine_x).min(SCREEN_W - sx);
                    // TILEMAP_SCAN_COLS: 32 cols x 32 rows -> col * 32 + row
                    let entry = vram[tile_col * 32 + tile_row];
                    let code = usize::from(entry & 0x0FFF);
                    let color = usize::from(entry >> 12);
                    let tile = gfx.tile(code);
                    let src_span = &tile[fine_y_off + fine_x..fine_y_off + fine_x + run];
                    let pal_base = (pal_offset + color * 16) & 0x7FF;
                    let pal = &palette[pal_base..pal_base + 16];
                    if let Some(tpen) = transparent {
                        for ((dst, pri), &pen) in dst_row[sx..sx + run]
                            .iter_mut()
                            .zip(&mut pri_row[sx..sx + run])
                            .zip(src_span)
                        {
                            if pen != tpen {
                                *pri |= prio_bit;
                                *dst = pal[usize::from(pen)];
                            }
                        }
                    } else {
                        for ((dst, pri), &pen) in dst_row[sx..sx + run]
                            .iter_mut()
                            .zip(&mut pri_row[sx..sx + run])
                            .zip(src_span)
                        {
                            *pri |= prio_bit;
                            *dst = pal[usize::from(pen)];
                        }
                    }
                    sx += run;
                }
            }
        }
    }

    fn render_frame(&mut self) {
        let scroll = self.scroll_regs();
        let flip = self.board.flipscreen;
        self.fb.clear([0, 0, 0, 0xFF]);
        self.primap.fill(0);
        let rgba = self.fb.rgba_mut();

        if self.board.bg_enabled {
            Self::draw_tilemap_16x16(
                rgba,
                &mut self.primap,
                &self.board.bgram,
                &self.bg_gfx,
                &self.board.palette_rgba,
                0,
                scroll[0],
                scroll[1],
                None,
                1,
                flip,
            );
        }

        if self.board.fg_enabled {
            Self::draw_tilemap_16x16(
                rgba,
                &mut self.primap,
                &self.board.fgram,
                &self.fg_gfx,
                &self.board.palette_rgba,
                256,
                scroll[2],
                scroll[3],
                Some(15),
                2,
                flip,
            );
        }

        let rgba_px = rgba.as_chunks_mut::<4>().0;

        if self.board.tx_enabled && self.text_gfx.count != 0 {
            let scan_cols = self.board.variant.text_scan_cols();
            for sy in 0..SCREEN_H {
                let screen_y = sy as i32 + VIS_Y0;
                let map_y = if flip { 255 - screen_y } else { screen_y } as usize;
                let tile_row = (map_y >> 3) & 31;
                let fine_y_off = (map_y & 7) * 8;
                let row_start = sy * SCREEN_W;
                let dst_row = &mut rgba_px[row_start..row_start + SCREEN_W];
                let pri_row = &mut self.primap[row_start..row_start + SCREEN_W];
                for sx_tile in 0..(SCREEN_W / 8) {
                    let sx = sx_tile * 8;
                    let tile_col = if flip { 31 - sx_tile } else { sx_tile };
                    let t_idx =
                        if scan_cols { tile_col * 32 + tile_row } else { tile_row * 32 + tile_col };
                    let entry = self.board.textram[t_idx];
                    let code = usize::from((entry & 0xFF) | ((entry >> 6) & 0x300));
                    let color = usize::from((entry >> 8) & 0x0F);
                    let tile = self.text_gfx.tile(code);
                    let src_row = &tile[fine_y_off..fine_y_off + 8];
                    let pal_base = (768 + color * 16) & 0x7FF;
                    let pal = &self.board.palette_rgba[pal_base..pal_base + 16];
                    if flip {
                        for ((dst, pri), &pen) in dst_row[sx..sx + 8]
                            .iter_mut()
                            .zip(&mut pri_row[sx..sx + 8])
                            .zip(src_row.iter().rev())
                        {
                            if pen != 15 {
                                *pri |= 4;
                                *dst = pal[usize::from(pen)];
                            }
                        }
                    } else {
                        for ((dst, pri), &pen) in dst_row[sx..sx + 8]
                            .iter_mut()
                            .zip(&mut pri_row[sx..sx + 8])
                            .zip(src_row)
                        {
                            if pen != 15 {
                                *pri |= 4;
                                *dst = pal[usize::from(pen)];
                            }
                        }
                    }
                }
            }
        }

        if self.board.sp_enabled && self.spr_gfx.count != 0 {
            let sprites = &self.board.spriteram_buf;
            for offs in (0..sprites.len()).step_by(4) {
                let w0 = sprites[offs];
                if (w0 & 0x8000) == 0 {
                    continue;
                }
                let w1 = sprites[offs + 1];
                let w2 = sprites[offs + 2];
                let priority = (w2 >> 14) & 3;
                if priority == 0 {
                    continue;
                }
                let block_bits: u8 = if priority == 1 { 4 | 2 } else { 4 };
                let mut flipy = (w0 & 0x4000) != 0;
                let mut flipx = (w0 & 0x2000) != 0;
                let color = usize::from((w0 >> 8) & 0x0F);
                let code = usize::from(w1 & 0x0FFF);
                let mut y = i32::from(w0 & 0xFF);
                let mut x = i32::from(w2 & 0x01FF);
                if (x & 0x100) != 0 {
                    x |= !0x1FF;
                }
                if flip {
                    x = 240 - x;
                    y = 240 - y;
                    flipy = !flipy;
                    flipx = !flipx;
                }
                y -= VIS_Y0;

                if x >= SCREEN_W as i32 || y >= SCREEN_H as i32 || x + 16 <= 0 || y + 16 <= 0 {
                    continue;
                }

                let tile = self.spr_gfx.tile(code);
                let pal_base = (512 + color * 16) & 0x7FF;
                let pal = &self.board.palette_rgba[pal_base..pal_base + 16];
                let ty_start = (-y).max(0) as usize;
                let ty_end = (SCREEN_H as i32 - y).min(16) as usize;
                let tx_start = (-x).max(0) as usize;
                let tx_end = (SCREEN_W as i32 - x).min(16) as usize;
                let dst_x = (x + tx_start as i32) as usize;
                let span = tx_end - tx_start;

                for ty in ty_start..ty_end {
                    let py = (y + ty as i32) as usize;
                    let src_y = if flipy { 15 - ty } else { ty };
                    let src_row = &tile[src_y * 16..src_y * 16 + 16];
                    let row_off = py * SCREEN_W + dst_x;
                    let dst_slice = &mut rgba_px[row_off..row_off + span];
                    let pri_slice = &mut self.primap[row_off..row_off + span];
                    if flipx {
                        for ((dst, pri), &pen) in dst_slice
                            .iter_mut()
                            .zip(pri_slice.iter_mut())
                            .zip(src_row[16 - tx_end..16 - tx_start].iter().rev())
                        {
                            if pen != 15 {
                                let p = *pri;
                                if (p & 0x80) == 0 {
                                    if (p & block_bits) == 0 {
                                        *dst = pal[usize::from(pen)];
                                    }
                                    *pri = p | 0x80;
                                }
                            }
                        }
                    } else {
                        for ((dst, pri), &pen) in dst_slice
                            .iter_mut()
                            .zip(pri_slice.iter_mut())
                            .zip(&src_row[tx_start..tx_end])
                        {
                            if pen != 15 {
                                let p = *pri;
                                if (p & 0x80) == 0 {
                                    if (p & block_bits) == 0 {
                                        *dst = pal[usize::from(pen)];
                                    }
                                    *pri = p | 0x80;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

impl ArcadeDriver for RaidenDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        format!(
            "Dual NEC V30 ({} MHz) + Z80 + YM3812 + OKI6295",
            self.board.variant.v30_clock_hz() / 1_000_000
        )
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        self.board.sound.begin_frame();

        let speed_pct = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        let v30_hz = u64::from(self.board.variant.v30_clock_hz()) * speed_pct / 100;
        let z80_frame_cycles = (f64::from(Z80_CLOCK_HZ) / REFRESH_HZ).round() as u64;
        let z80_slice = (z80_frame_cycles / SLICES_PER_FRAME as u64).max(1);

        // 59.60 Hz frames start at VBLANK (`raiden.cpp`), whose rising edge latches the sprites and
        // raises both V30s' `INT` (held); neither at power on. Both V30s run on the frame grid.
        let slices = SLICES_PER_FRAME as i64;
        let (main_start, main_end) =
            crate::frame::bounds_rate(self.main_cpu.cycles(), v30_hz, 5960, 100);
        let (sub_start, sub_end) =
            crate::frame::bounds_rate(self.sub_cpu.cycles(), v30_hz, 5960, 100);
        let (main_span, sub_span) = (main_end as i64 - main_start, sub_end as i64 - sub_start);
        for s in 0..SLICES_PER_FRAME {
            let next = s as i64 + 1;
            if s == 0 && main_start >= 0 {
                self.board.spriteram_buf.copy_from_slice(&self.board.spriteram);
                self.board.main_irq_pending = true;
                self.board.sub_irq_pending = true;
            }
            {
                let target = (main_start + main_span * next / slices).max(0) as u64;
                let mut bus = MainV30Bus(&mut self.board);
                self.main_cpu.run(&mut bus, target.saturating_sub(self.main_cpu.cycles()) as u32);
            }
            {
                let target = (sub_start + sub_span * next / slices).max(0) as u64;
                let mut bus = SubV30Bus(&mut self.board);
                self.sub_cpu.run(&mut bus, target.saturating_sub(self.sub_cpu.cycles()) as u32);
            }
            self.board.sound.step_cycles(z80_slice, render_audio);
        }

        if render_video {
            self.render_frame();
        }

        let rate = u64::from(DEFAULT_SAMPLE_RATE);
        let num = rate * 100 + self.audio_frac;
        let denom = (REFRESH_HZ * 100.0).round() as u64;
        let samples_this_frame = (num / denom) as usize;
        self.audio_frac = num % denom;

        self.mixer.begin_frame(samples_this_frame);
        if render_audio {
            self.board.sound.mix_into(&mut self.mixer);
        }
        self.mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        self.main_cpu.reset();
        self.sub_cpu.reset();
        self.board.reset();
        self.mixer.reset();
        self.audio_frac = 0;
        self.update_dsw();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
        self.update_dsw();
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"RAID", 1, |io, _| {
            self.main_cpu.state(io);
            self.sub_cpu.state(io);
            self.board.main_ram.state(io);
            self.board.sub_ram.state(io);
            self.board.shared_ram.state(io);
            for w in &mut self.board.spriteram {
                w.state(io);
            }
            for w in &mut self.board.spriteram_buf {
                w.state(io);
            }
            for w in &mut self.board.textram {
                w.state(io);
            }
            for w in &mut self.board.bgram {
                w.state(io);
            }
            for w in &mut self.board.fgram {
                w.state(io);
            }
            for w in &mut self.board.palram {
                w.state(io);
            }
            self.board.scroll_ram.state(io);
            self.board.crtc.state(io);
            self.board.bg_enabled.state(io);
            self.board.fg_enabled.state(io);
            self.board.tx_enabled.state(io);
            self.board.sp_enabled.state(io);
            self.board.flipscreen.state(io);
            self.board.main_irq_pending.state(io);
            self.board.sub_irq_pending.state(io);
            self.board.sound.state(io);
            self.mixer.state(io);
            self.audio_frac.state(io);
            if io.loading() {
                self.board.rebuild_palette();
            }
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.board.main_ram)
    }
}

/// Constructs a boxed [`RaidenDriver`] for the registry factory.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(RaidenDriver::new(rom_set, config)?))
}

/// Returns all static ROM set descriptors for Raiden hardware.
#[must_use]
pub fn rom_sets() -> &'static [RomSetDesc] {
    ROM_SETS
}
