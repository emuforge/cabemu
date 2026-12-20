//! Jaleco Formation Z / Aeroboto (`formatz`, `aeroboto`, 1984) arcade board driver.
//!
//! Hardware overview (derived from audited MAME `mame0289` `src/mame/jaleco/aeroboto.cpp`,
//! BSD-3-Clause, copyright Carlos A. Lozano and Uki):
//! - Main CPU: Motorola MC6809 @ 1.250 MHz E-clock (`10 MHz / 2 / 4`), VBlank IRQ
//!   (`ASSERT_LINE`, gated by protection write at `$01A2`, acknowledged by reading `$3800`),
//!   protection hooks at `$2973` and `$3004`.
//! - Sound CPU: Motorola MC6809 @ 625 kHz E-clock (`10 MHz / 4 / 4`), VBlank IRQ (`HOLD_LINE`),
//!   2x AY-3-8910 (`ay1` @ 1.250 MHz with Port A/B wired to sound latches `$3001`/`$3002`,
//!   `ay2` @ 625 kHz).
//! - Video: 248x224 visible (`0..248`, `16..240` of 256x256 @ 60 Hz), 256-entry RGB444 PROM
//!   palette, untangled ROM starfield with scroll and alternating tint columns, 32x64 split-screen
//!   2bpp tilemap (64-row horizontal scroll, vertical scroll on playfield `y >= 40`, fixed status
//!   strip on `y < 40`, transparency enabled for tile colors `>= 0x33`), and 64 8x16 3bpp sprites.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{route, ssg};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer, Palette};
use forge_m6809::{Bus as Bus6809, Cpu as Cpu6809};
use forge_state::{StateIo, Stateful};

use super::common::{
    AyRunner, DecodedGfx, GfxLayout, frame_audio_samples, pal4bit, read_pad_with_stick,
    scale_cycles,
};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Driver family identifier registered in `cab-drivers`.
pub const DRIVER_ID: &str = "aeroboto";

const SCREEN_W: u32 = 248;
const SCREEN_H: u32 = 224;
const VIS_X0: i32 = 0;
const VIS_Y0: i32 = 16;
const REFRESH_HZ: f64 = 60.0;
const MAIN_E_CLOCK_HZ: u64 = 1_250_000; // 10 MHz / 2 / 4
const AUDIO_E_CLOCK_HZ: u64 = 625_000; // 10 MHz / 4 / 4
const AY1_CLOCK_HZ: u64 = 1_250_000; // 10 MHz / 8
const AY2_CLOCK_HZ: u64 = 625_000; // 10 MHz / 16
const MAIN_CYCLES_PER_FRAME: u64 = 20_833; // round(1_250_000 / 60)
const AUDIO_CYCLES_PER_FRAME: u64 = 10_417; // round(625_000 / 60)
const SLICES_PER_FRAME: usize = 32;

/// Registry constructor for the Formation Z / Aeroboto arcade board driver.
///
/// # Errors
/// Returns an error if required ROM regions are missing from `rom_set`.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(AerobotoBoard::new(rom_set, config)?))
}

fn build_palette(proms: &[u8]) -> Palette {
    let mut pal = Palette::new(256);
    for i in 0..256 {
        let r = pal4bit(proms.get(i).copied().unwrap_or(0));
        let g = pal4bit(proms.get(0x100 + i).copied().unwrap_or(0));
        let b = pal4bit(proms.get(0x200 + i).copied().unwrap_or(0));
        pal.set_rgb(i, r, g, b);
    }
    pal
}

fn decode_tiles(rom: &[u8]) -> DecodedGfx {
    let half_bits = (rom.len() / 2) * 8;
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
    let count = (rom.len() / 2) / 8;
    DecodedGfx::decode_count(rom, &layout, count)
}

fn decode_sprites(rom: &[u8]) -> DecodedGfx {
    let third_bits = (rom.len() / 3) * 8;
    let planes = [third_bits * 2, third_bits, 0];
    const X_OFF: [usize; 8] = [0, 1, 2, 3, 4, 5, 6, 7];
    const Y_OFF: [usize; 16] = [0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120];
    let layout = GfxLayout {
        width: 8,
        height: 16,
        plane_offsets: &planes,
        x_offsets: &X_OFF,
        y_offsets: &Y_OFF,
        char_increment: 16 * 8,
    };
    let count = (rom.len() / 3) / 16;
    DecodedGfx::decode_count(rom, &layout, count)
}

fn untangle_stars(rom: &[u8]) -> Vec<u8> {
    // MAME STARS_LAYOUT == 1: reorder 8x8x1 tilemap into linear 256x256x1 bitmap.
    let len = rom.len();
    let mut out = vec![0xFFu8; len];
    for (i, &byte) in rom.iter().enumerate() {
        let dst = (i & !0xFF) + ((i << 5) & 0xE0) + ((i >> 3) & 0x1F);
        if dst < len {
            out[dst] = byte;
        }
    }
    out
}

struct MainBus<'a> {
    rom: &'a [u8],
    main_ram: &'a mut [u8; 0x800],
    tilecolor_buf: &'a mut [u8; 0x100],
    colors2: &'a mut [u8; 0x100],
    videoram: &'a mut [u8; 0x800],
    hscroll: &'a mut [u8; 0x40],
    tilecolor: &'a mut [u8; 0x100],
    spriteram: &'a mut [u8; 0x100],
    vscroll: &'a mut u8,
    starx: &'a mut u8,
    stary: &'a mut u8,
    bgcolor: &'a mut u8,
    charbank: &'a mut u8,
    starsoff: &'a mut u8,
    flip_screen: &'a mut bool,
    disable_irq: &'a mut u8,
    prot_count: &'a mut u32,
    soundlatch: &'a mut u8,
    soundlatch2: &'a mut u8,
    ay1: &'a mut AyRunner,
    irq_pending: &'a mut bool,
    in_p1: u8,
    in_p2: u8,
    dsw1: u8,
    dsw2: u8,
}

impl Bus6809 for MainBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x07FF => self.main_ram[usize::from(addr)],
            0x0800..=0x08FF => self.tilecolor_buf[usize::from(addr - 0x0800)],
            0x1000..=0x17FF => self.videoram[usize::from(addr - 0x1000)],
            0x1800..=0x183F => self.hscroll[usize::from(addr - 0x1800)],
            0x2000..=0x20FF => self.tilecolor[usize::from(addr - 0x2000)],
            0x2800..=0x28FF => self.spriteram[usize::from(addr - 0x2800)],
            0x2973 => {
                // Protection read clears main_ram[0x02BE].
                self.main_ram[0x02BE] = 0;
                0xFF
            }
            0x3000 => {
                if *self.flip_screen {
                    self.in_p2
                } else {
                    self.in_p1
                }
            }
            0x3001 => self.dsw1,
            0x3002 => self.dsw2,
            0x3004 => {
                const PROT_SEQ: [u8; 4] = [0xFF, 0x9F, 0x1B, 0x03];
                let idx = (*self.prot_count as usize) & 3;
                *self.prot_count = self.prot_count.wrapping_add(1);
                PROT_SEQ[idx]
            }
            0x3800 => {
                *self.irq_pending = false;
                0xFF
            }
            0x4000..=0xFFFF => self.rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x01A2 => {
                self.main_ram[0x01A2] = val;
                if val != 0 {
                    *self.disable_irq = 1;
                }
            }
            0x0000..=0x07FF => self.main_ram[usize::from(addr)] = val,
            0x0800..=0x08FF => self.tilecolor_buf[usize::from(addr - 0x0800)] = val,
            0x0900..=0x09FF => self.colors2[usize::from(addr - 0x0900)] = val,
            0x1000..=0x17FF => self.videoram[usize::from(addr - 0x1000)] = val,
            0x1800..=0x183F => self.hscroll[usize::from(addr - 0x1800)] = val,
            0x2000..=0x20FF => self.tilecolor[usize::from(addr - 0x2000)] = val,
            0x2800..=0x28FF => self.spriteram[usize::from(addr - 0x2800)] = val,
            0x3000 => {
                *self.flip_screen = (val & 0x01) != 0;
                *self.charbank = (val & 0x02) >> 1;
                *self.starsoff = val & 0x04;
            }
            0x3001 => {
                *self.soundlatch = val;
                self.ay1.chip.set_port_a(val);
            }
            0x3002 => {
                *self.soundlatch2 = val;
                self.ay1.chip.set_port_b(val);
            }
            0x3003 => *self.vscroll = val,
            0x3004 => *self.starx = val,
            0x3005 => *self.stary = val,
            0x3006 => *self.bgcolor = val,
            _ => {}
        }
    }
}

struct SoundBus<'a> {
    rom: &'a [u8],
    ram: &'a mut [u8; 0x1000],
    ay1: &'a mut AyRunner,
    ay2: &'a mut AyRunner,
    irq_pending: &'a mut bool,
}

impl Bus6809 for SoundBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        if addr == 0xFFF8 || addr == 0xFFF9 {
            *self.irq_pending = false;
        }
        match addr {
            0x0000..=0x0FFF => self.ram[usize::from(addr)],
            0x9002 => self.ay1.read_data(),
            0xA002 => self.ay2.read_data(),
            0xF000..=0xFFFF => self.rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x0FFF => self.ram[usize::from(addr)] = val,
            0x9000 => self.ay1.write_addr(val),
            0x9001 => self.ay1.write_data(val),
            0xA000 => self.ay2.write_addr(val),
            0xA001 => self.ay2.write_data(val),
            _ => {}
        }
    }
}

/// Emulated Jaleco Formation Z / Aeroboto arcade board.
pub struct AerobotoBoard {
    desc: &'static RomSetDesc,
    config: DriverConfig,

    // Immutable ROM, PROM palette, and decoded graphics data.
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    stars_rom: Vec<u8>,
    palette: Palette,
    tiles: DecodedGfx,
    sprites: DecodedGfx,

    // Main MC6809 state and memory.
    main_cpu: Cpu6809,
    main_ram: [u8; 0x800],
    tilecolor_buf: [u8; 0x100],
    colors2: [u8; 0x100],
    videoram: [u8; 0x800],
    hscroll: [u8; 0x40],
    tilecolor: [u8; 0x100],
    spriteram: [u8; 0x100],
    vscroll: u8,
    starx: u8,
    stary: u8,
    bgcolor: u8,
    charbank: u8,
    starsoff: u8,
    sx: u8,
    sy: u8,
    ox: u8,
    oy: u8,
    flip_screen: bool,
    disable_irq: u8,
    prot_count: u32,
    main_irq_pending: bool,
    main_cycle_carry: u32,
    coin_impulse_frames: u8,
    prev_coin: bool,
    prev_service: bool,

    // Audio MC6809 state, sound latches, and dual AY-3-8910 chips.
    audio_cpu: Cpu6809,
    audio_ram: [u8; 0x1000],
    soundlatch: u8,
    soundlatch2: u8,
    audio_irq_pending: bool,
    audio_cycle_carry: u32,
    ay1: AyRunner,
    ay2: AyRunner,

    // Audio and video output buffers.
    audio_frac: u64,
    mixer: AudioMixer,
    fb: Framebuffer,
}

impl AerobotoBoard {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let audio_rom = rom_set.require_region("audiocpu")?.to_vec();
        let tiles_rom = rom_set.require_region("tiles")?;
        let stars_raw = rom_set.require_region("starfield_data")?;
        let sprites_rom = rom_set.require_region("sprites")?;
        let proms = rom_set.require_region("proms")?;

        let palette = build_palette(proms);
        let tiles = decode_tiles(tiles_rom);
        let sprites = decode_sprites(sprites_rom);
        let stars_rom = untangle_stars(stars_raw);

        let mut board = Self {
            desc: rom_set.desc,
            config: *config,
            main_rom,
            audio_rom,
            stars_rom,
            palette,
            tiles,
            sprites,
            main_cpu: Cpu6809::new(),
            main_ram: [0; 0x800],
            tilecolor_buf: [0; 0x100],
            colors2: [0; 0x100],
            videoram: [0; 0x800],
            hscroll: [0; 0x40],
            tilecolor: [0; 0x100],
            spriteram: [0; 0x100],
            vscroll: 0,
            starx: 0,
            stary: 0,
            bgcolor: 0,
            charbank: 0,
            starsoff: 0,
            sx: 0,
            sy: 0,
            ox: 0,
            oy: 0,
            flip_screen: false,
            disable_irq: 0,
            prot_count: 0,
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
            ay1: AyRunner::ay38910(AY1_CLOCK_HZ),
            ay2: AyRunner::ay38910(AY2_CLOCK_HZ),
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
        if (p1 & ArcadePad::BTN2) != 0 {
            in_p1 &= !0x10;
        }
        if (p1 & ArcadePad::BTN1) != 0 {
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
        if (p2 & ArcadePad::BTN2) != 0 {
            in_p2 &= !0x10;
        }
        if (p2 & ArcadePad::BTN1) != 0 {
            in_p2 &= !0x20;
        }

        // Formation Z / Aeroboto requires the active-low coin line to stay low for 2 frames.
        let coin_now = ((p1 | p2) & ArcadePad::COIN) != 0;
        let service_now = input.service_active || ((p1 | p2) & ArcadePad::SERVICE) != 0;
        if (coin_now && !self.prev_coin) || (service_now && !self.prev_service) {
            self.coin_impulse_frames = 2;
        }
        self.prev_coin = coin_now;
        self.prev_service = service_now;

        // DSW1 default: 3 lives (0x00), 30000 bonus (0x0C), demo sounds ON (0x20),
        // upright (0x40), coin inactive high (0x80) -> 0xEC.
        let mut dsw1 = if input.dip_a != 0 {
            input.dip_a | 0x80
        } else if self.config.dip_a != 0 {
            self.config.dip_a | 0x80
        } else {
            0xEC
        };
        if self.coin_impulse_frames > 0 {
            self.coin_impulse_frames -= 1;
            dsw1 &= !0x80;
        }

        // DSW2 default: 1C/1C (0x00), Normal difficulty (0x08).
        let mut dsw2 = if input.dip_b != 0 {
            input.dip_b
        } else if self.config.dip_b != 0 {
            self.config.dip_b
        } else {
            0x08
        };
        if input.dip_b == 0 && self.config.dip_b == 0 {
            if self.config.free_play {
                // Board has no hardware Free Play DIP; select most generous coinage (1C/4C).
                dsw2 = (dsw2 & !0x07) | 0x06;
            }
            match self.config.difficulty {
                Difficulty::Easiest | Difficulty::Easy => dsw2 &= !0x18,
                Difficulty::Normal => dsw2 = (dsw2 & !0x18) | 0x08,
                Difficulty::Hard => dsw2 = (dsw2 & !0x18) | 0x10,
                Difficulty::Hardest => dsw2 |= 0x18,
                Difficulty::Default => {}
            }
        }

        (in_p1, in_p2, dsw1, dsw2)
    }

    fn update_starfield_scroll(&mut self) {
        if self.starsoff == 0 {
            self.sx = self.sx.wrapping_add(self.starx.wrapping_sub(self.ox));
            self.ox = self.starx;
            if self.vscroll != 0xFF {
                self.sy = self.sy.wrapping_add(self.stary.wrapping_sub(self.oy));
            }
            self.oy = self.stary;
        } else {
            self.sx = self.starx;
            self.ox = self.starx;
            self.sy = self.stary;
            self.oy = self.stary;
        }
    }

    fn draw_tilemap_band(&mut self, y_min: i32, y_max: i32, scrolly: usize) {
        let flip = self.flip_screen;
        let bank_off = usize::from(self.charbank) << 8;
        let width_u = SCREEN_W as usize;
        let rgba = self.fb.rgba_mut();

        let sy_start = y_min.max(VIS_Y0);
        let sy_end = y_max.min(VIS_Y0 + SCREEN_H as i32);

        for sy in sy_start..sy_end {
            let fy = (sy - VIS_Y0) as usize;
            let wy = (if flip { 255 - sy } else { sy } as usize + scrolly) & 0x1FF;
            let row = wy >> 3;
            let ty = wy & 7;
            let row_scrollx = usize::from(self.hscroll[row & 0x3F]);
            let dst_row = fy * width_u;

            for fx in 0..width_u {
                let sx = fx as i32 + VIS_X0;
                let wx = (if flip { 247 - sx } else { sx } as usize + row_scrollx) & 0xFF;
                let col = wx >> 3;
                let tx = wx & 7;

                let tile_index = (row & 0x3F) * 32 + col;
                let code = usize::from(self.videoram[tile_index]);
                let color_byte = self.tilecolor[code];
                let px = usize::from(self.tiles.pixel(code + bank_off, tx, ty));

                // Transparency only affects tiles with color >= 0x33; lower colors are opaque.
                if px == 0 && color_byte >= 0x33 {
                    continue;
                }
                let pal_idx = usize::from(color_byte & 0x3F) * 4 + px;
                let c = self.palette.get(pal_idx);
                let off = (dst_row + fx) * 4;
                rgba[off..off + 4].copy_from_slice(&c);
            }
        }
    }

    fn render_frame(&mut self) {
        let mut star_color = usize::from(self.bgcolor) << 2;
        let mut sky_color = usize::from(self.bgcolor) << 2;
        let width_u = SCREEN_W as usize;
        let height_u = SCREEN_H as usize;

        if self.starsoff == 0 {
            if star_color < 0xD0 {
                star_color = 0xD0;
                sky_color = 0;
            }
            star_color += 2;
            let sky_rgba = self.palette.get(sky_color & 0xFF);
            let rgba = self.fb.rgba_mut();
            for px in rgba.as_chunks_mut::<4>().0 {
                *px = sky_rgba;
            }

            let x_base = usize::from(self.sx);
            let y_base = usize::from(self.sy);
            let stars_len = self.stars_rom.len();
            if stars_len > 0 {
                for i in 0..width_u {
                    let src_offsx = (x_base + i) & 0xFF;
                    let col_mask = 1u8 << (src_offsx & 7);
                    let col_byte = src_offsx >> 3;
                    let pen = (star_color + (((i + 8) >> 4) & 1)) & 0xFF;
                    let star_rgba = self.palette.get(pen);
                    for fy in 0..height_u {
                        let j = fy + (VIS_Y0 as usize);
                        let row_off = ((((y_base + j) & 0xFF) << 5) + col_byte) % stars_len;
                        if (self.stars_rom[row_off] & col_mask) == 0 {
                            let off = (fy * width_u + i) * 4;
                            rgba[off..off + 4].copy_from_slice(&star_rgba);
                        }
                    }
                }
            }
        } else {
            let sky_rgba = self.palette.get(sky_color & 0xFF);
            let rgba = self.fb.rgba_mut();
            for px in rgba.as_chunks_mut::<4>().0 {
                *px = sky_rgba;
            }
        }

        // Playfield splitscreen (lines 40..256) with vertical scroll.
        self.draw_tilemap_band(40, 256, usize::from(self.vscroll));

        // Sprites (64 entries, drawn 0..64, 8x16 3bpp, transparent pen 0).
        let flip = self.flip_screen;
        let rgba = self.fb.rgba_mut();
        for offs in (0..0x100).step_by(4) {
            let mut x = i32::from(self.spriteram[offs + 3]);
            let mut y = 240 - i32::from(self.spriteram[offs]);
            if flip {
                x = 248 - x;
                y = 240 - y;
            }
            let draw_x = ((x + 8) & 0xFF) - 8 - VIS_X0;
            let draw_y = y - VIS_Y0;
            let code = usize::from(self.spriteram[offs + 1]);
            let color = usize::from(self.spriteram[offs + 2] & 0x07);
            let tile = self.sprites.tile(code);

            for ty in 0..16i32 {
                let py = draw_y + ty;
                if py < 0 || py >= SCREEN_H as i32 {
                    continue;
                }
                let src_y = if flip { 15 - ty } else { ty } as usize;
                let row_slice = &tile[src_y * 8..src_y * 8 + 8];
                let dst_row = (py as usize) * width_u;
                for tx in 0..8i32 {
                    let px_x = draw_x + tx;
                    if px_x < 0 || px_x >= SCREEN_W as i32 {
                        continue;
                    }
                    let src_x = if flip { 7 - tx } else { tx } as usize;
                    let pen = usize::from(row_slice[src_x]);
                    if pen == 0 {
                        continue;
                    }
                    let c = self.palette.get(color * 8 + pen);
                    let off = (dst_row + px_x as usize) * 4;
                    rgba[off..off + 4].copy_from_slice(&c);
                }
            }
        }

        // Status strip splitscreen (lines 0..40) with scrolly = 0, drawn over sprites.
        self.draw_tilemap_band(0, 40, 0);
    }
}

impl ArcadeDriver for AerobotoBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        format!(
            "Jaleco Formation Z / Aeroboto ({}): MC6809 @ 1.25 MHz + MC6809 @ 625 kHz, 2x AY-3-8910, 248x224 @ {:.0} Hz",
            self.desc.shortname, REFRESH_HZ
        )
    }

    fn reset(&mut self) {
        self.main_ram.fill(0);
        self.tilecolor_buf.fill(0);
        self.colors2.fill(0);
        self.videoram.fill(0);
        self.hscroll.fill(0);
        self.tilecolor.fill(0);
        self.spriteram.fill(0);
        self.vscroll = 0;
        self.starx = 0;
        self.stary = 0;
        self.bgcolor = 0;
        self.charbank = 0;
        self.starsoff = 0;
        self.sx = 0;
        self.sy = 0;
        self.ox = 0;
        self.oy = 0;
        self.flip_screen = false;
        self.disable_irq = 0;
        self.prot_count = 0;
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
        self.ay1.reset();
        self.ay2.reset();
        self.ay1.chip.set_port_a(0);
        self.ay1.chip.set_port_b(0);

        self.audio_frac = 0;
        self.mixer.reset();
        self.fb.clear([0, 0, 0, 0xFF]);

        {
            let mut bus = MainBus {
                rom: &self.main_rom,
                main_ram: &mut self.main_ram,
                tilecolor_buf: &mut self.tilecolor_buf,
                colors2: &mut self.colors2,
                videoram: &mut self.videoram,
                hscroll: &mut self.hscroll,
                tilecolor: &mut self.tilecolor,
                spriteram: &mut self.spriteram,
                vscroll: &mut self.vscroll,
                starx: &mut self.starx,
                stary: &mut self.stary,
                bgcolor: &mut self.bgcolor,
                charbank: &mut self.charbank,
                starsoff: &mut self.starsoff,
                flip_screen: &mut self.flip_screen,
                disable_irq: &mut self.disable_irq,
                prot_count: &mut self.prot_count,
                soundlatch: &mut self.soundlatch,
                soundlatch2: &mut self.soundlatch2,
                ay1: &mut self.ay1,
                irq_pending: &mut self.main_irq_pending,
                in_p1: 0xFF,
                in_p2: 0xFF,
                dsw1: 0xEC,
                dsw2: 0x08,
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
                ay1: &mut self.ay1,
                ay2: &mut self.ay2,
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
        self.ay1.begin_frame();
        self.ay2.begin_frame();

        let main_frame_cycles = scale_cycles(MAIN_CYCLES_PER_FRAME, self.config.cpu_speed_percent);
        let audio_frame_cycles = AUDIO_CYCLES_PER_FRAME;
        let mut prev_main = 0u64;
        let mut prev_audio = 0u64;

        for slice in 0..SLICES_PER_FRAME {
            // Fire VBlank IRQ near end of active display (~240/256).
            if slice == 30 {
                if self.disable_irq == 0 {
                    self.main_irq_pending = true;
                } else {
                    self.disable_irq -= 1;
                }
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
                    main_ram: &mut self.main_ram,
                    tilecolor_buf: &mut self.tilecolor_buf,
                    colors2: &mut self.colors2,
                    videoram: &mut self.videoram,
                    hscroll: &mut self.hscroll,
                    tilecolor: &mut self.tilecolor,
                    spriteram: &mut self.spriteram,
                    vscroll: &mut self.vscroll,
                    starx: &mut self.starx,
                    stary: &mut self.stary,
                    bgcolor: &mut self.bgcolor,
                    charbank: &mut self.charbank,
                    starsoff: &mut self.starsoff,
                    flip_screen: &mut self.flip_screen,
                    disable_irq: &mut self.disable_irq,
                    prot_count: &mut self.prot_count,
                    soundlatch: &mut self.soundlatch,
                    soundlatch2: &mut self.soundlatch2,
                    ay1: &mut self.ay1,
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
                    ay1: &mut self.ay1,
                    ay2: &mut self.ay2,
                    irq_pending: &mut self.audio_irq_pending,
                };
                let cyc = self.audio_cpu.step(&mut bus);
                self.audio_cpu.set_irq(self.audio_irq_pending);
                a_spent = a_spent.saturating_add(cyc);
                a_ran += u64::from(cyc);
            }
            self.audio_cycle_carry = a_spent.saturating_sub(audio_budget);

            self.ay1.step_cpu_cycles(
                a_ran,
                AUDIO_E_CLOCK_HZ,
                u64::from(DEFAULT_SAMPLE_RATE),
                render_audio,
            );
            self.ay2.step_cpu_cycles(
                a_ran,
                AUDIO_E_CLOCK_HZ,
                u64::from(DEFAULT_SAMPLE_RATE),
                render_audio,
            );
        }

        let _ = MAIN_E_CLOCK_HZ;

        // Always update starfield scroll state deterministically even when skipping video.
        self.update_starfield_scroll();

        if render_audio {
            if !self.ay1.buf.is_empty() {
                self.mixer.mix_resampled_mono(&self.ay1.buf, route(0.25, ssg(10_000.0)));
            }
            if !self.ay2.buf.is_empty() {
                self.mixer.mix_resampled_mono(&self.ay2.buf, route(0.25, ssg(10_000.0)));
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
        Some(&mut self.main_ram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"AERO", 1, |io, _| {
            self.main_cpu.state(io);
            self.main_ram.state(io);
            self.tilecolor_buf.state(io);
            self.colors2.state(io);
            self.videoram.state(io);
            self.hscroll.state(io);
            self.tilecolor.state(io);
            self.spriteram.state(io);
            self.vscroll.state(io);
            self.starx.state(io);
            self.stary.state(io);
            self.bgcolor.state(io);
            self.charbank.state(io);
            self.starsoff.state(io);
            self.sx.state(io);
            self.sy.state(io);
            self.ox.state(io);
            self.oy.state(io);
            self.flip_screen.state(io);
            self.disable_irq.state(io);
            self.prot_count.state(io);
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
            self.ay1.state(io);
            self.ay2.state(io);
            self.audio_frac.state(io);
            self.mixer.state(io);
        });
        if io.loading() {
            self.ay1.chip.set_port_a(self.soundlatch);
            self.ay1.chip.set_port_b(self.soundlatch2);
        }
    }
}
