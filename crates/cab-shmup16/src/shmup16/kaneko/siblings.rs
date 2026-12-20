//! Kaneko sibling arcade board drivers: Air Buster, DJ Boy, Gals Panic (Pandora),
//! Gals Panic 3, Heavy Unit, and Sand Scorpion.
//!
//! Covers all 24 sets across 6 MAME `kaneko/` drivers:
//! - **`airbustr`** (`kaneko/airbustr.cpp`, 3 sets): 3x Z80 @ 6 MHz (IM2), YM2203 @ 3 MHz,
//!   OKI M6295 @ 3 MHz (PIN7_LOW), 2x 16x16 tilemaps, Kaneko Pandora sprites, CALC1.
//! - **`djboy`** (`kaneko/djboy.cpp`, 5 sets): 3x Z80 @ 6 MHz + BEAST 80C51 MCU (`forge-mcs51`)
//!   @ 6 MHz, YM2203 @ 3 MHz, stereo dual OKI M6295 @ 1.5 MHz (PIN7_LOW), 64x32 tilemap, Pandora.
//! - **`galpanic`** (`kaneko/galpanic.cpp`, 4 sets): M68000 @ 12 MHz, banked OKI M6295 @ 2 MHz
//!   (PIN7_LOW), 15bpp BG + indexed FG bitmaps, Pandora sprites, optional CALC1 (`galpanicb`/`c`).
//! - **`galpani3`** (`kaneko/galpani3.cpp`, 4 sets): M68000 @ 14.318 MHz, Toybox MCU HLE + 93C46
//!   EEPROM, 3x Kaneko GRAP2 RLE framebuffers, RLE sprite chip, priority buffer, YMZ280B @ 16.67 MHz.
//! - **`hvyunit`** (`kaneko/hvyunit.cpp`, 5 sets): 3x Z80 @ 6 MHz + MERMAID 8751 MCU
//!   (`forge-mcs51`) @ 6 MHz, YM2203 @ 3 MHz, 32x32 BG tilemap, Pandora sprites.
//! - **`sandscrp`** (`kaneko/sandscrp.cpp`, 3 sets): M68000 @ 12 MHz, Z80 @ 4 MHz, YM2203 @ 4 MHz,
//!   OKI M6295 @ 2 MHz (PIN7_HIGH), VIEW2 tilemaps, Pandora sprites, CALC1.

#![forbid(unsafe_code)]

use std::sync::Arc;

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{DOUBLE, MSM6295, YM2203_FM, YM2203_SSG, YMZ280B, half, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_mcs51::{Bus as Mcs51Bus, Cpu as Mcs51Cpu, Model as Mcs51Model};
use forge_oki6295::Oki6295;
use forge_state::{StateIo, Stateful};
use forge_ym2203::Ym2203;
use forge_ymz280b::Ymz280b;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::chips::{
    KanekoGrap2, KanekoHit, KanekoPandora, KanekoRleSprites, KanekoToybox, KanekoView2,
    PandoraGfxLayout, decode_16x16x4_lsb, decode_16x16x4_msb, grbx555_to_rgba, pal5bit,
    state_u16_slice, xgrb555_to_rgba, xrgb444_to_rgba,
};
use crate::shmup16::cave::eeprom93c46::Eeprom93c46;
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Driver ID for Air Buster.
pub const DRIVER_ID_AIRBUSTR: &str = "airbustr";

fn clear_fb(fb: &mut Framebuffer) {
    for px in fb.rgba_mut().as_chunks_mut::<4>().0 {
        *px = [0, 0, 0, 0xFF];
    }
}
/// Driver ID for DJ Boy.
pub const DRIVER_ID_DJBOY: &str = "djboy";
/// Driver ID for Gals Panic (Pandora PCB).
pub const DRIVER_ID_GALPANIC: &str = "galpanic";
/// Driver ID for Gals Panic 3.
pub const DRIVER_ID_GALPANI3: &str = "galpani3";
/// Driver ID for Heavy Unit.
pub const DRIVER_ID_HVYUNIT: &str = "hvyunit";
/// Driver ID for Sand Scorpion.
pub const DRIVER_ID_SANDSCRP: &str = "sandscrp";

/// Constructs an Air Buster board instance.
pub fn create_airbustr(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(AirbustrBoard::new(rom_set, config)?))
}

/// Constructs a DJ Boy board instance.
pub fn create_djboy(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(DjboyBoard::new(rom_set, config)?))
}

/// Constructs a Gals Panic (Pandora) board instance.
pub fn create_galpanic(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(GalpanicBoard::new(rom_set, config)?))
}

/// Constructs a Gals Panic 3 board instance.
pub fn create_galpani3(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(Galpani3Board::new(rom_set, config)?))
}

/// Constructs a Heavy Unit board instance.
pub fn create_hvyunit(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(HvyunitBoard::new(rom_set, config)?))
}

/// Constructs a Sand Scorpion board instance.
pub fn create_sandscrp(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(SandscrpBoard::new(rom_set, config)?))
}

#[inline]
const fn bg_rgb555_to_rgba(raw: u16) -> [u8; 4] {
    let dat = (raw & 0xFFFE) >> 1;
    [pal5bit(dat >> 5), pal5bit(dat >> 10), pal5bit(dat), 0xFF]
}

#[inline]
fn alpha_blend_rgba(dst: [u8; 4], src: [u8; 4], alpha: u8) -> [u8; 4] {
    let a = u32::from(alpha);
    let inv = 255 - a;
    let r = u32::from(dst[0]) * inv + u32::from(src[0]) * a;
    let g = u32::from(dst[1]) * inv + u32::from(src[1]) * a;
    let b = u32::from(dst[2]) * inv + u32::from(src[2]) * a;
    // Exact division by 255 for all products in 0..=65025.
    [
        ((r + 1 + (r >> 8)) >> 8) as u8,
        ((g + 1 + (g >> 8)) >> 8) as u8,
        ((b + 1 + (b >> 8)) >> 8) as u8,
        0xFF,
    ]
}

// ============================================================================
// 1. AIR BUSTER
// ============================================================================

struct AirbustrState {
    has_calc1: bool,
    main_rom: Arc<[u8]>,
    sub_rom: Arc<[u8]>,
    audio_rom: Arc<[u8]>,
    oki_rom: Arc<[u8]>,
    tiles_rom: Arc<[u8]>,

    main_bank: u8,
    sub_bank: u8,
    audio_bank: u8,

    main_ram: [u8; 0x1000],
    dev_ram: [u8; 0x1000],
    shared_ram: [u8; 0x1000],
    sub_ram: [u8; 0x1A00],
    audio_ram: [u8; 0x2000],

    videoram: [[u8; 0x400]; 2],
    colorram: [[u8; 0x400]; 2],
    palette_ram: [u8; 0x600],
    palette_rgba: [[u8; 4]; 768],

    scrollx: [u8; 2],
    scrolly: [u8; 2],
    highbits: u8,
    flip_screen: bool,

    pandora: KanekoPandora,
    calc1: KanekoHit,
    ym2203: Ym2203,
    oki: Oki6295,

    soundlatch_sub_to_snd: u8,
    soundlatch_sub_to_snd_pending: bool,
    soundlatch_snd_to_sub: u8,
    soundlatch_snd_to_sub_pending: bool,

    main_irq_vec: Option<u8>,
    sub_irq_vec: Option<u8>,
    sub_nmi_pending: bool,

    dsw1: u8,
    dsw2: u8,
    input: FrameInput,
}

impl AirbustrState {
    fn reset(&mut self) {
        self.main_ram.fill(0);
        self.dev_ram.fill(0);
        self.shared_ram.fill(0);
        self.sub_ram.fill(0);
        self.audio_ram.fill(0);
        self.videoram = [[0; 0x400]; 2];
        self.colorram = [[0; 0x400]; 2];
        self.palette_ram.fill(0);
        self.palette_rgba.fill([0, 0, 0, 0xFF]);
        self.soft_reset();
    }

    /// Everything but RAM back to its reset state (a watchdog reset).
    fn soft_reset(&mut self) {
        self.main_bank = 0;
        self.sub_bank = 0;
        self.audio_bank = 0;
        self.scrollx = [0, 0];
        self.scrolly = [0, 0];
        self.highbits = 0;
        self.flip_screen = false;
        self.pandora.reset();
        self.calc1.reset();
        self.ym2203.reset();
        self.ym2203.set_port_a(self.dsw1);
        self.ym2203.set_port_b(self.dsw2);
        self.oki.reset();
        self.soundlatch_sub_to_snd = 0;
        self.soundlatch_sub_to_snd_pending = false;
        self.soundlatch_snd_to_sub = 0;
        self.soundlatch_snd_to_sub_pending = false;
        self.main_irq_vec = None;
        self.sub_irq_vec = None;
        self.sub_nmi_pending = false;
    }

    fn update_palette_entry(&mut self, idx: usize) {
        let base = idx * 2;
        let raw = u16::from_le_bytes([self.palette_ram[base], self.palette_ram[base + 1]]);
        self.palette_rgba[idx] = xgrb555_to_rgba(raw);
    }

    fn read_p_in(&self, player: usize) -> u8 {
        let p = self.input.pads[player];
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
        v
    }

    fn read_sys_in(&self) -> u8 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut v = 0xFFu8;
        if p1.has(ArcadePad::START) {
            v &= !0x01;
        }
        if p2.has(ArcadePad::START) {
            v &= !0x02;
        }
        if p1.has(ArcadePad::COIN) {
            v &= !0x04;
        }
        if p2.has(ArcadePad::COIN) {
            v &= !0x08;
        }
        v
    }
}

struct AirbustrMainBus<'a>(&'a mut AirbustrState);
impl Z80Bus for AirbustrMainBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.0.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x8000..=0xBFFF => {
                let off = usize::from(self.0.main_bank & 7) * 0x4000 + usize::from(addr - 0x8000);
                self.0.main_rom.get(off).copied().unwrap_or(0xFF)
            }
            0xC000..=0xCFFF => self.0.pandora.read8(usize::from(addr - 0xC000)),
            0xD000..=0xDFFF => self.0.main_ram[usize::from(addr - 0xD000)],
            0xEFE0..=0xEFF5 if self.0.has_calc1 => {
                let off = usize::from(addr - 0xEFE0);
                let w = self.0.calc1.read16(off >> 1);
                if (off & 1) != 0 { (w >> 8) as u8 } else { (w & 0xFF) as u8 }
            }
            0xE000..=0xEFFF => self.0.dev_ram[usize::from(addr - 0xE000)],
            0xF000..=0xFFFF => self.0.shared_ram[usize::from(addr - 0xF000)],
        }
    }
    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0xC000..=0xCFFF => self.0.pandora.write8(usize::from(addr - 0xC000), val),
            0xD000..=0xDFFF => self.0.main_ram[usize::from(addr - 0xD000)] = val,
            0xEFE0..=0xEFF5 if self.0.has_calc1 => {
                let rel = usize::from(addr - 0xEFE0);
                let dev_off = 0xFE0 + rel;
                self.0.dev_ram[dev_off] = val;
                let data16 = (u16::from(self.0.dev_ram[dev_off | 1]) << 8)
                    | u16::from(self.0.dev_ram[dev_off & !1]);
                self.0.calc1.write16((dev_off & 0x1F) >> 1, data16, 0xFFFF);
            }
            0xE000..=0xEFFF => self.0.dev_ram[usize::from(addr - 0xE000)] = val,
            0xF000..=0xFFFF => self.0.shared_ram[usize::from(addr - 0xF000)] = val,
            _ => {}
        }
    }
    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }
    fn output(&mut self, port: u16, val: u8, _at: u64) -> u32 {
        match (port & 0xFF) as u8 {
            0x00 => self.0.main_bank = val & 7,
            0x02 => self.0.sub_nmi_pending = true,
            _ => {}
        }
        0
    }
    fn int(&mut self, _at: u64) -> bool {
        self.0.main_irq_vec.is_some()
    }
    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.0.main_irq_vec.take().unwrap_or(0xFF)
    }
}

struct AirbustrSubBus<'a>(&'a mut AirbustrState);
impl Z80Bus for AirbustrSubBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.0.sub_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x8000..=0xBFFF => {
                let off = usize::from(self.0.sub_bank & 7) * 0x4000 + usize::from(addr - 0x8000);
                self.0.sub_rom.get(off).copied().unwrap_or(0xFF)
            }
            0xC000..=0xC3FF => self.0.videoram[1][usize::from(addr - 0xC000)],
            0xC400..=0xC7FF => self.0.colorram[1][usize::from(addr - 0xC400)],
            0xC800..=0xCBFF => self.0.videoram[0][usize::from(addr - 0xC800)],
            0xCC00..=0xCFFF => self.0.colorram[0][usize::from(addr - 0xCC00)],
            0xD000..=0xD5FF => self.0.palette_ram[usize::from(addr - 0xD000)],
            0xD600..=0xEFFF => self.0.sub_ram[usize::from(addr - 0xD600)],
            0xF000..=0xFFFF => self.0.shared_ram[usize::from(addr - 0xF000)],
        }
    }
    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0xC000..=0xC3FF => self.0.videoram[1][usize::from(addr - 0xC000)] = val,
            0xC400..=0xC7FF => self.0.colorram[1][usize::from(addr - 0xC400)] = val,
            0xC800..=0xCBFF => self.0.videoram[0][usize::from(addr - 0xC800)] = val,
            0xCC00..=0xCFFF => self.0.colorram[0][usize::from(addr - 0xCC00)] = val,
            0xD000..=0xD5FF => {
                let off = usize::from(addr - 0xD000);
                self.0.palette_ram[off] = val;
                self.0.update_palette_entry(off >> 1);
            }
            0xD600..=0xEFFF => self.0.sub_ram[usize::from(addr - 0xD600)] = val,
            0xF000..=0xFFFF => self.0.shared_ram[usize::from(addr - 0xF000)] = val,
            _ => {}
        }
    }
    fn input(&mut self, port: u16, _at: u64) -> u8 {
        match (port & 0xFF) as u8 {
            0x02 => {
                self.0.soundlatch_snd_to_sub_pending = false;
                self.0.soundlatch_snd_to_sub
            }
            0x0E => {
                4 | (u8::from(self.0.soundlatch_sub_to_snd_pending) << 1)
                    | u8::from(!self.0.soundlatch_snd_to_sub_pending)
            }
            0x20 => self.0.read_p_in(0),
            0x22 => self.0.read_p_in(1),
            0x24 => self.0.read_sys_in(),
            _ => 0xFF,
        }
    }
    fn output(&mut self, port: u16, val: u8, _at: u64) -> u32 {
        match (port & 0xFF) as u8 {
            0x00 => {
                self.0.sub_bank = val & 7;
                self.0.flip_screen = (val & 0x10) != 0;
                self.0.pandora.flip_screen = self.0.flip_screen;
                self.0.pandora.clear_bitmap = (val & 0x20) != 0;
            }
            0x02 => {
                self.0.soundlatch_sub_to_snd = val;
                self.0.soundlatch_sub_to_snd_pending = true;
            }
            0x04 => self.0.scrolly[1] = val,
            0x06 => self.0.scrollx[1] = val,
            0x08 => self.0.scrolly[0] = val,
            0x0A => self.0.scrollx[0] = val,
            0x0C => self.0.highbits = !val,
            _ => {}
        }
        0
    }
    fn int(&mut self, _at: u64) -> bool {
        self.0.sub_irq_vec.is_some()
    }
    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.0.sub_irq_vec.take().unwrap_or(0xFD)
    }
    fn nmi(&mut self, _at: u64) -> bool {
        if self.0.sub_nmi_pending {
            self.0.sub_nmi_pending = false;
            true
        } else {
            false
        }
    }
    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.0.sub_nmi_pending { at } else { u64::MAX }
    }
}

struct AirbustrAudioBus<'a>(&'a mut AirbustrState);
impl Z80Bus for AirbustrAudioBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.0.audio_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x8000..=0xBFFF => {
                let off = usize::from(self.0.audio_bank & 7) * 0x4000 + usize::from(addr - 0x8000);
                self.0.audio_rom.get(off).copied().unwrap_or(0xFF)
            }
            0xC000..=0xDFFF => self.0.audio_ram[usize::from(addr - 0xC000)],
            _ => 0xFF,
        }
    }
    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        if (0xC000..=0xDFFF).contains(&addr) {
            self.0.audio_ram[usize::from(addr - 0xC000)] = val;
        }
    }
    fn input(&mut self, port: u16, _at: u64) -> u8 {
        match (port & 0xFF) as u8 {
            0x02 | 0x03 => self.0.ym2203.read_port((port & 1) as u8),
            0x04 => self.0.oki.read_status(),
            0x06 => {
                self.0.soundlatch_sub_to_snd_pending = false;
                self.0.soundlatch_sub_to_snd
            }
            _ => 0xFF,
        }
    }
    fn output(&mut self, port: u16, val: u8, _at: u64) -> u32 {
        match (port & 0xFF) as u8 {
            0x00 => self.0.audio_bank = val & 7,
            0x02 | 0x03 => self.0.ym2203.write_port((port & 1) as u8, val),
            0x04 => self.0.oki.write(val, &self.0.oki_rom),
            0x06 => {
                self.0.soundlatch_snd_to_sub = val;
                self.0.soundlatch_snd_to_sub_pending = true;
            }
            _ => {}
        }
        0
    }
    fn int(&mut self, _at: u64) -> bool {
        self.0.ym2203.irq()
    }
    fn nmi(&mut self, _at: u64) -> bool {
        let p = self.0.soundlatch_sub_to_snd_pending;
        self.0.soundlatch_sub_to_snd_pending = false;
        p
    }
    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.0.soundlatch_sub_to_snd_pending { at } else { u64::MAX }
    }
}

/// Air Buster arcade board driver.
/// 3 s of the 6 MHz main CPU.
const AIRBUSTR_WATCHDOG_CYCLES: u64 = 18_000_000;

pub struct AirbustrBoard {
    rom_set: &'static RomSetDesc,
    main_z80: Z80Cpu,
    sub_z80: Z80Cpu,
    audio_z80: Z80Cpu,
    st: AirbustrState,
    mixer: AudioMixer,
    ym_buf: Vec<i16>,
    oki_buf: Vec<i16>,
    z80_frac: f64,
    ym_frac: f64,
    oki_frac: f64,
    /// Main CPU cycles until the watchdog resets the board (MAME `airbustr.cpp`, 3 s); a read of
    /// CALC1 register 0 restarts it (`kaneko_hit_type0_r`). The game waits for it after its
    /// power-on RAM test.
    watchdog_left: u64,
    fb: Framebuffer,
}

impl AirbustrBoard {
    /// The watchdog's reset: the CPUs, banks, latches and sound chips, with RAM kept (MAME
    /// `running_machine::soft_reset`).
    fn watchdog_reset(&mut self) {
        self.main_z80.reset();
        self.sub_z80.reset();
        self.audio_z80.reset();
        self.st.soft_reset();
        self.watchdog_left = AIRBUSTR_WATCHDOG_CYCLES;
    }

    /// Constructs an `AirbustrBoard` from a loaded ROM set.
    pub fn new(loaded: &LoadedRomSet, _config: &DriverConfig) -> Result<Self, String> {
        let rom_set = loaded.desc;
        let has_calc1 = rom_set.shortname != "airbustrb";
        let main_rom = loaded.region("maincpu").map(<[u8]>::to_vec).unwrap_or_default();
        let sub_rom = loaded.region("subcpu").map(<[u8]>::to_vec).unwrap_or_default();
        let audio_rom = loaded.region("audiocpu").map(<[u8]>::to_vec).unwrap_or_default();
        let oki_rom = loaded.region("oki").map(<[u8]>::to_vec).unwrap_or_default();
        let tiles_rom = loaded.region("tiles").map(<[u8]>::to_vec).unwrap_or_default();
        let spr_rom = loaded.region("sprites").map(<[u8]>::to_vec).unwrap_or_default();

        let mut st = AirbustrState {
            has_calc1,
            main_rom: Arc::from(main_rom),
            sub_rom: Arc::from(sub_rom),
            audio_rom: Arc::from(audio_rom),
            oki_rom: Arc::from(oki_rom),
            tiles_rom: Arc::from(tiles_rom),
            main_bank: 0,
            sub_bank: 0,
            audio_bank: 0,
            main_ram: [0; 0x1000],
            dev_ram: [0; 0x1000],
            shared_ram: [0; 0x1000],
            sub_ram: [0; 0x1A00],
            audio_ram: [0; 0x2000],
            videoram: [[0; 0x400]; 2],
            colorram: [[0; 0x400]; 2],
            palette_ram: [0; 0x600],
            palette_rgba: [[0, 0, 0, 0xFF]; 768],
            scrollx: [0, 0],
            scrolly: [0, 0],
            highbits: 0,
            flip_screen: false,
            pandora: KanekoPandora::new(spr_rom, PandoraGfxLayout::StandardMsb, 512),
            calc1: KanekoHit::new(0),
            ym2203: Ym2203::new(),
            oki: Oki6295::new(false),
            soundlatch_sub_to_snd: 0,
            soundlatch_sub_to_snd_pending: false,
            soundlatch_snd_to_sub: 0,
            soundlatch_snd_to_sub_pending: false,
            main_irq_vec: None,
            sub_irq_vec: None,
            sub_nmi_pending: false,
            dsw1: 0xFF,
            dsw2: 0xFF,
            input: FrameInput::default(),
        };
        st.reset();
        let mut main_z80 = crate::z80::power_on();
        let mut sub_z80 = crate::z80::power_on();
        let mut audio_z80 = crate::z80::power_on();
        main_z80.reset();
        sub_z80.reset();
        audio_z80.reset();

        Ok(Self {
            rom_set,
            main_z80,
            sub_z80,
            audio_z80,
            st,
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            ym_buf: Vec::with_capacity(1024),
            oki_buf: Vec::with_capacity(512),
            z80_frac: 0.0,
            ym_frac: 0.0,
            oki_frac: 0.0,
            watchdog_left: AIRBUSTR_WATCHDOG_CYCLES,
            fb: Framebuffer::new(256, 224),
        })
    }

    fn draw_tilemap_layer(&mut self, layer: usize, transparent: bool) {
        if self.st.tiles_rom.is_empty() {
            return;
        }
        let scx_raw = (((usize::from(self.st.highbits) << (6 + (layer << 1))) & 0x100)
            + usize::from(self.st.scrollx[layer])) as i32;
        let scy_raw = (((usize::from(self.st.highbits) << (5 + (layer << 1))) & 0x100)
            + usize::from(self.st.scrolly[layer])) as i32;
        let dx = if self.st.flip_screen { 0x6A } else { 0x94 };
        let dy = if self.st.flip_screen { 0x1FF } else { 0x100 };
        let sx_base = scx_raw + dx;
        let sy_base = scy_raw + dy;
        let rgba = self.fb.rgba_mut();

        for y in 0..224usize {
            let sy = y + 16;
            let map_y = if self.st.flip_screen {
                (255 - sy as i32 + sy_base) & 0x1FF
            } else {
                (sy as i32 + sy_base) & 0x1FF
            } as usize;
            let ty = map_y >> 4;
            let py = map_y & 15;
            let row_off = y * 256;
            for sx in 0..256usize {
                let map_x = if self.st.flip_screen {
                    (255 - sx as i32 + sx_base) & 0x1FF
                } else {
                    (sx as i32 + sx_base) & 0x1FF
                } as usize;
                let tx = map_x >> 4;
                let px = map_x & 15;
                let tidx = ty * 32 + tx;
                let attr = self.st.colorram[layer][tidx];
                let code =
                    usize::from(self.st.videoram[layer][tidx]) + (usize::from(attr & 0x0F) << 8);
                let color = usize::from(attr >> 4) + ((layer ^ 1) << 4);
                let pix = decode_16x16x4_lsb(&self.st.tiles_rom, code, px, py);
                if !transparent || pix != 0 {
                    let pen = (color * 16 + usize::from(pix)) % 768;
                    let dst = (row_off + sx) * 4;
                    rgba[dst..dst + 4].copy_from_slice(&self.st.palette_rgba[pen]);
                }
            }
        }
    }
}

impl ArcadeDriver for AirbustrBoard {
    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.st.main_ram)
    }

    fn rom_set(&self) -> &'static RomSetDesc {
        self.rom_set
    }
    fn hardware_summary(&self) -> String {
        "Kaneko Air Buster (3x Z80 6 MHz, YM2203, OKI M6295, Pandora sprites)".to_owned()
    }
    fn reset(&mut self) {
        self.st.reset();
        self.main_z80.reset();
        self.sub_z80.reset();
        self.audio_z80.reset();
        self.mixer.reset();
        self.z80_frac = 0.0;
        self.ym_frac = 0.0;
        self.oki_frac = 0.0;
        self.watchdog_left = AIRBUSTR_WATCHDOG_CYCLES;
        clear_fb(&mut self.fb);
    }
    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.st.input = *input;
        let dsw1 = if input.service_active { self.st.dsw1 & !0x04 } else { self.st.dsw1 };
        self.st.ym2203.set_port_a(dsw1);
        self.st.ym2203.set_port_b(self.st.dsw2);

        const REFRESH: f64 = 57.4;
        const LINES: usize = 256;
        let line_hz = REFRESH * LINES as f64;
        let z80_per_line = 6_000_000.0 / line_hz;
        let oki_per_line = (3_000_000.0 / 165.0) / line_hz;
        self.ym_buf.clear();
        self.oki_buf.clear();

        for line in 0..LINES {
            if line == 64 {
                self.st.main_irq_vec = Some(0xFD);
            } else if line == 240 {
                self.st.main_irq_vec = Some(0xFF);
                self.st.sub_irq_vec = Some(0xFD);
                self.st.pandora.eof();
            }

            self.z80_frac += z80_per_line;
            let step = self.z80_frac as u64;
            self.z80_frac -= step as f64;
            if step > 0 {
                if self.watchdog_left <= step {
                    self.watchdog_reset();
                } else {
                    self.watchdog_left -= step;
                }
                let t0 = self.main_z80.cycles().saturating_add(step);
                crate::trace::run_z80(&mut self.main_z80, &mut AirbustrMainBus(&mut self.st), t0);
                if self.st.calc1.watchdog_kicked {
                    self.st.calc1.watchdog_kicked = false;
                    self.watchdog_left = AIRBUSTR_WATCHDOG_CYCLES;
                }
                let t1 = self.sub_z80.cycles().saturating_add(step);
                self.sub_z80.run(&mut AirbustrSubBus(&mut self.st), t1);
                let t2 = self.audio_z80.cycles().saturating_add(step);
                self.audio_z80.run(&mut AirbustrAudioBus(&mut self.st), t2);
            }

            let ym_per_line =
                (3_000_000.0 / f64::from(self.st.ym2203.clocks_per_sample())) / line_hz;
            self.ym_frac += ym_per_line;
            let yn = self.ym_frac as usize;
            self.ym_frac -= yn as f64;
            for _ in 0..yn {
                let s = half(
                    self.st
                        .ym2203
                        .step_sample_mixed(route(0.50, YM2203_FM), route(0.25, YM2203_SSG)),
                );
                if render_audio {
                    self.ym_buf.push(s);
                }
            }

            self.oki_frac += oki_per_line;
            let on = self.oki_frac as usize;
            self.oki_frac -= on as f64;
            for _ in 0..on {
                let s = self.st.oki.step_sample(&self.st.oki_rom);
                if render_audio {
                    self.oki_buf.push(s);
                }
            }
        }

        if render_video {
            self.draw_tilemap_layer(0, false);
            self.draw_tilemap_layer(1, true);
            let rgba = self.fb.rgba_mut();
            self.st.pandora.update_fb(false, 0, 16, 256, 224, &self.st.palette_rgba, rgba);
        }

        if render_audio {
            let out_frames = ((DEFAULT_SAMPLE_RATE as f64) / REFRESH).round() as usize;
            self.mixer.begin_frame(out_frames);
            if !self.ym_buf.is_empty() {
                self.mixer.mix_resampled_mono(&self.ym_buf, DOUBLE);
            }
            if !self.oki_buf.is_empty() {
                self.mixer.mix_resampled_mono(&self.oki_buf, route(0.80, MSM6295));
            }
            self.mixer.finish_frame(false);
        }
    }
    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }
    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }
    fn apply_config(&mut self, _config: &DriverConfig) {}
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"ABST", 2, |io, v| {
            self.main_z80.state(io);
            self.sub_z80.state(io);
            self.audio_z80.state(io);
            self.mixer.state(io);
            self.st.main_bank.state(io);
            self.st.sub_bank.state(io);
            self.st.audio_bank.state(io);
            self.st.main_ram.state(io);
            self.st.dev_ram.state(io);
            self.st.shared_ram.state(io);
            self.st.sub_ram.state(io);
            self.st.audio_ram.state(io);
            self.st.videoram[0].state(io);
            self.st.videoram[1].state(io);
            self.st.colorram[0].state(io);
            self.st.colorram[1].state(io);
            self.st.palette_ram.state(io);
            self.st.scrollx.state(io);
            self.st.scrolly.state(io);
            self.st.highbits.state(io);
            self.st.flip_screen.state(io);
            self.st.pandora.state(io);
            self.st.calc1.state(io);
            self.st.ym2203.state(io);
            self.st.oki.state(io);
            self.st.soundlatch_sub_to_snd.state(io);
            self.st.soundlatch_sub_to_snd_pending.state(io);
            self.st.soundlatch_snd_to_sub.state(io);
            self.st.soundlatch_snd_to_sub_pending.state(io);
            let mut mv = self.st.main_irq_vec.unwrap_or(0);
            let mut mp = self.st.main_irq_vec.is_some();
            mv.state(io);
            mp.state(io);
            self.st.main_irq_vec = if mp { Some(mv) } else { None };
            let mut sv = self.st.sub_irq_vec.unwrap_or(0);
            let mut sp = self.st.sub_irq_vec.is_some();
            sv.state(io);
            sp.state(io);
            self.st.sub_irq_vec = if sp { Some(sv) } else { None };
            self.st.sub_nmi_pending.state(io);
            self.z80_frac.state(io);
            self.ym_frac.state(io);
            self.oki_frac.state(io);
            if v >= 2 {
                self.watchdog_left.state(io);
            } else {
                self.watchdog_left = AIRBUSTR_WATCHDOG_CYCLES;
            }
        });
        if io.loading() {
            for i in 0..768 {
                self.st.update_palette_entry(i);
            }
        }
    }
}

// ============================================================================
// 2. DJ BOY
// ============================================================================

struct DjboyState {
    bankxor: u8,
    main_rom: Arc<[u8]>,
    sub_rom: Arc<[u8]>,
    sound_rom: Arc<[u8]>,
    beast_rom: Arc<[u8]>,
    oki_rom: Arc<[u8]>,
    bg_rom: Arc<[u8]>,

    main_bank0: u8,
    sub_bank: u8,
    sound_bank: u8,
    videoreg: u8,
    scrollx: u8,
    scrolly: u8,

    shared_ram: [u8; 0x2000],
    videoram: [u8; 0x1000],
    palette_ram: [u8; 0x400],
    palette_rgba: [[u8; 4]; 512],
    sub_ram: [u8; 0x500],
    sound_ram: [u8; 0x2000],

    pandora: KanekoPandora,
    ym2203: Ym2203,
    oki_l: Oki6295,
    oki_r: Oki6295,

    soundlatch: u8,
    soundlatch_pending: bool,
    sublatch: u8,
    sublatch_pending: bool,
    beastlatch: u8,
    beastlatch_pending: bool,
    beast_p: [u8; 4],
    sub_reset_held: bool,

    main_irq_vec: Option<u8>,
    main_nmi_pending: bool,
    sub_irq_pending: bool,
    input: FrameInput,
}

impl DjboyState {
    fn reset(&mut self) {
        self.main_bank0 = 0;
        self.sub_bank = 0;
        self.sound_bank = 0;
        self.videoreg = 0;
        self.scrollx = 0;
        self.scrolly = 0;
        self.shared_ram.fill(0);
        self.videoram.fill(0);
        self.palette_ram.fill(0);
        self.palette_rgba.fill([0, 0, 0, 0xFF]);
        self.sub_ram.fill(0);
        self.sound_ram.fill(0);
        self.pandora.reset();
        self.ym2203.reset();
        self.oki_l.reset();
        self.oki_r.reset();
        self.soundlatch = 0;
        self.soundlatch_pending = false;
        self.sublatch = 0;
        self.sublatch_pending = false;
        self.beastlatch = 0;
        self.beastlatch_pending = false;
        self.beast_p = [0xFF; 4];
        self.sub_reset_held = false;
        self.main_irq_vec = None;
        self.main_nmi_pending = false;
        self.sub_irq_pending = false;
    }

    fn read_in(&self, idx: usize) -> u8 {
        match idx {
            0 => {
                let p1 = self.input.pads[0];
                let p2 = self.input.pads[1];
                let mut v = 0xFFu8;
                if p1.has(ArcadePad::START) {
                    v &= !0x01;
                }
                if p2.has(ArcadePad::START) {
                    v &= !0x02;
                }
                if p1.has(ArcadePad::COIN) {
                    v &= !0x04;
                }
                if p2.has(ArcadePad::COIN) {
                    v &= !0x08;
                }
                v
            }
            1 | 2 => {
                let p = self.input.pads[idx - 1];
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
                v
            }
            _ => 0xFF,
        }
    }
}

struct DjboyMainBus<'a>(&'a mut DjboyState);
impl Z80Bus for DjboyMainBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0xAFFF => self.0.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0xB000..=0xBFFF => self.0.pandora.read8(usize::from(addr - 0xB000)),
            0xC000..=0xDFFF => {
                let off =
                    usize::from(self.0.main_bank0 & 0x1F) * 0x2000 + usize::from(addr - 0xC000);
                self.0.main_rom.get(off).copied().unwrap_or(0xFF)
            }
            0xE000..=0xFFFF => self.0.shared_ram[usize::from(addr - 0xE000)],
        }
    }
    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0xB000..=0xBFFF => self.0.pandora.write8(usize::from(addr - 0xB000), val),
            0xE000..=0xFFFF => self.0.shared_ram[usize::from(addr - 0xE000)] = val,
            _ => {}
        }
    }
    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }
    fn output(&mut self, port: u16, val: u8, _at: u64) -> u32 {
        if (port & 0xFF) == 0 {
            self.0.main_bank0 = val ^ self.0.bankxor;
        }
        0
    }
    fn int(&mut self, _at: u64) -> bool {
        self.0.main_irq_vec.is_some()
    }
    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.0.main_irq_vec.take().unwrap_or(0xFF)
    }
    fn nmi(&mut self, _at: u64) -> bool {
        if self.0.main_nmi_pending {
            self.0.main_nmi_pending = false;
            true
        } else {
            false
        }
    }
    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.0.main_nmi_pending { at } else { u64::MAX }
    }
}

struct DjboySubBus<'a>(&'a mut DjboyState);
impl Z80Bus for DjboySubBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.0.sub_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x8000..=0xBFFF => {
                let b = self.0.sub_bank & 0x0F;
                let base = if b >= 8 {
                    0x10000 + usize::from(b - 8) * 0x4000
                } else {
                    usize::from(b & 3) * 0x4000
                };
                self.0.sub_rom.get(base + usize::from(addr - 0x8000)).copied().unwrap_or(0xFF)
            }
            0xC000..=0xCFFF => self.0.videoram[usize::from(addr - 0xC000)],
            0xD000..=0xD3FF => self.0.palette_ram[usize::from(addr - 0xD000)],
            0xD400..=0xD8FF => self.0.sub_ram[usize::from(addr - 0xD400)],
            0xE000..=0xFFFF => self.0.shared_ram[usize::from(addr - 0xE000)],
            _ => 0xFF,
        }
    }
    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0xC000..=0xCFFF => self.0.videoram[usize::from(addr - 0xC000)] = val,
            0xD000..=0xD3FF => {
                let off = usize::from(addr - 0xD000);
                self.0.palette_ram[off] = val;
                let idx = off >> 1;
                let raw = u16::from_be_bytes([
                    self.0.palette_ram[idx * 2],
                    self.0.palette_ram[idx * 2 + 1],
                ]);
                self.0.palette_rgba[idx] = xrgb444_to_rgba(raw);
            }
            0xD400..=0xD8FF => self.0.sub_ram[usize::from(addr - 0xD400)] = val,
            0xE000..=0xFFFF => self.0.shared_ram[usize::from(addr - 0xE000)] = val,
            _ => {}
        }
    }
    fn input(&mut self, port: u16, _at: u64) -> u8 {
        match (port & 0xFF) as u8 {
            0x04 => {
                self.0.sublatch_pending = false;
                self.0.sublatch
            }
            0x0C => {
                (if self.0.sublatch_pending { 0x00 } else { 0x04 })
                    | (if self.0.beastlatch_pending { 0x08 } else { 0x00 })
            }
            _ => 0xFF,
        }
    }
    fn output(&mut self, port: u16, val: u8, _at: u64) -> u32 {
        match (port & 0xFF) as u8 {
            0x00 => {
                self.0.videoreg = val;
                if (val & 0x0C) != 4 {
                    self.0.sub_bank = val & 0x0F;
                }
            }
            0x02 => {
                self.0.soundlatch = val;
                self.0.soundlatch_pending = true;
            }
            0x04 => {
                self.0.beastlatch = val;
                self.0.beastlatch_pending = true;
            }
            0x06 => self.0.scrolly = val,
            0x08 => self.0.scrollx = val,
            0x0A => self.0.main_nmi_pending = true,
            _ => {}
        }
        0
    }
    fn int(&mut self, _at: u64) -> bool {
        self.0.sub_irq_pending
    }
    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.0.sub_irq_pending = false;
        0xFF
    }
}

struct DjboySoundBus<'a>(&'a mut DjboyState);
impl Z80Bus for DjboySoundBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.0.sound_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x8000..=0xBFFF => {
                let off = usize::from(self.0.sound_bank & 7) * 0x4000 + usize::from(addr - 0x8000);
                self.0.sound_rom.get(off).copied().unwrap_or(0xFF)
            }
            0xC000..=0xDFFF => self.0.sound_ram[usize::from(addr - 0xC000)],
            _ => 0xFF,
        }
    }
    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        if (0xC000..=0xDFFF).contains(&addr) {
            self.0.sound_ram[usize::from(addr - 0xC000)] = val;
        }
    }
    fn input(&mut self, port: u16, _at: u64) -> u8 {
        match (port & 0xFF) as u8 {
            0x02 | 0x03 => self.0.ym2203.read_port((port & 1) as u8),
            0x04 => {
                self.0.soundlatch_pending = false;
                self.0.soundlatch
            }
            0x06 => self.0.oki_l.read_status(),
            0x07 => self.0.oki_r.read_status(),
            _ => 0xFF,
        }
    }
    fn output(&mut self, port: u16, val: u8, _at: u64) -> u32 {
        match (port & 0xFF) as u8 {
            0x00 => self.0.sound_bank = val & 7,
            0x02 | 0x03 => self.0.ym2203.write_port((port & 1) as u8, val),
            0x06 => self.0.oki_l.write(val, &self.0.oki_rom),
            0x07 => self.0.oki_r.write(val, &self.0.oki_rom),
            _ => {}
        }
        0
    }
    fn int(&mut self, _at: u64) -> bool {
        self.0.ym2203.irq()
    }
    fn nmi(&mut self, _at: u64) -> bool {
        let p = self.0.soundlatch_pending;
        self.0.soundlatch_pending = false;
        p
    }
    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.0.soundlatch_pending { at } else { u64::MAX }
    }
}

struct DjboyBeastBus<'a>(&'a mut DjboyState);
impl Mcs51Bus for DjboyBeastBus<'_> {
    fn program(&mut self, address: u16, _at: u64) -> u8 {
        if self.0.beast_rom.is_empty() {
            0
        } else {
            self.0.beast_rom[usize::from(address) % self.0.beast_rom.len()]
        }
    }
    fn read_port(&mut self, port: u8, _latch: u8, _at: u64) -> u8 {
        match port {
            0 => 0,
            1 => {
                if (self.0.beast_p[0] & 0x01) == 0 {
                    self.0.beastlatch
                } else {
                    0
                }
            }
            2 => match (self.0.beast_p[0] >> 2) & 3 {
                0 => self.0.read_in(1),
                1 => self.0.read_in(2),
                2 => self.0.read_in(0),
                _ => 0xFF,
            },
            3 => {
                let dsw1 = if self.0.input.service_active { !0x04u8 } else { 0xFFu8 };
                let dsw2 = !0x80u8;
                let sel = (self.0.beast_p[0] >> 5) & 3;
                let dsw = (((dsw2 >> (4 + sel)) & 1) << 3)
                    | (((dsw2 >> sel) & 1) << 2)
                    | (((dsw1 >> (4 + sel)) & 1) << 1)
                    | ((dsw1 >> sel) & 1);
                (dsw << 4)
                    | (if self.0.beastlatch_pending { 0x00 } else { 0x04 })
                    | (if self.0.sublatch_pending { 0x08 } else { 0x00 })
            }
            _ => 0xFF,
        }
    }
    fn write_port(&mut self, port: u8, value: u8, _at: u64) {
        match port {
            0 => {
                if (self.0.beast_p[0] & 0x02) == 0 && (value & 0x02) != 0 {
                    self.0.sublatch = self.0.beast_p[1];
                    self.0.sublatch_pending = true;
                }
                if (value & 0x01) == 0 {
                    self.0.beastlatch_pending = false;
                }
                self.0.beast_p[0] = value;
            }
            1 => self.0.beast_p[1] = value,
            2 => self.0.beast_p[2] = value,
            3 => {
                self.0.beast_p[3] = value;
                self.0.sub_reset_held = (value & 0x02) == 0;
            }
            _ => {}
        }
    }
    fn int0(&mut self, _at: u64) -> bool {
        self.0.beastlatch_pending
    }
}

/// DJ Boy arcade board driver.
pub struct DjboyBoard {
    rom_set: &'static RomSetDesc,
    main_z80: Z80Cpu,
    sub_z80: Z80Cpu,
    sound_z80: Z80Cpu,
    beast: Mcs51Cpu,
    st: DjboyState,
    mixer: AudioMixer,
    ym_buf: Vec<i16>,
    oki_stereo_buf: Vec<i16>,
    z80_frac: f64,
    mcu_frac: f64,
    ym_frac: f64,
    oki_frac: f64,
    fb: Framebuffer,
}

impl DjboyBoard {
    /// Constructs a `DjboyBoard` from a loaded ROM set.
    pub fn new(loaded: &LoadedRomSet, _config: &DriverConfig) -> Result<Self, String> {
        let rom_set = loaded.desc;
        let bankxor = if matches!(rom_set.shortname, "djboyj" | "djboyja") { 0x1F } else { 0x00 };
        let spr_rom = loaded.region("sprites").map(<[u8]>::to_vec).unwrap_or_default();
        let mut st = DjboyState {
            bankxor,
            main_rom: Arc::from(loaded.region("maincpu").map(<[u8]>::to_vec).unwrap_or_default()),
            sub_rom: Arc::from(loaded.region("subcpu").map(<[u8]>::to_vec).unwrap_or_default()),
            sound_rom: Arc::from(loaded.region("soundcpu").map(<[u8]>::to_vec).unwrap_or_default()),
            beast_rom: Arc::from(loaded.region("beast").map(<[u8]>::to_vec).unwrap_or_default()),
            oki_rom: Arc::from(loaded.region("oki").map(<[u8]>::to_vec).unwrap_or_default()),
            bg_rom: Arc::from(loaded.region("bgtiles").map(<[u8]>::to_vec).unwrap_or_default()),
            main_bank0: 0,
            sub_bank: 0,
            sound_bank: 0,
            videoreg: 0,
            scrollx: 0,
            scrolly: 0,
            shared_ram: [0; 0x2000],
            videoram: [0; 0x1000],
            palette_ram: [0; 0x400],
            palette_rgba: [[0, 0, 0, 0xFF]; 512],
            sub_ram: [0; 0x500],
            sound_ram: [0; 0x2000],
            pandora: KanekoPandora::new(spr_rom, PandoraGfxLayout::StandardMsb, 0x100),
            ym2203: Ym2203::new(),
            oki_l: Oki6295::new(false),
            oki_r: Oki6295::new(false),
            soundlatch: 0,
            soundlatch_pending: false,
            sublatch: 0,
            sublatch_pending: false,
            beastlatch: 0,
            beastlatch_pending: false,
            beast_p: [0xFF; 4],
            sub_reset_held: false,
            main_irq_vec: None,
            main_nmi_pending: false,
            sub_irq_pending: false,
            input: FrameInput::default(),
        };
        st.reset();
        let mut main_z80 = crate::z80::power_on();
        let mut sub_z80 = crate::z80::power_on();
        let mut sound_z80 = crate::z80::power_on();
        let mut beast = Mcs51Cpu::new(Mcs51Model::I8051);
        main_z80.reset();
        sub_z80.reset();
        sound_z80.reset();
        beast.reset();

        Ok(Self {
            rom_set,
            main_z80,
            sub_z80,
            sound_z80,
            beast,
            st,
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            ym_buf: Vec::with_capacity(1024),
            oki_stereo_buf: Vec::with_capacity(1024),
            z80_frac: 0.0,
            mcu_frac: 0.0,
            ym_frac: 0.0,
            oki_frac: 0.0,
            fb: Framebuffer::new(256, 224),
        })
    }
}

impl ArcadeDriver for DjboyBoard {
    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.st.shared_ram)
    }

    fn rom_set(&self) -> &'static RomSetDesc {
        self.rom_set
    }
    fn hardware_summary(&self) -> String {
        "Kaneko DJ Boy (3x Z80 6 MHz, BEAST 80C51 MCU, YM2203, 2x OKI M6295, Pandora)".to_owned()
    }
    fn reset(&mut self) {
        self.st.reset();
        self.main_z80.reset();
        self.sub_z80.reset();
        self.sound_z80.reset();
        self.beast.reset();
        self.mixer.reset();
        self.z80_frac = 0.0;
        self.mcu_frac = 0.0;
        self.ym_frac = 0.0;
        self.oki_frac = 0.0;
        clear_fb(&mut self.fb);
    }
    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.st.input = *input;
        const REFRESH: f64 = 57.5;
        const LINES: usize = 256;
        let line_hz = REFRESH * LINES as f64;
        let z80_per_line = 6_000_000.0 / line_hz;
        let mcu_per_line = (6_000_000.0 / 12.0) / line_hz;
        let oki_per_line = (1_500_000.0 / 165.0) / line_hz;
        self.ym_buf.clear();
        self.oki_stereo_buf.clear();

        for line in 0..LINES {
            if line == 64 {
                self.st.main_irq_vec = Some(0xFF);
            } else if line == 240 {
                self.st.main_irq_vec = Some(0xFD);
                self.st.sub_irq_pending = true;
                self.st.pandora.eof();
            }

            self.z80_frac += z80_per_line;
            let zstep = self.z80_frac as u64;
            self.z80_frac -= zstep as f64;

            self.mcu_frac += mcu_per_line;
            let mstep = self.mcu_frac as u64;
            self.mcu_frac -= mstep as f64;

            if mstep > 0 {
                let prev_reset = self.st.sub_reset_held;
                let tm = self.beast.cycles().saturating_add(mstep);
                self.beast.run(&mut DjboyBeastBus(&mut self.st), tm);
                if prev_reset && !self.st.sub_reset_held {
                    self.sub_z80.reset();
                }
            }
            if zstep > 0 {
                let t0 = self.main_z80.cycles().saturating_add(zstep);
                self.main_z80.run(&mut DjboyMainBus(&mut self.st), t0);
                if self.st.sub_reset_held {
                    self.sub_z80.reset();
                } else {
                    let t1 = self.sub_z80.cycles().saturating_add(zstep);
                    self.sub_z80.run(&mut DjboySubBus(&mut self.st), t1);
                }
                let t2 = self.sound_z80.cycles().saturating_add(zstep);
                self.sound_z80.run(&mut DjboySoundBus(&mut self.st), t2);
            }

            let ym_per_line =
                (3_000_000.0 / f64::from(self.st.ym2203.clocks_per_sample())) / line_hz;
            self.ym_frac += ym_per_line;
            let yn = self.ym_frac as usize;
            self.ym_frac -= yn as f64;
            for _ in 0..yn {
                let s = half(
                    self.st
                        .ym2203
                        .step_sample_mixed(route(0.40, YM2203_FM), route(0.40, YM2203_SSG)),
                );
                if render_audio {
                    self.ym_buf.push(s);
                }
            }

            self.oki_frac += oki_per_line;
            let on = self.oki_frac as usize;
            self.oki_frac -= on as f64;
            for _ in 0..on {
                let sl = self.st.oki_l.step_sample(&self.st.oki_rom);
                let sr = self.st.oki_r.step_sample(&self.st.oki_rom);
                if render_audio {
                    self.oki_stereo_buf.push(sl);
                    self.oki_stereo_buf.push(sr);
                }
            }
        }

        if render_video {
            let rgba = self.fb.rgba_mut();
            if !self.st.bg_rom.is_empty() {
                let scrollx = (i32::from(self.st.scrollx)
                    | ((i32::from(self.st.videoreg & 0xC0)) << 2))
                    - 0x391;
                let scrolly =
                    i32::from(self.st.scrolly) | ((i32::from(self.st.videoreg & 0x20)) << 3);
                for y in 0..224usize {
                    let sy = y + 16;
                    let map_y = ((sy as i32 + scrolly) & 0x1FF) as usize;
                    let ty = map_y >> 4;
                    let py = map_y & 15;
                    let row_off = y * 256;
                    for sx in 0..256usize {
                        let map_x = ((sx as i32 + scrollx) & 0x3FF) as usize;
                        let tx = map_x >> 4;
                        let px = map_x & 15;
                        let tidx = ty * 64 + tx;
                        let attr = self.st.videoram[tidx + 0x800];
                        let mut code =
                            usize::from(self.st.videoram[tidx]) + (usize::from(attr & 0x0F) << 8);
                        let color = usize::from(attr >> 4);
                        if (color & 8) != 0 {
                            code |= 0x1000;
                        }
                        let pix = decode_16x16x4_msb(&self.st.bg_rom, code, px, py);
                        let pen = (color * 16 + usize::from(pix)) & 0x1FF;
                        let dst = (row_off + sx) * 4;
                        rgba[dst..dst + 4].copy_from_slice(&self.st.palette_rgba[pen]);
                    }
                }
            } else {
                clear_fb(&mut self.fb);
            }
            let rgba = self.fb.rgba_mut();
            self.st.pandora.update_fb(false, 0, 16, 256, 224, &self.st.palette_rgba, rgba);
        }

        if render_audio {
            let out_frames = ((DEFAULT_SAMPLE_RATE as f64) / REFRESH).round() as usize;
            self.mixer.begin_frame(out_frames);
            if !self.ym_buf.is_empty() {
                self.mixer.mix_resampled_mono(&self.ym_buf, DOUBLE);
            }
            if !self.oki_stereo_buf.is_empty() {
                self.mixer.mix_resampled_stereo(&self.oki_stereo_buf, route(0.50, MSM6295));
            }
            self.mixer.finish_frame(false);
        }
    }
    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }
    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }
    fn apply_config(&mut self, _config: &DriverConfig) {}
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"DJBY", 1, |io, _| {
            self.main_z80.state(io);
            self.sub_z80.state(io);
            self.sound_z80.state(io);
            self.beast.state(io);
            self.mixer.state(io);
            self.st.main_bank0.state(io);
            self.st.sub_bank.state(io);
            self.st.sound_bank.state(io);
            self.st.videoreg.state(io);
            self.st.scrollx.state(io);
            self.st.scrolly.state(io);
            self.st.shared_ram.state(io);
            self.st.videoram.state(io);
            self.st.palette_ram.state(io);
            self.st.sub_ram.state(io);
            self.st.sound_ram.state(io);
            self.st.pandora.state(io);
            self.st.ym2203.state(io);
            self.st.oki_l.state(io);
            self.st.oki_r.state(io);
            self.st.soundlatch.state(io);
            self.st.soundlatch_pending.state(io);
            self.st.sublatch.state(io);
            self.st.sublatch_pending.state(io);
            self.st.beastlatch.state(io);
            self.st.beastlatch_pending.state(io);
            self.st.beast_p.state(io);
            self.st.sub_reset_held.state(io);
            let mut mv = self.st.main_irq_vec.unwrap_or(0);
            let mut mp = self.st.main_irq_vec.is_some();
            mv.state(io);
            mp.state(io);
            self.st.main_irq_vec = if mp { Some(mv) } else { None };
            self.st.main_nmi_pending.state(io);
            self.st.sub_irq_pending.state(io);
            self.z80_frac.state(io);
            self.mcu_frac.state(io);
            self.ym_frac.state(io);
            self.oki_frac.state(io);
        });
        if io.loading() {
            for i in 0..512 {
                let raw = u16::from_be_bytes([
                    self.st.palette_ram[i * 2],
                    self.st.palette_ram[i * 2 + 1],
                ]);
                self.st.palette_rgba[i] = xrgb444_to_rgba(raw);
            }
        }
    }
}

// ============================================================================
// 3. GALS PANIC (PAMERA-04 / Pandora)
// ============================================================================

struct GalpanicState {
    has_calc1: bool,
    main_rom: Arc<[u8]>,
    oki_rom_full: Arc<[u8]>,
    oki_window: Vec<u8>,

    fg_ram: Vec<u16>,
    bg_ram: Vec<u16>,
    palette_ram: [u16; 0x400],
    palette_rgba: [[u8; 4]; 0x400],
    work_ram: [u16; 0x1800],
    pandora: KanekoPandora,
    calc1: KanekoHit,
    oki: Oki6295,
    oki_bank: u8,
    irq_mask: u8,
    input: FrameInput,
}

impl GalpanicState {
    fn rebuild_oki_window(&mut self) {
        self.oki_window.resize(0x40000, 0);
        if self.oki_rom_full.is_empty() {
            self.oki_window.fill(0);
            return;
        }
        let fixed_len = 0x30000usize.min(self.oki_rom_full.len());
        self.oki_window[..fixed_len].copy_from_slice(&self.oki_rom_full[..fixed_len]);
        let bank_off = (usize::from(self.oki_bank & 0x0F) * 0x10000) % self.oki_rom_full.len();
        let copy_len = 0x10000usize.min(self.oki_rom_full.len() - bank_off);
        self.oki_window[0x30000..0x30000 + copy_len]
            .copy_from_slice(&self.oki_rom_full[bank_off..bank_off + copy_len]);
    }

    fn reset(&mut self) {
        self.fg_ram.fill(0);
        self.bg_ram.fill(0);
        self.palette_ram.fill(0);
        self.palette_rgba.fill([0, 0, 0, 0xFF]);
        self.work_ram.fill(0);
        self.pandora.reset();
        self.calc1.reset();
        self.oki.reset();
        self.oki_bank = 0;
        self.rebuild_oki_window();
        self.irq_mask = 0;
    }

    fn read_dsw(&self, idx: usize) -> u16 {
        let mut lo = 0xFFu8;
        if idx == 0 && self.input.service_active {
            lo &= !0x04;
        }
        let p = self.input.pads[idx];
        let mut hi = 0xFFu8;
        if p.has(ArcadePad::UP) {
            hi &= !0x01;
        }
        if p.has(ArcadePad::DOWN) {
            hi &= !0x02;
        }
        if p.has(ArcadePad::LEFT) {
            hi &= !0x04;
        }
        if p.has(ArcadePad::RIGHT) {
            hi &= !0x08;
        }
        if p.has(ArcadePad::BTN1) {
            hi &= !0x10;
        }
        if p.has(ArcadePad::BTN2) {
            hi &= !0x20;
        }
        (u16::from(hi) << 8) | u16::from(lo)
    }

    fn read_sys(&self) -> u16 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut hi = 0xFFu8;
        if p1.has(ArcadePad::START) {
            hi &= !0x01;
        }
        if p2.has(ArcadePad::START) {
            hi &= !0x02;
        }
        if p1.has(ArcadePad::COIN) {
            hi &= !0x04;
        }
        if p2.has(ArcadePad::COIN) {
            hi &= !0x08;
        }
        (u16::from(hi) << 8) | 0xFF
    }

    fn read_word_inner(&mut self, addr: u32) -> u16 {
        let a = addr & 0xFF_FFFE;
        match a {
            0x00_0000..=0x3F_FFFE => {
                let off = a as usize;
                if off + 1 < self.main_rom.len() {
                    u16::from_be_bytes([self.main_rom[off], self.main_rom[off + 1]])
                } else {
                    0xFFFF
                }
            }
            0x40_0000 => u16::from(self.oki.read_status()),
            0x50_0000..=0x51_FFFE => self.fg_ram[((a - 0x50_0000) >> 1) as usize],
            0x52_0000..=0x53_FFFE => self.bg_ram[((a - 0x52_0000) >> 1) as usize],
            0x60_0000..=0x60_07FE => self.palette_ram[((a - 0x60_0000) >> 1) as usize],
            0x70_0000..=0x70_1FFE => self.pandora.read16_lsb(((a - 0x70_0000) >> 1) as usize),
            0x70_2000..=0x70_4FFE => self.work_ram[((a - 0x70_2000) >> 1) as usize],
            0x80_0000 => self.read_dsw(0),
            0x80_0002 => self.read_dsw(1),
            0x80_0004 => self.read_sys(),
            0xE0_0000..=0xE0_0014 if self.has_calc1 => {
                self.calc1.read16(((a - 0xE0_0000) >> 1) as usize)
            }
            _ => 0,
        }
    }

    fn write_word_inner(&mut self, addr: u32, val: u16, mask: u16) {
        let a = addr & 0xFF_FFFE;
        match a {
            0x40_0000 if (mask & 0x00FF) != 0 => {
                self.oki.write((val & 0xFF) as u8, &self.oki_window);
            }
            0x50_0000..=0x51_FFFE => {
                let idx = ((a - 0x50_0000) >> 1) as usize;
                self.fg_ram[idx] = (self.fg_ram[idx] & !mask) | (val & mask);
            }
            0x52_0000..=0x53_FFFE => {
                let idx = ((a - 0x52_0000) >> 1) as usize;
                self.bg_ram[idx] = (self.bg_ram[idx] & !mask) | (val & mask);
            }
            0x60_0000..=0x60_07FE => {
                let idx = ((a - 0x60_0000) >> 1) as usize;
                let next = (self.palette_ram[idx] & !mask) | (val & mask);
                self.palette_ram[idx] = next;
                self.palette_rgba[idx] = grbx555_to_rgba(next);
            }
            0x70_0000..=0x70_1FFE => {
                self.pandora.write16_lsb(((a - 0x70_0000) >> 1) as usize, val, mask);
            }
            0x70_2000..=0x70_4FFE => {
                let idx = ((a - 0x70_2000) >> 1) as usize;
                self.work_ram[idx] = (self.work_ram[idx] & !mask) | (val & mask);
            }
            0x90_0000 if (mask & 0xFF00) != 0 => {
                self.oki_bank = ((val >> 8) & 0x0F) as u8;
                self.rebuild_oki_window();
                self.pandora.clear_bitmap = (val & 0x8000) != 0;
            }
            0xE0_0000..=0xE0_0014 if self.has_calc1 => {
                self.calc1.write16(((a - 0xE0_0000) >> 1) as usize, val, mask);
            }
            _ => {}
        }
    }
}

impl M68kBus for GalpanicState {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let w = self.read_word_inner(addr);
        if (addr & 1) == 0 { (w >> 8) as u8 } else { (w & 0xFF) as u8 }
    }
    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.read_word_inner(addr)
    }
    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        if (addr & 1) == 0 {
            self.write_word_inner(addr, u16::from(val) << 8, 0xFF00);
        } else {
            self.write_word_inner(addr, u16::from(val), 0x00FF);
        }
    }
    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.write_word_inner(addr, val, 0xFFFF);
    }
    fn ipl(&mut self, _at: u64) -> u8 {
        if (self.irq_mask & (1 << 5)) != 0 {
            5
        } else if (self.irq_mask & (1 << 3)) != 0 {
            3
        } else {
            0
        }
    }
    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level < 8 {
            self.irq_mask &= !(1 << level);
        }
        None
    }
}

/// Gals Panic (Pandora PCB) arcade board driver.
pub struct GalpanicBoard {
    rom_set: &'static RomSetDesc,
    m68k: M68kCpu,
    st: GalpanicState,
    mixer: AudioMixer,
    oki_buf: Vec<i16>,
    m68k_frac: f64,
    oki_frac: f64,
    fb: Framebuffer,
}

impl GalpanicBoard {
    /// Constructs a `GalpanicBoard` from a loaded ROM set.
    pub fn new(loaded: &LoadedRomSet, _config: &DriverConfig) -> Result<Self, String> {
        let rom_set = loaded.desc;
        let has_calc1 = matches!(rom_set.shortname, "galpanicb" | "galpanicc");
        let spr_rom = loaded.region("sprites").map(<[u8]>::to_vec).unwrap_or_default();
        let mut pandora = KanekoPandora::new(spr_rom, PandoraGfxLayout::StandardMsb, 256);
        pandora.yoffset = -16;
        let mut st = GalpanicState {
            has_calc1,
            main_rom: Arc::from(loaded.region("maincpu").map(<[u8]>::to_vec).unwrap_or_default()),
            oki_rom_full: Arc::from(loaded.region("oki").map(<[u8]>::to_vec).unwrap_or_default()),
            oki_window: vec![0; 0x40000],
            fg_ram: vec![0; 0x10000],
            bg_ram: vec![0; 0x10000],
            palette_ram: [0; 0x400],
            palette_rgba: [[0, 0, 0, 0xFF]; 0x400],
            work_ram: [0; 0x1800],
            pandora,
            calc1: KanekoHit::new(0),
            oki: Oki6295::new(false),
            oki_bank: 0,
            irq_mask: 0,
            input: FrameInput::default(),
        };
        st.reset();
        let mut m68k = M68kCpu::new();
        m68k.reset(&mut st);

        Ok(Self {
            rom_set,
            m68k,
            st,
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            oki_buf: Vec::with_capacity(512),
            m68k_frac: 0.0,
            oki_frac: 0.0,
            fb: Framebuffer::new(256, 224),
        })
    }
}

impl ArcadeDriver for GalpanicBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.rom_set
    }
    fn hardware_summary(&self) -> String {
        "Kaneko Gals Panic (68000 12 MHz, OKI M6295, Pandora sprites)".to_owned()
    }
    fn reset(&mut self) {
        self.st.reset();
        self.m68k.reset(&mut self.st);
        self.mixer.reset();
        self.m68k_frac = 0.0;
        self.oki_frac = 0.0;
        clear_fb(&mut self.fb);
    }
    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.st.input = *input;
        const REFRESH: f64 = 60.0;
        const LINES: usize = 256;
        let line_hz = REFRESH * LINES as f64;
        let m68k_per_line = 12_000_000.0 / line_hz;
        let oki_per_line = (2_000_000.0 / 165.0) / line_hz;
        self.oki_buf.clear();

        for line in 0..LINES {
            if line == 32 {
                self.st.irq_mask |= 1 << 5;
                self.m68k.invalidate_irq_cache();
            } else if line == 224 {
                self.st.irq_mask |= 1 << 3;
                self.m68k.invalidate_irq_cache();
                self.st.pandora.eof();
            }

            self.m68k_frac += m68k_per_line;
            let step = self.m68k_frac as u64;
            self.m68k_frac -= step as f64;
            if step > 0 {
                let target = self.m68k.cycles().saturating_add(step);
                self.m68k.run(&mut self.st, target);
            }

            self.oki_frac += oki_per_line;
            let on = self.oki_frac as usize;
            self.oki_frac -= on as f64;
            for _ in 0..on {
                let s = self.st.oki.step_sample(&self.st.oki_window);
                if render_audio {
                    self.oki_buf.push(s);
                }
            }
        }

        if render_video {
            let rgba = self.fb.rgba_mut();
            for y in 0..224usize {
                let row = y * 256;
                for x in 0..256usize {
                    let fg = self.st.fg_ram[row + x];
                    let px = if fg != 0 {
                        self.st.palette_rgba[usize::from(fg) & 0x3FF]
                    } else {
                        bg_rgb555_to_rgba(self.st.bg_ram[row + x])
                    };
                    let dst = (row + x) * 4;
                    rgba[dst..dst + 4].copy_from_slice(&px);
                }
            }
            self.st.pandora.update_fb(false, 0, 0, 256, 224, &self.st.palette_rgba, rgba);
        }

        if render_audio {
            let out_frames = ((DEFAULT_SAMPLE_RATE as f64) / REFRESH).round() as usize;
            self.mixer.begin_frame(out_frames);
            if !self.oki_buf.is_empty() {
                self.mixer.mix_resampled_mono(&self.oki_buf, route(1.0, MSM6295));
            }
            self.mixer.finish_frame(false);
        }
    }
    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }
    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }
    fn apply_config(&mut self, _config: &DriverConfig) {}
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"GLPN", 1, |io, _| {
            self.m68k.state(io);
            self.mixer.state(io);
            state_u16_slice(io, &mut self.st.fg_ram);
            state_u16_slice(io, &mut self.st.bg_ram);
            state_u16_slice(io, &mut self.st.palette_ram);
            state_u16_slice(io, &mut self.st.work_ram);
            self.st.pandora.state(io);
            self.st.calc1.state(io);
            self.st.oki.state(io);
            self.st.oki_bank.state(io);
            self.st.irq_mask.state(io);
            self.m68k_frac.state(io);
            self.oki_frac.state(io);
        });
        if io.loading() {
            for (i, &w) in self.st.palette_ram.iter().enumerate() {
                self.st.palette_rgba[i] = grbx555_to_rgba(w);
            }
            self.st.rebuild_oki_window();
            self.m68k.invalidate_irq_cache();
        }
    }
}

// ============================================================================
// 4. GALS PANIC 3
// ============================================================================

struct Galpani3State {
    main_rom: Arc<[u8]>,
    rlebg_rom: Arc<[u8]>,
    ymz_rom: Vec<u8>,

    work_ram: Vec<u16>,
    palette_ram: Vec<u16>,
    palette_rgba: Vec<[u8; 4]>,
    spriteram: Vec<u16>,
    spriteram32: Vec<u32>,
    sprregs: [u16; 0x20],
    spc_regs: [u32; 0x10],
    mcu_ram: Vec<u8>,
    priority_buffer: Vec<u16>,
    priority_scrollx: u16,
    priority_scrolly: u16,

    eeprom: Eeprom93c46,
    toybox: KanekoToybox,
    grap2: [KanekoGrap2; 3],
    rlespr: KanekoRleSprites,
    ymz: Ymz280b,
    irq_mask: u8,
    input: FrameInput,
}

impl Galpani3State {
    fn reset(&mut self) {
        self.work_ram.fill(0);
        self.palette_ram.fill(0);
        self.palette_rgba.fill([0, 0, 0, 0xFF]);
        self.spriteram.fill(0);
        self.spriteram32.fill(0);
        self.sprregs.fill(0);
        self.spc_regs.fill(0);
        self.mcu_ram.fill(0);
        self.priority_buffer.fill(0);
        self.priority_scrollx = 0;
        self.priority_scrolly = 0;
        self.toybox.reset();
        for g in &mut self.grap2 {
            g.reset();
        }
        self.rlespr.reset();
        self.ymz.reset();
        self.irq_mask = 0;
    }

    fn read_p(&self, idx: usize) -> u16 {
        let p = self.input.pads[idx];
        let mut hi = 0xFFu8;
        if p.has(ArcadePad::UP) {
            hi &= !0x01;
        }
        if p.has(ArcadePad::DOWN) {
            hi &= !0x02;
        }
        if p.has(ArcadePad::LEFT) {
            hi &= !0x04;
        }
        if p.has(ArcadePad::RIGHT) {
            hi &= !0x08;
        }
        if p.has(ArcadePad::BTN1) {
            hi &= !0x10;
        }
        (u16::from(hi) << 8) | 0xFF
    }

    fn read_coin(&self) -> u16 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut hi = 0xFFu8;
        if p1.has(ArcadePad::START) {
            hi &= !0x01;
        }
        if p2.has(ArcadePad::START) {
            hi &= !0x02;
        }
        if p1.has(ArcadePad::COIN) {
            hi &= !0x04;
        }
        if p2.has(ArcadePad::COIN) {
            hi &= !0x08;
        }
        if self.input.service_active {
            hi &= !0x10;
        }
        (u16::from(hi) << 8) | 0xFF
    }

    fn read_word_inner(&mut self, addr: u32) -> u16 {
        let a = addr & 0xFF_FFFE;
        match a {
            0x00_0000..=0x17_FFFE => {
                let off = a as usize;
                if off + 1 < self.main_rom.len() {
                    u16::from_be_bytes([self.main_rom[off], self.main_rom[off + 1]])
                } else {
                    0xFFFF
                }
            }
            0x20_0000..=0x20_FFFE => self.work_ram[((a - 0x20_0000) >> 1) as usize],
            0x28_0000..=0x28_7FFE => self.palette_ram[((a - 0x28_0000) >> 1) as usize],
            0x30_0000..=0x30_3FFE => self.spriteram[((a - 0x30_0000) >> 1) as usize],
            0x38_0000..=0x38_003E => self.sprregs[((a - 0x38_0000) >> 1) as usize],
            0x40_0000..=0x40_FFFE => {
                let off = (a - 0x40_0000) as usize;
                u16::from_be_bytes([self.mcu_ram[off], self.mcu_ram[off + 1]])
            }
            0x78_0000 => 0x0000,
            0x80_0000..=0x9F_FFFE => self.grap2[0].read16(a - 0x80_0000),
            0xA0_0000..=0xBF_FFFE => self.grap2[1].read16(a - 0xA0_0000),
            0xC0_0000..=0xDF_FFFE => self.grap2[2].read16(a - 0xC0_0000),
            0xE0_0000..=0xE7_FFFE => self.priority_buffer[((a - 0xE0_0000) >> 1) as usize],
            0xF0_0010 => self.read_p(0),
            0xF0_0012 => self.read_p(1),
            0xF0_0014 => self.read_coin(),
            0xF0_0020 | 0xF0_0022 => {
                u16::from(self.ymz.read_port(((a >> 1) & 1) as u8, &self.ymz_rom))
            }
            _ => 0,
        }
    }

    fn write_word_inner(&mut self, addr: u32, val: u16, mask: u16) {
        let a = addr & 0xFF_FFFE;
        match a {
            0x20_0000..=0x20_FFFE => {
                let idx = ((a - 0x20_0000) >> 1) as usize;
                self.work_ram[idx] = (self.work_ram[idx] & !mask) | (val & mask);
            }
            0x28_0000..=0x28_7FFE => {
                let idx = ((a - 0x28_0000) >> 1) as usize;
                let next = (self.palette_ram[idx] & !mask) | (val & mask);
                self.palette_ram[idx] = next;
                self.palette_rgba[idx] = xgrb555_to_rgba(next);
            }
            0x30_0000..=0x30_3FFE => {
                let idx = ((a - 0x30_0000) >> 1) as usize;
                self.spriteram[idx] = (self.spriteram[idx] & !mask) | (val & mask);
                let i32_idx = idx >> 1;
                self.spriteram32[i32_idx] = (u32::from(self.spriteram[i32_idx * 2 + 1]) << 16)
                    | u32::from(self.spriteram[i32_idx * 2]);
            }
            0x38_0000..=0x38_003E => {
                let idx = ((a - 0x38_0000) >> 1) as usize;
                self.sprregs[idx] = (self.sprregs[idx] & !mask) | (val & mask);
                let i32_idx = idx >> 1;
                self.spc_regs[i32_idx] = (u32::from(self.sprregs[i32_idx * 2 + 1]) << 16)
                    | u32::from(self.sprregs[i32_idx * 2]);
            }
            0x40_0000..=0x40_FFFE => {
                let off = (a - 0x40_0000) as usize;
                if (mask & 0xFF00) != 0 {
                    self.mcu_ram[off] = (val >> 8) as u8;
                }
                if (mask & 0x00FF) != 0 {
                    self.mcu_ram[off + 1] = (val & 0xFF) as u8;
                }
            }
            0x58_0000 | 0x60_0000 | 0x68_0000 | 0x70_0000 => {
                let idx = ((a - 0x58_0000) / 0x08_0000) as usize;
                let dsw1 = if self.input.service_active { 0xFE00u16 } else { 0xFF00u16 };
                self.toybox.write_com(idx, val, mask, &mut self.mcu_ram, &mut self.eeprom, dsw1);
            }
            0x80_0000..=0x9F_FFFE => {
                self.grap2[0].write16(a - 0x80_0000, val, mask, &self.rlebg_rom);
            }
            0xA0_0000..=0xBF_FFFE => {
                self.grap2[1].write16(a - 0xA0_0000, val, mask, &self.rlebg_rom);
            }
            0xC0_0000..=0xDF_FFFE => {
                self.grap2[2].write16(a - 0xC0_0000, val, mask, &self.rlebg_rom);
            }
            0xE0_0000..=0xE7_FFFE => {
                let idx = ((a - 0xE0_0000) >> 1) as usize;
                self.priority_buffer[idx] = (self.priority_buffer[idx] & !mask) | (val & mask);
            }
            0xE8_0000 => self.priority_scrollx = (self.priority_scrollx & !mask) | (val & mask),
            0xE8_0002 => self.priority_scrolly = (self.priority_scrolly & !mask) | (val & mask),
            0xF0_0020 if (mask & 0x00FF) != 0 => self.ymz.write_port(0, (val & 0xFF) as u8),
            0xF0_0022 if (mask & 0x00FF) != 0 => self.ymz.write_port(1, (val & 0xFF) as u8),
            _ => {}
        }
    }
}

impl M68kBus for Galpani3State {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let w = self.read_word_inner(addr);
        if (addr & 1) == 0 { (w >> 8) as u8 } else { (w & 0xFF) as u8 }
    }
    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.read_word_inner(addr)
    }
    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        if (addr & 1) == 0 {
            self.write_word_inner(addr, u16::from(val) << 8, 0xFF00);
        } else {
            self.write_word_inner(addr, u16::from(val), 0x00FF);
        }
    }
    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.write_word_inner(addr, val, 0xFFFF);
    }
    fn ipl(&mut self, _at: u64) -> u8 {
        if (self.irq_mask & (1 << 5)) != 0 {
            5
        } else if (self.irq_mask & (1 << 3)) != 0 {
            3
        } else if (self.irq_mask & (1 << 2)) != 0 {
            2
        } else {
            0
        }
    }
    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level < 8 {
            self.irq_mask &= !(1 << level);
        }
        None
    }
}

/// Gals Panic 3 arcade board driver.
pub struct Galpani3Board {
    rom_set: &'static RomSetDesc,
    m68k: M68kCpu,
    st: Galpani3State,
    mixer: AudioMixer,
    ymz_buf: Vec<i16>,
    m68k_frac: f64,
    ymz_frac: f64,
    fb: Framebuffer,
}

impl Galpani3Board {
    /// Constructs a `Galpani3Board` from a loaded ROM set.
    pub fn new(loaded: &LoadedRomSet, _config: &DriverConfig) -> Result<Self, String> {
        let rom_set = loaded.desc;
        let spr_rom = loaded.region("spritegen").map(<[u8]>::to_vec).unwrap_or_default();
        let mcu_rom = loaded.region("mcudata").map(<[u8]>::to_vec).unwrap_or_default();
        let mut st = Galpani3State {
            main_rom: Arc::from(loaded.region("maincpu").map(<[u8]>::to_vec).unwrap_or_default()),
            rlebg_rom: Arc::from(loaded.region("rlebg").map(<[u8]>::to_vec).unwrap_or_default()),
            ymz_rom: loaded.region("ymz").map(<[u8]>::to_vec).unwrap_or_default(),
            work_ram: vec![0; 0x8000],
            palette_ram: vec![0; 0x4000],
            palette_rgba: vec![[0, 0, 0, 0xFF]; 0x4000],
            spriteram: vec![0; 0x2000],
            spriteram32: vec![0; 0x1000],
            sprregs: [0; 0x20],
            spc_regs: [0; 0x10],
            mcu_ram: vec![0; 0x10000],
            priority_buffer: vec![0; 0x40000],
            priority_scrollx: 0,
            priority_scrolly: 0,
            eeprom: Eeprom93c46::new(false),
            toybox: KanekoToybox::new(mcu_rom, false, false),
            grap2: [KanekoGrap2::new(), KanekoGrap2::new(), KanekoGrap2::new()],
            rlespr: KanekoRleSprites::new(spr_rom),
            ymz: Ymz280b::new(),
            irq_mask: 0,
            input: FrameInput::default(),
        };
        st.reset();
        let mut m68k = M68kCpu::new();
        m68k.reset(&mut st);

        Ok(Self {
            rom_set,
            m68k,
            st,
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            ymz_buf: Vec::with_capacity(2048),
            m68k_frac: 0.0,
            ymz_frac: 0.0,
            fb: Framebuffer::new(320, 240),
        })
    }

    fn render_video(&mut self) {
        self.st.rlespr.draw_sprites(&self.st.spriteram32, &self.st.spc_regs, 320, 240);

        let g0 = &self.st.grap2[0];
        let g1 = &self.st.grap2[1];
        let g2 = &self.st.grap2[2];
        let b0_1 = (g0.bright1 & 0xFF) as u8;
        let b0_2 = (g0.bright2 & 0xFF) as u8;
        let b1_1 = (g1.bright1 & 0xFF) as u8;
        let b1_2 = (g1.bright2 & 0xFF) as u8;
        let b2_1 = (g2.bright1 & 0xFF) as u8;
        let b2_2 = (g2.bright2 & 0xFF) as u8;

        let en0 = (g0.enable & 1) == 0 && (b0_1 != 0 || b0_2 != 0);
        let en1 = (g1.enable & 1) == 0 && (b1_1 != 0 || b1_2 != 0);
        let en2 = (g2.enable & 1) == 0 && (b2_1 != 0 || b2_2 != 0);
        let all_opaque = (!en0 || (b0_1 == 0xFF && b0_2 == 0xFF))
            && (!en1 || (b1_1 == 0xFF && b1_2 == 0xFF))
            && (!en2 || (b2_1 == 0xFF && b2_2 == 0xFF));

        let pal = &self.st.palette_rgba;
        let pal0 = &g0.pal_rgba;
        let pal1 = &g1.pal_rgba;
        let pal2 = &g2.pal_rgba;
        let sx0 = usize::from(g0.scroll_x) + 67;
        let sy0_base = usize::from(g0.scroll_y) + 11;
        let sx1 = usize::from(g1.scroll_x) + 67;
        let sy1_base = usize::from(g1.scroll_y) + 11;
        let sx2 = usize::from(g2.scroll_x) + 67;
        let sy2_base = usize::from(g2.scroll_y) + 11;
        let sxp = usize::from(self.st.priority_scrollx) + 66;
        let syp_base = usize::from(self.st.priority_scrolly) + 11;

        let rgba = self.fb.rgba_mut();

        if all_opaque {
            for y in 0..240usize {
                let y0 = ((y + sy0_base) & 0x1FF) * 512;
                let y1 = ((y + sy1_base) & 0x1FF) * 512;
                let y2 = ((y + sy2_base) & 0x1FF) * 512;
                let yp = ((y + syp_base) & 0x1FF) * 512;
                let row0 = &g0.fb[y0..y0 + 512];
                let row1 = &g1.fb[y1..y1 + 512];
                let row2 = &g2.fb[y2..y2 + 512];
                let rowp = &self.st.priority_buffer[yp..yp + 512];
                let spr_line = &self.st.rlespr.bitmap[y * 512..y * 512 + 320];
                let dst_line = &mut rgba[y * 320 * 4..(y + 1) * 320 * 4];

                for (x, (dst_px, &sprdat)) in
                    dst_line.as_chunks_mut::<4>().0.iter_mut().zip(spr_line.iter()).enumerate()
                {
                    let spr_has = (sprdat & 0xFF) != 0;
                    let spr_pri = sprdat & 0xC000;
                    let px = if spr_has && spr_pri == 0xC000 {
                        pal[usize::from(sprdat & 0x3FFF)]
                    } else {
                        match (rowp[(x + sxp) & 0x1FF] & 0xFF) as u8 {
                            0x0F => {
                                let dat2 = if en1 {
                                    usize::from((row1[(x + sx1) & 0x1FF] & 0xFF) as u8)
                                } else {
                                    0
                                };
                                if dat2 != 0 {
                                    pal1[dat2]
                                } else if spr_has && spr_pri == 0x8000 {
                                    pal[usize::from(sprdat & 0x3FFF)]
                                } else {
                                    let dat1 = if en0 {
                                        usize::from((row0[(x + sx0) & 0x1FF] & 0xFF) as u8)
                                    } else {
                                        0
                                    };
                                    if dat1 != 0 {
                                        pal0[dat1]
                                    } else if spr_has && spr_pri == 0x4000 {
                                        pal[usize::from(sprdat & 0x3FFF)]
                                    } else if en2 {
                                        pal2[usize::from((row2[(x + sx2) & 0x1FF] & 0xFF) as u8)]
                                    } else if spr_has && spr_pri == 0x0000 {
                                        pal[usize::from(sprdat & 0x3FFF)]
                                    } else {
                                        [0, 0, 0, 0xFF]
                                    }
                                }
                            }
                            0xCF => {
                                let dat3 = if en2 {
                                    usize::from((row2[(x + sx2) & 0x1FF] & 0xFF) as u8)
                                } else {
                                    0
                                };
                                if dat3 != 0 {
                                    pal2[dat3]
                                } else if spr_has && spr_pri == 0x8000 {
                                    pal[usize::from(sprdat & 0x3FFF)]
                                } else if en1 {
                                    pal1[0x100]
                                } else if spr_has && spr_pri == 0x4000 {
                                    pal[usize::from(sprdat & 0x3FFF)]
                                } else if en0 {
                                    pal0[0x100]
                                } else if spr_has && spr_pri == 0x0000 {
                                    pal[usize::from(sprdat & 0x3FFF)]
                                } else {
                                    [0, 0, 0, 0xFF]
                                }
                            }
                            0x30 => {
                                let dat3 = if en2 {
                                    usize::from((row2[(x + sx2) & 0x1FF] & 0xFF) as u8)
                                } else {
                                    0
                                };
                                if dat3 != 0 {
                                    pal2[dat3]
                                } else if spr_has && spr_pri == 0x8000 {
                                    pal[usize::from(sprdat & 0x3FFF)]
                                } else {
                                    let dat1 = if en0 {
                                        usize::from((row0[(x + sx0) & 0x1FF] & 0xFF) as u8)
                                    } else {
                                        0
                                    };
                                    if dat1 != 0 {
                                        pal0[dat1]
                                    } else if spr_has && spr_pri == 0x4000 {
                                        pal[usize::from(sprdat & 0x3FFF)]
                                    } else if en1 {
                                        pal1[usize::from((row1[(x + sx1) & 0x1FF] & 0xFF) as u8)]
                                    } else if spr_has && spr_pri == 0x0000 {
                                        pal[usize::from(sprdat & 0x3FFF)]
                                    } else {
                                        [0, 0, 0, 0xFF]
                                    }
                                }
                            }
                            _ => {
                                let dat3 = if en2 {
                                    usize::from((row2[(x + sx2) & 0x1FF] & 0xFF) as u8)
                                } else {
                                    0
                                };
                                if dat3 != 0 {
                                    pal2[dat3]
                                } else if spr_has && spr_pri == 0x8000 {
                                    pal[usize::from(sprdat & 0x3FFF)]
                                } else {
                                    let dat2 = if en1 {
                                        usize::from((row1[(x + sx1) & 0x1FF] & 0xFF) as u8)
                                    } else {
                                        0
                                    };
                                    if dat2 != 0 {
                                        pal1[dat2]
                                    } else if spr_has && spr_pri == 0x4000 {
                                        pal[usize::from(sprdat & 0x3FFF)]
                                    } else if en0 {
                                        pal0[usize::from((row0[(x + sx0) & 0x1FF] & 0xFF) as u8)]
                                    } else if spr_has && spr_pri == 0x0000 {
                                        pal[usize::from(sprdat & 0x3FFF)]
                                    } else {
                                        [0, 0, 0, 0xFF]
                                    }
                                }
                            }
                        }
                    };
                    dst_px.copy_from_slice(&px);
                }
            }
            return;
        }

        let build_alpha = |grap: &KanekoGrap2, b1: u8, b2: u8| -> [u8; 257] {
            let mut out = [0u8; 257];
            for (slot, &raw_pal) in out.iter_mut().zip(grap.pal_raw.iter()) {
                *slot = if (raw_pal & 0x8000) != 0 { b2 } else { b1 };
            }
            out
        };
        let alpha0 = build_alpha(g0, b0_1, b0_2);
        let alpha1 = build_alpha(g1, b1_1, b1_2);
        let alpha2 = build_alpha(g2, b2_1, b2_2);

        let blend_layer =
            |dst: &mut [u8; 4], layer_pal: &[[u8; 4]; 257], alphas: &[u8; 257], pix: usize| {
                let a = alphas[pix];
                if a != 0 {
                    let col = layer_pal[pix];
                    *dst = if a == 0xFF { col } else { alpha_blend_rgba(*dst, col, a) };
                }
            };

        for y in 0..240usize {
            let y0 = ((y + sy0_base) & 0x1FF) * 512;
            let y1 = ((y + sy1_base) & 0x1FF) * 512;
            let y2 = ((y + sy2_base) & 0x1FF) * 512;
            let yp = ((y + syp_base) & 0x1FF) * 512;
            let row0 = &g0.fb[y0..y0 + 512];
            let row1 = &g1.fb[y1..y1 + 512];
            let row2 = &g2.fb[y2..y2 + 512];
            let rowp = &self.st.priority_buffer[yp..yp + 512];
            let spr_line = &self.st.rlespr.bitmap[y * 512..y * 512 + 320];
            let dst_line = &mut rgba[y * 320 * 4..(y + 1) * 320 * 4];

            for (x, (dst_px, &sprdat)) in
                dst_line.as_chunks_mut::<4>().0.iter_mut().zip(spr_line.iter()).enumerate()
            {
                let spr_has = (sprdat & 0xFF) != 0;
                let spr_pri = sprdat & 0xC000;
                if spr_has && spr_pri == 0xC000 {
                    dst_px.copy_from_slice(&pal[usize::from(sprdat & 0x3FFF)]);
                    continue;
                }

                let mut px = if spr_has && spr_pri == 0x0000 {
                    pal[usize::from(sprdat & 0x3FFF)]
                } else {
                    [0u8, 0, 0, 0xFF]
                };

                match (rowp[(x + sxp) & 0x1FF] & 0xFF) as u8 {
                    0x0F => {
                        if en2 {
                            let dat3 = usize::from((row2[(x + sx2) & 0x1FF] & 0xFF) as u8);
                            blend_layer(&mut px, pal2, &alpha2, dat3);
                        }
                        if spr_has && spr_pri == 0x4000 {
                            px = pal[usize::from(sprdat & 0x3FFF)];
                        }
                        if en0 {
                            let dat1 = usize::from((row0[(x + sx0) & 0x1FF] & 0xFF) as u8);
                            if dat1 != 0 {
                                blend_layer(&mut px, pal0, &alpha0, dat1);
                            }
                        }
                        if spr_has && spr_pri == 0x8000 {
                            px = pal[usize::from(sprdat & 0x3FFF)];
                        }
                        if en1 {
                            let dat2 = usize::from((row1[(x + sx1) & 0x1FF] & 0xFF) as u8);
                            if dat2 != 0 {
                                blend_layer(&mut px, pal1, &alpha1, dat2);
                            }
                        }
                    }
                    0xCF => {
                        if en0 {
                            blend_layer(&mut px, pal0, &alpha0, 0x100);
                        }
                        if spr_has && spr_pri == 0x4000 {
                            px = pal[usize::from(sprdat & 0x3FFF)];
                        }
                        if en1 {
                            blend_layer(&mut px, pal1, &alpha1, 0x100);
                        }
                        if spr_has && spr_pri == 0x8000 {
                            px = pal[usize::from(sprdat & 0x3FFF)];
                        }
                        if en2 {
                            let dat3 = usize::from((row2[(x + sx2) & 0x1FF] & 0xFF) as u8);
                            if dat3 != 0 {
                                blend_layer(&mut px, pal2, &alpha2, dat3);
                            }
                        }
                    }
                    0x30 => {
                        if en1 {
                            let dat2 = usize::from((row1[(x + sx1) & 0x1FF] & 0xFF) as u8);
                            blend_layer(&mut px, pal1, &alpha1, dat2);
                        }
                        if spr_has && spr_pri == 0x4000 {
                            px = pal[usize::from(sprdat & 0x3FFF)];
                        }
                        if en0 {
                            let dat1 = usize::from((row0[(x + sx0) & 0x1FF] & 0xFF) as u8);
                            if dat1 != 0 {
                                blend_layer(&mut px, pal0, &alpha0, dat1);
                            }
                        }
                        if spr_has && spr_pri == 0x8000 {
                            px = pal[usize::from(sprdat & 0x3FFF)];
                        }
                        if en2 {
                            let dat3 = usize::from((row2[(x + sx2) & 0x1FF] & 0xFF) as u8);
                            if dat3 != 0 {
                                blend_layer(&mut px, pal2, &alpha2, dat3);
                            }
                        }
                    }
                    _ => {
                        if en0 {
                            let dat1 = usize::from((row0[(x + sx0) & 0x1FF] & 0xFF) as u8);
                            blend_layer(&mut px, pal0, &alpha0, dat1);
                        }
                        if spr_has && spr_pri == 0x4000 {
                            px = pal[usize::from(sprdat & 0x3FFF)];
                        }
                        if en1 {
                            let dat2 = usize::from((row1[(x + sx1) & 0x1FF] & 0xFF) as u8);
                            if dat2 != 0 {
                                blend_layer(&mut px, pal1, &alpha1, dat2);
                            }
                        }
                        if spr_has && spr_pri == 0x8000 {
                            px = pal[usize::from(sprdat & 0x3FFF)];
                        }
                        if en2 {
                            let dat3 = usize::from((row2[(x + sx2) & 0x1FF] & 0xFF) as u8);
                            if dat3 != 0 {
                                blend_layer(&mut px, pal2, &alpha2, dat3);
                            }
                        }
                    }
                }
                dst_px.copy_from_slice(&px);
            }
        }
    }
}

impl ArcadeDriver for Galpani3Board {
    /// The 93C46 EEPROM (settings and scores), kept as the board keeps it.
    fn nvram(&self) -> Option<&[u8]> {
        Some(self.st.eeprom.data())
    }

    fn load_nvram(&mut self, data: &[u8]) {
        if !data.is_empty() {
            self.st.eeprom.load_bytes(data);
        }
    }

    fn rom_set(&self) -> &'static RomSetDesc {
        self.rom_set
    }
    fn hardware_summary(&self) -> String {
        "Kaneko Gals Panic 3 (68000 14.3 MHz, 3x GRAP2, RLE sprites, YMZ280B)".to_owned()
    }
    fn reset(&mut self) {
        self.st.reset();
        self.m68k.reset(&mut self.st);
        self.mixer.reset();
        self.m68k_frac = 0.0;
        self.ymz_frac = 0.0;
        clear_fb(&mut self.fb);
    }
    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.st.input = *input;
        const REFRESH: f64 = 60.0;
        const LINES: usize = 262;
        let line_hz = REFRESH * LINES as f64;
        let m68k_per_line = (28_636_363.0 / 2.0) / line_hz;
        let ymz_per_line = ((33_333_000.0 / 2.0) / 384.0) / line_hz;
        self.ymz_buf.clear();

        for line in 0..LINES {
            if line == 0 {
                self.st.irq_mask |= 1 << 3;
                self.m68k.invalidate_irq_cache();
            } else if line == 128 {
                self.st.irq_mask |= 1 << 5;
                self.m68k.invalidate_irq_cache();
            } else if line == 240 {
                self.st.irq_mask |= 1 << 2;
                self.m68k.invalidate_irq_cache();
            }

            self.m68k_frac += m68k_per_line;
            let step = self.m68k_frac as u64;
            self.m68k_frac -= step as f64;
            if step > 0 {
                let target = self.m68k.cycles().saturating_add(step);
                self.m68k.run(&mut self.st, target);
            }

            self.ymz_frac += ymz_per_line;
            let yn = self.ymz_frac as usize;
            self.ymz_frac -= yn as f64;
            for _ in 0..yn {
                let (l, r) = self.st.ymz.step_sample_stereo(&self.st.ymz_rom);
                if render_audio {
                    self.ymz_buf.push(l);
                    self.ymz_buf.push(r);
                }
            }
        }

        if render_video {
            self.render_video();
        }
        if render_audio {
            let out_frames = ((DEFAULT_SAMPLE_RATE as f64) / REFRESH).round() as usize;
            self.mixer.begin_frame(out_frames);
            if !self.ymz_buf.is_empty() {
                self.mixer.mix_resampled_sum(&self.ymz_buf, route(1.0, YMZ280B));
            }
            self.mixer.finish_frame(false);
        }
    }
    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }
    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }
    fn apply_config(&mut self, _config: &DriverConfig) {}
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"GP3B", 1, |io, _| {
            self.m68k.state(io);
            self.mixer.state(io);
            state_u16_slice(io, &mut self.st.work_ram);
            state_u16_slice(io, &mut self.st.palette_ram);
            state_u16_slice(io, &mut self.st.spriteram);
            state_u16_slice(io, &mut self.st.sprregs);
            self.st.mcu_ram.state(io);
            state_u16_slice(io, &mut self.st.priority_buffer);
            self.st.priority_scrollx.state(io);
            self.st.priority_scrolly.state(io);
            self.st.eeprom.state(io);
            self.st.toybox.state(io);
            for g in &mut self.st.grap2 {
                g.state(io);
            }
            self.st.ymz.state(io);
            self.st.irq_mask.state(io);
            self.m68k_frac.state(io);
            self.ymz_frac.state(io);
        });
        if io.loading() {
            for (i, &w) in self.st.palette_ram.iter().enumerate() {
                self.st.palette_rgba[i] = xgrb555_to_rgba(w);
            }
            for i in 0..self.st.spriteram32.len() {
                self.st.spriteram32[i] = (u32::from(self.st.spriteram[i * 2 + 1]) << 16)
                    | u32::from(self.st.spriteram[i * 2]);
            }
            for i in 0..self.st.spc_regs.len() {
                self.st.spc_regs[i] = (u32::from(self.st.sprregs[i * 2 + 1]) << 16)
                    | u32::from(self.st.sprregs[i * 2]);
            }
            self.m68k.invalidate_irq_cache();
        }
    }
}

// ============================================================================
// 5. HEAVY UNIT
// ============================================================================

struct HvyunitState {
    main_rom: Arc<[u8]>,
    sub_rom: Arc<[u8]>,
    sound_rom: Arc<[u8]>,
    mermaid_rom: Arc<[u8]>,
    tiles_rom: Arc<[u8]>,

    main_bank: u8,
    sub_bank: u8,
    sound_bank: u8,
    port0_data: u8,
    scrollx: u8,
    scrolly: u8,

    main_ram: [u8; 0x1000],
    shared_ram: [u8; 0x2000],
    videoram: [u8; 0x400],
    colorram: [u8; 0x400],
    pal_hi: [u8; 0x200],
    pal_lo: [u8; 0x200],
    palette_rgba: [[u8; 4]; 0x200],
    sub_ram1: [u8; 0x600],
    sub_ram2: [u8; 0x600],
    sound_ram: [u8; 0x800],

    pandora: KanekoPandora,
    ym2203: Ym2203,

    soundlatch: u8,
    soundlatch_pending: bool,
    sublatch: u8,
    sublatch_pending: bool,
    mermaidlatch: u8,
    mermaidlatch_pending: bool,
    mermaid_p: [u8; 4],
    sub_reset_held: bool,

    main_irq_vec: Option<u8>,
    sub_irq_asserted: bool,
    sub_nmi_pending: bool,
    input: FrameInput,
}

impl HvyunitState {
    fn reset(&mut self) {
        self.main_bank = 0;
        self.sub_bank = 0;
        self.sound_bank = 0;
        self.port0_data = 0;
        self.scrollx = 0;
        self.scrolly = 0;
        self.main_ram.fill(0);
        self.shared_ram.fill(0);
        self.videoram.fill(0);
        self.colorram.fill(0);
        self.pal_hi.fill(0);
        self.pal_lo.fill(0);
        self.palette_rgba.fill([0, 0, 0, 0xFF]);
        self.sub_ram1.fill(0);
        self.sub_ram2.fill(0);
        self.sound_ram.fill(0);
        self.pandora.reset();
        self.ym2203.reset();
        self.soundlatch = 0;
        self.soundlatch_pending = false;
        self.sublatch = 0;
        self.sublatch_pending = false;
        self.mermaidlatch = 0;
        self.mermaidlatch_pending = false;
        self.mermaid_p = [0xFF; 4];
        self.sub_reset_held = false;
        self.main_irq_vec = None;
        self.sub_irq_asserted = false;
        self.sub_nmi_pending = false;
    }

    fn update_pal(&mut self, idx: usize) {
        let raw = (u16::from(self.pal_hi[idx]) << 8) | u16::from(self.pal_lo[idx]);
        self.palette_rgba[idx] = xrgb444_to_rgba(raw);
    }

    fn read_in(&self, idx: usize) -> u8 {
        match idx {
            0 => {
                let p1 = self.input.pads[0];
                let p2 = self.input.pads[1];
                let mut v = 0xFFu8;
                if p1.has(ArcadePad::START) {
                    v &= !0x01;
                }
                if p2.has(ArcadePad::START) {
                    v &= !0x02;
                }
                if p1.has(ArcadePad::COIN) {
                    v &= !0x04;
                }
                if p2.has(ArcadePad::COIN) {
                    v &= !0x08;
                }
                v
            }
            1 | 2 => {
                let p = self.input.pads[idx - 1];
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
                v
            }
            _ => 0xFF,
        }
    }
}

struct HvyunitMainBus<'a>(&'a mut HvyunitState);
impl Z80Bus for HvyunitMainBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.0.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x8000..=0xBFFF => {
                let off = usize::from(self.0.main_bank & 7) * 0x4000 + usize::from(addr - 0x8000);
                self.0.main_rom.get(off).copied().unwrap_or(0xFF)
            }
            0xC000..=0xCFFF => self.0.pandora.read8(usize::from(addr - 0xC000)),
            0xD000..=0xDFFF => self.0.main_ram[usize::from(addr - 0xD000)],
            0xE000..=0xFFFF => self.0.shared_ram[usize::from(addr - 0xE000)],
        }
    }
    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0xC000..=0xCFFF => self.0.pandora.write8(usize::from(addr - 0xC000), val),
            0xD000..=0xDFFF => self.0.main_ram[usize::from(addr - 0xD000)] = val,
            0xE000..=0xFFFF => self.0.shared_ram[usize::from(addr - 0xE000)] = val,
            _ => {}
        }
    }
    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }
    fn output(&mut self, port: u16, val: u8, _at: u64) -> u32 {
        match (port & 0xFF) as u8 {
            0x00 | 0x01 => self.0.main_bank = val & 7,
            0x02 => self.0.sub_nmi_pending = true,
            _ => {}
        }
        0
    }
    fn int(&mut self, _at: u64) -> bool {
        self.0.main_irq_vec.is_some()
    }
    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.0.main_irq_vec.take().unwrap_or(0xFF)
    }
}

struct HvyunitSubBus<'a>(&'a mut HvyunitState);
impl Z80Bus for HvyunitSubBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.0.sub_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x8000..=0xBFFF => {
                let off = usize::from(self.0.sub_bank & 3) * 0x4000 + usize::from(addr - 0x8000);
                self.0.sub_rom.get(off).copied().unwrap_or(0xFF)
            }
            0xC000..=0xC3FF => self.0.videoram[usize::from(addr - 0xC000)],
            0xC400..=0xC7FF => self.0.colorram[usize::from(addr - 0xC400)],
            0xD000..=0xD1FF => self.0.pal_hi[usize::from(addr - 0xD000)],
            0xD200..=0xD7FF => self.0.sub_ram1[usize::from(addr - 0xD200)],
            0xD800..=0xD9FF => self.0.pal_lo[usize::from(addr - 0xD800)],
            0xDA00..=0xDFFF => self.0.sub_ram2[usize::from(addr - 0xDA00)],
            0xE000..=0xFFFF => self.0.shared_ram[usize::from(addr - 0xE000)],
            _ => 0xFF,
        }
    }
    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0xC000..=0xC3FF => self.0.videoram[usize::from(addr - 0xC000)] = val,
            0xC400..=0xC7FF => self.0.colorram[usize::from(addr - 0xC400)] = val,
            0xD000..=0xD1FF => {
                let idx = usize::from(addr - 0xD000);
                self.0.pal_hi[idx] = val;
                self.0.update_pal(idx);
            }
            0xD200..=0xD7FF => self.0.sub_ram1[usize::from(addr - 0xD200)] = val,
            0xD800..=0xD9FF => {
                let idx = usize::from(addr - 0xD800);
                self.0.pal_lo[idx] = val;
                self.0.update_pal(idx);
            }
            0xDA00..=0xDFFF => self.0.sub_ram2[usize::from(addr - 0xDA00)] = val,
            0xE000..=0xFFFF => self.0.shared_ram[usize::from(addr - 0xE000)] = val,
            _ => {}
        }
    }
    fn input(&mut self, port: u16, _at: u64) -> u8 {
        match (port & 0xFF) as u8 {
            0x04 => {
                self.0.sublatch_pending = false;
                self.0.sublatch
            }
            0x0C => {
                (u8::from(!self.0.sublatch_pending) << 2)
                    | (u8::from(self.0.mermaidlatch_pending) << 3)
            }
            _ => 0xFF,
        }
    }
    fn output(&mut self, port: u16, val: u8, _at: u64) -> u32 {
        match (port & 0xFF) as u8 {
            0x00 => {
                self.0.port0_data = val;
                self.0.sub_bank = val & 3;
            }
            0x02 => {
                self.0.soundlatch = val;
                self.0.soundlatch_pending = true;
            }
            0x04 => {
                self.0.mermaidlatch = val;
                self.0.mermaidlatch_pending = true;
            }
            0x06 => self.0.scrolly = val,
            0x08 => self.0.scrollx = val,
            0x0E => self.0.sub_irq_asserted = false,
            _ => {}
        }
        0
    }
    fn int(&mut self, _at: u64) -> bool {
        self.0.sub_irq_asserted
    }
    fn nmi(&mut self, _at: u64) -> bool {
        if self.0.sub_nmi_pending {
            self.0.sub_nmi_pending = false;
            true
        } else {
            false
        }
    }
    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.0.sub_nmi_pending { at } else { u64::MAX }
    }
}

struct HvyunitSoundBus<'a>(&'a mut HvyunitState);
impl Z80Bus for HvyunitSoundBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.0.sound_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x8000..=0xBFFF => {
                let off = usize::from(self.0.sound_bank & 3) * 0x4000 + usize::from(addr - 0x8000);
                self.0.sound_rom.get(off).copied().unwrap_or(0xFF)
            }
            0xC000..=0xC7FF => self.0.sound_ram[usize::from(addr - 0xC000)],
            _ => 0xFF,
        }
    }
    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        if (0xC000..=0xC7FF).contains(&addr) {
            self.0.sound_ram[usize::from(addr - 0xC000)] = val;
        }
    }
    fn input(&mut self, port: u16, _at: u64) -> u8 {
        match (port & 0xFF) as u8 {
            0x02 | 0x03 => self.0.ym2203.read_port((port & 1) as u8),
            0x04 => {
                self.0.soundlatch_pending = false;
                self.0.soundlatch
            }
            _ => 0xFF,
        }
    }
    fn output(&mut self, port: u16, val: u8, _at: u64) -> u32 {
        match (port & 0xFF) as u8 {
            0x00 => self.0.sound_bank = val & 3,
            0x02 | 0x03 => self.0.ym2203.write_port((port & 1) as u8, val),
            _ => {}
        }
        0
    }
    fn int(&mut self, _at: u64) -> bool {
        self.0.ym2203.irq()
    }
    fn nmi(&mut self, _at: u64) -> bool {
        let p = self.0.soundlatch_pending;
        self.0.soundlatch_pending = false;
        p
    }
    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.0.soundlatch_pending { at } else { u64::MAX }
    }
}

struct HvyunitMermaidBus<'a>(&'a mut HvyunitState);
impl Mcs51Bus for HvyunitMermaidBus<'_> {
    fn program(&mut self, address: u16, _at: u64) -> u8 {
        if self.0.mermaid_rom.is_empty() {
            0
        } else {
            self.0.mermaid_rom[usize::from(address) % self.0.mermaid_rom.len()]
        }
    }
    fn read_port(&mut self, port: u8, _latch: u8, _at: u64) -> u8 {
        match port {
            1 => self.0.mermaid_p[1],
            2 => match (self.0.mermaid_p[0] >> 2) & 3 {
                0 => self.0.read_in(1),
                1 => self.0.read_in(2),
                2 => self.0.read_in(0),
                _ => 0xFF,
            },
            3 => {
                let dsw1 = if self.0.input.service_active { 0xFAu8 } else { 0xFEu8 };
                let dsw2 = 0xF7u8;
                let sel = (self.0.mermaid_p[0] >> 5) & 3;
                let dsw = (((dsw2 >> (4 + sel)) & 1) << 3)
                    | (((dsw2 >> sel) & 1) << 2)
                    | (((dsw1 >> (4 + sel)) & 1) << 1)
                    | ((dsw1 >> sel) & 1);
                (dsw << 4)
                    | (u8::from(self.0.sublatch_pending) << 3)
                    | (u8::from(!self.0.mermaidlatch_pending) << 2)
            }
            _ => 0xFF,
        }
    }
    fn write_port(&mut self, port: u8, value: u8, _at: u64) {
        match port {
            0 => {
                if (self.0.mermaid_p[0] & 0x02) == 0 && (value & 0x02) != 0 {
                    self.0.sublatch = self.0.mermaid_p[1];
                    self.0.sublatch_pending = true;
                }
                if (value & 0x01) == 0 {
                    self.0.mermaid_p[1] = self.0.mermaidlatch;
                    self.0.mermaidlatch_pending = false;
                }
                self.0.mermaid_p[0] = value;
            }
            1 => self.0.mermaid_p[1] = value,
            2 => self.0.mermaid_p[2] = value,
            3 => {
                self.0.mermaid_p[3] = value;
                self.0.sub_reset_held = (value & 0x02) == 0;
            }
            _ => {}
        }
    }
    fn int0(&mut self, _at: u64) -> bool {
        self.0.mermaidlatch_pending
    }
}

/// Heavy Unit arcade board driver.
pub struct HvyunitBoard {
    rom_set: &'static RomSetDesc,
    main_z80: Z80Cpu,
    sub_z80: Z80Cpu,
    sound_z80: Z80Cpu,
    mermaid: Mcs51Cpu,
    st: HvyunitState,
    mixer: AudioMixer,
    ym_buf: Vec<i16>,
    z80_frac: f64,
    mcu_frac: f64,
    ym_frac: f64,
    fb: Framebuffer,
}

impl HvyunitBoard {
    /// Constructs a `HvyunitBoard` from a loaded ROM set.
    pub fn new(loaded: &LoadedRomSet, _config: &DriverConfig) -> Result<Self, String> {
        let rom_set = loaded.desc;
        let spr_rom = loaded.region("sprites").map(<[u8]>::to_vec).unwrap_or_default();
        let mut st = HvyunitState {
            main_rom: Arc::from(loaded.region("maincpu").map(<[u8]>::to_vec).unwrap_or_default()),
            sub_rom: Arc::from(loaded.region("subcpu").map(<[u8]>::to_vec).unwrap_or_default()),
            sound_rom: Arc::from(loaded.region("soundcpu").map(<[u8]>::to_vec).unwrap_or_default()),
            mermaid_rom: Arc::from(
                loaded.region("mermaid").map(<[u8]>::to_vec).unwrap_or_default(),
            ),
            tiles_rom: Arc::from(loaded.region("tiles").map(<[u8]>::to_vec).unwrap_or_default()),
            main_bank: 0,
            sub_bank: 0,
            sound_bank: 0,
            port0_data: 0,
            scrollx: 0,
            scrolly: 0,
            main_ram: [0; 0x1000],
            shared_ram: [0; 0x2000],
            videoram: [0; 0x400],
            colorram: [0; 0x400],
            pal_hi: [0; 0x200],
            pal_lo: [0; 0x200],
            palette_rgba: [[0, 0, 0, 0xFF]; 0x200],
            sub_ram1: [0; 0x600],
            sub_ram2: [0; 0x600],
            sound_ram: [0; 0x800],
            pandora: KanekoPandora::new(spr_rom, PandoraGfxLayout::StandardMsb, 0x100),
            ym2203: Ym2203::new(),
            soundlatch: 0,
            soundlatch_pending: false,
            sublatch: 0,
            sublatch_pending: false,
            mermaidlatch: 0,
            mermaidlatch_pending: false,
            mermaid_p: [0xFF; 4],
            sub_reset_held: false,
            main_irq_vec: None,
            sub_irq_asserted: false,
            sub_nmi_pending: false,
            input: FrameInput::default(),
        };
        st.reset();
        let mut main_z80 = crate::z80::power_on();
        let mut sub_z80 = crate::z80::power_on();
        let mut sound_z80 = crate::z80::power_on();
        let mut mermaid = Mcs51Cpu::new(Mcs51Model::I8751);
        main_z80.reset();
        sub_z80.reset();
        sound_z80.reset();
        mermaid.reset();

        Ok(Self {
            rom_set,
            main_z80,
            sub_z80,
            sound_z80,
            mermaid,
            st,
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            ym_buf: Vec::with_capacity(1024),
            z80_frac: 0.0,
            mcu_frac: 0.0,
            ym_frac: 0.0,
            fb: Framebuffer::new(256, 224),
        })
    }
}

impl ArcadeDriver for HvyunitBoard {
    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.st.main_ram)
    }

    fn rom_set(&self) -> &'static RomSetDesc {
        self.rom_set
    }
    fn hardware_summary(&self) -> String {
        "Kaneko Heavy Unit (3x Z80 6 MHz, MERMAID 8751 MCU, YM2203, Pandora sprites)".to_owned()
    }
    fn reset(&mut self) {
        self.st.reset();
        self.main_z80.reset();
        self.sub_z80.reset();
        self.sound_z80.reset();
        self.mermaid.reset();
        self.mixer.reset();
        self.z80_frac = 0.0;
        self.mcu_frac = 0.0;
        self.ym_frac = 0.0;
        clear_fb(&mut self.fb);
    }
    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.st.input = *input;
        const REFRESH: f64 = 58.0;
        const LINES: usize = 256;
        let line_hz = REFRESH * LINES as f64;
        let z80_per_line = 6_000_000.0 / line_hz;
        let mcu_per_line = (6_000_000.0 / 12.0) / line_hz;
        self.ym_buf.clear();

        for line in 0..LINES {
            if line == 64 {
                self.st.main_irq_vec = Some(0xFF);
            } else if line == 240 {
                self.st.main_irq_vec = Some(0xFD);
                self.st.sub_irq_asserted = true;
                self.st.pandora.eof();
            }

            self.z80_frac += z80_per_line;
            let zstep = self.z80_frac as u64;
            self.z80_frac -= zstep as f64;

            self.mcu_frac += mcu_per_line;
            let mstep = self.mcu_frac as u64;
            self.mcu_frac -= mstep as f64;

            if mstep > 0 {
                let prev_reset = self.st.sub_reset_held;
                let tm = self.mermaid.cycles().saturating_add(mstep);
                self.mermaid.run(&mut HvyunitMermaidBus(&mut self.st), tm);
                if prev_reset && !self.st.sub_reset_held {
                    self.sub_z80.reset();
                }
            }
            if zstep > 0 {
                let t0 = self.main_z80.cycles().saturating_add(zstep);
                self.main_z80.run(&mut HvyunitMainBus(&mut self.st), t0);
                if self.st.sub_reset_held {
                    self.sub_z80.reset();
                } else {
                    let t1 = self.sub_z80.cycles().saturating_add(zstep);
                    self.sub_z80.run(&mut HvyunitSubBus(&mut self.st), t1);
                }
                let t2 = self.sound_z80.cycles().saturating_add(zstep);
                self.sound_z80.run(&mut HvyunitSoundBus(&mut self.st), t2);
            }

            let ym_per_line =
                (3_000_000.0 / f64::from(self.st.ym2203.clocks_per_sample())) / line_hz;
            self.ym_frac += ym_per_line;
            let yn = self.ym_frac as usize;
            self.ym_frac -= yn as f64;
            for _ in 0..yn {
                let s = half(
                    self.st
                        .ym2203
                        .step_sample_mixed(route(0.80, YM2203_FM), route(0.80, YM2203_SSG)),
                );
                if render_audio {
                    self.ym_buf.push(s);
                }
            }
        }

        if render_video {
            clear_fb(&mut self.fb);
            let rgba = self.fb.rgba_mut();
            if !self.st.tiles_rom.is_empty() {
                let sx_base = (((usize::from(self.st.port0_data) & 0x40) << 2)
                    + usize::from(self.st.scrollx)
                    + 96) as i32;
                let sy_base = (((usize::from(self.st.port0_data) & 0x80) << 1)
                    + usize::from(self.st.scrolly)) as i32;
                for y in 0..224usize {
                    let sy = y + 16;
                    let map_y = ((sy as i32 + sy_base) & 0x1FF) as usize;
                    let ty = map_y >> 4;
                    let py = map_y & 15;
                    let row_off = y * 256;
                    for sx in 0..256usize {
                        let map_x = ((sx as i32 + sx_base) & 0x1FF) as usize;
                        let tx = map_x >> 4;
                        let px = map_x & 15;
                        let tidx = ty * 32 + tx;
                        let attr = self.st.colorram[tidx];
                        let code =
                            usize::from(self.st.videoram[tidx]) + (usize::from(attr & 0x0F) << 8);
                        let color = usize::from(attr >> 4);
                        let pix = decode_16x16x4_msb(&self.st.tiles_rom, code, px, py);
                        let pen = (color * 16 + usize::from(pix)) & 0x1FF;
                        let dst = (row_off + sx) * 4;
                        rgba[dst..dst + 4].copy_from_slice(&self.st.palette_rgba[pen]);
                    }
                }
            }
            self.st.pandora.update_fb(false, 0, 16, 256, 224, &self.st.palette_rgba, rgba);
        }

        if render_audio {
            let out_frames = ((DEFAULT_SAMPLE_RATE as f64) / REFRESH).round() as usize;
            self.mixer.begin_frame(out_frames);
            if !self.ym_buf.is_empty() {
                self.mixer.mix_resampled_mono(&self.ym_buf, DOUBLE);
            }
            self.mixer.finish_frame(false);
        }
    }
    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }
    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }
    fn apply_config(&mut self, _config: &DriverConfig) {}
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"HVYU", 1, |io, _| {
            self.main_z80.state(io);
            self.sub_z80.state(io);
            self.sound_z80.state(io);
            self.mermaid.state(io);
            self.mixer.state(io);
            self.st.main_bank.state(io);
            self.st.sub_bank.state(io);
            self.st.sound_bank.state(io);
            self.st.port0_data.state(io);
            self.st.scrollx.state(io);
            self.st.scrolly.state(io);
            self.st.main_ram.state(io);
            self.st.shared_ram.state(io);
            self.st.videoram.state(io);
            self.st.colorram.state(io);
            self.st.pal_hi.state(io);
            self.st.pal_lo.state(io);
            self.st.sub_ram1.state(io);
            self.st.sub_ram2.state(io);
            self.st.sound_ram.state(io);
            self.st.pandora.state(io);
            self.st.ym2203.state(io);
            self.st.soundlatch.state(io);
            self.st.soundlatch_pending.state(io);
            self.st.sublatch.state(io);
            self.st.sublatch_pending.state(io);
            self.st.mermaidlatch.state(io);
            self.st.mermaidlatch_pending.state(io);
            self.st.mermaid_p.state(io);
            self.st.sub_reset_held.state(io);
            let mut mv = self.st.main_irq_vec.unwrap_or(0);
            let mut mp = self.st.main_irq_vec.is_some();
            mv.state(io);
            mp.state(io);
            self.st.main_irq_vec = if mp { Some(mv) } else { None };
            self.st.sub_irq_asserted.state(io);
            self.st.sub_nmi_pending.state(io);
            self.z80_frac.state(io);
            self.mcu_frac.state(io);
            self.ym_frac.state(io);
        });
        if io.loading() {
            for i in 0..0x200 {
                self.st.update_pal(i);
            }
        }
    }
}

// ============================================================================
// 6. SAND SCORPION
// ============================================================================

struct SandscrpState {
    main_rom: Arc<[u8]>,
    audio_rom: Arc<[u8]>,
    oki_rom: Arc<[u8]>,

    ram: Vec<u16>,
    palette_ram: [u16; 0x800],
    palette_rgba: [[u8; 4]; 0x800],
    audio_ram: [u8; 0x2000],
    audio_bank: u8,

    view2: KanekoView2,
    pandora: KanekoPandora,
    calc1: KanekoHit,
    ym2203: Ym2203,
    oki: Oki6295,

    sprite_irq: bool,
    unknown_irq: bool,
    vblank_irq: bool,
    latch: [u8; 2],
    latch_full: [bool; 2],
    audio_nmi_pending: bool,
    /// Set by a read of `$EC0000`, which resets the watchdog (MAME `sandscrp.cpp`).
    watchdog_kicked: bool,
    input: FrameInput,
}

impl SandscrpState {
    fn reset(&mut self) {
        self.ram.fill(0);
        self.palette_ram.fill(0);
        self.palette_rgba.fill([0, 0, 0, 0xFF]);
        self.audio_ram.fill(0);
        self.soft_reset();
    }

    /// Everything but RAM back to its reset state (a watchdog reset).
    fn soft_reset(&mut self) {
        self.audio_bank = 0;
        self.watchdog_kicked = false;
        self.view2.reset();
        self.pandora.reset();
        self.calc1.reset();
        self.ym2203.reset();
        self.ym2203.set_port_a(0xEF);
        self.ym2203.set_port_b(0xFF);
        self.oki.reset();
        self.sprite_irq = false;
        self.unknown_irq = false;
        self.vblank_irq = false;
        self.latch = [0, 0];
        self.latch_full = [false, false];
        self.audio_nmi_pending = false;
    }

    fn read_p(&self, idx: usize) -> u16 {
        let p = self.input.pads[idx];
        let mut v = 0xFFFFu16;
        if p.has(ArcadePad::UP) {
            v &= !0x0001;
        }
        if p.has(ArcadePad::DOWN) {
            v &= !0x0002;
        }
        if p.has(ArcadePad::LEFT) {
            v &= !0x0004;
        }
        if p.has(ArcadePad::RIGHT) {
            v &= !0x0008;
        }
        if p.has(ArcadePad::BTN1) {
            v &= !0x0010;
        }
        if p.has(ArcadePad::BTN2) {
            v &= !0x0020;
        }
        v
    }

    fn read_sys(&self) -> u16 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut v = 0xFFFFu16;
        if p1.has(ArcadePad::START) {
            v &= !0x0001;
        }
        if p2.has(ArcadePad::START) {
            v &= !0x0002;
        }
        if p1.has(ArcadePad::COIN) {
            v &= !0x0004;
        }
        if p2.has(ArcadePad::COIN) {
            v &= !0x0008;
        }
        v
    }

    fn read_word_inner(&mut self, addr: u32) -> u16 {
        let a = addr & 0xFF_FFFE;
        match a {
            0x00_0000..=0x07_FFFE => {
                let off = a as usize;
                if off + 1 < self.main_rom.len() {
                    u16::from_be_bytes([self.main_rom[off], self.main_rom[off + 1]])
                } else {
                    0xFFFF
                }
            }
            0x20_0000..=0x20_001E => self.calc1.read16(((a - 0x20_0000) >> 1) as usize),
            0x30_0000..=0x30_001E => self.view2.regs_read16((a - 0x30_0000) as usize),
            0x40_0000..=0x40_3FFE => self.view2.vram_read16((a - 0x40_0000) as usize),
            0x50_0000..=0x50_1FFE => self.pandora.read16_lsb(((a - 0x50_0000) >> 1) as usize),
            0x60_0000..=0x60_0FFE => self.palette_ram[((a - 0x60_0000) >> 1) as usize],
            0x70_0000..=0x70_FFFE => self.ram[((a - 0x70_0000) >> 1) as usize],
            0x80_0000 => {
                let mut v = 0u8;
                if self.sprite_irq {
                    v |= 0x08;
                }
                if self.unknown_irq {
                    v |= 0x10;
                }
                if self.vblank_irq {
                    v |= 0x20;
                }
                u16::from(v)
            }
            0xB0_0000 => self.read_p(0),
            0xB0_0002 => self.read_p(1),
            0xB0_0004 => self.read_sys(),
            0xB0_0006 => 0xFFFF,
            0xE0_0000 => {
                self.latch_full[1] = false;
                u16::from(self.latch[1])
            }
            0xEC_0000 => {
                self.watchdog_kicked = true;
                0xFFFF
            }
            0xE4_0000 => {
                let v: u8 = (if self.latch_full[0] { 0x80 } else { 0 })
                    | (if self.latch_full[1] { 0x40 } else { 0 });
                u16::from(v)
            }
            _ => 0,
        }
    }

    fn write_word_inner(&mut self, addr: u32, val: u16, mask: u16) {
        let a = addr & 0xFF_FFFE;
        match a {
            0x10_0000 if (mask & 0x00FF) != 0 => {
                let b = (val & 0xFF) as u8;
                if (b & 0x08) != 0 {
                    self.sprite_irq = false;
                }
                if (b & 0x10) != 0 {
                    self.unknown_irq = false;
                }
                if (b & 0x20) != 0 {
                    self.vblank_irq = false;
                }
            }
            0x20_0000..=0x20_001E => {
                self.calc1.write16(((a - 0x20_0000) >> 1) as usize, val, mask);
            }
            0x30_0000..=0x30_001E => {
                self.view2.regs_write16((a - 0x30_0000) as usize, val, mask);
            }
            0x40_0000..=0x40_3FFE => {
                self.view2.vram_write16((a - 0x40_0000) as usize, val, mask);
            }
            0x50_0000..=0x50_1FFE => {
                self.pandora.write16_lsb(((a - 0x50_0000) >> 1) as usize, val, mask);
            }
            0x60_0000..=0x60_0FFE => {
                let idx = ((a - 0x60_0000) >> 1) as usize;
                let next = (self.palette_ram[idx] & !mask) | (val & mask);
                self.palette_ram[idx] = next;
                self.palette_rgba[idx] = xgrb555_to_rgba(next);
            }
            0x70_0000..=0x70_FFFE => {
                let idx = ((a - 0x70_0000) >> 1) as usize;
                self.ram[idx] = (self.ram[idx] & !mask) | (val & mask);
            }
            0xE0_0000 if (mask & 0x00FF) != 0 => {
                self.latch[0] = (val & 0xFF) as u8;
                self.latch_full[0] = true;
                self.audio_nmi_pending = true;
            }
            0xE4_0000 if (mask & 0x00FF) != 0 => {
                let b = (val & 0xFF) as u8;
                self.latch_full[0] = (b & 0x80) != 0;
                self.latch_full[1] = (b & 0x40) != 0;
            }
            _ => {}
        }
    }
}

impl M68kBus for SandscrpState {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let w = self.read_word_inner(addr);
        if (addr & 1) == 0 { (w >> 8) as u8 } else { (w & 0xFF) as u8 }
    }
    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.read_word_inner(addr)
    }
    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        if (addr & 1) == 0 {
            self.write_word_inner(addr, u16::from(val) << 8, 0xFF00);
        } else {
            self.write_word_inner(addr, u16::from(val), 0x00FF);
        }
    }
    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.write_word_inner(addr, val, 0xFFFF);
    }
    fn ipl(&mut self, _at: u64) -> u8 {
        if self.vblank_irq || self.sprite_irq || self.unknown_irq { 1 } else { 0 }
    }
}

struct SandscrpAudioBus<'a>(&'a mut SandscrpState);
impl Z80Bus for SandscrpAudioBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.0.audio_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x8000..=0xBFFF => {
                let off = usize::from(self.0.audio_bank & 7) * 0x4000 + usize::from(addr - 0x8000);
                self.0.audio_rom.get(off).copied().unwrap_or(0xFF)
            }
            0xC000..=0xDFFF => self.0.audio_ram[usize::from(addr - 0xC000)],
            _ => 0xFF,
        }
    }
    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        if (0xC000..=0xDFFF).contains(&addr) {
            self.0.audio_ram[usize::from(addr - 0xC000)] = val;
        }
    }
    fn input(&mut self, port: u16, _at: u64) -> u8 {
        match (port & 0xFF) as u8 {
            0x02 | 0x03 => self.0.ym2203.read_port((port & 1) as u8),
            0x07 => {
                self.0.latch_full[0] = false;
                self.0.audio_nmi_pending = false;
                self.0.latch[0]
            }
            0x08 => {
                (if self.0.latch_full[1] { 0x80 } else { 0 })
                    | (if self.0.latch_full[0] { 0x40 } else { 0 })
            }
            _ => 0xFF,
        }
    }
    fn output(&mut self, port: u16, val: u8, _at: u64) -> u32 {
        match (port & 0xFF) as u8 {
            0x00 => self.0.audio_bank = val & 7,
            0x02 | 0x03 => self.0.ym2203.write_port((port & 1) as u8, val),
            0x04 => self.0.oki.write(val, &self.0.oki_rom),
            0x06 => {
                self.0.latch[1] = val;
                self.0.latch_full[1] = true;
            }
            _ => {}
        }
        0
    }
    fn int(&mut self, _at: u64) -> bool {
        self.0.ym2203.irq()
    }
    fn nmi(&mut self, _at: u64) -> bool {
        let p = self.0.audio_nmi_pending;
        self.0.audio_nmi_pending = false;
        p
    }
    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.0.audio_nmi_pending { at } else { u64::MAX }
    }
}

/// Sand Scorpion arcade board driver.
/// 3 s of the 12 MHz 68000.
const SANDSCRP_WATCHDOG_CYCLES: u64 = 36_000_000;

pub struct SandscrpBoard {
    rom_set: &'static RomSetDesc,
    m68k: M68kCpu,
    z80: Z80Cpu,
    st: SandscrpState,
    mixer: AudioMixer,
    ym_buf: Vec<i16>,
    oki_buf: Vec<i16>,
    m68k_frac: f64,
    z80_frac: f64,
    ym_frac: f64,
    oki_frac: f64,
    /// 68000 cycles until the watchdog resets the board (MAME `sandscrp.cpp`, 3 s); reads of
    /// `$EC0000` or of CALC1 register 0 restart it. The game waits for it after power on.
    watchdog_left: u64,
    pri_buf: Vec<u8>,
    fb: Framebuffer,
}

impl SandscrpBoard {
    /// Constructs a `SandscrpBoard` from a loaded ROM set.
    pub fn new(loaded: &LoadedRomSet, _config: &DriverConfig) -> Result<Self, String> {
        let rom_set = loaded.desc;
        let view2_rom = loaded.region("view2").map(<[u8]>::to_vec).unwrap_or_default();
        let spr_rom = loaded.region("sprites").map(<[u8]>::to_vec).unwrap_or_default();
        let mut st = SandscrpState {
            main_rom: Arc::from(loaded.region("maincpu").map(<[u8]>::to_vec).unwrap_or_default()),
            audio_rom: Arc::from(loaded.region("audiocpu").map(<[u8]>::to_vec).unwrap_or_default()),
            oki_rom: Arc::from(loaded.region("oki").map(<[u8]>::to_vec).unwrap_or_default()),
            ram: vec![0; 0x8000],
            palette_ram: [0; 0x800],
            palette_rgba: [[0, 0, 0, 0xFF]; 0x800],
            audio_ram: [0; 0x2000],
            audio_bank: 0,
            view2: KanekoView2::new(view2_rom, 0x400, 0x5B, 0, 256, 224, false),
            pandora: KanekoPandora::new(spr_rom, PandoraGfxLayout::StandardMsb, 0),
            calc1: KanekoHit::new(0),
            ym2203: Ym2203::new(),
            oki: Oki6295::new(true),
            sprite_irq: false,
            unknown_irq: false,
            vblank_irq: false,
            latch: [0, 0],
            latch_full: [false, false],
            audio_nmi_pending: false,
            watchdog_kicked: false,
            input: FrameInput::default(),
        };
        st.reset();
        let mut m68k = M68kCpu::new();
        let mut z80 = crate::z80::power_on();
        m68k.reset(&mut st);
        z80.reset();

        Ok(Self {
            rom_set,
            m68k,
            z80,
            st,
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            ym_buf: Vec::with_capacity(1024),
            oki_buf: Vec::with_capacity(512),
            m68k_frac: 0.0,
            z80_frac: 0.0,
            ym_frac: 0.0,
            oki_frac: 0.0,
            watchdog_left: SANDSCRP_WATCHDOG_CYCLES,
            pri_buf: vec![0; 256 * 224],
            fb: Framebuffer::new(256, 224),
        })
    }
}

impl SandscrpBoard {
    /// The watchdog's reset: the CPUs and chips, with RAM kept (MAME `running_machine::soft_reset`).
    fn watchdog_reset(&mut self) {
        self.st.soft_reset();
        crate::m68k::reset(&mut self.m68k, &mut self.st);
        self.z80.reset();
        self.watchdog_left = SANDSCRP_WATCHDOG_CYCLES;
    }
}

impl ArcadeDriver for SandscrpBoard {
    fn system_ram_words(&self) -> Option<&[u16]> {
        Some(&self.st.ram)
    }

    fn rom_set(&self) -> &'static RomSetDesc {
        self.rom_set
    }
    fn hardware_summary(&self) -> String {
        "Kaneko Sand Scorpion (68000 12 MHz, Z80 4 MHz, YM2203, OKI M6295, VIEW2, Pandora)"
            .to_owned()
    }
    fn reset(&mut self) {
        self.st.reset();
        self.m68k.reset(&mut self.st);
        self.z80.reset();
        self.mixer.reset();
        self.m68k_frac = 0.0;
        self.watchdog_left = SANDSCRP_WATCHDOG_CYCLES;
        self.z80_frac = 0.0;
        self.ym_frac = 0.0;
        self.oki_frac = 0.0;
        clear_fb(&mut self.fb);
    }
    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.st.input = *input;
        self.st.ym2203.set_port_a(0xEF);
        self.st.ym2203.set_port_b(if input.service_active { 0x7F } else { 0xFF });

        const REFRESH: f64 = 60.0;
        const LINES: usize = 256;
        let line_hz = REFRESH * LINES as f64;
        let m68k_per_line = 12_000_000.0 / line_hz;
        let z80_per_line = 4_000_000.0 / line_hz;
        let oki_per_line = (2_000_000.0 / 132.0) / line_hz;
        self.ym_buf.clear();
        self.oki_buf.clear();

        for line in 0..LINES {
            if line == 240 {
                self.st.vblank_irq = true;
                self.st.sprite_irq = true;
                self.m68k.invalidate_irq_cache();
                self.st.pandora.eof();
            }

            self.m68k_frac += m68k_per_line;
            let mstep = self.m68k_frac as u64;
            self.m68k_frac -= mstep as f64;
            if mstep > 0 {
                let target = self.m68k.cycles().saturating_add(mstep);
                crate::trace::run_m68k(&mut self.m68k, &mut self.st, target, |_| true);
                if self.st.watchdog_kicked || self.st.calc1.watchdog_kicked {
                    self.st.watchdog_kicked = false;
                    self.st.calc1.watchdog_kicked = false;
                    self.watchdog_left = SANDSCRP_WATCHDOG_CYCLES;
                } else if self.watchdog_left <= mstep {
                    self.watchdog_reset();
                } else {
                    self.watchdog_left -= mstep;
                }
            }

            self.z80_frac += z80_per_line;
            let zstep = self.z80_frac as u64;
            self.z80_frac -= zstep as f64;
            if zstep > 0 {
                let target = self.z80.cycles().saturating_add(zstep);
                self.z80.run(&mut SandscrpAudioBus(&mut self.st), target);
            }

            let ym_per_line =
                (4_000_000.0 / f64::from(self.st.ym2203.clocks_per_sample())) / line_hz;
            self.ym_frac += ym_per_line;
            let yn = self.ym_frac as usize;
            self.ym_frac -= yn as f64;
            for _ in 0..yn {
                let s = half(
                    self.st
                        .ym2203
                        .step_sample_mixed(route(0.50, YM2203_FM), route(0.50, YM2203_SSG)),
                );
                if render_audio {
                    self.ym_buf.push(s);
                }
            }

            self.oki_frac += oki_per_line;
            let on = self.oki_frac as usize;
            self.oki_frac -= on as f64;
            for _ in 0..on {
                let s = self.st.oki.step_sample(&self.st.oki_rom);
                if render_audio {
                    self.oki_buf.push(s);
                }
            }
        }

        if render_video {
            let bg = self.st.palette_rgba[0];
            let rgba = self.fb.rgba_mut();
            for chunk in rgba.as_chunks_mut::<4>().0 {
                *chunk = bg;
            }
            self.pri_buf.fill(0);
            for pri in 0..4u8 {
                self.st.view2.render_tilemap(
                    pri,
                    pri,
                    0,
                    16,
                    256,
                    224,
                    &self.st.palette_rgba,
                    rgba,
                    &mut self.pri_buf,
                );
            }
            self.st.pandora.update_fb(false, 0, 16, 256, 224, &self.st.palette_rgba, rgba);
            for pri in 4..8u8 {
                self.st.view2.render_tilemap(
                    pri,
                    pri,
                    0,
                    16,
                    256,
                    224,
                    &self.st.palette_rgba,
                    rgba,
                    &mut self.pri_buf,
                );
            }
        }

        if render_audio {
            let out_frames = ((DEFAULT_SAMPLE_RATE as f64) / REFRESH).round() as usize;
            self.mixer.begin_frame(out_frames);
            if !self.ym_buf.is_empty() {
                self.mixer.mix_resampled_mono(&self.ym_buf, DOUBLE);
            }
            if !self.oki_buf.is_empty() {
                self.mixer.mix_resampled_mono(&self.oki_buf, route(0.50, MSM6295));
            }
            self.mixer.finish_frame(false);
        }
    }
    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }
    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }
    fn apply_config(&mut self, _config: &DriverConfig) {}
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SDSC", 2, |io, v| {
            self.m68k.state(io);
            self.z80.state(io);
            self.mixer.state(io);
            state_u16_slice(io, &mut self.st.ram);
            state_u16_slice(io, &mut self.st.palette_ram);
            self.st.audio_ram.state(io);
            self.st.audio_bank.state(io);
            self.st.view2.state(io);
            self.st.pandora.state(io);
            self.st.calc1.state(io);
            self.st.ym2203.state(io);
            self.st.oki.state(io);
            self.st.sprite_irq.state(io);
            self.st.unknown_irq.state(io);
            self.st.vblank_irq.state(io);
            self.st.latch.state(io);
            self.st.latch_full.state(io);
            self.st.audio_nmi_pending.state(io);
            self.m68k_frac.state(io);
            self.z80_frac.state(io);
            self.ym_frac.state(io);
            self.oki_frac.state(io);
            if v >= 2 {
                self.watchdog_left.state(io);
                self.st.watchdog_kicked.state(io);
            } else {
                self.watchdog_left = SANDSCRP_WATCHDOG_CYCLES;
            }
        });
        if io.loading() {
            for (i, &w) in self.st.palette_ram.iter().enumerate() {
                self.st.palette_rgba[i] = xgrb555_to_rgba(w);
            }
            self.m68k.invalidate_irq_cache();
        }
    }
}
