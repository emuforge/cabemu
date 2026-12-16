//! Data East DECO16 Liberation / Boomer Rang'r / Kamikaze Cabbie (`liberate`)
//! arcade board family driver.
//!
//! Covers all 7 sets present in the ROM library from audited MAME `mame0289`
//! (`src/mame/dataeast/liberate.cpp`, `liberate_v.cpp`, `liberate.h`, `deco222.cpp`,
//! `BSD-3-Clause`):
//! - Boomer Rang'r / Genesis (`boomrang`, `boomranga`): DECO16 @ 2 MHz + DECO 222 @ 1.5 MHz
//!   + 2x AY-3-8912 @ 1.5 MHz, dual-layer background priority sprites.
//! - Kamikaze Cabbie / Yellow Cab (`kamikcab`, `yellowcbj`, `yellowcbb`): same board with
//!   DECO16 bank select on bit 2 (and `0xA000` VBlank read on Yellow Cab).
//! - Liberation / Dual Assault (`liberate`, `dualaslt`): DECO16 with opcode-only bit-swap
//!   decryption on `0x8000..=0xFFFF`.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::Framebuffer;
use forge_deco16::{
    Bus as Deco16Bus, Config as Deco16Config, Cpu as Deco16Cpu, CustomOpAction, DecryptorConfig,
    TrapAction, TrapInfo,
};
use forge_state::{StateIo, Stateful};

use super::liberate_roms::ROM_SETS;
use super::sound::{DualAySynth, decode_bbgggrrr};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Data East DECO16 Liberation hardware.
pub const DRIVER_ID: &str = "liberate";

const SCREEN_W: u32 = 256;
const SCREEN_H: u32 = 240;
const VIS_Y0: usize = 8;
const REFRESH_HZ_MILLI: u64 = 60_000;
const MAIN_HZ: u64 = 2_000_000;
const AUDIO_HZ: u64 = 1_500_000;
const AY_HZ: u64 = 1_500_000;
const SLICES_PER_FRAME: u32 = 256;

/// Hardware variant within the `liberate` board family.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LiberateVariant {
    /// Boomer Rang'r / Genesis (`boomrang`, `boomranga`).
    Boomrang,
    /// Kamikaze Cabbie (`kamikcab`).
    Kamikcab,
    /// Yellow Cab (`yellowcbj`, `yellowcbb`).
    Yellowcb,
    /// Liberation (`liberate`).
    Liberate,
    /// Dual Assault (`dualaslt`).
    Dualaslt,
}

impl LiberateVariant {
    fn from_shortname(name: &str) -> Self {
        match name {
            "kamikcab" => Self::Kamikcab,
            "yellowcbj" | "yellowcbb" => Self::Yellowcb,
            "liberate" => Self::Liberate,
            "dualaslt" => Self::Dualaslt,
            _ => Self::Boomrang,
        }
    }

    const fn uses_boomrang_video(self) -> bool {
        matches!(self, Self::Boomrang | Self::Kamikcab | Self::Yellowcb)
    }

    const fn bank_bit(self) -> u8 {
        match self {
            Self::Kamikcab | Self::Yellowcb => 2,
            _ => 0,
        }
    }

    const fn nibble_swap_rom(self) -> bool {
        matches!(self, Self::Boomrang | Self::Kamikcab | Self::Yellowcb)
    }

    const fn liberate_opcode_swap(self) -> bool {
        matches!(self, Self::Liberate | Self::Dualaslt)
    }
}

/// Decodes 8x8 3bpp planar chars (`gfx_8x8x3_planar`).
fn decode_chars_8x8x3(raw: &[u8]) -> Vec<u8> {
    let plane_len = raw.len() / 3;
    let num_tiles = plane_len / 8;
    let mut out = vec![0u8; num_tiles * 64];
    for t in 0..num_tiles {
        for y in 0..8 {
            let b2 = raw[2 * plane_len + t * 8 + y];
            let b1 = raw[plane_len + t * 8 + y];
            let b0 = raw[t * 8 + y];
            let dst = t * 64 + y * 8;
            for x in 0..8 {
                let s = 7 - x;
                out[dst + x] = (((b2 >> s) & 1) << 2) | (((b1 >> s) & 1) << 1) | ((b0 >> s) & 1);
            }
        }
    }
    out
}

/// Decodes 16x16 3bpp planar sprites (`liberate.cpp` `sprites` layout).
fn decode_sprites_16x16x3(raw: &[u8]) -> Vec<u8> {
    let plane_len = raw.len() / 3;
    let num_tiles = plane_len / 32;
    let mut out = vec![0u8; num_tiles * 256];
    for t in 0..num_tiles {
        for y in 0..16 {
            let dst = t * 256 + y * 16;
            for half in 0..2 {
                let off = t * 32 + (if half == 0 { 16 } else { 0 }) + y;
                let b2 = raw[2 * plane_len + off];
                let b1 = raw[plane_len + off];
                let b0 = raw[off];
                for x in 0..8 {
                    let s = 7 - x;
                    out[dst + half * 8 + x] =
                        (((b2 >> s) & 1) << 2) | (((b1 >> s) & 1) << 1) | ((b0 >> s) & 1);
                }
            }
        }
    }
    out
}

/// Decodes `liberate.cpp` `tiles1` (128 x 16x16x3) and `tiles2` (128 x 16x16x3) from `gfx2`.
fn decode_bg_tiles(gfx2: &[u8]) -> (Vec<u8>, Vec<u8>) {
    let mut t1 = vec![0u8; 128 * 256];
    let mut t2 = vec![0u8; 128 * 256];
    for t in 0..128usize {
        for y in 0..16usize {
            let dst = t * 256 + y * 16;
            for group in 0..4usize {
                let byte_in_row = 3 - group;
                let off = t * 64 + y * 4 + byte_in_row;
                let a1 = gfx2[off];
                let c1 = gfx2[0x4000 + off];
                let a2 = gfx2[0x2000 + off];
                for bit in 0..4usize {
                    // tiles1: planes { 4, 0, 0x4000*8+4 }
                    let p2_1 = (a1 >> (3 - bit)) & 1;
                    let p1_1 = (a1 >> (7 - bit)) & 1;
                    let p0_1 = (c1 >> (3 - bit)) & 1;
                    t1[dst + group * 4 + bit] = (p2_1 << 2) | (p1_1 << 1) | p0_1;

                    // tiles2: planes { 0x2000*8+4, 0x2000*8+0, 0x4000*8+0 }
                    let p2_2 = (a2 >> (3 - bit)) & 1;
                    let p1_2 = (a2 >> (7 - bit)) & 1;
                    let p0_2 = (c1 >> (7 - bit)) & 1;
                    t2[dst + group * 4 + bit] = (p2_2 << 2) | (p1_2 << 1) | p0_2;
                }
            }
        }
    }
    (t1, t2)
}

/// Inner board state for `liberate`-family games.
struct LiberateHw {
    desc: &'static RomSetDesc,
    variant: LiberateVariant,

    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    user1: Vec<u8>,
    chars: Vec<u8>,
    sprites: Vec<u8>,
    bg_tiles1: Vec<u8>,
    bg_tiles2: Vec<u8>,
    num_chars: usize,
    num_sprites: usize,
    palette: [[u8; 4]; 33],

    main_ram: [u8; 0x1000],
    extra_ram: [u8; 0x0600], // 0x6200..=0x67FF
    colorram: [u8; 0x0400],
    videoram: [u8; 0x0400],
    spriteram: [u8; 0x0800],
    audio_ram: [u8; 0x0200],

    io_ram: [u8; 16],
    io_bank_enabled: bool,
    background_color: u8,
    background_disable: bool,
    flip_screen: bool,
    coin_latch: bool,
    main_irq: bool,
    sound_latch: u8,
    audio_irq_hold: bool,
    vblank: bool,

    synth: DualAySynth,
    input: FrameInput,
    dsw1_base: u8,
    dsw2_base: u8,
    cpu_speed_percent: u32,
    screen_idx: Vec<u8>,
    fb: Framebuffer,
}

impl LiberateHw {
    fn read_in0(&self) -> u8 {
        match self.variant {
            LiberateVariant::Yellowcb => {
                if self.vblank {
                    0x04
                } else {
                    0x00
                }
            }
            _ => {
                if self.vblank {
                    0xFF
                } else {
                    0x00
                }
            }
        }
    }

    fn read_in1(&self) -> u8 {
        let p = self.input.pads[0];
        let mut v = 0xFFu8;
        if p.has(ArcadePad::RIGHT) {
            v &= !0x01;
        }
        if p.has(ArcadePad::LEFT) {
            v &= !0x02;
        }
        if p.has(ArcadePad::UP) {
            v &= !0x04;
        }
        if p.has(ArcadePad::DOWN) {
            v &= !0x08;
        }
        if p.has(ArcadePad::BTN1) {
            v &= !0x10;
        }
        if p.has(ArcadePad::BTN2) {
            v &= !0x20;
        }
        v
    }

    fn read_in2(&self) -> u8 {
        let p = self.input.pads[1];
        let mut v = 0x7Fu8;
        if p.has(ArcadePad::RIGHT) {
            v &= !0x01;
        }
        if p.has(ArcadePad::LEFT) {
            v &= !0x02;
        }
        if p.has(ArcadePad::UP) {
            v &= !0x04;
        }
        if p.has(ArcadePad::DOWN) {
            v &= !0x08;
        }
        if p.has(ArcadePad::BTN1) {
            v &= !0x10;
        }
        if p.has(ArcadePad::BTN2) {
            v &= !0x20;
        }
        if self.vblank {
            v |= 0x80;
        }
        v
    }

    fn read_in3(&self) -> u8 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut v = 0xFFu8;
        if p1.has(ArcadePad::COIN) {
            v &= !0x01;
        }
        if p2.has(ArcadePad::COIN) {
            v &= !0x02;
        }
        if p1.has(ArcadePad::START) {
            v &= !0x04;
        }
        if p2.has(ArcadePad::START) {
            v &= !0x08;
        }
        if p1.has(ArcadePad::SERVICE) {
            v &= !0x40;
        }
        v
    }

    fn deco16_io_r(&self, offset: usize) -> u8 {
        match offset {
            0 => self.read_in1(),
            1 => self.read_in2(),
            2 => self.read_in3(),
            3 => {
                if self.input.dip_a != 0 {
                    self.input.dip_a
                } else {
                    self.dsw1_base
                }
            }
            4 => {
                if self.input.dip_b != 0 {
                    self.input.dip_b
                } else {
                    self.dsw2_base
                }
            }
            _ => 0xFF,
        }
    }

    fn deco16_io_w(&mut self, offset: usize, data: u8) {
        self.io_ram[offset & 0x0F] = data;
        match offset & 0x0F {
            6 => {
                self.background_color = (data >> 4) & 3;
                self.background_disable = (data & 0x04) != 0;
                self.flip_screen = (data & 0x01) != 0;
            }
            8 => {
                self.main_irq = false;
            }
            9 => {
                self.sound_latch = data;
                self.audio_irq_hold = true;
            }
            _ => {}
        }
    }

    fn main_read(&self, addr: u16) -> u8 {
        let a = usize::from(addr);
        if self.io_bank_enabled {
            if (0x4000..=0x7FFF).contains(&addr) {
                return self.user1[(a - 0x4000) % self.user1.len()];
            }
            if (0x8000..=0x800F).contains(&addr) {
                return self.deco16_io_r(a - 0x8000);
            }
        }
        if self.variant == LiberateVariant::Yellowcb && addr == 0xA000 {
            return self.read_in0();
        }
        match addr {
            0x0000..=0x0FFF => self.main_ram[a],
            0x1000..=0x3FFF => self.main_rom[0x9000 + (a - 0x1000)],
            0x4000..=0x43FF => self.colorram[a - 0x4000],
            0x4400..=0x47FF => self.videoram[a - 0x4400],
            0x4800..=0x4FFF => self.spriteram[a - 0x4800],
            0x6200..=0x67FF => self.extra_ram[a - 0x6200],
            0x8000..=0xFFFF => self.main_rom[a],
            _ => 0xFF,
        }
    }

    fn main_write(&mut self, addr: u16, data: u8) {
        let a = usize::from(addr);
        match addr {
            0x0000..=0x0FFF => self.main_ram[a] = data,
            0x4000..=0x43FF => self.colorram[a - 0x4000] = data,
            0x4400..=0x47FF => self.videoram[a - 0x4400] = data,
            0x4800..=0x4FFF => self.spriteram[a - 0x4800] = data,
            0x6200..=0x67FF => self.extra_ram[a - 0x6200] = data,
            0x8000..=0x800F => self.deco16_io_w(a - 0x8000, data),
            _ => {}
        }
    }

    fn audio_read(&mut self, addr: u16) -> u8 {
        if addr == 0xFFFE || addr == 0xFFFF {
            self.audio_irq_hold = false;
        }
        match addr {
            0x0000..=0x01FF => self.audio_ram[usize::from(addr)],
            0xB000 => self.sound_latch,
            0xC000..=0xFFFF => self.audio_rom[usize::from(addr)],
            _ => 0xFF,
        }
    }

    fn audio_write(&mut self, addr: u16, data: u8) {
        match addr {
            0x0000..=0x01FF => self.audio_ram[usize::from(addr)] = data,
            0x3000 => self.synth.write_data(0, data),
            0x4000 => self.synth.write_address(0, data),
            0x7000 => self.synth.write_data(1, data),
            0x8000 => self.synth.write_address(1, data),
            _ => {}
        }
    }

    fn draw_back_tilemap(&mut self, layer: Option<u8>) {
        // layer = None -> draw all pens; Some(1) -> pen 0 only; Some(0) -> pens 1..7 only.
        let scrollx = -i32::from(self.io_ram[0]);
        let scrolly = i32::from(self.io_ram[1]);
        let pal_base = (self.background_color & 3) << 3;
        let flip = self.flip_screen;

        for y in 0..256i32 {
            let ty_pix = if flip {
                (255 - y + scrolly).rem_euclid(512) as usize
            } else {
                (y + scrolly).rem_euclid(512) as usize
            };
            let tile_row = ty_pix >> 4;
            let py = ty_pix & 15;
            let dst_row = (y as usize) * 256;

            for x in 0..256i32 {
                let tx_pix = if flip {
                    (255 - x + scrollx).rem_euclid(512) as usize
                } else {
                    (x + scrollx).rem_euclid(512) as usize
                };
                let tile_col = tx_pix >> 4;
                let px = tx_pix & 15;

                // back_scan(col, row)
                let ti = (tile_row & 0xF)
                    + ((15 - (tile_col & 0xF)) << 4)
                    + ((tile_row & 0x10) << 5)
                    + ((tile_col & 0x10) << 4);
                let page = match ((ti & 0x100) != 0, (ti & 0x200) != 0) {
                    (true, true) => self.io_ram[5],
                    (true, false) => self.io_ram[4],
                    (false, true) => self.io_ram[3],
                    (false, false) => self.io_ram[2],
                };
                let rom_idx = ((usize::from(page) << 8) | (ti & 0xFF)) % self.user1.len();
                let tile_byte = self.user1[rom_idx];
                let code = usize::from(tile_byte & 0x7F);
                let pen = if tile_byte > 0x7F {
                    self.bg_tiles2[code * 256 + py * 16 + px]
                } else {
                    self.bg_tiles1[code * 256 + py * 16 + px]
                };

                let draw = match layer {
                    None => true,
                    Some(1) => pen == 0,
                    Some(_) => pen != 0,
                };
                if draw {
                    self.screen_idx[dst_row + x as usize] = pal_base | pen;
                }
            }
        }
    }

    fn draw_fix_tilemap(&mut self) {
        if self.num_chars == 0 {
            return;
        }
        let flip = self.flip_screen;
        for row in 0..32usize {
            for col in 0..32usize {
                let ti = row + ((31 - col) << 5);
                let tile = (usize::from(self.videoram[ti]) + (usize::from(self.colorram[ti]) << 8))
                    % self.num_chars;
                let color = ((self.colorram[ti] & 0x70) >> 4) & 3;
                let pal_base = color << 3;
                let tile_base = tile * 64;

                let draw_col = if flip { 31 - col } else { col };
                let draw_row = if flip { 31 - row } else { row };
                let bx = draw_col * 8;
                let by = draw_row * 8;

                for py in 0..8usize {
                    let sy = if flip { 7 - py } else { py };
                    let dst_row = (by + py) * 256 + bx;
                    let src_row = tile_base + sy * 8;
                    for px in 0..8usize {
                        let sx = if flip { 7 - px } else { px };
                        let pen = self.chars[src_row + sx];
                        if pen != 0 {
                            self.screen_idx[dst_row + px] = pal_base | pen;
                        }
                    }
                }
            }
        }
    }

    fn blit_sprite(&mut self, code: usize, sx: i32, sy: i32, color: u8, fx: bool, fy: bool) {
        if self.num_sprites == 0 {
            return;
        }
        let pal_base = (color & 3) << 3;
        let tile_base = (code % self.num_sprites) * 256;
        for py in 0..16i32 {
            let y = sy + py;
            if !(0..256).contains(&y) {
                continue;
            }
            let src_y = if fy { (15 - py) as usize } else { py as usize };
            let dst_row = (y as usize) * 256;
            let src_row = tile_base + src_y * 16;
            for px in 0..16i32 {
                let x = sx + px;
                if !(0..256).contains(&x) {
                    continue;
                }
                let src_x = if fx { (15 - px) as usize } else { px as usize };
                let pen = self.sprites[src_row + src_x];
                if pen != 0 {
                    self.screen_idx[dst_row + x as usize] = pal_base | pen;
                }
            }
        }
    }

    fn draw_boomrang_sprites(&mut self, pri: u8) {
        let flip = self.flip_screen;
        for offs in (0..0x800usize).step_by(4) {
            let b0 = self.spriteram[offs];
            if (b0 & 1) == 0 || (b0 & 0x08) != pri {
                continue;
            }
            let mut code = usize::from(self.spriteram[offs + 1]) + (usize::from(b0 & 0xE0) << 3);
            let mut code2 = code + 1;
            let multi = (b0 & 0x10) != 0;

            let mut sy = i32::from(self.spriteram[offs + 2]);
            if multi {
                sy += 16;
            }
            let mut sx = 240 - i32::from(self.spriteram[offs + 3]);
            sy = 240 - sy;
            let color = (b0 & 0x04) >> 2;
            let mut fx = false;
            let mut fy = (b0 & 0x02) != 0;
            if fy && multi {
                code2 = code;
                code += 1;
            }
            let sy2;
            if flip {
                sy = 240 - sy;
                sx = 240 - sx;
                fx = !fx;
                fy = !fy;
                sy2 = sy - 16;
            } else {
                sy2 = sy + 16;
            }

            self.blit_sprite(code, sx, sy, color, fx, fy);
            if multi {
                self.blit_sprite(code2, sx, sy2, color, fx, fy);
            }
        }
    }

    fn draw_liberate_sprites(&mut self) {
        let flip = self.flip_screen;
        for offs in (0..0x800usize).step_by(4) {
            let b0 = self.spriteram[offs];
            let b1 = self.spriteram[offs + 1];
            let code = usize::from(b1) + (usize::from(b0 & 0x60) << 3);
            let mut sx = 240 - i32::from(self.spriteram[offs + 3]);
            let mut sy = 240 - i32::from(self.spriteram[offs + 2]);
            let color = (b1 & 0x08) >> 3;
            let mut fx = (b0 & 0x04) != 0;
            let mut fy = (b0 & 0x02) != 0;
            let multi = (b0 & 0x10) != 0;

            if multi && !fy {
                sy -= 16;
            }
            let sy2;
            if flip {
                sy = 240 - sy;
                sx = 240 - sx;
                sy2 = if fy { sy + 16 } else { sy - 16 };
                fx = !fx;
                fy = !fy;
            } else {
                sy2 = if fy { sy - 16 } else { sy + 16 };
            }

            self.blit_sprite(code, sx, sy, color, fx, fy);
            if multi {
                self.blit_sprite(code + 1, sx, sy2, color, fx, fy);
            }
        }
    }

    fn render_frame(&mut self) {
        if self.variant.uses_boomrang_video() {
            if self.background_disable {
                self.screen_idx.fill(32);
            } else {
                self.screen_idx.fill(32);
                self.draw_back_tilemap(Some(1));
            }
            self.draw_boomrang_sprites(8);
            if !self.background_disable {
                self.draw_back_tilemap(Some(0));
            }
            self.draw_boomrang_sprites(0);
            self.draw_fix_tilemap();
        } else {
            if self.background_disable {
                self.screen_idx.fill(32);
            } else {
                self.draw_back_tilemap(None);
            }
            self.draw_liberate_sprites();
            self.draw_fix_tilemap();
        }

        let dst = self.fb.rgba_mut();
        for y in 0..SCREEN_H as usize {
            let src_row = (VIS_Y0 + y) * 256;
            let dst_row = y * 256 * 4;
            for x in 0..256usize {
                let pen = usize::from(self.screen_idx[src_row + x]).min(32);
                let d = dst_row + x * 4;
                dst[d..d + 4].copy_from_slice(&self.palette[pen]);
            }
        }
    }
}

/// DECO16 main CPU bus implementing `AS_IO` port 0 (bank select / VBlank) and port 1 (TILT),
/// plus exact DECO16 custom opcode semantics (`$8F` VBL, `$67` I/O write, `$87` I/O read,
/// `$0B`/`$13`/`$23`/`$2B`/`$3F`/`$4B`/`$A3`/`$BB`).
struct LiberateMainBus<'a>(&'a mut LiberateHw);

impl Deco16Bus for LiberateMainBus<'_> {
    #[inline]
    fn read(&mut self, addr: u16) -> u8 {
        self.0.main_read(addr)
    }

    #[inline]
    fn write(&mut self, addr: u16, value: u8) {
        self.0.main_write(addr, value);
    }

    #[inline]
    fn read_io(&mut self, addr: u16) -> u8 {
        match addr & 1 {
            0 => self.0.read_in0(),
            _ => 0x00, // TILT port (bit 1 active HIGH = 0 when idle)
        }
    }

    #[inline]
    fn write_io(&mut self, addr: u16, value: u8) {
        if (addr & 1) == 0 {
            let bit = self.0.variant.bank_bit();
            self.0.io_bank_enabled = ((value >> bit) & 1) != 0;
        }
    }

    #[inline]
    fn deco_custom_op(&mut self, info: TrapInfo) -> CustomOpAction {
        match info.opcode {
            // DECO16 $67 imm8: reads AS_IO port 0 (IN0 / VBlank) into A.
            0x67 => {
                let v = self.read_io(0);
                CustomOpAction::Complete { set_a: Some(v), extra_bytes: 1, extra_cycles: 1 }
            }
            // DECO16 $4B imm8: reads AS_IO port 1 (TILT) into A.
            0x4B => {
                let v = self.read_io(1);
                CustomOpAction::Complete { set_a: Some(v), extra_bytes: 1, extra_cycles: 1 }
            }
            // DECO16 2-byte undocumented NOPs ($0B, $2B, $3F, $87, $BB).
            0x0B | 0x2B | 0x3F | 0x87 | 0xBB => {
                CustomOpAction::Complete { set_a: None, extra_bytes: 1, extra_cycles: 1 }
            }
            _ => CustomOpAction::Default,
        }
    }

    #[inline]
    fn illegal_opcode(&mut self, info: TrapInfo) -> TrapAction {
        match info.opcode {
            // DECO16 $8F imm8 (VBL): 2-byte instruction writing imm8 to AS_IO port 0 (bank select).
            0x8F => {
                let val = self.0.main_read(info.pc.wrapping_add(1));
                self.write_io(0, val);
                TrapAction::Handled { extra_bytes: 1, extra_cycles: 2 }
            }
            // DECO16 2-byte undocumented NOPs ($13, $23, $8B, $A3).
            0x13 | 0x23 | 0x8B | 0xA3 => TrapAction::Handled { extra_bytes: 1, extra_cycles: 1 },
            // Liberation / Dual Assault reset preamble ($63 lo hi = encrypted STA $8000): 3-byte NOP.
            0x63 => TrapAction::Handled { extra_bytes: 2, extra_cycles: 2 },
            _ => TrapAction::Default,
        }
    }

    #[inline]
    fn irq(&mut self) -> bool {
        self.0.main_irq
    }
}

struct LiberateAudioBus<'a>(&'a mut LiberateHw);

impl Deco16Bus for LiberateAudioBus<'_> {
    #[inline]
    fn read(&mut self, addr: u16) -> u8 {
        self.0.audio_read(addr)
    }

    #[inline]
    fn write(&mut self, addr: u16, value: u8) {
        self.0.audio_write(addr, value);
    }

    #[inline]
    fn irq(&mut self) -> bool {
        self.0.audio_irq_hold
    }
}

/// Complete `liberate` arcade board driver.
pub struct LiberateDriver {
    main_cpu: Deco16Cpu,
    audio_cpu: Deco16Cpu,
    hw: LiberateHw,
}

impl LiberateDriver {
    /// Instantiates a new `liberate`-family board driver.
    ///
    /// # Errors
    /// Returns an error if required ROM regions are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let desc = rom_set.desc;
        let variant = LiberateVariant::from_shortname(desc.shortname);

        let mut main_rom = rom_set.require_region("maincpu")?.to_vec();
        if main_rom.len() < 0x10000 {
            main_rom.resize(0x10000, 0xFF);
        }

        // Handle ROM_RELOAD mirroring for kamikcab / yellowcbj / yellowcbb.
        match desc.shortname {
            "kamikcab" | "yellowcbj" | "yellowcbb" => {
                let half = main_rom[0x8000..0xC000].to_vec();
                main_rom[0xC000..0x10000].copy_from_slice(&half);
            }
            _ => {}
        }

        // Apply init_prosport nibble swap for boomrang/kamikcab/yellowcb.
        if variant.nibble_swap_rom() {
            for b in &mut main_rom {
                *b = b.rotate_left(4);
            }
        }

        // DECO16 hardware places vectors big-endian at $FFF0 (RESET), $FFF2 (IRQ), $FFF6 (NMI).
        // Mirror them into standard 6502 little-endian vector slots $FFFA..=$FFFF.
        main_rom[0xFFFA] = main_rom[0xFFF7];
        main_rom[0xFFFB] = main_rom[0xFFF6];
        main_rom[0xFFFC] = main_rom[0xFFF1];
        main_rom[0xFFFD] = main_rom[0xFFF0];
        main_rom[0xFFFE] = main_rom[0xFFF3];
        main_rom[0xFFFF] = main_rom[0xFFF2];

        let mut audio_rom = rom_set.require_region("audiocpu")?.to_vec();
        if audio_rom.len() < 0x10000 {
            audio_rom.resize(0x10000, 0xFF);
        }
        if desc.shortname == "boomranga" {
            let page = audio_rom[0xC000..0xE000].to_vec();
            audio_rom[0xE000..0x10000].copy_from_slice(&page);
        }

        let user1 = rom_set.require_region("user1")?.to_vec();
        let gfx1 = rom_set.require_region("gfx1")?;
        let chars = decode_chars_8x8x3(gfx1);
        let sprites = decode_sprites_16x16x3(gfx1);
        let num_chars = chars.len() / 64;
        let num_sprites = sprites.len() / 256;

        let mut gfx2 = rom_set.require_region("gfx2")?.to_vec();
        if gfx2.len() < 0x8000 {
            gfx2.resize(0x8000, 0);
        }
        let (bg_tiles1, bg_tiles2) = decode_bg_tiles(&gfx2);

        let prom = rom_set.require_region("proms")?;
        let mut palette = [[0u8, 0, 0, 0xFF]; 33];
        for (i, slot) in palette.iter_mut().enumerate().take(32.min(prom.len())) {
            *slot = decode_bbgggrrr(prom[i]);
        }
        palette[32] = [0, 0, 0, 0xFF]; // Black when background disabled

        // Main CPU is DECO16; on Liberation/Dual Assault, opcodes in 0x8000..=0xFFFF are bit-swapped.
        // Disable built-in 3-byte VBL ($8F) so our bus executes DECO16's 2-byte `$8F imm8` bank select.
        let mut main_cfg = if variant.liberate_opcode_swap() {
            Deco16Config::deco16().with_decryptor(DecryptorConfig::bit_swap_xor(
                [0, 7, 6, 5, 4, 3, 2, 1],
                0,
                0x8000,
                0xFFFF,
            ))
        } else {
            Deco16Config::deco16()
        };
        main_cfg.vbl_opcode = false;
        let audio_cfg = Deco16Config::encrypted_6502(DecryptorConfig::deco222());

        let (dsw1_base, dsw2_base) = match variant {
            LiberateVariant::Boomrang => (0x3F, 0xBF),
            LiberateVariant::Kamikcab | LiberateVariant::Yellowcb => (0x3F, 0xFF),
            LiberateVariant::Liberate => (0xBF, 0xFF),
            LiberateVariant::Dualaslt => (0x3F, 0xFF),
        };

        let mut drv = Self {
            main_cpu: Deco16Cpu::with_config(main_cfg),
            audio_cpu: Deco16Cpu::with_config(audio_cfg),
            hw: LiberateHw {
                desc,
                variant,
                main_rom,
                audio_rom,
                user1,
                chars,
                sprites,
                bg_tiles1,
                bg_tiles2,
                num_chars,
                num_sprites,
                palette,
                main_ram: [0; 0x1000],
                extra_ram: [0; 0x0600],
                colorram: [0; 0x0400],
                videoram: [0; 0x0400],
                spriteram: [0; 0x0800],
                audio_ram: [0; 0x0200],
                io_ram: [0; 16],
                io_bank_enabled: false,
                background_color: 0,
                background_disable: false,
                flip_screen: false,
                coin_latch: false,
                main_irq: false,
                sound_latch: 0,
                audio_irq_hold: false,
                vblank: false,
                synth: DualAySynth::new(AY_HZ, [0.30, 0.50]),
                input: FrameInput::default(),
                dsw1_base,
                dsw2_base,
                cpu_speed_percent: 100,
                screen_idx: vec![32; 256 * 256],
                fb: Framebuffer::new(SCREEN_W, SCREEN_H),
            },
        };
        drv.apply_config(config);
        drv.reset();
        Ok(drv)
    }
}

impl ArcadeDriver for LiberateDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.hw.desc
    }

    fn hardware_summary(&self) -> String {
        "DECO16 @ 2 MHz + DECO 222 @ 1.5 MHz + 2x AY-3-8912".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.hw.input = *input;
        self.hw.synth.begin_frame();

        // 60 Hz frames start at VBLANK, which lasts 529 us (`liberate.cpp`), on each CPU's clock.
        let main_hz = MAIN_HZ * u64::from(self.hw.cpu_speed_percent) / 100;
        let (main_start, main_end) =
            crate::frame::bounds_rate(self.main_cpu.cycles(), main_hz, 60, 1);
        let (audio_start, audio_end) =
            crate::frame::bounds_rate(self.audio_cpu.cycles(), AUDIO_HZ, 60, 1);
        let slices = i64::from(SLICES_PER_FRAME);
        let main_span = main_end as i64 - main_start;
        let audio_span = audio_end as i64 - audio_start;
        let ay_per_slice = (AY_HZ / 60) / u64::from(SLICES_PER_FRAME);

        for slice in 0..SLICES_PER_FRAME {
            // 16 periodic audio NMIs per frame (960 Hz), the first 1/960 s after power on.
            if (slice & 15) == 0 && (slice != 0 || main_start >= 0) {
                self.audio_cpu.trigger_nmi();
            }

            let prev_vblank = self.hw.vblank;
            self.hw.vblank = u64::from(slice) * 1_000_000 < 529 * 60 * u64::from(SLICES_PER_FRAME);
            if self.hw.vblank && !prev_vblank && main_start >= 0 {
                let p = !self.hw.read_in3();
                if (p & 0x43) != 0 && !self.hw.coin_latch {
                    self.hw.main_irq = true;
                    self.hw.coin_latch = true;
                } else if (p & 0x43) == 0 {
                    self.hw.coin_latch = false;
                }
            }

            let next = i64::from(slice) + 1;
            let main_target = (main_start + main_span * next / slices) as u64;
            while self.main_cpu.cycles() < main_target {
                let mut bus = LiberateMainBus(&mut self.hw);
                self.main_cpu.step(&mut bus);
            }

            let audio_target = (audio_start + audio_span * next / slices) as u64;
            while self.audio_cpu.cycles() < audio_target {
                let mut bus = LiberateAudioBus(&mut self.hw);
                self.audio_cpu.step(&mut bus);
            }

            self.hw.synth.advance_ay_clocks(ay_per_slice, render_audio);
        }

        self.hw.synth.finish_frame(REFRESH_HZ_MILLI, render_audio);
        if render_video {
            self.hw.render_frame();
        }
    }

    fn reset(&mut self) {
        self.hw.main_ram.fill(0);
        self.hw.extra_ram.fill(0);
        self.hw.colorram.fill(0);
        self.hw.videoram.fill(0);
        self.hw.spriteram.fill(0);
        self.hw.audio_ram.fill(0);
        self.hw.io_ram.fill(0);
        self.hw.io_bank_enabled = false;
        self.hw.background_color = 0;
        self.hw.background_disable = false;
        self.hw.flip_screen = false;
        self.hw.coin_latch = false;
        self.hw.main_irq = false;
        self.hw.sound_latch = 0;
        self.hw.audio_irq_hold = false;
        self.hw.vblank = false;
        self.main_cpu.reset();
        self.audio_cpu.reset();
        self.hw.synth.reset();
        self.hw.fb.clear([0, 0, 0, 0xFF]);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame {
            width: self.hw.fb.width(),
            height: self.hw.fb.height(),
            rgba: self.hw.fb.rgba(),
        }
    }

    fn audio_samples(&self) -> &[i16] {
        self.hw.synth.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.hw.cpu_speed_percent = config.cpu_speed_percent.clamp(25, 400);
        if config.dip_a != 0 {
            self.hw.dsw1_base = config.dip_a;
        }
        if config.dip_b != 0 {
            self.hw.dsw2_base = config.dip_b;
        }
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"LIBR", 1, |io, _| {
            self.main_cpu.state(io);
            self.audio_cpu.state(io);
            self.hw.synth.state(io);
            self.hw.main_ram.state(io);
            self.hw.extra_ram.state(io);
            self.hw.colorram.state(io);
            self.hw.videoram.state(io);
            self.hw.spriteram.state(io);
            self.hw.audio_ram.state(io);
            self.hw.io_ram.state(io);
            self.hw.io_bank_enabled.state(io);
            self.hw.background_color.state(io);
            self.hw.background_disable.state(io);
            self.hw.flip_screen.state(io);
            self.hw.coin_latch.state(io);
            self.hw.main_irq.state(io);
            self.hw.sound_latch.state(io);
            self.hw.audio_irq_hold.state(io);
            self.hw.vblank.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.hw.main_ram)
    }
}

/// Constructs a `liberate`-family board driver instance.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(LiberateDriver::new(rom_set, config)?))
}

/// Returns all 7 ROM set descriptors for the `liberate` board family.
#[must_use]
pub fn rom_sets() -> &'static [&'static RomSetDesc] {
    ROM_SETS
}
