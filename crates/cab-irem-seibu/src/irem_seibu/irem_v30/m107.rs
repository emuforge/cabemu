//! Irem M107 arcade board family driver.
//!
//! Supports all 6 sets from MAME `src/mame/irem/m107.cpp` (BSD-3-Clause):
//! `airass`, `firebarr`, `dsoccr94`, `dsoccr94k`, `wpksoc`, `kftgoal`.
//!
//! Hardware:
//! - Main CPU: NEC V33 @ 14 MHz (10 MHz on `dsoccr94`) + NEC uPD71059C / 8259A PIC
//! - Sound CPU: NEC V35 @ 14.318181 MHz with per-game Software Guard opcode decryption
//! - Sound chips: Yamaha YM2151 @ 3.579545 MHz + Irem GA20 4-ch PCM @ 3.579545 MHz
//! - Video: 4 scrolling 512x512 playfields with rowscroll/rowselect, buffered sprites
//!   (direct or `sprtable` multi-part sprites), 2048-color xBGR555 palette, raster split IRQ.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{YM2151, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_irem_ga20::IremGa20;
use forge_state::{StateIo, Stateful};
use forge_v30::{Bus as V30Bus, Model as V30Model, V30};
use forge_ym2151::Ym2151;

use crate::irem_seibu::irem_v30::common::{
    Eeprom2864, Pic8259, SoundLatch8, decode_8x8_m107, decode_16x16_planar4_split,
    decode_16x16_planar4_swapped, xbgr555_to_rgba,
};
use crate::irem_seibu::irem_v30::irem_cpu::{
    DSOCCR94_DECRYPT, GUNFORCE_DECRYPT, LEAGUEMAN_DECRYPT, RTYPELEO_DECRYPT,
};
use crate::irem_seibu::irem_v30::m107_roms;
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Driver identifier registered in `cab-drivers`.
pub const DRIVER_ID: &str = "m107";

/// Native visible width in pixels (`400 - 80`).
const SCREEN_W: usize = 320;
/// Native visible height in pixels (`248 - 8`).
const SCREEN_H: usize = 240;
/// First visible X coordinate in MAME screen space.
const VIS_MIN_X: i32 = 80;
/// First visible Y coordinate in MAME screen space.
const VIS_MIN_Y: i32 = 8;
/// Total scanlines per frame.
const VTOTAL: usize = 256;
/// Vertical refresh rate in Hz.
const REFRESH_HZ: f64 = 60.0;
/// Sound NEC V35 clock (`14.318181 MHz`).
const SOUND_CPU_HZ: f64 = 14_318_181.0;
/// YM2151 and GA20 clock (`3.579545 MHz`).
const SOUND_CHIP_HZ: u32 = 3_579_545;

/// Board sub-variant in the M107 family.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum M107Kind {
    /// Air Assault / Fire Barrel (`0x00000..0xBFFFF` unbanked ROM, `sprtable` sprites).
    Firebarr,
    /// Dream Soccer '94 (`0xA0000..0xBFFFF` banked ROM, direct sprites, 4P).
    Dsoccr94,
    /// World PK Soccer / Kick for the Goal (`0x00000..0x7FFFF` ROM + extra I/O + EEPROM).
    Wpksoc,
}

#[derive(Clone, Copy)]
struct M107Profile {
    kind: M107Kind,
    main_hz: f64,
    sound_decrypt: &'static [u8; 256],
    swapped_sprites: bool,
    use_sprtable: bool,
    default_dsw: u16,
    default_dsw3: u8,
}

fn profile_for(shortname: &str) -> M107Profile {
    match shortname {
        "airass" => M107Profile {
            kind: M107Kind::Firebarr,
            main_hz: 14_000_000.0,
            sound_decrypt: &GUNFORCE_DECRYPT,
            swapped_sprites: false,
            use_sprtable: true,
            default_dsw: 0xFFBF,
            default_dsw3: 0xEB,
        },
        "firebarr" => M107Profile {
            kind: M107Kind::Firebarr,
            main_hz: 14_000_000.0,
            sound_decrypt: &RTYPELEO_DECRYPT,
            swapped_sprites: true,
            use_sprtable: true,
            default_dsw: 0xFFBF,
            default_dsw3: 0xEB,
        },
        "dsoccr94" | "dsoccr94k" => M107Profile {
            kind: M107Kind::Dsoccr94,
            main_hz: 10_000_000.0,
            sound_decrypt: &DSOCCR94_DECRYPT,
            swapped_sprites: false,
            use_sprtable: false,
            default_dsw: 0xFFBF,
            default_dsw3: 0xFF,
        },
        "wpksoc" | "kftgoal" => M107Profile {
            kind: M107Kind::Wpksoc,
            main_hz: 14_000_000.0,
            sound_decrypt: &LEAGUEMAN_DECRYPT,
            swapped_sprites: true,
            use_sprtable: false,
            default_dsw: 0x0000,
            default_dsw3: 0x00,
        },
        _ => profile_for("firebarr"),
    }
}

/// Shared M107 board state accessed by the main V33 and sound V35 buses.
struct M107State {
    profile: M107Profile,
    main_rom: Vec<u8>,
    sound_rom: Vec<u8>,
    ga20_rom: Vec<u8>,
    sprtable_rom: Vec<u8>,
    tiles: Vec<u8>,
    num_tiles: usize,
    sprites: Vec<u8>,
    num_sprites: usize,

    /// System work RAM (`0xE0000..=0xEFFFF`, 64 KiB).
    work_ram: Vec<u8>,
    /// Tilemap / rowscroll / rowselect VRAM (`0xD0000..=0xDFFFF`, 64 KiB).
    vram: Vec<u8>,
    /// Sound V35 RAM (`0xA0000..=0xA3FFF`, 16 KiB).
    sound_ram: Vec<u8>,
    /// Live sprite RAM (`0xF8000..=0xF8FFF`, 2048 words).
    spriteram: Vec<u16>,
    /// Buffered sprite RAM copied on port `0xB0` write (2048 words).
    spriteram_buf: Vec<u16>,
    /// Palette RAM (`0xF9000..=0xF9FFF`, 2048 words of `xBGR_555`).
    paletteram: Vec<u16>,
    /// Expanded 2048-entry RGBA8888 palette.
    palette_rgba: Vec<[u8; 4]>,
    /// Optional EEPROM (`wpksoc`/`kftgoal`).
    eeprom: Option<Eeprom2864>,

    /// NEC uPD71059C / 8259A PIC.
    pic: Pic8259,
    /// Main -> Sound command latch (`INTP1` on sound V35).
    soundlatch: SoundLatch8,
    /// Sound -> Main response latch (`IR3` on main PIC).
    soundlatch2: SoundLatch8,
    /// Yamaha YM2151 FM synthesizer (`INTP0` on sound V35).
    ym2151: Ym2151,
    /// Irem GA20 4-channel PCM player.
    ga20: IremGa20,

    /// Banked ROM entry index (`0..4`) for `dsoccr94`.
    main_bank: usize,
    /// Sound CPU reset line state.
    sound_in_reset: bool,
    /// 16 video control words (`0x80..=0x9F`).
    control: [u16; 16],
    /// Sprite display enable (`!(data & 0x1000)` on `spritebuffer_w`).
    sprite_display: bool,
    /// Raster IRQ scanline position (`control[15] - 128`).
    raster_irq_pos: i32,
    /// True while scanline is in vertical blank (`>= 248` or `< 8`).
    in_vblank: bool,

    p1_p2: u16,
    coins_dsw3: u16,
    dsw: u16,
    p3_p4: u16,
    config: DriverConfig,
}

impl M107State {
    fn reset(&mut self) {
        self.work_ram.fill(0);
        self.vram.fill(0);
        self.sound_ram.fill(0);
        self.spriteram.fill(0);
        self.spriteram_buf.fill(0);
        self.paletteram.fill(0);
        self.palette_rgba.fill([0, 0, 0, 0xFF]);
        self.pic.reset();
        self.soundlatch.reset();
        self.soundlatch2.reset();
        self.ym2151.reset();
        self.ga20.reset();
        self.main_bank = 0;
        self.sound_in_reset = false;
        self.control = [0; 16];
        self.sprite_display = false;
        self.raster_irq_pos = -1;
        self.in_vblank = false;
        self.p1_p2 = 0xFFFF;
        self.dsw = self.effective_dsw(false);
        self.coins_dsw3 = (u16::from(self.profile.default_dsw3) << 8) | 0x007F;
        self.p3_p4 = 0xFFFF;
    }

    fn effective_dsw(&self, service_active: bool) -> u16 {
        let mut dsw = self.profile.default_dsw;
        if self.profile.kind != M107Kind::Wpksoc {
            if self.config.free_play {
                dsw = (dsw | 0x0800) & !0xF000;
            }
            if service_active {
                dsw &= !0x0080;
            }
        }
        dsw
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let p3 = input.pads[2];
        let p4 = input.pads[3];

        let mut p12 = 0xFFFFu16;
        if p1.has(ArcadePad::RIGHT) {
            p12 &= !0x0001;
        }
        if p1.has(ArcadePad::LEFT) {
            p12 &= !0x0002;
        }
        if p1.has(ArcadePad::DOWN) {
            p12 &= !0x0004;
        }
        if p1.has(ArcadePad::UP) {
            p12 &= !0x0008;
        }
        if p1.has(ArcadePad::BTN3) {
            p12 &= !0x0020;
        }
        if p1.has(ArcadePad::BTN2) {
            p12 &= !0x0040;
        }
        if p1.has(ArcadePad::BTN1) {
            p12 &= !0x0080;
        }

        if p2.has(ArcadePad::RIGHT) {
            p12 &= !0x0100;
        }
        if p2.has(ArcadePad::LEFT) {
            p12 &= !0x0200;
        }
        if p2.has(ArcadePad::DOWN) {
            p12 &= !0x0400;
        }
        if p2.has(ArcadePad::UP) {
            p12 &= !0x0800;
        }
        if p2.has(ArcadePad::BTN3) {
            p12 &= !0x2000;
        }
        if p2.has(ArcadePad::BTN2) {
            p12 &= !0x4000;
        }
        if p2.has(ArcadePad::BTN1) {
            p12 &= !0x8000;
        }
        self.p1_p2 = p12;

        let mut coins = (u16::from(self.profile.default_dsw3) << 8) | 0x007F;
        if p1.has(ArcadePad::START) {
            coins &= !0x0001;
        }
        if p2.has(ArcadePad::START) {
            coins &= !0x0002;
        }
        if p1.has(ArcadePad::COIN) {
            coins &= !0x0004;
        }
        if p2.has(ArcadePad::COIN) {
            coins &= !0x0008;
        }
        if p1.has(ArcadePad::SERVICE) {
            coins &= !0x0010;
        }
        if p1.has(ArcadePad::TEST) {
            coins &= !0x0020;
        }
        self.coins_dsw3 = coins;
        self.dsw = self.effective_dsw(input.service_active);

        let mut p34 = 0xFFFFu16;
        if self.profile.kind == M107Kind::Dsoccr94 {
            if p3.has(ArcadePad::RIGHT) {
                p34 &= !0x0001;
            }
            if p3.has(ArcadePad::LEFT) {
                p34 &= !0x0002;
            }
            if p3.has(ArcadePad::DOWN) {
                p34 &= !0x0004;
            }
            if p3.has(ArcadePad::UP) {
                p34 &= !0x0008;
            }
            if p3.has(ArcadePad::START) {
                p34 &= !0x0010;
            }
            if p3.has(ArcadePad::COIN) {
                p34 &= !0x0020;
            }
            if p3.has(ArcadePad::BTN2) {
                p34 &= !0x0040;
            }
            if p3.has(ArcadePad::BTN1) {
                p34 &= !0x0080;
            }
            if p4.has(ArcadePad::RIGHT) {
                p34 &= !0x0100;
            }
            if p4.has(ArcadePad::LEFT) {
                p34 &= !0x0200;
            }
            if p4.has(ArcadePad::DOWN) {
                p34 &= !0x0400;
            }
            if p4.has(ArcadePad::UP) {
                p34 &= !0x0800;
            }
            if p4.has(ArcadePad::START) {
                p34 &= !0x1000;
            }
            if p4.has(ArcadePad::COIN) {
                p34 &= !0x2000;
            }
            if p4.has(ArcadePad::BTN2) {
                p34 &= !0x4000;
            }
            if p4.has(ArcadePad::BTN1) {
                p34 &= !0x8000;
            }
        }
        self.p3_p4 = p34;
    }

    #[inline]
    fn main_read_u8(&mut self, addr: u32) -> u8 {
        let a = addr & 0xF_FFFF;
        if a < 0x80000 {
            return self.main_rom[a as usize];
        }
        if a >= 0xFFFF0 {
            let off = 0x7FFF0 + (a - 0xFFFF0) as usize;
            return self.main_rom.get(off).copied().unwrap_or(0xFF);
        }
        match a {
            0x00000..=0x7FFFF => self.main_rom.get(a as usize).copied().unwrap_or(0xFF),
            0x80000..=0x9FFFF if self.profile.kind != M107Kind::Wpksoc => {
                self.main_rom.get(a as usize).copied().unwrap_or(0xFF)
            }
            0xA0000..=0xBFFFF => match self.profile.kind {
                M107Kind::Firebarr => self.main_rom.get(a as usize).copied().unwrap_or(0xFF),
                M107Kind::Dsoccr94 => {
                    let off = 0x80000 + self.main_bank * 0x20000 + (a - 0xA0000) as usize;
                    self.main_rom.get(off).copied().unwrap_or(0xFF)
                }
                M107Kind::Wpksoc => 0xFF,
            },
            0xD0000..=0xDFFFF => self.vram[(a - 0xD0000) as usize],
            0xE0000..=0xEFFFF => self.work_ram[(a - 0xE0000) as usize],
            0xF0000..=0xF0005 if self.profile.kind == M107Kind::Wpksoc => {
                if a == 0xF0000 {
                    0x40
                } else {
                    0x00
                }
            }
            0xF8000..=0xF8FFF => {
                let off = (a - 0xF8000) as usize;
                let w = self.spriteram[off >> 1];
                if off & 1 == 0 { w as u8 } else { (w >> 8) as u8 }
            }
            0xF9000..=0xF9FFF => {
                let off = (a - 0xF9000) as usize;
                let w = self.paletteram[off >> 1];
                if off & 1 == 0 { w as u8 } else { (w >> 8) as u8 }
            }
            _ => 0xFF,
        }
    }

    #[inline]
    fn main_write_u8(&mut self, addr: u32, val: u8) {
        let a = addr & 0xF_FFFF;
        match a {
            0xD0000..=0xDFFFF => self.vram[(a - 0xD0000) as usize] = val,
            0xE0000..=0xEFFFF => self.work_ram[(a - 0xE0000) as usize] = val,
            0xF8000..=0xF8FFF => {
                let off = (a - 0xF8000) as usize;
                let slot = &mut self.spriteram[off >> 1];
                if off & 1 == 0 {
                    *slot = (*slot & 0xFF00) | u16::from(val);
                } else {
                    *slot = (*slot & 0x00FF) | (u16::from(val) << 8);
                }
            }
            0xF9000..=0xF9FFF => {
                let off = (a - 0xF9000) as usize;
                let idx = off >> 1;
                let cur = self.paletteram[idx];
                let next = if off & 1 == 0 {
                    (cur & 0xFF00) | u16::from(val)
                } else {
                    (cur & 0x00FF) | (u16::from(val) << 8)
                };
                self.paletteram[idx] = next;
                self.palette_rgba[idx] = xbgr555_to_rgba(next);
            }
            _ => {}
        }
    }

    fn main_in_u8(&mut self, port: u16) -> u8 {
        match port {
            0x00 => self.p1_p2 as u8,
            0x01 => (self.p1_p2 >> 8) as u8,
            0x02 => (self.coins_dsw3 as u8 & 0x7F) | if self.in_vblank { 0x80 } else { 0x00 },
            0x03 => (self.coins_dsw3 >> 8) as u8,
            0x04 => self.dsw as u8,
            0x05 => (self.dsw >> 8) as u8,
            0x06 => self.p3_p4 as u8,
            0x07 => (self.p3_p4 >> 8) as u8,
            0x08 => {
                let v = self.soundlatch2.read_ack();
                self.pic.set_ir(3, false);
                v
            }
            0x40 => self.pic.read(0),
            0x42 => self.pic.read(1),
            0xC0..=0xC3 if self.profile.kind == M107Kind::Wpksoc => {
                if port == 0xC0 {
                    0x02
                } else {
                    0x00
                }
            }
            _ => 0xFF,
        }
    }

    fn main_out_u8(&mut self, port: u16, val: u8) {
        match port {
            0x00 => self.soundlatch.write(val),
            0x06 if self.profile.kind == M107Kind::Dsoccr94 => {
                self.main_bank = usize::from((val & 0x06) >> 1);
            }
            0x40 => self.pic.write(0, val),
            0x42 => self.pic.write(1, val),
            0x80..=0x9F => {
                let off = usize::from(port - 0x80);
                let idx = off >> 1;
                if off & 1 == 0 {
                    self.control[idx] = (self.control[idx] & 0xFF00) | u16::from(val);
                } else {
                    self.control[idx] = (self.control[idx] & 0x00FF) | (u16::from(val) << 8);
                }
                if idx == 15 {
                    self.raster_irq_pos = i32::from(self.control[15]) - 128;
                    self.pic.set_ir(2, false);
                }
            }
            0xB0 => {
                self.sprite_display = true;
                self.spriteram_buf.copy_from_slice(&self.spriteram);
            }
            0xB1 => {
                self.sprite_display = (val & 0x10) == 0;
            }
            0xC0 => {
                self.sound_in_reset = val == 0;
            }
            _ => {}
        }
    }

    #[inline]
    fn sound_read_u8(&mut self, addr: u32) -> u8 {
        let a = addr & 0xF_FFFF;
        match a {
            0x00000..=0x1FFFF => self.sound_rom.get(a as usize).copied().unwrap_or(0xFF),
            0xA0000..=0xA3FFF => self.sound_ram[(a - 0xA0000) as usize],
            0xA8000..=0xA803F => {
                if a & 1 == 0 {
                    self.ga20.read_reg(((a - 0xA8000) >> 1) as u8)
                } else {
                    0xFF
                }
            }
            0xA8040..=0xA8043 => {
                if a & 1 == 0 {
                    self.ym2151.read_port(((a - 0xA8040) >> 1) as u8)
                } else {
                    0xFF
                }
            }
            0xA8044 => self.soundlatch.read_keep(),
            0xFFFF0..=0xFFFFF => {
                let off = 0x1FFF0 + (a - 0xFFFF0) as usize;
                self.sound_rom.get(off).copied().unwrap_or(0xFF)
            }
            _ => 0xFF,
        }
    }

    #[inline]
    fn sound_write_u8(&mut self, addr: u32, val: u8) {
        let a = addr & 0xF_FFFF;
        match a {
            0xA0000..=0xA3FFF => self.sound_ram[(a - 0xA0000) as usize] = val,
            0xA8000..=0xA803F => {
                if a & 1 == 0 {
                    self.ga20.write_reg(((a - 0xA8000) >> 1) as u8, val);
                }
            }
            0xA8040..=0xA8043 => {
                if a & 1 == 0 {
                    self.ym2151.write_port(((a - 0xA8040) >> 1) as u8, val);
                }
            }
            0xA8044 => self.soundlatch.acknowledge(),
            0xA8046 => {
                self.soundlatch2.write(val);
                self.pic.set_ir(3, true);
            }
            _ => {}
        }
    }

    #[inline(always)]
    fn blit_tile_span(
        dst: &mut [[u8; 4]],
        pri: &mut [u8],
        pens: impl Iterator<Item = u8>,
        pal: &[[u8; 4]],
        opaque: bool,
        set_pri: bool,
    ) {
        if opaque {
            if set_pri {
                pri.fill(1);
            }
            for (d, pen) in dst.iter_mut().zip(pens) {
                *d = pal[usize::from(pen)];
            }
        } else if set_pri {
            for ((d, p), pen) in dst.iter_mut().zip(pri.iter_mut()).zip(pens) {
                if pen != 0 {
                    *p = 1;
                    *d = pal[usize::from(pen)];
                }
            }
        } else {
            for (d, pen) in dst.iter_mut().zip(pens) {
                if pen != 0 {
                    *d = pal[usize::from(pen)];
                }
            }
        }
    }

    fn render_scanline(&self, y_out: usize, fb: &mut [u8], pri_buf: &mut [u8]) {
        let row_pri = y_out * SCREEN_W;
        let fb_row = &mut fb.as_chunks_mut::<4>().0[row_pri..row_pri + SCREEN_W];
        let pri_row = &mut pri_buf[row_pri..row_pri + SCREEN_W];
        fb_row.fill(self.palette_rgba[0]);
        pri_row.fill(0);
        if self.num_tiles == 0 {
            return;
        }

        let num_tiles = self.num_tiles;
        let pow2 = num_tiles.is_power_of_two();
        let tile_mask = num_tiles - 1;
        let screen_y = y_out as i32 + VIS_MIN_Y;
        let layer3_disabled = (self.control[0x0B] & 0x80) != 0;

        // Pass order matching MAME screen_refresh:
        // (layer 3 cat 0, layer 3 cat 1) if enabled,
        // then (layer 2 cat 0 [opaque if layer3 disabled], layer 1 cat 0, layer 0 cat 0),
        // then (layer 2 cat 1, layer 1 cat 1, layer 0 cat 1).
        let passes: [(usize, u8, bool); 8] = [
            (3, 0, true),
            (3, 1, true),
            (2, 0, layer3_disabled),
            (1, 0, false),
            (0, 0, false),
            (2, 1, false),
            (1, 1, false),
            (0, 1, false),
        ];

        for (laynum, want_cat, opaque) in passes {
            let ctrl = self.control[8 + laynum];
            if (ctrl & 0x80) != 0 {
                continue;
            }
            let vram_base = usize::from((ctrl >> 8) & 15) * 0x800;
            let rowscroll = (ctrl & 0x01) != 0;
            let rowselect = (ctrl & 0x02) != 0;

            let base_scrolly = i32::from(self.control[laynum * 2]);
            let base_scrollx = i32::from(self.control[laynum * 2 + 1]);
            // MAME places a tilemap at its dx/dy less its scroll (`tilemap.cpp`
            // `effective_rowscroll`): a pixel comes from screen + scroll - dx/dy.
            let scrolldx = -3 + 2 * (laynum as i32);
            let scrolldy = -128i32;

            let scrolly = if rowselect {
                let rsel_off = (0xE800 + 0x200 * laynum + (screen_y as usize) * 2) & 0xFFFE;
                let delta = u16::from_le_bytes([self.vram[rsel_off], self.vram[rsel_off + 1]]);
                base_scrolly + i32::from(delta)
            } else {
                base_scrolly
            };

            let map_y = (screen_y + scrolly - scrolldy) & 511;
            let ty = (map_y >> 3) as usize;
            let py = (map_y & 7) as usize;

            let scrollx = if rowscroll && !rowselect {
                let rs_idx = ((map_y + 0xFF80 - base_scrolly) & 0x1FF) as usize;
                let rs_off = (0xE000 + 0x200 * laynum + rs_idx * 2) & 0xFFFE;
                let rs_val = u16::from_le_bytes([self.vram[rs_off], self.vram[rs_off + 1]]);
                i32::from(rs_val) + base_scrollx
            } else {
                base_scrollx
            };

            let ty_base = ty * 64;
            let x_bias = VIS_MIN_X + scrollx - scrolldx;
            let set_pri = want_cat == 1;
            let mut x_out = 0usize;
            while x_out < SCREEN_W {
                let map_x = (x_out as i32 + x_bias) & 511;
                let tx = (map_x >> 3) as usize;
                let px = (map_x & 7) as usize;
                let run = (8 - px).min(SCREEN_W - x_out);

                let w_idx = (vram_base + (ty_base + tx) * 2) & 0x7FFE;
                let b_idx = w_idx * 2;
                let attr_w = u16::from_le_bytes([self.vram[b_idx + 2], self.vram[b_idx + 3]]);

                let cat = ((attr_w >> 9) & 1) as u8;
                if cat != want_cat {
                    x_out += run;
                    continue;
                }

                let code_w = u16::from_le_bytes([self.vram[b_idx], self.vram[b_idx + 1]]);
                let raw_tile = usize::from(code_w) | (usize::from(attr_w & 0x1000) << 4);
                let tile = if pow2 { raw_tile & tile_mask } else { raw_tile % num_tiles };
                let color = usize::from(attr_w & 0x7F);
                let fx = (attr_w & 0x0400) != 0;
                let fy = (attr_w & 0x0800) != 0;

                let sy = if fy { 7 - py } else { py };
                let tile_row = &self.tiles[tile * 64 + sy * 8..tile * 64 + sy * 8 + 8];
                let pal_base = (color * 16) & 0x7FF;
                let pal = &self.palette_rgba[pal_base..pal_base + 16];
                let dst = &mut fb_row[x_out..x_out + run];
                let pri = &mut pri_row[x_out..x_out + run];

                if fx {
                    Self::blit_tile_span(
                        dst,
                        pri,
                        tile_row[8 - px - run..8 - px].iter().copied().rev(),
                        pal,
                        opaque,
                        set_pri,
                    );
                } else {
                    Self::blit_tile_span(
                        dst,
                        pri,
                        tile_row[px..px + run].iter().copied(),
                        pal,
                        opaque,
                        set_pri,
                    );
                }
                x_out += run;
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn blit_sprite_tile(
        &self,
        fb: &mut [u8],
        pri_buf: &mut [u8],
        tile_idx: usize,
        color: usize,
        fx: bool,
        fy: bool,
        sx: i32,
        sy: i32,
        behind_hi_tile: bool,
    ) {
        let base_x = sx - VIS_MIN_X;
        let base_y = sy - VIS_MIN_Y;
        if base_x + 16 <= 0
            || base_x >= SCREEN_W as i32
            || base_y + 16 <= 0
            || base_y >= SCREEN_H as i32
        {
            return;
        }
        let spr = if self.num_sprites.is_power_of_two() {
            tile_idx & (self.num_sprites - 1)
        } else {
            tile_idx % self.num_sprites
        };
        let src_base = spr * 256;
        let pal_base = (color * 16) & 0x7FF;
        let pal = &self.palette_rgba[pal_base..pal_base + 16];
        let py_start = (-base_y).max(0) as usize;
        let py_end = (SCREEN_H as i32 - base_y).min(16) as usize;
        let px_start = (-base_x).max(0) as usize;
        let px_end = (SCREEN_W as i32 - base_x).min(16) as usize;
        let dst_x = (base_x + px_start as i32) as usize;
        let span = px_end - px_start;
        let fb_px = fb.as_chunks_mut::<4>().0;

        for py in py_start..py_end {
            let dy = (base_y + py as i32) as usize;
            let spy = if fy { 15 - py } else { py };
            let src_row = &self.sprites[src_base + spy * 16..src_base + spy * 16 + 16];
            let row_off = dy * SCREEN_W + dst_x;
            let dst_slice = &mut fb_px[row_off..row_off + span];
            let pri_slice = &mut pri_buf[row_off..row_off + span];
            if fx {
                for ((d, p), &pen) in dst_slice
                    .iter_mut()
                    .zip(pri_slice.iter_mut())
                    .zip(src_row[16 - px_end..16 - px_start].iter().rev())
                {
                    let pri = *p;
                    if pen != 0 && pri != 2 {
                        *p = 2;
                        if !behind_hi_tile || pri == 0 {
                            *d = pal[usize::from(pen)];
                        }
                    }
                }
            } else {
                for ((d, p), &pen) in
                    dst_slice.iter_mut().zip(pri_slice.iter_mut()).zip(&src_row[px_start..px_end])
                {
                    let pri = *p;
                    if pen != 0 && pri != 2 {
                        *p = 2;
                        if !behind_hi_tile || pri == 0 {
                            *d = pal[usize::from(pen)];
                        }
                    }
                }
            }
        }
    }

    fn draw_sprites(&self, fb: &mut [u8], pri_buf: &mut [u8]) {
        if !self.sprite_display || self.num_sprites == 0 {
            return;
        }
        for offs in (0..0x800).step_by(4) {
            let w0 = self.spriteram_buf[offs];
            let w1 = self.spriteram_buf[offs + 1];
            let w2 = self.spriteram_buf[offs + 2];
            let w3 = self.spriteram_buf[offs + 3];

            let raw_y = i32::from(w0 & 0x1FF);
            let raw_x = i32::from(w3 & 0x1FF);
            if raw_x == 0 || raw_y == 0 {
                continue;
            }

            let behind_hi_tile = (w2 & 0x80) == 0;
            let sprite = usize::from(w1 & 0x7FFF);
            let x = raw_x - 16;
            let y = 384 - 16 - raw_y;
            let color = usize::from(w2 & 0x7F);
            let fx = ((w2 >> 8) & 1) != 0;
            let fy = ((w2 >> 8) & 2) != 0;

            if !self.profile.use_sprtable {
                let y_multi = 1i32 << ((w0 >> 11) & 3);
                let mut s_ptr = if !fy { y_multi - 1 } else { 0 };
                for i in 0..y_multi {
                    let t = sprite.wrapping_add(s_ptr as usize);
                    self.blit_sprite_tile(
                        fb,
                        pri_buf,
                        t,
                        color,
                        fx,
                        fy,
                        x,
                        y - i * 16,
                        behind_hi_tile,
                    );
                    self.blit_sprite_tile(
                        fb,
                        pri_buf,
                        t,
                        color,
                        fx,
                        fy,
                        x,
                        (y - i * 16) - 0x200,
                        behind_hi_tile,
                    );
                    if fy {
                        s_ptr += 1;
                    } else {
                        s_ptr -= 1;
                    }
                }
            } else {
                let mut rom_offs = sprite * 8;
                if rom_offs + 8 > self.sprtable_rom.len() {
                    continue;
                }
                if self.sprtable_rom[rom_offs + 1] == 0
                    && self.sprtable_rom[rom_offs + 3] == 0
                    && self.sprtable_rom[rom_offs + 5] == 0
                    && self.sprtable_rom[rom_offs + 7] == 0
                {
                    continue;
                }
                while rom_offs + 8 <= self.sprtable_rom.len() {
                    let b1 = self.sprtable_rom[rom_offs + 1];
                    let b2 = self.sprtable_rom[rom_offs + 2];
                    let b3 = self.sprtable_rom[rom_offs + 3];
                    let b4 = self.sprtable_rom[rom_offs + 4];
                    let b5 = self.sprtable_rom[rom_offs + 5];
                    let b6 = self.sprtable_rom[rom_offs + 6];
                    let b7 = self.sprtable_rom[rom_offs + 7];

                    let mut xdisp = i32::from(b6) + 256 * i32::from(b7);
                    let mut ydisp = i32::from(b2) + 256 * i32::from(b3);
                    let ffx = fx ^ ((b1 & 1) != 0);
                    let ffy = fy ^ ((b1 & 2) != 0);
                    let mut spr_code = usize::from(b4) + 256 * usize::from(b5);
                    let y_multi = 1i32 << ((b3 >> 1) & 3);
                    if fx {
                        xdisp = -xdisp - 16;
                    }
                    if fy {
                        ydisp = -ydisp - (16 * y_multi - 1);
                    }
                    if !ffy {
                        spr_code = spr_code.wrapping_add((y_multi - 1) as usize);
                    }
                    for i in 0..y_multi {
                        let t = if ffy {
                            spr_code.wrapping_add(i as usize)
                        } else {
                            spr_code.wrapping_sub(i as usize)
                        };
                        let px = (x + xdisp) & 0x1FF;
                        let py = (y - ydisp - 16 * i) & 0x1FF;
                        self.blit_sprite_tile(
                            fb,
                            pri_buf,
                            t,
                            color,
                            ffx,
                            ffy,
                            px,
                            py,
                            behind_hi_tile,
                        );
                        self.blit_sprite_tile(
                            fb,
                            pri_buf,
                            t,
                            color,
                            ffx,
                            ffy,
                            px,
                            py - 0x200,
                            behind_hi_tile,
                        );
                    }
                    if (b1 & 0x80) != 0 {
                        break;
                    }
                    rom_offs += 8;
                }
            }
        }
    }
}

struct M107MainBus<'a>(&'a mut M107State);

impl V30Bus for M107MainBus<'_> {
    #[inline(always)]
    fn read_u8(&mut self, addr: u32) -> u8 {
        self.0.main_read_u8(addr)
    }

    #[inline(always)]
    fn read_u16(&mut self, addr: u32) -> u16 {
        let a = addr & 0xF_FFFF;
        if a < 0x7FFFF {
            let i = a as usize;
            return u16::from_le_bytes([self.0.main_rom[i], self.0.main_rom[i + 1]]);
        }
        if (0xE0000..0xEFFFF).contains(&a) {
            let i = (a - 0xE0000) as usize;
            return u16::from_le_bytes([self.0.work_ram[i], self.0.work_ram[i + 1]]);
        }
        let lo = self.0.main_read_u8(a);
        let hi = self.0.main_read_u8((a + 1) & 0xF_FFFF);
        u16::from_le_bytes([lo, hi])
    }

    #[inline(always)]
    fn write_u8(&mut self, addr: u32, val: u8) {
        self.0.main_write_u8(addr, val);
    }

    #[inline(always)]
    fn write_u16(&mut self, addr: u32, val: u16) {
        let a = addr & 0xF_FFFF;
        let [lo, hi] = val.to_le_bytes();
        if (0xE0000..0xEFFFF).contains(&a) {
            let i = (a - 0xE0000) as usize;
            self.0.work_ram[i] = lo;
            self.0.work_ram[i + 1] = hi;
            return;
        }
        self.0.main_write_u8(a, lo);
        self.0.main_write_u8((a + 1) & 0xF_FFFF, hi);
    }

    #[inline(always)]
    fn fetch_u16(&mut self, addr: u32) -> u16 {
        self.read_u16(addr)
    }

    fn in_u8(&mut self, port: u16) -> u8 {
        self.0.main_in_u8(port)
    }

    fn out_u8(&mut self, port: u16, val: u8) {
        self.0.main_out_u8(port, val);
    }

    fn out_u16(&mut self, port: u16, val: u16) {
        if port == 0xC0 {
            self.0.sound_in_reset = val == 0;
            return;
        }
        let [lo, hi] = val.to_le_bytes();
        self.0.main_out_u8(port, lo);
        self.0.main_out_u8(port.wrapping_add(1), hi);
    }

    fn poll_irq(&mut self) -> Option<u8> {
        self.0.pic.poll_irq()
    }

    fn ack_irq(&mut self, _vec: u8) {
        let _ = self.0.pic.acknowledge();
    }
}

struct M107SoundBus<'a>(&'a mut M107State);

impl V30Bus for M107SoundBus<'_> {
    #[inline(always)]
    fn read_u8(&mut self, addr: u32) -> u8 {
        self.0.sound_read_u8(addr)
    }

    #[inline(always)]
    fn read_u16(&mut self, addr: u32) -> u16 {
        let a = addr & 0xF_FFFF;
        if a < 0x1FFFF && (a as usize + 1) < self.0.sound_rom.len() {
            let i = a as usize;
            return u16::from_le_bytes([self.0.sound_rom[i], self.0.sound_rom[i + 1]]);
        }
        if (0xA0000..0xA3FFF).contains(&a) {
            let i = (a - 0xA0000) as usize;
            return u16::from_le_bytes([self.0.sound_ram[i], self.0.sound_ram[i + 1]]);
        }
        let lo = self.0.sound_read_u8(a);
        let hi = self.0.sound_read_u8((a + 1) & 0xF_FFFF);
        u16::from_le_bytes([lo, hi])
    }

    #[inline(always)]
    fn write_u8(&mut self, addr: u32, val: u8) {
        self.0.sound_write_u8(addr, val);
    }

    #[inline(always)]
    fn write_u16(&mut self, addr: u32, val: u16) {
        let a = addr & 0xF_FFFF;
        let [lo, hi] = val.to_le_bytes();
        if (0xA0000..0xA3FFF).contains(&a) {
            let i = (a - 0xA0000) as usize;
            self.0.sound_ram[i] = lo;
            self.0.sound_ram[i + 1] = hi;
            return;
        }
        self.0.sound_write_u8(a, lo);
        self.0.sound_write_u8((a + 1) & 0xF_FFFF, hi);
    }

    #[inline(always)]
    fn fetch_u16(&mut self, addr: u32) -> u16 {
        self.read_u16(addr)
    }

    #[inline(always)]
    fn fetch_op_u8(&mut self, addr: u32) -> u8 {
        let raw = self.0.sound_read_u8(addr);
        self.0.profile.sound_decrypt[usize::from(raw)]
    }

    /// The sound ROM and the sound RAM, which only this CPU writes (MAME `m107.cpp`
    /// `sound_map`). Its interrupt inputs change only between runs.
    fn read_is_pure(&self, addr: u32) -> bool {
        matches!(addr, 0x00000..=0x1FFFF | 0xA0000..=0xA3FFF | 0xFFFF0..=0xFFFFF)
    }
}

/// Complete Irem M107 arcade board driver.
pub struct M107Driver {
    desc: &'static RomSetDesc,
    main_cpu: V30,
    sound_cpu: V30,
    state: M107State,

    fb: Vec<u8>,
    pri_buf: Vec<u8>,
    mixer: AudioMixer,
    ym_buf: Vec<i16>,
    ga20_buf: Vec<i16>,

    main_cyc_frac: f64,
    sound_cyc_frac: f64,
    ym_sample_frac: f64,
    out_sample_frac: f64,
}

/// Instantiates an [`M107Driver`] for a loaded ROM set and configuration.
///
/// # Errors
/// Returns an error if any required ROM region is missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let profile = profile_for(rom_set.desc.shortname);

    let mut main_rom = rom_set.require_region("maincpu")?.to_vec();
    if main_rom.len() < 0x100000 {
        main_rom.resize(0x100000, 0);
    }
    let sound_rom = rom_set.require_region("soundcpu")?.to_vec();
    let ga20_rom = rom_set.require_region("irem")?.to_vec();
    let sprtable_rom = rom_set.region("sprtable").map(<[u8]>::to_vec).unwrap_or_default();

    let tiles_raw = rom_set.require_region("tiles")?;
    let (tiles, num_tiles) = decode_8x8_m107(tiles_raw);
    let sprites_raw = rom_set.require_region("sprites")?;
    let (sprites, num_sprites) = if profile.swapped_sprites {
        decode_16x16_planar4_swapped(sprites_raw)
    } else {
        decode_16x16_planar4_split(sprites_raw)
    };

    let eeprom = if profile.kind == M107Kind::Wpksoc {
        Some(Eeprom2864::new(rom_set.region("eeprom")))
    } else {
        None
    };

    let mut state = M107State {
        profile,
        main_rom,
        sound_rom,
        ga20_rom,
        sprtable_rom,
        tiles,
        num_tiles,
        sprites,
        num_sprites,
        work_ram: vec![0; 0x10000],
        vram: vec![0; 0x10000],
        sound_ram: vec![0; 0x4000],
        spriteram: vec![0; 0x800],
        spriteram_buf: vec![0; 0x800],
        paletteram: vec![0; 0x800],
        palette_rgba: vec![[0, 0, 0, 0xFF]; 0x800],
        eeprom,
        pic: Pic8259::new(),
        soundlatch: SoundLatch8::new(),
        soundlatch2: SoundLatch8::new(),
        ym2151: Ym2151::new(),
        ga20: IremGa20::new(SOUND_CHIP_HZ),
        main_bank: 0,
        sound_in_reset: false,
        control: [0; 16],
        sprite_display: false,
        raster_irq_pos: -1,
        in_vblank: false,
        p1_p2: 0xFFFF,
        coins_dsw3: 0xFFFF,
        dsw: profile.default_dsw,
        p3_p4: 0xFFFF,
        config: *config,
    };
    state.reset();

    Ok(Box::new(M107Driver {
        desc: rom_set.desc,
        main_cpu: V30::with_model(V30Model::V33),
        sound_cpu: V30::with_model(V30Model::V35),
        state,
        fb: vec![0; SCREEN_W * SCREEN_H * 4],
        pri_buf: vec![0; SCREEN_W * SCREEN_H],
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        ym_buf: Vec::with_capacity(2048 * 2),
        ga20_buf: Vec::with_capacity(1024),
        main_cyc_frac: 0.0,
        sound_cyc_frac: 0.0,
        ym_sample_frac: 0.0,
        out_sample_frac: 0.0,
    }))
}

impl ArcadeDriver for M107Driver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Irem M107: NEC V33 + V35 Sound @ 14.3 MHz + YM2151 + GA20 + 4x Playfields".into()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.update_inputs(input);
        self.ym_buf.clear();
        self.ga20_buf.clear();

        let speed_scale = f64::from(self.state.config.cpu_speed_percent.clamp(25, 400)) / 100.0;
        let line_sec = 1.0 / (REFRESH_HZ * VTOTAL as f64);
        // 60 Hz frames of 256 lines start at VBLANK (line 248), which lasts 2500 us (`m107.cpp`);
        // each CPU runs on its own clock. The scanline timer first fires at line 0, so the lines
        // before it raise nothing at power on.
        let lines = VTOTAL as i64;
        let (main_start, main_end) = crate::frame::bounds_rate(
            self.main_cpu.cycles(),
            (self.state.profile.main_hz * speed_scale) as u64,
            60,
            1,
        );
        let (sound_start, sound_end) =
            crate::frame::bounds_rate(self.sound_cpu.cycles(), SOUND_CPU_HZ as u64, 60, 1);
        let (main_span, sound_span) =
            (main_end as i64 - main_start, sound_end as i64 - sound_start);
        let vblank_line = VIS_MIN_Y as usize + SCREEN_H;
        let ym_per_line = (f64::from(SOUND_CHIP_HZ) / 64.0) * line_sec;

        for l in 0..VTOTAL {
            let scanline = (vblank_line + l) % VTOTAL;
            let timed = main_start >= 0 || scanline < vblank_line;
            let in_vis = scanline >= VIS_MIN_Y as usize && scanline < VIS_MIN_Y as usize + SCREEN_H;
            self.state.in_vblank = (l as f64) * line_sec < 2500e-6;

            if render_video && in_vis {
                self.state.render_scanline(
                    scanline - VIS_MIN_Y as usize,
                    &mut self.fb,
                    &mut self.pri_buf,
                );
            }

            if timed {
                if scanline as i32 == self.state.raster_irq_pos {
                    self.state.pic.set_ir(2, true);
                } else if scanline == vblank_line {
                    self.state.pic.set_ir(0, true);
                    self.state.pic.set_ir(2, false);
                } else {
                    self.state.pic.set_ir(0, false);
                }
            }

            let next = l as i64 + 1;
            let m_target = (main_start + main_span * next / lines).max(0) as u64;
            let m_cyc = m_target.saturating_sub(self.main_cpu.cycles()) as u32;
            if m_cyc > 0 {
                let mut bus = M107MainBus(&mut self.state);
                self.main_cpu.run(&mut bus, m_cyc);
            }

            let s_target = (sound_start + sound_span * next / lines).max(0) as u64;
            let s_cyc = s_target.saturating_sub(self.sound_cpu.cycles()) as u32;
            if self.state.sound_in_reset {
                self.sound_cpu.reset();
            } else {
                self.sound_cpu.set_intp(0, self.state.ym2151.irq());
                self.sound_cpu.set_intp(1, self.state.soundlatch.pending);
                if s_cyc > 0 {
                    let mut sbus = M107SoundBus(&mut self.state);
                    self.sound_cpu.run(&mut sbus, s_cyc);
                }
                self.sound_cpu.set_intp(0, self.state.ym2151.irq());
                self.sound_cpu.set_intp(1, self.state.soundlatch.pending);
            }

            self.ym_sample_frac += ym_per_line;
            let ym_n = self.ym_sample_frac as u32;
            self.ym_sample_frac -= f64::from(ym_n);
            if ym_n > 0 {
                if render_audio {
                    for _ in 0..ym_n {
                        let (l, r) = self.state.ym2151.step_sample();
                        self.ym_buf.push(l);
                        self.ym_buf.push(r);
                    }
                } else {
                    self.state.ym2151.step_timers_only(ym_n);
                }
            }
        }

        if render_video {
            self.state.draw_sprites(&mut self.fb, &mut self.pri_buf);
        }

        self.out_sample_frac += f64::from(DEFAULT_SAMPLE_RATE) / REFRESH_HZ;
        let out_frames = self.out_sample_frac as usize;
        self.out_sample_frac -= out_frames as f64;

        self.mixer.begin_frame(out_frames);
        if render_audio {
            self.mixer.mix_resampled_stereo(&self.ym_buf, route(0.40, YM2151));
            self.ga20_buf.resize(out_frames, 0);
            self.state.ga20.step_samples(
                &self.state.ga20_rom,
                DEFAULT_SAMPLE_RATE,
                &mut self.ga20_buf,
            );
            self.mixer.mix_mono(&self.ga20_buf, 256);
        } else {
            for _ in 0..out_frames {
                let _ = self.state.ga20.step_sample(&self.state.ga20_rom, DEFAULT_SAMPLE_RATE);
            }
        }
        let _ = self.mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        self.main_cpu.reset();
        self.sound_cpu.reset();
        self.state.reset();
        self.fb.fill(0);
        self.pri_buf.fill(0);
        self.mixer.reset();
        self.main_cyc_frac = 0.0;
        self.sound_cyc_frac = 0.0;
        self.ym_sample_frac = 0.0;
        self.out_sample_frac = 0.0;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SCREEN_W as u32, height: SCREEN_H as u32, rgba: &self.fb }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.state.config = *config;
    }

    fn nvram(&self) -> Option<&[u8]> {
        self.state.eeprom.as_ref().map(|e| e.data.as_slice())
    }

    fn load_nvram(&mut self, data: &[u8]) {
        if let Some(ref mut ep) = self.state.eeprom {
            ep.load(data);
        }
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"M107", 1, |io, _| {
            self.main_cpu.state(io);
            self.sound_cpu.state(io);
            self.state.work_ram.state(io);
            self.state.vram.state(io);
            self.state.sound_ram.state(io);
            self.state.spriteram.state(io);
            self.state.spriteram_buf.state(io);
            self.state.paletteram.state(io);
            if io.loading() {
                for (i, &w) in self.state.paletteram.iter().enumerate() {
                    self.state.palette_rgba[i] = xbgr555_to_rgba(w);
                }
            }
            if let Some(ref mut ep) = self.state.eeprom {
                ep.state(io);
            }
            self.state.pic.state(io);
            self.state.soundlatch.state(io);
            self.state.soundlatch2.state(io);
            self.state.ym2151.state(io);
            self.state.ga20.state(io);
            let mut mb = self.state.main_bank as u8;
            mb.state(io);
            self.state.main_bank = usize::from(mb);
            self.state.sound_in_reset.state(io);
            self.state.control.state(io);
            self.state.sprite_display.state(io);
            self.state.raster_irq_pos.state(io);
            self.state.in_vblank.state(io);
            self.mixer.state(io);
            self.main_cyc_frac.state(io);
            self.sound_cyc_frac.state(io);
            self.ym_sample_frac.state(io);
            self.out_sample_frac.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.state.work_ram)
    }
}

/// Returns all static ROM set descriptors for the M107 driver family.
#[must_use]
pub fn rom_sets() -> &'static [&'static RomSetDesc] {
    m107_roms::ROM_SETS
}
