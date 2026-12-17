//! Irem M90 / M97 / M99 arcade board family driver.
//!
//! Supports all 19 sets from MAME `src/mame/irem/m90.cpp` (BSD-3-Clause):
//! `hasamu`, `dynablst`, `bombrman`, `atompunk`, `bbmanw`, `bbmanwj`, `bbmanwja`,
//! `newapunk`, `quizf1`, `riskchal`, `gussun`, `matchit2`, `shisen2`, `dicegame`,
//! plus bootlegs `dynablstb`/`dynablstb2`/`dynablstb3`/`dynablstb4` and `bomblord`.
//!
//! Hardware:
//! - Main CPU: NEC V35 @ 16 MHz with per-game Software Guard opcode decryption
//!   (or unencrypted V30 @ 8 MHz on `dynablsb`/`bomblord` bootlegs)
//! - Sound CPU: Z80 @ 3.579545 MHz + YM2151 + M72/M99 8-bit sample DAC
//! - Video: NANAO GA-25 dual scrolling playfields (512x512 or 1024x512, rowscroll
//!   and per-line Y-offset tables) + 16x16 multi-height sprites + 512-color xBGR555 palette.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_state::{StateIo, Stateful};
use forge_v30::{Bus as V30Bus, Model as V30Model, V30};
use forge_ym2151::Ym2151;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::irem_seibu::irem_v30::common::{
    M72Audio, RstNegBuffer, SoundLatch8, decode_8x8_planar4, decode_16x16_planar4_split, run_v30,
    xbgr555_to_rgba,
};
use crate::irem_seibu::irem_v30::irem_cpu::{
    BOMBERMAN_DECRYPT, DYNABLASTER_DECRYPT, GUNFORCE_DECRYPT, GUSSUN_DECRYPT, LETHALTH_DECRYPT,
    MATCHIT2_DECRYPT,
};
use crate::irem_seibu::irem_v30::m90_roms;
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Driver identifier registered in `cab-drivers`.
pub const DRIVER_ID: &str = "m90";

/// Vertical refresh rate in Hz.
const REFRESH_HZ: f64 = 60.0;
/// Main V35 clock (16 MHz).
const V35_CLOCK_HZ: f64 = 16_000_000.0;
/// Bootleg V30 clock (8 MHz).
const V30_BOOTLEG_HZ: f64 = 8_000_000.0;
/// Sound Z80 and YM2151 clock (3.579545 MHz).
const SOUND_CLOCK_HZ: f64 = 3_579_545.0;
/// Sample playback NMI rate (`128 * 60 = 7680 Hz`).
const SAMPLE_NMI_HZ: f64 = 128.0 * 60.0;

/// Board hardware variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum M90Variant {
    /// Standard M90/M97 V35 board with M72-style sound ports + real Z80 NMI.
    Standard,
    /// M99 board (`bbmanw`, `bbmanwj`, `newapunk`): Pound-for-Pound style sound ports + fake NMI.
    M99,
    /// Quiz F1 (standard M90 + banked `user1` ROM at `0x80000..0x8FFFF`).
    QuizF1,
    /// `dynablsb` bootlegs (V30 @ 8 MHz, separate spriteram at `0x60000`, direct DAC).
    Dynablsb,
    /// `bomblord` bootleg (V30 @ 8 MHz, bitswapped ROM, spriteram at `0xC0000`, M99 sound).
    Bomblord,
}

#[derive(Clone, Copy)]
struct M90Profile {
    variant: M90Variant,
    decrypt: Option<&'static [u8; 256]>,
    vis_x: i32,
    vis_y: i32,
    width: usize,
    height: usize,
    /// Offset in `maincpu` from which the 16-byte reset vector at `0xFFFF0` is copied.
    reset_vec_src: usize,
    four_player: bool,
    extra_buttons: u8,
    swap_p1_p2: bool,
    default_dsw: u16,
}

fn profile_for(shortname: &str) -> M90Profile {
    match shortname {
        "hasamu" => M90Profile {
            variant: M90Variant::Standard,
            decrypt: Some(&GUNFORCE_DECRYPT),
            vis_x: 48,
            vis_y: 136,
            width: 384,
            height: 240,
            reset_vec_src: 0x3FFF0,
            four_player: false,
            extra_buttons: 2,
            swap_p1_p2: false,
            default_dsw: 0xFFBF,
        },
        "dynablst" | "atompunk" => M90Profile {
            variant: M90Variant::Standard,
            decrypt: Some(&BOMBERMAN_DECRYPT),
            vis_x: 80,
            vis_y: 136,
            width: 320,
            height: 240,
            reset_vec_src: 0x3FFF0,
            four_player: true,
            extra_buttons: 2,
            swap_p1_p2: false,
            default_dsw: 0xFFBF,
        },
        "bombrman" => M90Profile { four_player: false, ..profile_for("dynablst") },
        "dynablstb" | "dynablstb2" | "dynablstb3" | "dynablstb4" => M90Profile {
            variant: M90Variant::Dynablsb,
            decrypt: None,
            vis_x: 0,
            vis_y: 0,
            width: 320,
            height: 240,
            reset_vec_src: 0x3FFF0,
            four_player: true,
            extra_buttons: 2,
            swap_p1_p2: true,
            default_dsw: 0xFFBF,
        },
        "dicegame" => M90Profile {
            variant: M90Variant::Standard,
            decrypt: None,
            vis_x: 80,
            vis_y: 136,
            width: 320,
            height: 240,
            reset_vec_src: 0x3FFF0,
            four_player: false,
            extra_buttons: 2,
            swap_p1_p2: false,
            default_dsw: 0xFFBF,
        },
        "bbmanw" | "newapunk" => M90Profile {
            variant: M90Variant::M99,
            decrypt: Some(&DYNABLASTER_DECRYPT),
            vis_x: 80,
            vis_y: 136,
            width: 320,
            height: 240,
            reset_vec_src: 0x7FFF0,
            four_player: true,
            extra_buttons: 2,
            swap_p1_p2: false,
            default_dsw: 0xFFBF,
        },
        "bbmanwj" => M90Profile { default_dsw: 0xFBBF, ..profile_for("bbmanw") },
        "bbmanwja" => M90Profile {
            variant: M90Variant::Standard,
            default_dsw: 0xFBBF,
            ..profile_for("bbmanw")
        },
        "bomblord" => M90Profile {
            variant: M90Variant::Bomblord,
            decrypt: None,
            vis_x: 80,
            vis_y: 136,
            width: 320,
            height: 240,
            reset_vec_src: 0x7FFF0,
            four_player: true,
            extra_buttons: 2,
            swap_p1_p2: false,
            default_dsw: 0xFFBF,
        },
        "quizf1" => M90Profile {
            variant: M90Variant::QuizF1,
            decrypt: Some(&LETHALTH_DECRYPT),
            vis_x: 48,
            vis_y: 128,
            width: 384,
            height: 256,
            reset_vec_src: 0x7FFF0,
            four_player: false,
            extra_buttons: 4,
            swap_p1_p2: false,
            default_dsw: 0xFF9F,
        },
        "riskchal" | "gussun" => M90Profile {
            variant: M90Variant::Standard,
            decrypt: Some(&GUSSUN_DECRYPT),
            vis_x: 80,
            vis_y: 136,
            width: 320,
            height: 240,
            reset_vec_src: 0x7FFF0,
            four_player: false,
            extra_buttons: 2,
            swap_p1_p2: false,
            default_dsw: 0xFFBF,
        },
        "matchit2" | "shisen2" => M90Profile {
            variant: M90Variant::Standard,
            decrypt: Some(&MATCHIT2_DECRYPT),
            vis_x: 48,
            vis_y: 128,
            width: 384,
            height: 256,
            reset_vec_src: 0x7FFF0,
            four_player: false,
            extra_buttons: 3,
            swap_p1_p2: false,
            default_dsw: if shortname == "matchit2" { 0xFFFF } else { 0xFFBF },
        },
        _ => profile_for("bbmanw"),
    }
}

/// Bit-swap helper matching MAME's `bitswap<16>` for `init_bomblord`.
fn bitswap16(val: u16, bits: [u8; 16]) -> u16 {
    let mut out = 0u16;
    for (i, &b) in bits.iter().enumerate() {
        if ((val >> b) & 1) != 0 {
            out |= 1 << (15 - i);
        }
    }
    out
}

/// Shared M90 board state accessed by main V35/V30 and sound Z80 buses.
struct M90State {
    profile: M90Profile,
    main_rom: Vec<u8>,
    user1_rom: Vec<u8>,
    sound_rom: Vec<u8>,
    samples_rom: Vec<u8>,
    tiles: Vec<u8>,
    num_tiles: usize,
    sprites: Vec<u8>,
    num_sprites: usize,

    work_ram: Vec<u8>,
    vram: Vec<u8>,
    bootleg_spriteram: Vec<u16>,
    paletteram: [u16; 512],
    palette_rgba: [[u8; 4]; 512],
    sound_ram: [u8; 0x1000],

    video_control: [u16; 8],
    quizf1_bank: usize,
    in_vblank: bool,
    bootleg_irq_pending: bool,

    sound_irq: RstNegBuffer,
    soundlatch: SoundLatch8,
    m72_audio: M72Audio,
    ym2151: Ym2151,
    dynablsb_irq_pending: bool,

    p1_p2: u16,
    system: u8,
    dsw: u16,
    p3_p4: u16,
    config: DriverConfig,
}

impl M90State {
    fn reset(&mut self) {
        self.work_ram.fill(0);
        self.vram.fill(0);
        self.bootleg_spriteram.fill(0);
        self.paletteram = [0; 512];
        self.palette_rgba = [[0, 0, 0, 0xFF]; 512];
        self.sound_ram = [0; 0x1000];
        self.video_control = [0; 8];
        self.quizf1_bank = 0;
        self.in_vblank = false;
        self.bootleg_irq_pending = false;
        self.sound_irq.reset();
        self.soundlatch.reset();
        self.m72_audio.reset();
        self.ym2151.reset();
        self.dynablsb_irq_pending = false;
        self.p1_p2 = 0xFFFF;
        self.system = 0x7F;
        self.dsw = self.effective_dsw(false);
        self.p3_p4 = 0xFFFF;
    }

    fn effective_dsw(&self, service_active: bool) -> u16 {
        let mut dsw = self.profile.default_dsw;
        if self.config.free_play {
            dsw = (dsw | 0x0800) & !0xF000;
        }
        if service_active {
            dsw &= !0x0080;
        }
        dsw
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let (p1, p2) = if self.profile.swap_p1_p2 {
            (input.pads[1], input.pads[0])
        } else {
            (input.pads[0], input.pads[1])
        };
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
        if self.profile.extra_buttons >= 4 && p1.has(ArcadePad::BTN4) {
            p12 &= !0x0010;
        }
        if self.profile.extra_buttons >= 3 && p1.has(ArcadePad::BTN3) {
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
        if self.profile.extra_buttons >= 4 && p2.has(ArcadePad::BTN4) {
            p12 &= !0x1000;
        }
        if self.profile.extra_buttons >= 3 && p2.has(ArcadePad::BTN3) {
            p12 &= !0x2000;
        }
        if p2.has(ArcadePad::BTN2) {
            p12 &= !0x4000;
        }
        if p2.has(ArcadePad::BTN1) {
            p12 &= !0x8000;
        }
        self.p1_p2 = p12;

        let mut sys = 0x7Fu8;
        if input.pads[0].has(ArcadePad::START) {
            sys &= !0x01;
        }
        if input.pads[1].has(ArcadePad::START) {
            sys &= !0x02;
        }
        if input.pads[0].has(ArcadePad::COIN) {
            sys &= !0x04;
        }
        if input.pads[1].has(ArcadePad::COIN) {
            sys &= !0x08;
        }
        if input.pads[0].has(ArcadePad::SERVICE) {
            sys &= !0x10;
        }
        if input.pads[0].has(ArcadePad::TEST) {
            sys &= !0x20;
        }
        self.system = sys;
        self.dsw = self.effective_dsw(input.service_active);

        let mut p34 = 0xFFFFu16;
        if self.profile.four_player {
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
    fn refresh_sound_irq(&mut self) {
        if self.profile.variant != M90Variant::Dynablsb {
            self.sound_irq.set_rst18(self.soundlatch.pending);
            self.sound_irq.set_rst28(self.ym2151.irq());
        }
    }

    #[inline]
    fn vram_u16(&self, word_idx: usize) -> u16 {
        let b = (word_idx & 0x7FFF) * 2;
        u16::from_le_bytes([self.vram[b], self.vram[b + 1]])
    }

    #[inline]
    fn main_read_u8(&mut self, addr: u32) -> u8 {
        let a = addr & 0xF_FFFF;
        if a < 0x40000 {
            return self.main_rom[a as usize];
        }
        if a >= 0xFFFF0 {
            return self.main_rom[a as usize];
        }
        match a {
            0x00000..=0x3FFFF => self.main_rom[a as usize],
            0x40000..=0x7FFFF if self.profile.variant != M90Variant::Dynablsb => {
                self.main_rom[a as usize]
            }
            0x60000..=0x60FFF if self.profile.variant == M90Variant::Dynablsb => {
                let off = (a - 0x60000) as usize;
                let w = self.bootleg_spriteram[off >> 1];
                if off & 1 == 0 { w as u8 } else { (w >> 8) as u8 }
            }
            0x80000..=0x8FFFF if self.profile.variant == M90Variant::QuizF1 => {
                let off = self.quizf1_bank * 0x10000 + (a - 0x80000) as usize;
                self.user1_rom.get(off).copied().unwrap_or(0xFF)
            }
            0xA0000..=0xA3FFF => self.work_ram[(a - 0xA0000) as usize],
            0xC0000..=0xC0FFF if self.profile.variant == M90Variant::Bomblord => {
                let off = (a - 0xC0000) as usize;
                let w = self.bootleg_spriteram[off >> 1];
                if off & 1 == 0 { w as u8 } else { (w >> 8) as u8 }
            }
            0xD0000..=0xDFFFF => self.vram[(a - 0xD0000) as usize],
            0xE0000..=0xE03FF => {
                let off = (a - 0xE0000) as usize;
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
            0x60000..=0x60FFF if self.profile.variant == M90Variant::Dynablsb => {
                let off = (a - 0x60000) as usize;
                let slot = &mut self.bootleg_spriteram[off >> 1];
                if off & 1 == 0 {
                    *slot = (*slot & 0xFF00) | u16::from(val);
                } else {
                    *slot = (*slot & 0x00FF) | (u16::from(val) << 8);
                }
            }
            0xA0000..=0xA3FFF => self.work_ram[(a - 0xA0000) as usize] = val,
            0xC0000..=0xC0FFF if self.profile.variant == M90Variant::Bomblord => {
                let off = (a - 0xC0000) as usize;
                let slot = &mut self.bootleg_spriteram[off >> 1];
                if off & 1 == 0 {
                    *slot = (*slot & 0xFF00) | u16::from(val);
                } else {
                    *slot = (*slot & 0x00FF) | (u16::from(val) << 8);
                }
            }
            0xD0000..=0xDFFFF => self.vram[(a - 0xD0000) as usize] = val,
            0xE0000..=0xE03FF => {
                let off = (a - 0xE0000) as usize;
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
            0x02 => (self.system & 0x7F) | if self.in_vblank { 0x80 } else { 0x00 },
            0x03 => 0xFF,
            0x04 => self.dsw as u8,
            0x05 => (self.dsw >> 8) as u8,
            0x06 => self.p3_p4 as u8,
            0x07 => (self.p3_p4 >> 8) as u8,
            _ => 0xFF,
        }
    }

    fn main_out_u8(&mut self, port: u16, val: u8) {
        match port {
            0x00 => {
                self.soundlatch.write(val);
                self.refresh_sound_irq();
            }
            0x04 if self.profile.variant == M90Variant::QuizF1 => {
                self.quizf1_bank = usize::from(val & 0x0F);
            }
            0x80..=0x8F => {
                let off = usize::from(port - 0x80);
                let idx = off >> 1;
                if off & 1 == 0 {
                    self.video_control[idx] = (self.video_control[idx] & 0xFF00) | u16::from(val);
                } else {
                    self.video_control[idx] =
                        (self.video_control[idx] & 0x00FF) | (u16::from(val) << 8);
                }
            }
            _ => {}
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_tilemap_layer(
        &self,
        fb: &mut [u8],
        pri_buf: &mut [u8],
        vram_base: usize,
        wide: bool,
        transparent: bool,
        scrollx_fn: impl Fn(i32) -> i32,
        scrolly_fn: impl Fn(i32) -> i32,
    ) {
        if self.num_tiles == 0 {
            return;
        }
        let w = self.profile.width;
        let h = self.profile.height;
        let map_w = if wide { 1024 } else { 512 };
        let row_tiles = if wide { 128 } else { 64 };

        for y_out in 0..h {
            let screen_y = y_out as i32 + self.profile.vis_y;
            let sy = scrolly_fn(screen_y);
            let map_y = (screen_y + sy) & 511;
            let ty = (map_y >> 3) as usize;
            let py = (map_y & 7) as usize;
            let sx_row = scrollx_fn(map_y);
            let row_pri = y_out * w;
            let row_rgba = row_pri * 4;

            for x_out in 0..w {
                let screen_x = x_out as i32 + self.profile.vis_x;
                let map_x = (screen_x + sx_row) & (map_w - 1);
                let tx = (map_x >> 3) as usize;
                let px = (map_x & 7) as usize;

                let tile_idx = ty * row_tiles + tx;
                let code_w = self.vram_u16(vram_base + tile_idx * 2);
                let attr_w = self.vram_u16(vram_base + tile_idx * 2 + 1);

                let tile = usize::from(code_w) % self.num_tiles;
                let color = usize::from(attr_w & 0x0F);
                let fx = (attr_w & 0x40) != 0;
                let fy = (attr_w & 0x80) != 0;
                let hi_pri = (attr_w & 0x30) != 0;

                let sx = if fx { 7 - px } else { px };
                let sy_p = if fy { 7 - py } else { py };
                let pen = self.tiles[tile * 64 + sy_p * 8 + sx];
                if transparent && pen == 0 {
                    continue;
                }
                if hi_pri {
                    pri_buf[row_pri + x_out] = 1;
                }
                let pal_idx = (color * 16 + usize::from(pen)) & 0xFF;
                let dst = row_rgba + x_out * 4;
                fb[dst..dst + 4].copy_from_slice(&self.palette_rgba[pal_idx]);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn blit_sprite(
        &self,
        fb: &mut [u8],
        pri_buf: &[u8],
        code: usize,
        color: usize,
        fx: bool,
        fy: bool,
        sx: i32,
        sy: i32,
        behind_hi_tile: bool,
    ) {
        if self.num_sprites == 0 {
            return;
        }
        let w = self.profile.width;
        let h = self.profile.height;
        let base_x = sx - self.profile.vis_x;
        let base_y = sy - self.profile.vis_y;
        if base_x + 16 <= 0 || base_x >= w as i32 || base_y + 16 <= 0 || base_y >= h as i32 {
            return;
        }
        let spr = code % self.num_sprites;
        let src_base = spr * 256;
        for py in 0..16i32 {
            let dy = base_y + py;
            if !(0..h as i32).contains(&dy) {
                continue;
            }
            let spy = if fy { 15 - py } else { py } as usize;
            let row_p = (dy as usize) * w;
            let row_r = row_p * 4;
            for px in 0..16i32 {
                let dx = base_x + px;
                if !(0..w as i32).contains(&dx) {
                    continue;
                }
                let dxu = dx as usize;
                if behind_hi_tile && pri_buf[row_p + dxu] != 0 {
                    continue;
                }
                let spx = if fx { 15 - px } else { px } as usize;
                let pen = self.sprites[src_base + spy * 16 + spx];
                if pen != 0 {
                    let pal_idx = 256 + ((color * 16 + usize::from(pen)) & 0xFF);
                    let dst = row_r + dxu * 4;
                    fb[dst..dst + 4].copy_from_slice(&self.palette_rgba[pal_idx]);
                }
            }
        }
    }

    fn render_frame(&self, fb: &mut [u8], pri_buf: &mut [u8]) {
        let w = self.profile.width;
        let h = self.profile.height;
        pri_buf.fill(0);

        match self.profile.variant {
            M90Variant::Standard | M90Variant::M99 | M90Variant::QuizF1 => {
                if (self.video_control[7] & 0x04) != 0 {
                    for chunk in fb.as_chunks_mut::<4>().0 {
                        *chunk = [0, 0, 0, 0xFF];
                    }
                    return;
                }

                // Playfield 2 (layer 1, bottom)
                let ctrl1 = self.video_control[6];
                if (ctrl1 & 0x10) == 0 {
                    let wide = (ctrl1 & 0x04) != 0;
                    let base = usize::from(if wide { ctrl1 & 2 } else { ctrl1 & 3 }) << 13;
                    let rowscroll = (ctrl1 & 0x20) != 0;
                    let ytable = (ctrl1 & 0x40) != 0;
                    let bias = -2 + if wide { 256 } else { 0 };
                    let fixed_x = i32::from(self.video_control[3]) + bias;
                    let fixed_y = i32::from(self.video_control[2]);
                    self.draw_tilemap_layer(
                        fb,
                        pri_buf,
                        base,
                        wide,
                        false,
                        |map_y| {
                            if rowscroll {
                                i32::from(self.vram_u16(0xF400 / 2 + (map_y as usize & 0x1FF)))
                                    + bias
                            } else {
                                fixed_x
                            }
                        },
                        |screen_y| {
                            if ytable {
                                0x200
                                    + i32::from(
                                        self.vram_u16(0xFC00 / 2 + (screen_y as usize & 0x1FF)),
                                    )
                            } else {
                                fixed_y
                            }
                        },
                    );
                } else {
                    let bg0 = self.palette_rgba[0];
                    for chunk in fb.as_chunks_mut::<4>().0 {
                        *chunk = bg0;
                    }
                }

                // Playfield 1 (layer 0, top)
                let ctrl0 = self.video_control[5];
                if (ctrl0 & 0x10) == 0 {
                    let wide = (ctrl0 & 0x04) != 0;
                    let base = usize::from(if wide { ctrl0 & 2 } else { ctrl0 & 3 }) << 13;
                    let rowscroll = (ctrl0 & 0x20) != 0;
                    let ytable = (ctrl0 & 0x40) != 0;
                    let bias = 2 + if wide { 256 } else { 0 };
                    let fixed_x = i32::from(self.video_control[1]) + bias;
                    let fixed_y = i32::from(self.video_control[0]);
                    self.draw_tilemap_layer(
                        fb,
                        pri_buf,
                        base,
                        wide,
                        true,
                        |map_y| {
                            if rowscroll {
                                i32::from(self.vram_u16(0xF000 / 2 + (map_y as usize & 0x1FF)))
                                    + bias
                            } else {
                                fixed_x
                            }
                        },
                        |screen_y| {
                            if ytable {
                                0x200
                                    + i32::from(
                                        self.vram_u16(0xF800 / 2 + (screen_y as usize & 0x1FF)),
                                    )
                            } else {
                                fixed_y
                            }
                        },
                    );
                }

                // Sprites at VRAM 0xEE00..0xEFF7
                let spr_base = 0xEE00 / 2;
                let pri_mode = self.video_control[7];
                let mut offs = (0x1F2 / 2) as isize;
                while offs >= 0 {
                    let o = spr_base + offs as usize;
                    let w0 = self.vram_u16(o);
                    let w1 = self.vram_u16(o + 1);
                    let w2 = self.vram_u16(o + 2);
                    let colour = usize::from((w0 >> 9) & 0x0F);
                    let y_multi = 1usize << ((w0 >> 13) & 3);
                    let x = i32::from(w2 & 0x1FF) - 16;
                    let y = 512 - i32::from(w0 & 0x1FF) - 16 * (y_multi as i32);
                    let fx = (w2 & 0x0200) != 0;
                    let fy = (w0 & 0x8000) != 0;
                    let behind = if (pri_mode & 0x01) != 0 {
                        (colour & 0x08) == 0
                    } else if (pri_mode & 0x02) != 0 {
                        (colour & 0x0C) != 0x0C
                    } else {
                        true
                    };
                    for i in 0..y_multi {
                        let c = usize::from(w1) + if fy { y_multi - 1 - i } else { i };
                        self.blit_sprite(
                            fb,
                            pri_buf,
                            c,
                            colour,
                            fx,
                            fy,
                            x,
                            y + (i as i32) * 16,
                            behind,
                        );
                    }
                    offs -= 3;
                }
            }
            M90Variant::Bomblord => {
                let _ = (w, h);
                for chunk in fb.as_chunks_mut::<4>().0 {
                    *chunk = [0, 0, 0, 0xFF];
                }
                let wide1 = (self.video_control[6] & 0x02) != 0;
                let sx1 = i32::from(self.vram_u16(0xF000 / 2)) - 16;
                let sy1 = i32::from(self.vram_u16(0xF008 / 2)) + if wide1 { 388 } else { -120 };
                self.draw_tilemap_layer(fb, pri_buf, 0x4000, wide1, true, |_| sx1, |_| sy1);

                let wide0 = (self.video_control[6] & 0x04) != 0;
                let rs0 = (self.video_control[6] & 0x20) != 0;
                let sy0 = i32::from(self.vram_u16(0xF00C / 2)) + if wide0 { 392 } else { -116 };
                let sx0_fixed = i32::from(self.vram_u16(0xF004 / 2)) - 12;
                self.draw_tilemap_layer(
                    fb,
                    pri_buf,
                    0x0000,
                    wide0,
                    true,
                    |map_y| {
                        if rs0 {
                            i32::from(self.vram_u16(0xF400 / 2 + (map_y as usize & 0x1FF))) - 12
                                + if wide0 { 256 } else { 0 }
                        } else {
                            sx0_fixed
                        }
                    },
                    |_| sy0,
                );

                // Bomblord sprites
                let mut offs = 7usize;
                let mut last = 0usize;
                while offs + 3 < self.bootleg_spriteram.len()
                    && self.bootleg_spriteram[offs] != 0x8000
                {
                    last = offs;
                    offs += 4;
                }
                let mut cur = last as isize;
                while cur >= 7 {
                    let o = cur as usize;
                    let sprite = usize::from(self.bootleg_spriteram[o + 1]);
                    let colour = usize::from((self.bootleg_spriteram[o + 2] >> 9) & 0x0F);
                    let mut y = 512 - (i32::from(self.bootleg_spriteram[o] & 0x1FF) + 152);
                    if y < 0 {
                        y += 512;
                    }
                    let x = i32::from(self.bootleg_spriteram[o + 3] & 0x1FF);
                    let fx = (self.bootleg_spriteram[o + 3] & 0x0200) != 0;
                    let fy = (self.bootleg_spriteram[o + 2] & 0x8000) != 0;
                    self.blit_sprite(fb, pri_buf, sprite, colour, fx, fy, x, y, (colour & 8) == 0);
                    cur -= 4;
                }
            }
            M90Variant::Dynablsb => {
                for chunk in fb.as_chunks_mut::<4>().0 {
                    *chunk = [0, 0, 0, 0xFF];
                }
                let ctrl = self.vram_u16(0xF008 / 2);
                let wide0 = (ctrl & 0x4000) == 0;
                let sx0 = i32::from(self.vram_u16(0xF004 / 2)) + 64;
                let sy0 = i32::from(self.vram_u16(0xF006 / 2)) + if wide0 { 512 } else { 4 };
                self.draw_tilemap_layer(fb, pri_buf, 0x0000, wide0, false, |_| sx0, |_| sy0);

                let wide1 = (ctrl & 0x8000) == 0;
                let sx1 = i32::from(self.vram_u16(0xF000 / 2)) + 68;
                let sy1 = i32::from(self.vram_u16(0xF002 / 2)) + if wide1 { 512 } else { 4 };
                self.draw_tilemap_layer(fb, pri_buf, 0x4000, wide1, true, |_| sx1, |_| sy1);

                let mut offs = 7usize;
                let mut last = 0usize;
                while offs + 3 < self.bootleg_spriteram.len()
                    && self.bootleg_spriteram[offs] != 0xFFFF
                {
                    last = offs;
                    offs += 4;
                }
                let mut cur = last as isize;
                while cur >= 7 {
                    let o = cur as usize;
                    let sprite = usize::from(self.bootleg_spriteram[o + 1]);
                    let colour = usize::from((self.bootleg_spriteram[o + 2] >> 9) & 0x0F);
                    let mut y = 512 - (i32::from(self.bootleg_spriteram[o] & 0x1FF) + 288);
                    if y < 0 {
                        y += 512;
                    }
                    let x = i32::from(self.bootleg_spriteram[o + 3] & 0x1FF) - 80;
                    let fx = (self.bootleg_spriteram[o + 3] & 0x0200) != 0;
                    let fy = (self.bootleg_spriteram[o + 2] & 0x8000) != 0;
                    self.blit_sprite(fb, pri_buf, sprite, colour, fx, fy, x, y, (colour & 8) == 0);
                    cur -= 4;
                }
            }
        }
    }
}

struct M90MainBus<'a>(&'a mut M90State);

impl V30Bus for M90MainBus<'_> {
    #[inline(always)]
    fn read_u8(&mut self, addr: u32) -> u8 {
        self.0.main_read_u8(addr)
    }

    #[inline(always)]
    fn read_u16(&mut self, addr: u32) -> u16 {
        let a = addr & 0xF_FFFF;
        if a < 0x3FFFF {
            let i = a as usize;
            return u16::from_le_bytes([self.0.main_rom[i], self.0.main_rom[i + 1]]);
        }
        if (0xA0000..0xA3FFF).contains(&a) {
            let i = (a - 0xA0000) as usize;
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
        if (0xA0000..0xA3FFF).contains(&a) {
            let i = (a - 0xA0000) as usize;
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

    #[inline(always)]
    fn fetch_op_u8(&mut self, addr: u32) -> u8 {
        let raw = self.0.main_read_u8(addr);
        if let Some(table) = self.0.profile.decrypt { table[usize::from(raw)] } else { raw }
    }

    fn in_u8(&mut self, port: u16) -> u8 {
        self.0.main_in_u8(port)
    }

    fn out_u8(&mut self, port: u16, val: u8) {
        self.0.main_out_u8(port, val);
    }

    fn poll_irq(&mut self) -> Option<u8> {
        if !self.0.bootleg_irq_pending {
            return None;
        }
        match self.0.profile.variant {
            M90Variant::Dynablsb => Some(0x60 / 4),
            M90Variant::Bomblord => Some(0x50 / 4),
            _ => None,
        }
    }

    fn ack_irq(&mut self, _vec: u8) {
        self.0.bootleg_irq_pending = false;
    }
}

struct M90SoundBus<'a>(&'a mut M90State);

impl Z80Bus for M90SoundBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        if address < 0xF000 {
            self.0.sound_rom.get(usize::from(address)).copied().unwrap_or(0xFF)
        } else {
            self.0.sound_ram[usize::from(address - 0xF000)]
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        if address >= 0xF000 {
            self.0.sound_ram[usize::from(address - 0xF000)] = value;
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        let p = (port & 0xFF) as u8;
        match self.0.profile.variant {
            M90Variant::M99 | M90Variant::Bomblord => match p {
                0x40..=0x41 => self.0.ym2151.read_port(p & 1),
                0x42 => self.0.soundlatch.read_keep(),
                _ => 0xFF,
            },
            M90Variant::Dynablsb => match p {
                0x00..=0x01 => self.0.ym2151.read_port(p & 1),
                0x80 => self.0.soundlatch.read_ack(),
                _ => 0xFF,
            },
            M90Variant::Standard | M90Variant::QuizF1 => match p {
                0x00..=0x01 => self.0.ym2151.read_port(p & 1),
                0x80 => self.0.soundlatch.read_keep(),
                0x84 => self.0.m72_audio.sample_r(&self.0.samples_rom),
                _ => 0xFF,
            },
        }
    }

    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        let p = (port & 0xFF) as u8;
        match self.0.profile.variant {
            M90Variant::M99 | M90Variant::Bomblord => match p {
                0x00..=0x01 => self.0.m72_audio.poundfor_sample_addr_w(p, value),
                0x40..=0x41 => {
                    self.0.ym2151.write_port(p & 1, value);
                    self.0.refresh_sound_irq();
                }
                0x42 => {
                    self.0.soundlatch.acknowledge();
                    self.0.refresh_sound_irq();
                }
                _ => {}
            },
            M90Variant::Dynablsb => match p {
                0x00..=0x01 => self.0.ym2151.write_port(p & 1, value),
                0x82 => self.0.m72_audio.dac_write(value),
                _ => {}
            },
            M90Variant::Standard | M90Variant::QuizF1 => match p {
                0x00..=0x01 => {
                    self.0.ym2151.write_port(p & 1, value);
                    self.0.refresh_sound_irq();
                }
                0x80..=0x81 => self.0.m72_audio.rtype2_sample_addr_w(p & 1, value),
                0x82 => self.0.m72_audio.sample_w(value),
                0x83 => {
                    self.0.soundlatch.acknowledge();
                    self.0.refresh_sound_irq();
                }
                _ => {}
            },
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        if self.0.profile.variant == M90Variant::Dynablsb {
            self.0.dynablsb_irq_pending
        } else {
            self.0.sound_irq.int_active()
        }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        if self.0.profile.variant == M90Variant::Dynablsb {
            self.0.dynablsb_irq_pending = false;
            0xFF
        } else {
            self.0.sound_irq.vector()
        }
    }

    fn nmi(&mut self, _at: u64) -> bool {
        if self.0.profile.variant == M90Variant::Dynablsb && self.0.soundlatch.pending {
            self.0.soundlatch.acknowledge();
            true
        } else {
            false
        }
    }

    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.0.profile.variant == M90Variant::Dynablsb && self.0.soundlatch.pending {
            at
        } else {
            u64::MAX
        }
    }
}

/// Complete Irem M90 / M97 / M99 arcade board driver.
pub struct M90Driver {
    desc: &'static RomSetDesc,
    main_cpu: V30,
    sound_cpu: Z80Cpu,
    state: M90State,

    fb: Vec<u8>,
    pri_buf: Vec<u8>,
    mixer: AudioMixer,
    ym_buf: Vec<i16>,
    dac_buf: Vec<i16>,

    main_cyc_frac: f64,
    sound_cyc_frac: f64,
    ym_sample_frac: f64,
    nmi_frac: f64,
    out_sample_frac: f64,
}

/// Instantiates an [`M90Driver`] for a loaded ROM set and configuration.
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
    // Copy reset vector (`ROM_COPY("maincpu", 0x3FFF0/0x7FFF0, 0xFFFF0, 0x10)`).
    let vec_src = profile.reset_vec_src;
    let vec_copy: [u8; 16] = main_rom[vec_src..vec_src + 16]
        .try_into()
        .map_err(|_| "maincpu too small for reset vector".to_string())?;
    main_rom[0xFFFF0..0x100000].copy_from_slice(&vec_copy);

    if profile.variant == M90Variant::Bomblord {
        let perms: [[u8; 16]; 4] = [
            [0xC, 0x8, 0xD, 0xE, 0xF, 0xB, 0xA, 0x9, 0x6, 0x4, 0x7, 0x3, 0x1, 0x2, 0x0, 0x5],
            [0xC, 0xB, 0xD, 0xA, 0xE, 0x9, 0xF, 0x8, 0x0, 0x6, 0x1, 0x5, 0x3, 0x4, 0x2, 0x7],
            [0xD, 0x9, 0xC, 0x8, 0xE, 0xF, 0xA, 0xB, 0x4, 0x7, 0x3, 0x2, 0x5, 0x6, 0x1, 0x0],
            [0xE, 0xD, 0xF, 0x8, 0xB, 0xA, 0x9, 0xC, 0x6, 0x3, 0x7, 0x5, 0x0, 0x1, 0x4, 0x2],
        ];
        for i in (0..main_rom.len()).step_by(8) {
            for (k, perm) in perms.iter().enumerate() {
                let off = i + k * 2;
                let w = u16::from_le_bytes([main_rom[off], main_rom[off + 1]]);
                let d = bitswap16(w, *perm);
                let [lo, hi] = d.to_le_bytes();
                main_rom[off] = lo;
                main_rom[off + 1] = hi;
            }
        }
    }

    let user1_rom = rom_set.region("user1").map(<[u8]>::to_vec).unwrap_or_default();
    let sound_rom = rom_set.require_region("soundcpu")?.to_vec();
    let samples_rom = rom_set.region("m72").map(<[u8]>::to_vec).unwrap_or_default();

    let gfx_raw = rom_set.require_region("gfx1")?;
    let (tiles, num_tiles) = decode_8x8_planar4(gfx_raw);
    let (sprites, num_sprites) = decode_16x16_planar4_split(gfx_raw);

    let main_model = match profile.variant {
        M90Variant::Dynablsb | M90Variant::Bomblord => V30Model::V30,
        _ if profile.decrypt.is_some() => V30Model::V35S,
        _ => V30Model::V35,
    };

    let mut state = M90State {
        profile,
        main_rom,
        user1_rom,
        sound_rom,
        samples_rom,
        tiles,
        num_tiles,
        sprites,
        num_sprites,
        work_ram: vec![0; 0x4000],
        vram: vec![0; 0x10000],
        bootleg_spriteram: vec![0; 0x800],
        paletteram: [0; 512],
        palette_rgba: [[0, 0, 0, 0xFF]; 512],
        sound_ram: [0; 0x1000],
        video_control: [0; 8],
        quizf1_bank: 0,
        in_vblank: false,
        bootleg_irq_pending: false,
        sound_irq: RstNegBuffer::new(),
        soundlatch: SoundLatch8::new(),
        m72_audio: M72Audio::new(),
        ym2151: Ym2151::new(),
        dynablsb_irq_pending: false,
        p1_p2: 0xFFFF,
        system: 0x7F,
        dsw: profile.default_dsw,
        p3_p4: 0xFFFF,
        config: *config,
    };
    state.reset();

    Ok(Box::new(M90Driver {
        desc: rom_set.desc,
        main_cpu: V30::with_model(main_model),
        sound_cpu: crate::z80::power_on(),
        state,
        fb: vec![0; profile.width * profile.height * 4],
        pri_buf: vec![0; profile.width * profile.height],
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        ym_buf: Vec::with_capacity(2048 * 2),
        dac_buf: Vec::with_capacity(2048),
        main_cyc_frac: 0.0,
        sound_cyc_frac: 0.0,
        ym_sample_frac: 0.0,
        nmi_frac: 0.0,
        out_sample_frac: 0.0,
    }))
}

impl ArcadeDriver for M90Driver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        match self.state.profile.variant {
            M90Variant::Dynablsb | M90Variant::Bomblord => {
                "Irem M90 (bootleg): NEC V30 @ 8 MHz + Z80 + YM2151 + DAC".into()
            }
            _ => "Irem M90/M97/M99: NEC V35 @ 16 MHz + Z80 @ 3.58 MHz + YM2151 + DAC".into(),
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.update_inputs(input);
        self.ym_buf.clear();
        self.dac_buf.clear();

        let is_bootleg =
            matches!(self.state.profile.variant, M90Variant::Dynablsb | M90Variant::Bomblord);
        let speed_scale = f64::from(self.state.config.cpu_speed_percent.clamp(25, 400)) / 100.0;
        let main_hz = (if is_bootleg { V30_BOOTLEG_HZ } else { V35_CLOCK_HZ }) * speed_scale;

        // 60 Hz frames start at VBLANK, which has no length (`m90.cpp` `set_vblank_time(0)`): the
        // interrupt is an edge at the frame's start, none at power on, and the status bit (an
        // unconnected `IPT_CUSTOM`) reads 0. Each CPU runs on its own clock in 256 slices.
        let slices = 256usize;
        let slice_sec = 1.0 / (REFRESH_HZ * slices as f64);
        let (main_start, main_end) =
            crate::frame::bounds_rate(self.main_cpu.cycles(), main_hz as u64, 60, 1);
        let (sound_start, sound_end) =
            crate::frame::bounds_rate(self.sound_cpu.cycles(), SOUND_CLOCK_HZ as u64, 60, 1);
        let (main_span, sound_span) =
            (main_end as i64 - main_start, sound_end as i64 - sound_start);
        let ym_per = (SOUND_CLOCK_HZ / 64.0) * slice_sec;
        let nmi_hz = if self.state.profile.variant == M90Variant::Dynablsb {
            64.0 * 60.0
        } else {
            SAMPLE_NMI_HZ
        };
        let nmi_per = nmi_hz * slice_sec;

        self.state.in_vblank = false;
        for slice in 0..slices {
            if slice == 0 && main_start >= 0 {
                if is_bootleg {
                    self.state.bootleg_irq_pending = true;
                } else {
                    self.main_cpu.set_intp(0, true);
                    self.main_cpu.set_intp(0, false);
                }
            }

            self.nmi_frac += nmi_per;
            while self.nmi_frac >= 1.0 {
                self.nmi_frac -= 1.0;
                match self.state.profile.variant {
                    M90Variant::Standard | M90Variant::QuizF1 => {
                        self.sound_cpu.nmi();
                    }
                    M90Variant::M99 => {
                        let s = self.state.m72_audio.sample_r(&self.state.samples_rom);
                        if s != 0 {
                            self.state.m72_audio.sample_w(s);
                        }
                    }
                    M90Variant::Bomblord => {
                        let s = self.state.m72_audio.sample_r(&self.state.samples_rom);
                        if s != 0x80 {
                            self.state.m72_audio.sample_w(s);
                        }
                    }
                    M90Variant::Dynablsb => {
                        self.state.dynablsb_irq_pending = true;
                    }
                }
            }

            let next = slice as i64 + 1;
            let m_target = (main_start + main_span * next / slices as i64).max(0) as u64;
            let m_cyc = m_target.saturating_sub(self.main_cpu.cycles()) as u32;
            if m_cyc > 0 {
                let mut bus = M90MainBus(&mut self.state);
                run_v30(&mut self.main_cpu, &mut bus, m_cyc);
            }

            let target = (sound_start + sound_span * next / slices as i64).max(0) as u64;
            if target > self.sound_cpu.cycles() {
                let mut sbus = M90SoundBus(&mut self.state);
                self.sound_cpu.run(&mut sbus, target);
            }

            self.ym_sample_frac += ym_per;
            let ym_n = self.ym_sample_frac as u32;
            self.ym_sample_frac -= f64::from(ym_n);
            if ym_n > 0 {
                if render_audio {
                    for _ in 0..ym_n {
                        let (l, r) = self.state.ym2151.step_sample();
                        self.ym_buf.push(l);
                        self.ym_buf.push(r);
                        self.dac_buf.push(self.state.m72_audio.dac_i16());
                    }
                } else {
                    self.state.ym2151.step_timers_only(ym_n);
                }
                self.state.refresh_sound_irq();
            }
        }
        if render_video {
            self.state.render_frame(&mut self.fb, &mut self.pri_buf);
        }

        self.out_sample_frac += f64::from(DEFAULT_SAMPLE_RATE) / REFRESH_HZ;
        let out_frames = self.out_sample_frac as usize;
        self.out_sample_frac -= out_frames as f64;

        self.mixer.begin_frame(out_frames);
        if render_audio {
            self.mixer.mix_resampled_stereo(&self.ym_buf, 190);
            self.mixer.mix_resampled_mono(&self.dac_buf, 140);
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
        self.nmi_frac = 0.0;
        self.out_sample_frac = 0.0;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame {
            width: self.state.profile.width as u32,
            height: self.state.profile.height as u32,
            rgba: &self.fb,
        }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.state.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"IM90", 1, |io, _| {
            self.main_cpu.state(io);
            self.sound_cpu.state(io);
            self.state.work_ram.state(io);
            self.state.vram.state(io);
            self.state.bootleg_spriteram.state(io);
            self.state.paletteram.state(io);
            if io.loading() {
                for (i, &w) in self.state.paletteram.iter().enumerate() {
                    self.state.palette_rgba[i] = xbgr555_to_rgba(w);
                }
            }
            self.state.sound_ram.state(io);
            self.state.video_control.state(io);
            let mut qb = self.state.quizf1_bank as u8;
            qb.state(io);
            self.state.quizf1_bank = usize::from(qb);
            self.state.in_vblank.state(io);
            self.state.bootleg_irq_pending.state(io);
            self.state.sound_irq.state(io);
            self.state.soundlatch.state(io);
            self.state.m72_audio.state(io);
            self.state.ym2151.state(io);
            self.state.dynablsb_irq_pending.state(io);
            self.mixer.state(io);
            self.main_cyc_frac.state(io);
            self.sound_cyc_frac.state(io);
            self.ym_sample_frac.state(io);
            self.nmi_frac.state(io);
            self.out_sample_frac.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.state.work_ram)
    }
}

/// Returns all static ROM set descriptors for the M90 driver family.
#[must_use]
pub fn rom_sets() -> &'static [&'static RomSetDesc] {
    m90_roms::ROM_SETS
}
