//! Irem M57 arcade board driver (`troangel` / Tropical Angel and `newtangl`).
//!
//! Hardware modeled from MAME `mame0289` (`src/mame/irem/m57.cpp`, BSD-3-Clause):
//! - Main CPU: Zilog Z80 at `3.072 MHz` (`18.432 MHz / 6`, `54,144` T-states/frame).
//! - Interrupts: VBlank asserts Z80 `/INT` (`irq0_line_hold`, cleared on acknowledge).
//! - Sound: Irem M52 Sound-C / Sound-E board (`IremAudioVariant::M52Small`: MC6803 at
//!   `3.579545 / 4 MHz`, 2x AY-3-8910, 1x MSM5205 ADPCM, 4 discrete drums) driven via `0xD000`.
//! - Video: `240x240` visible raster (`384x282` total at `6.144 MHz`, `56.7376 Hz`,
//!   `Orientation::Horizontal`, visible area `x = 8..248, y = 8..248`):
//!   - 32x32 8x8 3bpp planar background tilemap (`0x8000..=0x87FF`, attribute byte first,
//!     code byte second) with per-row scroll (`y = 64..128` scrolled by `scrollram[0x40]`) and
//!     signed 16-bit clamped horizontal scanline shifting on `y = 128..=247`.
//!   - 56 16x32 3bpp planar sprites (`0xC820..=0xC8FF`) across 4 sprite banks of 64 tiles with
//!     inverted sprite lookup PROM (`~val & 0x0F`, indirect entry `15` transparent).
//!   - Dual 256x4 character palette PROMs, 32x8 sprite palette PROM, and 256x4 sprite LUT PROM.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::Framebuffer;
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::irem_audio::{IremAudio, IremAudioVariant};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Irem M57 (Tropical Angel) hardware.
pub const DRIVER_ID: &str = "irem_m57";

/// Visible native framebuffer width (`x = 8..248`).
const SCREEN_W: u32 = 240;
/// Visible native framebuffer height (`y = 8..248`).
const SCREEN_H: u32 = 240;
/// Exact vertical refresh rate (`6,144,000 / (384 * 282)` Hz).
const REFRESH_HZ: f64 = 56.737_588_652_482_27;
/// Stock Z80 clock frequency (`18.432 MHz / 6`).
const MAIN_CPU_HZ: u64 = 3_072_000;
/// Z80 T-states per frame (`3,072,000 * 384 * 282 / 6,144,000`).
const CYCLES_PER_FRAME: u64 = 54_144;

/// Decoded M57 character and sprite palettes.
struct M57Palette {
    /// 256 character RGBA8888 colors (32 palettes x 8 pens).
    chars: [[u8; 4]; 256],
    /// 16 base sprite RGBA8888 colors (entry 15 is transparent).
    sprite_colors: [[u8; 4]; 16],
    /// 256-entry inverted sprite pen-to-color lookup table (`0..=15`, `15` = transparent).
    sprite_lut: [u8; 256],
}

/// Decodes M57 character and sprite palettes from the `0x320`-byte PROM region.
fn decode_palette(proms: &[u8]) -> M57Palette {
    let get = |idx: usize| -> u8 { proms.get(idx).copied().unwrap_or(0) };

    let mut chars = [[0u8, 0, 0, 0xFF]; 256];
    for (i, slot) in chars.iter_mut().enumerate() {
        let lo = get(i);
        let hi = get(256 + i);
        let r = 0x47 * ((hi >> 2) & 1) + 0x97 * ((hi >> 3) & 1);
        let g = 0x21 * ((lo >> 3) & 1) + 0x47 * (hi & 1) + 0x97 * ((hi >> 1) & 1);
        let b = 0x21 * (lo & 1) + 0x47 * ((lo >> 1) & 1) + 0x97 * ((lo >> 2) & 1);
        *slot = [r, g, b, 0xFF];
    }

    let mut sprite_colors = [[0u8, 0, 0, 0xFF]; 16];
    for (i, slot) in sprite_colors.iter_mut().enumerate() {
        let p = get(0x200 + i);
        let r = 0x47 * ((p >> 6) & 1) + 0x97 * ((p >> 7) & 1);
        let g = 0x21 * ((p >> 3) & 1) + 0x47 * ((p >> 4) & 1) + 0x97 * ((p >> 5) & 1);
        let b = 0x21 * (p & 1) + 0x47 * ((p >> 1) & 1) + 0x97 * ((p >> 2) & 1);
        *slot = [r, g, b, 0xFF];
    }

    let mut sprite_lut = [0u8; 256];
    for (i, slot) in sprite_lut.iter_mut().enumerate() {
        *slot = (!get(0x220 + i)) & 0x0F;
    }

    M57Palette { chars, sprite_colors, sprite_lut }
}

/// Decodes 8x8 3bpp planar background tiles (`gfx_8x8x3_planar`).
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

/// Decodes 4 banks of 64 16x32 3bpp planar sprites matching MAME `m57` `spritelayout`.
///
/// Plane order is `{ RGN_FRAC(0,3), RGN_FRAC(1,3), RGN_FRAC(2,3) }` (`plane 0` = MSB).
fn decode_sprites(rom: &[u8]) -> Vec<[u8; 512]> {
    let plane_sz = rom.len() / 3;
    let mut sprites = vec![[0u8; 512]; 4 * 64];
    for bank in 0..4usize {
        let bank_base = bank * 0x1000;
        for s in 0..64usize {
            let sprite_base = bank_base + s * 32;
            let dst = &mut sprites[bank * 64 + s];
            for y in 0..32usize {
                let y_off = if y < 16 { y } else { 0x0800 + (y - 16) };
                for x in 0..16usize {
                    let x_off = if x < 8 { 0 } else { 16 };
                    let off = sprite_base + y_off + x_off;
                    if off >= plane_sz {
                        continue;
                    }
                    let bit = 7 - (x & 7);
                    let p2 = (rom[off] >> bit) & 1;
                    let p1 = (rom[plane_sz + off] >> bit) & 1;
                    let p0 = (rom[plane_sz * 2 + off] >> bit) & 1;
                    dst[y * 16 + x] = (p2 << 2) | (p1 << 1) | p0;
                }
            }
        }
    }
    sprites
}

/// Temporary Z80 bus view during M57 frame execution.
struct M57Bus<'a> {
    rom: &'a [u8],
    vram: &'a mut [u8; 0x0800],
    scrollram: &'a mut [u8; 0x0200],
    spriteram: &'a mut [u8; 0x00E0],
    work_ram: &'a mut [u8; 0x0800],
    flipscreen_reg: &'a mut u8,
    irq_pending: &'a mut bool,
    audio: &'a mut IremAudio,
    audio_synced_at: &'a mut u64,
    main_clock_hz: u64,
    render_audio: bool,
    in0: u8,
    in1: u8,
    in2: u8,
    dsw1: u8,
    dsw2: u8,
}

impl Z80Bus for M57Bus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x7FFF => self.rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0x8000..=0x87FF => self.vram[usize::from(address - 0x8000)],
            0x9000..=0x91FF => self.scrollram[usize::from(address - 0x9000)],
            0xD000 => self.in0,
            0xD001 => self.in1,
            0xD002 => self.in2,
            0xD003 => self.dsw1,
            0xD004 => self.dsw2,
            0xE000..=0xE7FF => self.work_ram[usize::from(address - 0xE000)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, at: u64) {
        match address {
            0x8000..=0x87FF => self.vram[usize::from(address - 0x8000)] = value,
            0x9000..=0x91FF => self.scrollram[usize::from(address - 0x9000)] = value,
            0xC820..=0xC8FF => self.spriteram[usize::from(address - 0xC820)] = value,
            0xD000 => {
                if at > *self.audio_synced_at {
                    let delta = at - *self.audio_synced_at;
                    self.audio.step_for_main_cycles(delta, self.main_clock_hz, self.render_audio);
                    *self.audio_synced_at = at;
                }
                self.audio.write_cmd(value);
            }
            0xD001 => *self.flipscreen_reg = value,
            0xE000..=0xE7FF => self.work_ram[usize::from(address - 0xE000)] = value,
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        *self.irq_pending
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if *self.irq_pending { at } else { u64::MAX }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        *self.irq_pending = false;
        0xFF
    }
}

/// Irem M57 (Tropical Angel / New Tropical Angel) arcade board driver.
pub struct M57Driver {
    desc: &'static RomSetDesc,
    rom: Vec<u8>,
    tiles: Vec<[u8; 64]>,
    sprites: Vec<[u8; 512]>,
    palette: M57Palette,
    cpu: Z80Cpu,
    vram: [u8; 0x0800],
    scrollram: [u8; 0x0200],
    spriteram: [u8; 0x00E0],
    work_ram: [u8; 0x0800],
    flipscreen_reg: u8,
    last_dsw2: u8,
    irq_pending: bool,
    audio: IremAudio,
    fb: Framebuffer,
    config: DriverConfig,
}

impl M57Driver {
    /// Creates a new Irem M57 driver from a loaded ROM set.
    ///
    /// # Errors
    /// Returns an error if any required ROM region (`maincpu`, `soundcpu`, `tiles`, `sprites`,
    /// `proms`) is missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let sound_rom = rom_set.require_region("soundcpu")?.to_vec();
        let tiles_rom = rom_set.require_region("tiles")?;
        let sprites_rom = rom_set.require_region("sprites")?;
        let proms = rom_set.require_region("proms")?;

        let tiles = decode_tiles(tiles_rom);
        let sprites = decode_sprites(sprites_rom);
        let palette = decode_palette(proms);
        let audio = IremAudio::new(IremAudioVariant::M52Small, sound_rom);

        Ok(Self {
            desc: rom_set.desc,
            rom: main_rom,
            tiles,
            sprites,
            palette,
            cpu: crate::z80::power_on(),
            vram: [0; 0x0800],
            scrollram: [0; 0x0200],
            spriteram: [0; 0x00E0],
            work_ram: [0; 0x0800],
            flipscreen_reg: 0,
            last_dsw2: 0xFD,
            irq_pending: false,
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

        let mut in0 = 0xFFu8;
        if p1.has(ArcadePad::START) {
            in0 &= !0x01;
        }
        if p2.has(ArcadePad::START) {
            in0 &= !0x02;
        }
        if p1.has(ArcadePad::SERVICE) {
            in0 &= !0x04;
        }
        if p1.has(ArcadePad::COIN) {
            in0 &= !0x08;
        }

        let mut in1 = 0xFFu8;
        if p1.has(ArcadePad::RIGHT) {
            in1 &= !0x01;
        }
        if p1.has(ArcadePad::LEFT) {
            in1 &= !0x02;
        }
        if p1.has(ArcadePad::BTN2) {
            in1 &= !0x20;
        }
        if p1.has(ArcadePad::BTN1) {
            in1 &= !0x80;
        }

        let mut in2 = 0xFFu8;
        if p2.has(ArcadePad::RIGHT) {
            in2 &= !0x01;
        }
        if p2.has(ArcadePad::LEFT) {
            in2 &= !0x02;
        }
        if p2.has(ArcadePad::COIN) {
            in2 &= !0x10;
        }
        if p2.has(ArcadePad::BTN2) {
            in2 &= !0x20;
        }
        if p2.has(ArcadePad::BTN1) {
            in2 &= !0x80;
        }

        // DSW1 default: Time 180/160/140/120 (0x03), Crash Loss 5 (0x04),
        // Background Sound Boat Motor (0x08), Coinage 1C/1C (0xF0) = 0xFF.
        let mut dsw1 = if dip_a != 0 { dip_a } else { 0xFF };
        match self.config.difficulty {
            Difficulty::Easiest => dsw1 = (dsw1 & !0x07) | 0x07,
            Difficulty::Easy | Difficulty::Normal => dsw1 = (dsw1 & !0x07) | 0x06,
            Difficulty::Hard => dsw1 = (dsw1 & !0x07) | 0x01,
            Difficulty::Hardest => dsw1 &= !0x07,
            Difficulty::Default => {}
        }
        if self.config.free_play {
            dsw1 &= !0xF0;
        }

        // DSW2 default: flip off (0x01), upright (0x00), coin mode 1 (0x04),
        // analog accel off (0x08), stop/invuln/test off = 0xFD.
        let mut dsw2 = if dip_b != 0 { dip_b } else { 0xFD };
        if input.service_active || p1.has(ArcadePad::TEST) {
            dsw2 &= !0x80;
        }

        (in0, in1, in2, dsw1, dsw2)
    }

    #[inline]
    fn effective_flip(&self) -> bool {
        ((self.flipscreen_reg & 1) ^ ((!self.last_dsw2) & 1)) != 0
    }

    fn render_video(&mut self) {
        let flip = self.effective_flip();
        let rgba = self.fb.rgba_mut();
        let w = SCREEN_W as usize;
        let h = SCREEN_H as usize;
        let tile_count = self.tiles.len();
        let mid_scroll = usize::from(self.scrollram[0x40]);

        // 1. Background 32x32 tilemap (visible screen rect x = 8..248, y = 8..248).
        //    Scanlines 64..128 scroll horizontally by scrollram[0x40]; other rows use 0.
        for fb_y in 0..h {
            let screen_y = fb_y + 8;
            let uy = if flip { 255 - screen_y } else { screen_y };
            let row_scroll = if (64..128).contains(&uy) { mid_scroll } else { 0 };
            let tile_row = uy >> 3;
            let py_in_tile = uy & 7;
            let row_base = fb_y * w * 4;

            for fb_x in 0..w {
                let screen_x = fb_x + 8;
                let ux = if flip { 255 - screen_x } else { screen_x };
                let map_x = (ux + row_scroll) & 0xFF;
                let tile_col = map_x >> 3;
                let px_in_tile = map_x & 7;

                let tile_idx = tile_row * 32 + tile_col;
                let attr = self.vram[tile_idx * 2];
                let code = (usize::from(self.vram[tile_idx * 2 + 1])
                    | (usize::from(attr & 0xC0) << 2))
                    % tile_count;
                let color = usize::from(attr & 0x0F);
                // TILE_FLIPXY(attr >> 4): bit 5 flips X, bit 4 flips Y (`m57.cpp`).
                let tx = if (attr & 0x20) != 0 { 7 - px_in_tile } else { px_in_tile };
                let ty = if (attr & 0x10) != 0 { 7 - py_in_tile } else { py_in_tile };
                let pen = usize::from(self.tiles[code][ty * 8 + tx]);
                let px = self.palette.chars[color * 8 + pen];
                let off = row_base + fb_x * 4;
                rgba[off..off + 4].copy_from_slice(&px);
            }
        }

        // 2. Sea/water clamped horizontal row shift for MAME screen rows 128..=247.
        let mut row_tmp = [[0u8; 4]; SCREEN_W as usize];
        for screen_y in 128..=247usize {
            let fb_y = screen_y - 8;
            let scrolly = i32::from(i16::from_le_bytes([
                self.scrollram[screen_y],
                self.scrollram[screen_y + 0x100],
            ]));
            if scrolly == 0 {
                continue;
            }
            let row_base = fb_y * w * 4;
            for (fb_x, dst) in row_tmp.iter_mut().enumerate() {
                let src_x = ((fb_x as i32) + scrolly).clamp(0, (w as i32) - 1) as usize;
                let src_off = row_base + src_x * 4;
                dst.copy_from_slice(&rgba[src_off..src_off + 4]);
            }
            for (fb_x, px) in row_tmp.iter().enumerate() {
                let dst_off = row_base + fb_x * 4;
                rgba[dst_off..dst_off + 4].copy_from_slice(px);
            }
        }

        // 3. 56 16x32 sprites across 4 banks (back-to-front from 0xDC down to 0).
        for idx in (0..56usize).rev() {
            let offs = idx * 4;
            let attributes = self.spriteram[offs + 1];
            let mut sx = i32::from(self.spriteram[offs + 3]);
            let mut sy = ((224 - i32::from(self.spriteram[offs]) - 32) & 0xFF) + 32;
            let code = self.spriteram[offs + 2];
            let color = usize::from(attributes & 0x1F);
            let mut flipy = (attributes & 0x80) != 0;
            let mut flipx = (attributes & 0x40) != 0;
            let tile_number = usize::from(code & 0x3F);

            let mut bank = 0usize;
            if (code & 0x80) != 0 {
                bank += 1;
            }
            if (attributes & 0x20) != 0 {
                bank += 2;
            }

            if flip {
                sx = 240 - sx;
                sy = 224 - sy;
                flipx = !flipx;
                flipy = !flipy;
            }

            let sprite = &self.sprites[bank * 64 + tile_number];
            let lut_base = color * 8;

            for py in 0..32usize {
                let screen_y = sy + py as i32;
                if !(8..248).contains(&screen_y) {
                    continue;
                }
                let src_y = if flipy { 31 - py } else { py };
                let row_base = ((screen_y - 8) as usize) * w * 4;
                for px_i in 0..16usize {
                    let screen_x = sx + px_i as i32;
                    if !(8..248).contains(&screen_x) {
                        continue;
                    }
                    let src_x = if flipx { 15 - px_i } else { px_i };
                    let pen = usize::from(sprite[src_y * 16 + src_x]);
                    let pal_entry = usize::from(self.palette.sprite_lut[lut_base + pen]);
                    if pal_entry == 15 {
                        continue;
                    }
                    let px = self.palette.sprite_colors[pal_entry];
                    let off = row_base + ((screen_x - 8) as usize) * 4;
                    rgba[off..off + 4].copy_from_slice(&px);
                }
            }
        }
    }
}

/// Registry constructor for [`M57Driver`].
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(M57Driver::new(rom_set, config)?))
}

impl ArcadeDriver for M57Driver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Irem M57 (Z80 @ 3.072 MHz, M52 Sound-C, 240x240 Horizontal)".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let (in0, in1, in2, dsw1, dsw2) = self.build_inputs(input);
        self.last_dsw2 = dsw2;

        let speed = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        let main_clock_hz = (MAIN_CPU_HZ * speed) / 100;
        let frame_cycles = (CYCLES_PER_FRAME * speed) / 100;
        let (start, end) = crate::frame::bounds(self.cpu.cycles(), frame_cycles);

        self.audio.begin_frame();
        let mut audio_synced_at = self.cpu.cycles();
        // The frame starts as VBLANK starts, with the held `/INT` (`irq0_line_hold`).
        if start >= 0 {
            self.irq_pending = true;
        }

        {
            let mut bus = M57Bus {
                rom: &self.rom,
                vram: &mut self.vram,
                scrollram: &mut self.scrollram,
                spriteram: &mut self.spriteram,
                work_ram: &mut self.work_ram,
                flipscreen_reg: &mut self.flipscreen_reg,
                irq_pending: &mut self.irq_pending,
                audio: &mut self.audio,
                audio_synced_at: &mut audio_synced_at,
                main_clock_hz,
                render_audio,
                in0,
                in1,
                in2,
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
        self.scrollram.fill(0);
        self.spriteram.fill(0);
        self.work_ram.fill(0);
        self.flipscreen_reg = 0;
        self.last_dsw2 = 0xFD;
        self.irq_pending = false;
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
        io.section(*b"IM57", 1, |io, _| {
            self.cpu.state(io);
            self.vram.state(io);
            self.scrollram.state(io);
            self.spriteram.state(io);
            self.work_ram.state(io);
            self.flipscreen_reg.state(io);
            self.last_dsw2.state(io);
            self.irq_pending.state(io);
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
    fn m57_palette_inversion_and_sprite_plane_order() {
        let mut proms = vec![0u8; 0x0320];
        proms[0x220] = 0x00; // Inverted -> 15 (transparent)
        proms[0x221] = 0x0F; // Inverted -> 0 (opaque)
        let pal = decode_palette(&proms);
        assert_eq!(pal.sprite_lut[0], 15);
        assert_eq!(pal.sprite_lut[1], 0);

        // Plane 0 (offset 0) is MSB (bit 2) in M57 sprite layout.
        let mut spr_rom = vec![0u8; 0xC000];
        spr_rom[0x0000] = 0x80; // bank 0, sprite 0, (0,0) -> pen bit 2 = 4
        spr_rom[0x4800] = 0x80; // plane 1, bank 0, sprite 0, (0,16) -> pen bit 1 = 2
        let sprites = decode_sprites(&spr_rom);
        assert_eq!(sprites[0][0], 4);
        assert_eq!(sprites[0][16 * 16], 2);
    }

    #[test]
    fn m57_synthetic_step_and_savestate_roundtrip() {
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
                    size: 0x2000,
                    crc32: 0,
                    offset: 0x6000,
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
                total_size: 0xC000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "spr.bin",
                    size: 0xC000,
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
            shortname: "troangel",
            parent: None,
            bios: None,
            description: "Synthetic Tropical Angel",
            year: "1983",
            manufacturer: "Irem",
            driver_id: DRIVER_ID,
            screen: ScreenSpec {
                width: SCREEN_W,
                height: SCREEN_H,
                refresh_hz: REFRESH_HZ,
                orientation: Orientation::Horizontal,
            },
            players: 2,
            buttons: 2,
            uses_pointer: false,
            uses_analog: false,
            regions: REGIONS,
        };

        let mut main = vec![0u8; 0x2000];
        // Set sea row scroll at y=128 (0x9080) to +4, write sound command, loop.
        main[..12].copy_from_slice(&[
            0x3E, 0x04, 0x32, 0x80, 0x90, // LD A, 0x04; LD (0x9080), A
            0x3E, 0x03, 0x32, 0x00, 0xD0, // LD A, 0x03; LD (0xD000), A
            0x18, 0xFE, // JR -2
        ]);
        let mut snd = vec![0u8; 0x2000];
        snd[0x0000] = 0x20;
        snd[0x0001] = 0xFE;
        snd[0x1FFE] = 0x60;
        snd[0x1FFF] = 0x00;

        let zip = build_stored_zip(&[
            ("main.bin", &main),
            ("snd.bin", &snd),
            ("tiles.bin", &vec![0u8; 0x6000]),
            ("spr.bin", &vec![0u8; 0xC000]),
            ("proms.bin", &vec![0xFFu8; 0x0320]),
        ]);
        let loaded = load_rom_set(&DESC, &zip, &EmptyRomSource).expect("load m57 synth");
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
