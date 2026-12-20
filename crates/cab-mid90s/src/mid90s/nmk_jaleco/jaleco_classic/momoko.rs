//! Jaleco Momoko 120% (`momoko`, `momokoe`, `momokob`, 1986) arcade board driver.
//!
//! Hardware overview (derived from audited MAME `mame0289` `src/mame/jaleco/momoko.cpp`,
//! BSD-3-Clause, copyright Uki):
//! - Main CPU: Zilog Z80 @ 5.000 MHz (`10 MHz / 2`), VBlank IRQ (`HOLD_LINE`), 32x 4 KiB
//!   bankswitched BG map ROM read window at `$F000..=$FFFF` (selected via `$F004`).
//! - Sound CPU: Zilog Z80 @ 2.500 MHz (`10 MHz / 4`), 2x YM2203 @ 1.250 MHz (`$A000..=$A001`
//!   and `$C000..=$C001`) with `ym2` Port A wired to the 8-bit sound latch (`$D406`).
//! - Video: 240x216 visible (`8..248`, `16..232` of 256x256 @ 60 Hz), 512-entry big-endian
//!   `xRGB_444` palette RAM (`$D800..=$DBFF`), ROM-mapped 4bpp scrolling BG layer with split
//!   pixel priority (`dot >= (col & 0x10) >> 1`), 39 8x16 4bpp sprites (`$D064..=$D0FF`, split
//!   into Momoko `0..9` behind high-priority BG and others `9..39` in front), RAM-backed text
//!   layer with PROM per-line color and partial scroll (`$E000..=$E3FF`), and ROM-mapped 2bpp
//!   FG overlay layer.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::DOUBLE;
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer, Palette};
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as BusZ80, Cpu as CpuZ80};

use super::common::{
    DecodedGfx, GfxLayout, Ym2203Runner, frame_audio_samples, pal4bit, read_pad_with_stick,
    scale_cycles,
};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Driver family identifier registered in `cab-drivers`.
pub const DRIVER_ID: &str = "momoko";

const SCREEN_W: u32 = 240;
const SCREEN_H: u32 = 216;
const VIS_X0: i32 = 8;
const VIS_Y0: i32 = 16;
const REFRESH_HZ: f64 = 60.0;
const MAIN_CLOCK_HZ: u64 = 5_000_000; // 10 MHz / 2
const AUDIO_CLOCK_HZ: u64 = 2_500_000; // 10 MHz / 4
const YM_CLOCK_HZ: u64 = 1_250_000; // 10 MHz / 8
const MAIN_CYCLES_PER_FRAME: u64 = 83_333; // round(5_000_000 / 60)
const AUDIO_CYCLES_PER_FRAME: u64 = 41_667; // round(2_500_000 / 60)
const SLICES_PER_FRAME: usize = 32;

/// Registry constructor for the Momoko 120% arcade board driver.
///
/// # Errors
/// Returns an error if required ROM regions are missing from `rom_set`.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(MomokoBoard::new(rom_set, config)?))
}

fn decode_text(rom: &[u8]) -> DecodedGfx {
    let right_half = 256 * 8 * 8;
    let planes = [4, 0];
    let x_off = [0, 1, 2, 3, right_half, right_half + 1, right_half + 2, right_half + 3];
    const Y_OFF: [usize; 1] = [0];
    let layout = GfxLayout {
        width: 8,
        height: 1,
        plane_offsets: &planes,
        x_offsets: &x_off,
        y_offsets: &Y_OFF,
        char_increment: 8,
    };
    DecodedGfx::decode_count(rom, &layout, 256 * 8)
}

fn decode_fg(rom: &[u8]) -> DecodedGfx {
    let right_half = 256 * 8 * 8;
    let planes = [4, 0];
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
    DecodedGfx::decode_count(rom, &layout, 256)
}

fn decode_bg(rom: &[u8]) -> DecodedGfx {
    let right_half = 4096 * 8;
    let planes = [4, 0, 12, 8];
    let x_off = [0, 1, 2, 3, right_half, right_half + 1, right_half + 2, right_half + 3];
    const Y_OFF: [usize; 8] = [0, 16, 32, 48, 64, 80, 96, 112];
    let layout = GfxLayout {
        width: 8,
        height: 8,
        plane_offsets: &planes,
        x_offsets: &x_off,
        y_offsets: &Y_OFF,
        char_increment: 8 * 16,
    };
    DecodedGfx::decode_count(rom, &layout, 8192 - 256)
}

fn decode_sprites(rom: &[u8]) -> DecodedGfx {
    let right_half = 4096 * 8;
    let planes = [12, 8, 4, 0];
    let x_off = [0, 1, 2, 3, right_half, right_half + 1, right_half + 2, right_half + 3];
    const Y_OFF: [usize; 16] =
        [0, 16, 32, 48, 64, 80, 96, 112, 128, 144, 160, 176, 192, 208, 224, 240];
    let layout = GfxLayout {
        width: 8,
        height: 16,
        plane_offsets: &planes,
        x_offsets: &x_off,
        y_offsets: &Y_OFF,
        char_increment: 8 * 32,
    };
    DecodedGfx::decode_count(rom, &layout, 2048 - 128)
}

#[inline]
fn update_palette_entry(palette: &mut Palette, palette_ram: &[u8; 0x400], idx: usize) {
    // Big-endian xRGB_444: hi = xxxx_RRRR, lo = GGGG_BBBB.
    let hi = palette_ram[idx * 2];
    let lo = palette_ram[idx * 2 + 1];
    palette.set_rgb(idx, pal4bit(hi & 0x0F), pal4bit(lo >> 4), pal4bit(lo & 0x0F));
}

/// Filters 8-way input to 4-way cardinal directions (prevents the original PCB escalator bug).
fn filter_4way(raw_bits: u16, last_dir: &mut u8) -> u8 {
    let mut dirs = 0u8;
    if (raw_bits & ArcadePad::UP) != 0 {
        dirs |= 0x01;
    }
    if (raw_bits & ArcadePad::DOWN) != 0 {
        dirs |= 0x02;
    }
    if (raw_bits & ArcadePad::RIGHT) != 0 {
        dirs |= 0x04;
    }
    if (raw_bits & ArcadePad::LEFT) != 0 {
        dirs |= 0x08;
    }
    // Cancel opposing directions.
    if (dirs & 0x03) == 0x03 {
        dirs &= !0x03;
    }
    if (dirs & 0x0C) == 0x0C {
        dirs &= !0x0C;
    }
    if dirs.count_ones() <= 1 {
        *last_dir = dirs;
        return dirs;
    }
    // Diagonal: prefer the newly pressed axis if previous direction is still held.
    let newly_pressed = dirs & !*last_dir;
    if newly_pressed.count_ones() == 1 {
        *last_dir = newly_pressed;
        newly_pressed
    } else if (*last_dir & dirs) != 0 {
        *last_dir
    } else {
        // Fallback priority: vertical before horizontal.
        let pick = dirs & 0x03;
        let resolved = if pick != 0 { pick } else { dirs & 0x0C };
        *last_dir = resolved;
        resolved
    }
}

struct MainBus<'a> {
    rom: &'a [u8],
    bg_map: &'a [u8],
    work_ram: &'a mut [u8; 0x1000],
    spriteram: &'a mut [u8; 0x9C],
    videoram: &'a mut [u8; 0x400],
    palette_ram: &'a mut [u8; 0x400],
    palette: &'a mut Palette,
    bg_scrollx: &'a mut [u8; 2],
    bg_scrolly: &'a mut [u8; 2],
    bg_bank: &'a mut u8,
    bg_select: &'a mut u8,
    bg_mask: &'a mut u8,
    bg_priority: &'a mut u8,
    fg_scrollx: &'a mut u8,
    fg_scrolly: &'a mut u8,
    fg_select: &'a mut u8,
    fg_mask: &'a mut u8,
    text_scrolly: &'a mut u8,
    text_mode: &'a mut u8,
    flipscreen: &'a mut u8,
    soundlatch: &'a mut u8,
    ym2: &'a mut Ym2203Runner,
    irq_pending: &'a mut bool,
    in0: u8,
    in1: u8,
    dsw0: u8,
    dsw1: u8,
}

impl BusZ80 for MainBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0xBFFF => self.rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0xC000..=0xCFFF => self.work_ram[usize::from(addr - 0xC000)],
            0xD064..=0xD0FF => self.spriteram[usize::from(addr - 0xD064)],
            0xD400 => self.in0,
            0xD402 => self.in1,
            0xD406 => self.dsw0,
            0xD407 => self.dsw1,
            0xD800..=0xDBFF => self.palette_ram[usize::from(addr - 0xD800)],
            0xE000..=0xE3FF => self.videoram[usize::from(addr - 0xE000)],
            0xF000..=0xFFFF => {
                let off = usize::from(*self.bg_bank & 0x1F) * 0x1000 + usize::from(addr - 0xF000);
                self.bg_map.get(off).copied().unwrap_or(0xFF)
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0xC000..=0xCFFF => self.work_ram[usize::from(addr - 0xC000)] = val,
            0xD064..=0xD0FF => self.spriteram[usize::from(addr - 0xD064)] = val,
            0xD402 => *self.flipscreen = val & 0x01,
            0xD406 => {
                *self.soundlatch = val;
                self.ym2.chip.set_port_a(val);
            }
            0xD800..=0xDBFF => {
                let off = usize::from(addr - 0xD800);
                self.palette_ram[off] = val;
                update_palette_entry(self.palette, self.palette_ram, off >> 1);
            }
            0xDC00 => *self.fg_scrolly = val,
            0xDC01 => *self.fg_scrollx = val,
            0xDC02 => {
                *self.fg_select = val & 0x0F;
                *self.fg_mask = val & 0x10;
            }
            0xE000..=0xE3FF => self.videoram[usize::from(addr - 0xE000)] = val,
            0xE800 => *self.text_scrolly = val,
            0xE801 => *self.text_mode = val,
            0xF000..=0xF001 => self.bg_scrolly[usize::from(addr - 0xF000)] = val,
            0xF002..=0xF003 => self.bg_scrollx[usize::from(addr - 0xF002)] = val,
            0xF004 => *self.bg_bank = val & 0x1F,
            0xF006 => {
                *self.bg_select = val & 0x0F;
                *self.bg_mask = val & 0x10;
            }
            0xF007 => *self.bg_priority = val & 0x01,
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

struct SoundBus<'a> {
    rom: &'a [u8],
    ram: &'a mut [u8; 0x800],
    ym1: &'a mut Ym2203Runner,
    ym2: &'a mut Ym2203Runner,
}

impl BusZ80 for SoundBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x8000..=0x87FF => self.ram[usize::from(addr - 0x8000)],
            0xA000..=0xA001 => self.ym1.chip.read_port((addr & 1) as u8),
            0xC000..=0xC001 => self.ym2.chip.read_port((addr & 1) as u8),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0x8000..=0x87FF => self.ram[usize::from(addr - 0x8000)] = val,
            0xA000..=0xA001 => self.ym1.chip.write_port((addr & 1) as u8, val),
            0xC000..=0xC001 => self.ym2.chip.write_port((addr & 1) as u8, val),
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
        false
    }

    fn next_interrupt(&mut self, _at: u64) -> u64 {
        u64::MAX
    }
}

/// Emulated Jaleco Momoko 120% arcade board.
pub struct MomokoBoard {
    desc: &'static RomSetDesc,
    config: DriverConfig,

    // Immutable ROM and decoded graphics data.
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    bg_map: Vec<u8>,
    bg_col_map: Vec<u8>,
    fg_map: Vec<u8>,
    proms: Vec<u8>,
    text_gfx: DecodedGfx,
    bg_gfx: DecodedGfx,
    fg_gfx: DecodedGfx,
    spr_gfx: DecodedGfx,

    // Main Z80 state and memory.
    main_cpu: CpuZ80,
    main_target_cycles: u64,
    work_ram: [u8; 0x1000],
    spriteram: [u8; 0x9C],
    videoram: [u8; 0x400],
    palette_ram: [u8; 0x400],
    palette: Palette,
    bg_scrollx: [u8; 2],
    bg_scrolly: [u8; 2],
    bg_bank: u8,
    bg_select: u8,
    bg_mask: u8,
    bg_priority: u8,
    fg_scrollx: u8,
    fg_scrolly: u8,
    fg_select: u8,
    fg_mask: u8,
    text_scrolly: u8,
    text_mode: u8,
    flipscreen: u8,
    main_irq_pending: bool,
    last_dir: [u8; 2],
    service_coin_frames: u8,
    prev_service: bool,

    // Audio Z80 state and dual YM2203 chips.
    audio_cpu: CpuZ80,
    audio_target_cycles: u64,
    audio_ram: [u8; 0x800],
    soundlatch: u8,
    ym1: Ym2203Runner,
    ym2: Ym2203Runner,

    // Audio and video output buffers.
    audio_frac: u64,
    mixer: AudioMixer,
    fb: Framebuffer,
}

impl MomokoBoard {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let audio_rom = rom_set.require_region("audiocpu")?.to_vec();
        let text_rom = rom_set.require_region("text")?;
        let fg_gfx_rom = rom_set.require_region("fg_gfx")?;
        let spr_gfx_rom = rom_set.require_region("spr_gfx")?;
        let bg_gfx_rom = rom_set.require_region("bg_gfx")?;
        let bg_map = rom_set.require_region("bg_map")?.to_vec();
        let bg_col_map = rom_set.require_region("bg_col_map")?.to_vec();
        let fg_map = rom_set.require_region("fg_map")?.to_vec();
        let proms = rom_set.require_region("proms")?.to_vec();

        let text_gfx = decode_text(text_rom);
        let bg_gfx = decode_bg(bg_gfx_rom);
        let fg_gfx = decode_fg(fg_gfx_rom);
        let spr_gfx = decode_sprites(spr_gfx_rom);

        let mut board = Self {
            desc: rom_set.desc,
            config: *config,
            main_rom,
            audio_rom,
            bg_map,
            bg_col_map,
            fg_map,
            proms,
            text_gfx,
            bg_gfx,
            fg_gfx,
            spr_gfx,
            main_cpu: crate::z80::power_on(),
            main_target_cycles: 0,
            work_ram: [0; 0x1000],
            spriteram: [0; 0x9C],
            videoram: [0; 0x400],
            palette_ram: [0; 0x400],
            palette: Palette::new(512),
            bg_scrollx: [0; 2],
            bg_scrolly: [0; 2],
            bg_bank: 0,
            bg_select: 0,
            bg_mask: 0,
            bg_priority: 0,
            fg_scrollx: 0,
            fg_scrolly: 0,
            fg_select: 0,
            fg_mask: 0,
            text_scrolly: 0,
            text_mode: 0,
            flipscreen: 0,
            main_irq_pending: false,
            last_dir: [0; 2],
            service_coin_frames: 0,
            prev_service: false,
            audio_cpu: crate::z80::power_on(),
            audio_target_cycles: 0,
            audio_ram: [0; 0x800],
            soundlatch: 0,
            ym1: Ym2203Runner::new(YM_CLOCK_HZ, 0.40, 0.15),
            ym2: Ym2203Runner::new(YM_CLOCK_HZ, 0.40, 0.15),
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

        let d1 = filter_4way(p1, &mut self.last_dir[0]);
        let mut in0 = !d1;
        if (p1 & ArcadePad::BTN1) != 0 {
            in0 &= !0x10;
        }
        if (p1 & ArcadePad::BTN2) != 0 {
            in0 &= !0x20;
        }
        if (p1 & ArcadePad::START) != 0 {
            in0 &= !0x40;
        }
        if (p2 & ArcadePad::START) != 0 {
            in0 &= !0x80;
        }

        let d2 = filter_4way(p2, &mut self.last_dir[1]);
        let mut in1 = !d2;
        if (p2 & ArcadePad::BTN1) != 0 {
            in1 &= !0x10;
        }
        if (p2 & ArcadePad::BTN2) != 0 {
            in1 &= !0x20;
        }

        let service_now = input.service_active || ((p1 | p2) & ArcadePad::SERVICE) != 0;
        if service_now && !self.prev_service {
            self.service_coin_frames = 4;
        }
        self.prev_service = service_now;

        // DSW0 default: 3 lives (0x03), 1C/1C (0x1C), Normal difficulty (0x60), coin high (0x80).
        let mut dsw0 = if input.dip_a != 0 {
            input.dip_a | 0x80
        } else if self.config.dip_a != 0 {
            self.config.dip_a | 0x80
        } else {
            0xFF
        };
        if input.dip_a == 0 && self.config.dip_a == 0 {
            if self.config.free_play {
                // Hardware Free Play DIP: bits 2..4 = 0x00.
                dsw0 &= !0x1C;
            }
            match self.config.difficulty {
                Difficulty::Easiest | Difficulty::Easy => dsw0 = (dsw0 & !0x60) | 0x40,
                Difficulty::Normal => dsw0 = (dsw0 & !0x60) | 0x60,
                Difficulty::Hard => dsw0 = (dsw0 & !0x60) | 0x20,
                Difficulty::Hardest => dsw0 &= !0x60,
                Difficulty::Default => {}
            }
        }
        let coin_active = ((p1 | p2) & ArcadePad::COIN) != 0 || self.service_coin_frames > 0;
        if self.service_coin_frames > 0 {
            self.service_coin_frames -= 1;
        }
        if coin_active {
            dsw0 &= !0x80;
        }

        // DSW1 default: 30k bonus (0x03), upright (0x00), demo sounds ON (0x20), unused high.
        let dsw1 = if input.dip_b != 0 {
            input.dip_b
        } else if self.config.dip_b != 0 {
            self.config.dip_b
        } else {
            0xEF
        };

        (in0, in1, dsw0, dsw1)
    }

    fn rebuild_palette(&mut self) {
        for idx in 0..512 {
            update_palette_entry(&mut self.palette, &self.palette_ram, idx);
        }
    }

    fn draw_bg_romtilemap(&mut self, flip: bool, high: bool) {
        let dx = i32::from((7u8.wrapping_sub(self.bg_scrollx[0])) & 7);
        let dy = i32::from((7u8.wrapping_sub(self.bg_scrolly[0])) & 7);
        let rx = (usize::from(self.bg_scrollx[0]) + usize::from(self.bg_scrollx[1]) * 256) >> 3;
        let ry = (usize::from(self.bg_scrolly[0]) + usize::from(self.bg_scrolly[1]) * 256) >> 3;
        let bg_sel = usize::from(self.bg_select);
        let bg_pri = usize::from(self.bg_priority);
        let width_u = SCREEN_W as usize;
        let rgba = self.fb.rgba_mut();

        for y in 0..29usize {
            for x in 0..32usize {
                let radr = ((ry + y + 2) & 0x3FF) * 128 + ((rx + x) & 0x7F);
                let base_chr = usize::from(self.bg_map.get(radr).copied().unwrap_or(0));
                let col_idx = base_chr + bg_sel * 512 + bg_pri * 256;
                let col_raw = self.bg_col_map.get(col_idx).copied().unwrap_or(0);
                let chr = base_chr + bg_sel * 512;

                let (sx, sy) = if !flip {
                    (8 * (x as i32) + dx - 6, 8 * (y as i32) + dy + 9)
                } else {
                    (248 - (8 * (x as i32) + dx - 8), 248 - (8 * (y as i32) + dy + 9))
                };

                let min_dot = if high {
                    let pri = (col_raw & 0x10) >> 1;
                    if pri == 0 {
                        continue;
                    }
                    pri
                } else {
                    0
                };

                let color = usize::from(col_raw & 0x0F);
                let tile = self.bg_gfx.tile(chr);
                let dst_x = sx - VIS_X0;
                let dst_y = sy - VIS_Y0;

                for ty in 0..8i32 {
                    let py = dst_y + ty;
                    if py < 0 || py >= SCREEN_H as i32 {
                        continue;
                    }
                    let src_y = if flip { 7 - ty } else { ty } as usize;
                    let row_slice = &tile[src_y * 8..src_y * 8 + 8];
                    let dst_row = (py as usize) * width_u;
                    for tx in 0..8i32 {
                        let px_x = dst_x + tx;
                        if px_x < 0 || px_x >= SCREEN_W as i32 {
                            continue;
                        }
                        let src_x = if flip { 7 - tx } else { tx } as usize;
                        let dot = row_slice[src_x];
                        if high && dot < min_dot {
                            continue;
                        }
                        let c = self.palette.get(256 + color * 16 + usize::from(dot));
                        let off = (dst_row + px_x as usize) * 4;
                        rgba[off..off + 4].copy_from_slice(&c);
                    }
                }
            }
        }
    }

    fn draw_sprites(&mut self, start: usize, end: usize, flip: bool) {
        let width_u = SCREEN_W as usize;
        let rgba = self.fb.rgba_mut();

        for offs in (start..end).step_by(4) {
            let y_raw = i32::from(self.spriteram[offs]);
            let code_lo = usize::from(self.spriteram[offs + 1]);
            let attr = self.spriteram[offs + 2];
            let x_raw = i32::from(self.spriteram[offs + 3]);

            let chr_raw = code_lo | (usize::from(attr & 0x60) << 3);
            let chr = ((chr_raw & 0x380) << 1) | (chr_raw & 0x7F);
            let col = usize::from(attr & 0x07);
            let fx = ((attr & 0x10) != 0) ^ flip;
            let fy = ((attr & 0x08) != 0) ^ flip;
            let draw_fx = !fx;

            let (sx, sy) = if !flip { (x_raw, 239 - y_raw) } else { (248 - x_raw, y_raw + 1) };

            let tile = self.spr_gfx.tile(chr);
            let dst_x = sx - VIS_X0;
            let dst_y = sy - VIS_Y0;

            for ty in 0..16i32 {
                let py = dst_y + ty;
                if py < 0 || py >= SCREEN_H as i32 {
                    continue;
                }
                let src_y = if fy { 15 - ty } else { ty } as usize;
                let row_slice = &tile[src_y * 8..src_y * 8 + 8];
                let dst_row = (py as usize) * width_u;
                for tx in 0..8i32 {
                    let px_x = dst_x + tx;
                    if px_x < 0 || px_x >= SCREEN_W as i32 {
                        continue;
                    }
                    let src_x = if draw_fx { 7 - tx } else { tx } as usize;
                    let pen = usize::from(row_slice[src_x]);
                    if pen == 0 {
                        continue;
                    }
                    let c = self.palette.get(128 + col * 16 + pen);
                    let off = (dst_row + px_x as usize) * 4;
                    rgba[off..off + 4].copy_from_slice(&c);
                }
            }
        }
    }

    fn draw_text_tilemap(&mut self, flip: bool) {
        let width_u = SCREEN_W as usize;
        let rgba = self.fb.rgba_mut();

        for y in 16..240usize {
            let py_screen = if !flip { y as i32 } else { 255 - (y as i32) };
            let py = py_screen - VIS_Y0;
            if py < 0 || py >= SCREEN_H as i32 {
                continue;
            }
            let dst_row = (py as usize) * width_u;

            let (sy, col) = if self.text_mode == 0 {
                let c = usize::from(self.proms.get((y >> 3) + 0x100).copied().unwrap_or(0) & 0x0F);
                (y, c)
            } else {
                let p = self.proms.get(y).copied().unwrap_or(0);
                let shifted_y = if p < 0x08 { y + usize::from(self.text_scrolly) } else { y };
                let c = usize::from(p & 0x07) + 0x10;
                (shifted_y, c)
            };

            let dy = sy & 7;
            let row_base = (sy >> 3) * 32;
            if row_base >= 0x400 {
                continue;
            }

            for x in 0..32usize {
                let ramoffset = row_base + x;
                if ramoffset >= 0x400 {
                    continue;
                }
                let px_screen = if !flip { (x * 8) as i32 } else { 248 - (x * 8) as i32 };
                let dst_x = px_screen - VIS_X0;
                let code = usize::from(self.videoram[ramoffset]) * 8 + dy;
                let row_slice = self.text_gfx.tile(code);

                for tx in 0..8i32 {
                    let px_x = dst_x + tx;
                    if px_x < 0 || px_x >= SCREEN_W as i32 {
                        continue;
                    }
                    let src_x = if flip { 7 - tx } else { tx } as usize;
                    let pen = usize::from(row_slice[src_x]);
                    if pen == 0 {
                        continue;
                    }
                    let c = self.palette.get(col * 4 + pen);
                    let off = (dst_row + px_x as usize) * 4;
                    rgba[off..off + 4].copy_from_slice(&c);
                }
            }
        }
    }

    fn draw_fg_romtilemap(&mut self, flip: bool) {
        let dx = i32::from((7u8.wrapping_sub(self.fg_scrollx)) & 7);
        let dy = i32::from((7u8.wrapping_sub(self.fg_scrolly)) & 7);
        let rx = usize::from(self.fg_scrollx >> 3);
        let ry = usize::from(self.fg_scrolly >> 3);
        let bank_off = usize::from(self.fg_select & 3) * 0x800;
        let width_u = SCREEN_W as usize;
        let rgba = self.fb.rgba_mut();

        for y in 0..29usize {
            for x in 0..32usize {
                let radr = ((ry + y + 34) & 0x3F) * 0x20 + ((rx + x) & 0x1F) + bank_off;
                let chr = usize::from(self.fg_map.get(radr).copied().unwrap_or(0));
                let (sx, sy) = if !flip {
                    (8 * (x as i32) + dx - 6, 8 * (y as i32) + dy + 9)
                } else {
                    (248 - (8 * (x as i32) + dx - 8), 248 - (8 * (y as i32) + dy + 9))
                };

                let tile = self.fg_gfx.tile(chr);
                let dst_x = sx - VIS_X0;
                let dst_y = sy - VIS_Y0;

                for ty in 0..8i32 {
                    let py = dst_y + ty;
                    if py < 0 || py >= SCREEN_H as i32 {
                        continue;
                    }
                    let src_y = if flip { 7 - ty } else { ty } as usize;
                    let row_slice = &tile[src_y * 8..src_y * 8 + 8];
                    let dst_row = (py as usize) * width_u;
                    for tx in 0..8i32 {
                        let px_x = dst_x + tx;
                        if px_x < 0 || px_x >= SCREEN_W as i32 {
                            continue;
                        }
                        let src_x = if flip { 7 - tx } else { tx } as usize;
                        let pen = usize::from(row_slice[src_x]);
                        if pen == 0 {
                            continue;
                        }
                        let c = self.palette.get(pen);
                        let off = (dst_row + px_x as usize) * 4;
                        rgba[off..off + 4].copy_from_slice(&c);
                    }
                }
            }
        }
    }

    fn render_frame(&mut self) {
        let flip = (self.flipscreen & 1) != 0;

        // 1. Background ROM tilemap (all tiles) or fill with pen 256 if masked.
        if self.bg_mask == 0 {
            self.draw_bg_romtilemap(flip, false);
        } else {
            let fill = self.palette.get(256);
            self.fb.clear(fill);
        }

        // 2. Sprites 0..9 (Momoko).
        self.draw_sprites(0, 9 * 4, flip);

        // 3. Background ROM tilemap high-priority pixels.
        if self.bg_mask == 0 {
            self.draw_bg_romtilemap(flip, true);
        }

        // 4. Sprites 9..39 (others).
        self.draw_sprites(9 * 4, self.spriteram.len(), flip);

        // 5. Text RAM layer.
        self.draw_text_tilemap(flip);

        // 6. Foreground ROM tilemap.
        if self.fg_mask == 0 {
            self.draw_fg_romtilemap(flip);
        }
    }
}

impl ArcadeDriver for MomokoBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        format!(
            "Jaleco Momoko 120% ({}): Z80 @ 5.0 MHz + Z80 @ 2.5 MHz, 2x YM2203 @ 1.25 MHz, 240x216 @ {:.0} Hz",
            self.desc.shortname, REFRESH_HZ
        )
    }

    fn reset(&mut self) {
        self.main_cpu = crate::z80::power_on();
        self.main_target_cycles = 0;
        self.work_ram.fill(0);
        self.spriteram.fill(0);
        self.videoram.fill(0);
        self.palette_ram.fill(0);
        self.rebuild_palette();
        self.bg_scrollx = [0; 2];
        self.bg_scrolly = [0; 2];
        self.bg_bank = 0;
        self.bg_select = 0;
        self.bg_mask = 0;
        self.bg_priority = 0;
        self.fg_scrollx = 0;
        self.fg_scrolly = 0;
        self.fg_select = 0;
        self.fg_mask = 0;
        self.text_scrolly = 0;
        self.text_mode = 0;
        self.flipscreen = 0;
        self.main_irq_pending = false;
        self.last_dir = [0; 2];
        self.service_coin_frames = 0;
        self.prev_service = false;

        self.audio_cpu = crate::z80::power_on();
        self.audio_target_cycles = 0;
        self.audio_ram.fill(0);
        self.soundlatch = 0;
        self.ym1.reset();
        self.ym2.reset();
        self.ym2.chip.set_port_a(0);

        self.audio_frac = 0;
        self.mixer.reset();
        self.fb.clear([0, 0, 0, 0xFF]);
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let (in0, in1, dsw0, dsw1) = self.read_ports(input);

        let out_frames = frame_audio_samples(DEFAULT_SAMPLE_RATE, REFRESH_HZ, &mut self.audio_frac);
        self.mixer.begin_frame(out_frames);
        self.ym1.begin_frame();
        self.ym2.begin_frame();

        let main_frame_cycles = scale_cycles(MAIN_CYCLES_PER_FRAME, self.config.cpu_speed_percent);
        let audio_frame_cycles = AUDIO_CYCLES_PER_FRAME;
        let mut prev_main = 0u64;
        let mut prev_audio = 0u64;

        for slice in 0..SLICES_PER_FRAME {
            // Assert VBlank IRQ near end of active display (~232/256).
            if slice == 29 {
                self.main_irq_pending = true;
            }

            let target_main = (main_frame_cycles * (slice as u64 + 1)) / (SLICES_PER_FRAME as u64);
            let main_budget = target_main - prev_main;
            prev_main = target_main;
            self.main_target_cycles = self.main_target_cycles.saturating_add(main_budget);

            {
                let mut bus = MainBus {
                    rom: &self.main_rom,
                    bg_map: &self.bg_map,
                    work_ram: &mut self.work_ram,
                    spriteram: &mut self.spriteram,
                    videoram: &mut self.videoram,
                    palette_ram: &mut self.palette_ram,
                    palette: &mut self.palette,
                    bg_scrollx: &mut self.bg_scrollx,
                    bg_scrolly: &mut self.bg_scrolly,
                    bg_bank: &mut self.bg_bank,
                    bg_select: &mut self.bg_select,
                    bg_mask: &mut self.bg_mask,
                    bg_priority: &mut self.bg_priority,
                    fg_scrollx: &mut self.fg_scrollx,
                    fg_scrolly: &mut self.fg_scrolly,
                    fg_select: &mut self.fg_select,
                    fg_mask: &mut self.fg_mask,
                    text_scrolly: &mut self.text_scrolly,
                    text_mode: &mut self.text_mode,
                    flipscreen: &mut self.flipscreen,
                    soundlatch: &mut self.soundlatch,
                    ym2: &mut self.ym2,
                    irq_pending: &mut self.main_irq_pending,
                    in0,
                    in1,
                    dsw0,
                    dsw1,
                };
                self.main_cpu.run(&mut bus, self.main_target_cycles);
            }

            let target_audio =
                (audio_frame_cycles * (slice as u64 + 1)) / (SLICES_PER_FRAME as u64);
            let audio_budget = target_audio - prev_audio;
            prev_audio = target_audio;
            self.audio_target_cycles = self.audio_target_cycles.saturating_add(audio_budget);

            let audio_before = self.audio_cpu.cycles();
            {
                let mut bus = SoundBus {
                    rom: &self.audio_rom,
                    ram: &mut self.audio_ram,
                    ym1: &mut self.ym1,
                    ym2: &mut self.ym2,
                };
                self.audio_cpu.run(&mut bus, self.audio_target_cycles);
            }
            let audio_ran = self.audio_cpu.cycles().saturating_sub(audio_before);

            self.ym1.step_cpu_cycles(audio_ran, AUDIO_CLOCK_HZ, render_audio);
            self.ym2.step_cpu_cycles(audio_ran, AUDIO_CLOCK_HZ, render_audio);
        }

        let _ = MAIN_CLOCK_HZ;

        if render_audio {
            if !self.ym1.buf.is_empty() {
                self.mixer.mix_resampled_mono(&self.ym1.buf, DOUBLE);
            }
            if !self.ym2.buf.is_empty() {
                self.mixer.mix_resampled_mono(&self.ym2.buf, DOUBLE);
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
        io.section(*b"MMKO", 1, |io, _| {
            self.main_cpu.state(io);
            self.main_target_cycles.state(io);
            self.work_ram.state(io);
            self.spriteram.state(io);
            self.videoram.state(io);
            self.palette_ram.state(io);
            self.bg_scrollx.state(io);
            self.bg_scrolly.state(io);
            self.bg_bank.state(io);
            self.bg_select.state(io);
            self.bg_mask.state(io);
            self.bg_priority.state(io);
            self.fg_scrollx.state(io);
            self.fg_scrolly.state(io);
            self.fg_select.state(io);
            self.fg_mask.state(io);
            self.text_scrolly.state(io);
            self.text_mode.state(io);
            self.flipscreen.state(io);
            self.main_irq_pending.state(io);
            self.last_dir.state(io);
            self.service_coin_frames.state(io);
            self.prev_service.state(io);

            self.audio_cpu.state(io);
            self.audio_target_cycles.state(io);
            self.audio_ram.state(io);
            self.soundlatch.state(io);
            self.ym1.state(io);
            self.ym2.state(io);
            self.audio_frac.state(io);
            self.mixer.state(io);
        });
        if io.loading() {
            self.rebuild_palette();
            self.ym2.chip.set_port_a(self.soundlatch);
        }
    }
}
