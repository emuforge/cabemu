//! Seibu Kaihatsu / TAD Corporation *Cabal* arcade board driver.
//!
//! Hardware: Motorola 68000 (`10 MHz`) + Seibu Sound System (Z80 @ `3.579545 MHz`
//! with `SEI80BU` decryption + YM2151 + dual Seibu ADPCM MSM5205 @ `375 kHz / 48`),
//! 16x16 background tilemap, 8x8 2bpp text overlay, and 128 hardware sprites.
//!
//! Controls:
//! - Joystick sets (`cabal`, `cabala`, `cabalukj`): 8-way joystick + 3 buttons,
//!   also accepting Left Stick and Right Stick smoothly with deadzone.
//! - Trackball sets (`cabalus`, `cabalus2`, `cabaluk`, `uses_pointer: true`):
//!   dual NEC `uPD4701A` 12-bit incremental encoders driven seamlessly by
//!   Mouse/Pointer deltas, Left Stick, Right Stick, AND D-pad!
//!
//! Hardware architecture derived from audited MAME `mame0289`
//! (`src/mame/seibu/cabal.cpp` [BSD-3-Clause]).

use cab_rom::{
    LoadedRomSet, Orientation, RomEntry, RomFlags, RomRegionDesc, RomSetDesc, ScreenSpec,
};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_state::{StateIo, Stateful};

use super::common::{
    blit_tile, decode_gfx_layout, read_be_u16, state_u16_slice, write_be_u16, xbgr444_to_rgba,
};
use super::seibu_sound::{SeibuFm, SeibuSample, SeibuSound};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for *Cabal*.
pub const DRIVER_ID: &str = "seibu_cabal";

/// Driver factory entry for *Cabal* hardware.
pub const DRIVER_FACTORY: DriverFactory =
    DriverFactory { driver_id: DRIVER_ID, family_name: "Seibu / TAD Cabal", create: create_driver };

const SCREEN_W: u32 = 256;
const SCREEN_H: u32 = 224;
const TOTAL_SCANLINES: usize = 258;
const VIS_Y_START: usize = 16;
const REFRESH_HZ: f64 = 59.60;
const M68K_CLOCK_HZ: u32 = 10_000_000;
const Z80_CLOCK_HZ: u32 = 3_579_545;
const MSM_CLOCK_HZ: u32 = 12_000_000 / 32; // 375 kHz

/// NEC uPD4701A 2-axis 12-bit incremental encoder counter for Cabal Trackball sets.
#[derive(Clone, Debug, Default)]
struct Upd4701 {
    x: i32,
    y: i32,
    start_x: i32,
    start_y: i32,
    latch_x: u16,
    latch_y: u16,
}

impl Upd4701 {
    fn reset(&mut self) {
        *self = Self::default();
    }

    fn add_xy(&mut self, dx: i32, dy: i32) {
        self.x = self.x.wrapping_add(dx);
        self.y = self.y.wrapping_add(dy);
    }

    fn reset_xy_w(&mut self, data: u8) {
        if (data & 0x01) != 0 || data == 0 {
            self.start_x = self.x;
            self.start_y = self.y;
        }
    }

    fn read_xy(&mut self, offset: u8) -> u8 {
        self.latch_x = (self.x.wrapping_sub(self.start_x) & 0x0FFF) as u16;
        self.latch_y = (self.y.wrapping_sub(self.start_y) & 0x0FFF) as u16;
        let val = if (offset & 2) != 0 { self.latch_y } else { self.latch_x };
        if (offset & 1) != 0 { (val >> 8) as u8 } else { (val & 0xFF) as u8 }
    }
}

impl Stateful for Upd4701 {
    fn state(&mut self, io: &mut StateIo) {
        self.x.state(io);
        self.y.state(io);
        self.start_x.state(io);
        self.start_y.state(io);
        self.latch_x.state(io);
        self.latch_y.state(io);
    }
}

/// Complete *Cabal* arcade board driver (Joystick and Trackball variants).
pub struct CabalDriver {
    desc: &'static RomSetDesc,
    is_trackball: bool,
    cpu: M68kCpu,
    rom: Vec<u8>,
    work_ram: Vec<u8>,
    spriteram: [u16; 0x400],
    text_vram: [u16; 0x400],
    bg_vram: [u16; 0x100],
    extra_vram: [u16; 0x100],
    pal_ram: [u16; 0x400],
    palette: [[u8; 4]; 0x400],
    flip_screen: bool,
    chars: Vec<u8>,
    tiles: Vec<u8>,
    sprites: Vec<u8>,
    vbl_irq: bool,
    sound: SeibuSound,
    render_audio_cur: bool,
    sound_extra_cycles: u32,
    upd_p1: Upd4701,
    upd_p2: Upd4701,
    tb_frac_p1: [f32; 2],
    tb_frac_p2: [f32; 2],
    dsw: u16,
    in_inputs: u16,
    in_joy: u16,
    config: DriverConfig,
    fb: Framebuffer,
    mixer: AudioMixer,
    audio_out: Vec<i16>,
    audio_frac: f64,
}

impl CabalDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let is_trackball = rom_set.desc.uses_pointer;
        let mut rom = rom_set.region("maincpu").ok_or("missing maincpu region")?.to_vec();
        // cabala mirrors 0x20000..0x30000 into 0x30000..0x40000 (ROM_RELOAD)
        if rom_set.desc.shortname == "cabala" && rom.len() >= 0x40000 {
            let mirror = rom[0x20000..0x30000].to_vec();
            rom[0x30000..0x40000].copy_from_slice(&mirror);
        }

        let chars_raw = rom_set.region("chars").ok_or("missing chars region")?;
        let tiles_raw = rom_set.region("tiles").ok_or("missing tiles region")?;
        let spr_raw = rom_set.region("sprites").ok_or("missing sprites region")?;

        let chars = decode_gfx_layout(
            chars_raw,
            8,
            8,
            chars_raw.len() / 16,
            &[0, 4],
            &[3, 2, 1, 0, 11, 10, 9, 8],
            &[0, 16, 32, 48, 64, 80, 96, 112],
            128,
        );

        let tiles = decode_gfx_layout(
            tiles_raw,
            16,
            16,
            tiles_raw.len() / 128,
            &[8, 12, 0, 4],
            &[3, 2, 1, 0, 19, 18, 17, 16, 515, 514, 513, 512, 531, 530, 529, 528],
            &[0, 32, 64, 96, 128, 160, 192, 224, 256, 288, 320, 352, 384, 416, 448, 480],
            1024,
        );

        let sprites = decode_gfx_layout(
            spr_raw,
            16,
            16,
            spr_raw.len() / 128,
            &[8, 12, 0, 4],
            &[3, 2, 1, 0, 19, 18, 17, 16, 35, 34, 33, 32, 51, 50, 49, 48],
            &[
                30 * 32,
                28 * 32,
                26 * 32,
                24 * 32,
                22 * 32,
                20 * 32,
                18 * 32,
                16 * 32,
                14 * 32,
                12 * 32,
                10 * 32,
                8 * 32,
                6 * 32,
                4 * 32,
                2 * 32,
                0,
            ],
            1024,
        );

        let audio_rom = rom_set.region("audiocpu").ok_or("missing audiocpu region")?.to_vec();
        let adpcm1 = rom_set.region("adpcm1").unwrap_or(&[]).to_vec();
        let adpcm2 = rom_set.region("adpcm2").unwrap_or(&[]).to_vec();

        // SeibuSound: Z80 + SEI80BU + YM2151 + Dual Seibu ADPCM (MSM5205 /48, decrypted)
        // Note: cabalj sets bits 2..7 of COIN port high (active-low unused), bits 0..1 active-high
        let sound = SeibuSound::new(
            Z80_CLOCK_HZ,
            audio_rom,
            true,
            false,
            SeibuFm::ym2151(Z80_CLOCK_HZ),
            SeibuSample::dual_adpcm(adpcm1, adpcm2, MSM_CLOCK_HZ, 2, true),
        );

        let mut drv = Self {
            desc: rom_set.desc,
            is_trackball,
            cpu: M68kCpu::new(),
            rom,
            work_ram: vec![0; 0x10000],
            spriteram: [0; 0x400],
            text_vram: [0; 0x400],
            bg_vram: [0; 0x100],
            extra_vram: [0; 0x100],
            pal_ram: [0; 0x400],
            palette: [[0, 0, 0, 0xFF]; 0x400],
            flip_screen: false,
            chars,
            tiles,
            sprites,
            vbl_irq: false,
            sound,
            render_audio_cur: false,
            sound_extra_cycles: 0,
            upd_p1: Upd4701::default(),
            upd_p2: Upd4701::default(),
            tb_frac_p1: [0.0; 2],
            tb_frac_p2: [0.0; 2],
            dsw: 0xEFFF, // Normal difficulty (0x2000), 1C/1C, 3 lives, demo sounds on
            in_inputs: 0xFFFF,
            in_joy: 0xFFFF,
            config: *config,
            fb: Framebuffer::new(SCREEN_W, SCREEN_H),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_out: Vec::new(),
            audio_frac: 0.0,
        };
        drv.apply_config(config);
        drv.reset();
        Ok(drv)
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let sens = (f32::from(self.config.analog_sensitivity_pct.clamp(25, 300))) / 100.0;

        let mut inp = 0xFFFFu16;
        let p1_fire = p1.has(ArcadePad::BTN1) || (self.is_trackball && input.pointer.left);
        let p1_grenade = p1.has(ArcadePad::BTN2) || (self.is_trackball && input.pointer.right);
        if p1_fire {
            inp &= !0x0001;
        }
        if p1_grenade {
            inp &= !0x0002;
        }
        if p2.has(ArcadePad::BTN1) {
            inp &= !0x0004;
        }
        if p2.has(ArcadePad::BTN2) {
            inp &= !0x0008;
        }
        if self.is_trackball {
            if p1.has(ArcadePad::SERVICE) || input.service_active {
                inp &= !0x1000;
            }
        } else {
            // Joystick version maps P2 BTN3 to bit 12 and P1 BTN3 (Roll) to bit 13
            if p2.has(ArcadePad::BTN3) {
                inp &= !0x1000;
            }
            if p1.has(ArcadePad::BTN3) {
                inp &= !0x2000;
            }
        }
        if p2.has(ArcadePad::START) {
            inp &= !0x4000;
        }
        if p1.has(ArcadePad::START) {
            inp &= !0x8000;
        }
        self.in_inputs = inp;

        if self.is_trackball {
            // Smooth multi-source trackball aiming: Pointer/Mouse + Left Stick + Right Stick + D-pad
            let (dx1, dy1) = compute_trackball_delta(
                p1,
                input.axes[0],
                Some((input.pointer.dx, input.pointer.dy)),
                sens,
                &mut self.tb_frac_p1,
            );
            // P1 Y trackball is PORT_REVERSE in MAME cabalt
            self.upd_p1.add_xy(dx1, -dy1);

            let (dx2, dy2) =
                compute_trackball_delta(p2, input.axes[1], None, sens, &mut self.tb_frac_p2);
            self.upd_p2.add_xy(dx2, dy2);
        } else {
            // Joystick sets: support D-pad + Left Stick + Right Stick smoothly
            let mut joy = 0xFFFFu16;
            const DEADZONE: i16 = 8_000;
            let p1_ax_x = if input.axes[0][0].abs() >= input.axes[0][2].abs() {
                input.axes[0][0]
            } else {
                input.axes[0][2]
            };
            let p1_ax_y = if input.axes[0][1].abs() >= input.axes[0][3].abs() {
                input.axes[0][1]
            } else {
                input.axes[0][3]
            };
            if p1.has(ArcadePad::UP) || p1_ax_y > DEADZONE {
                joy &= !0x0100;
            }
            if p1.has(ArcadePad::DOWN) || p1_ax_y < -DEADZONE {
                joy &= !0x0200;
            }
            if p1.has(ArcadePad::LEFT) || p1_ax_x < -DEADZONE {
                joy &= !0x0400;
            }
            if p1.has(ArcadePad::RIGHT) || p1_ax_x > DEADZONE {
                joy &= !0x0800;
            }

            let p2_ax_x = if input.axes[1][0].abs() >= input.axes[1][2].abs() {
                input.axes[1][0]
            } else {
                input.axes[1][2]
            };
            let p2_ax_y = if input.axes[1][1].abs() >= input.axes[1][3].abs() {
                input.axes[1][1]
            } else {
                input.axes[1][3]
            };
            if p2.has(ArcadePad::UP) || p2_ax_y > DEADZONE {
                joy &= !0x1000;
            }
            if p2.has(ArcadePad::DOWN) || p2_ax_y < -DEADZONE {
                joy &= !0x2000;
            }
            if p2.has(ArcadePad::LEFT) || p2_ax_x < -DEADZONE {
                joy &= !0x4000;
            }
            if p2.has(ArcadePad::RIGHT) || p2_ax_x > DEADZONE {
                joy &= !0x8000;
            }
            self.in_joy = joy;
        }

        self.sound.set_coins(p1.has(ArcadePad::COIN), p2.has(ArcadePad::COIN));
    }

    fn render_frame(&mut self) {
        self.fb.clear([0, 0, 0, 0xFF]);

        // Background layer: 16x16 map of 16x16 tiles, opaque, palette base 32*16 = 512
        for ty in 0..16usize {
            for tx in 0..16usize {
                let word = self.bg_vram[ty * 16 + tx];
                let tile = usize::from(word & 0xFFF);
                let color = usize::from((word >> 12) & 0xF);
                let (sx, sy) = if self.flip_screen {
                    (240 - (tx as i32) * 16, 240 - (ty as i32) * 16 - VIS_Y_START as i32)
                } else {
                    ((tx as i32) * 16, (ty as i32) * 16 - VIS_Y_START as i32)
                };
                blit_tile(
                    &mut self.fb,
                    &self.tiles,
                    16,
                    16,
                    tile,
                    sx,
                    sy,
                    self.flip_screen,
                    self.flip_screen,
                    32 * 16 + color * 16,
                    &self.palette,
                    u8::MAX,
                );
            }
        }

        // Sprites: reverse order, 128 sprites (0x400 u16s -> 0x200..0? Wait: 0x43800..0x43FFF is 0x800 bytes = 0x400 u16s = 256 sprites)
        for offs in (0..self.spriteram.len()).step_by(4).rev() {
            let data0 = self.spriteram[offs];
            if (data0 & 0x0100) == 0 {
                continue;
            }
            let data1 = self.spriteram[offs + 1];
            let data2 = self.spriteram[offs + 2];
            let tile = usize::from(data1 & 0xFFF);
            let color = usize::from((data2 & 0x7800) >> 11);
            let mut sy = i32::from(data0 & 0xFF);
            let mut sx = i32::from(data2 & 0x1FF);
            let mut flipx = (data2 & 0x0400) != 0;
            let mut flipy = false;

            if sx > 256 {
                sx -= 512;
            }
            if self.flip_screen {
                sx = 240 - sx;
                sy = 240 - sy;
                flipx = !flipx;
                flipy = !flipy;
            }
            blit_tile(
                &mut self.fb,
                &self.sprites,
                16,
                16,
                tile,
                sx,
                sy - VIS_Y_START as i32,
                flipx,
                flipy,
                16 * 16 + color * 16,
                &self.palette,
                15,
            );
        }

        // Text layer: 32x32 of 8x8 2bpp tiles, palette base 0, color = word >> 10, trans pen 3
        for ty in 0..32usize {
            for tx in 0..32usize {
                let word = self.text_vram[ty * 32 + tx];
                let tile = usize::from(word & 0x3FF);
                let color = usize::from(word >> 10);
                let (sx, sy) = if self.flip_screen {
                    (248 - (tx as i32) * 8, 248 - (ty as i32) * 8 - VIS_Y_START as i32)
                } else {
                    ((tx as i32) * 8, (ty as i32) * 8 - VIS_Y_START as i32)
                };
                blit_tile(
                    &mut self.fb,
                    &self.chars,
                    8,
                    8,
                    tile,
                    sx,
                    sy,
                    self.flip_screen,
                    self.flip_screen,
                    color * 4,
                    &self.palette,
                    3,
                );
            }
        }
    }

    fn rebuild_palette(&mut self) {
        for (dst, &raw) in self.palette.iter_mut().zip(self.pal_ram.iter()) {
            *dst = xbgr444_to_rgba(raw);
        }
    }
}

/// Computes integer trackball encoder ticks from mouse/pointer, dual analog sticks, and D-pad.
fn compute_trackball_delta(
    pad: ArcadePad,
    axes: [i16; 4],
    pointer_delta: Option<(f32, f32)>,
    sensitivity: f32,
    frac: &mut [f32; 2],
) -> (i32, i32) {
    let mut fx = frac[0];
    let mut fy = frac[1];

    if let Some((pdx, pdy)) = pointer_delta {
        fx += pdx * 2.5 * sensitivity;
        fy += pdy * 2.5 * sensitivity;
    }

    // Left stick or Right stick (whichever has larger magnitude)
    const STICK_DEADZONE: f32 = 4096.0;
    let lx = f32::from(axes[0]);
    let ly = f32::from(axes[1]);
    let rx = f32::from(axes[2]);
    let ry = f32::from(axes[3]);
    let (ax, ay) = if (lx * lx + ly * ly) >= (rx * rx + ry * ry) { (lx, ly) } else { (rx, ry) };
    if ax.abs() > STICK_DEADZONE {
        let norm = (ax.abs() - STICK_DEADZONE) / (32767.0 - STICK_DEADZONE);
        fx += ax.signum() * norm * 16.0 * sensitivity;
    }
    if ay.abs() > STICK_DEADZONE {
        // FrameInput axes have +Y = up; screen/trackball +Y = down
        let norm = (ay.abs() - STICK_DEADZONE) / (32767.0 - STICK_DEADZONE);
        fy -= ay.signum() * norm * 16.0 * sensitivity;
    }

    // D-pad fallback (smooth responsive speed)
    let dpad_speed = 12.0 * sensitivity;
    if pad.has(ArcadePad::LEFT) {
        fx -= dpad_speed;
    }
    if pad.has(ArcadePad::RIGHT) {
        fx += dpad_speed;
    }
    if pad.has(ArcadePad::UP) {
        fy -= dpad_speed;
    }
    if pad.has(ArcadePad::DOWN) {
        fy += dpad_speed;
    }

    let dx = fx.trunc() as i32;
    let dy = fy.trunc() as i32;
    frac[0] = fx - dx as f32;
    frac[1] = fy - dy as f32;
    (dx, dy)
}

impl M68kBus for CabalDriver {
    fn read_byte(&mut self, addr: u32, at: u64) -> u8 {
        let a = addr & 0x00FF_FFFF;
        match a {
            0x000000..=0x03FFFF => self.rom.get(a as usize).copied().unwrap_or(0xFF),
            0x040000..=0x0437FF | 0x044000..=0x04FFFF => self.work_ram[(a - 0x040000) as usize],
            0x043800..=0x043FFF => {
                let w = self.spriteram[((a - 0x043800) >> 1) as usize];
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0x060000..=0x0607FF => {
                let w = self.text_vram[((a - 0x060000) >> 1) as usize];
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0x080000..=0x0801FF => {
                let w = self.bg_vram[((a - 0x080000) >> 1) as usize];
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0x080200..=0x0803FF => {
                let w = self.extra_vram[((a - 0x080200) >> 1) as usize];
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0x0A0008..=0x0A000F if self.is_trackball => {
                let off = ((a - 0x0A0008) >> 1) as u8;
                if (a & 1) == 1 { self.upd_p1.read_xy(off) } else { self.upd_p2.read_xy(off) }
            }
            0x0A0000..=0x0A0011 => {
                let w = self.read_word(a & !1, at);
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0x0E0000..=0x0E07FF => {
                let w = self.pal_ram[((a - 0x0E0000) >> 1) as usize];
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0x0E8000..=0x0E800F if (a & 1) == 1 => self.sound.main_r(((a >> 1) & 7) as u8),
            _ => 0xFF,
        }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        let a = addr & 0x00FF_FFFE;
        match a {
            0x000000..=0x03FFFE => read_be_u16(&self.rom, a as usize),
            0x040000..=0x0437FE | 0x044000..=0x04FFFE => {
                read_be_u16(&self.work_ram, (a - 0x040000) as usize)
            }
            0x043800..=0x043FFE => self.spriteram[((a - 0x043800) >> 1) as usize],
            0x060000..=0x0607FE => self.text_vram[((a - 0x060000) >> 1) as usize],
            0x080000..=0x0801FE => self.bg_vram[((a - 0x080000) >> 1) as usize],
            0x080200..=0x0803FE => self.extra_vram[((a - 0x080200) >> 1) as usize],
            0x0A0000 => self.dsw,
            0x0A0008..=0x0A000E if self.is_trackball => {
                let off = ((a - 0x0A0008) >> 1) as u8;
                let hi = u16::from(self.upd_p2.read_xy(off));
                let lo = u16::from(self.upd_p1.read_xy(off));
                (hi << 8) | lo
            }
            0x0A0008 => self.in_joy,
            0x0A0010 => self.in_inputs,
            0x0E0000..=0x0E07FE => self.pal_ram[((a - 0x0E0000) >> 1) as usize],
            0x0E8000..=0x0E800E => 0xFF00 | u16::from(self.sound.main_r(((a >> 1) & 7) as u8)),
            _ => 0xFFFF,
        }
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let a = addr & 0x00FF_FFFF;
        match a {
            0x040000..=0x0437FF | 0x044000..=0x04FFFF => {
                self.work_ram[(a - 0x040000) as usize] = val;
            }
            0x043800..=0x043FFF => {
                let idx = ((a - 0x043800) >> 1) as usize;
                if (a & 1) == 0 {
                    self.spriteram[idx] = (self.spriteram[idx] & 0x00FF) | (u16::from(val) << 8);
                } else {
                    self.spriteram[idx] = (self.spriteram[idx] & 0xFF00) | u16::from(val);
                }
            }
            0x060000..=0x0607FF => {
                let idx = ((a - 0x060000) >> 1) as usize;
                if (a & 1) == 0 {
                    self.text_vram[idx] = (self.text_vram[idx] & 0x00FF) | (u16::from(val) << 8);
                } else {
                    self.text_vram[idx] = (self.text_vram[idx] & 0xFF00) | u16::from(val);
                }
            }
            0x080000..=0x0801FF => {
                let idx = ((a - 0x080000) >> 1) as usize;
                if (a & 1) == 0 {
                    self.bg_vram[idx] = (self.bg_vram[idx] & 0x00FF) | (u16::from(val) << 8);
                } else {
                    self.bg_vram[idx] = (self.bg_vram[idx] & 0xFF00) | u16::from(val);
                }
            }
            0x080200..=0x0803FF => {
                let idx = ((a - 0x080200) >> 1) as usize;
                if (a & 1) == 0 {
                    self.extra_vram[idx] = (self.extra_vram[idx] & 0x00FF) | (u16::from(val) << 8);
                } else {
                    self.extra_vram[idx] = (self.extra_vram[idx] & 0xFF00) | u16::from(val);
                }
            }
            0x0C0000 if self.is_trackball => self.upd_p2.reset_xy_w(val),
            0x0C0001 if self.is_trackball => self.upd_p1.reset_xy_w(val),
            0x0C0081 => self.flip_screen = (val & 0x20) != 0,
            0x0E0000..=0x0E07FF => {
                let idx = ((a - 0x0E0000) >> 1) as usize;
                if (a & 1) == 0 {
                    self.pal_ram[idx] = (self.pal_ram[idx] & 0x00FF) | (u16::from(val) << 8);
                } else {
                    self.pal_ram[idx] = (self.pal_ram[idx] & 0xFF00) | u16::from(val);
                }
                self.palette[idx] = xbgr444_to_rgba(self.pal_ram[idx]);
            }
            0x0E8000..=0x0E800F if (a & 1) == 1 => {
                let off = ((a >> 1) & 7) as u8;
                self.sound.main_w(off, val);
                if off == 4 {
                    // Let the sound Z80 immediately service RST18 (prevents stuck coins)
                    self.sound.step_cycles(180, self.render_audio_cur);
                    self.sound_extra_cycles = self.sound_extra_cycles.saturating_add(180);
                }
            }
            _ => {}
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        let a = addr & 0x00FF_FFFE;
        match a {
            0x040000..=0x0437FE | 0x044000..=0x04FFFE => {
                write_be_u16(&mut self.work_ram, (a - 0x040000) as usize, val);
            }
            0x043800..=0x043FFE => self.spriteram[((a - 0x043800) >> 1) as usize] = val,
            0x060000..=0x0607FE => self.text_vram[((a - 0x060000) >> 1) as usize] = val,
            0x080000..=0x0801FE => self.bg_vram[((a - 0x080000) >> 1) as usize] = val,
            0x080200..=0x0803FE => self.extra_vram[((a - 0x080200) >> 1) as usize] = val,
            0x0C0000 if self.is_trackball => {
                self.upd_p2.reset_xy_w((val >> 8) as u8);
                self.upd_p1.reset_xy_w(val as u8);
            }
            0x0C0080 => self.flip_screen = (val & 0x0020) != 0,
            0x0E0000..=0x0E07FE => {
                let idx = ((a - 0x0E0000) >> 1) as usize;
                self.pal_ram[idx] = val;
                self.palette[idx] = xbgr444_to_rgba(val);
            }
            0x0E8000..=0x0E800E => {
                let off = ((a >> 1) & 7) as u8;
                self.sound.main_w(off, val as u8);
                if off == 4 {
                    self.sound.step_cycles(180, self.render_audio_cur);
                    self.sound_extra_cycles = self.sound_extra_cycles.saturating_add(180);
                }
            }
            _ => {}
        }
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if self.vbl_irq { 1 } else { 0 }
    }

    fn acknowledge_interrupt(&mut self, _level: u8, _at: u64) -> Option<u8> {
        self.vbl_irq = false;
        None
    }
}

impl ArcadeDriver for CabalDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        let ctrl = if self.is_trackball { "Trackball (uPD4701A)" } else { "8-Way Joystick" };
        format!("M68000 @ 10 MHz | Z80 (SEI80BU) + YM2151 + 2x MSM5205 | {ctrl} | 256x224")
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        self.render_audio_cur = render_audio;
        self.sound_extra_cycles = 0;
        self.sound.begin_frame();

        let speed_pct = self.config.cpu_speed_percent.clamp(50, 200);
        // Frames start at VBLANK (`cabal.cpp`) with the held vblank IRQ, none at power on; the
        // 68000 runs on the frame grid.
        let (m68k_start, m68k_end) = crate::frame::bounds_rate(
            self.cpu.cycles(),
            u64::from(M68K_CLOCK_HZ) * u64::from(speed_pct) / 100,
            5960,
            100,
        );
        let m68k_span = m68k_end as i64 - m68k_start;
        if m68k_start >= 0 {
            self.vbl_irq = true;
            self.cpu.invalidate_irq_cache();
        }
        let z80_per_frame = (f64::from(Z80_CLOCK_HZ) / REFRESH_HZ) as u64;

        let mut z80_done = 0u64;

        for line in 0..TOTAL_SCANLINES {
            let until =
                (m68k_start + m68k_span * (line as i64 + 1) / TOTAL_SCANLINES as i64) as u64;
            let mut cpu = std::mem::take(&mut self.cpu);
            cpu.run(self, until);
            self.cpu = cpu;

            let z80_target = (z80_per_frame * (line as u64 + 1)) / (TOTAL_SCANLINES as u64);
            let z80_step = z80_target.saturating_sub(z80_done) as u32;
            z80_done = z80_target;

            let actual_step = if self.sound_extra_cycles >= z80_step {
                self.sound_extra_cycles -= z80_step;
                0
            } else {
                let rem = z80_step - self.sound_extra_cycles;
                self.sound_extra_cycles = 0;
                rem
            };
            if actual_step > 0 {
                self.sound.step_cycles(actual_step, render_audio);
            }
        }

        if render_video {
            self.render_frame();
        }

        self.audio_frac += f64::from(DEFAULT_SAMPLE_RATE) / REFRESH_HZ;
        let out_frames = self.audio_frac as usize;
        self.audio_frac -= out_frames as f64;

        self.audio_out.clear();
        if render_audio && out_frames > 0 {
            self.mixer.begin_frame(out_frames);
            self.sound.mix_into(&mut self.mixer, 0.80, 0.40);
            self.audio_out.extend_from_slice(self.mixer.finish_frame(false));
        }
    }

    fn reset(&mut self) {
        self.work_ram.fill(0);
        self.spriteram.fill(0);
        self.text_vram.fill(0);
        self.bg_vram.fill(0);
        self.extra_vram.fill(0);
        self.pal_ram.fill(0);
        self.palette.fill([0, 0, 0, 0xFF]);
        self.flip_screen = false;
        self.vbl_irq = false;
        self.upd_p1.reset();
        self.upd_p2.reset();
        self.tb_frac_p1 = [0.0; 2];
        self.tb_frac_p2 = [0.0; 2];
        self.sound_extra_cycles = 0;
        let mut cpu = std::mem::take(&mut self.cpu);
        cpu.reset(self);
        self.cpu = cpu;
        self.sound.reset();
        self.mixer.reset();
        self.audio_out.clear();
        self.audio_frac = 0.0;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        &self.audio_out
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
        let mut dsw: u16 = 0xEFFF;
        if config.free_play {
            dsw &= !0x000F;
        }
        match config.difficulty {
            Difficulty::Default => {}
            Difficulty::Easiest | Difficulty::Easy => dsw = (dsw & !0x3000) | 0x3000,
            Difficulty::Normal => dsw = (dsw & !0x3000) | 0x2000,
            Difficulty::Hard => dsw = (dsw & !0x3000) | 0x1000,
            Difficulty::Hardest => dsw &= !0x3000,
        }
        self.dsw = dsw;
    }

    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.work_ram.state(io);
        state_u16_slice(&mut self.spriteram, io);
        state_u16_slice(&mut self.text_vram, io);
        state_u16_slice(&mut self.bg_vram, io);
        state_u16_slice(&mut self.extra_vram, io);
        state_u16_slice(&mut self.pal_ram, io);
        self.flip_screen.state(io);
        self.vbl_irq.state(io);
        self.sound.state(io);
        self.upd_p1.state(io);
        self.upd_p2.state(io);
        self.tb_frac_p1.state(io);
        self.tb_frac_p2.state(io);
        self.mixer.state(io);
        self.audio_frac.state(io);
        if io.loading() {
            self.rebuild_palette();
        }
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram)
    }
}

fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(CabalDriver::new(rom_set, config)?))
}

// ---------------------------------------------------------------------------
// ROM manifests (from MAME mame0289 src/mame/seibu/cabal.cpp)
// ---------------------------------------------------------------------------

const CABAL_SCREEN: ScreenSpec = ScreenSpec {
    width: SCREEN_W,
    height: SCREEN_H,
    refresh_hz: REFRESH_HZ,
    orientation: Orientation::Horizontal,
};

const CABAL_AUDIO_REGION: RomRegionDesc = RomRegionDesc {
    name: "audiocpu",
    total_size: 0x10000,
    fill_byte: 0xFF,
    entries: &[
        RomEntry {
            name: "4-3n",
            size: 0x2000,
            crc32: 0x4038_EFF2,
            offset: 0x0000,
            flags: RomFlags::NONE,
        },
        RomEntry {
            name: "3-3p",
            size: 0x8000,
            crc32: 0xD9DE_FCBF,
            offset: 0x8000,
            flags: RomFlags::NONE,
        },
    ],
};

const CABAL_CHARS_REGION: RomRegionDesc = RomRegionDesc {
    name: "chars",
    total_size: 0x4000,
    fill_byte: 0x00,
    entries: &[RomEntry {
        name: "5-6s",
        size: 0x4000,
        crc32: 0x6A76_955A,
        offset: 0x0000,
        flags: RomFlags::NONE,
    }],
};

const CABAL_TILES_SPLIT_REGION: RomRegionDesc = RomRegionDesc {
    name: "tiles",
    total_size: 0x80000,
    fill_byte: 0x00,
    entries: &[
        RomEntry {
            name: "bg_rom1.bin",
            size: 0x10000,
            crc32: 0x1023_319B,
            offset: 0x00000,
            flags: RomFlags::SKIP_1,
        },
        RomEntry {
            name: "bg_rom2.bin",
            size: 0x10000,
            crc32: 0x3B6D_2B09,
            offset: 0x00001,
            flags: RomFlags::SKIP_1,
        },
        RomEntry {
            name: "bg_rom3.bin",
            size: 0x10000,
            crc32: 0x420B_0801,
            offset: 0x20000,
            flags: RomFlags::SKIP_1,
        },
        RomEntry {
            name: "bg_rom4.bin",
            size: 0x10000,
            crc32: 0x77BC_7A60,
            offset: 0x20001,
            flags: RomFlags::SKIP_1,
        },
        RomEntry {
            name: "bg_rom5.bin",
            size: 0x10000,
            crc32: 0x543F_CB37,
            offset: 0x40000,
            flags: RomFlags::SKIP_1,
        },
        RomEntry {
            name: "bg_rom6.bin",
            size: 0x10000,
            crc32: 0x0BC5_0075,
            offset: 0x40001,
            flags: RomFlags::SKIP_1,
        },
        RomEntry {
            name: "bg_rom7.bin",
            size: 0x10000,
            crc32: 0xD28D_921E,
            offset: 0x60000,
            flags: RomFlags::SKIP_1,
        },
        RomEntry {
            name: "bg_rom8.bin",
            size: 0x10000,
            crc32: 0x67E4_FE47,
            offset: 0x60001,
            flags: RomFlags::SKIP_1,
        },
    ],
};

const CABAL_SPR_SPLIT_REGION: RomRegionDesc = RomRegionDesc {
    name: "sprites",
    total_size: 0x80000,
    fill_byte: 0x00,
    entries: &[
        RomEntry {
            name: "sp_rom1.bin",
            size: 0x10000,
            crc32: 0x34D3_CAC8,
            offset: 0x00000,
            flags: RomFlags::SKIP_1,
        },
        RomEntry {
            name: "sp_rom2.bin",
            size: 0x10000,
            crc32: 0x4E49_C28E,
            offset: 0x00001,
            flags: RomFlags::SKIP_1,
        },
        RomEntry {
            name: "sp_rom3.bin",
            size: 0x10000,
            crc32: 0x7065_E840,
            offset: 0x20000,
            flags: RomFlags::SKIP_1,
        },
        RomEntry {
            name: "sp_rom4.bin",
            size: 0x10000,
            crc32: 0x6A0E_739D,
            offset: 0x20001,
            flags: RomFlags::SKIP_1,
        },
        RomEntry {
            name: "sp_rom5.bin",
            size: 0x10000,
            crc32: 0x0E1E_C30E,
            offset: 0x40000,
            flags: RomFlags::SKIP_1,
        },
        RomEntry {
            name: "sp_rom6.bin",
            size: 0x10000,
            crc32: 0x581A_50C1,
            offset: 0x40001,
            flags: RomFlags::SKIP_1,
        },
        RomEntry {
            name: "sp_rom7.bin",
            size: 0x10000,
            crc32: 0x55C4_4764,
            offset: 0x60000,
            flags: RomFlags::SKIP_1,
        },
        RomEntry {
            name: "sp_rom8.bin",
            size: 0x10000,
            crc32: 0x7027_35C9,
            offset: 0x60001,
            flags: RomFlags::SKIP_1,
        },
    ],
};

const CABAL_TILES_MASK_REGION: RomRegionDesc = RomRegionDesc {
    name: "tiles",
    total_size: 0x80000,
    fill_byte: 0x00,
    entries: &[RomEntry {
        name: "tad-2.7s",
        size: 0x80000,
        crc32: 0x13CA_7AE1,
        offset: 0x00000,
        flags: RomFlags::NONE,
    }],
};

const CABAL_SPR_MASK_REGION: RomRegionDesc = RomRegionDesc {
    name: "sprites",
    total_size: 0x80000,
    fill_byte: 0x00,
    entries: &[RomEntry {
        name: "tad-1.5e",
        size: 0x80000,
        crc32: 0x8324_A7FE,
        offset: 0x00000,
        flags: RomFlags::NONE,
    }],
};

const CABAL_ADPCM1_REGION: RomRegionDesc = RomRegionDesc {
    name: "adpcm1",
    total_size: 0x10000,
    fill_byte: 0x00,
    entries: &[RomEntry {
        name: "2-1s",
        size: 0x10000,
        crc32: 0x8504_06B4,
        offset: 0x00000,
        flags: RomFlags::NONE,
    }],
};

const CABAL_ADPCM2_REGION: RomRegionDesc = RomRegionDesc {
    name: "adpcm2",
    total_size: 0x10000,
    fill_byte: 0x00,
    entries: &[RomEntry {
        name: "1-1u",
        size: 0x10000,
        crc32: 0x8B3E_0789,
        offset: 0x00000,
        flags: RomFlags::NONE,
    }],
};

static CABAL_REGIONS: [RomRegionDesc; 7] = [
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x50000,
        fill_byte: 0xFF,
        entries: &[
            RomEntry {
                name: "13.7h",
                size: 0x10000,
                crc32: 0x00AB_BE0C,
                offset: 0x00000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "11.6h",
                size: 0x10000,
                crc32: 0x4473_6281,
                offset: 0x00001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "12.7j",
                size: 0x10000,
                crc32: 0xD763_A47C,
                offset: 0x20000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "10.6j",
                size: 0x10000,
                crc32: 0x96D5_E8AF,
                offset: 0x20001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    CABAL_AUDIO_REGION,
    CABAL_CHARS_REGION,
    CABAL_TILES_SPLIT_REGION,
    CABAL_SPR_SPLIT_REGION,
    CABAL_ADPCM1_REGION,
    CABAL_ADPCM2_REGION,
];

static CABALA_REGIONS: [RomRegionDesc; 7] = [
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x50000,
        fill_byte: 0xFF,
        entries: &[
            RomEntry {
                name: "epr-a-9.7h",
                size: 0x10000,
                crc32: 0x00AB_BE0C,
                offset: 0x00000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "epr-a-7.6h",
                size: 0x10000,
                crc32: 0xC896_08DB,
                offset: 0x00001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "epr-a-8.7k",
                size: 0x08000,
                crc32: 0xFE84_788A,
                offset: 0x20000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "epr-a-6.6k",
                size: 0x08000,
                crc32: 0x81EB_1355,
                offset: 0x20001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    RomRegionDesc {
        name: "audiocpu",
        total_size: 0x10000,
        fill_byte: 0xFF,
        entries: &[
            RomEntry {
                name: "epr-a-4.3n",
                size: 0x2000,
                crc32: 0x4038_EFF2,
                offset: 0x0000,
                flags: RomFlags::NONE,
            },
            RomEntry {
                name: "epr-a-3.3p",
                size: 0x4000,
                crc32: 0xC009_7C55,
                offset: 0x8000,
                flags: RomFlags::NONE,
            },
        ],
    },
    RomRegionDesc {
        name: "chars",
        total_size: 0x8000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "epr-a-5.6s",
            size: 0x8000,
            crc32: 0x1890_33FD,
            offset: 0x0000,
            flags: RomFlags::NONE,
        }],
    },
    CABAL_TILES_MASK_REGION,
    CABAL_SPR_MASK_REGION,
    CABAL_ADPCM1_REGION,
    CABAL_ADPCM2_REGION,
];

static CABALUKJ_REGIONS: [RomRegionDesc; 7] = [
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x50000,
        fill_byte: 0xFF,
        entries: &[
            RomEntry {
                name: "13.7h",
                size: 0x10000,
                crc32: 0x00AB_BE0C,
                offset: 0x00000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "14.6h",
                size: 0x10000,
                crc32: 0x5B04_B101,
                offset: 0x00001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "12.7j",
                size: 0x10000,
                crc32: 0xD763_A47C,
                offset: 0x20000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "10.6j",
                size: 0x10000,
                crc32: 0x96D5_E8AF,
                offset: 0x20001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    CABAL_AUDIO_REGION,
    CABAL_CHARS_REGION,
    CABAL_TILES_SPLIT_REGION,
    CABAL_SPR_SPLIT_REGION,
    CABAL_ADPCM1_REGION,
    CABAL_ADPCM2_REGION,
];

static CABALUS_REGIONS: [RomRegionDesc; 7] = [
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x50000,
        fill_byte: 0xFF,
        entries: &[
            RomEntry {
                name: "h7_512.bin",
                size: 0x10000,
                crc32: 0x8FE1_6FB4,
                offset: 0x00000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "h6_512.bin",
                size: 0x10000,
                crc32: 0x6968_101C,
                offset: 0x00001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "k7_512.bin",
                size: 0x10000,
                crc32: 0x5620_31A2,
                offset: 0x20000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "k6_512.bin",
                size: 0x10000,
                crc32: 0x4FDA_2856,
                offset: 0x20001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    CABAL_AUDIO_REGION,
    RomRegionDesc {
        name: "chars",
        total_size: 0x4000,
        fill_byte: 0x00,
        entries: &[RomEntry {
            name: "t6_128.bin",
            size: 0x4000,
            crc32: 0x1CCE_E214,
            offset: 0x0000,
            flags: RomFlags::NONE,
        }],
    },
    CABAL_TILES_MASK_REGION,
    CABAL_SPR_MASK_REGION,
    CABAL_ADPCM1_REGION,
    CABAL_ADPCM2_REGION,
];

static CABALUS2_REGIONS: [RomRegionDesc; 7] = [
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x50000,
        fill_byte: 0xFF,
        entries: &[
            RomEntry {
                name: "9-7h",
                size: 0x10000,
                crc32: 0xEBBB_9484,
                offset: 0x00000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "7-6h",
                size: 0x10000,
                crc32: 0x51AE_B49E,
                offset: 0x00001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "8-7k",
                size: 0x10000,
                crc32: 0x4C24_ED9A,
                offset: 0x20000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "6-6k",
                size: 0x10000,
                crc32: 0x6816_20E8,
                offset: 0x20001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    CABAL_AUDIO_REGION,
    CABAL_CHARS_REGION,
    CABAL_TILES_MASK_REGION,
    CABAL_SPR_MASK_REGION,
    CABAL_ADPCM1_REGION,
    CABAL_ADPCM2_REGION,
];

static CABALUK_REGIONS: [RomRegionDesc; 7] = [
    RomRegionDesc {
        name: "maincpu",
        total_size: 0x50000,
        fill_byte: 0xFF,
        entries: &[
            RomEntry {
                name: "9-7h.bin",
                size: 0x10000,
                crc32: 0xF663_78E5,
                offset: 0x00000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "7-6h.bin",
                size: 0x10000,
                crc32: 0x9609_91AC,
                offset: 0x00001,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "8-7k.bin",
                size: 0x10000,
                crc32: 0x8216_0AB0,
                offset: 0x20000,
                flags: RomFlags::SKIP_1,
            },
            RomEntry {
                name: "6-6k.bin",
                size: 0x10000,
                crc32: 0x7EF2_ECC7,
                offset: 0x20001,
                flags: RomFlags::SKIP_1,
            },
        ],
    },
    CABAL_AUDIO_REGION,
    CABAL_CHARS_REGION,
    CABAL_TILES_MASK_REGION,
    CABAL_SPR_MASK_REGION,
    CABAL_ADPCM1_REGION,
    CABAL_ADPCM2_REGION,
];

static ROM_CABAL: RomSetDesc = RomSetDesc {
    shortname: "cabal",
    parent: None,
    bios: None,
    description: "Cabal (World, Joystick)",
    year: "1988",
    manufacturer: "TAD Corporation",
    driver_id: DRIVER_ID,
    screen: CABAL_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &CABAL_REGIONS,
};

static ROM_CABALA: RomSetDesc = RomSetDesc {
    shortname: "cabala",
    parent: Some("cabal"),
    bios: None,
    description: "Cabal (Korea?, Joystick)",
    year: "1989",
    manufacturer: "TAD Corporation (Alpha Trading license)",
    driver_id: DRIVER_ID,
    screen: CABAL_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &CABALA_REGIONS,
};

static ROM_CABALUKJ: RomSetDesc = RomSetDesc {
    shortname: "cabalukj",
    parent: Some("cabal"),
    bios: None,
    description: "Cabal (UK, Joystick)",
    year: "1989",
    manufacturer: "TAD Corporation (Electrocoin license)",
    driver_id: DRIVER_ID,
    screen: CABAL_SCREEN,
    players: 2,
    buttons: 3,
    uses_pointer: false,
    uses_analog: false,
    regions: &CABALUKJ_REGIONS,
};

static ROM_CABALUS: RomSetDesc = RomSetDesc {
    shortname: "cabalus",
    parent: Some("cabal"),
    bios: None,
    description: "Cabal (US set 1, Trackball)",
    year: "1988",
    manufacturer: "TAD Corporation (Fabtek license)",
    driver_id: DRIVER_ID,
    screen: CABAL_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: true,
    uses_analog: true,
    regions: &CABALUS_REGIONS,
};

static ROM_CABALUS2: RomSetDesc = RomSetDesc {
    shortname: "cabalus2",
    parent: Some("cabal"),
    bios: None,
    description: "Cabal (US set 2, Trackball)",
    year: "1988",
    manufacturer: "TAD Corporation (Fabtek license)",
    driver_id: DRIVER_ID,
    screen: CABAL_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: true,
    uses_analog: true,
    regions: &CABALUS2_REGIONS,
};

static ROM_CABALUK: RomSetDesc = RomSetDesc {
    shortname: "cabaluk",
    parent: Some("cabal"),
    bios: None,
    description: "Cabal (UK, Trackball)",
    year: "1989",
    manufacturer: "TAD Corporation (Electrocoin license)",
    driver_id: DRIVER_ID,
    screen: CABAL_SCREEN,
    players: 2,
    buttons: 2,
    uses_pointer: true,
    uses_analog: true,
    regions: &CABALUK_REGIONS,
};

/// All static ROM set descriptors for *Cabal*.
pub const ROM_SETS: &[&RomSetDesc] =
    &[&ROM_CABAL, &ROM_CABALA, &ROM_CABALUKJ, &ROM_CABALUS, &ROM_CABALUS2, &ROM_CABALUK];
