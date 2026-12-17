//! Konami TMNT2 / Sunset Riders / Punk Shot / Lightning Fighters / Bells & Whistles /
//! Thunder Cross II / Quiz Gakumon no Susume arcade board driver (`tmnt2.cpp`, `BSD-3-Clause`).
//!
//! Hardware summary:
//! - Main CPU: Motorola 68000 @ 12 MHz (`punkshot`, `lgtnfght`, `thndrx2`) or
//!   16 MHz (`tmnt2`, `ssriders`, `blswhstl`, `qgakumon`, `sunsetbl`)
//! - Sound CPU: Z80 @ `3.579545` MHz or 8 MHz (NMI driven by `K053260` `SH1` @ ~56 kHz)
//! - Video: `K052109` 3-layer tilemap + `K053244`/`K053245` or `K051960` sprites + `K053251`
//!   priority encoder + 2048-entry xBGR555 big-endian palette
//! - Protection / support: `K054000` hitbox (`blswhstl`, `thndrx2`), `053990` sprite-list
//!   protection (`tmnt2`), `ssriders` protection HLE, `ER5911` 128x8 serial EEPROM
//! - Audio: `YM2151` + `K053260` (or `OKIM6295` on `sunsetbl` bootleg)

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::AudioMixer;
use forge_konami_snd::K053260;
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_oki6295::Oki6295;
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{
    Er5911, K052109_AUDIO_FRAMES, K052109_TOTAL_LINES, K052109_VBLANK_LINE, k053251_sort_3,
    k053251_sprite_mask, new_k052109, new_mixer, pack_konami_player,
};
use crate::konami::chips::k051960::K051960Sprite;
use crate::konami::chips::k052109::K052109Tile;
use crate::konami::chips::k053244::K053244Sprite;
use crate::konami::chips::{
    GfxBank, K051960, K052109, K053244, K053251, K054000, KonamiPalFormat, KonamiPalette,
    KonamiSurface, decode_xbgr555, state_u16_slice,
};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board family identifier registered in `cab-drivers`.
pub const DRIVER_ID: &str = "konami_tmnt2";

const LINE_HZ: f64 = 6_000_000.0 / 384.0;
const YM_CLOCK_HZ: f64 = 3_579_545.0;
const SH1_HZ: f64 = 3_579_545.0 / 64.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tmnt2Board {
    Tmnt2,
    Ssriders,
    Sunsetbl,
    Punkshot,
    Lgtnfght,
    Blswhstl,
    Thndrx2,
}

struct Tmnt2State {
    board: Tmnt2Board,
    is_2p: bool,
    is_4p_start: bool,
    is_qgakumon: bool,
    m68k_clock_hz: f64,
    z80_clock_hz: f64,
    m68k_irq_level: u8,
    uses_sh1_nmi: bool,
    uses_k051960: bool,
    // ROMs & graphics
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    k052109_rom: Vec<u8>,
    sprite_rom: Vec<u8>,
    sample_rom: Vec<u8>,
    tiles_gfx: GfxBank,
    sprites_gfx: GfxBank,
    // RAM
    work_ram: Vec<u8>,     // 16 KiB main RAM
    sprite_ram: Vec<u16>,  // 16 KiB scattered K053245 shadow RAM (0x2000 words)
    sunset_extra: Vec<u8>, // 48 KiB extra RAM for sunsetbl (0x184000..0x18ffff)
    ram_1c0500: Vec<u8>,   // 128 B TMNT2/ssriders RAM
    prot_ram: [u16; 16],   // TMNT2 053990 protection registers
    z80_ram: Vec<u8>,      // 2 KiB Z80 RAM
    // Custom ASICs
    k052109: K052109,
    k051960: K051960,
    k053245: K053244,
    k053251: K053251,
    k054000: K054000,
    palette: KonamiPalette,
    eeprom: Er5911,
    // Sound chips
    ym2151: Ym2151,
    k053260: K053260,
    oki: Oki6295,
    // Video & interrupt state
    layer_colorbase: [usize; 3],
    sprite_colorbase: usize,
    layer_pri: [u8; 3],
    tile_rombank: u8,
    dim_c: u8,
    dim_v: u8,
    m68k_irq_pending: bool,
    sunset_irq_en: bool,
    last_snd_irq: bool,
    z80_irq_pending: bool,
    z80_nmi_armed: bool,
    z80_nmi_ready_at: u64,
    in_vblank: bool,
    kludge_rng: u32,
    // Inputs / DIPs
    input: FrameInput,
    dsw1: u8,
    dsw2: u8,
    dsw3: u8,
    cpu_speed_pct: u32,
}

impl Tmnt2State {
    fn tile_cb(&self, layer: usize, bank: u8, raw_code: usize, color: u8) -> K052109Tile {
        let c = usize::from(color);
        let b = usize::from(bank);
        let code = if self.board == Tmnt2Board::Blswhstl {
            raw_code
                | ((c & 0x01) << 8)
                | ((c & 0x10) << 5)
                | ((c & 0x0C) << 8)
                | (b << 12)
                | (usize::from(self.tile_rombank) << 14)
        } else {
            raw_code | ((c & 0x03) << 8) | ((c & 0x10) << 6) | ((c & 0x0C) << 9) | (b << 13)
        };
        K052109Tile {
            code,
            color: self.layer_colorbase[layer] + ((c & 0xE0) >> 5),
            flip_x: false,
            category: 0,
        }
    }

    fn sprite_cb_1960(
        &self,
        raw_code: usize,
        raw_color: u8,
        default_shadow: bool,
    ) -> K051960Sprite {
        let pri = 0x20 | ((raw_color & 0x60) >> 2);
        let mask = k053251_sprite_mask(pri, self.layer_pri, true);
        let code = if self.board == Tmnt2Board::Punkshot {
            raw_code | (usize::from(raw_color & 0x10) << 9)
        } else {
            raw_code
        };
        K051960Sprite {
            code,
            color: self.sprite_colorbase + usize::from(raw_color & 0x0F),
            priority: mask,
            shadow: default_shadow,
        }
    }

    fn sprite_cb_3244(&self, raw_code: usize, raw_color: u8) -> K053244Sprite {
        let pri = 0x20 | ((raw_color & 0x60) >> 2);
        let mask = k053251_sprite_mask(pri, self.layer_pri, true);
        K053244Sprite {
            code: raw_code,
            color: self.sprite_colorbase + usize::from(raw_color & 0x1F),
            prio_mask: mask,
        }
    }

    fn k052109_read_byte(&self, off_base: u32, addr: u32, no_a12: bool) -> u8 {
        let wo = ((addr - off_base) >> 1) as usize;
        let off = if no_a12 { ((wo & 0x3000) >> 1) | (wo & 0x07FF) } else { wo & 0x1FFF };
        let k_off = if (addr & 1) == 0 { off } else { off + 0x2000 };
        self.k052109.read(k_off, &self.k052109_rom, |l, b, c, col| self.tile_cb(l, b, c, col))
    }

    fn k052109_write_byte(&mut self, off_base: u32, addr: u32, val: u8, no_a12: bool) {
        let wo = ((addr - off_base) >> 1) as usize;
        let off = if no_a12 { ((wo & 0x3000) >> 1) | (wo & 0x07FF) } else { wo & 0x1FFF };
        let k_off = if (addr & 1) == 0 { off } else { off + 0x2000 };
        let (_, _, clear_irq) = self.k052109.write(k_off, val);
        if clear_irq {
            self.m68k_irq_pending = false;
        }
    }

    fn scattered_word_r(&self, word_off: usize) -> u16 {
        let wo = word_off & 0x1FFF;
        if (wo & 0x0031) != 0 {
            self.sprite_ram[wo]
        } else {
            let k_off = ((wo & 0x000E) >> 1) | ((wo & 0x1FC0) >> 3);
            self.k053245.ram_word_r(k_off)
        }
    }

    fn scattered_word_w(&mut self, word_off: usize, data: u16, mask: u16) {
        let wo = word_off & 0x1FFF;
        self.sprite_ram[wo] = (self.sprite_ram[wo] & !mask) | (data & mask);
        if (wo & 0x0031) == 0 {
            let k_off = ((wo & 0x000E) >> 1) | ((wo & 0x1FC0) >> 3);
            self.k053245.ram_word_w(k_off, data, mask);
        }
    }

    fn k053244_no_a1_r(&mut self, word_off: usize) -> u16 {
        let off = (word_off & 0x0F) & !1;
        let hi = self.k053245.reg_r(off, &self.sprite_rom);
        let lo = self.k053245.reg_r(off + 1, &self.sprite_rom);
        u16::from_be_bytes([hi, lo])
    }

    fn k053244_no_a1_w(&mut self, word_off: usize, data: u16, mask: u16) {
        let off = (word_off & 0x0F) & !1;
        if (mask & 0xFF00) != 0 {
            self.k053245.reg_w(off, (data >> 8) as u8);
        }
        if (mask & 0x00FF) != 0 {
            self.k053245.reg_w(off + 1, (data & 0xFF) as u8);
        }
    }

    fn read_work_u16(&self, byte_off: usize) -> u16 {
        let i = byte_off & 0x3FFE;
        u16::from_be_bytes([self.work_ram[i], self.work_ram[i + 1]])
    }

    fn write_work_u16(&mut self, byte_off: usize, val: u16) {
        let i = byte_off & 0x3FFE;
        let [hi, lo] = val.to_be_bytes();
        self.work_ram[i] = hi;
        self.work_ram[i + 1] = lo;
    }

    fn tmnt2_get_word(&self, word_addr: u32) -> u16 {
        if word_addr <= 0x0FFFFF / 2 {
            let b = (word_addr as usize) * 2;
            let hi = self.main_rom.get(b).copied().unwrap_or(0);
            let lo = self.main_rom.get(b + 1).copied().unwrap_or(0);
            u16::from_be_bytes([hi, lo])
        } else if (0x104000 / 2..=0x107FFF / 2).contains(&word_addr) {
            self.read_work_u16(((word_addr - 0x104000 / 2) * 2) as usize)
        } else if (0x180000 / 2..=0x183FFF / 2).contains(&word_addr) {
            self.sprite_ram[(word_addr - 0x180000 / 2) as usize]
        } else {
            0
        }
    }

    fn tmnt2_put_word(&mut self, word_addr: u32, data: u16) {
        if (0x180000 / 2..=0x183FFF / 2).contains(&word_addr) {
            let offs = (word_addr - 0x180000 / 2) as usize;
            self.scattered_word_w(offs, data, 0xFFFF);
        } else if (0x104000 / 2..=0x107FFF / 2).contains(&word_addr) {
            self.write_work_u16(((word_addr - 0x104000 / 2) * 2) as usize, data);
        }
    }

    /// Emulates TMNT2 `053990` sprite-list protection chip (derived from MAME `tmnt2.cpp`, `BSD-3-Clause`).
    fn tmnt2_prot_w(&mut self, word_off: usize, data: u16, mask: u16) {
        let idx = word_off & 0x0F;
        self.prot_ram[idx] = (self.prot_ram[idx] & !mask) | (data & mask);
        if idx != 0x18 / 2 || (mask & 0xFF00) == 0 {
            return;
        }
        if (self.prot_ram[8] & 0xFF00) != 0x8200 {
            return;
        }
        let src_addr =
            (u32::from(self.prot_ram[0]) | (u32::from(self.prot_ram[1] & 0xFF) << 16)) >> 1;
        let dst_addr =
            (u32::from(self.prot_ram[2]) | (u32::from(self.prot_ram[3] & 0xFF) << 16)) >> 1;
        let mod_addr =
            (u32::from(self.prot_ram[4]) | (u32::from(self.prot_ram[5] & 0xFF) << 16)) >> 1;
        let zlock = (self.prot_ram[8] & 0xFF) == 0x01;

        let mut src = [0u16; 4];
        for (i, slot) in src.iter_mut().enumerate() {
            *slot = self.tmnt2_get_word(src_addr.wrapping_add(i as u32));
        }
        let mut m = [0u16; 24];
        for (i, slot) in m.iter_mut().enumerate() {
            *slot = self.tmnt2_get_word(mod_addr.wrapping_add(i as u32));
        }

        let code = src[0];
        let f1 = src[1];
        let mut attr1 = (f1 >> 2) & 0x3F00;
        let mut attr2 = f1 & 0x0380;
        let cbase = f1 & 0x001F;
        let cmod = m[0x2A / 2] >> 8;
        let color = if cbase != 0x0F && cmod <= 0x1F && !zlock { cmod } else { cbase };

        let mut xoffs = i32::from(src[2] as i16);
        let mut yoffs = i32::from(src[3] as i16);

        let f2 = m[0];
        attr2 |= f2 & 0x0060;
        let keepaspect = (f2 & 0x0014) == 0x0014;
        if (f2 & 0x8000) != 0 {
            attr1 |= 0x8000;
        }
        if keepaspect {
            attr1 |= 0x4000;
        }
        if (f2 & 0x4000) != 0 {
            attr1 ^= 0x1000;
            xoffs = -xoffs;
        }

        let xmod = i32::from(m[6] as i16);
        let ymod = i32::from(m[7] as i16);
        let zmod = i32::from(m[8] as i16);
        let xzoom = i32::from(m[0x1C / 2]);
        let yzoom = if keepaspect { xzoom } else { i32::from(m[0x1E / 2]) };
        let lock = (f2 & 0x003B) == 0x0020;

        if !lock {
            let z = xzoom - 0x4F00;
            if z > 0 {
                let zs = f64::from(z >> 8);
                xoffs += (zs.powf(1.891292) * f64::from(xoffs) / 599.250121) as i32;
            } else if z < 0 {
                let zs = (z >> 3) + (z >> 4) + (z >> 5) + (z >> 6) + xzoom;
                xoffs = if zs > 0 { xoffs * zs / 0x4F00 } else { 0 };
            }
            let zy = yzoom - 0x4F00;
            if zy > 0 {
                let zs = f64::from(zy >> 8);
                yoffs += (zs.powf(1.891292) * f64::from(yoffs) / 599.250121) as i32;
            } else if zy < 0 {
                let zs = (zy >> 3) + (zy >> 4) + (zy >> 5) + (zy >> 6) + yzoom;
                yoffs = if zs > 0 { yoffs * zs / 0x4F00 } else { 0 };
            }
        }
        if !zlock {
            yoffs += zmod;
        }
        xoffs += xmod;
        yoffs += ymod;

        self.tmnt2_put_word(dst_addr, attr1);
        self.tmnt2_put_word(dst_addr.wrapping_add(2), code);
        self.tmnt2_put_word(dst_addr.wrapping_add(4), yoffs as u16);
        self.tmnt2_put_word(dst_addr.wrapping_add(6), xoffs as u16);
        self.tmnt2_put_word(dst_addr.wrapping_add(12), attr2 | color);
    }

    /// Emulates Sunset Riders protection read (derived from MAME `tmnt2.cpp`, `BSD-3-Clause`).
    fn ssriders_prot_r(&self) -> u16 {
        let data = i32::from(self.read_work_u16(0x5A0A - 0x4000));
        let cmd = self.read_work_u16(0x58FC - 0x4000);
        match cmd {
            0x100B => 0x0064,
            0x6003 => (data & 0x000F) as u16,
            0x6004 => (data & 0x001F) as u16,
            0x6000 => (data & 0x0001) as u16,
            0x0000 | 0x6007 => (data & 0x00FF) as u16,
            0x8ABC => {
                let w_y = i32::from(self.read_work_u16(0x5818 - 0x4000));
                let w_x = i32::from(self.read_work_u16(0x5CB0 - 0x4000));
                let w_sx = i32::from(self.read_work_u16(0x40C8 - 0x4000));
                let mut d = -w_y;
                d = ((d / 8 - 4) & 0x1F) * 0x40;
                d += ((w_x + w_sx - 6) / 8 + 12) & 0x3F;
                d as u16
            }
            _ => 0xFFFF,
        }
    }

    /// Emulates Sunset Riders protection write (Z-priority sort into K053245).
    fn ssriders_prot_w(&mut self, word_off: usize) {
        if word_off != 1 {
            return;
        }
        let mut hw_pri = 1u16;
        for shift in 0..8 {
            let logical_pri = 1u16 << shift;
            for i in 0..128 {
                let spr_word = self.scattered_word_r((0x0006 + 128 * i) / 2);
                if (spr_word >> 8) == logical_pri {
                    self.k053245.ram_word_w(8 * i, hw_pri, 0x00FF);
                    hw_pri = hw_pri.wrapping_add(1);
                }
            }
        }
    }

    fn write_eeprom_ctrl(&mut self, data: u8) {
        let di = (data & 0x01) != 0;
        let cs = (data & 0x02) != 0;
        let clk = (data & 0x04) != 0;
        self.eeprom.write_lines(cs, clk, di);
    }

    fn read_eeprom_port(&self, is_sunsetbl: bool, is_blswhstl: bool) -> u8 {
        let mut v = 0xFCu8;
        if self.eeprom.do_read() {
            v |= 0x01;
        }
        if self.eeprom.ready_read() {
            v |= 0x02;
        }
        if is_blswhstl {
            return v;
        }
        if is_sunsetbl {
            if self.input.service_active || self.input.pads[0].has(ArcadePad::TEST) {
                v &= !0x08;
            }
            return v;
        }
        // TMNT2 / Sunset Riders EEPROM port:
        // bit 0 = DO, bit 1 = RDY, bit 2 = OBJMPX (0), bit 3 = NVBLK (active low vblank), bit 7 = TEST (active low)
        v &= !0x04;
        if self.in_vblank {
            v &= !0x08;
        }
        if self.input.service_active || self.input.pads[0].has(ArcadePad::TEST) {
            v &= !0x80;
        }
        v
    }

    fn read_ssriders_player(&self, idx: usize) -> u8 {
        if self.is_qgakumon {
            if idx >= 2 {
                return 0xFF;
            }
            let p = self.input.pads[idx];
            let mut v = 0xFFu8;
            if p.has(ArcadePad::BTN3) || p.has(ArcadePad::LEFT) {
                v &= !0x01;
            }
            if p.has(ArcadePad::BTN4) || p.has(ArcadePad::RIGHT) {
                v &= !0x02;
            }
            if p.has(ArcadePad::BTN1) || p.has(ArcadePad::UP) {
                v &= !0x04;
            }
            if p.has(ArcadePad::BTN2) || p.has(ArcadePad::DOWN) {
                v &= !0x08;
            }
            if p.has(ArcadePad::BTN5) {
                v &= !0x10;
            }
            if p.has(ArcadePad::START) {
                v &= !0x80;
            }
            return v;
        }
        if self.is_2p {
            if idx >= 2 {
                return 0xFF;
            }
            return pack_konami_player(self.input.pads[idx], false, true);
        }
        // 4P TMNT2 / Sunset Riders:
        // Some 4P versions use bit 7 as Start, others use Attack/Jump to start after Coin.
        let mut pad = self.input.pads[idx];
        if !self.is_4p_start && pad.has(ArcadePad::START) {
            pad.0 |= ArcadePad::BTN1;
        }
        pack_konami_player(pad, false, true)
    }

    fn read_ssriders_coins(&self) -> u8 {
        let mut v = 0xFFu8;
        let max_p = if self.is_2p || self.is_qgakumon { 2 } else { 4 };
        for (p, pad) in self.input.pads.iter().enumerate().take(max_p) {
            if pad.has(ArcadePad::COIN) {
                v &= !(1u8 << p);
            }
            if pad.has(ArcadePad::SERVICE) {
                v &= !(1u8 << (p + 4));
            }
        }
        v
    }

    fn read_blswhstl_coins(&self) -> u8 {
        let mut v = 0xFFu8;
        if self.input.pads[0].has(ArcadePad::COIN) {
            v &= !0x01;
        }
        if self.input.pads[1].has(ArcadePad::COIN) {
            v &= !0x02;
        }
        if self.input.pads[0].has(ArcadePad::SERVICE) {
            v &= !0x04;
        }
        if self.input.service_active || self.input.pads[0].has(ArcadePad::TEST) {
            v &= !0x08;
        }
        if self.input.pads[0].has(ArcadePad::START) {
            v &= !0x10;
        }
        if self.input.pads[1].has(ArcadePad::START) {
            v &= !0x20;
        }
        v &= !0x40;
        v
    }

    fn read_lgtnfght_coins(&self) -> u8 {
        let mut v = 0xFFu8;
        if self.input.pads[0].has(ArcadePad::COIN) {
            v &= !0x01;
        }
        if self.input.pads[1].has(ArcadePad::COIN) {
            v &= !0x02;
        }
        if !self.in_vblank {
            v &= !0x04;
        }
        if self.input.pads[0].has(ArcadePad::START) {
            v &= !0x08;
        }
        if self.input.pads[1].has(ArcadePad::START) {
            v &= !0x10;
        }
        if self.input.pads[0].has(ArcadePad::SERVICE) {
            v &= !0x40;
        }
        v
    }

    fn read_punkshot_coins_dsw3(&self) -> u16 {
        let mut lo = 0xFFu8;
        let max_p = if self.is_2p { 2 } else { 4 };
        for (p, pad) in self.input.pads.iter().enumerate().take(max_p) {
            if pad.has(ArcadePad::COIN) {
                lo &= !(1u8 << p);
            }
            if pad.has(ArcadePad::SERVICE) {
                lo &= !(1u8 << (p + 4));
            }
        }
        let mut hi = self.dsw3 | 0x0F;
        if self.is_2p {
            if self.input.pads[0].has(ArcadePad::START) {
                hi &= !0x01;
            }
            if self.input.pads[1].has(ArcadePad::START) {
                hi &= !0x02;
            }
        }
        if self.input.service_active || self.input.pads[0].has(ArcadePad::TEST) {
            hi &= !0x40;
        }
        u16::from_be_bytes([hi, lo])
    }

    fn read_thndrx2_p1_coins(&self) -> u16 {
        let lo = pack_konami_player(self.input.pads[0], false, true);
        let mut hi = 0xFFu8;
        if self.input.pads[0].has(ArcadePad::COIN) {
            hi &= !0x01;
        }
        if self.input.pads[1].has(ArcadePad::COIN) {
            hi &= !0x02;
        }
        if self.input.pads[0].has(ArcadePad::SERVICE) {
            hi &= !0x04;
        }
        if self.input.service_active || self.input.pads[0].has(ArcadePad::TEST) {
            hi &= !0x08;
        }
        u16::from_be_bytes([hi, lo])
    }

    fn read_thndrx2_p2_eeprom(&self) -> u16 {
        let lo = pack_konami_player(self.input.pads[1], false, true);
        let mut hi = 0xFCu8;
        if self.eeprom.do_read() {
            hi |= 0x01;
        }
        if self.eeprom.ready_read() {
            hi |= 0x02;
        }
        u16::from_be_bytes([hi, lo])
    }

    fn read_word_mapped(&mut self, addr: u32) -> u16 {
        let a = addr & 0xFF_FFFE;
        match self.board {
            Tmnt2Board::Tmnt2 | Tmnt2Board::Ssriders => match a {
                0x000000..=0x0FFFFF => {
                    let i = a as usize;
                    let hi = self.main_rom.get(i).copied().unwrap_or(0);
                    let lo = self.main_rom.get(i + 1).copied().unwrap_or(0);
                    u16::from_be_bytes([hi, lo])
                }
                0x104000..=0x107FFF => self.read_work_u16((a - 0x104000) as usize),
                0x140000..=0x140FFF => self.palette.read_u16(((a - 0x140000) >> 1) as usize),
                0x180000..=0x183FFF => self.scattered_word_r(((a - 0x180000) >> 1) as usize),
                0x1C0000 => u16::from(self.read_ssriders_player(0)),
                0x1C0002 => u16::from(self.read_ssriders_player(1)),
                0x1C0004 => u16::from(self.read_ssriders_player(2)),
                0x1C0006 => u16::from(self.read_ssriders_player(3)),
                0x1C0100 => u16::from(self.read_ssriders_coins()),
                0x1C0102 => u16::from(self.read_eeprom_port(false, false)),
                0x1C0400 => 0,
                0x1C0500..=0x1C057F => {
                    let i = (a - 0x1C0500) as usize;
                    u16::from_be_bytes([self.ram_1c0500[i], self.ram_1c0500[i + 1]])
                }
                0x1C0800 if self.board == Tmnt2Board::Ssriders => self.ssriders_prot_r(),
                0x5A0000..=0x5A001F => self.k053244_no_a1_r(((a - 0x5A0000) >> 1) as usize),
                0x5C0600..=0x5C0603 => {
                    u16::from(self.k053260.main_read(((a - 0x5C0600) >> 1) as u8))
                }
                0x600000..=0x603FFF => u16::from(self.k052109_read_byte(0x600000, a, false)) << 8,
                _ => 0,
            },
            Tmnt2Board::Sunsetbl => match a {
                0x000000..=0x0BFFFF => {
                    let i = a as usize;
                    let hi = self.main_rom.get(i).copied().unwrap_or(0);
                    let lo = self.main_rom.get(i + 1).copied().unwrap_or(0);
                    u16::from_be_bytes([hi, lo])
                }
                0x104000..=0x107FFF => self.read_work_u16((a - 0x104000) as usize),
                0x14C000..=0x14CFFF => self.palette.read_u16(((a - 0x14C000) >> 1) as usize),
                0x180000..=0x183FFF => self.scattered_word_r(((a - 0x180000) >> 1) as usize),
                0x184000..=0x18FFFF => {
                    let i = (a - 0x184000) as usize;
                    u16::from_be_bytes([self.sunset_extra[i], self.sunset_extra[i + 1]])
                }
                0x5A0000..=0x5A001F => self.k053244_no_a1_r(((a - 0x5A0000) >> 1) as usize),
                0x600000..=0x603FFF => u16::from(self.k052109_read_byte(0x600000, a, false)) << 8,
                0xC00000 => u16::from(self.read_ssriders_player(0)),
                0xC00002 => u16::from(self.read_ssriders_player(1)),
                0xC00004 => u16::from(self.read_ssriders_player(2)),
                0xC00006 => u16::from(self.read_ssriders_player(3)),
                0xC00404 => u16::from(self.read_ssriders_coins()),
                0xC00406 => u16::from(self.read_eeprom_port(true, false)),
                0xC00600 => u16::from(self.oki.read_status()),
                _ => 0,
            },
            Tmnt2Board::Blswhstl => match a {
                0x000000..=0x07FFFF => {
                    let i = a as usize;
                    let hi = self.main_rom.get(i).copied().unwrap_or(0);
                    let lo = self.main_rom.get(i + 1).copied().unwrap_or(0);
                    u16::from_be_bytes([hi, lo])
                }
                0x180000..=0x183FFF => u16::from(self.k052109_read_byte(0x180000, a, false)) << 8,
                0x204000..=0x207FFF => self.read_work_u16((a - 0x204000) as usize),
                0x300000..=0x303FFF => self.scattered_word_r(((a - 0x300000) >> 1) as usize),
                0x400000..=0x400FFF => self.palette.read_u16(((a - 0x400000) >> 1) as usize),
                0x500000..=0x50003F => u16::from(self.k054000.read(((a - 0x500000) >> 1) as usize)),
                0x680000..=0x68001F => self.k053244_no_a1_r(((a - 0x680000) >> 1) as usize),
                0x700000 => u16::from(pack_konami_player(self.input.pads[0], false, false)),
                0x700002 => u16::from(pack_konami_player(self.input.pads[1], false, false)),
                0x700004 => u16::from(self.read_blswhstl_coins()),
                0x700006 => u16::from(self.read_eeprom_port(false, true)),
                0x700400 => 0,
                0x780600..=0x780603 => {
                    u16::from(self.k053260.main_read(((a - 0x780600) >> 1) as u8))
                }
                _ => 0,
            },
            Tmnt2Board::Lgtnfght => match a {
                0x000000..=0x03FFFF => {
                    let i = a as usize;
                    let hi = self.main_rom.get(i).copied().unwrap_or(0);
                    let lo = self.main_rom.get(i + 1).copied().unwrap_or(0);
                    u16::from_be_bytes([hi, lo])
                }
                0x080000..=0x080FFF => self.palette.read_u16(((a - 0x080000) >> 1) as usize),
                0x090000..=0x093FFF => self.read_work_u16((a - 0x090000) as usize),
                0x0A0000 => u16::from(self.read_lgtnfght_coins()),
                0x0A0002 => u16::from(pack_konami_player(self.input.pads[0], true, false)),
                0x0A0004 => u16::from(pack_konami_player(self.input.pads[1], true, false)),
                0x0A0006 => u16::from(self.dsw2),
                0x0A0008 => u16::from(self.dsw1),
                0x0A0010 => {
                    let mut v = self.dsw3;
                    if self.input.service_active || self.input.pads[0].has(ArcadePad::TEST) {
                        v &= !0x04;
                    }
                    u16::from(v)
                }
                0x0A0020..=0x0A0023 => {
                    u16::from(self.k053260.main_read(((a - 0x0A0020) >> 1) as u8))
                }
                0x0B0000..=0x0B3FFF => self.scattered_word_r(((a - 0x0B0000) >> 1) as usize),
                0x0C0000..=0x0C001F => self.k053244_no_a1_r(((a - 0x0C0000) >> 1) as usize),
                0x100000..=0x107FFF => u16::from(self.k052109_read_byte(0x100000, a, true)) << 8,
                _ => 0,
            },
            Tmnt2Board::Punkshot => match a {
                0x000000..=0x03FFFF => {
                    let i = a as usize;
                    let hi = self.main_rom.get(i).copied().unwrap_or(0);
                    let lo = self.main_rom.get(i + 1).copied().unwrap_or(0);
                    u16::from_be_bytes([hi, lo])
                }
                0x080000..=0x083FFF => self.read_work_u16((a - 0x080000) as usize),
                0x090000..=0x090FFF => self.palette.read_u16(((a - 0x090000) >> 1) as usize),
                0x0A0000 => u16::from_be_bytes([self.dsw2, self.dsw1]),
                0x0A0002 => self.read_punkshot_coins_dsw3(),
                0x0A0004 => {
                    if self.is_2p {
                        0xFFFF
                    } else {
                        let p3 = pack_konami_player(self.input.pads[2], false, false);
                        let p4 = pack_konami_player(self.input.pads[3], false, false);
                        u16::from_be_bytes([p4, p3])
                    }
                }
                0x0A0006 => {
                    let p1 = pack_konami_player(self.input.pads[0], false, false);
                    let p2 = pack_konami_player(self.input.pads[1], false, false);
                    u16::from_be_bytes([p2, p1])
                }
                0x0A0040..=0x0A0043 => {
                    u16::from(self.k053260.main_read(((a - 0x0A0040) >> 1) as u8))
                }
                0x100000..=0x107FFF => u16::from(self.k052109_read_byte(0x100000, a, true)) << 8,
                0x110000..=0x110007 => {
                    let hi = self.k051960_read_1937((a - 0x110000) as usize);
                    let lo = self.k051960_read_1937((a - 0x110000 + 1) as usize);
                    u16::from_be_bytes([hi, lo])
                }
                0x110400..=0x1107FF => {
                    let hi = self.k051960_read_ram((a - 0x110400) as usize);
                    let lo = self.k051960_read_ram((a - 0x110400 + 1) as usize);
                    u16::from_be_bytes([hi, lo])
                }
                0xFFFFFC..=0xFFFFFE => {
                    self.kludge_rng =
                        self.kludge_rng.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    (self.kludge_rng >> 16) as u16
                }
                _ => 0,
            },
            Tmnt2Board::Thndrx2 => match a {
                0x000000..=0x03FFFF => {
                    let i = a as usize;
                    let hi = self.main_rom.get(i).copied().unwrap_or(0);
                    let lo = self.main_rom.get(i + 1).copied().unwrap_or(0);
                    u16::from_be_bytes([hi, lo])
                }
                0x100000..=0x103FFF => self.read_work_u16((a - 0x100000) as usize),
                0x200000..=0x200FFF => self.palette.read_u16(((a - 0x200000) >> 1) as usize),
                0x400000..=0x400003 => {
                    u16::from(self.k053260.main_read(((a - 0x400000) >> 1) as u8))
                }
                0x500000..=0x50003F => u16::from(self.k054000.read(((a - 0x500000) >> 1) as usize)),
                0x500200 => self.read_thndrx2_p1_coins(),
                0x500202 => self.read_thndrx2_p2_eeprom(),
                0x600000..=0x607FFF => u16::from(self.k052109_read_byte(0x600000, a, true)) << 8,
                0x700000..=0x700007 => {
                    let hi = self.k051960_read_1937((a - 0x700000) as usize);
                    let lo = self.k051960_read_1937((a - 0x700000 + 1) as usize);
                    u16::from_be_bytes([hi, lo])
                }
                0x700400..=0x7007FF => {
                    let hi = self.k051960_read_ram((a - 0x700400) as usize);
                    let lo = self.k051960_read_ram((a - 0x700400 + 1) as usize);
                    u16::from_be_bytes([hi, lo])
                }
                _ => 0,
            },
        }
    }

    fn k051960_read_1937(&mut self, off: usize) -> u8 {
        let board = self.board;
        let sprite_cb_base = self.sprite_colorbase;
        let layer_pri = self.layer_pri;
        let rom = &self.sprite_rom;
        self.k051960.read_1937(off, rom, |raw_code, raw_color, sh| {
            let pri = 0x20 | ((raw_color & 0x60) >> 2);
            let mask = k053251_sprite_mask(pri, layer_pri, true);
            let code = if board == Tmnt2Board::Punkshot {
                raw_code | (usize::from(raw_color & 0x10) << 9)
            } else {
                raw_code
            };
            K051960Sprite {
                code,
                color: sprite_cb_base + usize::from(raw_color & 0x0F),
                priority: mask,
                shadow: sh,
            }
        })
    }

    fn k051960_read_ram(&mut self, off: usize) -> u8 {
        let board = self.board;
        let sprite_cb_base = self.sprite_colorbase;
        let layer_pri = self.layer_pri;
        let rom = &self.sprite_rom;
        self.k051960.read(off, rom, |raw_code, raw_color, sh| {
            let pri = 0x20 | ((raw_color & 0x60) >> 2);
            let mask = k053251_sprite_mask(pri, layer_pri, true);
            let code = if board == Tmnt2Board::Punkshot {
                raw_code | (usize::from(raw_color & 0x10) << 9)
            } else {
                raw_code
            };
            K051960Sprite {
                code,
                color: sprite_cb_base + usize::from(raw_color & 0x0F),
                priority: mask,
                shadow: sh,
            }
        })
    }

    fn write_masked(&mut self, addr: u32, data: u16, mask: u16) {
        let a = addr & 0xFF_FFFE;
        match self.board {
            Tmnt2Board::Tmnt2 | Tmnt2Board::Ssriders => match a {
                0x104000..=0x107FFF => {
                    let i = (a - 0x104000) as usize;
                    if (mask & 0xFF00) != 0 {
                        self.work_ram[i] = (data >> 8) as u8;
                    }
                    if (mask & 0x00FF) != 0 {
                        self.work_ram[i + 1] = (data & 0xFF) as u8;
                    }
                }
                0x140000..=0x140FFF => {
                    self.palette.write_u16(((a - 0x140000) >> 1) as usize, data, mask);
                }
                0x180000..=0x183FFF => {
                    self.scattered_word_w(((a - 0x180000) >> 1) as usize, data, mask);
                }
                0x1C0200 if (mask & 0x00FF) != 0 => {
                    let lo = (data & 0xFF) as u8;
                    self.write_eeprom_ctrl(lo);
                    self.dim_c = lo & 0x18;
                    self.k053245.set_rombank(usize::from((lo >> 5) & 1) << 2);
                }
                0x1C0300 if (mask & 0x00FF) != 0 => {
                    let lo = (data & 0xFF) as u8;
                    self.k052109.set_rmrd((lo & 0x08) != 0);
                    self.dim_v = (lo & 0x70) >> 4;
                }
                0x1C0500..=0x1C057F => {
                    let i = (a - 0x1C0500) as usize;
                    if (mask & 0xFF00) != 0 {
                        self.ram_1c0500[i] = (data >> 8) as u8;
                    }
                    if (mask & 0x00FF) != 0 {
                        self.ram_1c0500[i + 1] = (data & 0xFF) as u8;
                    }
                }
                0x1C0800..=0x1C081F if self.board == Tmnt2Board::Tmnt2 => {
                    self.tmnt2_prot_w(((a - 0x1C0800) >> 1) as usize, data, mask);
                }
                0x1C0800..=0x1C0803 if self.board == Tmnt2Board::Ssriders => {
                    self.ssriders_prot_w(((a - 0x1C0800) >> 1) as usize);
                }
                0x5A0000..=0x5A001F => {
                    self.k053244_no_a1_w(((a - 0x5A0000) >> 1) as usize, data, mask);
                }
                0x5C0600..=0x5C0603 if (mask & 0x00FF) != 0 => {
                    self.k053260.main_write(((a - 0x5C0600) >> 1) as u8, (data & 0xFF) as u8);
                }
                0x5C0604 => {
                    self.z80_irq_pending = true;
                }
                0x5C0700..=0x5C071F if (mask & 0x00FF) != 0 => {
                    self.k053251.write(((a - 0x5C0700) >> 1) as usize, (data & 0xFF) as u8);
                }
                0x600000..=0x603FFF => {
                    if (mask & 0xFF00) != 0 {
                        self.k052109_write_byte(0x600000, a, (data >> 8) as u8, false);
                    } else if (mask & 0x00FF) != 0 {
                        self.k052109_write_byte(0x600000, a + 1, (data & 0xFF) as u8, false);
                    }
                }
                _ => {}
            },
            Tmnt2Board::Sunsetbl => match a {
                0x104000..=0x107FFF => {
                    let i = (a - 0x104000) as usize;
                    if (mask & 0xFF00) != 0 {
                        self.work_ram[i] = (data >> 8) as u8;
                    }
                    if (mask & 0x00FF) != 0 {
                        self.work_ram[i + 1] = (data & 0xFF) as u8;
                    }
                }
                0x14C000..=0x14CFFF => {
                    self.palette.write_u16(((a - 0x14C000) >> 1) as usize, data, mask);
                }
                0x14E700..=0x14E71F if (mask & 0x00FF) != 0 => {
                    self.k053251.write(((a - 0x14E700) >> 1) as usize, (data & 0xFF) as u8);
                }
                0x180000..=0x183FFF => {
                    self.scattered_word_w(((a - 0x180000) >> 1) as usize, data, mask);
                }
                0x184000..=0x18FFFF => {
                    let i = (a - 0x184000) as usize;
                    if (mask & 0xFF00) != 0 {
                        self.sunset_extra[i] = (data >> 8) as u8;
                    }
                    if (mask & 0x00FF) != 0 {
                        self.sunset_extra[i + 1] = (data & 0xFF) as u8;
                    }
                }
                0x1C0300 if (mask & 0x00FF) != 0 => {
                    let lo = (data & 0xFF) as u8;
                    self.k052109.set_rmrd((lo & 0x08) != 0);
                    self.dim_v = (lo & 0x70) >> 4;
                }
                0x5A0000..=0x5A001F => {
                    self.k053244_no_a1_w(((a - 0x5A0000) >> 1) as usize, data, mask);
                }
                0x600000..=0x603FFF => {
                    if (mask & 0xFF00) != 0 {
                        self.k052109_write_byte(0x600000, a, (data >> 8) as u8, false);
                    } else if (mask & 0x00FF) != 0 {
                        self.k052109_write_byte(0x600000, a + 1, (data & 0xFF) as u8, false);
                    }
                }
                0x604200 if (mask & 0x00FF) != 0 => {
                    self.sunset_irq_en = (data & 0x04) != 0;
                    if !self.sunset_irq_en {
                        self.m68k_irq_pending = false;
                    }
                }
                0xC00200 if (mask & 0x00FF) != 0 => {
                    let lo = (data & 0xFF) as u8;
                    self.write_eeprom_ctrl(lo);
                    self.dim_c = lo & 0x18;
                    self.k053245.set_rombank(usize::from((lo >> 5) & 1) << 2);
                }
                0xC00600 if (mask & 0x00FF) != 0 => {
                    self.oki.write((data & 0xFF) as u8, &self.sample_rom);
                }
                _ => {}
            },
            Tmnt2Board::Blswhstl => match a {
                0x180000..=0x183FFF => {
                    if (mask & 0xFF00) != 0 {
                        self.k052109_write_byte(0x180000, a, (data >> 8) as u8, false);
                    } else if (mask & 0x00FF) != 0 {
                        self.k052109_write_byte(0x180000, a + 1, (data & 0xFF) as u8, false);
                    }
                }
                0x204000..=0x207FFF => {
                    let i = (a - 0x204000) as usize;
                    if (mask & 0xFF00) != 0 {
                        self.work_ram[i] = (data >> 8) as u8;
                    }
                    if (mask & 0x00FF) != 0 {
                        self.work_ram[i + 1] = (data & 0xFF) as u8;
                    }
                }
                0x300000..=0x303FFF => {
                    self.scattered_word_w(((a - 0x300000) >> 1) as usize, data, mask);
                }
                0x400000..=0x400FFF => {
                    self.palette.write_u16(((a - 0x400000) >> 1) as usize, data, mask);
                }
                0x500000..=0x50003F if (mask & 0x00FF) != 0 => {
                    self.k054000.write(((a - 0x500000) >> 1) as usize, (data & 0xFF) as u8);
                }
                0x680000..=0x68001F => {
                    self.k053244_no_a1_w(((a - 0x680000) >> 1) as usize, data, mask);
                }
                0x700200 if (mask & 0x00FF) != 0 => self.write_eeprom_ctrl((data & 0xFF) as u8),
                0x700300 if (mask & 0x00FF) != 0 => {
                    let lo = (data & 0xFF) as u8;
                    self.k052109.set_rmrd((lo & 0x08) != 0);
                    self.tile_rombank = (lo >> 7) & 1;
                }
                0x780600..=0x780603 if (mask & 0x00FF) != 0 => {
                    self.k053260.main_write(((a - 0x780600) >> 1) as u8, (data & 0xFF) as u8);
                }
                0x780604 => self.z80_irq_pending = true,
                0x780700..=0x78071F if (mask & 0x00FF) != 0 => {
                    self.k053251.write(((a - 0x780700) >> 1) as usize, (data & 0xFF) as u8);
                }
                _ => {}
            },
            Tmnt2Board::Lgtnfght => match a {
                0x080000..=0x080FFF => {
                    self.palette.write_u16(((a - 0x080000) >> 1) as usize, data, mask);
                }
                0x090000..=0x093FFF => {
                    let i = (a - 0x090000) as usize;
                    if (mask & 0xFF00) != 0 {
                        self.work_ram[i] = (data >> 8) as u8;
                    }
                    if (mask & 0x00FF) != 0 {
                        self.work_ram[i + 1] = (data & 0xFF) as u8;
                    }
                }
                0x0A0018 if (mask & 0x00FF) != 0 => {
                    let lo = (data & 0xFF) as u8;
                    let irq_bit = (lo & 0x04) != 0;
                    if !self.last_snd_irq && irq_bit {
                        self.z80_irq_pending = true;
                    }
                    self.last_snd_irq = irq_bit;
                    self.k052109.set_rmrd((lo & 0x08) != 0);
                }
                0x0A0020..=0x0A0023 if (mask & 0x00FF) != 0 => {
                    self.k053260.main_write(((a - 0x0A0020) >> 1) as u8, (data & 0xFF) as u8);
                }
                0x0B0000..=0x0B3FFF => {
                    self.scattered_word_w(((a - 0x0B0000) >> 1) as usize, data, mask);
                }
                0x0C0000..=0x0C001F => {
                    self.k053244_no_a1_w(((a - 0x0C0000) >> 1) as usize, data, mask);
                }
                0x0E0000..=0x0E001F if (mask & 0x00FF) != 0 => {
                    self.k053251.write(((a - 0x0E0000) >> 1) as usize, (data & 0xFF) as u8);
                }
                0x100000..=0x107FFF => {
                    if (mask & 0xFF00) != 0 {
                        self.k052109_write_byte(0x100000, a, (data >> 8) as u8, true);
                    } else if (mask & 0x00FF) != 0 {
                        self.k052109_write_byte(0x100000, a + 1, (data & 0xFF) as u8, true);
                    }
                }
                _ => {}
            },
            Tmnt2Board::Punkshot => match a {
                0x080000..=0x083FFF => {
                    let i = (a - 0x080000) as usize;
                    if (mask & 0xFF00) != 0 {
                        self.work_ram[i] = (data >> 8) as u8;
                    }
                    if (mask & 0x00FF) != 0 {
                        self.work_ram[i + 1] = (data & 0xFF) as u8;
                    }
                }
                0x090000..=0x090FFF => {
                    self.palette.write_u16(((a - 0x090000) >> 1) as usize, data, mask);
                }
                0x0A0020 if (mask & 0x00FF) != 0 => {
                    let lo = (data & 0xFF) as u8;
                    let irq_bit = (lo & 0x04) != 0;
                    if self.last_snd_irq && !irq_bit {
                        self.z80_irq_pending = true;
                    }
                    self.last_snd_irq = irq_bit;
                    self.k052109.set_rmrd((lo & 0x08) != 0);
                }
                0x0A0040..=0x0A0043 if (mask & 0x00FF) != 0 => {
                    self.k053260.main_write(((a - 0x0A0040) >> 1) as u8, (data & 0xFF) as u8);
                }
                0x0A0060..=0x0A007F if (mask & 0x00FF) != 0 => {
                    self.k053251.write(((a - 0x0A0060) >> 1) as usize, (data & 0xFF) as u8);
                }
                0x100000..=0x107FFF => {
                    if (mask & 0xFF00) != 0 {
                        self.k052109_write_byte(0x100000, a, (data >> 8) as u8, true);
                    } else if (mask & 0x00FF) != 0 {
                        self.k052109_write_byte(0x100000, a + 1, (data & 0xFF) as u8, true);
                    }
                }
                0x110000..=0x110007 => {
                    if (mask & 0xFF00) != 0 {
                        let _ = self.k051960.write_1937((a - 0x110000) as usize, (data >> 8) as u8);
                    }
                    if (mask & 0x00FF) != 0 {
                        let _ = self
                            .k051960
                            .write_1937((a - 0x110000 + 1) as usize, (data & 0xFF) as u8);
                    }
                }
                0x110400..=0x1107FF => {
                    if (mask & 0xFF00) != 0 {
                        self.k051960.write((a - 0x110400) as usize, (data >> 8) as u8);
                    }
                    if (mask & 0x00FF) != 0 {
                        self.k051960.write((a - 0x110400 + 1) as usize, (data & 0xFF) as u8);
                    }
                }
                _ => {}
            },
            Tmnt2Board::Thndrx2 => match a {
                0x100000..=0x103FFF => {
                    let i = (a - 0x100000) as usize;
                    if (mask & 0xFF00) != 0 {
                        self.work_ram[i] = (data >> 8) as u8;
                    }
                    if (mask & 0x00FF) != 0 {
                        self.work_ram[i + 1] = (data & 0xFF) as u8;
                    }
                }
                0x200000..=0x200FFF => {
                    self.palette.write_u16(((a - 0x200000) >> 1) as usize, data, mask);
                }
                0x300000..=0x30001F if (mask & 0x00FF) != 0 => {
                    self.k053251.write(((a - 0x300000) >> 1) as usize, (data & 0xFF) as u8);
                }
                0x400000..=0x400003 if (mask & 0x00FF) != 0 => {
                    self.k053260.main_write(((a - 0x400000) >> 1) as u8, (data & 0xFF) as u8);
                }
                0x500000..=0x50003F if (mask & 0x00FF) != 0 => {
                    self.k054000.write(((a - 0x500000) >> 1) as usize, (data & 0xFF) as u8);
                }
                0x500100 if (mask & 0x00FF) != 0 => {
                    let lo = (data & 0xFF) as u8;
                    self.write_eeprom_ctrl(lo);
                    let irq_bit = (lo & 0x20) != 0;
                    if !self.last_snd_irq && irq_bit {
                        self.z80_irq_pending = true;
                    }
                    self.last_snd_irq = irq_bit;
                    self.k052109.set_rmrd((lo & 0x40) != 0);
                }
                0x600000..=0x607FFF => {
                    if (mask & 0xFF00) != 0 {
                        self.k052109_write_byte(0x600000, a, (data >> 8) as u8, true);
                    } else if (mask & 0x00FF) != 0 {
                        self.k052109_write_byte(0x600000, a + 1, (data & 0xFF) as u8, true);
                    }
                }
                0x700000..=0x700007 => {
                    if (mask & 0xFF00) != 0 {
                        let _ = self.k051960.write_1937((a - 0x700000) as usize, (data >> 8) as u8);
                    }
                    if (mask & 0x00FF) != 0 {
                        let _ = self
                            .k051960
                            .write_1937((a - 0x700000 + 1) as usize, (data & 0xFF) as u8);
                    }
                }
                0x700400..=0x7007FF => {
                    if (mask & 0xFF00) != 0 {
                        self.k051960.write((a - 0x700400) as usize, (data >> 8) as u8);
                    }
                    if (mask & 0x00FF) != 0 {
                        self.k051960.write((a - 0x700400 + 1) as usize, (data & 0xFF) as u8);
                    }
                }
                _ => {}
            },
        }
    }
}

impl M68kBus for Tmnt2State {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let a = addr & 0xFF_FFFF;
        // Direct byte-sensitive K052109 regions
        match self.board {
            Tmnt2Board::Tmnt2 | Tmnt2Board::Ssriders | Tmnt2Board::Sunsetbl
                if (0x600000..=0x603FFF).contains(&a) =>
            {
                return self.k052109_read_byte(0x600000, a, false);
            }
            Tmnt2Board::Blswhstl if (0x180000..=0x183FFF).contains(&a) => {
                return self.k052109_read_byte(0x180000, a, false);
            }
            Tmnt2Board::Lgtnfght | Tmnt2Board::Punkshot if (0x100000..=0x107FFF).contains(&a) => {
                return self.k052109_read_byte(0x100000, a, true);
            }
            Tmnt2Board::Thndrx2 if (0x600000..=0x607FFF).contains(&a) => {
                return self.k052109_read_byte(0x600000, a, true);
            }
            Tmnt2Board::Tmnt2 | Tmnt2Board::Ssriders | Tmnt2Board::Sunsetbl
                if (0x5A0000..=0x5A001F).contains(&a) =>
            {
                let word_off = ((a - 0x5A0000) >> 1) as usize;
                let off = ((word_off & 0x0F) & !1) + ((a & 1) as usize);
                return self.k053245.reg_r(off, &self.sprite_rom);
            }
            Tmnt2Board::Blswhstl if (0x740000..=0x74001F).contains(&a) => {
                let word_off = ((a - 0x740000) >> 1) as usize;
                let off = ((word_off & 0x0F) & !1) + ((a & 1) as usize);
                return self.k053245.reg_r(off, &self.sprite_rom);
            }
            Tmnt2Board::Lgtnfght if (0x0C0000..=0x0C001F).contains(&a) => {
                let word_off = ((a - 0x0C0000) >> 1) as usize;
                let off = ((word_off & 0x0F) & !1) + ((a & 1) as usize);
                return self.k053245.reg_r(off, &self.sprite_rom);
            }
            _ => {}
        }
        let w = self.read_word_mapped(a & !1);
        if (a & 1) == 0 { (w >> 8) as u8 } else { (w & 0xFF) as u8 }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.read_word_mapped(addr)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let a = addr & 0xFF_FFFF;
        if (a & 1) == 0 {
            self.write_masked(a, u16::from(val) << 8, 0xFF00);
        } else {
            self.write_masked(a & !1, u16::from(val), 0x00FF);
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.write_masked(addr, val, 0xFFFF);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if self.m68k_irq_pending {
            if self.board == Tmnt2Board::Sunsetbl {
                if self.sunset_irq_en { self.m68k_irq_level } else { 0 }
            } else if self.k052109.irq_enabled() {
                self.m68k_irq_level
            } else {
                0
            }
        } else {
            0
        }
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level == self.m68k_irq_level {
            self.m68k_irq_pending = false;
        }
        None
    }
}

struct Tmnt2Z80Bus<'a> {
    st: &'a mut Tmnt2State,
}

impl Z80Bus for Tmnt2Z80Bus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match self.st.board {
            Tmnt2Board::Lgtnfght => match addr {
                0x0000..=0x7FFF => self.st.audio_rom.get(usize::from(addr)).copied().unwrap_or(0),
                0x8000..=0x87FF => self.st.z80_ram[usize::from(addr - 0x8000)],
                0xA000..=0xA001 => self.st.ym2151.read_status(),
                0xC000..=0xC02F => {
                    self.st.k053260.read((addr - 0xC000) as u8, Some(&self.st.sample_rom))
                }
                _ => 0xFF,
            },
            Tmnt2Board::Punkshot | Tmnt2Board::Thndrx2 => match addr {
                0x0000..=0xEFFF => self.st.audio_rom.get(usize::from(addr)).copied().unwrap_or(0),
                0xF000..=0xF7FF => self.st.z80_ram[usize::from(addr - 0xF000)],
                0xF800..=0xF81F => self.st.ym2151.read_status(),
                0xFC00..=0xFC2F => {
                    self.st.k053260.read((addr - 0xFC00) as u8, Some(&self.st.sample_rom))
                }
                _ => 0xFF,
            },
            Tmnt2Board::Tmnt2 | Tmnt2Board::Ssriders | Tmnt2Board::Blswhstl => match addr {
                0x0000..=0xEFFF => self.st.audio_rom.get(usize::from(addr)).copied().unwrap_or(0),
                0xF000..=0xF7FF => self.st.z80_ram[usize::from(addr - 0xF000)],
                0xF800..=0xF801 => self.st.ym2151.read_status(),
                0xFA00..=0xFA2F => {
                    self.st.k053260.read((addr - 0xFA00) as u8, Some(&self.st.sample_rom))
                }
                _ => 0xFF,
            },
            Tmnt2Board::Sunsetbl => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, at: u64) {
        match self.st.board {
            Tmnt2Board::Lgtnfght => match addr {
                0x8000..=0x87FF => self.st.z80_ram[usize::from(addr - 0x8000)] = val,
                0xA000 => self.st.ym2151.write_address(val),
                0xA001 => self.st.ym2151.write_data(val),
                0xC000..=0xC02F => {
                    self.st.k053260.write((addr - 0xC000) as u8, val, Some(&self.st.sample_rom));
                }
                _ => {}
            },
            Tmnt2Board::Punkshot | Tmnt2Board::Thndrx2 => match addr {
                0xF000..=0xF7FF => self.st.z80_ram[usize::from(addr - 0xF000)] = val,
                0xF800 | 0xF810 => self.st.ym2151.write_address(val),
                0xF801 | 0xF811 => self.st.ym2151.write_data(val),
                0xFA00 => {
                    self.st.z80_nmi_armed = true;
                    self.st.z80_nmi_ready_at = at + 8;
                }
                0xFC00..=0xFC2F => {
                    self.st.k053260.write((addr - 0xFC00) as u8, val, Some(&self.st.sample_rom));
                }
                _ => {}
            },
            Tmnt2Board::Tmnt2 | Tmnt2Board::Ssriders | Tmnt2Board::Blswhstl => match addr {
                0xF000..=0xF7FF => self.st.z80_ram[usize::from(addr - 0xF000)] = val,
                0xF800 => self.st.ym2151.write_address(val),
                0xF801 => self.st.ym2151.write_data(val),
                0xFA00..=0xFA2F => {
                    self.st.k053260.write((addr - 0xFA00) as u8, val, Some(&self.st.sample_rom));
                }
                0xFC00 => {
                    self.st.z80_nmi_armed = true;
                    self.st.z80_nmi_ready_at = at + 8;
                }
                _ => {}
            },
            Tmnt2Board::Sunsetbl => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _val: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.st.z80_irq_pending
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.st.z80_irq_pending = false;
        0xFF
    }
}

/// Konami TMNT2 / Sunset Riders / Punk Shot / Lightning Fighters / Bells & Whistles /
/// Thunder Cross II arcade board driver.
pub struct Tmnt2Driver {
    desc: &'static RomSetDesc,
    m68k: M68kCpu,
    z80: Z80Cpu,
    state: Tmnt2State,
    surface: KonamiSurface,
    mixer: AudioMixer,
    ym_buf: Vec<i16>,
    pcm_buf: Vec<i16>,
    oki_buf: Vec<i16>,
    ym_acc: f64,
    pcm_acc: f64,
    oki_acc: f64,
    sh1_next_z80: u64,
    last_dimpal: u8,
}

impl Tmnt2Driver {
    fn apply_palette_dimming(&mut self) {
        if !matches!(
            self.state.board,
            Tmnt2Board::Tmnt2 | Tmnt2Board::Ssriders | Tmnt2Board::Sunsetbl
        ) {
            return;
        }
        let enable = self.state.k053251.get_priority(5);
        let mut dimpal = 0u8;
        if enable != 0x3E {
            dimpal |= 1u8 << ((self.state.layer_colorbase[1] >> 4) & 7);
            if (enable & 0x10) == 0 {
                for i in 0..2 {
                    dimpal |= 1u8 << (((self.state.sprite_colorbase >> 4) | i) & 7);
                }
                dimpal |= 1u8 << ((self.state.layer_colorbase[2] >> 4) & 7);
            }
        }
        let factor = i32::from(self.state.dim_v | ((!self.state.dim_c & 0x10) >> 1));
        // MAME PALETTE_DEFAULT_SHADOW_FACTOR = 0.6
        let brt = 1.0 - (1.0 - 0.6) * (f64::from(factor) / 8.0);
        let dirty = dimpal | self.last_dimpal;
        if dirty != 0 {
            let pal = &mut self.state.palette;
            for bank in 0..8usize {
                if (dirty & (1u8 << bank)) == 0 {
                    continue;
                }
                let dimmed = (dimpal & (1u8 << bank)) != 0 && brt < 0.999;
                let start = bank * 256;
                let end = (start + 256).min(pal.rgba.len());
                for idx in start..end {
                    let word = u16::from_be_bytes([pal.ram[idx * 2], pal.ram[idx * 2 + 1]]);
                    let mut c = decode_xbgr555(word);
                    if dimmed {
                        c[0] = (f64::from(c[0]) * brt).round().clamp(0.0, 255.0) as u8;
                        c[1] = (f64::from(c[1]) * brt).round().clamp(0.0, 255.0) as u8;
                        c[2] = (f64::from(c[2]) * brt).round().clamp(0.0, 255.0) as u8;
                    }
                    pal.rgba[idx] = c;
                }
            }
        }
        self.last_dimpal = dimpal;
    }

    fn render_screen(&mut self) {
        const CI: [usize; 3] = [K053251::CI2, K053251::CI4, K053251::CI3];
        let bg_colorbase = self.state.k053251.get_palette_index(K053251::CI0);
        self.state.sprite_colorbase = self.state.k053251.get_palette_index(K053251::CI1);
        for (i, &ci) in CI.iter().enumerate() {
            self.state.layer_colorbase[i] = self.state.k053251.get_palette_index(ci);
        }
        self.apply_palette_dimming();
        let raw_pri = [
            self.state.k053251.get_priority(CI[0]),
            self.state.k053251.get_priority(CI[1]),
            self.state.k053251.get_priority(CI[2]),
        ];
        let (order, sorted_pri) = k053251_sort_3(raw_pri);
        self.state.layer_pri = sorted_pri;

        let bg = self.state.palette.get(bg_colorbase * 16);
        self.surface.clear(bg);

        let st = &self.state;
        let tile_cb = |l, b, c, col| st.tile_cb(l, b, c, col);
        let opaque0 = st.board == Tmnt2Board::Punkshot;

        st.k052109.draw_layer(
            &mut self.surface,
            order[0],
            &st.tiles_gfx,
            &st.palette,
            opaque0,
            None,
            1,
            0xFF,
            tile_cb,
        );
        st.k052109.draw_layer(
            &mut self.surface,
            order[1],
            &st.tiles_gfx,
            &st.palette,
            false,
            None,
            2,
            0xFF,
            tile_cb,
        );
        st.k052109.draw_layer(
            &mut self.surface,
            order[2],
            &st.tiles_gfx,
            &st.palette,
            false,
            None,
            4,
            0xFF,
            tile_cb,
        );

        if st.uses_k051960 {
            st.k051960.draw_sprites(
                &mut self.surface,
                &st.sprites_gfx,
                &st.palette,
                -1,
                -1,
                |c, col, sh| st.sprite_cb_1960(c, col, sh),
            );
        } else {
            st.k053245.draw_sprites(&mut self.surface, &st.sprites_gfx, &st.palette, |c, col| {
                st.sprite_cb_3244(c, col)
            });
        }
    }

    fn step_z80_line(&mut self, cycles_line: u64) {
        let end = self.z80.cycles() + cycles_line;
        if !self.state.uses_sh1_nmi {
            let mut zbus = Tmnt2Z80Bus { st: &mut self.state };
            self.z80.run(&mut zbus, end);
            return;
        }
        let sh1_period = ((self.state.z80_clock_hz / SH1_HZ).round() as u64).max(32);
        while self.z80.cycles() < end {
            let next_stop = end.min(self.sh1_next_z80);
            if next_stop > self.z80.cycles() {
                let mut zbus = Tmnt2Z80Bus { st: &mut self.state };
                self.z80.run(&mut zbus, next_stop);
            }
            if self.z80.cycles() >= self.sh1_next_z80 {
                self.sh1_next_z80 += sh1_period;
                if self.state.z80_nmi_armed && self.z80.cycles() >= self.state.z80_nmi_ready_at {
                    self.state.z80_nmi_armed = false;
                    self.z80.nmi();
                }
            }
        }
    }

    fn step_audio_line(&mut self, render_audio: bool) {
        if self.state.board == Tmnt2Board::Sunsetbl {
            let oki_per_line =
                (1_056_000.0 / f64::from(self.state.oki.clocks_per_sample())) / LINE_HZ;
            self.oki_acc += oki_per_line;
            let steps = self.oki_acc as u32;
            self.oki_acc -= f64::from(steps);
            for _ in 0..steps {
                let s = self.state.oki.step_sample(&self.state.sample_rom);
                if render_audio {
                    self.oki_buf.push(s);
                }
            }
            return;
        }

        let ym_per_line = (YM_CLOCK_HZ / 64.0) / LINE_HZ;
        self.ym_acc += ym_per_line;
        let ym_steps = self.ym_acc as u32;
        self.ym_acc -= f64::from(ym_steps);
        if render_audio {
            for _ in 0..ym_steps {
                let (l, r) = self.state.ym2151.step_sample();
                self.ym_buf.push(l);
                self.ym_buf.push(r);
            }
        } else {
            self.state.ym2151.step_timers_only(ym_steps);
        }

        let pcm_per_line = self.state.k053260.sample_rate() / LINE_HZ;
        self.pcm_acc += pcm_per_line;
        let pcm_steps = self.pcm_acc as u32;
        self.pcm_acc -= f64::from(pcm_steps);
        for _ in 0..pcm_steps {
            let (l, r) = self.state.k053260.step_sample_stereo(&self.state.sample_rom);
            if render_audio {
                if self.state.board == Tmnt2Board::Blswhstl {
                    self.pcm_buf.push(r);
                    self.pcm_buf.push(l);
                } else {
                    self.pcm_buf.push(l);
                    self.pcm_buf.push(r);
                }
            }
        }
    }
}

impl ArcadeDriver for Tmnt2Driver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        format!(
            "Konami {:?} (M68000 {} MHz + Z80 + K052109 + {} + K053251 + YM2151 + K053260)",
            self.state.board,
            (self.state.m68k_clock_hz / 1_000_000.0) as u32,
            if self.state.uses_k051960 { "K051960" } else { "K053245" }
        )
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.input = *input;
        if render_audio {
            self.ym_buf.clear();
            self.pcm_buf.clear();
            self.oki_buf.clear();
        }

        let m68k_line = (((self.state.m68k_clock_hz / LINE_HZ) as u64)
            * u64::from(self.state.cpu_speed_pct))
            / 100;
        let z80_line = (self.state.z80_clock_hz / LINE_HZ) as u64;
        let has_z80 = self.state.board != Tmnt2Board::Sunsetbl;

        for line in 0..K052109_TOTAL_LINES {
            self.state.in_vblank = line >= K052109_VBLANK_LINE;
            if line == K052109_VBLANK_LINE {
                if self.state.uses_k051960 {
                    self.state.k051960.vblank_dma();
                } else if self.state.board == Tmnt2Board::Blswhstl {
                    // Per tmnt2.cpp: blswhstl clears sprite buffer at VBlank start
                    self.state.k053245.clear_buffer();
                }
                if (self.state.board == Tmnt2Board::Sunsetbl && self.state.sunset_irq_en)
                    || (self.state.board != Tmnt2Board::Sunsetbl
                        && self.state.k052109.irq_enabled())
                {
                    self.state.m68k_irq_pending = true;
                    self.m68k.invalidate_irq_cache();
                }
            }
            if self.state.uses_k051960 {
                self.state.k051960.tick_busy();
            }

            let m_target = self.m68k.cycles() + m68k_line;
            self.m68k.run(&mut self.state, m_target);

            if has_z80 {
                self.step_z80_line(z80_line);
            }
            self.step_audio_line(render_audio);
        }

        if render_video {
            self.render_screen();
        }

        if render_audio {
            self.mixer.begin_frame(K052109_AUDIO_FRAMES);
            if self.state.board == Tmnt2Board::Sunsetbl {
                self.mixer.mix_resampled_mono(&self.oki_buf, 224);
            } else if self.state.board == Tmnt2Board::Punkshot {
                // Punk Shot routes both YM2151 outputs (1.0 each) and both K053260 outputs
                // (0.70 each) into a mono speaker.
                for pair in self.ym_buf.as_chunks_mut::<2>().0 {
                    let sum = (i32::from(pair[0]) + i32::from(pair[1]))
                        .clamp(i32::from(i16::MIN), i32::from(i16::MAX))
                        as i16;
                    pair[0] = sum;
                    pair[1] = sum;
                }
                for pair in self.pcm_buf.as_chunks_mut::<2>().0 {
                    let sum = (i32::from(pair[0]) + i32::from(pair[1]))
                        .clamp(i32::from(i16::MIN), i32::from(i16::MAX))
                        as i16;
                    pair[0] = sum;
                    pair[1] = sum;
                }
                self.mixer.mix_resampled_stereo(&self.ym_buf, 320);
                self.mixer.mix_resampled_stereo(&self.pcm_buf, 256);
            } else {
                self.mixer.mix_resampled_stereo(&self.ym_buf, 176);
                self.mixer.mix_resampled_stereo(&self.pcm_buf, 160);
            }
            self.mixer.finish_frame(false);
        }
    }

    fn reset(&mut self) {
        self.state.work_ram.fill(0);
        self.state.sprite_ram.fill(0);
        self.state.sunset_extra.fill(0);
        self.state.ram_1c0500.fill(0);
        self.state.prot_ram = [0; 16];
        self.state.z80_ram.fill(0);
        self.state.k052109.reset();
        self.state.k051960.reset();
        self.state.k053245.reset();
        if matches!(
            self.state.board,
            Tmnt2Board::Tmnt2 | Tmnt2Board::Ssriders | Tmnt2Board::Sunsetbl | Tmnt2Board::Lgtnfght
        ) {
            self.state.k053245.set_z_rejection(0);
        }
        self.state.k053251.reset();
        self.state.k054000.reset();
        self.state.palette.reset();
        self.state.eeprom.reset_bus();
        self.state.ym2151.reset();
        self.state.k053260.reset();
        self.state.oki.reset();
        self.state.tile_rombank = 0;
        self.state.dim_c = 0;
        self.state.dim_v = 0;
        self.state.m68k_irq_pending = false;
        self.state.sunset_irq_en = false;
        self.state.last_snd_irq = false;
        self.state.z80_irq_pending = false;
        self.state.z80_nmi_armed = false;
        self.state.z80_nmi_ready_at = 0;
        self.state.in_vblank = false;
        self.ym_acc = 0.0;
        self.pcm_acc = 0.0;
        self.oki_acc = 0.0;
        self.sh1_next_z80 = 64;
        self.last_dimpal = 0;
        self.mixer.reset();
        self.m68k.reset(&mut self.state);
        self.z80.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        self.surface.as_video_frame()
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.state.cpu_speed_pct = config.cpu_speed_percent.clamp(25, 400);
        let mut dsw1 = 0xFFu8;
        if config.free_play {
            dsw1 = 0x00;
        }
        let mut dsw2 = match self.state.board {
            Tmnt2Board::Punkshot => 0x4B, // Demo Sounds On (bit 7=0), Normal, 3 min, 30 energy
            Tmnt2Board::Lgtnfght => 0x5A, // Demo Sounds On (bit 7=0), Normal, 3 lives
            _ => 0x42,
        };
        let diff_bits = match config.difficulty {
            Difficulty::Default => dsw2 & 0x60,
            Difficulty::Easiest | Difficulty::Easy => 0x60,
            Difficulty::Normal => 0x40,
            Difficulty::Hard => 0x20,
            Difficulty::Hardest => 0x00,
        };
        dsw2 = (dsw2 & !0x60) | diff_bits;
        self.state.dsw1 = dsw1;
        self.state.dsw2 = dsw2;
        self.state.dsw3 = match self.state.board {
            Tmnt2Board::Lgtnfght => 0xFD, // Stereo sound (bit 1 = 0)
            _ => 0xFF,
        };
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TMN2", 1, |io, _| {
            self.m68k.state(io);
            self.z80.state(io);
            io.bytes(&mut self.state.work_ram);
            state_u16_slice(io, &mut self.state.sprite_ram);
            io.bytes(&mut self.state.sunset_extra);
            io.bytes(&mut self.state.ram_1c0500);
            state_u16_slice(io, &mut self.state.prot_ram);
            io.bytes(&mut self.state.z80_ram);
            self.state.k052109.state(io);
            self.state.k051960.state(io);
            self.state.k053245.state(io);
            self.state.k053251.state(io);
            self.state.k054000.state(io);
            self.state.palette.state(io);
            self.state.eeprom.state(io);
            self.state.ym2151.state(io);
            self.state.k053260.state(io);
            self.state.oki.state(io);
            self.state.tile_rombank.state(io);
            self.state.dim_c.state(io);
            self.state.dim_v.state(io);
            self.state.m68k_irq_pending.state(io);
            self.state.sunset_irq_en.state(io);
            self.state.last_snd_irq.state(io);
            self.state.z80_irq_pending.state(io);
            self.state.z80_nmi_armed.state(io);
            self.state.z80_nmi_ready_at.state(io);
            self.state.in_vblank.state(io);
            self.state.kludge_rng.state(io);
            self.sh1_next_z80.state(io);
            self.mixer.state(io);
        });
        if io.loading() {
            self.last_dimpal = 0xFF;
        }
    }

    fn nvram(&self) -> Option<&[u8]> {
        if matches!(
            self.state.board,
            Tmnt2Board::Tmnt2
                | Tmnt2Board::Ssriders
                | Tmnt2Board::Sunsetbl
                | Tmnt2Board::Blswhstl
                | Tmnt2Board::Thndrx2
        ) {
            Some(&self.state.eeprom.data)
        } else {
            None
        }
    }

    fn load_nvram(&mut self, data: &[u8]) {
        self.state.eeprom.load(data);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.state.work_ram)
    }
}

/// Instantiates a Konami `tmnt2.cpp` family board driver from `rom_set`.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let short = rom_set.desc.shortname;
    let parent = rom_set.desc.canonical_parent();

    let board = if short == "ssridersb" {
        Tmnt2Board::Sunsetbl
    } else {
        match parent {
            "tmnt2" | "qgakumon" => Tmnt2Board::Tmnt2,
            "ssriders" => Tmnt2Board::Ssriders,
            "punkshot" => Tmnt2Board::Punkshot,
            "lgtnfght" => Tmnt2Board::Lgtnfght,
            "blswhstl" => Tmnt2Board::Blswhstl,
            "thndrx2" => Tmnt2Board::Thndrx2,
            _ => Tmnt2Board::Tmnt2,
        }
    };

    let is_qgakumon = parent == "qgakumon";
    let is_2p = rom_set.desc.players <= 2;
    let is_4p_start = matches!(
        short,
        "tmnt2a" | "tmnt2o" | "tmnt24pu" | "ssridersuda" | "ssridersadd" | "ssridersb"
    );

    let (m68k_clock_hz, z80_clock_hz, m68k_irq_level, uses_sh1_nmi, uses_k051960) = match board {
        Tmnt2Board::Tmnt2 | Tmnt2Board::Ssriders => (16_000_000.0, 8_000_000.0, 4, true, false),
        Tmnt2Board::Sunsetbl => (16_000_000.0, 0.0, 4, false, false),
        Tmnt2Board::Blswhstl => (16_000_000.0, 3_579_545.0, 4, true, false),
        Tmnt2Board::Lgtnfght => (12_000_000.0, 3_579_545.0, 5, false, false),
        Tmnt2Board::Punkshot | Tmnt2Board::Thndrx2 => (12_000_000.0, 3_579_545.0, 4, true, true),
    };

    let main_rom = rom_set.require_region("maincpu")?.to_vec();
    let audio_rom = rom_set.region("audiocpu").unwrap_or(&[]).to_vec();
    let k052109_rom = rom_set.require_region("k052109")?.to_vec();
    let sprite_rom = if uses_k051960 {
        rom_set.require_region("k051960")?.to_vec()
    } else {
        rom_set.require_region("k053245")?.to_vec()
    };
    let sample_rom = if board == Tmnt2Board::Sunsetbl {
        rom_set.region("oki").unwrap_or(&[]).to_vec()
    } else {
        rom_set.region("k053260").unwrap_or(&[]).to_vec()
    };

    let tiles_gfx = GfxBank::decode_k052109(&k052109_rom);
    // K051960 uses Base plane order (`false`) on punkshot/thndrx2; K053245 uses reverse (`true`)
    let sprites_gfx = GfxBank::decode_k051960_or_244(&sprite_rom, !uses_k051960);

    let (width, height, origin_x, origin_y) = match board {
        Tmnt2Board::Tmnt2 => (304, 224, 8, 16),
        Tmnt2Board::Ssriders
        | Tmnt2Board::Sunsetbl
        | Tmnt2Board::Punkshot
        | Tmnt2Board::Thndrx2 => (288, 224, 16, 16),
        Tmnt2Board::Lgtnfght | Tmnt2Board::Blswhstl => (320, 224, 0, 16),
    };

    let mut eeprom = Er5911::new();
    if let Some(nv) = rom_set.region("eeprom")
        && nv.iter().any(|&b| b != 0x00 && b != 0xFF)
    {
        eeprom.load(nv);
    }

    let state = Tmnt2State {
        board,
        is_2p,
        is_4p_start,
        is_qgakumon,
        m68k_clock_hz,
        z80_clock_hz,
        m68k_irq_level,
        uses_sh1_nmi,
        uses_k051960,
        main_rom,
        audio_rom,
        k052109_rom,
        sprite_rom,
        sample_rom,
        tiles_gfx,
        sprites_gfx,
        work_ram: vec![0; 0x4000],
        sprite_ram: vec![0; 0x2000],
        sunset_extra: vec![0; 0xC000],
        ram_1c0500: vec![0; 0x80],
        prot_ram: [0; 16],
        z80_ram: vec![0; 0x800],
        k052109: new_k052109(),
        k051960: K051960::new(),
        k053245: K053244::new(0, 0),
        k053251: K053251::new(),
        k054000: K054000::new(),
        palette: KonamiPalette::new(2048, KonamiPalFormat::Xbgr555Be),
        eeprom,
        ym2151: Ym2151::new(),
        k053260: K053260::new(),
        oki: Oki6295::new(true),
        layer_colorbase: [0; 3],
        sprite_colorbase: 0,
        layer_pri: [0; 3],
        tile_rombank: 0,
        dim_c: 0,
        dim_v: 0,
        m68k_irq_pending: false,
        sunset_irq_en: false,
        last_snd_irq: false,
        z80_irq_pending: false,
        z80_nmi_armed: false,
        z80_nmi_ready_at: 0,
        in_vblank: false,
        kludge_rng: 0x1234_5678,
        input: FrameInput::default(),
        dsw1: 0xFF,
        dsw2: 0x42,
        dsw3: 0xFF,
        cpu_speed_pct: 100,
    };

    let mut drv = Tmnt2Driver {
        desc: rom_set.desc,
        m68k: M68kCpu::new(),
        z80: crate::z80::power_on(),
        state,
        surface: KonamiSurface::new(width, height, origin_x, origin_y),
        mixer: new_mixer(),
        ym_buf: Vec::with_capacity(2048),
        pcm_buf: Vec::with_capacity(2048),
        oki_buf: Vec::with_capacity(1024),
        ym_acc: 0.0,
        pcm_acc: 0.0,
        oki_acc: 0.0,
        sh1_next_z80: 64,
        last_dimpal: 0,
    };
    drv.apply_config(config);
    drv.reset();
    Ok(Box::new(drv))
}
