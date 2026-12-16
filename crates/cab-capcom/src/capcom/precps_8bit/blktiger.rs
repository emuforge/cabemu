//! Capcom Black Tiger / Black Dragon (1987) arcade hardware driver.
//!
//! Hardware architecture (derived from audited MAME `mame0289` BSD-3-Clause
//! `src/mame/capcom/blktiger.cpp`, copyright Paul Leaman):
//! - Main CPU: Zilog Z80 at 6.000 MHz (`24 MHz / 4`), 32 KiB fixed ROM + 16x 16 KiB banked ROM,
//!   I/O mapped registers (`0x00..=0x0E`), VBlank IRQ at scanline 240.
//! - Protection MCU (official sets): Intel D8751H-8 (MCS-51) at 8.000 MHz (`24 MHz / 3`),
//!   latched to Z80 I/O port `0x07` with INT1 triggered on Z80 writes and cleared on MCU P0 reads.
//! - Sound CPU: Zilog Z80 at 3.579545 MHz driving dual Yamaha YM2203 (OPN) chips at 3.579545 MHz,
//!   YM1 Timer IRQ via `OpnSoundBoard`.
//! - Video: 256x224 visible (`y = 16..240` of 256x256, Horizontal, 59.6374 Hz):
//!   - Paged 16 KiB (4x 4 KiB banks) 16x16 4bpp scrolling background tilemap supporting
//!     128x64 (`layout != 0`) and 64x128 (`layout == 0`) page layouts with color-based split priority.
//!   - 16x16 4bpp VBlank-buffered sprites (`0xFE00..=0xFFFF`, 128 entries, pen 15 transparent).
//!   - 8x8 2bpp foreground text layer (`32x32` row-major, pen 3 transparent).
//!   - 1024-entry split xBRG444 palette RAM (`0xD800..=0xDBFF` low `RRRR_GGGG`, `0xDC00..=0xDFFF` high `xxxx_BBBB`).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{Framebuffer, Palette};
use forge_mcs51::{Bus as Mcs51Bus, Cpu as Mcs51Cpu, Model as Mcs51Model};
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{
    DecodedGfx, GfxLayout, OpnIrqMode, OpnMapKind, OpnSoundBoard, OpnSoundConfig, pal4bit,
    scale_cycles,
};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Driver family identifier for Capcom Black Tiger hardware.
pub const DRIVER_ID: &str = "blktiger";

const SCREEN_W: u32 = 256;
const SCREEN_H: u32 = 224;
const TOTAL_LINES: u32 = 262;
const VBLANK_LINE: u32 = 240;
const SOUND_CLOCK_HZ: u64 = 3_579_545;
const YM_CLOCK_HZ: u64 = 3_579_545;
const REFRESH_HZ: f64 = 6_000_000.0 / (384.0 * 262.0);
const MAIN_CYCLES_PER_FRAME: u64 = 100_608; // 6_000_000 / 59.63740458
const Z80_PER_MCU_CYCLE: u64 = 9; // (24 MHz / 4) / ((24 MHz / 3) / 12) = 9

const CHAR_PLANES: [usize; 2] = [4, 0];
const CHAR_X: [usize; 8] = [0, 1, 2, 3, 8, 9, 10, 11];
const CHAR_Y: [usize; 8] = [0, 16, 32, 48, 64, 80, 96, 112];

const SPRITE_X: [usize; 16] = [0, 1, 2, 3, 8, 9, 10, 11, 256, 257, 258, 259, 264, 265, 266, 267];
const SPRITE_Y: [usize; 16] =
    [0, 16, 32, 48, 64, 80, 96, 112, 128, 144, 160, 176, 192, 208, 224, 240];

const BG_SPLIT_TABLE: [u8; 16] = [3, 3, 2, 2, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];

fn flip_fb_180(fb: &mut Framebuffer) {
    let rgba = fb.rgba_mut();
    let total_px = rgba.len() / 4;
    for i in 0..(total_px / 2) {
        let j = total_px - 1 - i;
        let a = i * 4;
        let b = j * 4;
        for c in 0..4 {
            rgba.swap(a + c, b + c);
        }
    }
}

fn unscramble_blktigerb3_audio(rom: &mut [u8]) {
    let len = rom.len().min(0x8000);
    let mut out = vec![0u8; len];
    for (i, dst) in out.iter_mut().enumerate() {
        // bitswap<16>(i, 15,14,13,12,11,10,9,8, 3,4,5,6,7, 2,1,0)
        let addr = (i & 0xFF07)
            | (((i >> 3) & 1) << 7)
            | (((i >> 4) & 1) << 6)
            | (((i >> 5) & 1) << 5)
            | (((i >> 6) & 1) << 4)
            | (((i >> 7) & 1) << 3);
        *dst = rom[addr];
    }
    rom[..len].copy_from_slice(&out);
}

struct BlktigerMcuState {
    has_mcu: bool,
    rom: Vec<u8>,
    cpu: Mcs51Cpu,
    z80_latch: u8,
    i8751_latch: u8,
    int1_asserted: bool,
}

struct BlktigerMcuBus<'a> {
    rom: &'a [u8],
    z80_latch: u8,
    i8751_latch: &'a mut u8,
    int1_asserted: &'a mut bool,
}

impl Mcs51Bus for BlktigerMcuBus<'_> {
    fn program(&mut self, address: u16, _at: u64) -> u8 {
        self.rom.get(usize::from(address & 0x0FFF)).copied().unwrap_or(0xFF)
    }

    fn read_port(&mut self, port: u8, latch: u8, _at: u64) -> u8 {
        if port == 0 {
            *self.int1_asserted = false;
            self.z80_latch
        } else {
            latch
        }
    }

    fn write_port(&mut self, port: u8, value: u8, _at: u64) {
        if port == 0 {
            *self.i8751_latch = value;
        }
    }

    fn int1(&mut self, _at: u64) -> bool {
        *self.int1_asserted
    }
}

impl BlktigerMcuState {
    fn new(rom: Option<Vec<u8>>) -> Self {
        let has_mcu = rom.as_ref().is_some_and(|r| !r.is_empty());
        Self {
            has_mcu,
            rom: rom.unwrap_or_default(),
            cpu: Mcs51Cpu::new(Mcs51Model::I8751),
            z80_latch: 0,
            i8751_latch: 0,
            int1_asserted: false,
        }
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.z80_latch = 0;
        self.i8751_latch = 0;
        self.int1_asserted = false;
    }

    fn sync_to_z80(&mut self, z80_cycles: u64) {
        if !self.has_mcu {
            return;
        }
        let target = z80_cycles / Z80_PER_MCU_CYCLE;
        if target > self.cpu.cycles() {
            let mut bus = BlktigerMcuBus {
                rom: &self.rom,
                z80_latch: self.z80_latch,
                i8751_latch: &mut self.i8751_latch,
                int1_asserted: &mut self.int1_asserted,
            };
            self.cpu.run(&mut bus, target);
        }
    }
}

impl Stateful for BlktigerMcuState {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"BTMC", 1, |io, _| {
            self.cpu.state(io);
            self.z80_latch.state(io);
            self.i8751_latch.state(io);
            self.int1_asserted.state(io);
        });
    }
}

struct BlktigerBus<'a> {
    rom: &'a [u8],
    main_bank: &'a mut u8,
    scrollram: &'a mut [u8; 0x4000],
    scroll_bank: &'a mut u8,
    txvideoram: &'a mut [u8; 0x800],
    palram: &'a mut [u8; 0x400],
    palram_ext: &'a mut [u8; 0x400],
    palette: &'a mut Palette,
    work_ram: &'a mut [u8; 0x1E00],
    spriteram: &'a mut [u8; 0x200],
    scroll_x: &'a mut [u8; 2],
    scroll_y: &'a mut [u8; 2],
    screen_layout: &'a mut bool,
    chon: &'a mut bool,
    bgon: &'a mut bool,
    objon: &'a mut bool,
    flip_screen: &'a mut bool,
    mcu: &'a mut BlktigerMcuState,
    sound: &'a mut OpnSoundBoard,
    ports: [u8; 6],
    irq_pending: &'a mut bool,
}

impl BlktigerBus<'_> {
    fn update_palette(&mut self, idx: usize) {
        let rg = self.palram[idx];
        let b = self.palram_ext[idx];
        self.palette.set_rgb(idx, pal4bit(rg >> 4), pal4bit(rg), pal4bit(b));
    }
}

impl Z80Bus for BlktigerBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x8000..=0xBFFF => {
                let off = 0x10000
                    + usize::from(*self.main_bank & 0x0F) * 0x4000
                    + usize::from(addr - 0x8000);
                self.rom.get(off).copied().unwrap_or(0xFF)
            }
            0xC000..=0xCFFF => {
                let off =
                    usize::from(*self.scroll_bank & 0x03) * 0x1000 + usize::from(addr - 0xC000);
                self.scrollram[off]
            }
            0xD000..=0xD7FF => self.txvideoram[usize::from(addr - 0xD000)],
            0xD800..=0xDBFF => self.palram[usize::from(addr - 0xD800)],
            0xDC00..=0xDFFF => self.palram_ext[usize::from(addr - 0xDC00)],
            0xE000..=0xFDFF => self.work_ram[usize::from(addr - 0xE000)],
            0xFE00..=0xFFFF => self.spriteram[usize::from(addr - 0xFE00)],
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0xC000..=0xCFFF => {
                let off =
                    usize::from(*self.scroll_bank & 0x03) * 0x1000 + usize::from(addr - 0xC000);
                self.scrollram[off] = val;
            }
            0xD000..=0xD7FF => self.txvideoram[usize::from(addr - 0xD000)] = val,
            0xD800..=0xDBFF => {
                let idx = usize::from(addr - 0xD800);
                self.palram[idx] = val;
                self.update_palette(idx);
            }
            0xDC00..=0xDFFF => {
                let idx = usize::from(addr - 0xDC00);
                self.palram_ext[idx] = val;
                self.update_palette(idx);
            }
            0xE000..=0xFDFF => self.work_ram[usize::from(addr - 0xE000)] = val,
            0xFE00..=0xFFFF => self.spriteram[usize::from(addr - 0xFE00)] = val,
            _ => {}
        }
    }

    fn input(&mut self, port: u16, at: u64) -> u8 {
        match port & 0xFF {
            0x00 => self.ports[0],
            0x01 => self.ports[1],
            0x02 => self.ports[2],
            0x03 => self.ports[3],
            0x04 => self.ports[4],
            0x05 => self.ports[5],
            0x07 if self.mcu.has_mcu => {
                self.mcu.sync_to_z80(at);
                self.mcu.i8751_latch
            }
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, val: u8, at: u64) -> u32 {
        match port & 0xFF {
            0x00 => self.sound.write_latch(val),
            0x01 => *self.main_bank = val & 0x0F,
            0x03 => {} // coin lockout
            0x04 => {
                self.sound.set_reset((val & 0x20) != 0);
                *self.flip_screen = (val & 0x40) != 0;
                *self.chon = (val & 0x80) == 0;
            }
            0x06 => {} // watchdog reset
            0x07 => {
                if self.mcu.has_mcu {
                    self.mcu.sync_to_z80(at);
                    self.mcu.z80_latch = val;
                    self.mcu.int1_asserted = true;
                }
            }
            0x08..=0x09 => self.scroll_x[usize::from((port & 0xFF) - 0x08)] = val,
            0x0A..=0x0B => self.scroll_y[usize::from((port & 0xFF) - 0x0A)] = val,
            0x0C => {
                *self.bgon = (val & 0x02) == 0;
                *self.objon = (val & 0x04) == 0;
            }
            0x0D => *self.scroll_bank = val & 0x03,
            0x0E => *self.screen_layout = val != 0,
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        *self.irq_pending
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        *self.irq_pending = false;
        0xFF
    }
}

/// Emulated Capcom Black Tiger arcade board.
pub struct BlktigerDriver {
    desc: &'static RomSetDesc,
    config: DriverConfig,
    main_rom: Vec<u8>,
    chars: DecodedGfx,
    tiles: DecodedGfx,
    sprites: DecodedGfx,
    main_cpu: Z80Cpu,
    main_bank: u8,
    scrollram: [u8; 0x4000],
    scroll_bank: u8,
    txvideoram: [u8; 0x800],
    palram: [u8; 0x400],
    palram_ext: [u8; 0x400],
    palette: Palette,
    work_ram: [u8; 0x1E00],
    spriteram: [u8; 0x200],
    sprite_buf: [u8; 0x200],
    scroll_x: [u8; 2],
    scroll_y: [u8; 2],
    screen_layout: bool,
    chon: bool,
    bgon: bool,
    objon: bool,
    flip_screen: bool,
    irq_pending: bool,
    mcu: BlktigerMcuState,
    sound: OpnSoundBoard,
    fb: Framebuffer,
}

impl BlktigerDriver {
    fn rebuild_palette(&mut self) {
        for idx in 0..1024usize {
            let rg = self.palram[idx];
            let b = self.palram_ext[idx];
            self.palette.set_rgb(idx, pal4bit(rg >> 4), pal4bit(rg), pal4bit(b));
        }
    }

    fn build_ports(&self, input: &FrameInput) -> [u8; 6] {
        let p1 = input.pads[0];
        let p2 = input.pads[1];

        // IN0 (port 0x00), active-low.
        let mut in0 = 0xFFu8;
        if p1.has(ArcadePad::START) {
            in0 &= !0x01;
        }
        if p2.has(ArcadePad::START) {
            in0 &= !0x02;
        }
        if p1.has(ArcadePad::SERVICE) {
            in0 &= !0x20;
        }
        if p1.has(ArcadePad::COIN) {
            in0 &= !0x40;
        }
        if p2.has(ArcadePad::COIN) {
            in0 &= !0x80;
        }

        // IN1 (port 0x01), active-low.
        let mut in1 = 0xFFu8;
        if p1.has(ArcadePad::RIGHT) {
            in1 &= !0x01;
        }
        if p1.has(ArcadePad::LEFT) {
            in1 &= !0x02;
        }
        if p1.has(ArcadePad::DOWN) {
            in1 &= !0x04;
        }
        if p1.has(ArcadePad::UP) {
            in1 &= !0x08;
        }
        if p1.has(ArcadePad::BTN1) {
            in1 &= !0x10;
        }
        if p1.has(ArcadePad::BTN2) {
            in1 &= !0x20;
        }

        // IN2 (port 0x02), active-low.
        let mut in2 = 0xFFu8;
        if p2.has(ArcadePad::RIGHT) {
            in2 &= !0x01;
        }
        if p2.has(ArcadePad::LEFT) {
            in2 &= !0x02;
        }
        if p2.has(ArcadePad::DOWN) {
            in2 &= !0x04;
        }
        if p2.has(ArcadePad::UP) {
            in2 &= !0x08;
        }
        if p2.has(ArcadePad::BTN1) {
            in2 &= !0x10;
        }
        if p2.has(ArcadePad::BTN2) {
            in2 &= !0x20;
        }

        // DSW0 (port 0x03): default 0xFF (1C/1C Coin A, 1C/1C Coin B, Flip Off, Test Off).
        let mut dsw0 = if input.dip_a != 0 {
            input.dip_a
        } else if self.config.dip_a != 0 {
            self.config.dip_a
        } else {
            0xFF
        };
        if input.service_active || p1.has(ArcadePad::TEST) {
            dsw0 &= !0x80;
        }

        // DSW1 (port 0x04): default 0x6F (3 Lives, Diff 5 Normal, Demo Sounds On, Continue Yes, Upright).
        let dsw1 = if input.dip_b != 0 {
            input.dip_b
        } else if self.config.dip_b != 0 {
            self.config.dip_b
        } else {
            let diff = match self.config.difficulty {
                Difficulty::Easiest => 0x1C,
                Difficulty::Easy => 0x14,
                Difficulty::Hard => 0x04,
                Difficulty::Hardest => 0x00,
                Difficulty::Default | Difficulty::Normal => 0x0C,
            };
            0x63 | diff
        };

        // FREEZE (port 0x05): bit 0 = 1 (Freeze Off).
        [in0, in1, in2, dsw0, dsw1, 0xFF]
    }

    fn render_bg_layer(&mut self, front_half: bool, prio: u8) {
        let scroll_x = i32::from(u16::from_le_bytes(self.scroll_x));
        let scroll_y = i32::from(u16::from_le_bytes(self.scroll_y));
        let (map_w, map_h) = if self.screen_layout { (2048, 1024) } else { (1024, 2048) };

        for vis_y in 0..SCREEN_H as i32 {
            let map_y = (vis_y + 16 + scroll_y).rem_euclid(map_h);
            let row = (map_y >> 4) as usize;
            let py_in_tile = (map_y & 15) as usize;
            for vis_x in 0..SCREEN_W as i32 {
                let map_x = (vis_x + scroll_x).rem_euclid(map_w);
                let col = (map_x >> 4) as usize;
                let px_in_tile = (map_x & 15) as usize;

                let tile_index = if self.screen_layout {
                    // 128x64 (8x4 pages of 16x16 tiles)
                    (col & 0x0F) + ((row & 0x0F) << 4) + ((col & 0x70) << 4) + ((row & 0x30) << 7)
                } else {
                    // 64x128 (4x8 pages of 16x16 tiles)
                    (col & 0x0F) + ((row & 0x0F) << 4) + ((col & 0x30) << 4) + ((row & 0x70) << 6)
                };

                let lo = self.scrollram[tile_index * 2];
                let attr = self.scrollram[tile_index * 2 + 1];
                let color = usize::from((attr & 0x78) >> 3);
                let split = BG_SPLIT_TABLE[color];

                // Quick reject in front half if split == 0 (all pens transparent in front).
                if front_half && split == 0 {
                    continue;
                }

                let code = usize::from(lo) | (usize::from(attr & 0x07) << 8);
                let flip_x = (attr & 0x80) != 0;
                let sx = if flip_x { 15 - px_in_tile } else { px_in_tile };
                let pen = self.tiles.tile(code)[py_in_tile * 16 + sx];
                if pen == 15 {
                    continue;
                }

                let split_thresh = split * 4; // 0, 4, 8, or 12
                let is_front_pen = pen < split_thresh;
                if front_half != is_front_pen {
                    continue;
                }

                let col_rgba = self.palette.get(color * 16 + usize::from(pen));
                self.fb.put_pixel_prio(vis_x, vis_y, col_rgba, prio);
            }
        }
    }

    fn render_frame(&mut self) {
        self.fb.clear(self.palette.get(1023));

        // 1. Background Layer 1 (behind sprites).
        if self.bgon {
            self.render_bg_layer(false, 1);
        }

        // 2. Buffered sprites (0x200 bytes = 128 sprites, drawn back-to-front).
        if self.objon {
            let mut offs = self.sprite_buf.len() as i32 - 4;
            while offs >= 0 {
                let o = offs as usize;
                let attr = self.sprite_buf[o + 1];
                let sx = i32::from(self.sprite_buf[o + 3]) - (i32::from(attr & 0x10) << 4);
                let sy = i32::from(self.sprite_buf[o + 2]) - 16;
                let code = usize::from(self.sprite_buf[o]) | (usize::from(attr & 0xE0) << 3);
                let color = usize::from(attr & 0x07);
                let flip_x = (attr & 0x08) != 0;

                let pixels = self.sprites.tile(code);
                self.fb.blit_indexed(
                    sx,
                    sy,
                    16,
                    16,
                    pixels,
                    &self.palette,
                    0x200 + color * 16,
                    Some(15),
                    flip_x,
                    false,
                    2,
                );
                offs -= 4;
            }
        }

        // 3. Background Layer 0 (front half of split tiles, over sprites).
        if self.bgon {
            self.render_bg_layer(true, 3);
        }

        // 4. Foreground 8x8 text layer (32x32 row-major, pen 3 transparent).
        if self.chon {
            for row in 2..30usize {
                let dst_y = (row as i32 - 2) * 8;
                for col in 0..32usize {
                    let idx = row * 32 + col;
                    let attr = self.txvideoram[idx + 0x400];
                    let code = usize::from(self.txvideoram[idx]) | (usize::from(attr & 0xE0) << 3);
                    let color = usize::from(attr & 0x1F);
                    let pixels = self.chars.tile(code);
                    self.fb.blit_indexed(
                        (col as i32) * 8,
                        dst_y,
                        8,
                        8,
                        pixels,
                        &self.palette,
                        0x300 + color * 4,
                        Some(3),
                        false,
                        false,
                        4,
                    );
                }
            }
        }

        if self.flip_screen {
            flip_fb_180(&mut self.fb);
        }
    }
}

impl ArcadeDriver for BlktigerDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        if self.mcu.has_mcu {
            "Capcom Black Tiger (Z80 6 MHz + 8751 MCU + Z80 3.58 MHz + 2x YM2203)".to_string()
        } else {
            "Capcom Black Tiger Bootleg (Z80 6 MHz + Z80 3.58 MHz + 2x YM2203)".to_string()
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let ports = self.build_ports(input);
        let total_cycles = scale_cycles(MAIN_CYCLES_PER_FRAME, self.config.cpu_speed_percent);
        let mut prev_rel = 0u64;

        for scanline in 0..TOTAL_LINES {
            if scanline == VBLANK_LINE {
                self.sprite_buf.copy_from_slice(&self.spriteram);
                self.irq_pending = true;
            }

            let target_rel = total_cycles * u64::from(scanline + 1) / u64::from(TOTAL_LINES);
            let delta = target_rel - prev_rel;
            prev_rel = target_rel;

            let target_abs = self.main_cpu.cycles().saturating_add(delta);
            let mut bus = BlktigerBus {
                rom: &self.main_rom,
                main_bank: &mut self.main_bank,
                scrollram: &mut self.scrollram,
                scroll_bank: &mut self.scroll_bank,
                txvideoram: &mut self.txvideoram,
                palram: &mut self.palram,
                palram_ext: &mut self.palram_ext,
                palette: &mut self.palette,
                work_ram: &mut self.work_ram,
                spriteram: &mut self.spriteram,
                scroll_x: &mut self.scroll_x,
                scroll_y: &mut self.scroll_y,
                screen_layout: &mut self.screen_layout,
                chon: &mut self.chon,
                bgon: &mut self.bgon,
                objon: &mut self.objon,
                flip_screen: &mut self.flip_screen,
                mcu: &mut self.mcu,
                sound: &mut self.sound,
                ports,
                irq_pending: &mut self.irq_pending,
            };
            self.main_cpu.run(&mut bus, target_abs);
            self.mcu.sync_to_z80(self.main_cpu.cycles());
        }

        let _ = self.sound.step_frame(render_audio);

        if render_video {
            self.render_frame();
        }
    }

    fn reset(&mut self) {
        self.main_cpu.reset();
        self.main_bank = 0;
        self.scrollram.fill(0);
        self.scroll_bank = 0;
        self.txvideoram.fill(0);
        self.palram.fill(0);
        self.palram_ext.fill(0);
        self.rebuild_palette();
        self.work_ram.fill(0);
        self.spriteram.fill(0);
        self.sprite_buf.fill(0);
        self.scroll_x = [0; 2];
        self.scroll_y = [0; 2];
        self.screen_layout = false;
        self.chon = true;
        self.bgon = true;
        self.objon = true;
        self.flip_screen = false;
        self.irq_pending = false;
        self.mcu.reset();
        self.sound.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SCREEN_W, height: SCREEN_H, rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.sound.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"BLKT", 1, |io, _| {
            self.main_cpu.state(io);
            self.main_bank.state(io);
            self.scrollram.state(io);
            self.scroll_bank.state(io);
            self.txvideoram.state(io);
            self.palram.state(io);
            self.palram_ext.state(io);
            self.work_ram.state(io);
            self.spriteram.state(io);
            self.sprite_buf.state(io);
            self.scroll_x.state(io);
            self.scroll_y.state(io);
            self.screen_layout.state(io);
            self.chon.state(io);
            self.bgon.state(io);
            self.objon.state(io);
            self.flip_screen.state(io);
            self.irq_pending.state(io);
            self.mcu.state(io);
            self.sound.state(io);
            if io.loading() {
                self.rebuild_palette();
            }
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram)
    }
}

/// Constructs a Capcom Black Tiger arcade board driver from a loaded ROM set.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let shortname = rom_set.desc.shortname;
    let main_rom = rom_set
        .region("maincpu")
        .ok_or_else(|| "blktiger: missing maincpu region".to_string())?
        .to_vec();
    let mut audio_rom = rom_set
        .region("audiocpu")
        .ok_or_else(|| "blktiger: missing audiocpu region".to_string())?
        .to_vec();
    if shortname == "blktigerb3" {
        unscramble_blktigerb3_audio(&mut audio_rom);
    }

    let chars_rom =
        rom_set.region("chars").ok_or_else(|| "blktiger: missing chars region".to_string())?;
    let tiles_rom =
        rom_set.region("tiles").ok_or_else(|| "blktiger: missing tiles region".to_string())?;
    let sprites_rom =
        rom_set.region("sprites").ok_or_else(|| "blktiger: missing sprites region".to_string())?;

    let chars = DecodedGfx::decode_count(
        chars_rom,
        &GfxLayout {
            width: 8,
            height: 8,
            plane_offsets: &CHAR_PLANES,
            x_offsets: &CHAR_X,
            y_offsets: &CHAR_Y,
            char_increment: 16 * 8,
        },
        chars_rom.len() / 16,
    );

    let tile_half_bits = (tiles_rom.len() / 2) * 8;
    let tile_planes = [tile_half_bits + 4, tile_half_bits, 4, 0];
    let tiles = DecodedGfx::decode_count(
        tiles_rom,
        &GfxLayout {
            width: 16,
            height: 16,
            plane_offsets: &tile_planes,
            x_offsets: &SPRITE_X,
            y_offsets: &SPRITE_Y,
            char_increment: 32 * 16,
        },
        (tiles_rom.len() / 2) / 64,
    );

    let spr_half_bits = (sprites_rom.len() / 2) * 8;
    let spr_planes = [spr_half_bits + 4, spr_half_bits, 4, 0];
    let sprites = DecodedGfx::decode_count(
        sprites_rom,
        &GfxLayout {
            width: 16,
            height: 16,
            plane_offsets: &spr_planes,
            x_offsets: &SPRITE_X,
            y_offsets: &SPRITE_Y,
            char_increment: 32 * 16,
        },
        (sprites_rom.len() / 2) / 64,
    );

    let mcu_rom = if matches!(shortname, "blktiger" | "blktigera" | "blkdrgon") {
        rom_set.region("mcu").map(|r| r.to_vec())
    } else {
        None
    };

    let sound = OpnSoundBoard::new(
        audio_rom,
        OpnSoundConfig {
            cpu_clock_hz: SOUND_CLOCK_HZ,
            ym_clock_hz: YM_CLOCK_HZ,
            refresh_hz: REFRESH_HZ,
            map_kind: OpnMapKind::Standard,
            irq_mode: OpnIrqMode::Ym1Timer,
            ym_readable: true,
            avengers_ack: false,
            gain_q8: 256,
        },
    );

    let mut driver = BlktigerDriver {
        desc: rom_set.desc,
        config: *config,
        main_rom,
        chars,
        tiles,
        sprites,
        main_cpu: crate::z80::power_on(),
        main_bank: 0,
        scrollram: [0; 0x4000],
        scroll_bank: 0,
        txvideoram: [0; 0x800],
        palram: [0; 0x400],
        palram_ext: [0; 0x400],
        palette: Palette::new(1024),
        work_ram: [0; 0x1E00],
        spriteram: [0; 0x200],
        sprite_buf: [0; 0x200],
        scroll_x: [0; 2],
        scroll_y: [0; 2],
        screen_layout: false,
        chon: true,
        bgon: true,
        objon: true,
        flip_screen: false,
        irq_pending: false,
        mcu: BlktigerMcuState::new(mcu_rom),
        sound,
        fb: Framebuffer::new(SCREEN_W, SCREEN_H),
    };
    driver.reset();
    Ok(Box::new(driver))
}
