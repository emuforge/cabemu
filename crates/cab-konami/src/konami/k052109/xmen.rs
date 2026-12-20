//! Konami X-Men (2P / 4P / 6P) arcade board driver (`xmen.cpp`, `BSD-3-Clause`).
//!
//! Hardware summary:
//! - Main CPU: Motorola 68000 @ 16 MHz
//! - Sound CPU: Z80 @ 8 MHz (128 KiB banked ROM, 8 KiB RAM)
//! - Video: `K052109` (with 24 KiB extra VRAM) + `K053246`/`K053247` 256-sprite generator +
//!   `K053251` priority encoder + 2048-entry xBGR555 big-endian palette
//! - Audio: `YM2151` @ 4 MHz + `K054539` @ `18.432` MHz + `K054321` comm/volume latch
//! - Support: `ER5911` 128x8-bit serial EEPROM; 2P, 4P, and dual-screen 6P (`576x224`) cabinets

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::AudioMixer;
use cab_sched::levels::{K054539, YM2151, route};
use forge_konami_snd::K054539;
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{
    Er5911, K052109_AUDIO_FRAMES, K052109_TOTAL_LINES, K052109_VBLANK_LINE, interleave_load64_word,
    k053251_sort_3, k053251_sprite_mask, new_k052109, new_mixer,
};
use crate::konami::chips::k052109::K052109Tile;
use crate::konami::chips::k053246::K053247Sprite;
use crate::konami::chips::{
    GfxBank, K052109, K053247, K053251, K054321, K055673Layout, KonamiPalFormat, KonamiPalette,
    KonamiSurface, state_u16_slice,
};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Board family identifier registered in `cab-drivers`.
pub const DRIVER_ID: &str = "konami_xmen";

const LINE_HZ: f64 = 6_000_000.0 / 384.0;
const M68K_CLOCK_HZ: f64 = 16_000_000.0;
const Z80_CLOCK_HZ: f64 = 8_000_000.0;
const YM_CLOCK_HZ: f64 = 4_000_000.0;
const K54539_CLOCK_HZ: u32 = 18_432_000;

/// Packs an X-Men active-low UDLR player byte (bit 0=Up, 1=Down, 2=Left, 3=Right, 4..6=Btn1..3, 7=Coin).
#[inline]
const fn pack_xmen_player(pad: ArcadePad) -> u8 {
    let mut v = 0xFFu8;
    if pad.has(ArcadePad::UP) {
        v &= !0x01;
    }
    if pad.has(ArcadePad::DOWN) {
        v &= !0x02;
    }
    if pad.has(ArcadePad::LEFT) {
        v &= !0x04;
    }
    if pad.has(ArcadePad::RIGHT) {
        v &= !0x08;
    }
    if pad.has(ArcadePad::BTN1) {
        v &= !0x10;
    }
    if pad.has(ArcadePad::BTN2) {
        v &= !0x20;
    }
    if pad.has(ArcadePad::BTN3) {
        v &= !0x40;
    }
    if pad.has(ArcadePad::COIN) {
        v &= !0x80;
    }
    v
}

struct XmenState {
    is_2p: bool,
    is_6p: bool,
    // ROMs & graphics
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    k052109_rom: Vec<u8>,
    k053246_rom: Vec<u8>,
    k054539_rom: Vec<u8>,
    tiles_gfx: GfxBank,
    sprites_gfx: GfxBank,
    // RAM
    ram_101000: Vec<u8>, // 4 KiB
    ram_103000: Vec<u8>, // 4 KiB (xmen6p)
    work_ram: Vec<u8>,   // 16 KiB (0x110000..0x113fff)
    z80_ram: Vec<u8>,    // 8 KiB (0xc000..0xdfff)
    // xmen6p double-buffered sprite/tilemap RAMs
    spriteram_6p: [Vec<u16>; 2],
    tilemap_6p: [Vec<u16>; 4],
    // ASICs
    k052109: K052109,
    k053247: K053247,
    k053251: K053251,
    k054321: K054321,
    palette: KonamiPalette,
    eeprom: Er5911,
    // Sound chips
    ym2151: Ym2151,
    k054539: K054539,
    // Control & video state
    layer_colorbase: [usize; 3],
    sprite_colorbase: usize,
    layer_pri: [u8; 3],
    z80_bank: u8,
    tilemap_select: bool,
    irq3_pending: bool,
    irq5_enable: bool,
    irq5_pending: bool,
    sound_irq_prev: bool,
    z80_irq_pending: bool,
    system_muted: bool,
    in_vblank: bool,
    frame_number: u64,
    // Input / config
    input: FrameInput,
    cpu_speed_pct: u32,
}

impl XmenState {
    fn tile_cb(&self, layer: usize, _bank: u8, raw_code: usize, color: u8) -> K052109Tile {
        let c = usize::from(color);
        let col = if layer == 0 {
            self.layer_colorbase[0] + ((c & 0xF0) >> 4)
        } else {
            self.layer_colorbase[layer] + ((c & 0x7C) >> 2)
        };
        K052109Tile { code: raw_code, color: col, flip_x: false, category: 0 }
    }

    fn sprite_cb(&self, raw_code: usize, w6: u16, _w7: u16) -> K053247Sprite {
        let pri = ((w6 & 0x00E0) >> 4) as u8;
        let mask = k053251_sprite_mask(pri, self.layer_pri, true);
        let color = self.sprite_colorbase + usize::from(w6 & 0x001F);
        let shadow_preset = ((w6 >> 10) & 3) as u8;
        K053247Sprite::normal(raw_code, color, mask, shadow_preset)
    }

    fn field_r(&self) -> bool {
        ((self.frame_number & 1) != 0) ^ self.in_vblank
    }

    fn read_eeprom_port(&self) -> u16 {
        let mut lo = 0x3Fu8;
        let max_p = if self.is_2p { 2 } else { 4 };
        if !self.is_6p {
            for (p, pad) in self.input.pads.iter().enumerate().take(max_p) {
                if pad.has(ArcadePad::SERVICE) {
                    lo &= !(1u8 << p);
                }
            }
        }
        if self.eeprom.do_read() {
            lo |= 0x40;
        }
        if self.eeprom.ready_read() {
            lo |= 0x80;
        }
        let mut hi = 0xFFu8;
        for (p, pad) in self.input.pads.iter().enumerate().take(max_p) {
            if pad.has(ArcadePad::START) {
                hi &= !(1u8 << p);
            }
        }
        if self.input.service_active || self.input.pads[0].has(ArcadePad::TEST) {
            hi &= !0x40;
        }
        if self.is_6p {
            if self.field_r() {
                hi |= 0x80;
            } else {
                hi &= !0x80;
            }
        }
        u16::from_be_bytes([hi, lo])
    }

    fn control_w(&mut self, data: u16, mask: u16) {
        if (mask & 0x00FF) != 0 {
            let lo = (data & 0xFF) as u8;
            let di = (lo & 0x04) != 0;
            let clk = (lo & 0x08) != 0;
            let cs = (lo & 0x10) != 0;
            self.eeprom.write_lines(cs, clk, di);

            self.irq5_enable = (lo & 0x20) != 0;
            if !self.irq5_enable {
                self.irq5_pending = false;
            }
            self.tilemap_select = (lo & 0x80) != 0;
        }
        if (mask & 0xFF00) != 0 {
            let hi = (data >> 8) as u8;
            self.k053247.set_objcha((hi & 0x01) != 0);
            self.k052109.set_rmrd((hi & 0x02) != 0);
            let snd_irq = (hi & 0x04) != 0;
            if !self.sound_irq_prev && snd_irq {
                self.z80_irq_pending = true;
            }
            self.sound_irq_prev = snd_irq;
            self.system_muted = (hi & 0x08) == 0;
        }
    }

    fn read_word_mapped(&mut self, addr: u32) -> u16 {
        let a = addr & 0xFF_FFFE;
        match a {
            0x000000..=0x0FFFFF => {
                let i = a as usize;
                let hi = self.main_rom.get(i).copied().unwrap_or(0);
                let lo = self.main_rom.get(i + 1).copied().unwrap_or(0);
                u16::from_be_bytes([hi, lo])
            }
            0x100000..=0x100FFF => {
                let wo = ((a - 0x100000) >> 1) as usize;
                if self.is_6p { self.spriteram_6p[0][wo] } else { self.k053247.ram_word_r(wo) }
            }
            0x101000..=0x101FFF => {
                let i = (a - 0x101000) as usize;
                u16::from_be_bytes([self.ram_101000[i], self.ram_101000[i + 1]])
            }
            0x102000..=0x102FFF if self.is_6p => {
                self.spriteram_6p[1][((a - 0x102000) >> 1) as usize]
            }
            0x103000..=0x103FFF if self.is_6p => {
                let i = (a - 0x103000) as usize;
                u16::from_be_bytes([self.ram_103000[i], self.ram_103000[i + 1]])
            }
            0x104000..=0x104FFF => self.palette.read_u16(((a - 0x104000) >> 1) as usize),
            0x108040..=0x10805F => {
                u16::from(self.k054321.main_read(((a - 0x108040) >> 1) as usize))
            }
            0x10A000 => {
                let p2 = pack_xmen_player(self.input.pads[1]);
                let p4 = if self.is_2p { 0xFF } else { pack_xmen_player(self.input.pads[3]) };
                u16::from_be_bytes([p4, p2])
            }
            0x10A002 => {
                let p1 = pack_xmen_player(self.input.pads[0]);
                let p3 = if self.is_2p { 0xFF } else { pack_xmen_player(self.input.pads[2]) };
                u16::from_be_bytes([p3, p1])
            }
            0x10A004 => self.read_eeprom_port(),
            0x10A006 if self.is_6p => 0xFFFF,
            0x10A00C => {
                let hi = self.k053247.k053246_r(0, &self.k053246_rom);
                let lo = self.k053247.k053246_r(1, &self.k053246_rom);
                u16::from_be_bytes([hi, lo])
            }
            0x110000..=0x113FFF => {
                let i = (a - 0x110000) as usize;
                u16::from_be_bytes([self.work_ram[i], self.work_ram[i + 1]])
            }
            0x18C000..=0x197FFF => {
                let off = ((a - 0x18C000) >> 1) as usize;
                if self.is_6p {
                    self.tilemap_6p[0][off]
                } else {
                    u16::from(
                        self.k052109.read(off, &self.k052109_rom, |l, b, c, col| {
                            self.tile_cb(l, b, c, col)
                        }),
                    )
                }
            }
            0x1AC000..=0x1B7FFF if self.is_6p => self.tilemap_6p[1][((a - 0x1AC000) >> 1) as usize],
            0x1CC000..=0x1D7FFF if self.is_6p => self.tilemap_6p[2][((a - 0x1CC000) >> 1) as usize],
            0x1EC000..=0x1F7FFF if self.is_6p => self.tilemap_6p[3][((a - 0x1EC000) >> 1) as usize],
            _ => 0,
        }
    }

    fn write_masked(&mut self, addr: u32, data: u16, mask: u16) {
        let a = addr & 0xFF_FFFE;
        match a {
            0x100000..=0x100FFF => {
                let wo = ((a - 0x100000) >> 1) as usize;
                if self.is_6p {
                    self.spriteram_6p[0][wo] = (self.spriteram_6p[0][wo] & !mask) | (data & mask);
                } else {
                    self.k053247.ram_word_w(wo, data, mask);
                }
            }
            0x101000..=0x101FFF => {
                let i = (a - 0x101000) as usize;
                if (mask & 0xFF00) != 0 {
                    self.ram_101000[i] = (data >> 8) as u8;
                }
                if (mask & 0x00FF) != 0 {
                    self.ram_101000[i + 1] = (data & 0xFF) as u8;
                }
            }
            0x102000..=0x102FFF if self.is_6p => {
                let wo = ((a - 0x102000) >> 1) as usize;
                self.spriteram_6p[1][wo] = (self.spriteram_6p[1][wo] & !mask) | (data & mask);
            }
            0x103000..=0x103FFF if self.is_6p => {
                let i = (a - 0x103000) as usize;
                if (mask & 0xFF00) != 0 {
                    self.ram_103000[i] = (data >> 8) as u8;
                }
                if (mask & 0x00FF) != 0 {
                    self.ram_103000[i + 1] = (data & 0xFF) as u8;
                }
            }
            0x104000..=0x104FFF => {
                self.palette.write_u16(((a - 0x104000) >> 1) as usize, data, mask);
            }
            0x108000 => self.control_w(data, mask),
            0x108020..=0x108027 => {
                let base = (a - 0x108020) as usize;
                if (mask & 0xFF00) != 0 {
                    self.k053247.k053246_w(base, (data >> 8) as u8);
                }
                if (mask & 0x00FF) != 0 {
                    self.k053247.k053246_w(base + 1, (data & 0xFF) as u8);
                }
            }
            0x108040..=0x10805F if (mask & 0x00FF) != 0 => {
                self.k054321.main_write(((a - 0x108040) >> 1) as usize, (data & 0xFF) as u8);
            }
            0x108060..=0x10807F if (mask & 0x00FF) != 0 => {
                self.k053251.write(((a - 0x108060) >> 1) as usize, (data & 0xFF) as u8);
            }
            0x110000..=0x113FFF => {
                let i = (a - 0x110000) as usize;
                if (mask & 0xFF00) != 0 {
                    self.work_ram[i] = (data >> 8) as u8;
                }
                if (mask & 0x00FF) != 0 {
                    self.work_ram[i + 1] = (data & 0xFF) as u8;
                }
            }
            0x18C000..=0x197FFF => {
                let off = ((a - 0x18C000) >> 1) as usize;
                if self.is_6p {
                    self.tilemap_6p[0][off] = (self.tilemap_6p[0][off] & !mask) | (data & mask);
                    if a == 0x18FA00 && (mask & 0x00FF) != 0 {
                        let (_, _, clear_irq) = self.k052109.write(0x1D00, (data & 0xFF) as u8);
                        if clear_irq {
                            self.irq3_pending = false;
                        }
                    }
                } else if (mask & 0x00FF) != 0 {
                    let (_, _, clear_irq) = self.k052109.write(off, (data & 0xFF) as u8);
                    if clear_irq {
                        self.irq3_pending = false;
                    }
                }
            }
            0x1AC000..=0x1B7FFF if self.is_6p => {
                let off = ((a - 0x1AC000) >> 1) as usize;
                self.tilemap_6p[1][off] = (self.tilemap_6p[1][off] & !mask) | (data & mask);
            }
            0x1CC000..=0x1D7FFF if self.is_6p => {
                let off = ((a - 0x1CC000) >> 1) as usize;
                self.tilemap_6p[2][off] = (self.tilemap_6p[2][off] & !mask) | (data & mask);
            }
            0x1EC000..=0x1F7FFF if self.is_6p => {
                let off = ((a - 0x1EC000) >> 1) as usize;
                self.tilemap_6p[3][off] = (self.tilemap_6p[3][off] & !mask) | (data & mask);
            }
            _ => {}
        }
    }
}

impl M68kBus for XmenState {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let a = addr & 0xFF_FFFF;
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
        if self.irq5_pending && self.irq5_enable {
            return 5;
        }
        if self.irq3_pending && self.k052109.irq_enabled() {
            return 3;
        }
        0
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level == 5 {
            self.irq5_pending = false;
        } else if level == 3 {
            self.irq3_pending = false;
        }
        None
    }
}

struct XmenZ80Bus<'a> {
    st: &'a mut XmenState,
}

impl Z80Bus for XmenZ80Bus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.st.audio_rom.get(usize::from(addr)).copied().unwrap_or(0),
            0x8000..=0xBFFF => {
                let off = usize::from(self.st.z80_bank & 7) * 0x4000 + usize::from(addr - 0x8000);
                self.st.audio_rom.get(off).copied().unwrap_or(0)
            }
            0xC000..=0xDFFF => self.st.z80_ram[usize::from(addr - 0xC000)],
            0xE000..=0xE22F => self.st.k054539.read(addr - 0xE000),
            0xE800..=0xEC01 if (addr & 0xFBFE) == 0xE800 => self.st.ym2151.read_status(),
            0xF000..=0xF003 => self.st.k054321.sound_read(usize::from(addr - 0xF000)),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0xC000..=0xDFFF => self.st.z80_ram[usize::from(addr - 0xC000)] = val,
            0xE000..=0xE22F => {
                self.st.k054539.write(addr - 0xE000, val, Some(&self.st.k054539_rom));
            }
            0xE800 | 0xEC00 => self.st.ym2151.write_address(val),
            0xE801 | 0xEC01 => self.st.ym2151.write_data(val),
            0xF000..=0xF003 => self.st.k054321.sound_write(usize::from(addr - 0xF000), val),
            0xF800 => self.st.z80_bank = val & 0x07,
            _ => {}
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

/// Konami X-Men arcade board driver.
pub struct XmenDriver {
    desc: &'static RomSetDesc,
    m68k: M68kCpu,
    z80: Z80Cpu,
    state: XmenState,
    surface: KonamiSurface,
    surface_6p: [KonamiSurface; 2],
    mixer: AudioMixer,
    ym_buf: Vec<i16>,
    pcm_buf: Vec<i16>,
    ym_acc: f64,
    pcm_acc: f64,
}

impl XmenDriver {
    fn render_into_surface(st: &mut XmenState, dst: &mut KonamiSurface) {
        const CI: [usize; 3] = [K053251::CI3, K053251::CI0, K053251::CI2];
        let bg_colorbase = st.k053251.get_palette_index(K053251::CI4);
        st.sprite_colorbase = st.k053251.get_palette_index(K053251::CI1);
        for (i, &ci) in CI.iter().enumerate() {
            st.layer_colorbase[i] = st.k053251.get_palette_index(ci);
        }
        let raw_pri = [
            st.k053251.get_priority(CI[0]),
            st.k053251.get_priority(CI[1]),
            st.k053251.get_priority(CI[2]),
        ];
        let (order, sorted_pri) = k053251_sort_3(raw_pri);
        st.layer_pri = sorted_pri;

        // Per xmen.cpp: note the '+1' in backdrop color index
        let bg = st.palette.get(16 * bg_colorbase + 1);
        dst.clear(bg);

        let tile_cb = |l, b, c, col| st.tile_cb(l, b, c, col);
        st.k052109.draw_layer(
            dst,
            order[0],
            &st.tiles_gfx,
            &st.palette,
            false,
            None,
            1,
            0xFF,
            tile_cb,
        );
        st.k052109.draw_layer(
            dst,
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
            dst,
            order[2],
            &st.tiles_gfx,
            &st.palette,
            false,
            None,
            4,
            0xFF,
            tile_cb,
        );

        st.k053247
            .draw_sprites(dst, &st.sprites_gfx, &st.palette, |c, w6, w7| st.sprite_cb(c, w6, w7));
    }

    fn update_6p_half(&mut self) {
        let half = usize::from(self.state.field_r());
        self.state.k053247.ram.copy_from_slice(&self.state.spriteram_6p[half]);
        let tm_idx = half + if self.state.tilemap_select { 2 } else { 0 };
        for offset in 0..0x6000 {
            if (tm_idx == 0 || (offset != 0x1C00 && offset != 0x1C80 && offset != 0x1E80))
                && offset != 0x1D00
            {
                let v = (self.state.tilemap_6p[tm_idx][offset] & 0xFF) as u8;
                let _ = self.state.k052109.write(offset, v);
            }
        }
        Self::render_into_surface(&mut self.state, &mut self.surface_6p[half]);
    }

    fn compose_6p_screen(&mut self) {
        let dst = self.surface.fb.rgba_mut();
        let left = self.surface_6p[0].fb.rgba();
        let right = self.surface_6p[1].fb.rgba();
        for y in 0..224 {
            let src_row = y * 288 * 4;
            let dst_row = y * 576 * 4;
            dst[dst_row..dst_row + 288 * 4].copy_from_slice(&left[src_row..src_row + 288 * 4]);
            dst[dst_row + 288 * 4..dst_row + 576 * 4]
                .copy_from_slice(&right[src_row..src_row + 288 * 4]);
        }
    }

    fn step_audio_line(&mut self, render_audio: bool) {
        let ym_per_line = (YM_CLOCK_HZ / 64.0) / LINE_HZ;
        self.ym_acc += ym_per_line;
        let ym_steps = self.ym_acc as u32;
        self.ym_acc -= f64::from(ym_steps);
        if render_audio {
            for _ in 0..ym_steps {
                let (l, r) = self.state.ym2151.step_sample();
                // xmen swaps L/R channels
                self.ym_buf.push(r);
                self.ym_buf.push(l);
            }
        } else {
            self.state.ym2151.step_timers_only(ym_steps);
        }

        let pcm_per_line = self.state.k054539.sample_rate() / LINE_HZ;
        self.pcm_acc += pcm_per_line;
        let pcm_steps = self.pcm_acc as u32;
        self.pcm_acc -= f64::from(pcm_steps);
        for _ in 0..pcm_steps {
            let (l, r) = self.state.k054539.step_sample_stereo(&self.state.k054539_rom);
            if render_audio {
                self.pcm_buf.push(r);
                self.pcm_buf.push(l);
            }
        }
    }
}

impl ArcadeDriver for XmenDriver {
    /// The six-player cabinet has two monitors side by side.
    fn monitors(&self) -> (u32, u32) {
        if self.rom_set().screen.width > 400 { (2, 1) } else { (1, 1) }
    }

    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        if self.state.is_6p {
            "Konami X-Men 6P (M68000 16 MHz + Z80 + K052109 + K053247 + K053251 + YM2151 + K054539)"
                .to_owned()
        } else {
            "Konami X-Men (M68000 16 MHz + Z80 + K052109 + K053247 + K053251 + YM2151 + K054539)"
                .to_owned()
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.input = *input;
        self.state.frame_number = self.state.frame_number.wrapping_add(1);
        if render_audio {
            self.ym_buf.clear();
            self.pcm_buf.clear();
        }

        let m68k_line =
            (((M68K_CLOCK_HZ / LINE_HZ) as u64) * u64::from(self.state.cpu_speed_pct)) / 100;
        let z80_line = (Z80_CLOCK_HZ / LINE_HZ) as u64;

        for line in 0..K052109_TOTAL_LINES {
            self.state.in_vblank = line >= K052109_VBLANK_LINE;
            if line == 0 && self.state.irq5_enable && self.state.k053247.is_irq_enabled() {
                self.state.irq5_pending = true;
                self.m68k.invalidate_irq_cache();
            }
            if line == K052109_VBLANK_LINE {
                if self.state.is_6p {
                    self.update_6p_half();
                }
                if self.state.k052109.irq_enabled() {
                    self.state.irq3_pending = true;
                    self.m68k.invalidate_irq_cache();
                }
            }

            let m_target = self.m68k.cycles() + m68k_line;
            self.m68k.run(&mut self.state, m_target);

            let z_target = self.z80.cycles() + z80_line;
            let mut zbus = XmenZ80Bus { st: &mut self.state };
            self.z80.run(&mut zbus, z_target);

            self.step_audio_line(render_audio);
        }

        if render_video {
            if self.state.is_6p {
                self.compose_6p_screen();
            } else {
                Self::render_into_surface(&mut self.state, &mut self.surface);
            }
        }

        if render_audio {
            self.mixer.begin_frame(K052109_AUDIO_FRAMES);
            if !self.state.system_muted {
                let (gl, gr) = self.state.k054321.stereo_gains_q8();
                let master = (gl + gr) / 2;
                let ym_gain = (route(0.20, YM2151) * master) >> 8;
                let pcm_gain = (route(1.0, K054539) * master) >> 8;
                self.mixer.mix_resampled_stereo(&self.ym_buf, ym_gain);
                self.mixer.mix_resampled_stereo(&self.pcm_buf, pcm_gain);
            }
            self.mixer.finish_frame(false);
        }
    }

    fn reset(&mut self) {
        self.state.ram_101000.fill(0);
        self.state.ram_103000.fill(0);
        self.state.work_ram.fill(0);
        self.state.z80_ram.fill(0);
        for s in &mut self.state.spriteram_6p {
            s.fill(0);
        }
        for t in &mut self.state.tilemap_6p {
            t.fill(0);
        }
        self.state.k052109.reset();
        self.state.k053247.reset();
        self.state.k053251.reset();
        self.state.k054321.reset();
        self.state.palette.reset();
        self.state.eeprom.reset_bus();
        self.state.ym2151.reset();
        self.state.k054539.reset();
        self.state.layer_colorbase = [0; 3];
        self.state.sprite_colorbase = 0;
        self.state.layer_pri = [0; 3];
        self.state.z80_bank = 0;
        self.state.tilemap_select = false;
        self.state.irq3_pending = false;
        self.state.irq5_enable = false;
        self.state.irq5_pending = false;
        self.state.sound_irq_prev = false;
        self.state.z80_irq_pending = false;
        self.state.system_muted = true;
        self.state.in_vblank = false;
        self.state.frame_number = 0;
        self.ym_acc = 0.0;
        self.pcm_acc = 0.0;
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
    }

    fn fast_boot_frames(&self) -> usize {
        660
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"XMEN", 1, |io, _| {
            self.m68k.state(io);
            self.z80.state(io);
            io.bytes(&mut self.state.ram_101000);
            io.bytes(&mut self.state.ram_103000);
            io.bytes(&mut self.state.work_ram);
            io.bytes(&mut self.state.z80_ram);
            for s in &mut self.state.spriteram_6p {
                state_u16_slice(io, s);
            }
            for t in &mut self.state.tilemap_6p {
                state_u16_slice(io, t);
            }
            self.state.k052109.state(io);
            self.state.k053247.state(io);
            self.state.k053251.state(io);
            self.state.k054321.state(io);
            self.state.palette.state(io);
            self.state.eeprom.state(io);
            self.state.ym2151.state(io);
            self.state.k054539.state(io);
            self.state.z80_bank.state(io);
            self.state.tilemap_select.state(io);
            self.state.irq3_pending.state(io);
            self.state.irq5_enable.state(io);
            self.state.irq5_pending.state(io);
            self.state.sound_irq_prev.state(io);
            self.state.z80_irq_pending.state(io);
            self.state.system_muted.state(io);
            self.state.in_vblank.state(io);
            self.state.frame_number.state(io);
            for acc in [&mut self.ym_acc, &mut self.pcm_acc] {
                let mut bits = acc.to_bits();
                bits.state(io);
                if io.loading() {
                    *acc = f64::from_bits(bits);
                }
            }
            self.mixer.state(io);
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.state.eeprom.data)
    }

    fn load_nvram(&mut self, data: &[u8]) {
        self.state.eeprom.load(data);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.state.work_ram)
    }
}

/// Instantiates a Konami X-Men arcade board driver from `rom_set`.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let short = rom_set.desc.shortname;
    let is_6p = short.starts_with("xmen6p");
    let is_2p = rom_set.desc.players <= 2;

    let main_rom = rom_set.require_region("maincpu")?.to_vec();
    let audio_rom = rom_set.region("audiocpu").unwrap_or(&[]).to_vec();
    let k052109_rom = rom_set.require_region("k052109")?.to_vec();
    let k053246_raw = rom_set.require_region("k053246")?;
    let k053246_rom = interleave_load64_word(k053246_raw);
    let k054539_rom = rom_set.region("k054539").unwrap_or(&[]).to_vec();

    let tiles_gfx = GfxBank::decode_k052109(&k052109_rom);
    let sprites_gfx = GfxBank::decode_k055673(&k053246_rom, K055673Layout::Normal4Bpp);

    let mut eeprom = Er5911::new();
    if let Some(nv) = rom_set.region("eeprom")
        && nv.iter().any(|&b| b != 0x00 && b != 0xFF)
    {
        eeprom.load(nv);
    }

    let state = XmenState {
        is_2p,
        is_6p,
        main_rom,
        audio_rom,
        k052109_rom,
        k053246_rom,
        k054539_rom,
        tiles_gfx,
        sprites_gfx,
        ram_101000: vec![0; 0x1000],
        ram_103000: vec![0; 0x1000],
        work_ram: vec![0; 0x4000],
        z80_ram: vec![0; 0x2000],
        spriteram_6p: [vec![0; 0x800], vec![0; 0x800]],
        tilemap_6p: [vec![0; 0x6000], vec![0; 0x6000], vec![0; 0x6000], vec![0; 0x6000]],
        k052109: new_k052109(),
        k053247: K053247::new(4, -43, -2),
        k053251: K053251::new(),
        k054321: K054321::new(),
        palette: KonamiPalette::new(2048, KonamiPalFormat::Xbgr555Be),
        eeprom,
        ym2151: Ym2151::new(),
        k054539: K054539::with_clock(K54539_CLOCK_HZ),
        layer_colorbase: [0; 3],
        sprite_colorbase: 0,
        layer_pri: [0; 3],
        z80_bank: 0,
        tilemap_select: false,
        irq3_pending: false,
        irq5_enable: false,
        irq5_pending: false,
        sound_irq_prev: false,
        z80_irq_pending: false,
        system_muted: true,
        in_vblank: false,
        frame_number: 0,
        input: FrameInput::default(),
        cpu_speed_pct: 100,
    };

    let surface = if is_6p {
        KonamiSurface::new(576, 224, 0, 16)
    } else {
        KonamiSurface::new(304, 224, 8, 16)
    };
    let surface_6p = [KonamiSurface::new(288, 224, 0, 16), KonamiSurface::new(288, 224, 32, 16)];

    let mut drv = XmenDriver {
        desc: rom_set.desc,
        m68k: M68kCpu::new(),
        z80: crate::z80::power_on(),
        state,
        surface,
        surface_6p,
        mixer: new_mixer(),
        ym_buf: Vec::with_capacity(2048),
        pcm_buf: Vec::with_capacity(2048),
        ym_acc: 0.0,
        pcm_acc: 0.0,
    };
    drv.apply_config(config);
    drv.reset();
    Ok(Box::new(drv))
}
