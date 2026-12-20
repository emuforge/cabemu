//! Nichibutsu Mag Max (`magmax`, `magmaxa`, 1985) arcade board driver.
//!
//! Hardware architecture:
//! - Main CPU: Motorola MC68000 @ 8 MHz (`16 MHz / 2`), VBlank IRQ 1 (cleared by
//!   writes to `0x03001E..=0x03001F`).
//! - Audio CPU: Zilog Z80 @ 2.5 MHz (`20 MHz / 8`), maskable IRQ driven by the
//!   pending sound latch (cleared by read/write at `0x4000..=0x5FFF`), plus a
//!   74LS74 scanline timer toggled on scanlines 64 and 192.
//! - Sound chips: 3x General Instrument AY-3-8910 @ 1.25 MHz (`20 MHz / 16`),
//!   routed through four analog post-amplifiers whose 2x gain switches are
//!   controlled by AY #0 Port A bits `0..=3`.
//! - Video: `256 x 224` visible (`Orientation::Horizontal`, `60 Hz`), PROM-driven
//!   perspective surface/underground background layer (`user1` + `user2`), 64 16x16
//!   sprites with priority-over-sprite background pass, and 32x32 8x8 foreground
//!   text layer.
//!
//! Derived from audited MAME `mame0289` (`src/mame/nichibutsu/magmax.cpp`,
//! BSD-3-Clause, Takahiro Nogi).
#![forbid(unsafe_code)]

use cab_rom::{LoadedRomSet, Orientation, RomEntry, RomRegionDesc, RomSetDesc, ScreenSpec};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_state::{StateIo, Stateful};
use forge_ym2149::Ym2149;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{
    DcBlocker, decode_8x8_4bpp_lsb, decode_16x16_split_sprites, pal4bit, read_be_u16, rom, rom_b16,
    write_u16_hi, write_u16_lo,
};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Nichibutsu Mag Max hardware.
pub const DRIVER_ID: &str = "magmax";

const SCREEN_W: usize = 256;
const SCREEN_H: usize = 224;
const VIS_Y0: usize = 16;
const TOTAL_LINES: usize = 256;
const REFRESH_HZ: f64 = 60.0;

const M68K_CLOCK_HZ: u64 = 8_000_000;
const Z80_CLOCK_HZ: u64 = 2_500_000;
const AY_CLOCK_HZ: u64 = 1_250_000;
// Step AY chips at 44,100 Hz native output cadence via exact rational accumulator.
const AY_SAMPLES_PER_FRAME: usize = 735; // 44100 / 60

/// 4-bit AY-3-8910 DAC curve (matches `forge-ym2149` 3 dB/step logarithmic table).
const AY_DAC_LEVELS: [f32; 16] = [
    0.0,
    0.009_994_66,
    0.014_450_3,
    0.021_057_45,
    0.030_701_15,
    0.045_548_18,
    0.064_499_88,
    0.107_362_48,
    0.126_588_85,
    0.204_989_7,
    0.292_210_27,
    0.372_838_94,
    0.492_530_7,
    0.635_324_6,
    0.805_584_8,
    1.0,
];

/// Constructs a Mag Max board driver instance.
///
/// # Errors
/// Returns an error if any required ROM region is missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(MagmaxBoard::new(rom_set, config)?))
}

struct MagmaxState {
    // Immutable ROMs and decoded tables.
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    rom18b: Vec<u8>,
    prom_tab: [u32; 256],
    chars: Vec<u8>,
    char_count: usize,
    sprites: Vec<u8>,
    sprite_count: usize,
    palette_rgb: [[u8; 4]; 256],
    sprite_ctab: [u8; 256],

    // Main 68000 RAM and video registers.
    wram: Vec<u8>,       // 0x018000..=0x018FFF (4 KiB)
    videoram: Vec<u16>,  // 0x020000..=0x0207FF (1024 words)
    spriteram: Vec<u16>, // 0x028000..=0x0281FF (256 words)
    vreg: u16,
    scroll_x: u16,
    scroll_y: u16,
    m68k_irq1: bool,

    // Audio subsystem state.
    audio_ram: Vec<u8>, // 0x6000..=0x67FF (2 KiB)
    soundlatch: u8,
    soundlatch_pending: bool,
    ls74_clr: u8,
    ls74_q: u8,
    gain_control: u8,
    ay_addr: [u8; 3],
    ay: [Ym2149; 3],
    ay_clk_rem: u64,
    dc_blocker: DcBlocker,
    audio_buf: Vec<i16>,
    render_audio_now: bool,

    // Live inputs & configuration.
    input: FrameInput,
    cfg: DriverConfig,
}

impl MagmaxState {
    fn reset(&mut self) {
        self.wram.fill(0);
        self.videoram.fill(0);
        self.spriteram.fill(0);
        self.vreg = 0;
        self.scroll_x = 0;
        self.scroll_y = 0;
        self.m68k_irq1 = false;
        self.audio_ram.fill(0);
        self.soundlatch = 0;
        self.soundlatch_pending = false;
        self.ls74_clr = 0;
        self.ls74_q = 0;
        self.gain_control = 0;
        self.ay_addr = [0; 3];
        self.ay = [Ym2149::ay38910(), Ym2149::ay38910(), Ym2149::ay38910()];
        self.ay_clk_rem = 0;
        self.dc_blocker.reset();
        self.audio_buf.clear();
    }

    #[inline]
    fn port_p1(&self) -> u8 {
        let p = self.input.pads[0];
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
        v
    }

    #[inline]
    fn port_p2(&self) -> u8 {
        let p = self.input.pads[1];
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
        v
    }

    #[inline]
    fn port_system(&self) -> u8 {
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
        if p1.has(ArcadePad::SERVICE) {
            v &= !0x10;
        }
        if self.input.service_active || p1.has(ArcadePad::TEST) {
            v &= !0x20;
        }
        v
    }

    #[inline]
    fn port_dsw(&self) -> u16 {
        // Default DIPs from MAME magmax.cpp:
        // SW1 (low byte): 3 lives (0x03), 30k/80k/50k+ (0x0C), demo sounds ON (0x10),
        // upright (0x00), unused high (0xC0) => 0xDF.
        // SW2 (high byte): 1C/1C (0x03), Coin B 1C/3C (0x0C), Easy (0x10),
        // flip off (0x20), unused (0x40), debug off (0x80) => 0xFF.
        let mut sw1 = if self.input.dip_a != 0 { self.input.dip_a } else { 0xDF };
        let mut sw2 = if self.input.dip_b != 0 { self.input.dip_b } else { 0xFF };
        if self.cfg.free_play {
            sw2 &= !0x03;
        }
        match self.cfg.difficulty {
            Difficulty::Default => {}
            Difficulty::Easiest | Difficulty::Easy | Difficulty::Normal => sw2 |= 0x10,
            Difficulty::Hard | Difficulty::Hardest => sw2 &= !0x10,
        }
        sw1 &= !0x20; // keep upright unless explicitly flipped via DIP
        (u16::from(sw2) << 8) | u16::from(sw1)
    }

    fn write_ay(&mut self, chip: usize, is_data: bool, val: u8) {
        if !is_data {
            self.ay_addr[chip] = val & 0x0F;
        } else {
            let reg = self.ay_addr[chip];
            self.ay[chip].write(reg, val);
            if chip == 0 {
                if reg == 14 {
                    self.gain_control = val & 0x0F;
                } else if reg == 15 {
                    self.ls74_clr = val & 1;
                    self.ls74_q &= self.ls74_clr;
                }
            }
        }
    }

    fn step_ay_samples(&mut self, count: usize) {
        for _ in 0..count {
            let num = self.ay_clk_rem + AY_CLOCK_HZ;
            let clocks = (num / u64::from(DEFAULT_SAMPLE_RATE)) as u32;
            self.ay_clk_rem = num % u64::from(DEFAULT_SAMPLE_RATE);
            for ay in &mut self.ay {
                ay.clock_many(clocks);
            }
            if self.render_audio_now {
                let s = self.mix_ay_sample();
                self.audio_buf.push(s);
            }
        }
    }

    #[inline]
    fn ay_ch_level(&self, chip: usize, ch: usize) -> f32 {
        AY_DAC_LEVELS[usize::from(self.ay[chip].channel(ch) & 0x0F)]
    }

    fn mix_ay_sample(&mut self) -> i16 {
        // 4 amplifier groups with AY0 Port A gain switches (bits 0..=3):
        // amp0: AY0 ChA, gain 10.0 / 5.0
        // amp1: AY0 ChB + AY0 ChC + AY1 ChA + AY1 ChB, gain 4.545 / 2.273
        // amp2: AY1 ChC + AY2 ChA, gain 4.545 / 2.273
        // amp3: AY2 ChB + AY2 ChC, gain 4.545 / 2.273
        let g = self.gain_control;
        let a0 = self.ay_ch_level(0, 0) * if (g & 0x01) != 0 { 10.0 } else { 5.0 };
        let a1 = (self.ay_ch_level(0, 1)
            + self.ay_ch_level(0, 2)
            + self.ay_ch_level(1, 0)
            + self.ay_ch_level(1, 1))
            * if (g & 0x02) != 0 { 4.545_454 } else { 2.272_727 };
        let a2 = (self.ay_ch_level(1, 2) + self.ay_ch_level(2, 0))
            * if (g & 0x04) != 0 { 4.545_454 } else { 2.272_727 };
        let a3 = (self.ay_ch_level(2, 1) + self.ay_ch_level(2, 2))
            * if (g & 0x08) != 0 { 4.545_454 } else { 2.272_727 };

        let mixed = ((a0 + a1 + a2 + a3) / 16.545_454) * 14_000.0;
        self.dc_blocker.process(mixed as i32)
    }

    fn render(&self, fb: &mut Framebuffer, prio_bg: &mut [u16]) {
        let flip = (self.vreg & 0x04) != 0;
        let bg_disable = (self.vreg & 0x40) != 0;
        let rgba = fb.rgba_mut();

        prio_bg.fill(0);

        if bg_disable {
            let black = self.palette_rgb[0];
            for px in rgba.as_chunks_mut::<4>().0 {
                *px = black;
            }
        } else {
            let scroll_h = u32::from(self.scroll_x & 0x3FFF);
            let scroll_v = u32::from(self.scroll_y & 0x00FF);

            for v in VIS_Y0..(VIS_Y0 + SCREEN_H) {
                let sv = scroll_v + v as u32;
                let map_v_scr_100 = sv & 0x100;
                let mut rom18d_addr = (sv & 0xF8) + (map_v_scr_100 << 5);
                let mut rom15f_addr = ((sv & 0x07) << 2) + (map_v_scr_100 << 5);
                let map_v_scr_1fe_6 = (sv & 0x1FE) << 6;
                let pen_base = 0x20 + (map_v_scr_100 >> 1);

                let dst_y = if flip { 255 - v } else { v };
                if !(VIS_Y0..VIS_Y0 + SCREEN_H).contains(&dst_y) {
                    continue;
                }
                let row_y = dst_y - VIS_Y0;

                for h in 0..SCREEN_W {
                    let mut ls283 = scroll_h.wrapping_add(h as u32);
                    if map_v_scr_100 == 0 {
                        if (h & 0x80) != 0 {
                            let idx = (map_v_scr_1fe_6 as usize + (h ^ 0xFF)) & 0xFFFF;
                            ls283 = ls283.wrapping_add(u32::from(self.rom18b[idx] ^ 0xFF));
                        } else {
                            let idx = (map_v_scr_1fe_6 as usize + h) & 0xFFFF;
                            ls283 = ls283
                                .wrapping_add(u32::from(self.rom18b[idx]))
                                .wrapping_add(0xFF01);
                        }
                    }

                    let prom_data = self.prom_tab[((ls283 >> 6) & 0xFF) as usize];

                    rom18d_addr &= 0x20F8;
                    rom18d_addr =
                        rom18d_addr.wrapping_add((prom_data & 0x1F00) + ((ls283 & 0x38) >> 3));

                    rom15f_addr &= 0x201C;
                    let r18 = self.rom18b[(0x4000 + rom18d_addr as usize) & 0xFFFF];
                    rom15f_addr = rom15f_addr
                        .wrapping_add((u32::from(r18) << 5) + ((ls283 & 0x06) >> 1))
                        .wrapping_add(prom_data & 0x4000);

                    let graph_color = prom_data & 0x0070;
                    let mut graph_data =
                        u32::from(self.rom18b[(0x8000 + rom15f_addr as usize) & 0xFFFF]);
                    if (ls283 & 1) != 0 {
                        graph_data >>= 4;
                    }
                    graph_data &= 0x0F;

                    let color_idx = ((pen_base + graph_color + graph_data) & 0xFF) as usize;
                    let dst_x = if flip { SCREEN_W - 1 - h } else { h };
                    let off = (row_y * SCREEN_W + dst_x) * 4;
                    rgba[off..off + 4].copy_from_slice(&self.palette_rgb[color_idx]);

                    if map_v_scr_100 != 0 && (graph_data & 0x0C) == 0x0C {
                        prio_bg[(v - VIS_Y0) * SCREEN_W + h] = (color_idx as u16) | 0x0100;
                    }
                }
            }
        }

        // Sprites (64 entries * 4 words).
        let bank_add = usize::from((self.vreg & 0x30) * 8);
        for offs in (0..self.spriteram.len()).step_by(4) {
            let raw_y = self.spriteram[offs] & 0xFF;
            if raw_y == 0 {
                continue;
            }
            let mut code = usize::from(self.spriteram[offs + 1] & 0xFF);
            let attr = self.spriteram[offs + 2] & 0xFF;
            let color = usize::from((attr & 0xF0) >> 4);
            let mut flipx = (attr & 0x04) != 0;
            let mut flipy = (attr & 0x08) != 0;

            let mut sx =
                i32::from(self.spriteram[offs + 3] & 0xFF) - 0x80 + 0x100 * i32::from(attr & 1);
            let mut sy = 239 - i32::from(raw_y);

            if flip {
                sx = 255 - 16 - sx;
                sy = 239 - sy;
                flipx = !flipx;
                flipy = !flipy;
            }

            if (code & 0x80) != 0 {
                code += bank_add;
            }
            if self.sprite_count == 0 {
                continue;
            }
            let tile = &self.sprites[(code % self.sprite_count) * 256..][..256];
            let ctab_base = color * 16;

            for ty in 0..16 {
                let py = sy + ty as i32 - VIS_Y0 as i32;
                if py < 0 || py >= SCREEN_H as i32 {
                    continue;
                }
                let src_y = if flipy { 15 - ty } else { ty };
                let src_row = src_y * 16;
                let dst_row = (py as usize) * SCREEN_W;
                for tx in 0..16 {
                    let px = sx + tx as i32;
                    if px < 0 || px >= SCREEN_W as i32 {
                        continue;
                    }
                    let src_x = if flipx { 15 - tx } else { tx };
                    let pen = usize::from(tile[src_row + src_x]);
                    let ctab = (self.sprite_ctab[(ctab_base + pen) & 0xFF] & 0x0F) | 0x10;
                    if ctab == 0x1F {
                        continue;
                    }
                    let off = (dst_row + px as usize) * 4;
                    rgba[off..off + 4].copy_from_slice(&self.palette_rgb[usize::from(ctab)]);
                }
            }
        }

        // Priority background-over-sprites pass.
        if !bg_disable {
            for y in 0..SCREEN_H {
                let sy = if flip { SCREEN_H - 1 - y } else { y };
                for x in 0..SCREEN_W {
                    let sx = if flip { SCREEN_W - 1 - x } else { x };
                    let entry = prio_bg[sy * SCREEN_W + sx];
                    if entry != 0 {
                        let off = (y * SCREEN_W + x) * 4;
                        rgba[off..off + 4]
                            .copy_from_slice(&self.palette_rgb[(entry & 0xFF) as usize]);
                    }
                }
            }
        }

        // Foreground 8x8 characters (32x32).
        if self.char_count > 0 {
            for offs in (0..1024).rev() {
                let code = usize::from(self.videoram[offs] & 0xFF);
                if code == 0 {
                    continue;
                }
                let mut sx = (offs % 32) as i32;
                let mut sy = (offs / 32) as i32;
                if flip {
                    sx = 31 - sx;
                    sy = 31 - sy;
                }
                let base_x = sx * 8;
                let base_y = sy * 8 - VIS_Y0 as i32;
                let tile = &self.chars[(code % self.char_count) * 64..][..64];
                for ty in 0..8 {
                    let py = base_y + ty as i32;
                    if py < 0 || py >= SCREEN_H as i32 {
                        continue;
                    }
                    let src_y = if flip { 7 - ty } else { ty };
                    let dst_row = (py as usize) * SCREEN_W;
                    for tx in 0..8 {
                        let px = base_x + tx as i32;
                        if px < 0 || px >= SCREEN_W as i32 {
                            continue;
                        }
                        let src_x = if flip { 7 - tx } else { tx };
                        let pen = tile[src_y * 8 + src_x];
                        if pen == 0x0F {
                            continue;
                        }
                        let off = (dst_row + px as usize) * 4;
                        rgba[off..off + 4].copy_from_slice(&self.palette_rgb[usize::from(pen)]);
                    }
                }
            }
        }
    }
}

struct MainBus<'a>(&'a mut MagmaxState);

impl M68kBus for MainBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let a = (addr & 0xFF_FFFF) as usize;
        match a {
            0x00_0000..=0x01_3FFF => self.0.main_rom.get(a).copied().unwrap_or(0xFF),
            0x01_8000..=0x01_8FFF => self.0.wram[a - 0x01_8000],
            0x02_0000..=0x02_07FF => {
                let w = self.0.videoram[(a - 0x02_0000) >> 1];
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0x02_8000..=0x02_81FF => {
                let w = self.0.spriteram[(a - 0x02_8000) >> 1];
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0x03_0000..=0x03_0001 => {
                if (a & 1) == 0 {
                    0xFF
                } else {
                    self.0.port_p1()
                }
            }
            0x03_0002..=0x03_0003 => {
                if (a & 1) == 0 {
                    0xFF
                } else {
                    self.0.port_p2()
                }
            }
            0x03_0004..=0x03_0005 => {
                if (a & 1) == 0 {
                    0xFF
                } else {
                    self.0.port_system()
                }
            }
            0x03_0006..=0x03_0007 => {
                let dsw = self.0.port_dsw();
                if (a & 1) == 0 { (dsw >> 8) as u8 } else { dsw as u8 }
            }
            _ => 0xFF,
        }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        let a = (addr & 0xFF_FFFE) as usize;
        match a {
            0x00_0000..=0x01_3FFE => read_be_u16(&self.0.main_rom, a),
            0x01_8000..=0x01_8FFE => read_be_u16(&self.0.wram, a - 0x01_8000),
            0x02_0000..=0x02_07FE => self.0.videoram[(a - 0x02_0000) >> 1],
            0x02_8000..=0x02_81FE => self.0.spriteram[(a - 0x02_8000) >> 1],
            0x03_0000 => 0xFF00 | u16::from(self.0.port_p1()),
            0x03_0002 => 0xFF00 | u16::from(self.0.port_p2()),
            0x03_0004 => 0xFF00 | u16::from(self.0.port_system()),
            0x03_0006 => self.0.port_dsw(),
            _ => 0xFFFF,
        }
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let a = (addr & 0xFF_FFFF) as usize;
        match a {
            0x01_8000..=0x01_8FFF => self.0.wram[a - 0x01_8000] = val,
            0x02_0000..=0x02_07FF => {
                let slot = &mut self.0.videoram[(a - 0x02_0000) >> 1];
                if (a & 1) == 0 {
                    write_u16_hi(slot, val);
                } else {
                    write_u16_lo(slot, val);
                }
            }
            0x02_8000..=0x02_81FF => {
                let slot = &mut self.0.spriteram[(a - 0x02_8000) >> 1];
                if (a & 1) == 0 {
                    write_u16_hi(slot, val);
                } else {
                    write_u16_lo(slot, val);
                }
            }
            0x03_0010 => write_u16_hi(&mut self.0.vreg, val),
            0x03_0011 => write_u16_lo(&mut self.0.vreg, val),
            0x03_0012 => write_u16_hi(&mut self.0.scroll_x, val),
            0x03_0013 => write_u16_lo(&mut self.0.scroll_x, val),
            0x03_0014 => write_u16_hi(&mut self.0.scroll_y, val),
            0x03_0015 => write_u16_lo(&mut self.0.scroll_y, val),
            0x03_001D => {
                self.0.soundlatch = val;
                self.0.soundlatch_pending = true;
            }
            0x03_001E..=0x03_001F => self.0.m68k_irq1 = false,
            _ => {}
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        let a = (addr & 0xFF_FFFE) as usize;
        match a {
            0x01_8000..=0x01_8FFE => {
                let off = a - 0x01_8000;
                self.0.wram[off] = (val >> 8) as u8;
                self.0.wram[off + 1] = val as u8;
            }
            0x02_0000..=0x02_07FE => self.0.videoram[(a - 0x02_0000) >> 1] = val,
            0x02_8000..=0x02_81FE => self.0.spriteram[(a - 0x02_8000) >> 1] = val,
            0x03_0010 => self.0.vreg = val,
            0x03_0012 => self.0.scroll_x = val,
            0x03_0014 => self.0.scroll_y = val,
            0x03_001C => {
                self.0.soundlatch = val as u8;
                self.0.soundlatch_pending = true;
            }
            0x03_001E => self.0.m68k_irq1 = false,
            _ => {}
        }
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if self.0.m68k_irq1 { 1 } else { 0 }
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.m68k_irq1 { at } else { u64::MAX }
    }

    fn write_may_affect_ipl(&self, addr: u32) -> bool {
        (addr & 0xFF_FFFE) == 0x03_001E
    }
}

struct AudioBus<'a>(&'a mut MagmaxState);

impl Z80Bus for AudioBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address & 0x7FFF);
        match a {
            0x0000..=0x3FFF => self.0.audio_rom.get(a).copied().unwrap_or(0xFF),
            0x4000..=0x5FFF => {
                self.0.soundlatch_pending = false;
                0
            }
            0x6000..=0x7FFF => self.0.audio_ram[a & 0x07FF],
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        let a = usize::from(address & 0x7FFF);
        match a {
            0x4000..=0x5FFF => self.0.soundlatch_pending = false,
            0x6000..=0x7FFF => self.0.audio_ram[a & 0x07FF] = value,
            _ => {}
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        match port & 0xFF {
            0x06 => (self.0.soundlatch << 1) | (self.0.ls74_q & 1),
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        match port & 0xFF {
            0x00 => self.0.write_ay(0, false, value),
            0x01 => self.0.write_ay(0, true, value),
            0x02 => self.0.write_ay(1, false, value),
            0x03 => self.0.write_ay(1, true, value),
            0x04 => self.0.write_ay(2, false, value),
            0x05 => self.0.write_ay(2, true, value),
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.0.soundlatch_pending
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.soundlatch_pending { at } else { u64::MAX }
    }
}

/// Nichibutsu Mag Max arcade board driver.
pub struct MagmaxBoard {
    desc: &'static RomSetDesc,
    main_cpu: M68kCpu,
    audio_cpu: Z80Cpu,
    state: MagmaxState,
    fb: Framebuffer,
    prio_bg: Vec<u16>,
    mixer: AudioMixer,
    frame_count: u64,
    cpu_speed_percent: u32,
}

impl MagmaxBoard {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let audio_rom = rom_set.require_region("audiocpu")?.to_vec();
        let chars_raw = rom_set.require_region("chars")?;
        let sprites_raw = rom_set.require_region("sprites")?;
        let rom18b = rom_set.require_region("user1")?.to_vec();
        let prom14d = rom_set.require_region("user2")?;
        let proms = rom_set.require_region("proms")?;

        let (chars, char_count) = decode_8x8_4bpp_lsb(chars_raw);
        let (sprites, sprite_count) = decode_16x16_split_sprites(sprites_raw);

        let mut prom_tab = [0u32; 256];
        for (i, slot) in prom_tab.iter_mut().enumerate() {
            let hi = u32::from(prom14d.get(i).copied().unwrap_or(0));
            let lo = u32::from(prom14d.get(i + 0x100).copied().unwrap_or(0));
            let v = (hi << 4) + lo;
            *slot = ((v & 0x1F) << 8) | ((v & 0x10) << 10) | ((v & 0xE0) >> 1);
        }

        let mut palette_rgb = [[0, 0, 0, 0xFF]; 256];
        for (i, slot) in palette_rgb.iter_mut().enumerate() {
            let r = pal4bit(proms.get(i).copied().unwrap_or(0));
            let g = pal4bit(proms.get(i + 0x100).copied().unwrap_or(0));
            let b = pal4bit(proms.get(i + 0x200).copied().unwrap_or(0));
            *slot = [r, g, b, 0xFF];
        }

        let mut sprite_ctab = [0u8; 256];
        for (i, slot) in sprite_ctab.iter_mut().enumerate() {
            *slot = proms.get(0x300 + i).copied().unwrap_or(0);
        }

        let state = MagmaxState {
            main_rom,
            audio_rom,
            rom18b,
            prom_tab,
            chars,
            char_count,
            sprites,
            sprite_count,
            palette_rgb,
            sprite_ctab,
            wram: vec![0; 0x1000],
            videoram: vec![0; 1024],
            spriteram: vec![0; 256],
            vreg: 0,
            scroll_x: 0,
            scroll_y: 0,
            m68k_irq1: false,
            audio_ram: vec![0; 0x0800],
            soundlatch: 0,
            soundlatch_pending: false,
            ls74_clr: 0,
            ls74_q: 0,
            gain_control: 0,
            ay_addr: [0; 3],
            ay: [Ym2149::ay38910(), Ym2149::ay38910(), Ym2149::ay38910()],
            ay_clk_rem: 0,
            dc_blocker: DcBlocker::new(),
            audio_buf: Vec::with_capacity(AY_SAMPLES_PER_FRAME + 32),
            render_audio_now: true,
            input: FrameInput::default(),
            cfg: *config,
        };

        let mut board = Self {
            desc: rom_set.desc,
            main_cpu: M68kCpu::new(),
            audio_cpu: crate::z80::power_on(),
            state,
            fb: Framebuffer::new(SCREEN_W as u32, SCREEN_H as u32),
            prio_bg: vec![0; SCREEN_W * SCREEN_H],
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            frame_count: 0,
            cpu_speed_percent: config.cpu_speed_percent.clamp(50, 400),
        };
        board.reset();
        Ok(board)
    }
}

impl ArcadeDriver for MagmaxBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "MC68000 @ 8 MHz + Z80 @ 2.5 MHz + 3x AY-3-8910 @ 1.25 MHz (Nichibutsu Mag Max)".to_owned()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.input = *input;
        self.state.render_audio_now = render_audio;
        self.state.audio_buf.clear();

        let m68k_start = self.main_cpu.cycles();
        let z80_start = self.audio_cpu.cycles();
        let m68k_frame =
            ((u128::from(M68K_CLOCK_HZ) * u128::from(self.cpu_speed_percent)) / (60 * 100)) as u64;
        let z80_frame = Z80_CLOCK_HZ / 60;

        let mut samples_done = 0usize;
        for line in 0..TOTAL_LINES {
            if line == 64 || line == 192 {
                self.state.ls74_q = self.state.ls74_clr;
            }
            if line == VIS_Y0 + SCREEN_H {
                self.state.m68k_irq1 = true;
                self.main_cpu.invalidate_irq_cache();
            }

            let m68k_target = m68k_start + (m68k_frame * (line as u64 + 1)) / TOTAL_LINES as u64;
            let z80_target = z80_start + (z80_frame * (line as u64 + 1)) / TOTAL_LINES as u64;

            {
                let mut mbus = MainBus(&mut self.state);
                self.main_cpu.run(&mut mbus, m68k_target);
            }
            {
                let mut abus = AudioBus(&mut self.state);
                self.audio_cpu.run(&mut abus, z80_target);
            }

            let target_samples = (AY_SAMPLES_PER_FRAME * (line + 1)) / TOTAL_LINES;
            let delta = target_samples.saturating_sub(samples_done);
            if delta > 0 {
                self.state.step_ay_samples(delta);
                samples_done = target_samples;
            }
        }

        if render_video {
            self.state.render(&mut self.fb, &mut self.prio_bg);
        }

        self.mixer.begin_frame(AY_SAMPLES_PER_FRAME);
        if render_audio {
            self.mixer.mix_resampled_mono(&self.state.audio_buf, 256);
        }
        self.mixer.finish_frame(false);
        self.frame_count = self.frame_count.wrapping_add(1);
    }

    fn reset(&mut self) {
        self.state.reset();
        self.mixer.reset();
        self.frame_count = 0;
        {
            let mut mbus = MainBus(&mut self.state);
            self.main_cpu.reset(&mut mbus);
        }
        self.audio_cpu.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.state.cfg = *config;
        self.cpu_speed_percent = config.cpu_speed_percent.clamp(50, 400);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"MAGM", 1, |io, _| {
            self.main_cpu.state(io);
            self.audio_cpu.state(io);
            self.state.wram.state(io);
            for w in &mut self.state.videoram {
                w.state(io);
            }
            for w in &mut self.state.spriteram {
                w.state(io);
            }
            self.state.vreg.state(io);
            self.state.scroll_x.state(io);
            self.state.scroll_y.state(io);
            self.state.m68k_irq1.state(io);
            self.state.audio_ram.state(io);
            self.state.soundlatch.state(io);
            self.state.soundlatch_pending.state(io);
            self.state.ls74_clr.state(io);
            self.state.ls74_q.state(io);
            self.state.gain_control.state(io);
            self.state.ay_addr.state(io);
            for ay in &mut self.state.ay {
                ay.state(io);
            }
            self.state.ay_clk_rem.state(io);
            self.state.dc_blocker.state(io);
            self.mixer.state(io);
            self.frame_count.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.state.wram)
    }
}

// ---------------------------------------------------------------------------
// ROM set manifests (`magmax`, `magmaxa`)
// ---------------------------------------------------------------------------

const MAGMAX_SCREEN: ScreenSpec = ScreenSpec {
    width: SCREEN_W as u32,
    height: SCREEN_H as u32,
    refresh_hz: REFRESH_HZ,
    orientation: Orientation::Horizontal,
};

static MAGMAX_MAIN: &[RomEntry] = &[
    rom_b16("1.3b", 0x00001, 0x4000, 0x3379_3CBB),
    rom_b16("6.3d", 0x00000, 0x4000, 0x677E_F450),
    rom_b16("2.5b", 0x08001, 0x4000, 0x1A0C_84DF),
    rom_b16("7.5d", 0x08000, 0x4000, 0x01C3_5E95),
    rom_b16("3.6b", 0x10001, 0x2000, 0xD06E_6CAE),
    rom_b16("8.6d", 0x10000, 0x2000, 0x790A_82BE),
];

static MAGMAXA_MAIN: &[RomEntry] = &[
    rom_b16("1.3b", 0x00001, 0x4000, 0xF112_B450),
    rom_b16("6.3d", 0x00000, 0x4000, 0x89A6_D9E3),
    rom_b16("2.5b", 0x08001, 0x4000, 0x5356_0842),
    rom_b16("7.5d", 0x08000, 0x4000, 0xE20C_2C05),
    rom_b16("3.6b", 0x10001, 0x2000, 0xA127_6B61),
    rom_b16("8.6d", 0x10000, 0x2000, 0xDA17_2797),
];

static MAGMAX_AUDIO: &[RomEntry] =
    &[rom("15.17b", 0x00000, 0x2000, 0x19E7_B983), rom("16.18b", 0x02000, 0x2000, 0x055E_3126)];

static MAGMAXA_AUDIO: &[RomEntry] =
    &[rom("15.17b", 0x00000, 0x2000, 0x5F20_16B7), rom("16.18b", 0x02000, 0x2000, 0x055E_3126)];

static MAGMAX_CHARS: &[RomEntry] = &[rom("23.15g", 0x00000, 0x2000, 0xA747_1DA2)];

static MAGMAX_SPRITES: &[RomEntry] = &[
    rom("17.3e", 0x00000, 0x2000, 0x8E30_5B2E),
    rom("18.5e", 0x02000, 0x2000, 0x14C5_5A60),
    rom("19.6e", 0x04000, 0x2000, 0xFA41_41D8),
    rom("20.3g", 0x08000, 0x2000, 0x6FA3_918B),
    rom("21.5g", 0x0A000, 0x2000, 0xDD52_EDA4),
    rom("22.6g", 0x0C000, 0x2000, 0x4AFC_98FF),
];

static MAGMAX_USER1: &[RomEntry] = &[
    rom_b16("4.18b", 0x00000, 0x2000, 0x1550_942E),
    rom_b16("5.20b", 0x00001, 0x2000, 0x3B93_017F),
    rom("9.18d", 0x04000, 0x2000, 0x9ECC_9AB8),
    rom("10.20d", 0x06000, 0x2000, 0xE2FF_7293),
    rom("11.15f", 0x08000, 0x2000, 0x91F3_EDB6),
    rom("12.17f", 0x0A000, 0x2000, 0x9977_1EFF),
    rom("13.18f", 0x0C000, 0x2000, 0x75F3_0159),
    rom("14.20f", 0x0E000, 0x2000, 0x96BA_BCBA),
];

static MAGMAX_USER2: &[RomEntry] =
    &[rom("mag_b.14d", 0x0000, 0x0100, 0xA0FB_7297), rom("mag_c.15d", 0x0100, 0x0100, 0xD84A_6F78)];

static MAGMAX_PROMS: &[RomEntry] = &[
    rom("mag_e.10f", 0x0000, 0x0100, 0x75E4_F06A),
    rom("mag_d.10e", 0x0100, 0x0100, 0x34B6_A6E3),
    rom("mag_a.10d", 0x0200, 0x0100, 0xA7EA_7718),
    rom("mag_g.2e", 0x0300, 0x0100, 0x830B_E358),
    rom("mag_f.13b", 0x0400, 0x0100, 0x4A6F_9A6D),
];

static MAGMAX_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x14000, fill_byte: 0, entries: MAGMAX_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0, entries: MAGMAX_AUDIO },
    RomRegionDesc { name: "chars", total_size: 0x02000, fill_byte: 0, entries: MAGMAX_CHARS },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0, entries: MAGMAX_SPRITES },
    RomRegionDesc { name: "user1", total_size: 0x10000, fill_byte: 0, entries: MAGMAX_USER1 },
    RomRegionDesc { name: "user2", total_size: 0x00200, fill_byte: 0, entries: MAGMAX_USER2 },
    RomRegionDesc { name: "proms", total_size: 0x00500, fill_byte: 0, entries: MAGMAX_PROMS },
];

static MAGMAXA_REGIONS: &[RomRegionDesc] = &[
    RomRegionDesc { name: "maincpu", total_size: 0x14000, fill_byte: 0, entries: MAGMAXA_MAIN },
    RomRegionDesc { name: "audiocpu", total_size: 0x10000, fill_byte: 0, entries: MAGMAXA_AUDIO },
    RomRegionDesc { name: "chars", total_size: 0x02000, fill_byte: 0, entries: MAGMAX_CHARS },
    RomRegionDesc { name: "sprites", total_size: 0x10000, fill_byte: 0, entries: MAGMAX_SPRITES },
    RomRegionDesc { name: "user1", total_size: 0x10000, fill_byte: 0, entries: MAGMAX_USER1 },
    RomRegionDesc { name: "user2", total_size: 0x00200, fill_byte: 0, entries: MAGMAX_USER2 },
    RomRegionDesc { name: "proms", total_size: 0x00500, fill_byte: 0, entries: MAGMAX_PROMS },
];

static MAGMAX_DESC: RomSetDesc = RomSetDesc {
    shortname: "magmax",
    parent: None,
    bios: None,
    description: "Mag Max (set 1)",
    year: "1985",
    manufacturer: "Nichibutsu",
    driver_id: DRIVER_ID,
    screen: MAGMAX_SCREEN,
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: MAGMAX_REGIONS,
};

static MAGMAXA_DESC: RomSetDesc = RomSetDesc {
    shortname: "magmaxa",
    parent: Some("magmax"),
    bios: None,
    description: "Mag Max (set 2)",
    year: "1985",
    manufacturer: "Nichibutsu",
    driver_id: DRIVER_ID,
    screen: MAGMAX_SCREEN,
    players: 2,
    buttons: 1,
    uses_pointer: false,
    uses_analog: false,
    regions: MAGMAXA_REGIONS,
};

/// All static ROM set manifests for the `magmax` board family.
pub static ROM_SETS: &[&RomSetDesc] = &[&MAGMAX_DESC, &MAGMAXA_DESC];
