//! Irem Traverse USA / Zippy Race (`travrusa`) and Seibu Kaihatsu Shot Rider (`shtrider`)
//! arcade board driver.
//!
//! Hardware modeled from MAME `mame0289` (`src/mame/irem/travrusa.cpp`, BSD-3-Clause):
//! - Main CPU: Zilog Z80 at `3.072 MHz` (`18.432 MHz / 6`) for Traverse USA / MotoRace /
//!   MotoTour / Shot Rider bootleg, and `6.0 MHz` for Shot Rider (`shtrider`, `shtridera`).
//! - Interrupts: VBlank level-asserts Z80 `/INT` across the full vertical blanking interval
//!   (lines `256..282` of `282`).
//! - Sound: Irem M52 Sound-C board (`IremAudioVariant::M52Small`: MC6803 at `3.579545 / 4 MHz`,
//!   2x AY-3-8910, 1x MSM5205 ADPCM, 4 discrete drums) driven via `0xD000`.
//! - Video: `240x256` visible raster (`384x282` total at `6.144 MHz`, `56.7376 Hz`,
//!   `Orientation::Rotate270`; Shot Rider sets additionally apply a post-rotation horizontal flip
//!   matching MAME `ROT270 | ORIENTATION_FLIP_X`).
//!   - 64x32 8x8 3bpp planar background tilemap with 4 horizontal scroll bands (top 3 bands scroll
//!     by `scrollx`, bottom 64-line band fixed at `0`) and split foreground tunnel priority on
//!     color palette `0x0F` pens `6` and `7`.
//!   - 128 16x16 3bpp planar sprites (`0xC800..=0xC9FF`, pen 0 transparent) clipped to the
//!     scrolling playfield bands.
//!   - Resistor-weighted color PROM palettes (`travrusa_palette` for Traverse USA / MotoRace /
//!     MotoTour / `shtriderb`; `shtrider_palette` for `shtrider` / `shtridera`).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::Framebuffer;
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::irem_audio::{IremAudio, IremAudioVariant};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Traverse USA / Zippy Race and Shot Rider hardware.
pub const DRIVER_ID: &str = "irem_travrusa";

/// Visible native framebuffer width (unrotated, MAME `x = 8..248`).
const SCREEN_W: u32 = 240;
/// Visible native framebuffer height (unrotated, MAME `y = 0..256`).
const SCREEN_H: u32 = 256;
/// Exact vertical refresh rate (`6,144,000 / (384 * 282)` Hz).
const REFRESH_HZ: f64 = 56.737_588_652_482_27;
/// Stock Traverse USA Z80 clock (`18.432 MHz / 6`).
const TRAVRUSA_CPU_HZ: u64 = 3_072_000;
/// Shot Rider (`shtrider`, `shtridera`) Z80 clock.
const SHTRIDER_CPU_HZ: u64 = 6_000_000;
/// Total scanlines per frame.
const VTOTAL: u64 = 282;
/// First VBlank scanline.
const VBLANK_LINE: u64 = 256;
/// Pixel clocks per scanline.
const HTOTAL: u64 = 384;
/// Pixel clock frequency (`18.432 MHz / 3`).
const PIXEL_CLOCK_HZ: u64 = 6_144_000;

/// Hardware variant within the Traverse USA / Shot Rider family.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TravrusaVariant {
    /// Standard Traverse USA / Zippy Race / MotoTour / bootlegs.
    Travrusa,
    /// MotoRace USA (Williams license, encrypted first 8 KiB CPU ROM).
    Motorace,
    /// Shot Rider (`shtrider`, 6 MHz Z80, dual char PROM palette, Shot Rider sprites).
    Shtrider,
    /// Shot Rider Sigma license (`shtridera`, 6 MHz Z80, data-line swapped first 8 KiB CPU ROM).
    ShtriderA,
    /// Shot Rider bootleg (`shtriderb`, 3.072 MHz Z80, Traverse USA palette, Shot Rider sprites,
    /// protection I/O port `0x11`).
    ShtriderB,
}

impl TravrusaVariant {
    fn from_shortname(shortname: &str) -> Self {
        match shortname {
            "motorace" => Self::Motorace,
            "shtrider" => Self::Shtrider,
            "shtridera" => Self::ShtriderA,
            "shtriderb" => Self::ShtriderB,
            _ => Self::Travrusa,
        }
    }

    const fn is_shtrider(self) -> bool {
        matches!(self, Self::Shtrider | Self::ShtriderA | Self::ShtriderB)
    }

    const fn uses_shtrider_palette(self) -> bool {
        matches!(self, Self::Shtrider | Self::ShtriderA)
    }

    const fn base_cpu_hz(self) -> u64 {
        match self {
            Self::Shtrider | Self::ShtriderA => SHTRIDER_CPU_HZ,
            Self::Travrusa | Self::Motorace | Self::ShtriderB => TRAVRUSA_CPU_HZ,
        }
    }
}

/// Decrypts the first 8 KiB of MotoRace USA main CPU ROM (`init_motorace`).
fn decrypt_motorace_rom(rom: &mut [u8]) {
    if rom.len() < 0x2000 {
        return;
    }
    let mut buf = [0u8; 0x2000];
    buf.copy_from_slice(&rom[..0x2000]);
    for (a, &src) in buf.iter().enumerate() {
        // bitswap<16>(A, 15,14,13, 9,7,5,3,1, 12,10,8,6,4,2,0, 11)
        let j = (((a >> 9) & 1) << 12)
            | (((a >> 7) & 1) << 11)
            | (((a >> 5) & 1) << 10)
            | (((a >> 3) & 1) << 9)
            | (((a >> 1) & 1) << 8)
            | (((a >> 12) & 1) << 7)
            | (((a >> 10) & 1) << 6)
            | (((a >> 8) & 1) << 5)
            | (((a >> 6) & 1) << 4)
            | (((a >> 4) & 1) << 3)
            | (((a >> 2) & 1) << 2)
            | ((a & 1) << 1)
            | ((a >> 11) & 1);
        // bitswap<8>(v, 2,7,4,1,6,3,0,5)
        let d = (((src >> 2) & 1) << 7)
            | (((src >> 7) & 1) << 6)
            | (((src >> 4) & 1) << 5)
            | (((src >> 1) & 1) << 4)
            | (((src >> 6) & 1) << 3)
            | (((src >> 3) & 1) << 2)
            | ((src & 1) << 1)
            | ((src >> 5) & 1);
        rom[j] = d;
    }
}

/// Decrypts the first 8 KiB of Shot Rider Sigma license main CPU ROM (`init_shtridra`).
fn decrypt_shtridera_rom(rom: &mut [u8]) {
    let limit = rom.len().min(0x2000);
    for byte in &mut rom[..limit] {
        let v = *byte;
        // bitswap<8>(v, 7, 5, 6, 3, 4, 2, 1, 0) - swaps D5/D6 and D3/D4.
        *byte = (v & 0x87)
            | (((v >> 5) & 1) << 6)
            | (((v >> 6) & 1) << 5)
            | (((v >> 3) & 1) << 4)
            | (((v >> 4) & 1) << 3);
    }
}

/// Decodes 8x8 3bpp planar tiles matching MAME `gfx_8x8x3_planar`.
fn decode_tiles(rom: &[u8]) -> Vec<[u8; 64]> {
    let plane_sz = rom.len() / 3;
    let count = (plane_sz / 8).max(1);
    let mut tiles = vec![[0u8; 64]; count];
    for (t, tile) in tiles.iter_mut().enumerate() {
        let base = t * 8;
        if base + 8 > plane_sz {
            break;
        }
        for y in 0..8usize {
            let p2 = rom[plane_sz * 2 + base + y];
            let p1 = rom[plane_sz + base + y];
            let p0 = rom[base + y];
            for x in 0..8usize {
                let bit = 7 - x;
                tile[y * 8 + x] =
                    (((p2 >> bit) & 1) << 2) | (((p1 >> bit) & 1) << 1) | ((p0 >> bit) & 1);
            }
        }
    }
    tiles
}

/// Decodes 16x16 3bpp planar sprites for Traverse USA or Shot Rider layouts.
fn decode_sprites(rom: &[u8], shtrider_layout: bool) -> Vec<[u8; 256]> {
    let plane_sz = rom.len() / 3;
    let count = (plane_sz / 32).max(1);
    let mut sprites = vec![[0u8; 256]; count];
    for (s, sprite) in sprites.iter_mut().enumerate() {
        let base = s * 32;
        if base + 32 > plane_sz {
            break;
        }
        for y in 0..16usize {
            for x in 0..16usize {
                let byte_off = if shtrider_layout {
                    let y_off = if y < 8 { y } else { 16 + (y - 8) };
                    let x_off = if x < 8 { 0 } else { 8 };
                    y_off + x_off
                } else {
                    let x_off = if x < 8 { 0 } else { 16 };
                    y + x_off
                };
                let bit = 7 - (x & 7);
                let p2 = (rom[plane_sz * 2 + base + byte_off] >> bit) & 1;
                let p1 = (rom[plane_sz + base + byte_off] >> bit) & 1;
                let p0 = (rom[base + byte_off] >> bit) & 1;
                sprite[y * 16 + x] = (p2 << 2) | (p1 << 1) | p0;
            }
        }
    }
    sprites
}

/// Decodes the 256-pen RGBA8888 palette (`0..128` tiles, `128..256` sprites) from color PROMs.
fn decode_palette(proms: &[u8], shtrider_palette: bool) -> [[u8; 4]; 256] {
    let get = |idx: usize| -> u8 { proms.get(idx).copied().unwrap_or(0) };
    let mut indirect = [[0u8, 0, 0, 0xFF]; 0x90];

    if shtrider_palette {
        for (i, slot) in indirect.iter_mut().enumerate().take(0x80) {
            let p0 = get(i);
            let p1 = get(i + 0x100);
            let r = 0x47 * ((p0 >> 2) & 1) + 0x97 * ((p0 >> 3) & 1);
            let g = 0x21 * ((p1 >> 3) & 1) + 0x47 * (p0 & 1) + 0x97 * ((p0 >> 1) & 1);
            let b = 0x21 * (p1 & 1) + 0x47 * ((p1 >> 1) & 1) + 0x97 * ((p1 >> 2) & 1);
            *slot = [r, g, b, 0xFF];
        }
        for (i, slot) in indirect[0x80..0x90].iter_mut().enumerate() {
            let p = get(0x200 + i);
            let r = 0x47 * ((p >> 6) & 1) + 0x97 * ((p >> 7) & 1);
            let g = 0x21 * ((p >> 3) & 1) + 0x47 * ((p >> 4) & 1) + 0x97 * ((p >> 5) & 1);
            let b = 0x21 * (p & 1) + 0x47 * ((p >> 1) & 1) + 0x97 * ((p >> 2) & 1);
            *slot = [r, g, b, 0xFF];
        }
    } else {
        for (i, slot) in indirect.iter_mut().enumerate().take(0x80) {
            let p = get(i);
            let r = 0x52 * ((p >> 6) & 1) + 0xAD * ((p >> 7) & 1);
            let g = 0x21 * ((p >> 3) & 1) + 0x47 * ((p >> 4) & 1) + 0x97 * ((p >> 5) & 1);
            let b = 0x21 * (p & 1) + 0x47 * ((p >> 1) & 1) + 0x97 * ((p >> 2) & 1);
            *slot = [r, g, b, 0xFF];
        }
        for (i, slot) in indirect[0x80..0x90].iter_mut().enumerate() {
            let p = get(0x200 + i);
            let r = 0x52 * ((p >> 6) & 1) + 0xAD * ((p >> 7) & 1);
            let g = 0x21 * ((p >> 3) & 1) + 0x47 * ((p >> 4) & 1) + 0x97 * ((p >> 5) & 1);
            let b = 0x21 * (p & 1) + 0x47 * ((p >> 1) & 1) + 0x97 * ((p >> 2) & 1);
            *slot = [r, g, b, 0xFF];
        }
    }

    let mut pens = [[0u8, 0, 0, 0xFF]; 256];
    pens[..0x80].copy_from_slice(&indirect[..0x80]);
    for (i, slot) in pens[0x80..0x100].iter_mut().enumerate() {
        let entry = usize::from(get(0x220 + i) & 0x0F) | 0x80;
        *slot = indirect[entry];
    }
    pens
}

/// Temporary Z80 bus view during frame stepping.
struct TravrusaBus<'a> {
    variant: TravrusaVariant,
    rom: &'a [u8],
    vram: &'a mut [u8; 0x1000],
    spriteram: &'a mut [u8; 0x0200],
    work_ram: &'a mut [u8; 0x1000],
    scrollx: &'a mut [u8; 2],
    flipscreen_reg: &'a mut u8,
    audio: &'a mut IremAudio,
    audio_synced_at: &'a mut u64,
    main_clock_hz: u64,
    render_audio: bool,
    /// `/INT` follows VBLANK (`screen_vblank`): held from this cycle...
    vblank_start: u64,
    /// ...to this one.
    vblank_end: u64,
    system: u8,
    p1: u8,
    p2: u8,
    dsw1: u8,
    dsw2: u8,
}

impl Z80Bus for TravrusaBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x7FFF => self.rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0x8000..=0x8FFF => self.vram[usize::from(address - 0x8000)],
            0xD000 => self.system,
            0xD001 => self.p1,
            0xD002 => self.p2,
            0xD003 => self.dsw1,
            0xD004 => self.dsw2,
            0xE000..=0xEFFF => self.work_ram[usize::from(address - 0xE000)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, at: u64) {
        match address {
            0x8000..=0x8FFF => self.vram[usize::from(address - 0x8000)] = value,
            0x9000 => self.scrollx[0] = value,
            0xA000 => self.scrollx[1] = value,
            0xC800..=0xC9FF => self.spriteram[usize::from(address - 0xC800)] = value,
            0xD000 => {
                if at > *self.audio_synced_at {
                    let delta = at - *self.audio_synced_at;
                    self.audio.step_for_main_cycles(delta, self.main_clock_hz, self.render_audio);
                    *self.audio_synced_at = at;
                }
                self.audio.write_cmd(value);
            }
            0xD001 => {
                *self.flipscreen_reg = value;
            }
            0xE000..=0xEFFF => self.work_ram[usize::from(address - 0xE000)] = value,
            _ => {}
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        if self.variant == TravrusaVariant::ShtriderB && (port & 0x00FF) == 0x0011 {
            0x88
        } else {
            0xFF
        }
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, at: u64) -> bool {
        at >= self.vblank_start && at < self.vblank_end
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if at < self.vblank_start {
            self.vblank_start
        } else if at < self.vblank_end {
            at
        } else {
            u64::MAX
        }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        0xFF
    }
}

/// Irem Traverse USA / Zippy Race and Seibu Kaihatsu Shot Rider arcade board driver.
pub struct TravrusaDriver {
    desc: &'static RomSetDesc,
    variant: TravrusaVariant,
    rom: Vec<u8>,
    tiles: Vec<[u8; 64]>,
    sprites: Vec<[u8; 256]>,
    palette: [[u8; 4]; 256],
    cpu: Z80Cpu,
    vram: [u8; 0x1000],
    spriteram: [u8; 0x0200],
    work_ram: [u8; 0x1000],
    scrollx: [u8; 2],
    flipscreen_reg: u8,
    last_dsw2: u8,
    audio: IremAudio,
    fb: Framebuffer,
    config: DriverConfig,
}

impl TravrusaDriver {
    /// Creates a new Traverse USA / Shot Rider driver from a loaded ROM set.
    ///
    /// # Errors
    /// Returns an error if any required ROM region (`maincpu`, `soundcpu`, `tiles`, `sprites`,
    /// `proms`) is missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let mut main_rom = rom_set.require_region("maincpu")?.to_vec();
        let sound_rom = rom_set.require_region("soundcpu")?.to_vec();
        let tiles_rom = rom_set.require_region("tiles")?;
        let sprites_rom = rom_set.require_region("sprites")?;
        let proms = rom_set.require_region("proms")?;

        let variant = TravrusaVariant::from_shortname(rom_set.desc.shortname);
        match variant {
            TravrusaVariant::Motorace => decrypt_motorace_rom(&mut main_rom),
            TravrusaVariant::ShtriderA => decrypt_shtridera_rom(&mut main_rom),
            _ => {}
        }

        let tiles = decode_tiles(tiles_rom);
        let sprites = decode_sprites(sprites_rom, variant.is_shtrider());
        let palette = decode_palette(proms, variant.uses_shtrider_palette());
        let audio = IremAudio::new(IremAudioVariant::M52Small, sound_rom);
        let default_dsw2 = if variant.is_shtrider() { 0xFF } else { 0xFD };

        Ok(Self {
            desc: rom_set.desc,
            variant,
            rom: main_rom,
            tiles,
            sprites,
            palette,
            cpu: crate::z80::power_on(),
            vram: [0; 0x1000],
            spriteram: [0; 0x0200],
            work_ram: [0; 0x1000],
            scrollx: [0; 2],
            flipscreen_reg: 0,
            last_dsw2: default_dsw2,
            audio,
            fb: Framebuffer::new(SCREEN_W, SCREEN_H),
            config: *config,
        })
    }

    fn build_inputs(&self, input: &FrameInput) -> (u8, u8, u8, u8, u8) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let dip_a = if input.dip_a != 0 { input.dip_a } else { self.config.dip_a };
        let dip_b = if input.dip_b != 0 { input.dip_b } else { self.config.dip_b };

        if self.variant.is_shtrider() {
            // Shot Rider active-LOW input mapping.
            let mut system = 0xFFu8;
            if p1.has(ArcadePad::START) {
                system &= !0x01;
            }
            if p2.has(ArcadePad::START) {
                system &= !0x02;
            }
            if p1.has(ArcadePad::COIN) {
                system &= !0x08;
            }
            if p2.has(ArcadePad::COIN) {
                system &= !0x80;
            }

            let mut in_p1 = 0xFFu8;
            if p1.has(ArcadePad::RIGHT) {
                in_p1 &= !0x01;
            }
            if p1.has(ArcadePad::LEFT) {
                in_p1 &= !0x02;
            }
            if p2.has(ArcadePad::BTN2) {
                in_p1 &= !0x04;
            }
            if p2.has(ArcadePad::BTN1) {
                in_p1 &= !0x08;
            }
            if p1.has(ArcadePad::BTN1) {
                in_p1 &= !0x20;
            }
            if p1.has(ArcadePad::BTN2) {
                in_p1 &= !0x80;
            }

            let mut in_p2 = 0xFFu8;
            if p2.has(ArcadePad::LEFT) {
                in_p2 &= !0x04;
            }
            if p2.has(ArcadePad::RIGHT) {
                in_p2 &= !0x08;
            }

            let dsw1 = if dip_a != 0 { dip_a } else { 0xFF };
            let mut dsw2 = if dip_b != 0 { dip_b } else { 0xFF };
            match self.config.difficulty {
                Difficulty::Hard | Difficulty::Hardest => dsw2 &= !0x04,
                Difficulty::Easiest | Difficulty::Easy | Difficulty::Normal => dsw2 |= 0x04,
                Difficulty::Default => {}
            }
            (system, in_p1, in_p2, dsw1, dsw2)
        } else {
            // Traverse USA / Zippy Race / MotoRace / MotoTour active-LOW input mapping.
            let mut system = 0xFFu8;
            if p1.has(ArcadePad::START) {
                system &= !0x01;
            }
            if p2.has(ArcadePad::START) {
                system &= !0x02;
            }
            if p1.has(ArcadePad::SERVICE) {
                system &= !0x04;
            }
            if p1.has(ArcadePad::COIN) {
                system &= !0x08;
            }

            let mut in_p1 = 0xFFu8;
            if p1.has(ArcadePad::RIGHT) {
                in_p1 &= !0x01;
            }
            if p1.has(ArcadePad::LEFT) {
                in_p1 &= !0x02;
            }
            if p1.has(ArcadePad::BTN1) {
                in_p1 &= !0x20;
            }
            if p1.has(ArcadePad::BTN2) {
                in_p1 &= !0x80;
            }

            let mut in_p2 = 0xFFu8;
            if p2.has(ArcadePad::RIGHT) {
                in_p2 &= !0x01;
            }
            if p2.has(ArcadePad::LEFT) {
                in_p2 &= !0x02;
            }
            if p2.has(ArcadePad::COIN) {
                in_p2 &= !0x10;
            }
            if p2.has(ArcadePad::BTN1) {
                in_p2 &= !0x20;
            }
            if p2.has(ArcadePad::BTN2) {
                in_p2 &= !0x80;
            }

            // DSW1 default: 8/120 fuel (0x03), low consumption (0x04), continue yes (0x00), 1C/1C (0xF0) = 0xF7.
            let mut dsw1 = if dip_a != 0 { dip_a } else { 0xF7 };
            match self.config.difficulty {
                Difficulty::Easiest | Difficulty::Easy => dsw1 = (dsw1 & !0x07) | 0x07,
                Difficulty::Normal => dsw1 = (dsw1 & !0x07) | 0x06,
                Difficulty::Hard => dsw1 = (dsw1 & !0x07) | 0x01,
                Difficulty::Hardest => dsw1 &= !0x07,
                Difficulty::Default => {}
            }
            if self.config.free_play {
                dsw1 &= !0xF0;
            }

            // DSW2 default: flip off (0x01), upright (0x00), coin mode 1 (0x04), mph (0x08),
            // stop off (0x10), Traverse USA title (0x20), invuln off (0x40), test off (0x80) = 0xFD.
            let mut dsw2 = if dip_b != 0 { dip_b } else { 0xFD };
            if input.service_active || p1.has(ArcadePad::TEST) {
                dsw2 &= !0x80;
            }

            (system, in_p1, in_p2, dsw1, dsw2)
        }
    }

    #[inline]
    fn effective_flip(&self) -> bool {
        ((self.flipscreen_reg & 1) ^ ((!self.last_dsw2) & 1)) != 0
    }

    fn render_video(&mut self) {
        let flip = self.effective_flip();
        let scroll = usize::from(self.scrollx[0]) + 256 * usize::from(self.scrollx[1]);
        let rgba = self.fb.rgba_mut();
        let w = SCREEN_W as usize;
        let h = SCREEN_H as usize;
        let tile_count = self.tiles.len();

        // 1. Background tilemap (LAYER1: all group 0 pens + group 1 pens 0..5).
        //    Visible MAME region is x = 8..248, y = 0..256.
        for fb_y in 0..h {
            let screen_y = fb_y;
            let uy = if flip { 255 - screen_y } else { screen_y };
            let band_scroll = if uy < 192 { scroll } else { 0 };
            let tile_row = uy >> 3;
            let py_in_tile = uy & 7;
            let row_base = fb_y * w * 4;

            for fb_x in 0..w {
                let screen_x = fb_x + 8;
                let ux = if flip { 255 - screen_x } else { screen_x };
                let map_x = (ux + band_scroll) & 0x1FF;
                let tile_col = map_x >> 3;
                let px_in_tile = map_x & 7;

                let tile_idx = tile_row * 64 + tile_col;
                let attr = self.vram[tile_idx * 2 + 1];
                let code = (usize::from(self.vram[tile_idx * 2]) | (usize::from(attr & 0xC0) << 2))
                    % tile_count;
                let color = usize::from(attr & 0x0F);
                // TILE_FLIPXY((attr & 0x30) >> 4): bit 5 flips X, bit 4 flips Y (`travrusa.cpp`).
                let tx = if (attr & 0x20) != 0 { 7 - px_in_tile } else { px_in_tile };
                let ty = if (attr & 0x10) != 0 { 7 - py_in_tile } else { py_in_tile };
                let pen = usize::from(self.tiles[code][ty * 8 + tx]);
                let px = self.palette[color * 8 + pen];
                let off = row_base + fb_x * 4;
                rgba[off..off + 4].copy_from_slice(&px);
            }
        }

        // 2. Sprites (back-to-front from 0x1FC down to 0, clipped to active road band).
        let (clip_min_y, clip_max_y) = if flip { (64i32, 256i32) } else { (0i32, 192i32) };
        let sprite_count = self.sprites.len();

        for idx in (0..128usize).rev() {
            let offs = idx * 4;
            let mut sx = ((i32::from(self.spriteram[offs + 3]) + 8) & 0xFF) - 8;
            let mut sy = 240 - i32::from(self.spriteram[offs]);
            let code = usize::from(self.spriteram[offs + 2]) % sprite_count;
            let attr = self.spriteram[offs + 1];
            let color = usize::from(attr & 0x0F);
            let mut flipx = (attr & 0x40) != 0;
            let mut flipy = (attr & 0x80) != 0;

            if flip {
                sx = 240 - sx;
                sy = 240 - sy;
                flipx = !flipx;
                flipy = !flipy;
            }

            let sprite = &self.sprites[code];
            let pal_base = 0x80 + color * 8;

            for py in 0..16usize {
                let dy = sy + py as i32;
                if !(clip_min_y..clip_max_y).contains(&dy) {
                    continue;
                }
                let src_y = if flipy { 15 - py } else { py };
                let row_base = (dy as usize) * w * 4;
                for px_i in 0..16usize {
                    let dx = sx + px_i as i32;
                    if !(8..248).contains(&dx) {
                        continue;
                    }
                    let src_x = if flipx { 15 - px_i } else { px_i };
                    let pen = usize::from(sprite[src_y * 16 + src_x]);
                    if pen == 0 {
                        continue;
                    }
                    let px = self.palette[pal_base + pen];
                    let off = row_base + ((dx - 8) as usize) * 4;
                    rgba[off..off + 4].copy_from_slice(&px);
                }
            }
        }

        // 3. Foreground tunnel overlay (LAYER0: group 1 == color 0x0F, opaque pens 6 and 7).
        for fb_y in 0..h {
            let screen_y = fb_y;
            let uy = if flip { 255 - screen_y } else { screen_y };
            let band_scroll = if uy < 192 { scroll } else { 0 };
            let tile_row = uy >> 3;
            let py_in_tile = uy & 7;
            let row_base = fb_y * w * 4;

            for fb_x in 0..w {
                let screen_x = fb_x + 8;
                let ux = if flip { 255 - screen_x } else { screen_x };
                let map_x = (ux + band_scroll) & 0x1FF;
                let tile_col = map_x >> 3;
                let tile_idx = tile_row * 64 + tile_col;
                let attr = self.vram[tile_idx * 2 + 1];
                if (attr & 0x0F) != 0x0F {
                    continue;
                }
                let px_in_tile = map_x & 7;
                let code = (usize::from(self.vram[tile_idx * 2]) | (usize::from(attr & 0xC0) << 2))
                    % tile_count;
                let tx = if (attr & 0x20) != 0 { 7 - px_in_tile } else { px_in_tile };
                let ty = if (attr & 0x10) != 0 { 7 - py_in_tile } else { py_in_tile };
                let pen = usize::from(self.tiles[code][ty * 8 + tx]);
                if pen < 6 {
                    continue;
                }
                let px = self.palette[0x0F * 8 + pen];
                let off = row_base + fb_x * 4;
                rgba[off..off + 4].copy_from_slice(&px);
            }
        }

        // 4. Shot Rider sets use MAME `ROT270 | ORIENTATION_FLIP_X`.
        //    Flipping native rows vertically before `Orientation::Rotate270` maps
        //    `(x, y) -> (H - 1 - y, W - 1 - x)`, matching `ROT270 | ORIENTATION_FLIP_X`.
        if self.variant.is_shtrider() {
            let row_bytes = w * 4;
            for y in 0..(h / 2) {
                let top = y * row_bytes;
                let bot = (h - 1 - y) * row_bytes;
                let (head, tail) = rgba.split_at_mut(bot);
                head[top..top + row_bytes].swap_with_slice(&mut tail[..row_bytes]);
            }
        }
    }
}

/// Registry constructor for [`TravrusaDriver`].
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(TravrusaDriver::new(rom_set, config)?))
}

impl ArcadeDriver for TravrusaDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        match self.variant {
            TravrusaVariant::Shtrider | TravrusaVariant::ShtriderA => {
                "Seibu Shot Rider (Z80 @ 6.0 MHz, Irem M52 Sound-C, 240x256 Rotate270)".to_string()
            }
            TravrusaVariant::ShtriderB => {
                "Seibu Shot Rider Bootleg (Z80 @ 3.072 MHz, Irem M52 Sound-C, 240x256 Rotate270)"
                    .to_string()
            }
            TravrusaVariant::Travrusa | TravrusaVariant::Motorace => {
                "Irem Traverse USA / Zippy Race (Z80 @ 3.072 MHz, M52 Sound-C, 240x256 Rotate270)"
                    .to_string()
            }
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let (system, p1, p2, dsw1, dsw2) = self.build_inputs(input);
        self.last_dsw2 = dsw2;

        let speed = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        let base_hz = self.variant.base_cpu_hz();
        let main_clock_hz = (base_hz * speed) / 100;
        let frame_cycles = (main_clock_hz * HTOTAL * VTOTAL) / PIXEL_CLOCK_HZ;
        let vblank_cycles = (frame_cycles * (VTOTAL - VBLANK_LINE)) / VTOTAL;
        let (start, end) = crate::frame::bounds(self.cpu.cycles(), frame_cycles);
        // The frame starts as VBLANK starts; none is signalled at power on.
        let (vblank_start, vblank_end) =
            if start >= 0 { (start as u64, start as u64 + vblank_cycles) } else { (0, 0) };

        self.audio.begin_frame();
        let mut audio_synced_at = self.cpu.cycles();

        {
            let mut bus = TravrusaBus {
                variant: self.variant,
                rom: &self.rom,
                vram: &mut self.vram,
                spriteram: &mut self.spriteram,
                work_ram: &mut self.work_ram,
                scrollx: &mut self.scrollx,
                flipscreen_reg: &mut self.flipscreen_reg,
                audio: &mut self.audio,
                audio_synced_at: &mut audio_synced_at,
                main_clock_hz,
                render_audio,
                vblank_start,
                vblank_end,
                system,
                p1,
                p2,
                dsw1,
                dsw2,
            };
            crate::trace::run_z80(&mut self.cpu, &mut bus, end);
        }

        let end = self.cpu.cycles();
        if end > audio_synced_at {
            self.audio.step_for_main_cycles(end - audio_synced_at, main_clock_hz, render_audio);
        }
        let _ = self.audio.finish_frame(REFRESH_HZ, render_audio);

        if render_video {
            self.render_video();
        }
    }

    fn reset(&mut self) {
        self.cpu = crate::z80::power_on();
        self.vram.fill(0);
        self.spriteram.fill(0);
        self.work_ram.fill(0);
        self.scrollx = [0; 2];
        self.flipscreen_reg = 0;
        self.last_dsw2 = if self.variant.is_shtrider() { 0xFF } else { 0xFD };
        self.audio.reset();
        self.fb.clear([0, 0, 0, 0xFF]);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.audio.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TRVU", 1, |io, _| {
            self.cpu.state(io);
            self.vram.state(io);
            self.spriteram.state(io);
            self.work_ram.state(io);
            self.scrollx.state(io);
            self.flipscreen_reg.state(io);
            self.last_dsw2.state(io);
            self.audio.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram)
    }
}

#[cfg(test)]
mod tests {
    use cab_rom::{
        EmptyRomSource, Orientation, RomEntry, RomFlags, RomRegionDesc, ScreenSpec,
        build_stored_zip, load_rom_set,
    };

    use super::*;

    #[test]
    fn motorace_and_shtridera_decryption_are_bijective() {
        let mut rom = vec![0u8; 0x2000];
        for (i, b) in rom.iter_mut().enumerate() {
            *b = (i & 0xFF) as u8;
        }
        decrypt_motorace_rom(&mut rom);
        let mut counts = [0usize; 256];
        for &b in &rom {
            counts[usize::from(b)] += 1;
        }
        assert!(counts.iter().all(|&c| c == 32));

        let mut sr = (0..=255u8).collect::<Vec<_>>();
        decrypt_shtridera_rom(&mut sr);
        let mut seen = [false; 256];
        for b in sr {
            seen[usize::from(b)] = true;
        }
        assert!(seen.iter().all(|&s| s));
    }

    #[test]
    fn travrusa_synthetic_step_and_savestate_roundtrip() {
        static REGIONS: &[RomRegionDesc] = &[
            RomRegionDesc {
                name: "maincpu",
                total_size: 0x10000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "main.bin",
                    size: 0x2000,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc {
                name: "soundcpu",
                total_size: 0x8000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "snd.bin",
                    size: 0x1000,
                    crc32: 0,
                    offset: 0x7000,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc {
                name: "tiles",
                total_size: 0x6000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "tiles.bin",
                    size: 0x6000,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc {
                name: "sprites",
                total_size: 0x6000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "spr.bin",
                    size: 0x6000,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc {
                name: "proms",
                total_size: 0x0320,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "proms.bin",
                    size: 0x0320,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
        ];
        static DESC: RomSetDesc = RomSetDesc {
            shortname: "travrusa",
            parent: None,
            bios: None,
            description: "Synthetic Traverse USA",
            year: "1983",
            manufacturer: "Irem",
            driver_id: DRIVER_ID,
            screen: ScreenSpec {
                width: SCREEN_W,
                height: SCREEN_H,
                refresh_hz: REFRESH_HZ,
                orientation: Orientation::Rotate270,
            },
            players: 2,
            buttons: 2,
            uses_pointer: false,
            uses_analog: false,
            regions: REGIONS,
        };

        let mut main = vec![0u8; 0x2000];
        // LD A, 0x01; LD (0xD000), A; JR -2
        main[..7].copy_from_slice(&[0x3E, 0x01, 0x32, 0x00, 0xD0, 0x18, 0xFE]);
        let mut snd = vec![0u8; 0x1000];
        // M6803 reset vector -> 0x7000: BRA -2
        snd[0x0000] = 0x20;
        snd[0x0001] = 0xFE;
        snd[0x0FFE] = 0x70;
        snd[0x0FFF] = 0x00;

        let zip = build_stored_zip(&[
            ("main.bin", &main),
            ("snd.bin", &snd),
            ("tiles.bin", &vec![0xFFu8; 0x6000]),
            ("spr.bin", &vec![0u8; 0x6000]),
            ("proms.bin", &vec![0xFFu8; 0x0320]),
        ]);
        let loaded = load_rom_set(&DESC, &zip, &EmptyRomSource).expect("load travrusa synth");
        let cfg = DriverConfig::default();
        let mut a = create(&loaded, &cfg).expect("create A");
        let mut b = create(&loaded, &cfg).expect("create B");
        let input = FrameInput::default();

        for _ in 0..3 {
            a.step_frame(&input, true, true);
        }
        let mut save_io = StateIo::save();
        a.state(&mut save_io);
        assert!(save_io.failed().is_none());

        let mut load_io = StateIo::load(save_io.into_bytes());
        b.state(&mut load_io);
        assert!(load_io.failed().is_none());

        for _ in 0..3 {
            a.step_frame(&input, true, true);
            b.step_frame(&input, true, true);
        }
        assert_eq!(a.video_frame().rgba, b.video_frame().rgba);
        assert_eq!(a.audio_samples(), b.audio_samples());
    }
}
