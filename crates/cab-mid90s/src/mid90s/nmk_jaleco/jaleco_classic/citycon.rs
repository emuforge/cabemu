//! Jaleco City Connection (`citycon`, `citycona`, `cruisin`, 1985) arcade board driver.
//!
//! Hardware overview (derived from audited MAME `mame0289` `src/mame/jaleco/citycon.cpp`,
//! BSD-3-Clause, copyright Mirko Buffoni):
//! - Main CPU: Motorola MC6809 / HD68B09P @ 2.000 MHz E-clock (`8 MHz / 4`), VBlank IRQ
//!   (`ASSERT_LINE`, acknowledged by reading `$3007`).
//! - Sound CPU: Motorola MC6809E @ 625 kHz E-clock (`20 MHz / 32`), VBlank IRQ (`HOLD_LINE`),
//!   AY-3-8910 @ 1.250 MHz (`$4000..=$4002`), YM2203 @ 1.250 MHz (`$6000..=$6001`) with
//!   Port A/B wired to the two 8-bit sound latches (`$3001`/`$3002`).
//! - Video: 240x224 visible (`8..248`, `16..240` of 320x262 @ 59.637405 Hz), 128x32 ROM-mapped
//!   BG tilemap (12 selectable stage images, `scroll >> 1`), 128x32 RAM FG/text tilemap with
//!   split scroll (rows `0..6` fixed, rows `6..32` scrolled) and per-scanline color lookup via
//!   `$2000..=$20FF`, 64 8x16 4bpp sprites (`$2800..=$28FF`), and 640-entry big-endian `RGBx_444`
//!   palette RAM (`$3800..=$3CFF`).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{DOUBLE, route, ssg};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer, Palette};
use forge_m6809::{Bus as Bus6809, Cpu as Cpu6809};
use forge_state::{StateIo, Stateful};

use super::common::{
    AyRunner, DecodedGfx, GfxLayout, Ym2203Runner, frame_audio_samples, pal4bit,
    read_pad_with_stick, scale_cycles,
};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Driver family identifier registered in `cab-drivers`.
pub const DRIVER_ID: &str = "citycon";

const SCREEN_W: u32 = 240;
const SCREEN_H: u32 = 224;
const VIS_X0: i32 = 8;
const VIS_Y0: i32 = 16;
const REFRESH_HZ: f64 = 59.637405;
const MAIN_E_CLOCK_HZ: u64 = 2_000_000; // 8 MHz / 4 (MC6809 internal /4)
const AUDIO_E_CLOCK_HZ: u64 = 625_000; // 20 MHz / 32 (MC6809E external E-clock)
const SOUND_CHIP_CLOCK_HZ: u64 = 1_250_000; // 20 MHz / 16
const MAIN_CYCLES_PER_FRAME: u64 = 33_536; // round(2_000_000 / 59.637405)
const AUDIO_CYCLES_PER_FRAME: u64 = 10_480; // round(625_000 / 59.637405)
const SLICES_PER_FRAME: usize = 32;
const BG_IMAGE_COUNT: usize = 12;

/// Registry constructor for the City Connection arcade board driver.
///
/// # Errors
/// Returns an error if required ROM regions are missing from `rom_set`.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(CityconBoard::new(rom_set, config)?))
}

#[inline]
const fn tilemap_scan(col: usize, row: usize) -> usize {
    (col & 0x1F) + ((row & 0x1F) << 5) + ((col & 0x60) << 5)
}

fn decode_chars(rom: &[u8]) -> DecodedGfx {
    // Original 2bpp char ROM occupies 0x0000..0x1000: left 4 pixels in 0x0000..0x07FF,
    // right 4 pixels in 0x0800..0x0FFF. Per-scanline color indexing (MAME's init_citycon
    // 5bpp expansion) is applied directly when rendering FG pixels using `linecolor[row*8+ty]`.
    let half_bits = 0x800 * 8;
    let planes = [4, 0];
    let x_off = [0, 1, 2, 3, half_bits, half_bits + 1, half_bits + 2, half_bits + 3];
    const Y_OFF: [usize; 8] = [0, 8, 16, 24, 32, 40, 48, 56];
    let layout = GfxLayout {
        width: 8,
        height: 8,
        plane_offsets: &planes,
        x_offsets: &x_off,
        y_offsets: &Y_OFF,
        char_increment: 8 * 8,
    };
    let slice_len = rom.len().min(0x1000);
    DecodedGfx::decode_count(&rom[..slice_len], &layout, 256)
}

fn decode_sprite_bank(rom: &[u8], base_offset: usize) -> DecodedGfx {
    let slice = rom.get(base_offset..).unwrap_or(&[]);
    let plane2 = 0x2000 * 8;
    let right_half = 128 * 16 * 8;
    let planes = [4, 0, plane2 + 4, plane2];
    let x_off = [0, 1, 2, 3, right_half, right_half + 1, right_half + 2, right_half + 3];
    const Y_OFF: [usize; 16] = [0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120];
    let layout = GfxLayout {
        width: 8,
        height: 16,
        plane_offsets: &planes,
        x_offsets: &x_off,
        y_offsets: &Y_OFF,
        char_increment: 16 * 8,
    };
    DecodedGfx::decode_count(slice, &layout, 128)
}

fn decode_bg_bank(rom: &[u8], bank: usize) -> DecodedGfx {
    let base_offset = bank * 0x1000;
    let slice = rom.get(base_offset..).unwrap_or(&[]);
    let plane2 = 0xC000 * 8;
    let right_half = 256 * 8 * 8;
    let planes = [4, 0, plane2 + 4, plane2];
    let x_off = [0, 1, 2, 3, right_half, right_half + 1, right_half + 2, right_half + 3];
    const Y_OFF: [usize; 8] = [0, 8, 16, 24, 32, 40, 48, 56];
    let layout = GfxLayout {
        width: 8,
        height: 8,
        plane_offsets: &planes,
        x_offsets: &x_off,
        y_offsets: &Y_OFF,
        char_increment: 8 * 8,
    };
    DecodedGfx::decode_count(slice, &layout, 256)
}

#[inline]
fn update_palette_entry(palette: &mut Palette, palette_ram: &[u8; 0x500], idx: usize) {
    let hi = palette_ram[idx * 2];
    let lo = palette_ram[idx * 2 + 1];
    palette.set_rgb(idx, pal4bit(hi >> 4), pal4bit(hi & 0x0F), pal4bit(lo >> 4));
}

struct MainBus<'a> {
    rom: &'a [u8],
    work_ram: &'a mut [u8; 0x1000],
    videoram: &'a mut [u8; 0x1000],
    linecolor: &'a mut [u8; 0x100],
    spriteram: &'a mut [u8; 0x100],
    palette_ram: &'a mut [u8; 0x500],
    palette: &'a mut Palette,
    scroll: &'a mut [u8; 2],
    bg_image: &'a mut u8,
    flip_screen: &'a mut bool,
    soundlatch: &'a mut u8,
    soundlatch2: &'a mut u8,
    ym: &'a mut Ym2203Runner,
    irq_pending: &'a mut bool,
    in_p1: u8,
    in_p2: u8,
    dsw1: u8,
    dsw2: u8,
}

impl Bus6809 for MainBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x0FFF => self.work_ram[usize::from(addr)],
            0x1000..=0x1FFF => self.videoram[usize::from(addr - 0x1000)],
            0x2000..=0x27FF => self.linecolor[usize::from(addr & 0x00FF)],
            0x2800..=0x2FFF => self.spriteram[usize::from(addr & 0x00FF)],
            0x3000 => {
                if *self.flip_screen {
                    self.in_p2
                } else {
                    self.in_p1
                }
            }
            0x3001 => self.dsw1,
            0x3002 => self.dsw2,
            0x3007 => {
                *self.irq_pending = false;
                0x00
            }
            0x3800..=0x3CFF => self.palette_ram[usize::from(addr - 0x3800)],
            0x4000..=0xFFFF => self.rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x0FFF => self.work_ram[usize::from(addr)] = val,
            0x1000..=0x1FFF => self.videoram[usize::from(addr - 0x1000)] = val,
            0x2000..=0x27FF => self.linecolor[usize::from(addr & 0x00FF)] = val,
            0x2800..=0x2FFF => self.spriteram[usize::from(addr & 0x00FF)] = val,
            0x3000 => {
                *self.bg_image = val >> 4;
                *self.flip_screen = (val & 0x01) != 0;
            }
            0x3001 => {
                *self.soundlatch = val;
                self.ym.chip.set_port_a(val);
            }
            0x3002 => {
                *self.soundlatch2 = val;
                self.ym.chip.set_port_b(val);
            }
            0x3004..=0x3005 => self.scroll[usize::from(addr - 0x3004)] = val,
            0x3800..=0x3CFF => {
                let off = usize::from(addr - 0x3800);
                self.palette_ram[off] = val;
                update_palette_entry(self.palette, self.palette_ram, off >> 1);
            }
            _ => {}
        }
    }
}

struct SoundBus<'a> {
    rom: &'a [u8],
    ram: &'a mut [u8; 0x1000],
    ay: &'a mut AyRunner,
    ym: &'a mut Ym2203Runner,
    irq_pending: &'a mut bool,
}

impl Bus6809 for SoundBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        if addr == 0xFFF8 || addr == 0xFFF9 {
            *self.irq_pending = false;
        }
        match addr {
            0x0000..=0x0FFF => self.ram[usize::from(addr)],
            0x4002 => self.ay.read_data(),
            0x6000..=0x6001 => self.ym.chip.read_port((addr & 1) as u8),
            0x8000..=0xFFFF => self.rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x0FFF => self.ram[usize::from(addr)] = val,
            0x4000 => self.ay.write_addr(val),
            0x4001 => self.ay.write_data(val),
            0x6000..=0x6001 => self.ym.chip.write_port((addr & 1) as u8, val),
            _ => {}
        }
    }
}

/// Emulated Jaleco City Connection arcade board.
pub struct CityconBoard {
    desc: &'static RomSetDesc,
    config: DriverConfig,

    // Immutable ROM and decoded graphics data.
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    bgtiles2: Vec<u8>,
    chars: DecodedGfx,
    sprites: [DecodedGfx; 2],
    bg_banks: Vec<DecodedGfx>,

    // Main MC6809 state and memory.
    main_cpu: Cpu6809,
    work_ram: [u8; 0x1000],
    videoram: [u8; 0x1000],
    linecolor: [u8; 0x100],
    spriteram: [u8; 0x100],
    palette_ram: [u8; 0x500],
    palette: Palette,
    scroll: [u8; 2],
    bg_image: u8,
    flip_screen: bool,
    main_irq_pending: bool,
    main_cycle_carry: u32,
    coin_impulse_frames: u8,
    prev_coin: bool,
    prev_service: bool,

    // Audio MC6809E state, sound latches, AY-3-8910, and YM2203.
    audio_cpu: Cpu6809,
    audio_ram: [u8; 0x1000],
    soundlatch: u8,
    soundlatch2: u8,
    audio_irq_pending: bool,
    audio_cycle_carry: u32,
    ay: AyRunner,
    ym: Ym2203Runner,

    // Audio and video output buffers.
    audio_frac: u64,
    mixer: AudioMixer,
    fb: Framebuffer,
}

impl CityconBoard {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let audio_rom = rom_set.require_region("audiocpu")?.to_vec();
        let chars_rom = rom_set.require_region("chars")?;
        let sprites_rom = rom_set.require_region("sprites")?;
        let bgtiles1 = rom_set.require_region("bgtiles1")?;
        let bgtiles2 = rom_set.require_region("bgtiles2")?.to_vec();

        let chars = decode_chars(chars_rom);
        let sprites =
            [decode_sprite_bank(sprites_rom, 0x0000), decode_sprite_bank(sprites_rom, 0x1000)];
        let bg_banks = (0..BG_IMAGE_COUNT).map(|bank| decode_bg_bank(bgtiles1, bank)).collect();

        let mut board = Self {
            desc: rom_set.desc,
            config: *config,
            main_rom,
            audio_rom,
            bgtiles2,
            chars,
            sprites,
            bg_banks,
            main_cpu: Cpu6809::new(),
            work_ram: [0; 0x1000],
            videoram: [0; 0x1000],
            linecolor: [0; 0x100],
            spriteram: [0; 0x100],
            palette_ram: [0; 0x500],
            palette: Palette::new(640),
            scroll: [0; 2],
            bg_image: 0,
            flip_screen: false,
            main_irq_pending: false,
            main_cycle_carry: 0,
            coin_impulse_frames: 0,
            prev_coin: false,
            prev_service: false,
            audio_cpu: Cpu6809::new(),
            audio_ram: [0; 0x1000],
            soundlatch: 0,
            soundlatch2: 0,
            audio_irq_pending: false,
            audio_cycle_carry: 0,
            ay: AyRunner::ay38910(SOUND_CHIP_CLOCK_HZ),
            ym: Ym2203Runner::new(SOUND_CHIP_CLOCK_HZ, 0.20, 0.40),
            audio_frac: 0,
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            fb: Framebuffer::new(SCREEN_W, SCREEN_H),
        };
        board.reset();
        Ok(board)
    }

    fn read_ports(&mut self, input: &FrameInput) -> (u8, u8, u8, u8) {
        let p1 = read_pad_with_stick(input, 0);
        let p2 = read_pad_with_stick(input, 1);

        let mut in_p1 = 0xFFu8;
        if (p1 & ArcadePad::UP) != 0 {
            in_p1 &= !0x01;
        }
        if (p1 & ArcadePad::DOWN) != 0 {
            in_p1 &= !0x02;
        }
        if (p1 & ArcadePad::RIGHT) != 0 {
            in_p1 &= !0x04;
        }
        if (p1 & ArcadePad::LEFT) != 0 {
            in_p1 &= !0x08;
        }
        if (p1 & ArcadePad::BTN1) != 0 {
            in_p1 &= !0x10;
        }
        if (p1 & ArcadePad::BTN2) != 0 {
            in_p1 &= !0x20;
        }
        if (p1 & ArcadePad::START) != 0 {
            in_p1 &= !0x40;
        }
        if (p2 & ArcadePad::START) != 0 {
            in_p1 &= !0x80;
        }

        let mut in_p2 = 0xFFu8;
        if (p2 & ArcadePad::UP) != 0 {
            in_p2 &= !0x01;
        }
        if (p2 & ArcadePad::DOWN) != 0 {
            in_p2 &= !0x02;
        }
        if (p2 & ArcadePad::RIGHT) != 0 {
            in_p2 &= !0x04;
        }
        if (p2 & ArcadePad::LEFT) != 0 {
            in_p2 &= !0x08;
        }
        if (p2 & ArcadePad::BTN1) != 0 {
            in_p2 &= !0x10;
        }
        if (p2 & ArcadePad::BTN2) != 0 {
            in_p2 &= !0x20;
        }

        // City Connection requires the active-low coin line to stay low for 2 frames.
        let coin_now = ((p1 | p2) & ArcadePad::COIN) != 0;
        let service_now = input.service_active || ((p1 | p2) & ArcadePad::SERVICE) != 0;
        if (coin_now && !self.prev_coin) || (service_now && !self.prev_service) {
            self.coin_impulse_frames = 2;
        }
        self.prev_coin = coin_now;
        self.prev_service = service_now;

        // DSW1 default: 3 lives (0x00), demo sounds ON (0x00), upright (0x00), coin high (0x80).
        let mut dsw1 = if input.dip_a != 0 {
            input.dip_a | 0x80
        } else if self.config.dip_a != 0 {
            self.config.dip_a | 0x80
        } else {
            0x80
        };
        if self.coin_impulse_frames > 0 {
            self.coin_impulse_frames -= 1;
            dsw1 &= !0x80;
        }

        // DSW2 default: 1C/1C (0x00), Easy (0x00), bit 7 high (0x80).
        let mut dsw2 = if input.dip_b != 0 {
            input.dip_b
        } else if self.config.dip_b != 0 {
            self.config.dip_b
        } else {
            0x80
        };
        if input.dip_b == 0 && self.config.dip_b == 0 {
            if self.config.free_play {
                // Board has no hardware Free Play DIP; select most generous coinage (1C/4C).
                dsw2 = (dsw2 & !0x07) | 0x03;
            }
            match self.config.difficulty {
                Difficulty::Hard | Difficulty::Hardest => dsw2 |= 0x08,
                Difficulty::Easiest | Difficulty::Easy | Difficulty::Normal => dsw2 &= !0x08,
                Difficulty::Default => {}
            }
        }

        (in_p1, in_p2, dsw1, dsw2)
    }

    fn rebuild_palette(&mut self) {
        for idx in 0..640 {
            update_palette_entry(&mut self.palette, &self.palette_ram, idx);
        }
    }

    fn render_frame(&mut self) {
        let scroll = (usize::from(self.scroll[0]) << 8) | usize::from(self.scroll[1]);
        let bg_scrollx = scroll >> 1;
        let bg_idx = usize::from(self.bg_image);
        let flip = self.flip_screen;
        let width_u = SCREEN_W as usize;
        let height_u = SCREEN_H as usize;
        let rgba = self.fb.rgba_mut();

        // 1. Background tilemap (128x32 8x8 tiles, opaque, palette 256..511).
        if bg_idx < BG_IMAGE_COUNT {
            let bg_gfx = &self.bg_banks[bg_idx];
            let map_base = 0x1000 * bg_idx;
            let col_base = 0xC000 + 0x100 * bg_idx;
            for fy in 0..height_u {
                let sy = fy as i32 + VIS_Y0;
                let wy = if flip { 255 - sy } else { sy } as usize;
                let row = (wy >> 3) & 0x1F;
                let ty = wy & 7;
                let dst_row = fy * width_u;
                for fx in 0..width_u {
                    let sx = fx as i32 + VIS_X0;
                    let wx = (if flip { 255 - sx } else { sx } as usize + bg_scrollx) & 0x3FF;
                    let col = wx >> 3;
                    let tx = wx & 7;
                    let tile_index = tilemap_scan(col, row);
                    let code =
                        usize::from(self.bgtiles2.get(map_base + tile_index).copied().unwrap_or(0));
                    let color = usize::from(
                        self.bgtiles2.get(col_base + code).copied().unwrap_or(0) & 0x0F,
                    );
                    let px = usize::from(bg_gfx.pixel(code, tx, ty));
                    let c = self.palette.get(256 + color * 16 + px);
                    let off = (dst_row + fx) * 4;
                    rgba[off..off + 4].copy_from_slice(&c);
                }
            }
        } else {
            let black = self.palette.get(256);
            for px in rgba.as_chunks_mut::<4>().0 {
                *px = black;
            }
        }

        // 2. Foreground/text tilemap (128x32 8x8 tiles, transparent pen 0, per-scanline palette).
        for fy in 0..height_u {
            let sy = fy as i32 + VIS_Y0;
            let wy = if flip { 255 - sy } else { sy } as usize;
            let row = (wy >> 3) & 0x1F;
            let ty = wy & 7;
            let row_scroll = if row >= 6 { scroll } else { 0 };
            let line_col = usize::from(self.linecolor[wy & 0xFF]);
            let dst_row = fy * width_u;
            for fx in 0..width_u {
                let sx = fx as i32 + VIS_X0;
                let wx = (if flip { 255 - sx } else { sx } as usize + row_scroll) & 0x3FF;
                let col = wx >> 3;
                let tx = wx & 7;
                let tile_index = tilemap_scan(col, row);
                let code = usize::from(self.videoram[tile_index]);
                let px = usize::from(self.chars.pixel(code, tx, ty));
                if px == 0 {
                    continue;
                }
                let pal_idx = (512 + line_col * 4 + px).min(639);
                let c = self.palette.get(pal_idx);
                let off = (dst_row + fx) * 4;
                rgba[off..off + 4].copy_from_slice(&c);
            }
        }

        // 3. Sprites (64 entries, drawn back-to-front from 0xFC down to 0x00, 8x16 4bpp).
        for offs in (0..0x100).step_by(4).rev() {
            let mut sx = i32::from(self.spriteram[offs + 3]);
            let mut sy = 239 - i32::from(self.spriteram[offs]);
            let attr = self.spriteram[offs + 2];
            let mut flipx = (attr & 0x10) == 0;
            let flipy = flip;
            if flip {
                sx = 240 - sx;
                sy = 238 - sy;
                flipx = !flipx;
            }
            let code_byte = self.spriteram[offs + 1];
            let bank = usize::from((code_byte & 0x80) != 0);
            let code = usize::from(code_byte & 0x7F);
            let color = usize::from(attr & 0x0F);
            let gfx = &self.sprites[bank];
            let tile = gfx.tile(code);

            let dst_x = sx - VIS_X0;
            let dst_y = sy - VIS_Y0;
            for ty in 0..16i32 {
                let py = dst_y + ty;
                if py < 0 || py >= SCREEN_H as i32 {
                    continue;
                }
                let src_y = if flipy { 15 - ty } else { ty } as usize;
                let row_slice = &tile[src_y * 8..src_y * 8 + 8];
                let dst_row = (py as usize) * width_u;
                for tx in 0..8i32 {
                    let px_x = dst_x + tx;
                    if px_x < 0 || px_x >= SCREEN_W as i32 {
                        continue;
                    }
                    let src_x = if flipx { 7 - tx } else { tx } as usize;
                    let pen = usize::from(row_slice[src_x]);
                    if pen == 0 {
                        continue;
                    }
                    let c = self.palette.get(color * 16 + pen);
                    let off = (dst_row + px_x as usize) * 4;
                    rgba[off..off + 4].copy_from_slice(&c);
                }
            }
        }
    }
}

impl ArcadeDriver for CityconBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        format!(
            "Jaleco City Connection ({}): MC6809 @ 2.0 MHz + MC6809E @ 625 kHz, AY-3-8910 + YM2203 @ 1.25 MHz, 240x224 @ {:.2} Hz",
            self.desc.shortname, REFRESH_HZ
        )
    }

    fn reset(&mut self) {
        self.work_ram.fill(0);
        self.videoram.fill(0);
        self.linecolor.fill(0);
        self.spriteram.fill(0);
        self.palette_ram.fill(0);
        self.rebuild_palette();
        self.scroll = [0; 2];
        self.bg_image = 0;
        self.flip_screen = false;
        self.main_irq_pending = false;
        self.main_cycle_carry = 0;
        self.coin_impulse_frames = 0;
        self.prev_coin = false;
        self.prev_service = false;

        self.audio_ram.fill(0);
        self.soundlatch = 0;
        self.soundlatch2 = 0;
        self.audio_irq_pending = false;
        self.audio_cycle_carry = 0;
        self.ay.reset();
        self.ym.reset();
        self.ym.chip.set_port_a(0);
        self.ym.chip.set_port_b(0);

        self.audio_frac = 0;
        self.mixer.reset();
        self.fb.clear([0, 0, 0, 0xFF]);

        {
            let mut bus = MainBus {
                rom: &self.main_rom,
                work_ram: &mut self.work_ram,
                videoram: &mut self.videoram,
                linecolor: &mut self.linecolor,
                spriteram: &mut self.spriteram,
                palette_ram: &mut self.palette_ram,
                palette: &mut self.palette,
                scroll: &mut self.scroll,
                bg_image: &mut self.bg_image,
                flip_screen: &mut self.flip_screen,
                soundlatch: &mut self.soundlatch,
                soundlatch2: &mut self.soundlatch2,
                ym: &mut self.ym,
                irq_pending: &mut self.main_irq_pending,
                in_p1: 0xFF,
                in_p2: 0xFF,
                dsw1: 0x80,
                dsw2: 0x80,
            };
            self.main_cpu.reset(&mut bus);
            self.main_cpu.set_irq(false);
            self.main_cpu.set_firq(false);
            self.main_cpu.set_nmi(false);
        }

        {
            let mut bus = SoundBus {
                rom: &self.audio_rom,
                ram: &mut self.audio_ram,
                ay: &mut self.ay,
                ym: &mut self.ym,
                irq_pending: &mut self.audio_irq_pending,
            };
            self.audio_cpu.reset(&mut bus);
            self.audio_cpu.set_irq(false);
            self.audio_cpu.set_firq(false);
            self.audio_cpu.set_nmi(false);
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let (in_p1, in_p2, dsw1, dsw2) = self.read_ports(input);

        let out_frames = frame_audio_samples(DEFAULT_SAMPLE_RATE, REFRESH_HZ, &mut self.audio_frac);
        self.mixer.begin_frame(out_frames);
        self.ay.begin_frame();
        self.ym.begin_frame();

        let main_frame_cycles = scale_cycles(MAIN_CYCLES_PER_FRAME, self.config.cpu_speed_percent);
        let audio_frame_cycles = AUDIO_CYCLES_PER_FRAME;
        let mut prev_main = 0u64;
        let mut prev_audio = 0u64;

        for slice in 0..SLICES_PER_FRAME {
            // Assert VBlank IRQs at start of VBlank (~240/262).
            if slice == 29 {
                self.main_irq_pending = true;
                self.audio_irq_pending = true;
            }

            let target_main = (main_frame_cycles * (slice as u64 + 1)) / (SLICES_PER_FRAME as u64);
            let main_budget = (target_main - prev_main) as u32;
            prev_main = target_main;

            let mut spent = self.main_cycle_carry;
            while spent < main_budget {
                self.main_cpu.set_irq(self.main_irq_pending);
                let mut bus = MainBus {
                    rom: &self.main_rom,
                    work_ram: &mut self.work_ram,
                    videoram: &mut self.videoram,
                    linecolor: &mut self.linecolor,
                    spriteram: &mut self.spriteram,
                    palette_ram: &mut self.palette_ram,
                    palette: &mut self.palette,
                    scroll: &mut self.scroll,
                    bg_image: &mut self.bg_image,
                    flip_screen: &mut self.flip_screen,
                    soundlatch: &mut self.soundlatch,
                    soundlatch2: &mut self.soundlatch2,
                    ym: &mut self.ym,
                    irq_pending: &mut self.main_irq_pending,
                    in_p1,
                    in_p2,
                    dsw1,
                    dsw2,
                };
                spent = spent.saturating_add(self.main_cpu.step(&mut bus));
                self.main_cpu.set_irq(self.main_irq_pending);
            }
            self.main_cycle_carry = spent.saturating_sub(main_budget);

            let target_audio =
                (audio_frame_cycles * (slice as u64 + 1)) / (SLICES_PER_FRAME as u64);
            let audio_budget = (target_audio - prev_audio) as u32;
            prev_audio = target_audio;

            let mut a_spent = self.audio_cycle_carry;
            let mut a_ran = 0u64;
            while a_spent < audio_budget {
                self.audio_cpu.set_irq(self.audio_irq_pending);
                let mut bus = SoundBus {
                    rom: &self.audio_rom,
                    ram: &mut self.audio_ram,
                    ay: &mut self.ay,
                    ym: &mut self.ym,
                    irq_pending: &mut self.audio_irq_pending,
                };
                let cyc = self.audio_cpu.step(&mut bus);
                self.audio_cpu.set_irq(self.audio_irq_pending);
                a_spent = a_spent.saturating_add(cyc);
                a_ran += u64::from(cyc);
            }
            self.audio_cycle_carry = a_spent.saturating_sub(audio_budget);

            self.ay.step_cpu_cycles(
                a_ran,
                AUDIO_E_CLOCK_HZ,
                u64::from(DEFAULT_SAMPLE_RATE),
                render_audio,
            );
            self.ym.step_cpu_cycles(a_ran, AUDIO_E_CLOCK_HZ, render_audio);
        }

        let _ = MAIN_E_CLOCK_HZ;

        if render_audio {
            if !self.ay.buf.is_empty() {
                self.mixer.mix_resampled_mono(&self.ay.buf, route(0.40, ssg(10_000.0)));
            }
            if !self.ym.buf.is_empty() {
                self.mixer.mix_resampled_mono(&self.ym.buf, DOUBLE);
            }
        }
        let _ = self.mixer.finish_frame(false);

        if render_video {
            self.render_frame();
        }
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SCREEN_W, height: SCREEN_H, rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"CTCN", 1, |io, _| {
            self.main_cpu.state(io);
            self.work_ram.state(io);
            self.videoram.state(io);
            self.linecolor.state(io);
            self.spriteram.state(io);
            self.palette_ram.state(io);
            self.scroll.state(io);
            self.bg_image.state(io);
            self.flip_screen.state(io);
            self.main_irq_pending.state(io);
            self.main_cycle_carry.state(io);
            self.coin_impulse_frames.state(io);
            self.prev_coin.state(io);
            self.prev_service.state(io);

            self.audio_cpu.state(io);
            self.audio_ram.state(io);
            self.soundlatch.state(io);
            self.soundlatch2.state(io);
            self.audio_irq_pending.state(io);
            self.audio_cycle_carry.state(io);
            self.ay.state(io);
            self.ym.state(io);
            self.audio_frac.state(io);
            self.mixer.state(io);
        });
        if io.loading() {
            self.rebuild_palette();
            self.ym.chip.set_port_a(self.soundlatch);
            self.ym.chip.set_port_b(self.soundlatch2);
        }
    }
}
