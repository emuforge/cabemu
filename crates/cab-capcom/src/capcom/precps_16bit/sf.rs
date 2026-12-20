//! Capcom Street Fighter (`sf.cpp`, 1987) arcade board driver.
//!
//! Hardware:
//! - Main CPU: Motorola MC68000 @ 8.0 MHz
//! - Music CPU: Zilog Z80 @ 3.579545 MHz + Yamaha YM2151 @ 3.579545 MHz
//! - Voice CPU: Zilog Z80 @ 3.579545 MHz (ROM-only, banked) + 2x OKI MSM5205 (external VCK @ 8 kHz)
//! - Protection MCU (`sfua`, `sfj`, `sfw`): Intel i8751 @ 8.0 MHz (`forge-mcs51`)
//! - Video: 384x224 @ 60 Hz, dual 16x16 ROM-backed horizontal scrolling tilemaps,
//!   8x8 text layer, 16x16 / 32x32 sprites, and 1024-entry `xRGB444` palette.
//!
//! Derived from audited MAME `mame0289` (`src/mame/capcom/sf.cpp`, BSD-3-Clause).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{MSM5205, YM2151, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_mcs51::{Bus as Mcs51Bus, Cpu as Mcs51Cpu, Model as Mcs51Model};
use forge_msm5205::{BitWidth, Msm5205};
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::gfx::{decode_gfx_layout, decode_xrgb444, write_be_word_masked, write_u16_masked};
use super::manifests::find_rom_layout;
use super::rom_unpack::{require_unpacked, unpack_named};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Driver family identifier registered in `cab-drivers`.
pub const DRIVER_ID: &str = "sf";

const SCREEN_W: u32 = 384;
const SCREEN_H: u32 = 224;
const VIS_X0: i32 = 64;
const VIS_Y0: i32 = 16;

const M68K_CLOCK_HZ: u64 = 8_000_000;
const Z80_CLOCK_HZ: u64 = 3_579_545;
const MCU_MCYCLE_HZ: u64 = 666_667; // 8 MHz / 12
const SCANLINES_PER_FRAME: u32 = 256;
const FRAME_HZ: u64 = 60;
const AUDIO2_IRQ_HZ: u64 = 8_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(clippy::enum_variant_names)]
enum SfVariant {
    SfUs,
    SfJp,
    SfAn,
    SfProto,
}

impl SfVariant {
    fn from_shortname(name: &str) -> Self {
        match name {
            "sfua" | "sfj" | "sfw" => Self::SfJp,
            "sfan" | "sfjan" => Self::SfAn,
            "sfp" => Self::SfProto,
            _ => Self::SfUs,
        }
    }
}

/// Registry constructor for [`SfBoard`].
///
/// # Errors
/// Returns an error if required ROM regions cannot be unpacked.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(SfBoard::new(rom_set, config)?))
}

struct SfState {
    variant: SfVariant,
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    audio2_rom: Vec<u8>,
    prot_rom: Vec<u8>,
    tilerom: Vec<u8>,

    bg_tiles: Vec<u8>,
    bg_count: usize,
    fg_tiles: Vec<u8>,
    fg_count: usize,
    spr_tiles: Vec<u8>,
    spr_count: usize,
    tx_tiles: Vec<u8>,
    tx_count: usize,

    // Main 68000 RAMs.
    wram: Vec<u8>,       // 0xFF8000..=0xFFDFFF (24 KiB)
    objectram: Vec<u16>, // 0xFFE000..=0xFFFFFF (4096 words = 8 KiB)
    videoram: Vec<u16>,  // 0x800000..=0x800FFF (2048 words = 4 KiB)
    pal_raw: Vec<u16>,   // 0xB00000..=0xB007FF (1024 words)
    palette: Vec<[u8; 4]>,

    // Video registers.
    bgscroll: u16,
    fgscroll: u16,
    active: u8,

    // Audio subsystem.
    z80_ram: Vec<u8>,
    soundlatch: u8,
    audio2_bank: u8,
    ym2151: Ym2151,
    ym_cycle: u64,
    ym_buf: Vec<i16>,
    msm: [Msm5205; 2],
    msm_buf: [Vec<i16>; 2],
    audio1_nmi_pending: bool,
    audio2_irq_pending: bool,
    render_audio_now: bool,

    // Protection i8751 MCU (`SfJp`).
    prot_t0: bool,
    prot_int0: bool,
    prot_triggered: bool,

    // Main CPU VBlank interrupt latch.
    irq_vblank: bool,

    // Pneumatic button peak-pulse state (for `sfan`/`sfjan`/`sfp`).
    pneu_punch: [u8; 2],
    pneu_kick: [u8; 2],

    // Inputs & config.
    input: FrameInput,
    cfg: DriverConfig,
}

impl SfState {
    fn reset(&mut self) {
        self.wram.fill(0);
        self.objectram.fill(0);
        self.videoram.fill(0);
        self.pal_raw.fill(0);
        self.palette.fill([0, 0, 0, 0xFF]);
        self.bgscroll = 0;
        self.fgscroll = 0;
        self.active = 0;
        self.z80_ram.fill(0);
        self.soundlatch = 0;
        self.audio2_bank = 0;
        self.ym2151.reset();
        self.ym_cycle = 0;
        self.ym_buf.clear();
        for m in &mut self.msm {
            m.reset();
            m.set_bit_width(BitWidth::Bit4);
            m.set_s1_s2(true, true); // external VCK (SEX_4B)
        }
        self.msm_buf[0].clear();
        self.msm_buf[1].clear();
        self.audio1_nmi_pending = false;
        self.audio2_irq_pending = false;
        self.prot_t0 = false;
        self.prot_int0 = false;
        self.prot_triggered = false;
        self.irq_vblank = false;
        self.pneu_punch = [0; 2];
        self.pneu_kick = [0; 2];
    }

    fn catch_up_ym2151(&mut self, z80_at: u64) {
        if self.render_audio_now {
            while self.ym_cycle + 64 <= z80_at {
                self.ym_cycle += 64;
                let (l, r) = self.ym2151.step_sample();
                self.ym_buf.push(l);
                self.ym_buf.push(r);
            }
        } else if z80_at >= self.ym_cycle + 64 {
            let steps = (z80_at - self.ym_cycle) / 64;
            self.ym_cycle += steps * 64;
            self.ym2151.step_timers_only(steps as u32);
        }
    }

    fn update_pneumatic(&mut self) {
        for p in 0..2 {
            let pad = self.input.pads[p];
            let target_p = if pad.has(ArcadePad::BTN3) {
                0xFE
            } else if pad.has(ArcadePad::BTN2) {
                0xE0
            } else if pad.has(ArcadePad::BTN1) {
                0x50
            } else {
                0x00
            };
            let target_k = if pad.has(ArcadePad::BTN6) {
                0xFE
            } else if pad.has(ArcadePad::BTN5) {
                0xE0
            } else if pad.has(ArcadePad::BTN4) {
                0x50
            } else {
                0x00
            };
            // Ramp up quickly on hold and decay on release so pneumatic latch triggers cleanly.
            self.pneu_punch[p] = if target_p > 0 {
                self.pneu_punch[p].saturating_add(48).min(target_p)
            } else {
                self.pneu_punch[p].saturating_sub(64)
            };
            self.pneu_kick[p] = if target_k > 0 {
                self.pneu_kick[p].saturating_add(48).min(target_k)
            } else {
                self.pneu_kick[p].saturating_sub(64)
            };
        }
    }

    fn read_in0(&self) -> u16 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut v = 0xFFFFu16;
        if p1.has(ArcadePad::COIN) {
            v &= !0x0001;
        }
        if p2.has(ArcadePad::COIN) {
            v &= !0x0002;
        }
        if self.variant == SfVariant::SfUs {
            if p1.has(ArcadePad::BTN6) {
                v &= !0x0004;
            }
            if p2.has(ArcadePad::BTN6) {
                v &= !0x0100;
            }
            if p1.has(ArcadePad::BTN3) {
                v &= !0x0200;
            }
            if p2.has(ArcadePad::BTN3) {
                v &= !0x0400;
            }
        }
        v
    }

    fn read_in1(&self) -> u16 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut v = 0xFFFFu16;
        if p1.has(ArcadePad::RIGHT) {
            v &= !0x0001;
        }
        if p1.has(ArcadePad::LEFT) {
            v &= !0x0002;
        }
        if p1.has(ArcadePad::DOWN) {
            v &= !0x0004;
        }
        if p1.has(ArcadePad::UP) {
            v &= !0x0008;
        }
        match self.variant {
            SfVariant::SfUs => {
                if p1.has(ArcadePad::BTN1) {
                    v &= !0x0010;
                }
                if p1.has(ArcadePad::BTN2) {
                    v &= !0x0020;
                }
                if p1.has(ArcadePad::BTN4) {
                    v &= !0x0040;
                }
                if p1.has(ArcadePad::BTN5) {
                    v &= !0x0080;
                }
                if p2.has(ArcadePad::RIGHT) {
                    v &= !0x0100;
                }
                if p2.has(ArcadePad::LEFT) {
                    v &= !0x0200;
                }
                if p2.has(ArcadePad::DOWN) {
                    v &= !0x0400;
                }
                if p2.has(ArcadePad::UP) {
                    v &= !0x0800;
                }
                if p2.has(ArcadePad::BTN1) {
                    v &= !0x1000;
                }
                if p2.has(ArcadePad::BTN2) {
                    v &= !0x2000;
                }
                if p2.has(ArcadePad::BTN4) {
                    v &= !0x4000;
                }
                if p2.has(ArcadePad::BTN5) {
                    v &= !0x8000;
                }
            }
            SfVariant::SfJp => {
                if p1.has(ArcadePad::BTN1) {
                    v &= !0x0100;
                }
                if p1.has(ArcadePad::BTN2) {
                    v &= !0x0200;
                }
                if p1.has(ArcadePad::BTN3) {
                    v &= !0x0400;
                }
                if p1.has(ArcadePad::BTN4) {
                    v &= !0x1000;
                }
                if p1.has(ArcadePad::BTN5) {
                    v &= !0x2000;
                }
                if p1.has(ArcadePad::BTN6) {
                    v &= !0x4000;
                }
            }
            SfVariant::SfAn | SfVariant::SfProto => {
                if p2.has(ArcadePad::RIGHT) {
                    v &= !0x0100;
                }
                if p2.has(ArcadePad::LEFT) {
                    v &= !0x0200;
                }
                if p2.has(ArcadePad::DOWN) {
                    v &= !0x0400;
                }
                if p2.has(ArcadePad::UP) {
                    v &= !0x0800;
                }
            }
        }
        v
    }

    fn read_in2_jp(&self) -> u16 {
        let p2 = self.input.pads[1];
        let mut v = 0xFFFFu16;
        if p2.has(ArcadePad::RIGHT) {
            v &= !0x0001;
        }
        if p2.has(ArcadePad::LEFT) {
            v &= !0x0002;
        }
        if p2.has(ArcadePad::DOWN) {
            v &= !0x0004;
        }
        if p2.has(ArcadePad::UP) {
            v &= !0x0008;
        }
        if p2.has(ArcadePad::BTN1) {
            v &= !0x0100;
        }
        if p2.has(ArcadePad::BTN2) {
            v &= !0x0200;
        }
        if p2.has(ArcadePad::BTN3) {
            v &= !0x0400;
        }
        if p2.has(ArcadePad::BTN4) {
            v &= !0x1000;
        }
        if p2.has(ArcadePad::BTN5) {
            v &= !0x2000;
        }
        if p2.has(ArcadePad::BTN6) {
            v &= !0x4000;
        }
        v
    }

    fn read_system(&self) -> u16 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        // Bit 7 is ACTIVE_HIGH ("Freeze"): MUST default to 0!
        let mut v = 0xFF7Fu16;
        if p1.has(ArcadePad::START) {
            v &= !0x0001;
        }
        if p2.has(ArcadePad::START) {
            v &= !0x0002;
        }
        if p1.has(ArcadePad::SERVICE) || p2.has(ArcadePad::SERVICE) {
            v &= !0x0004;
        }
        v
    }

    fn read_dsw1(&self) -> u16 {
        // Default: Demo_Sounds on (bit 13 = 0), everything else 1 -> 0xDFFF.
        let mut v = 0xDFFFu16;
        if self.cfg.dip_a != 0 {
            v ^= u16::from(self.cfg.dip_a);
        }
        if self.input.service_active || self.input.pads[0].has(ArcadePad::TEST) {
            v &= !0x8000;
        }
        v
    }

    fn read_dsw2(&self) -> u16 {
        let mut v = 0xFFFFu16;
        if self.cfg.dip_b != 0 {
            v ^= u16::from(self.cfg.dip_b);
        }
        match self.cfg.difficulty {
            Difficulty::Default => {}
            Difficulty::Easiest | Difficulty::Easy => v = (v & !0x0060) | 0x0040,
            Difficulty::Normal => v |= 0x0060,
            Difficulty::Hard => v = (v & !0x0060) | 0x0020,
            Difficulty::Hardest => v &= !0x0060,
        }
        v
    }

    fn read_m68k_word(&self, addr: u32) -> u16 {
        let a = addr & 0x00FF_FFFE;
        match a {
            0x000000..=0x04FFFF => {
                let i = a as usize;
                if i + 1 < self.main_rom.len() {
                    u16::from_be_bytes([self.main_rom[i], self.main_rom[i + 1]])
                } else {
                    0xFFFF
                }
            }
            0x800000..=0x800FFF => self.videoram[((a - 0x800000) / 2) as usize],
            0xB00000..=0xB007FF => self.pal_raw[((a - 0xB00000) / 2) as usize],
            0xC00000..=0xC00001 => self.read_in0(),
            0xC00002..=0xC00003 => self.read_in1(),
            0xC00004..=0xC00005 => match self.variant {
                SfVariant::SfJp => self.read_in2_jp(),
                SfVariant::SfAn | SfVariant::SfProto => {
                    (u16::from(self.pneu_punch[1]) << 8) | u16::from(self.pneu_punch[0])
                }
                SfVariant::SfUs => 0xFFFF,
            },
            0xC00006..=0xC00007 => match self.variant {
                SfVariant::SfAn | SfVariant::SfProto => {
                    (u16::from(self.pneu_kick[1]) << 8) | u16::from(self.pneu_kick[0])
                }
                _ => 0xFFFF,
            },
            0xC00008..=0xC00009 => self.read_dsw1(),
            0xC0000A..=0xC0000B => self.read_dsw2(),
            0xC0000C..=0xC0000D => self.read_system(),
            0xFF8000..=0xFFDFFF => {
                let i = (a - 0xFF8000) as usize;
                u16::from_be_bytes([self.wram[i], self.wram[i + 1]])
            }
            0xFFE000..=0xFFFFFF => self.objectram[((a - 0xFFE000) / 2) as usize],
            _ => 0xFFFF,
        }
    }

    fn write_m68k_word(&mut self, addr: u32, val: u16, mask: u16) {
        let a = addr & 0x00FF_FFFE;
        match a {
            0x800000..=0x800FFF => {
                let idx = ((a - 0x800000) / 2) as usize;
                write_u16_masked(&mut self.videoram[idx], val, mask);
            }
            0xB00000..=0xB007FF => {
                let idx = ((a - 0xB00000) / 2) as usize;
                write_u16_masked(&mut self.pal_raw[idx], val, mask);
                self.palette[idx] = decode_xrgb444(self.pal_raw[idx]);
            }
            0xC00010..=0xC00011 => {
                // coin_w (odd byte)
            }
            0xC00014..=0xC00015 => {
                write_u16_masked(&mut self.fgscroll, val, mask);
            }
            0xC00018..=0xC00019 => {
                write_u16_masked(&mut self.bgscroll, val, mask);
            }
            0xC0001A..=0xC0001B => {
                if (mask & 0x00FF) != 0 {
                    self.active = (val & 0xFF) as u8;
                }
            }
            0xC0001C..=0xC0001D => {
                if (mask & 0x00FF) != 0 {
                    self.soundlatch = (val & 0xFF) as u8;
                    self.audio1_nmi_pending = true;
                }
            }
            0xC0001E..=0xC0001F if self.variant == SfVariant::SfJp => {
                self.prot_int0 = true;
                self.prot_triggered = true;
            }
            0xFF8000..=0xFFDFFF => {
                let i = (a - 0xFF8000) as usize;
                write_be_word_masked(&mut self.wram, i, val, mask);
            }
            0xFFE000..=0xFFFFFF => {
                let idx = ((a - 0xFFE000) / 2) as usize;
                write_u16_masked(&mut self.objectram[idx], val, mask);
            }
            _ => {}
        }
    }

    fn read_m68k_byte_raw(&self, addr: u32) -> u8 {
        let w = self.read_m68k_word(addr & !1);
        if (addr & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
    }

    fn write_m68k_byte_raw(&mut self, addr: u32, val: u8) {
        if (addr & 1) == 0 {
            self.write_m68k_word(addr & !1, u16::from(val) << 8, 0xFF00);
        } else {
            self.write_m68k_word(addr & !1, u16::from(val), 0x00FF);
        }
    }

    #[inline]
    const fn invert_sprite_code(nb: usize) -> usize {
        const DELTA: [usize; 4] = [0x00, 0x18, 0x18, 0x00];
        nb ^ DELTA[(nb >> 3) & 3]
    }

    fn render_frame(&self, fb: &mut Framebuffer) {
        let rgba = fb.rgba_mut();
        let flip = (self.active & 0x04) != 0;

        if (self.active & 0x20) != 0 {
            self.draw_rom_tilemap(rgba, false);
        } else {
            let c0 = self.palette[0];
            for px in rgba.as_chunks_mut::<4>().0 {
                *px = c0;
            }
        }

        if (self.active & 0x40) != 0 {
            self.draw_rom_tilemap(rgba, true);
        }

        if (self.active & 0x80) != 0 {
            self.draw_sprites(rgba, flip);
        }

        if (self.active & 0x08) != 0 {
            self.draw_tx(rgba);
        }

        if flip {
            rgba.as_chunks_mut::<4>().0.reverse();
        }
    }

    fn draw_rom_tilemap(&self, rgba: &mut [u8], is_fg: bool) {
        let (tiles, count, rom_off, pal_base, scroll_x) = if is_fg {
            (&self.fg_tiles, self.fg_count, 0x20000usize, 256usize, i32::from(self.fgscroll))
        } else {
            (&self.bg_tiles, self.bg_count, 0usize, 0usize, i32::from(self.bgscroll))
        };
        if count == 0 || self.tilerom.len() < rom_off + 0x20000 {
            return;
        }
        for y in 0..SCREEN_H as i32 {
            let map_y = (y + VIS_Y0) & 255;
            let ty = (map_y >> 4) as usize;
            let py = (map_y & 15) as usize;
            let dst_row = (y as usize) * (SCREEN_W as usize);
            for x in 0..SCREEN_W as i32 {
                let map_x = (x + VIS_X0 + scroll_x) & 32767;
                let tx = (map_x >> 4) as usize;
                let px = (map_x & 15) as usize;
                // TILEMAP_SCAN_COLS 2048 x 16 -> tidx = tx * 16 + ty
                let tidx = tx * 16 + ty;
                let base = rom_off + tidx * 2;
                let color = usize::from(self.tilerom[base] & 0x0F);
                let attr = self.tilerom[base + 0x10000];
                let code = ((usize::from(self.tilerom[base + 0x10001]) << 8)
                    | usize::from(self.tilerom[base + 1]))
                    % count;
                let flipx = (attr & 1) != 0;
                let flipy = (attr & 2) != 0;
                let gx = if flipx { 15 - px } else { px };
                let gy = if flipy { 15 - py } else { py };
                let pen = tiles[code * 256 + gy * 16 + gx];
                if is_fg && pen == 15 {
                    continue;
                }
                let c = self.palette[pal_base + color * 16 + usize::from(pen)];
                let dst = (dst_row + x as usize) * 4;
                rgba[dst..dst + 4].copy_from_slice(&c);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn blit_sprite_16(
        &self,
        rgba: &mut [u8],
        code: usize,
        color: usize,
        flipx: bool,
        flipy: bool,
        sx: i32,
        sy: i32,
    ) {
        let tile = Self::invert_sprite_code(code) % self.spr_count;
        let tile_data = &self.spr_tiles[tile * 256..(tile + 1) * 256];
        let pal_base = 512 + color * 16;
        for py in 0..16i32 {
            let screen_y = sy + py - VIS_Y0;
            if screen_y < 0 || screen_y >= SCREEN_H as i32 {
                continue;
            }
            let src_y = if flipy { 15 - py } else { py } as usize;
            let dst_row = (screen_y as usize) * (SCREEN_W as usize);
            for px in 0..16i32 {
                let screen_x = sx + px - VIS_X0;
                if screen_x < 0 || screen_x >= SCREEN_W as i32 {
                    continue;
                }
                let src_x = if flipx { 15 - px } else { px } as usize;
                let pen = tile_data[src_y * 16 + src_x];
                if pen == 15 {
                    continue;
                }
                let c = self.palette[pal_base + usize::from(pen)];
                let dst = (dst_row + screen_x as usize) * 4;
                rgba[dst..dst + 4].copy_from_slice(&c);
            }
        }
    }

    fn draw_sprites(&self, rgba: &mut [u8], flip_screen: bool) {
        if self.spr_count == 0 {
            return;
        }
        let mut offs = 0x1000usize;
        while offs >= 0x20 {
            offs -= 0x20;
            let c = usize::from(self.objectram[offs]);
            let attr = self.objectram[offs + 1];
            let mut sy = i32::from(self.objectram[offs + 2] as i16);
            let mut sx = i32::from(self.objectram[offs + 3] as i16);
            let color = usize::from(attr & 0x000F);
            let mut flipx = (attr & 0x0100) != 0;
            let mut flipy = (attr & 0x0200) != 0;

            if (attr & 0x0400) != 0 {
                if flip_screen {
                    sx = 480 - sx;
                    sy = 224 - sy;
                    flipx = !flipx;
                    flipy = !flipy;
                }
                let mut c1 = c;
                let mut c2 = c.wrapping_add(1);
                let mut c3 = c.wrapping_add(16);
                let mut c4 = c.wrapping_add(17);
                if flipx {
                    std::mem::swap(&mut c1, &mut c2);
                    std::mem::swap(&mut c3, &mut c4);
                }
                if flipy {
                    std::mem::swap(&mut c1, &mut c3);
                    std::mem::swap(&mut c2, &mut c4);
                }
                self.blit_sprite_16(rgba, c1, color, flipx, flipy, sx, sy);
                self.blit_sprite_16(rgba, c2, color, flipx, flipy, sx + 16, sy);
                self.blit_sprite_16(rgba, c3, color, flipx, flipy, sx, sy + 16);
                self.blit_sprite_16(rgba, c4, color, flipx, flipy, sx + 16, sy + 16);
            } else {
                if flip_screen {
                    sx = 496 - sx;
                    sy = 240 - sy;
                    flipx = !flipx;
                    flipy = !flipy;
                }
                self.blit_sprite_16(rgba, c, color, flipx, flipy, sx, sy);
            }
        }
    }

    fn draw_tx(&self, rgba: &mut [u8]) {
        if self.tx_count == 0 {
            return;
        }
        for y in 0..SCREEN_H as i32 {
            let map_y = y + VIS_Y0;
            let ty = (map_y >> 3) as usize;
            let py = (map_y & 7) as usize;
            let dst_row = (y as usize) * (SCREEN_W as usize);
            for x in 0..SCREEN_W as i32 {
                let map_x = x + VIS_X0;
                let tx = (map_x >> 3) as usize;
                let px = (map_x & 7) as usize;
                let word = self.videoram[ty * 64 + tx];
                let code = usize::from(word & 0x03FF) % self.tx_count;
                let color = usize::from(word >> 12);
                let flipx = (word & 0x0400) != 0;
                let flipy = (word & 0x0800) != 0;
                let gx = if flipx { 7 - px } else { px };
                let gy = if flipy { 7 - py } else { py };
                let pen = self.tx_tiles[code * 64 + gy * 8 + gx];
                if pen == 3 {
                    continue;
                }
                let c = self.palette[768 + color * 4 + usize::from(pen)];
                let dst = (dst_row + x as usize) * 4;
                rgba[dst..dst + 4].copy_from_slice(&c);
            }
        }
    }
}

struct SfM68kBus<'a>(&'a mut SfState);

impl M68kBus for SfM68kBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        self.0.read_m68k_byte_raw(addr)
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.0.read_m68k_word(addr)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        self.0.write_m68k_byte_raw(addr, val);
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.0.write_m68k_word(addr, val, 0xFFFF);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if self.0.irq_vblank { if self.0.variant == SfVariant::SfProto { 6 } else { 1 } } else { 0 }
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.irq_vblank { at } else { u64::MAX }
    }

    fn acknowledge_interrupt(&mut self, _level: u8, _at: u64) -> Option<u8> {
        self.0.irq_vblank = false;
        None
    }

    fn read_is_pure(&self, addr: u32) -> bool {
        let a = addr & 0x00FF_FFFF;
        !(0x05_0000..0xFF_8000).contains(&a)
    }
}

struct SfAudio1Bus<'a>(&'a mut SfState);

impl Z80Bus for SfAudio1Bus<'_> {
    fn read(&mut self, address: u16, at: u64) -> u8 {
        match address {
            0x0000..=0x7FFF => self.0.audio_rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0xC000..=0xC7FF => self.0.z80_ram[usize::from(address - 0xC000)],
            0xC800 => self.0.soundlatch,
            0xE000..=0xE001 => {
                self.0.catch_up_ym2151(at);
                self.0.ym2151.read_port((address & 1) as u8)
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, at: u64) {
        match address {
            0xC000..=0xC7FF => self.0.z80_ram[usize::from(address - 0xC000)] = value,
            0xE000..=0xE001 => {
                self.0.catch_up_ym2151(at);
                self.0.ym2151.write_port((address & 1) as u8, value);
            }
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, at: u64) -> bool {
        self.0.catch_up_ym2151(at);
        self.0.ym2151.irq()
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.ym2151.irq() { at } else { (at / 64 + 1) * 64 }
    }
}

struct SfAudio2Bus<'a>(&'a mut SfState);

impl Z80Bus for SfAudio2Bus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        if address < 0x8000 {
            self.0.audio2_rom.get(usize::from(address)).copied().unwrap_or(0xFF)
        } else {
            let bank_off = 0x8000 + usize::from(self.0.audio2_bank) * 0x8000;
            let idx = bank_off + usize::from(address - 0x8000);
            if self.0.audio2_rom.is_empty() {
                0xFF
            } else {
                self.0.audio2_rom[idx % self.0.audio2_rom.len()]
            }
        }
    }

    fn write(&mut self, _address: u16, _value: u8, _at: u64) {}

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        if (port & 0xFF) == 1 { self.0.soundlatch } else { 0xFF }
    }

    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        match port & 0xFF {
            0 | 1 => {
                let chip = (port & 1) as usize;
                self.0.msm[chip].set_reset((value & 0x80) != 0);
                self.0.msm[chip].write_data(value & 0x0F);
                self.0.msm[chip].step_vck();
            }
            2 => {
                self.0.audio2_bank = value;
            }
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.0.audio2_irq_pending
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.0.audio2_irq_pending = false;
        0xFF
    }
}

struct SfProtMcuBus<'a>(&'a mut SfState);

impl Mcs51Bus for SfProtMcuBus<'_> {
    fn program(&mut self, address: u16, _at: u64) -> u8 {
        if self.0.prot_rom.is_empty() {
            0x00
        } else {
            self.0.prot_rom[usize::from(address) % self.0.prot_rom.len()]
        }
    }

    fn read_external(&mut self, address: u16, _at: u64) -> u8 {
        let mut off = (u32::from(address) * 2) + u32::from(self.0.prot_t0);
        if (off & 0x8000) != 0 {
            off = 0xFF8000 | (off & 0xFFFF);
        } else {
            off = 0xC00000 | (off & 0x7FFF);
        }
        self.0.read_m68k_byte_raw(off)
    }

    fn write_external(&mut self, address: u16, value: u8, _at: u64) {
        let mut off = (u32::from(address) * 2) + u32::from(self.0.prot_t0);
        if (off & 0x8000) != 0 {
            off = 0xFF8000 | (off & 0xFFFF);
        } else {
            off = 0xC00000 | (off & 0x7FFF);
        }
        self.0.write_m68k_byte_raw(off, value);
    }

    fn write_port(&mut self, port: u8, value: u8, _at: u64) {
        if port == 3 {
            self.0.prot_t0 = (value & 0x10) != 0;
            if (value & 0x02) == 0 {
                self.0.prot_int0 = false;
            }
        }
    }

    fn int0(&mut self, _at: u64) -> bool {
        self.0.prot_int0
    }
}

/// Complete Capcom Street Fighter 1 arcade board driver.
pub struct SfBoard {
    desc: &'static RomSetDesc,
    m68k: M68kCpu,
    z80_1: Z80Cpu,
    z80_2: Z80Cpu,
    prot_mcu: Option<Mcs51Cpu>,
    state: SfState,
    fb: Framebuffer,
    mixer: AudioMixer,
    frame_count: u64,
    total_lines: u64,
    audio2_irq_rem: u64,
    audio_sample_rem: u64,
    cpu_speed_percent: u32,
}

impl SfBoard {
    /// Constructs an [`SfBoard`] from a validated [`LoadedRomSet`].
    ///
    /// # Errors
    /// Returns an error if required ROM regions cannot be unpacked.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let shortname = rom_set.desc.shortname;
        let variant = SfVariant::from_shortname(shortname);
        let layout = find_rom_layout(shortname);

        let main_rom = require_unpacked(rom_set, layout, "maincpu")?;
        let audio_rom = unpack_named(rom_set, layout, "audiocpu").unwrap_or_default();
        let audio2_rom = unpack_named(rom_set, layout, "audio2").unwrap_or_default();
        let prot_rom = unpack_named(rom_set, layout, "protcpu").unwrap_or_default();
        let tilerom = unpack_named(rom_set, layout, "tilerom").unwrap_or_default();

        let gfx1 = unpack_named(rom_set, layout, "gfx1").unwrap_or_default();
        let gfx2 = unpack_named(rom_set, layout, "gfx2").unwrap_or_default();
        let gfx3 = unpack_named(rom_set, layout, "gfx3").unwrap_or_default();
        let gfx4 = unpack_named(rom_set, layout, "gfx4").unwrap_or_default();

        let decode_sf_16x16 = |src: &[u8]| -> (Vec<u8>, usize) {
            let count = src.len() / 128;
            let half_bits = (src.len() / 2) * 8;
            let mut y16 = [0usize; 16];
            for (y, slot) in y16.iter_mut().enumerate() {
                *slot = y * 16;
            }
            let x16 = [0, 1, 2, 3, 8, 9, 10, 11, 256, 257, 258, 259, 264, 265, 266, 267];
            let pix = decode_gfx_layout(
                src,
                16,
                16,
                count,
                &[4, 0, half_bits + 4, half_bits],
                &x16,
                &y16,
                512,
            );
            (pix, count)
        };

        let (bg_tiles, bg_count) = decode_sf_16x16(&gfx1);
        let (fg_tiles, fg_count) = decode_sf_16x16(&gfx2);
        let (spr_tiles, spr_count) = decode_sf_16x16(&gfx3);

        let tx_count = gfx4.len() / 16;
        let tx_tiles = decode_gfx_layout(
            &gfx4,
            8,
            8,
            tx_count,
            &[4, 0],
            &[0, 1, 2, 3, 8, 9, 10, 11],
            &[0, 16, 32, 48, 64, 80, 96, 112],
            128,
        );

        let state = SfState {
            variant,
            main_rom,
            audio_rom,
            audio2_rom,
            prot_rom,
            tilerom,
            bg_tiles,
            bg_count,
            fg_tiles,
            fg_count,
            spr_tiles,
            spr_count,
            tx_tiles,
            tx_count,
            wram: vec![0; 0x6000],
            objectram: vec![0; 0x1000],
            videoram: vec![0; 0x0800],
            pal_raw: vec![0; 1024],
            palette: vec![[0, 0, 0, 0xFF]; 1024],
            bgscroll: 0,
            fgscroll: 0,
            active: 0,
            z80_ram: vec![0; 0x800],
            soundlatch: 0,
            audio2_bank: 0,
            ym2151: Ym2151::new(),
            ym_cycle: 0,
            ym_buf: Vec::with_capacity(2048),
            msm: [Msm5205::new(), Msm5205::new()],
            msm_buf: [Vec::with_capacity(256), Vec::with_capacity(256)],
            audio1_nmi_pending: false,
            audio2_irq_pending: false,
            render_audio_now: true,
            prot_t0: false,
            prot_int0: false,
            prot_triggered: false,
            irq_vblank: false,
            pneu_punch: [0; 2],
            pneu_kick: [0; 2],
            input: FrameInput::default(),
            cfg: *config,
        };

        let prot_mcu = (variant == SfVariant::SfJp).then(|| Mcs51Cpu::new(Mcs51Model::I8751));

        let mut board = Self {
            desc: rom_set.desc,
            m68k: M68kCpu::new(),
            z80_1: crate::z80::power_on(),
            z80_2: crate::z80::power_on(),
            prot_mcu,
            state,
            fb: Framebuffer::new(SCREEN_W, SCREEN_H),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            frame_count: 0,
            total_lines: 0,
            audio2_irq_rem: 0,
            audio_sample_rem: 0,
            cpu_speed_percent: config.cpu_speed_percent.clamp(50, 400),
        };
        board.reset();
        Ok(board)
    }

    fn service_prot_mcu(&mut self) {
        if !self.state.prot_triggered {
            return;
        }
        self.state.prot_triggered = false;
        if let Some(ref mut mcu) = self.prot_mcu {
            let mut bus = SfProtMcuBus(&mut self.state);
            for _ in 0..40_000 {
                if !bus.0.prot_int0 {
                    break;
                }
                mcu.step(&mut bus);
            }
        }
    }
}

impl ArcadeDriver for SfBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        if self.state.variant == SfVariant::SfJp {
            "MC68000 8 MHz + 2x Z80 3.58 MHz + i8751 8 MHz + YM2151 + 2x MSM5205 (384x224)"
                .to_owned()
        } else {
            "MC68000 8 MHz + 2x Z80 3.58 MHz + YM2151 + 2x MSM5205 (384x224)".to_owned()
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.input = *input;
        if matches!(self.state.variant, SfVariant::SfAn | SfVariant::SfProto) {
            self.state.update_pneumatic();
        }
        self.state.render_audio_now = render_audio;
        self.state.ym_buf.clear();
        self.state.msm_buf[0].clear();
        self.state.msm_buf[1].clear();

        let lines_per_sec = u64::from(SCANLINES_PER_FRAME) * FRAME_HZ;

        // The frame starts at VBLANK (line 240); no interrupt is raised at power on.
        for i in 0..SCANLINES_PER_FRAME {
            if i == 0 && self.total_lines > 0 {
                self.state.irq_vblank = true;
                self.m68k.invalidate_irq_cache();
            }

            self.total_lines += 1;
            let base_m68k = (u128::from(self.total_lines) * u128::from(M68K_CLOCK_HZ))
                / u128::from(lines_per_sec);
            // The next line's events fall just below its first cycle (`crate::frame`).
            let m68k_until = if self.cpu_speed_percent == 100 {
                base_m68k as u64
            } else {
                ((base_m68k * u128::from(self.cpu_speed_percent)) / 100) as u64
            } - 1;
            let z80_until = ((u128::from(self.total_lines) * u128::from(Z80_CLOCK_HZ))
                / u128::from(lines_per_sec)) as u64;

            while self.m68k.cycles() < m68k_until {
                {
                    let mut bus = SfM68kBus(&mut self.state);
                    self.m68k.step(&mut bus);
                }
                if self.state.prot_triggered {
                    self.service_prot_mcu();
                }
                if self.state.audio1_nmi_pending {
                    self.state.audio1_nmi_pending = false;
                    self.z80_1.nmi();
                }
            }

            if let Some(ref mut mcu) = self.prot_mcu {
                let target = ((u128::from(self.total_lines) * u128::from(MCU_MCYCLE_HZ))
                    / u128::from(lines_per_sec)) as u64;
                if mcu.cycles() < target {
                    let mut bus = SfProtMcuBus(&mut self.state);
                    mcu.run(&mut bus, target);
                }
            }

            // Music Z80 + YM2151.
            {
                let mut bus1 = SfAudio1Bus(&mut self.state);
                self.z80_1.run(&mut bus1, z80_until);
            }

            // Voice Z80 + 2x MSM5205 (periodic 8 kHz IRQ).
            let irq_num = AUDIO2_IRQ_HZ + self.audio2_irq_rem;
            let ticks = irq_num / lines_per_sec;
            self.audio2_irq_rem = irq_num % lines_per_sec;
            if ticks > 0 {
                self.state.audio2_irq_pending = true;
            }
            {
                let mut bus2 = SfAudio2Bus(&mut self.state);
                self.z80_2.run(&mut bus2, z80_until);
            }
            if render_audio && ticks > 0 {
                let s0 = self.state.msm[0].output();
                let s1 = self.state.msm[1].output();
                for _ in 0..ticks {
                    self.state.msm_buf[0].push(s0);
                    self.state.msm_buf[1].push(s1);
                }
            }
        }
        if render_video {
            self.state.render_frame(&mut self.fb);
        }

        let z80_end = self.z80_1.cycles();
        self.state.catch_up_ym2151(z80_end);

        let num = u64::from(DEFAULT_SAMPLE_RATE) + self.audio_sample_rem;
        let out_frames = (num / FRAME_HZ) as usize;
        self.audio_sample_rem = num % FRAME_HZ;

        self.mixer.begin_frame(out_frames);
        if render_audio {
            super::gfx::mix_resampled_stereo_safe(
                &mut self.mixer,
                &mut self.state.ym_buf,
                route(0.60, YM2151),
            );
            super::gfx::mix_resampled_mono_safe(
                &mut self.mixer,
                &mut self.state.msm_buf[0],
                route(1.0, MSM5205),
            );
            super::gfx::mix_resampled_mono_safe(
                &mut self.mixer,
                &mut self.state.msm_buf[1],
                route(1.0, MSM5205),
            );
        }
        self.mixer.finish_frame(false);
        self.frame_count += 1;
    }

    fn reset(&mut self) {
        self.state.reset();
        self.m68k = M68kCpu::new();
        {
            let mut bus = SfM68kBus(&mut self.state);
            self.m68k.reset(&mut bus);
        }
        self.z80_1.reset();
        self.z80_2.reset();
        if let Some(ref mut mcu) = self.prot_mcu {
            mcu.reset();
            let mut bus = SfProtMcuBus(&mut self.state);
            mcu.run(&mut bus, 2_000);
        }
        self.fb.clear([0, 0, 0, 0xFF]);
        self.mixer.reset();
        self.frame_count = 0;
        self.total_lines = 0;
        self.audio2_irq_rem = 0;
        self.audio_sample_rem = 0;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SCREEN_W, height: SCREEN_H, rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.state.cfg = *config;
        self.cpu_speed_percent = config.cpu_speed_percent.clamp(50, 400);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.state.wram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SF1B", 1, |io, _| {
            self.frame_count.state(io);
            self.total_lines.state(io);
            self.audio2_irq_rem.state(io);
            self.audio_sample_rem.state(io);
            self.m68k.state(io);
            self.z80_1.state(io);
            self.z80_2.state(io);
            if let Some(ref mut mcu) = self.prot_mcu {
                mcu.state(io);
            }
            self.state.wram.state(io);
            self.state.objectram.state(io);
            self.state.videoram.state(io);
            self.state.pal_raw.state(io);
            if io.loading() {
                for (dst, &raw) in self.state.palette.iter_mut().zip(self.state.pal_raw.iter()) {
                    *dst = decode_xrgb444(raw);
                }
            }
            self.state.bgscroll.state(io);
            self.state.fgscroll.state(io);
            self.state.active.state(io);
            self.state.z80_ram.state(io);
            self.state.soundlatch.state(io);
            self.state.audio2_bank.state(io);
            self.state.ym2151.state(io);
            self.state.ym_cycle.state(io);
            self.state.msm[0].state(io);
            self.state.msm[1].state(io);
            self.state.audio1_nmi_pending.state(io);
            self.state.audio2_irq_pending.state(io);
            self.state.prot_t0.state(io);
            self.state.prot_int0.state(io);
            self.state.prot_triggered.state(io);
            self.state.irq_vblank.state(io);
            self.state.pneu_punch.state(io);
            self.state.pneu_kick.state(io);
            self.mixer.state(io);
        });
    }
}
