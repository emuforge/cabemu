//! Extended Atari Centipede-family arcade board driver (`milliped`, `millipdd`,
//! `warlords`, `mazeinv`, `centiped1`, `centiped2`, `centipedj`, `centipdd`,
//! `centipdb`, `centipdb2`, `caterplr`, `millpac`, `magworm`, `magworma`,
//! `multiped`, `bullsdrt`).
//!
//! Hardware architecture (audited BSD-3-Clause MAME `mame0289`
//! `src/mame/atari/centiped.cpp`, `src/mame/atari/centiped.h`,
//! `src/mame/atari/centiped_v.cpp`):
//! - Millipede (`milliped`, `millipdd`): MOS 6502 @ `1.512 MHz`, dual Atari POKEY
//!   (`$0400`/`$0800` with `ALLPOT` DIP switch readback), ER2055 EAROM, 32-byte inverted
//!   RRRGGBBB palette RAM, 4-bank 32x30 playfield + 16 sprites, optical trackball
//!   (Mouse/Pointer + Left/Right Sticks + D-pad/Shoulder fallbacks).
//! - Warlords (`warlords`): MOS 6502 @ `1.512 MHz`, Atari POKEY with 4-player analog
//!   paddles (`POT0..POT3`, `0x1D..=0xCB`) driven by Mouse/Pointer + Left/Right Sticks +
//!   D-pad/Shoulder fallbacks, 4-quadrant PROM color palette, 32x30 playfield + 16 8x8 sprites.
//! - Maze Invaders (`mazeinv`): MOS 6502 @ `1.512 MHz`, dual POKEY, ER2055 EAROM,
//!   PROM-indexed 32-byte color RAM, 4-channel analog stick input.
//! - Centipede variants (`centiped1`/`2`/`j`/`dd`, `centipdb`/`2`, `caterplr`, `millpac`,
//!   `magworm`/`a`, `multiped`, `bullsdrt`): 6502 + POKEY/AY-3-8910 (or S2650 + SN76489
//!   for `bullsdrt`), ER2055 EAROM, 32x30 playfield + 16 8x16 sprites.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{POKEY, POKEY_CENTIPEDE, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_6502::{Bus as Bus6502, Cpu as Cpu6502, Variant as Cpu6502Variant};
use forge_pokey::Pokey;
use forge_s2650::{Bus as S2650Bus, Cpu as S2650Cpu};
use forge_sn76489::{Kind as SnKind, Psg as Sn76489};
use forge_state::{StateIo, Stateful};
use forge_ym2149::{AY_CLOCKS_PER_STEP, Ym2149};

use crate::classic::centiped::Er2055;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for extended Atari Centipede-family hardware.
pub const DRIVER_ID: &str = "centiped_ext";

const SCREEN_WIDTH: usize = 256;
const SCREEN_HEIGHT: usize = 240;
const TOTAL_SCANLINES: u16 = 256;
/// Exact 6502 / S2650 cycles per 60 Hz frame (`1_512_000 / 60 = 25_200`).
const CYCLES_PER_FRAME: u32 = 25_200;
/// Stereo output PCM frames per 60 Hz frame at `44,100 Hz`.
const SAMPLES_PER_FRAME: usize = 735;

/// Hardware sub-variant within the Atari Centipede board family.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BoardVariant {
    Millipede,
    Warlords,
    MazeInvaders,
    CentipedeStd,
    CentipedeDb,
    Caterplr,
    Magworm,
    Multipede,
    BullsEyeDarts,
}

impl BoardVariant {
    fn from_shortname(name: &str) -> Self {
        match name {
            "milliped" | "millipdd" => Self::Millipede,
            "warlords" => Self::Warlords,
            "mazeinv" => Self::MazeInvaders,
            "centipdb" | "centipdb2" | "millpac" => Self::CentipedeDb,
            "caterplr" => Self::Caterplr,
            "magworm" | "magworma" => Self::Magworm,
            "multiped" => Self::Multipede,
            "bullsdrt" => Self::BullsEyeDarts,
            _ => Self::CentipedeStd,
        }
    }
}

/// Extended Atari Centipede-family board driver.
pub struct CentipedExtDriver {
    desc: &'static RomSetDesc,
    variant: BoardVariant,
    config: DriverConfig,

    prg_rom: Vec<u8>,
    gfx_rom: Vec<u8>,
    prom_rom: Vec<u8>,
    centipedj_gfx: bool,

    // CPUs and sound chips
    cpu: Cpu6502,
    s2650: S2650Cpu,
    pokey1: Pokey,
    pokey2: Pokey,
    ay: Ym2149,
    ay_addr: u8,
    ay_accum: u32,
    ay_buf: Vec<i16>,
    sn: Sn76489,
    sn_cycles: u64,

    // Volatile RAM and video state
    work_ram: [u8; 0x0400],
    video_ram: [u8; 0x03C0],
    sprite_ram: [u8; 0x0040],
    palette_ram: [u8; 32],
    playfield_palette: [[u8; 4]; 16],
    sprite_palette: [[u8; 4]; 16],
    warlords_bg_pal: [[u8; 4]; 32],
    warlords_spr_pal: [[u8; 4]; 32],
    bulls_tiles_bank: [u8; 32],
    bulls_sprites_bank: u8,
    out_latch: u8,
    flip_screen: bool,
    dsw_select: bool,
    control_select: u8,
    gfx_bank: u8,
    prg_bank: u8,
    rand_lfsr: u16,

    // Persistent high-score EAROM
    earom: Er2055,

    // Scanline and interrupt state
    scanline: u16,
    irq_line: bool,

    // Trackball optical counter state (P1 X, P1 Y, P2 X, P2 Y)
    track_pos: [u8; 4],
    track_old: [u8; 4],
    track_sign: [u8; 4],
    track_frac_x: i32,
    track_frac_y: i32,
    pending_dx: i32,
    pending_dy: i32,

    // Warlords 4-player analog paddle positions (`29.0..=203.0`)
    paddle_pos: [f32; 4],

    // Cached per-frame input state
    input: FrameInput,

    // Output buffers
    fb: Framebuffer,
    mixer: AudioMixer,
    frame_count: u64,
}

impl CentipedExtDriver {
    /// Creates a new extended Centipede-family driver from a loaded ROM set.
    ///
    /// # Errors
    /// Returns an error string if required `"maincpu"` or `"gfx1"` ROM regions are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let variant = BoardVariant::from_shortname(rom_set.desc.shortname);
        let prg_rom = rom_set.require_region("maincpu")?.to_vec();
        let gfx_rom = rom_set.require_region("gfx1")?.to_vec();
        let prom_rom = rom_set.region("proms").unwrap_or(&[]).to_vec();
        let centipedj_gfx = rom_set.desc.shortname == "centipedj";

        let (warlords_bg_pal, warlords_spr_pal) = Self::build_warlords_palette(&prom_rom);

        let mut drv = Self {
            desc: rom_set.desc,
            variant,
            config: *config,
            prg_rom,
            gfx_rom,
            prom_rom,
            centipedj_gfx,
            cpu: Cpu6502::new(Cpu6502Variant::Nmos),
            s2650: S2650Cpu::new(),
            pokey1: Pokey::new(),
            pokey2: Pokey::new(),
            ay: Ym2149::ay38910(),
            ay_addr: 0,
            ay_accum: 0,
            ay_buf: Vec::with_capacity(4096),
            sn: Sn76489::new(SnKind::Ti),
            sn_cycles: 0,
            work_ram: [0; 0x0400],
            video_ram: [0; 0x03C0],
            sprite_ram: [0; 0x0040],
            palette_ram: [0xFF; 32],
            playfield_palette: [[0, 0, 0, 0xFF]; 16],
            sprite_palette: [[0, 0, 0, 0xFF]; 16],
            warlords_bg_pal,
            warlords_spr_pal,
            bulls_tiles_bank: [0; 32],
            bulls_sprites_bank: 0,
            out_latch: 0,
            flip_screen: false,
            dsw_select: false,
            control_select: 0,
            gfx_bank: 0,
            prg_bank: 0,
            rand_lfsr: 0xACE1,
            earom: Er2055::new(),
            scanline: 0,
            irq_line: false,
            track_pos: [0; 4],
            track_old: [0; 4],
            track_sign: [0; 4],
            track_frac_x: 0,
            track_frac_y: 0,
            pending_dx: 0,
            pending_dy: 0,
            paddle_pos: [116.0; 4],
            input: FrameInput::default(),
            fb: Framebuffer::new(SCREEN_WIDTH as u32, SCREEN_HEIGHT as u32),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            frame_count: 0,
        };
        drv.reset();
        Ok(drv)
    }

    fn build_warlords_palette(prom: &[u8]) -> ([[u8; 4]; 32], [[u8; 4]; 32]) {
        let mut bg = [[0, 0, 0, 0xFF]; 32];
        let mut spr = [[0, 0, 0, 0xFF]; 32];
        for i in 0..64usize {
            let pen = if i < 0x20 {
                ((i & 0x1C) << 2) | (i & 0x03)
            } else {
                (((i - 0x20) & 0x1C) << 2) | (((i - 0x20) & 0x03) << 2)
            };
            let byte = prom.get(pen).copied().unwrap_or(0);
            let mut r = if (byte & 0x04) != 0 { 0xFFu8 } else { 0x00 };
            let mut g = if (byte & 0x02) != 0 { 0xFFu8 } else { 0x00 };
            let mut b = if (byte & 0x01) != 0 { 0xFFu8 } else { 0x00 };
            if pen >= 0x40 {
                let grey = ((u32::from(r) * 0x4D) / 0xFF
                    + (u32::from(g) * 0x96) / 0xFF
                    + (u32::from(b) * 0x1C) / 0xFF) as u8;
                r = grey;
                g = grey;
                b = grey;
            }
            if i < 0x20 {
                bg[i] = [r, g, b, 0xFF];
            } else {
                spr[i - 0x20] = [r, g, b, 0xFF];
            }
        }
        (bg, spr)
    }

    #[inline]
    fn decode_centiped_color(data: u8) -> [u8; 4] {
        let inv = !data;
        let r = if (inv & 0x01) != 0 { 0xFFu8 } else { 0x00 };
        let mut g = if (inv & 0x02) != 0 { 0xFFu8 } else { 0x00 };
        let mut b = if (inv & 0x04) != 0 { 0xFFu8 } else { 0x00 };
        if (inv & 0x08) != 0 {
            if b != 0 {
                b = 0xC0;
            } else if g != 0 {
                g = 0xC0;
            }
        }
        [r, g, b, 0xFF]
    }

    #[inline]
    fn decode_milliped_color(data: u8) -> [u8; 4] {
        let inv = !data;
        let r = 0x21 * ((inv >> 5) & 1) + 0x47 * ((inv >> 6) & 1) + 0x97 * ((inv >> 7) & 1);
        let g = 0x47 * ((inv >> 3) & 1) + 0x97 * ((inv >> 4) & 1);
        let b = 0x21 * (inv & 1) + 0x47 * ((inv >> 1) & 1) + 0x97 * ((inv >> 2) & 1);
        [r, g, b, 0xFF]
    }

    fn write_centiped_palette(&mut self, offset: usize, data: u8) {
        let idx = offset & 0x0F;
        self.palette_ram[idx] = data;
        if (idx & 0x04) != 0 {
            let c = Self::decode_centiped_color(data);
            if (idx & 0x08) == 0 {
                self.playfield_palette[idx & 0x03] = c;
            } else {
                self.sprite_palette[idx & 0x03] = c;
            }
        }
    }

    fn write_milliped_palette(&mut self, offset: usize, data: u8) {
        let idx = offset & 0x1F;
        self.palette_ram[idx] = data;
        let c = Self::decode_milliped_color(data);
        if idx < 0x10 {
            self.playfield_palette[idx] = c;
        } else {
            self.sprite_palette[idx - 0x10] = c;
        }
    }

    fn write_mazeinv_palette(&mut self, offset: usize, data: u8) {
        let idx = offset & 0x1F;
        self.palette_ram[idx] = data;
        let prom_idx = usize::from((!data) & 0x0F);
        let mapped = !self.prom_rom.get(prom_idx).copied().unwrap_or(0);
        let c = Self::decode_milliped_color(mapped);
        if idx < 0x10 {
            self.playfield_palette[idx] = c;
        } else {
            self.sprite_palette[idx - 0x10] = c;
        }
    }

    fn rebuild_palette(&mut self) {
        match self.variant {
            BoardVariant::Millipede | BoardVariant::Multipede => {
                for i in 0..32 {
                    let v = self.palette_ram[i];
                    self.write_milliped_palette(i, v);
                }
            }
            BoardVariant::MazeInvaders => {
                for i in 0..32 {
                    let v = self.palette_ram[i];
                    self.write_mazeinv_palette(i, v);
                }
            }
            BoardVariant::Warlords => {}
            _ => {
                for i in 0..16 {
                    let v = self.palette_ram[i];
                    self.write_centiped_palette(i, v);
                }
            }
        }
    }

    fn next_rand(&mut self) -> u8 {
        let bit = (self.rand_lfsr
            ^ (self.rand_lfsr >> 2)
            ^ (self.rand_lfsr >> 3)
            ^ (self.rand_lfsr >> 5))
            & 1;
        self.rand_lfsr = (self.rand_lfsr >> 1) | (bit << 15);
        (self.rand_lfsr & 0xFF) as u8
    }

    /// Updates trackball counters (Mouse/Pointer + Left Stick + Right Stick + D-pad/Shoulder fallbacks)
    /// and Warlords 4-player analog paddles (Mouse/Pointer + Left/Right Sticks + D-pad/Shoulders).
    fn prepare_analog_frame(&mut self) {
        let sens = f32::from(self.config.analog_sensitivity_pct.clamp(25, 300)) / 100.0;

        if self.variant == BoardVariant::Warlords {
            for p in 0..4usize {
                let pad = self.input.pads[p];
                let axes = self.input.axes[p];
                let mut delta = 0.0f32;

                if p == 0 {
                    delta += self.input.pointer.dx * 1.5 * sens;
                }
                let lx = f32::from(axes[0]);
                let ly = f32::from(axes[1]);
                let rx = f32::from(axes[2]);
                let ry = f32::from(axes[3]);
                if lx.abs() > 3000.0 {
                    delta += (lx / 32_767.0) * 6.0 * sens;
                } else if ly.abs() > 3000.0 {
                    delta += (ly / 32_767.0) * 6.0 * sens;
                }
                if rx.abs() > 3000.0 {
                    delta += (rx / 32_767.0) * 6.0 * sens;
                } else if ry.abs() > 3000.0 {
                    delta += (ry / 32_767.0) * 6.0 * sens;
                }

                if pad.has(ArcadePad::LEFT) || pad.has(ArcadePad::DOWN) || pad.has(ArcadePad::BTN5)
                {
                    delta -= 4.5 * sens;
                }
                if pad.has(ArcadePad::RIGHT) || pad.has(ArcadePad::UP) || pad.has(ArcadePad::BTN6) {
                    delta += 4.5 * sens;
                }

                self.paddle_pos[p] = (self.paddle_pos[p] + delta).clamp(29.0, 203.0);
                self.pokey1.set_pot(p, self.paddle_pos[p].round() as u8);
            }
            return;
        }

        // Optical trackball input: Mouse/Pointer + Left Stick + Right Stick + Shoulder/D-pad fallbacks.
        let ptr_dx_fp = (self.input.pointer.dx * 128.0 * sens).clamp(-32_768.0, 32_767.0) as i32;
        let ptr_dy_fp = (self.input.pointer.dy * 128.0 * sens).clamp(-32_768.0, 32_767.0) as i32;

        let lx = i32::from(self.input.axes[0][0]);
        let ly = i32::from(self.input.axes[0][1]);
        let rx = i32::from(self.input.axes[0][2]);
        let ry = i32::from(self.input.axes[0][3]);

        let stick_x = if lx.abs() >= rx.abs() { lx } else { rx };
        let stick_y = if ly.abs() >= ry.abs() { ly } else { ry };

        let mut analog_dx_fp = if stick_x.abs() > 3000 { (stick_x * 6) >> 7 } else { 0 };
        // The ball counts up when it rolls down, and an axis is above zero when the stick is up.
        let mut analog_dy_fp = if stick_y.abs() > 3000 { -((stick_y * 6) >> 7) } else { 0 };

        // Shoulder/D-pad fallback for trackball-only games or fine control
        let p1 = self.input.pads[0];
        if p1.has(ArcadePad::BTN5) {
            analog_dx_fp -= 512;
        }
        if p1.has(ArcadePad::BTN6) {
            analog_dx_fp += 512;
        }
        if self.variant == BoardVariant::BullsEyeDarts {
            if p1.has(ArcadePad::LEFT) {
                analog_dx_fp -= 768;
            }
            if p1.has(ArcadePad::RIGHT) {
                analog_dx_fp += 768;
            }
            if p1.has(ArcadePad::UP) {
                analog_dy_fp -= 768;
            }
            if p1.has(ArcadePad::DOWN) {
                analog_dy_fp += 768;
            }
        }

        self.track_frac_x = self.track_frac_x.saturating_sub(ptr_dx_fp + analog_dx_fp);
        self.track_frac_y = self.track_frac_y.saturating_add(ptr_dy_fp + analog_dy_fp);

        let whole_x = self.track_frac_x / 256;
        let whole_y = self.track_frac_y / 256;
        self.track_frac_x -= whole_x * 256;
        self.track_frac_y -= whole_y * 256;

        self.pending_dx = whole_x.clamp(-28, 28);
        self.pending_dy = whole_y.clamp(-28, 28);
    }

    fn step_trackball_slice(&mut self, slices_remaining: i32) {
        if slices_remaining <= 0 {
            return;
        }
        let step_x = (self.pending_dx / slices_remaining).clamp(-7, 7);
        let step_y = (self.pending_dy / slices_remaining).clamp(-7, 7);
        self.pending_dx -= step_x;
        self.pending_dy -= step_y;

        if step_x != 0 {
            self.track_pos[0] = self.track_pos[0].wrapping_add(step_x as u8);
            self.track_pos[2] = self.track_pos[2].wrapping_sub(step_x as u8);
        }
        if step_y != 0 {
            self.track_pos[1] = self.track_pos[1].wrapping_add(step_y as u8);
            self.track_pos[3] = self.track_pos[3].wrapping_sub(step_y as u8);
        }
    }

    fn read_trackball(&mut self, axis: usize, switch_bits: u8) -> u8 {
        let idx = if self.flip_screen { axis + 2 } else { axis };
        if self.dsw_select {
            return (switch_bits & 0x7F) | self.track_sign[idx];
        }
        let newpos = self.track_pos[idx];
        if newpos != self.track_old[idx] {
            self.track_sign[idx] = newpos.wrapping_sub(self.track_old[idx]) & 0x80;
            self.track_old[idx] = newpos;
        }
        (switch_bits & 0x70) | (self.track_old[idx] & 0x0F) | self.track_sign[idx]
    }

    fn read_dsw1(&self) -> u8 {
        if self.input.dip_a != 0 {
            return self.input.dip_a;
        }
        if self.config.dip_a != 0 {
            return self.config.dip_a;
        }
        match self.variant {
            BoardVariant::Millipede | BoardVariant::Multipede => {
                // 3 lives (0x04), 15k bonus (0x10), Starting Score Select ON (0x00) => 0x14
                let diff = match self.config.difficulty {
                    Difficulty::Hard | Difficulty::Hardest => 0x43,
                    _ => 0x00,
                };
                0x14 | diff
            }
            BoardVariant::Warlords => {
                // English (0x00), Music End of game (0x00), 1p/2p = 1 credit (0x00)
                0x00
            }
            BoardVariant::MazeInvaders => {
                // 10 doors (0x00), 3 lives (0x04), 20k bonus (0x00), Easy (0x40)
                0x44
            }
            _ => {
                let diff = match self.config.difficulty {
                    Difficulty::Hard | Difficulty::Hardest => 0x00,
                    _ => 0x40,
                };
                0x14 | diff
            }
        }
    }

    fn read_dsw2(&self) -> u8 {
        if self.input.dip_b != 0 {
            return self.input.dip_b;
        }
        if self.config.dip_b != 0 {
            return self.config.dip_b;
        }
        if self.config.free_play { 0x00 } else { 0x02 }
    }

    fn read_milliped_in0(&mut self) -> u8 {
        let p1 = self.input.pads[0];
        // Bits 0..3 = English + Bonus "0 1x" (0x04) when dsw_select=true
        let mut sw = 0x34u8;
        if p1.has(ArcadePad::BTN1) || self.input.pointer.left {
            sw &= !0x10;
        }
        if p1.has(ArcadePad::START) {
            sw &= !0x20;
        }
        if self.scanline >= SCREEN_HEIGHT as u16 {
            sw |= 0x40;
        }
        self.read_trackball(0, sw)
    }

    fn read_milliped_in1(&mut self) -> u8 {
        let p2 = self.input.pads[1];
        let mut sw = 0x73u8;
        if p2.has(ArcadePad::BTN1) {
            sw &= !0x10;
        }
        if p2.has(ArcadePad::START) {
            sw &= !0x20;
        }
        self.read_trackball(1, sw)
    }

    fn read_milliped_in2(&self) -> u8 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut v = 0xFFu8;
        if p1.has(ArcadePad::RIGHT) {
            v &= !0x01;
        }
        if p1.has(ArcadePad::LEFT) {
            v &= !0x02;
        }
        if p1.has(ArcadePad::DOWN) {
            v &= !0x04;
        }
        if p1.has(ArcadePad::UP) {
            v &= !0x08;
        }
        if p1.has(ArcadePad::COIN) {
            v &= !0x20;
        }
        if p2.has(ArcadePad::COIN) {
            v &= !0x40;
        }
        if p1.has(ArcadePad::SERVICE) {
            v &= !0x80;
        }
        if self.control_select != 0 {
            let joy2 = self.read_milliped_in3() & 0x0F;
            v = (v & 0xF0) | ((joy2 & 0x0A) >> 1) | ((joy2 & 0x05) << 1);
        }
        v
    }

    fn read_milliped_in3(&self) -> u8 {
        let p2 = self.input.pads[1];
        let mut v = 0xFFu8; // Bit 5 = Upright (0x20), Bit 7 = Test OFF (0x80)
        if p2.has(ArcadePad::RIGHT) {
            v &= !0x01;
        }
        if p2.has(ArcadePad::LEFT) {
            v &= !0x02;
        }
        if p2.has(ArcadePad::DOWN) {
            v &= !0x04;
        }
        if p2.has(ArcadePad::UP) {
            v &= !0x08;
        }
        if self.input.service_active || self.input.pads[0].has(ArcadePad::TEST) {
            v &= !0x80;
        }
        v
    }

    fn read_warlords_in0(&self) -> u8 {
        // Bit 5 = Self-Test (active low), Bit 6 = VBLANK (active high), Bit 7 = Cocktail (0x00 = color)
        let mut v = 0x20u8;
        if self.input.service_active || self.input.pads[0].has(ArcadePad::TEST) {
            v &= !0x20;
        }
        if self.scanline >= SCREEN_HEIGHT as u16 {
            v |= 0x40;
        }
        v
    }

    fn read_warlords_in1(&self) -> u8 {
        let mut v = 0xFFu8;
        // Player fire/start buttons (bits 0..3, active low).
        // Map START into BTN1 so Coin + Start begins active gameplay immediately.
        if self.input.pads[0].has(ArcadePad::BTN1)
            || self.input.pads[0].has(ArcadePad::START)
            || self.input.pointer.left
        {
            v &= !0x01;
        }
        if self.input.pads[1].has(ArcadePad::BTN1) || self.input.pads[1].has(ArcadePad::START) {
            v &= !0x02;
        }
        if self.input.pads[2].has(ArcadePad::BTN1) || self.input.pads[2].has(ArcadePad::START) {
            v &= !0x04;
        }
        if self.input.pads[3].has(ArcadePad::BTN1) || self.input.pads[3].has(ArcadePad::START) {
            v &= !0x08;
        }
        if self.input.pads[0].has(ArcadePad::COIN) {
            v &= !0x20;
        }
        if self.input.pads[1].has(ArcadePad::COIN) {
            v &= !0x40;
        }
        if self.input.pads[0].has(ArcadePad::SERVICE) {
            v &= !0x80;
        }
        v
    }

    fn read_mazeinv_in0(&self) -> u8 {
        // Bits 0..6 = DIPs (English, 1 credit min => 0x00), Bit 7 = VBLANK (active high)
        if self.scanline >= SCREEN_HEIGHT as u16 { 0x80 } else { 0x00 }
    }

    fn read_mazeinv_in2(&self) -> u8 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut v = 0xFFu8;
        if p1.has(ArcadePad::BTN2) {
            v &= !0x01;
        }
        if p1.has(ArcadePad::BTN1) {
            v &= !0x04;
        }
        if p1.has(ArcadePad::START) {
            v &= !0x08;
        }
        if p1.has(ArcadePad::COIN) {
            v &= !0x20;
        }
        if p2.has(ArcadePad::COIN) {
            v &= !0x40;
        }
        if p1.has(ArcadePad::SERVICE) {
            v &= !0x80;
        }
        v
    }

    fn read_mazeinv_in3(&self) -> u8 {
        let p2 = self.input.pads[1];
        let mut v = 0xFFu8;
        if p2.has(ArcadePad::BTN2) {
            v &= !0x01;
        }
        if p2.has(ArcadePad::BTN1) {
            v &= !0x04;
        }
        if p2.has(ArcadePad::START) {
            v &= !0x08;
        }
        if self.input.service_active || self.input.pads[0].has(ArcadePad::TEST) {
            v &= !0x80;
        }
        v
    }

    fn read_mazeinv_stick(&self) -> u8 {
        let p = if (self.control_select & 1) == 0 { 0usize } else { 1usize };
        let is_x = (self.control_select & 2) != 0;
        let pad = self.input.pads[p];
        let axes = self.input.axes[p];
        let mut val = 0x7Fi32;
        if is_x {
            let ax = if axes[0].abs() >= axes[2].abs() {
                i32::from(axes[0])
            } else {
                i32::from(axes[2])
            };
            if ax.abs() > 3000 {
                val += (ax * 63) / 32_767;
            } else if pad.has(ArcadePad::RIGHT) {
                val = 0xBF;
            } else if pad.has(ArcadePad::LEFT) {
                val = 0x40;
            }
            if p == 1 {
                val = 0xFE - val;
            }
        } else {
            let ay = if axes[1].abs() >= axes[3].abs() {
                i32::from(axes[1])
            } else {
                i32::from(axes[3])
            };
            if ay.abs() > 3000 {
                val += (ay * 63) / 32_767;
            } else if pad.has(ArcadePad::UP) {
                val = 0xBF;
            } else if pad.has(ArcadePad::DOWN) {
                val = 0x40;
            }
            if p == 0 {
                val = 0xFE - val;
            }
        }
        val.clamp(0x40, 0xBF) as u8
    }

    fn read_centiped_in0(&mut self) -> u8 {
        let mut sw = 0x20u8;
        if self.input.service_active || self.input.pads[0].has(ArcadePad::TEST) {
            sw &= !0x20;
        }
        if self.scanline >= SCREEN_HEIGHT as u16 {
            sw |= 0x40;
        }
        self.read_trackball(0, sw)
    }

    fn read_centiped_in1(&self) -> u8 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut v = 0xFFu8;
        if p1.has(ArcadePad::START) {
            v &= !0x01;
        }
        if p2.has(ArcadePad::START) {
            v &= !0x02;
        }
        if p1.has(ArcadePad::BTN1) || self.input.pointer.left {
            v &= !0x04;
        }
        if p2.has(ArcadePad::BTN1) {
            v &= !0x08;
        }
        if p1.has(ArcadePad::COIN) {
            v &= !0x20;
        }
        if p2.has(ArcadePad::COIN) {
            v &= !0x40;
        }
        if p1.has(ArcadePad::SERVICE) {
            v &= !0x80;
        }
        v
    }

    fn read_centiped_in3(&self) -> u8 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut v = 0xFFu8;
        if p2.has(ArcadePad::DOWN) {
            v &= !0x01;
        }
        if p2.has(ArcadePad::UP) {
            v &= !0x02;
        }
        if p2.has(ArcadePad::RIGHT) {
            v &= !0x04;
        }
        if p2.has(ArcadePad::LEFT) {
            v &= !0x08;
        }
        if p1.has(ArcadePad::UP) {
            v &= !0x10;
        }
        if p1.has(ArcadePad::DOWN) {
            v &= !0x20;
        }
        if p1.has(ArcadePad::LEFT) {
            v &= !0x40;
        }
        if p1.has(ArcadePad::RIGHT) {
            v &= !0x80;
        }
        v
    }

    #[inline]
    fn read_gfx_planes_slice(gfx_rom: &[u8], centipedj_gfx: bool, offset: usize) -> (u8, u8) {
        if centipedj_gfx && gfx_rom.len() >= 0x1800 {
            let o = offset & 0x07FF;
            (gfx_rom[o], gfx_rom[0x1000 + o])
        } else {
            let half = (gfx_rom.len() / 2).max(1);
            let o = offset % half;
            (gfx_rom[o], gfx_rom[half + o])
        }
    }

    fn render_frame(&mut self) {
        match self.variant {
            BoardVariant::Warlords => self.render_warlords(),
            BoardVariant::Millipede | BoardVariant::Multipede => self.render_milliped(),
            BoardVariant::MazeInvaders => self.render_mazeinv(),
            BoardVariant::BullsEyeDarts => self.render_bullsdrt(),
            _ => self.render_centiped(),
        }
    }

    fn render_warlords(&mut self) {
        let rgba = self.fb.rgba_mut();
        let half = (self.gfx_rom.len() / 2).max(0x400);

        // 1. 32x30 playfield tiles (8x8x2 planar: plane 1 LSB at 0x000, plane 0 MSB at 0x400)
        for ty in 0..30usize {
            for tx in 0..32usize {
                let tile_idx = ty * 32 + tx;
                let data = self.video_ram[tile_idx];
                let code = usize::from(data & 0x3F);
                let flip_x = (data & 0x40) != 0;
                let flip_y = (data & 0x80) != 0;
                let color = ((tile_idx & 0x10) >> 4) | ((tile_idx & 0x200) >> 8);
                let pal_base = (color & 7) * 4;
                let tile_base = code * 8;

                for py in 0..8usize {
                    let sy = if flip_y { 7 - py } else { py };
                    let p1 = self.gfx_rom.get(tile_base + sy).copied().unwrap_or(0);
                    let p0 = self.gfx_rom.get(half + tile_base + sy).copied().unwrap_or(0);
                    let dst_row = ((ty * 8 + py) * SCREEN_WIDTH + tx * 8) * 4;
                    for px in 0..8usize {
                        let sx = if flip_x { 7 - px } else { px };
                        let shift = 7 - sx;
                        let pen = usize::from((((p0 >> shift) & 1) << 1) | ((p1 >> shift) & 1));
                        let c = self.warlords_bg_pal[pal_base + pen];
                        let off = dst_row + px * 4;
                        rgba[off..off + 4].copy_from_slice(&c);
                    }
                }
            }
        }

        // 2. 16 motion objects (8x8x2 planar: offset 0x200 in gfx1!)
        for offs in 0..16usize {
            let pic = self.sprite_ram[offs];
            let code = usize::from(pic & 0x3F);
            let flip_x = (pic & 0x40) != 0;
            let flip_y = (pic & 0x80) != 0;
            let sx_base = i32::from(self.sprite_ram[offs + 0x20]);
            let sy_base = 248 - i32::from(self.sprite_ram[offs + 0x10]);
            let color = (((sy_base as usize) & 0x80) >> 6) | (((sx_base as usize) & 0x80) >> 7);
            let pal_base = (color & 7) * 4;
            let spr_base = 0x200 + code * 8;

            for py in 0..8i32 {
                let dy = sy_base + py;
                if !(0..SCREEN_HEIGHT as i32).contains(&dy) {
                    continue;
                }
                let src_y = if flip_y { 7 - py } else { py } as usize;
                let p1 = self.gfx_rom.get(spr_base + src_y).copied().unwrap_or(0);
                let p0 = self.gfx_rom.get(half + spr_base + src_y).copied().unwrap_or(0);
                let row_off = (dy as usize) * SCREEN_WIDTH * 4;
                for px in 0..8i32 {
                    let dx = sx_base + px;
                    if !(0..SCREEN_WIDTH as i32).contains(&dx) {
                        continue;
                    }
                    let src_x = if flip_x { 7 - px } else { px } as usize;
                    let shift = 7 - src_x;
                    let pen = usize::from((((p0 >> shift) & 1) << 1) | ((p1 >> shift) & 1));
                    if pen == 0 {
                        continue;
                    }
                    let c = self.warlords_spr_pal[pal_base + pen];
                    let off = row_off + (dx as usize) * 4;
                    rgba[off..off + 4].copy_from_slice(&c);
                }
            }
        }
    }

    fn render_milliped(&mut self) {
        let rgba = self.fb.rgba_mut();
        let flip = self.flip_screen;

        // 1. 32x30 playfield tiles (4 color banks of 4 colors)
        for ty in 0..30usize {
            for tx in 0..32usize {
                let data = self.video_ram[ty * 32 + tx];
                let bank = usize::from(((data >> 6) & 1) | (self.gfx_bank << 1));
                let color_bank = usize::from((data >> 6) & 3);
                let code = usize::from(data & 0x3F) + 0x40 + bank * 0x80;
                let tile_base = code * 8;

                for py in 0..8usize {
                    let sy = if flip { 7 - py } else { py };
                    let (b0, b1) = Self::read_gfx_planes_slice(
                        &self.gfx_rom,
                        self.centipedj_gfx,
                        tile_base + sy,
                    );
                    let dst_row = ((ty * 8 + py) * SCREEN_WIDTH + tx * 8) * 4;
                    for px in 0..8usize {
                        let sx = if flip { 7 - px } else { px };
                        let shift = 7 - sx;
                        let pen = usize::from((((b1 >> shift) & 1) << 1) | ((b0 >> shift) & 1));
                        let c = self.playfield_palette[color_bank * 4 + pen];
                        let off = dst_row + px * 4;
                        rgba[off..off + 4].copy_from_slice(&c);
                    }
                }
            }
        }

        // 2. 16 motion objects (8x16x2 planar, 4 palette banks selected by color[7:6])
        let (clip_min_x, clip_max_x) =
            if flip { (8i32, SCREEN_WIDTH as i32) } else { (0i32, (SCREEN_WIDTH - 8) as i32) };

        for offs in 0..16usize {
            let pic = self.sprite_ram[offs];
            let code = usize::from(((pic & 0x3E) >> 1) | ((pic & 0x01) << 6))
                | (usize::from(self.gfx_bank) << 7);
            let color = self.sprite_ram[offs + 0x30];
            let bank_base = usize::from((color >> 6) & 3) * 4;
            let flip_x = flip;
            let flip_y = ((pic & 0x80) != 0) ^ flip;
            let sx_base = i32::from(self.sprite_ram[offs + 0x20]);
            let sy_base = 240 - i32::from(self.sprite_ram[offs + 0x10]);
            let pen_col = [0u8, color & 0x03, (color >> 2) & 0x03, (color >> 4) & 0x03];
            let spr_base = code * 16;

            for py in 0..16i32 {
                let dy = sy_base + py;
                if !(0..SCREEN_HEIGHT as i32).contains(&dy) {
                    continue;
                }
                let src_y = if flip_y { 15 - py } else { py } as usize;
                let (b0, b1) = Self::read_gfx_planes_slice(
                    &self.gfx_rom,
                    self.centipedj_gfx,
                    spr_base + src_y,
                );
                let row_off = (dy as usize) * SCREEN_WIDTH * 4;
                for px in 0..8i32 {
                    let dx = sx_base + px;
                    if dx < clip_min_x || dx >= clip_max_x {
                        continue;
                    }
                    let src_x = if flip_x { 7 - px } else { px } as usize;
                    let shift = 7 - src_x;
                    let pen = usize::from((((b1 >> shift) & 1) << 1) | ((b0 >> shift) & 1));
                    if pen == 0 {
                        continue;
                    }
                    let cidx = pen_col[pen];
                    if cidx == 0 {
                        continue;
                    }
                    let c = self.sprite_palette[bank_base + usize::from(cidx)];
                    let off = row_off + (dx as usize) * 4;
                    rgba[off..off + 4].copy_from_slice(&c);
                }
            }
        }
    }

    fn render_mazeinv(&mut self) {
        let rgba = self.fb.rgba_mut();
        let flip = self.flip_screen;

        for ty in 0..30usize {
            for tx in 0..32usize {
                let data = self.video_ram[ty * 32 + tx];
                let bank = usize::from((data >> 6) & 1);
                let color_bank = usize::from((data >> 6) & 3);
                let code = usize::from(data & 0x3F) + 0x40 + bank * 0x80;
                let tile_base = code * 8;
                for py in 0..8usize {
                    let sy = if flip { 7 - py } else { py };
                    let (b0, b1) = Self::read_gfx_planes_slice(
                        &self.gfx_rom,
                        self.centipedj_gfx,
                        tile_base + sy,
                    );
                    let dst_row = ((ty * 8 + py) * SCREEN_WIDTH + tx * 8) * 4;
                    for px in 0..8usize {
                        let sx = if flip { 7 - px } else { px };
                        let shift = 7 - sx;
                        let pen = usize::from((((b1 >> shift) & 1) << 1) | ((b0 >> shift) & 1));
                        let c = self.playfield_palette[color_bank * 4 + pen];
                        let off = dst_row + px * 4;
                        rgba[off..off + 4].copy_from_slice(&c);
                    }
                }
            }
        }

        let (clip_min_x, clip_max_x) =
            if flip { (8i32, SCREEN_WIDTH as i32) } else { (0i32, (SCREEN_WIDTH - 8) as i32) };

        for offs in 0..16usize {
            let pic = self.sprite_ram[offs];
            let code = usize::from(((pic & 0x3E) >> 1) | ((pic & 0x01) << 6));
            let color = self.sprite_ram[offs + 0x30];
            let bank_base = usize::from((color >> 6) & 3) * 4;
            let flip_x = (pic & 0x40) != 0;
            let flip_y = (pic & 0x80) != 0;
            let sx_base = i32::from(self.sprite_ram[offs + 0x20]);
            let sy_base = 240 - i32::from(self.sprite_ram[offs + 0x10]);
            let pen_col = [0u8, color & 0x03, (color >> 2) & 0x03, (color >> 4) & 0x03];
            let spr_base = code * 16;

            for py in 0..16i32 {
                let dy = sy_base + py;
                if !(0..SCREEN_HEIGHT as i32).contains(&dy) {
                    continue;
                }
                let src_y = if flip_y { 15 - py } else { py } as usize;
                let (b0, b1) = Self::read_gfx_planes_slice(
                    &self.gfx_rom,
                    self.centipedj_gfx,
                    spr_base + src_y,
                );
                let row_off = (dy as usize) * SCREEN_WIDTH * 4;
                for px in 0..8i32 {
                    let dx = sx_base + px;
                    if dx < clip_min_x || dx >= clip_max_x {
                        continue;
                    }
                    let src_x = if flip_x { 7 - px } else { px } as usize;
                    let shift = 7 - src_x;
                    let pen = usize::from((((b1 >> shift) & 1) << 1) | ((b0 >> shift) & 1));
                    if pen == 0 {
                        continue;
                    }
                    let cidx = pen_col[pen];
                    if cidx == 0 {
                        continue;
                    }
                    let c = self.sprite_palette[bank_base + usize::from(cidx)];
                    let off = row_off + (dx as usize) * 4;
                    rgba[off..off + 4].copy_from_slice(&c);
                }
            }
        }
    }

    fn render_centiped(&mut self) {
        let rgba = self.fb.rgba_mut();
        for ty in 0..30usize {
            for tx in 0..32usize {
                let raw = self.video_ram[ty * 32 + tx];
                let code = usize::from(raw & 0x3F) + 0x40;
                let flip_x = (raw & 0x40) != 0;
                let flip_y = (raw & 0x80) != 0;
                let tile_base = code * 8;
                for py in 0..8usize {
                    let sy = if flip_y { 7 - py } else { py };
                    let (b0, b1) = Self::read_gfx_planes_slice(
                        &self.gfx_rom,
                        self.centipedj_gfx,
                        tile_base + sy,
                    );
                    let dst_row = ((ty * 8 + py) * SCREEN_WIDTH + tx * 8) * 4;
                    for px in 0..8usize {
                        let sx = if flip_x { 7 - px } else { px };
                        let shift = 7 - sx;
                        let pen = usize::from((((b1 >> shift) & 1) << 1) | ((b0 >> shift) & 1));
                        let c = self.playfield_palette[pen];
                        let off = dst_row + px * 4;
                        rgba[off..off + 4].copy_from_slice(&c);
                    }
                }
            }
        }

        let (clip_min_x, clip_max_x) = if self.flip_screen {
            (8i32, SCREEN_WIDTH as i32)
        } else {
            (0i32, (SCREEN_WIDTH - 8) as i32)
        };
        for offs in 0..16usize {
            let pic = self.sprite_ram[offs];
            let code = usize::from(((pic & 0x3E) >> 1) | ((pic & 0x01) << 6));
            let color = self.sprite_ram[offs + 0x30] & 0x3F;
            let flip_x = (pic & 0x40) != 0;
            let flip_y = (pic & 0x80) != 0;
            let sx_base = i32::from(self.sprite_ram[offs + 0x20]);
            let sy_base = 240 - i32::from(self.sprite_ram[offs + 0x10]);
            let pen_col = [0u8, color & 0x03, (color >> 2) & 0x03, (color >> 4) & 0x03];
            let spr_base = code * 16;

            for py in 0..16i32 {
                let dy = sy_base + py;
                if !(0..SCREEN_HEIGHT as i32).contains(&dy) {
                    continue;
                }
                let src_y = if flip_y { 15 - py } else { py } as usize;
                let (b0, b1) = Self::read_gfx_planes_slice(
                    &self.gfx_rom,
                    self.centipedj_gfx,
                    spr_base + src_y,
                );
                let row_off = (dy as usize) * SCREEN_WIDTH * 4;
                for px in 0..8i32 {
                    let dx = sx_base + px;
                    if dx < clip_min_x || dx >= clip_max_x {
                        continue;
                    }
                    let src_x = if flip_x { 7 - px } else { px } as usize;
                    let shift = 7 - src_x;
                    let pen = usize::from((((b1 >> shift) & 1) << 1) | ((b0 >> shift) & 1));
                    if pen == 0 {
                        continue;
                    }
                    let cidx = pen_col[pen];
                    if cidx == 0 {
                        continue;
                    }
                    let c = self.sprite_palette[usize::from(cidx)];
                    let off = row_off + (dx as usize) * 4;
                    rgba[off..off + 4].copy_from_slice(&c);
                }
            }
        }
    }

    fn render_bullsdrt(&mut self) {
        let rgba = self.fb.rgba_mut();
        for ty in 0..30usize {
            for tx in 0..32usize {
                let raw = self.video_ram[ty * 32 + tx];
                let bank = usize::from(self.bulls_tiles_bank[tx] & 0x0F);
                let code = usize::from(raw & 0x3F) + 0x40 * bank;
                let flip_x = (raw & 0x40) != 0;
                let flip_y = (raw & 0x80) != 0;
                let tile_base = code * 8;
                for py in 0..8usize {
                    let sy = if flip_y { 7 - py } else { py };
                    let (b0, b1) = Self::read_gfx_planes_slice(
                        &self.gfx_rom,
                        self.centipedj_gfx,
                        tile_base + sy,
                    );
                    let dst_row = ((ty * 8 + py) * SCREEN_WIDTH + tx * 8) * 4;
                    for px in 0..8usize {
                        let sx = if flip_x { 7 - px } else { px };
                        let shift = 7 - sx;
                        let pen = usize::from((((b1 >> shift) & 1) << 1) | ((b0 >> shift) & 1));
                        let c = self.playfield_palette[pen];
                        let off = dst_row + px * 4;
                        rgba[off..off + 4].copy_from_slice(&c);
                    }
                }
            }
        }

        let (clip_min_x, clip_max_x) = if self.flip_screen {
            (8i32, SCREEN_WIDTH as i32)
        } else {
            (0i32, (SCREEN_WIDTH - 8) as i32)
        };
        for offs in 0..16usize {
            let pic = self.sprite_ram[offs];
            let code = usize::from(((pic & 0x3E) >> 1) | ((pic & 0x01) << 6))
                | (usize::from(self.bulls_sprites_bank) * 0x20);
            let color = self.sprite_ram[offs + 0x30] & 0x3F;
            let flip_y = (pic & 0x80) != 0;
            let sx_base = i32::from(self.sprite_ram[offs + 0x20]);
            let sy_base = 240 - i32::from(self.sprite_ram[offs + 0x10]);
            let pen_col = [0u8, color & 0x03, (color >> 2) & 0x03, (color >> 4) & 0x03];
            let spr_base = code * 16;

            for py in 0..16i32 {
                let dy = sy_base + py;
                if !(0..SCREEN_HEIGHT as i32).contains(&dy) {
                    continue;
                }
                let src_y = if flip_y { 15 - py } else { py } as usize;
                let (b0, b1) = Self::read_gfx_planes_slice(
                    &self.gfx_rom,
                    self.centipedj_gfx,
                    spr_base + src_y,
                );
                let row_off = (dy as usize) * SCREEN_WIDTH * 4;
                for px in 0..8i32 {
                    let dx = sx_base + px;
                    if dx < clip_min_x || dx >= clip_max_x {
                        continue;
                    }
                    let src_x = (7 - px) as usize;
                    let shift = 7 - src_x;
                    let pen = usize::from((((b1 >> shift) & 1) << 1) | ((b0 >> shift) & 1));
                    if pen == 0 {
                        continue;
                    }
                    let cidx = pen_col[pen];
                    let c = self.sprite_palette[usize::from(cidx)];
                    let off = row_off + (dx as usize) * 4;
                    rgba[off..off + 4].copy_from_slice(&c);
                }
            }
        }
    }

    fn cpu6502_read(&mut self, addr: u16) -> u8 {
        match self.variant {
            BoardVariant::Millipede => {
                let a = addr & 0x7FFF;
                match a {
                    0x0000..=0x03FF => self.work_ram[usize::from(a)],
                    0x0400..=0x040F => {
                        if (a & 0x0F) == 0x08 {
                            self.read_dsw1()
                        } else {
                            self.pokey1.read(a & 0x0F)
                        }
                    }
                    0x0800..=0x080F => {
                        if (a & 0x0F) == 0x08 {
                            self.read_dsw2()
                        } else {
                            self.pokey2.read(a & 0x0F)
                        }
                    }
                    0x1000..=0x13BF => self.video_ram[usize::from(a - 0x1000)],
                    0x13C0..=0x13FF => self.sprite_ram[usize::from(a - 0x13C0)],
                    0x2000 => self.read_milliped_in0(),
                    0x2001 => self.read_milliped_in1(),
                    0x2010 => self.read_milliped_in2(),
                    0x2011 => self.read_milliped_in3(),
                    0x2030 => self.earom.read_data(),
                    0x4000..=0x7FFF => self.prg_rom.get(usize::from(a)).copied().unwrap_or(0xFF),
                    _ => 0xFF,
                }
            }
            BoardVariant::Warlords => {
                let a = addr & 0x7FFF;
                match a {
                    0x0000..=0x03FF => self.work_ram[usize::from(a)],
                    0x0400..=0x07BF => self.video_ram[usize::from(a - 0x0400)],
                    0x07C0..=0x07FF => self.sprite_ram[usize::from(a - 0x07C0)],
                    0x0800 => self.read_dsw1(),
                    0x0801 => self.read_dsw2(),
                    0x0C00 => self.read_warlords_in0(),
                    0x0C01 => self.read_warlords_in1(),
                    0x1000..=0x100F => self.pokey1.read(a & 0x0F),
                    0x5000..=0x7FFF => self.prg_rom.get(usize::from(a)).copied().unwrap_or(0xFF),
                    _ => 0xFF,
                }
            }
            BoardVariant::MazeInvaders => {
                let a = addr & 0x7FFF;
                match a {
                    0x0000..=0x03FF => self.work_ram[usize::from(a)],
                    0x0400..=0x040F => {
                        if (a & 0x0F) == 0x08 {
                            self.read_dsw1()
                        } else {
                            self.pokey1.read(a & 0x0F)
                        }
                    }
                    0x0800..=0x080F => {
                        if (a & 0x0F) == 0x08 {
                            self.read_dsw2()
                        } else {
                            self.pokey2.read(a & 0x0F)
                        }
                    }
                    0x1000..=0x13BF => self.video_ram[usize::from(a - 0x1000)],
                    0x13C0..=0x13FF => self.sprite_ram[usize::from(a - 0x13C0)],
                    0x2000 => self.read_mazeinv_in0(),
                    0x2001 => 0xFF,
                    0x2010 => self.read_mazeinv_in2(),
                    0x2011 => self.read_mazeinv_in3(),
                    0x2020 => self.read_mazeinv_stick(),
                    0x2030 => self.earom.read_data(),
                    0x3000..=0x7FFF => self.prg_rom.get(usize::from(a)).copied().unwrap_or(0xFF),
                    _ => 0xFF,
                }
            }
            BoardVariant::Multipede => {
                let bank_base = usize::from(self.prg_bank & 1) * 0x8000;
                match addr {
                    0x0000..=0x03FF => self.work_ram[usize::from(addr)],
                    0x0400..=0x07FF => {
                        if self.prg_bank == 0 {
                            let p = addr & 0x0F;
                            if p == 0x08 { self.read_dsw1() } else { self.pokey1.read(p) }
                        } else if addr < 0x07C0 {
                            self.video_ram[usize::from(addr - 0x0400)]
                        } else {
                            self.sprite_ram[usize::from(addr - 0x07C0)]
                        }
                    }
                    0x0800..=0x080F => {
                        if (addr & 0x0F) == 0x08 {
                            self.read_dsw2()
                        } else {
                            self.pokey2.read(addr & 0x0F)
                        }
                    }
                    0x1000..=0x13BF => self.video_ram[usize::from(addr - 0x1000)],
                    0x13C0..=0x13FF => self.sprite_ram[usize::from(addr - 0x13C0)],
                    0x1400..=0x140F => {
                        if (addr & 0x0F) == 0x08 {
                            self.read_dsw1()
                        } else {
                            self.pokey1.read(addr & 0x0F)
                        }
                    }
                    0x2000..=0x3FFF if self.prg_bank == 0 => match addr & 0x1FFF {
                        0x0000 => self.read_milliped_in0(),
                        0x0001 => self.read_milliped_in1(),
                        0x0010 => self.read_milliped_in2(),
                        0x0011 => self.read_milliped_in3(),
                        _ => 0xFF,
                    },
                    0xA000 => self.read_milliped_in0(),
                    0xA001 => self.read_milliped_in1(),
                    0xA010 => self.read_milliped_in2(),
                    0xA011 => self.read_milliped_in3(),
                    _ => self
                        .prg_rom
                        .get(bank_base + usize::from(addr & 0x7FFF))
                        .copied()
                        .unwrap_or(0xFF),
                }
            }
            BoardVariant::CentipedeDb => {
                let a = addr & 0x7FFF;
                match a {
                    0x2000..=0x3FFF | 0x6000..=0x7FFF => {
                        self.prg_rom.get(usize::from(a)).copied().unwrap_or(0xFF)
                    }
                    _ => match a & 0x3FFF {
                        0x0000..=0x03FF => self.work_ram[usize::from(a & 0x03FF)],
                        0x0400..=0x07BF => self.video_ram[usize::from((a & 0x3FFF) - 0x0400)],
                        0x07C0..=0x07FF => self.sprite_ram[usize::from((a & 0x3FFF) - 0x07C0)],
                        0x0800 => self.read_dsw1(),
                        0x0801 => self.read_dsw2(),
                        0x0C00 => self.read_centiped_in0(),
                        0x0C01 => self.read_centiped_in1(),
                        0x0C02 => self.read_trackball(1, 0),
                        0x0C03 => self.read_centiped_in3(),
                        0x1000..=0x100F => {
                            if self.ay_addr == 14 {
                                self.next_rand()
                            } else {
                                self.ay.read(self.ay_addr)
                            }
                        }
                        0x1700..=0x173F => self.earom.read_data(),
                        _ => 0xFF,
                    },
                }
            }
            BoardVariant::Caterplr | BoardVariant::Magworm | BoardVariant::CentipedeStd => {
                let a = addr & 0x3FFF;
                match a {
                    0x0000..=0x03FF => self.work_ram[usize::from(a)],
                    0x0400..=0x07BF => self.video_ram[usize::from(a - 0x0400)],
                    0x07C0..=0x07FF => self.sprite_ram[usize::from(a - 0x07C0)],
                    0x0800 => self.read_dsw1(),
                    0x0801 => self.read_dsw2(),
                    0x0C00 => self.read_centiped_in0(),
                    0x0C01 => self.read_centiped_in1(),
                    0x0C02 => self.read_trackball(1, 0),
                    0x0C03 => self.read_centiped_in3(),
                    0x1000..=0x100F => match self.variant {
                        BoardVariant::Caterplr => self.ay.read((a & 0x0F) as u8),
                        BoardVariant::Magworm => self.ay.read(self.ay_addr),
                        _ => self.pokey1.read(a & 0x0F),
                    },
                    0x1700..=0x173F => self.earom.read_data(),
                    0x1780 if self.variant == BoardVariant::Caterplr => self.next_rand(),
                    0x2000..=0x3FFF => self.prg_rom.get(usize::from(a)).copied().unwrap_or(0xFF),
                    _ => 0xFF,
                }
            }
            BoardVariant::BullsEyeDarts => 0xFF,
        }
    }

    fn cpu6502_write(&mut self, addr: u16, val: u8) {
        match self.variant {
            BoardVariant::Millipede => {
                let a = addr & 0x7FFF;
                match a {
                    0x0000..=0x03FF => self.work_ram[usize::from(a)] = val,
                    0x0400..=0x040F => self.pokey1.write(a & 0x0F, val),
                    0x0800..=0x080F => self.pokey2.write(a & 0x0F, val),
                    0x1000..=0x13BF => self.video_ram[usize::from(a - 0x1000)] = val,
                    0x13C0..=0x13FF => self.sprite_ram[usize::from(a - 0x13C0)] = val,
                    0x2480..=0x249F => self.write_milliped_palette(usize::from(a - 0x2480), val),
                    0x2500..=0x2507 => {
                        let bit = (a & 7) as u8;
                        let on = (val & 0x80) != 0;
                        if on {
                            self.out_latch |= 1 << bit;
                        } else {
                            self.out_latch &= !(1 << bit);
                        }
                        match bit {
                            5 => self.dsw_select = !on,
                            6 => self.flip_screen = on,
                            7 => self.control_select = u8::from(on),
                            _ => {}
                        }
                    }
                    0x2600 => self.irq_line = false,
                    0x2680 => {}
                    0x2700 => self.earom.write_control(val),
                    0x2780..=0x27BF => self.earom.write_addr_data((a & 0x3F) as u8, val),
                    _ => {}
                }
            }
            BoardVariant::Warlords => {
                let a = addr & 0x7FFF;
                match a {
                    0x0000..=0x03FF => self.work_ram[usize::from(a)] = val,
                    0x0400..=0x07BF => self.video_ram[usize::from(a - 0x0400)] = val,
                    0x07C0..=0x07FF => self.sprite_ram[usize::from(a - 0x07C0)] = val,
                    0x1000..=0x100F => self.pokey1.write(a & 0x0F, val),
                    0x1800 => self.irq_line = false,
                    0x1C00..=0x1C07 => {
                        let bit = (a & 7) as u8;
                        if (val & 0x80) != 0 {
                            self.out_latch |= 1 << bit;
                        } else {
                            self.out_latch &= !(1 << bit);
                        }
                    }
                    0x4000 => {}
                    _ => {}
                }
            }
            BoardVariant::MazeInvaders => {
                let a = addr & 0x7FFF;
                match a {
                    0x0000..=0x03FF => self.work_ram[usize::from(a)] = val,
                    0x0400..=0x040F => self.pokey1.write(a & 0x0F, val),
                    0x0800..=0x080F => self.pokey2.write(a & 0x0F, val),
                    0x1000..=0x13BF => self.video_ram[usize::from(a - 0x1000)] = val,
                    0x13C0..=0x13FF => self.sprite_ram[usize::from(a - 0x13C0)] = val,
                    0x2480..=0x249F => self.write_mazeinv_palette(usize::from(a - 0x2480), val),
                    0x2500..=0x2507 => {
                        let bit = (a & 7) as u8;
                        let on = (val & 0x80) != 0;
                        if on {
                            self.out_latch |= 1 << bit;
                        } else {
                            self.out_latch &= !(1 << bit);
                        }
                        if bit == 6 {
                            self.flip_screen = on;
                        }
                    }
                    0x2580..=0x2583 => self.control_select = (a & 3) as u8,
                    0x2600 => self.irq_line = false,
                    0x2680 => {}
                    0x2700 => self.earom.write_control(val),
                    0x2780..=0x27BF => self.earom.write_addr_data((a & 0x3F) as u8, val),
                    _ => {}
                }
            }
            BoardVariant::Multipede => match addr {
                0x0000..=0x03FF => self.work_ram[usize::from(addr)] = val,
                0x0400..=0x07FF => {
                    if self.prg_bank == 0 {
                        self.pokey1.write(addr & 0x0F, val);
                    } else if addr < 0x07C0 {
                        self.video_ram[usize::from(addr - 0x0400)] = val;
                    } else {
                        self.sprite_ram[usize::from(addr - 0x07C0)] = val;
                    }
                }
                0x0800..=0x080F => self.pokey2.write(addr & 0x0F, val),
                0x1000..=0x13BF => self.video_ram[usize::from(addr - 0x1000)] = val,
                0x13C0..=0x13FF => self.sprite_ram[usize::from(addr - 0x13C0)] = val,
                0x1400..=0x140F => self.pokey1.write(addr & 0x0F, val),
                0x2480..=0x249F | 0xA480..=0xA49F => {
                    self.write_milliped_palette(usize::from(addr & 0x1F), val);
                }
                0x2500..=0x2507 | 0xA500..=0xA507 => {
                    let bit = (addr & 7) as u8;
                    let on = (val & 0x80) != 0;
                    match bit {
                        5 => self.dsw_select = !on,
                        6 => self.flip_screen = on,
                        7 => self.control_select = u8::from(on),
                        _ => {}
                    }
                }
                0x2600 | 0xA600 => self.irq_line = false,
                0xD000..=0xD7FF => {
                    self.gfx_bank = (self.prg_bank & 1) | ((val >> 6) & 2);
                }
                0xD800..=0xDFFF => {
                    self.prg_bank = if (val & 0x80) != 0 { 1 } else { 0 };
                    self.gfx_bank = (self.prg_bank & 1) | (self.gfx_bank & 2);
                }
                _ => {}
            },
            BoardVariant::CentipedeDb
            | BoardVariant::Caterplr
            | BoardVariant::Magworm
            | BoardVariant::CentipedeStd => {
                let a = addr & 0x3FFF;
                match a {
                    0x0000..=0x03FF => self.work_ram[usize::from(a)] = val,
                    0x0400..=0x07BF => self.video_ram[usize::from(a - 0x0400)] = val,
                    0x07C0..=0x07FF => self.sprite_ram[usize::from(a - 0x07C0)] = val,
                    0x1000..=0x100F => match self.variant {
                        BoardVariant::CentipedeDb => {
                            if (a & 1) == 0 {
                                self.ay_addr = val & 0x0F;
                            } else {
                                self.ay.write(self.ay_addr, val);
                            }
                        }
                        BoardVariant::Caterplr => self.ay.write((a & 0x0F) as u8, val),
                        BoardVariant::Magworm => {
                            if (a & 2) == 0 {
                                self.ay_addr = val & 0x0F;
                            } else {
                                self.ay.write(self.ay_addr, val);
                            }
                        }
                        _ => self.pokey1.write(a & 0x0F, val),
                    },
                    0x1400..=0x140F => self.write_centiped_palette(usize::from(a & 0x0F), val),
                    0x1600..=0x163F => self.earom.write_addr_data((a & 0x3F) as u8, val),
                    0x1680 => self.earom.write_control(val),
                    0x1800 => self.irq_line = false,
                    0x1C00..=0x1C07 => {
                        let bit = (a & 7) as u8;
                        let on = (val & 0x80) != 0;
                        if on {
                            self.out_latch |= 1 << bit;
                        } else {
                            self.out_latch &= !(1 << bit);
                        }
                        if bit == 7 {
                            self.flip_screen = on;
                        }
                    }
                    0x2400 => {
                        self.track_pos = [0; 4];
                        self.track_old = [0; 4];
                    }
                    _ => {}
                }
            }
            BoardVariant::BullsEyeDarts => {}
        }
    }

    fn s2650_read(&mut self, addr: u16) -> u8 {
        let a = addr & 0x7FFF;
        match a {
            0x0000..=0x0FFF => self.prg_rom.get(usize::from(a)).copied().unwrap_or(0xFF),
            0x2000..=0x2FFF => {
                self.prg_rom.get(0x1000 + usize::from(a - 0x2000)).copied().unwrap_or(0xFF)
            }
            0x4000..=0x4FFF => {
                self.prg_rom.get(0x2000 + usize::from(a - 0x4000)).copied().unwrap_or(0xFF)
            }
            0x6000..=0x6FFF => {
                self.prg_rom.get(0x3000 + usize::from(a - 0x6000)).copied().unwrap_or(0xFF)
            }
            _ => match a & 0x1FFF {
                0x1000 => self.read_dsw1(),
                0x1080 => self.read_centiped_in0(),
                0x1081 => self.read_centiped_in1(),
                0x1082 => self.read_trackball(1, 0),
                0x1200..=0x123F => self.earom.read_data(),
                0x1300 => self.read_dsw2(),
                0x1BC0..=0x1BFF => self.sprite_ram[usize::from((a & 0x1FFF) - 0x1BC0)],
                0x1C00..=0x1FFF => self.work_ram[usize::from((a & 0x1FFF) - 0x1C00)],
                _ => 0xFF,
            },
        }
    }

    fn s2650_write(&mut self, addr: u16, val: u8) {
        let a = addr & 0x1FFF;
        match a {
            0x1200..=0x123F => self.earom.write_addr_data((a & 0x3F) as u8, val),
            0x1280 => self.earom.write_control(val),
            0x1400..=0x140F => self.write_centiped_palette(usize::from(a & 0x0F), val),
            0x1480..=0x1487 => {
                if (a & 7) == 7 {
                    self.flip_screen = (val & 0x80) != 0;
                }
            }
            0x1800..=0x1BBF => self.video_ram[usize::from(a - 0x1800)] = val,
            0x1BC0..=0x1BFF => self.sprite_ram[usize::from(a - 0x1BC0)] = val,
            0x1C00..=0x1FFF => self.work_ram[usize::from(a - 0x1C00)] = val,
            _ => {}
        }
    }

    fn tick_ay(&mut self, cpu_cycles: u32, render_audio: bool) {
        step_ay(&mut self.ay, &mut self.ay_accum, cpu_cycles, render_audio, &mut self.ay_buf);
    }
}

struct CentipedExt6502Bus<'a> {
    drv: &'a mut CentipedExtDriver,
}

impl Bus6502 for CentipedExt6502Bus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        self.drv.cpu6502_read(addr)
    }

    fn write(&mut self, addr: u16, val: u8) {
        self.drv.cpu6502_write(addr, val);
    }

    fn nmi(&mut self) -> bool {
        false
    }

    fn irq(&mut self) -> bool {
        self.drv.irq_line
    }
}

struct BullsdrtBus<'a> {
    drv: &'a mut CentipedExtDriver,
}

impl S2650Bus for BullsdrtBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        self.drv.s2650_read(addr)
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        self.drv.s2650_write(addr, val);
    }

    fn read_ctrl(&mut self, _at: u64) -> u8 {
        0xFF
    }

    fn write_ctrl(&mut self, _val: u8, _at: u64) {}

    fn read_data(&mut self, _at: u64) -> u8 {
        let pc = self.drv.s2650.pc;
        if pc == 0x0033 || pc == 0x6B19 { 0x01 } else { 0x00 }
    }

    fn write_data(&mut self, val: u8, at: u64) {
        self.drv.sn.write(val, at);
    }

    fn read_ext(&mut self, _port: u8, _at: u64) -> u8 {
        0xFF
    }

    fn write_ext(&mut self, port: u8, val: u8, _at: u64) {
        if port == 0x00 {
            self.drv.bulls_sprites_bank = val;
        } else if (0x20..=0x3F).contains(&port) {
            self.drv.bulls_tiles_bank[usize::from(port - 0x20)] = val;
        }
    }

    fn sense(&mut self, _at: u64) -> bool {
        self.drv.scanline >= SCREEN_HEIGHT as u16
    }
}

/// Registry constructor for [`CentipedExtDriver`].
///
/// # Errors
/// Returns an error string if required ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(CentipedExtDriver::new(rom_set, config)?))
}

impl ArcadeDriver for CentipedExtDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        match self.variant {
            BoardVariant::Millipede => {
                "Atari Millipede (MOS 6502 @ 1.512 MHz, 2x POKEY, ER2055, Trackball, 256x240 Rotate270)"
            }
            BoardVariant::Warlords => {
                "Atari Warlords (MOS 6502 @ 1.512 MHz, POKEY 4P Paddles, 256x240 Horizontal)"
            }
            BoardVariant::MazeInvaders => {
                "Atari Maze Invaders (MOS 6502 @ 1.512 MHz, 2x POKEY, ER2055, 256x240 Rotate270)"
            }
            BoardVariant::BullsEyeDarts => {
                "Bulls Eye Darts (Signetics S2650 @ 1.512 MHz, SN76489, ER2055, 256x240 Rotate270)"
            }
            _ => "Atari Centipede Extended (MOS 6502 @ 1.512 MHz, POKEY/AY, ER2055, 256x240 Rotate270)",
        }
        .to_string()
    }

    fn reset(&mut self) {
        self.work_ram.fill(0);
        self.video_ram.fill(0);
        self.sprite_ram.fill(0);
        self.palette_ram.fill(0xFF);
        self.bulls_tiles_bank.fill(0);
        self.bulls_sprites_bank = 0;
        self.rebuild_palette();
        self.out_latch = 0;
        self.flip_screen = false;
        self.dsw_select = false;
        self.control_select = 0;
        self.gfx_bank = 0;
        self.prg_bank = 0;
        self.rand_lfsr = 0xACE1;
        self.earom.reset_control();
        self.earom.write_control(0);
        self.scanline = 0;
        self.irq_line = false;
        self.track_pos = [0; 4];
        self.track_old = [0; 4];
        self.track_sign = [0; 4];
        self.track_frac_x = 0;
        self.track_frac_y = 0;
        self.pending_dx = 0;
        self.pending_dy = 0;
        self.paddle_pos = [116.0; 4];
        self.pokey1.reset();
        self.pokey2.reset();
        for p in 0..4 {
            self.pokey1.set_pot(p, 116);
        }
        self.ay = Ym2149::ay38910();
        self.ay_addr = 0;
        self.ay_accum = 0;
        self.sn = Sn76489::new(SnKind::Ti);
        self.sn_cycles = 0;
        self.cpu.reset();
        self.s2650.reset();
        self.fb.clear([0, 0, 0, 0xFF]);
        self.mixer.reset();
        self.frame_count = 0;
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.input = *input;
        self.prepare_analog_frame();
        self.pokey1.clear_audio();
        self.pokey2.clear_audio();
        self.ay_buf.clear();
        self.sn.clear();

        let speed_pct = u64::from(self.config.cpu_speed_percent.clamp(50, 400));
        let frame_cycles = ((u64::from(CYCLES_PER_FRAME) * speed_pct) / 100) as u32;
        let mut remaining_track_slices = 4i32;

        if self.variant == BoardVariant::BullsEyeDarts {
            let start = self.s2650.cycles() / u64::from(frame_cycles) * u64::from(frame_cycles);
            for line in 0..TOTAL_SCANLINES {
                self.scanline = line;
                if (line & 63) == 0 {
                    self.step_trackball_slice(remaining_track_slices);
                    remaining_track_slices -= 1;
                }
                let target = ((u32::from(line) + 1) * frame_cycles) / u32::from(TOTAL_SCANLINES);
                let desired = start + u64::from(target);
                let mut cpu = std::mem::replace(&mut self.s2650, S2650Cpu::new());
                {
                    let mut bus = BullsdrtBus { drv: self };
                    cpu.run(&mut bus, desired);
                }
                self.sn_cycles = cpu.cycles();
                self.s2650 = cpu;
            }
            self.sn.run_to(self.sn_cycles);
        } else {
            let frame_start = self.cpu.cycles() / u64::from(frame_cycles) * u64::from(frame_cycles);
            let dual_pokey = matches!(
                self.variant,
                BoardVariant::Millipede | BoardVariant::MazeInvaders | BoardVariant::Multipede
            );
            let uses_ay = matches!(
                self.variant,
                BoardVariant::CentipedeDb | BoardVariant::Caterplr | BoardVariant::Magworm
            );

            for line in 0..TOTAL_SCANLINES {
                self.scanline = line;
                if (line & 63) == 0 {
                    self.step_trackball_slice(remaining_track_slices);
                    remaining_track_slices -= 1;
                }
                if (line & 15) == 0 && (line & 16) != 0 {
                    let prev = line.wrapping_sub(1);
                    self.irq_line = (prev & 32) != 0;
                }

                let target = ((u32::from(line) + 1) * frame_cycles) / u32::from(TOTAL_SCANLINES);
                let desired = frame_start + u64::from(target);

                let mut cpu = std::mem::replace(&mut self.cpu, Cpu6502::new(Cpu6502Variant::Nmos));
                let slice_start = cpu.cycles();
                {
                    let mut bus = CentipedExt6502Bus { drv: self };
                    while cpu.cycles() < desired {
                        cpu.step(&mut bus);
                    }
                }
                let ran = (cpu.cycles() - slice_start) as u32;
                self.cpu = cpu;

                if ran > 0 {
                    if uses_ay {
                        self.tick_ay(ran, render_audio);
                    } else {
                        self.pokey1.tick(ran);
                        if dual_pokey {
                            self.pokey2.tick(ran);
                        }
                    }
                }
            }
        }

        if render_video {
            self.render_frame();
        }
        if render_audio {
            self.mixer.begin_frame(SAMPLES_PER_FRAME);
            match self.variant {
                BoardVariant::Millipede | BoardVariant::MazeInvaders | BoardVariant::Multipede => {
                    self.mixer.mix_resampled_mono(self.pokey1.audio(), route(0.50, POKEY));
                    self.mixer.mix_resampled_mono(self.pokey2.audio(), route(0.50, POKEY));
                }
                BoardVariant::CentipedeDb | BoardVariant::Caterplr | BoardVariant::Magworm => {
                    self.mixer.mix_resampled_mono(&self.ay_buf, 256);
                }
                BoardVariant::BullsEyeDarts => {
                    self.mixer.mix_resampled_mono(self.sn.samples(), 256);
                }
                BoardVariant::Warlords | BoardVariant::CentipedeStd => {
                    let warlords = self.variant == BoardVariant::Warlords;
                    let gain =
                        if warlords { route(1.0, POKEY) } else { route(0.50, POKEY_CENTIPEDE) };
                    self.mixer.mix_resampled_mono(self.pokey1.audio(), gain);
                }
            }
            let _ = self.mixer.finish_frame(false);
        } else {
            self.mixer.begin_frame(0);
            let _ = self.mixer.finish_frame(false);
        }
        self.frame_count += 1;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn fast_boot_frames(&self) -> usize {
        30
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram)
    }

    fn nvram(&self) -> Option<&[u8]> {
        if self.variant == BoardVariant::Warlords { None } else { Some(self.earom.as_slice()) }
    }

    fn load_nvram(&mut self, data: &[u8]) {
        if self.variant != BoardVariant::Warlords {
            self.earom.load_slice(data);
        }
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"CNTX", 1, |io, _| {
            self.cpu.state(io);
            self.s2650.state(io);
            self.pokey1.state(io);
            self.pokey2.state(io);
            self.ay.state(io);
            self.ay_addr.state(io);
            self.ay_accum.state(io);
            self.sn.state(io);
            self.sn_cycles.state(io);
            self.work_ram.state(io);
            self.video_ram.state(io);
            self.sprite_ram.state(io);
            self.palette_ram.state(io);
            self.bulls_tiles_bank.state(io);
            self.bulls_sprites_bank.state(io);
            self.out_latch.state(io);
            self.flip_screen.state(io);
            self.dsw_select.state(io);
            self.control_select.state(io);
            self.gfx_bank.state(io);
            self.prg_bank.state(io);
            self.rand_lfsr.state(io);
            self.earom.state(io);
            self.scanline.state(io);
            self.irq_line.state(io);
            self.track_pos.state(io);
            self.track_old.state(io);
            self.track_sign.state(io);
            self.track_frac_x.state(io);
            self.track_frac_y.state(io);
            self.pending_dx.state(io);
            self.pending_dy.state(io);
            self.paddle_pos.state(io);
            self.mixer.state(io);
            self.frame_count.state(io);
        });
        if io.loading() {
            self.rebuild_palette();
            self.render_frame();
        }
    }
}

/// Runs the AY-3-8910 (clocked like the 6502, `12.096 MHz / 8`, `centiped.cpp`) for `cpu_cycles`,
/// one native sample a step of `AY_CLOCKS_PER_STEP` input clocks.
fn step_ay(
    ay: &mut Ym2149,
    accum: &mut u32,
    cpu_cycles: u32,
    render_audio: bool,
    buf: &mut Vec<i16>,
) {
    let step = u32::from(AY_CLOCKS_PER_STEP);
    *accum += cpu_cycles;
    while *accum >= step {
        *accum -= step;
        // `Ym2149::clock` is one input clock; a step is `step` of them.
        ay.clock_many(step);
        if render_audio {
            let s = (ay.output() * 24_000.0).round().clamp(-32_768.0, 32_767.0) as i16;
            buf.push(s);
        }
    }
}

#[cfg(test)]
mod ay_tests {
    use super::{Ym2149, step_ay};

    #[test]
    fn ay_tone_has_the_data_sheet_pitch() {
        // Tone period 256 at 1.512 MHz: 1_512_000 / (16 * 256) = 369 Hz.
        let mut ay = Ym2149::ay38910();
        for (reg, val) in [(0u8, 0x00u8), (1, 0x01), (7, 0x3E), (8, 0x0F)] {
            ay.write(reg, val);
        }
        let (mut accum, mut buf) = (0, Vec::new());
        step_ay(&mut ay, &mut accum, 1_512_000, true, &mut buf);
        let low = buf.iter().copied().min().unwrap_or(0);
        let high = buf.iter().copied().max().unwrap_or(0);
        let mid = (i32::from(low) + i32::from(high)) / 2;
        let rising =
            buf.windows(2).filter(|w| i32::from(w[0]) < mid && i32::from(w[1]) >= mid).count();
        assert!((364..=374).contains(&rising), "{rising} rising edges in one second");
    }
}
