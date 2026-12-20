//! Tehkan Bomb Jack and Sega Calorie Kun arcade board driver
//! (`bombjack`, `bombjack2`, `bombjackt`, `bombjackbl`, `calorie`, `calorieb`).
//!
//! Hardware overview (from audited MAME `mame0289` BSD-3-Clause `src/mame/tecmo/bombjack.cpp`):
//! - Main CPU: Zilog Z80 @ 4.0 MHz (`67,584` T-states per 59.1856 Hz frame).
//!   - `bombjack`: VBlank NMI gated by `$B000` bit 0.
//!   - `calorie`: Sega `317-0004` encrypted Z80 (`crate::sega16::crypt315`), VBlank IRQ.
//!   - `calorieb`: unencrypted Z80 with split M1 opcode/data ROM banks, VBlank IRQ.
//! - Sound CPU: Zilog Z80 @ 3.0 MHz (`12 MHz / 4`), VBlank NMI (`bombjack`) or VBlank IRQ (`calorie`).
//! - Audio: 3x AY-3-8910 (`bombjack`) / YM2149 (`calorie`) @ 1.5 MHz (`12 MHz / 8`),
//!   DC-blocked and mixed via `cab_sched::AudioMixer`.
//! - Video: `256 x 224` visible (`y = 16..240`, `ROT90` on Bomb Jack, `ROT0` on Calorie Kun),
//!   ROM-mapped 16x16 3bpp BG tilemap (`bgmaps`), 32x32 8x8 3bpp FG tilemap, 24 hardware
//!   16x16/32x32 3bpp sprites, 128-entry `xBGR_444` palette.
#![forbid(unsafe_code)]

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{route, ssg};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_state::{StateIo, Stateful};
use forge_ym2149::Ym2149;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{
    DcBlocker, DecodedGfx, SoundLatch, X_OFF_8, X_OFF_16_TECMO, Y_OFF_8, Y_OFF_16_TECMO,
    dip_override, draw_tile, rgb444_xbgr, rgn_frac,
};
use crate::sega16::crypt315::decode_sega_z80;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Bomb Jack / Calorie Kun hardware.
pub const DRIVER_ID: &str = "bombjack";

/// Visible framebuffer width in pixels.
const SCREEN_WIDTH: usize = 256;
/// Visible framebuffer height in pixels.
const SCREEN_HEIGHT: usize = 224;
/// Vertical visible offset (`VBEND = 16`).
const VIS_Y_OFFSET: i32 = 16;
/// Vertical blank start (`VBSTART = 240`).
const VBSTART: i32 = 240;

/// Exact main Z80 T-states per frame (`4 MHz * (384 * 264) / 6 MHz = 67,584`).
const MAIN_CYCLES_PER_FRAME: u64 = 67_584;
/// Exact sound Z80 T-states per frame (`3 MHz * (384 * 264) / 6 MHz = 50,688`).
const SOUND_CYCLES_PER_FRAME: u64 = 50_688;
/// Sound Z80 clock in Hz (`12 MHz / 4`).
const SOUND_CLOCK_HZ: u64 = 3_000_000;
/// AY-3-8910 / YM2149 input clock in Hz (`12 MHz / 8`).
const AY_CLOCK_HZ: u64 = 1_500_000;
/// Interleave slices per frame.
const SLICES_PER_FRAME: usize = 24;

/// 32x32 3bpp sprite X bit offsets.
const X_OFF_32: [usize; 32] = [
    0, 1, 2, 3, 4, 5, 6, 7, 64, 65, 66, 67, 68, 69, 70, 71, 256, 257, 258, 259, 260, 261, 262, 263,
    320, 321, 322, 323, 324, 325, 326, 327,
];

/// 32x32 3bpp sprite Y bit offsets.
const Y_OFF_32: [usize; 32] = [
    0, 8, 16, 24, 32, 40, 48, 56, 128, 136, 144, 152, 160, 168, 176, 184, 512, 520, 528, 536, 544,
    552, 560, 568, 640, 648, 656, 664, 672, 680, 688, 696,
];

/// Hardware board sub-variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Variant {
    BombJack,
    Calorie,
    CalorieBootleg,
}

/// Constructs a boxed [`BombJackBoard`] driver instance.
///
/// # Errors
/// Returns an error string if required ROM regions are missing.
pub fn create_driver(
    roms: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(BombJackBoard::new(roms, config)?))
}

/// Tehkan Bomb Jack / Sega Calorie Kun arcade board implementation.
pub struct BombJackBoard {
    rom_set: &'static RomSetDesc,
    config: DriverConfig,
    variant: Variant,

    // Immutable ROM and decoded graphics
    main_rom: Vec<u8>,
    opcode_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    bg_maps: Vec<u8>,
    fg_gfx: DecodedGfx,
    bg_gfx: DecodedGfx,
    spr16_gfx: DecodedGfx,
    spr32_gfx: DecodedGfx,

    // CPUs
    main_cpu: Z80Cpu,
    audio_cpu: Z80Cpu,

    // Volatile RAM
    main_ram: [u8; 0x1000],
    video_ram: [u8; 0x0400],
    color_ram: [u8; 0x0400],
    sprite_ram: [u8; 0x0080],
    sprite_ctrl: [u8; 2],
    palette_ram: [u8; 0x0100],
    palette: [[u8; 4]; 128],
    audio_ram: [u8; 0x0800],

    // Control latches
    bg_image: u8,
    flip_screen: bool,
    nmi_on: bool,
    main_nmi_pending: bool,
    main_irq_pending: bool,
    audio_nmi_pending: bool,
    audio_irq_pending: bool,
    sound_latch: SoundLatch,

    // 3x AY-3-8910 / YM2149 audio chips
    ay: [Ym2149; 3],
    ay_addr: [u8; 3],
    ay_cycle_accum: u64,
    audio_sample_accum: u64,
    dc_blocker: DcBlocker,
    mono_scratch: Vec<i16>,

    // Input and output buffers
    input: FrameInput,
    framebuffer: Framebuffer,
    audio_mixer: AudioMixer,
    frame_count: u64,
}

impl BombJackBoard {
    /// Creates a new Bomb Jack / Calorie Kun board from loaded ROMs and configuration.
    ///
    /// # Errors
    /// Returns an error if required ROM regions are missing.
    pub fn new(roms: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let variant = match roms.desc.shortname {
            "calorie" => Variant::Calorie,
            "calorieb" => Variant::CalorieBootleg,
            _ => Variant::BombJack,
        };

        let raw_main = roms.require_region("maincpu")?;
        let raw_audio = roms.require_region("audiocpu")?;
        let raw_fg = roms.require_region("fgtiles")?;
        let raw_bg = roms.require_region("bgtiles")?;
        let raw_bgmaps = roms.require_region("bgmaps")?;
        let raw_spr = roms.require_region("sprites")?;

        let mut main_rom = vec![0xFFu8; 0x10000];
        let mut opcode_rom = Vec::new();
        match variant {
            Variant::BombJack => {
                let len = raw_main.len().min(0x10000);
                main_rom[..len].copy_from_slice(&raw_main[..len]);
            }
            Variant::Calorie => {
                let len = raw_main.len().min(0xC000);
                main_rom[..len].copy_from_slice(&raw_main[..len]);
                // The 317-0004 encrypts data reads as well as opcodes in $0000-$7FFF.
                let (ops, data) =
                    decode_sega_z80("sega_317_0004", &main_rom[..0x8000], 0x8000, 0, 0);
                opcode_rom = ops;
                main_rom[..data.len().min(0x8000)].copy_from_slice(&data[..data.len().min(0x8000)]);
            }
            Variant::CalorieBootleg => {
                // In `roms.rs`, `12.bin` (0x8000) is at 0x10000..0x18000 and `13.bin` (0x8000)
                // is at 0x18000..0x20000, with `epr10074.1m` at 0x08000..0x0C000.
                // First half of each chip is the M1 opcode table; second half is data at 0x0000/0x4000.
                opcode_rom = vec![0xFFu8; 0x8000];
                if raw_main.len() >= 0x20000 {
                    opcode_rom[0x0000..0x4000].copy_from_slice(&raw_main[0x10000..0x14000]);
                    opcode_rom[0x4000..0x8000].copy_from_slice(&raw_main[0x18000..0x1C000]);
                    main_rom[0x0000..0x4000].copy_from_slice(&raw_main[0x14000..0x18000]);
                    main_rom[0x4000..0x8000].copy_from_slice(&raw_main[0x1C000..0x20000]);
                    main_rom[0x8000..0xC000].copy_from_slice(&raw_main[0x08000..0x0C000]);
                }
            }
        }

        let mut audio_rom = vec![0xFFu8; 0x4000];
        let alen = raw_audio.len().min(0x4000);
        audio_rom[..alen].copy_from_slice(&raw_audio[..alen]);

        let mut bg_maps = vec![0u8; 0x2000];
        let mlen = raw_bgmaps.len().min(0x2000);
        bg_maps[..mlen].copy_from_slice(&raw_bgmaps[..mlen]);

        // Decode 3bpp planar graphics matching MAME `layout_8x8`, `layout_16x16`, `layout_32x32`.
        let fg_planes = [0, rgn_frac(raw_fg.len(), 1, 3), rgn_frac(raw_fg.len(), 2, 3)];
        let fg_count = (raw_fg.len() / 3) / 8;
        let fg_gfx = DecodedGfx::decode(raw_fg, &fg_planes, &X_OFF_8, &Y_OFF_8, 64, fg_count);

        let bg_planes = [0, rgn_frac(raw_bg.len(), 1, 3), rgn_frac(raw_bg.len(), 2, 3)];
        let bg_count = (raw_bg.len() / 3) / 32;
        let bg_gfx = DecodedGfx::decode(
            raw_bg,
            &bg_planes,
            &X_OFF_16_TECMO,
            &Y_OFF_16_TECMO,
            32 * 8,
            bg_count,
        );

        let spr_planes = [0, rgn_frac(raw_spr.len(), 1, 3), rgn_frac(raw_spr.len(), 2, 3)];
        let spr16_count = (raw_spr.len() / 3) / 32;
        let spr16_gfx = DecodedGfx::decode(
            raw_spr,
            &spr_planes,
            &X_OFF_16_TECMO,
            &Y_OFF_16_TECMO,
            32 * 8,
            spr16_count,
        );
        let spr32_count = (raw_spr.len() / 3) / 128;
        let spr32_gfx =
            DecodedGfx::decode(raw_spr, &spr_planes, &X_OFF_32, &Y_OFF_32, 128 * 8, spr32_count);

        let mut board = Self {
            rom_set: roms.desc,
            config: *config,
            variant,
            main_rom,
            opcode_rom,
            audio_rom,
            bg_maps,
            fg_gfx,
            bg_gfx,
            spr16_gfx,
            spr32_gfx,
            main_cpu: crate::z80::power_on(),
            audio_cpu: crate::z80::power_on(),
            main_ram: [0; 0x1000],
            video_ram: [0; 0x0400],
            color_ram: [0; 0x0400],
            sprite_ram: [0; 0x0080],
            sprite_ctrl: [0; 2],
            palette_ram: [0; 0x0100],
            palette: [[0, 0, 0, 0xFF]; 128],
            audio_ram: [0; 0x0800],
            bg_image: 0,
            flip_screen: false,
            nmi_on: false,
            main_nmi_pending: false,
            main_irq_pending: false,
            audio_nmi_pending: false,
            audio_irq_pending: false,
            sound_latch: SoundLatch::default(),
            ay: [Ym2149::ay38910(), Ym2149::ay38910(), Ym2149::ay38910()],
            ay_addr: [0; 3],
            ay_cycle_accum: 0,
            audio_sample_accum: 0,
            dc_blocker: DcBlocker::default(),
            mono_scratch: Vec::with_capacity(800),
            input: FrameInput::default(),
            framebuffer: Framebuffer::new(SCREEN_WIDTH as u32, SCREEN_HEIGHT as u32),
            audio_mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            frame_count: 0,
        };
        board.reset();
        Ok(board)
    }

    fn is_calorie(&self) -> bool {
        !matches!(self.variant, Variant::BombJack)
    }

    fn rebuild_palette(&mut self) {
        for i in 0..128 {
            let lo = self.palette_ram[i * 2];
            let hi = self.palette_ram[i * 2 + 1];
            self.palette[i] = rgb444_xbgr(hi, lo);
        }
    }

    fn write_palette(&mut self, offset: usize, val: u8) {
        let idx = offset & 0xFF;
        self.palette_ram[idx] = val;
        let entry = idx >> 1;
        self.palette[entry] =
            rgb444_xbgr(self.palette_ram[entry * 2 + 1], self.palette_ram[entry * 2]);
    }

    fn read_pad(&self, player: usize) -> u8 {
        let p = self.input.pads[player];
        let mut v = 0u8;
        if self.is_calorie() {
            if p.has(ArcadePad::UP) {
                v |= 0x01;
            }
            if p.has(ArcadePad::DOWN) {
                v |= 0x02;
            }
            if p.has(ArcadePad::LEFT) {
                v |= 0x04;
            }
            if p.has(ArcadePad::RIGHT) {
                v |= 0x08;
            }
            if p.has(ArcadePad::BTN1) {
                v |= 0x10;
            }
            if p.has(ArcadePad::BTN2) {
                v |= 0x20;
            }
        } else {
            if p.has(ArcadePad::RIGHT) {
                v |= 0x01;
            }
            if p.has(ArcadePad::LEFT) {
                v |= 0x02;
            }
            if p.has(ArcadePad::UP) {
                v |= 0x04;
            }
            if p.has(ArcadePad::DOWN) {
                v |= 0x08;
            }
            if p.has(ArcadePad::BTN1) {
                v |= 0x10;
            }
        }
        v
    }

    fn read_system(&self) -> u8 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        if self.is_calorie() {
            let mut v = 0u8;
            if p1.has(ArcadePad::START) {
                v |= 0x01;
            }
            if p2.has(ArcadePad::START) {
                v |= 0x02;
            }
            if p1.has(ArcadePad::COIN) {
                v |= 0x04;
            }
            if p2.has(ArcadePad::COIN) {
                v |= 0x08;
            }
            v
        } else {
            // Bits 4..7 are active-low unused -> high (0xF0).
            let mut v = 0xF0u8;
            if p1.has(ArcadePad::COIN) {
                v |= 0x01;
            }
            if p2.has(ArcadePad::COIN) {
                v |= 0x02;
            }
            if p1.has(ArcadePad::START) {
                v |= 0x04;
            }
            if p2.has(ArcadePad::START) {
                v |= 0x08;
            }
            v
        }
    }

    fn read_sw1(&self) -> u8 {
        let def = if self.is_calorie() {
            // Calorie: Upright (0x10), Demo Sounds On (0x20), 3 lives (0x00), 1C/1C (0x00).
            0x30
        } else {
            // Bomb Jack: Upright (0x40), Demo Sounds On (0x80), 3 lives (0x00), 1C/1C (0x00).
            0xC0
        };
        dip_override(self.input.dip_a, self.config.dip_a, def)
    }

    fn read_sw2(&self) -> u8 {
        let def = if self.is_calorie() {
            let diff = match self.config.difficulty {
                Difficulty::Easiest | Difficulty::Easy => 0x00,
                Difficulty::Default | Difficulty::Normal => 0x20,
                Difficulty::Hard => 0x10,
                Difficulty::Hardest => 0x38,
            };
            0x40 | diff
        } else {
            match self.config.difficulty {
                Difficulty::Easiest | Difficulty::Easy => 0x20,
                Difficulty::Default | Difficulty::Normal => 0x08,
                Difficulty::Hard => 0x50,
                Difficulty::Hardest => 0x78,
            }
        };
        dip_override(self.input.dip_b, self.config.dip_b, def)
    }

    fn program_read(&mut self, offset: u16) -> u8 {
        match offset {
            0x0000..=0x0FFF => self.main_ram[usize::from(offset)],
            0x1000..=0x13FF => self.video_ram[usize::from(offset - 0x1000)],
            0x1400..=0x17FF => self.color_ram[usize::from(offset - 0x1400)],
            0x1C00..=0x1DFF => self.palette_ram[usize::from(offset & 0xFF)],
            0x3000..=0x37FF => match offset & 7 {
                0 => self.read_pad(0),
                1 => self.read_pad(1),
                2 => self.read_system(),
                4 => self.read_sw1(),
                5 => self.read_sw2(),
                _ => 0xFF,
            },
            _ => 0xFF,
        }
    }

    fn program_write(&mut self, offset: u16, val: u8) {
        match offset {
            0x0000..=0x0FFF => self.main_ram[usize::from(offset)] = val,
            0x1000..=0x13FF => self.video_ram[usize::from(offset - 0x1000)] = val,
            0x1400..=0x17FF => self.color_ram[usize::from(offset - 0x1400)] = val,
            0x1800..=0x19FF => self.sprite_ram[usize::from(offset & 0x7F)] = val,
            0x1A00..=0x1BFF => {
                if !self.is_calorie() {
                    self.sprite_ctrl[usize::from(offset & 1)] = val & 0x0F;
                }
            }
            0x1C00..=0x1DFF => self.write_palette(usize::from(offset & 0xFF), val),
            0x1E00..=0x1FFF => self.bg_image = val & 0x1F,
            0x3000..=0x37FF => match offset & 7 {
                0 if !self.is_calorie() => {
                    self.nmi_on = (val & 1) != 0;
                    if !self.nmi_on {
                        self.main_nmi_pending = false;
                    }
                }
                4 => self.flip_screen = (val & 1) != 0,
                _ => {}
            },
            0x3800..=0x3FFF => self.sound_latch.write(val),
            _ => {}
        }
    }

    fn step_ay_audio(&mut self, sound_cycles: u64, render_audio: bool) {
        self.audio_sample_accum += sound_cycles * u64::from(DEFAULT_SAMPLE_RATE);
        let samples = (self.audio_sample_accum / SOUND_CLOCK_HZ) as usize;
        self.audio_sample_accum %= SOUND_CLOCK_HZ;

        let total_num = sound_cycles * AY_CLOCK_HZ + self.ay_cycle_accum;
        let total_ay = total_num / SOUND_CLOCK_HZ;
        self.ay_cycle_accum = total_num % SOUND_CLOCK_HZ;

        if samples == 0 || !render_audio {
            if total_ay > 0 {
                for chip in &mut self.ay {
                    chip.clock_many(total_ay as u32);
                }
            }
            return;
        }

        let per_sample = total_ay / (samples as u64);
        let mut rem = total_ay % (samples as u64);
        for _ in 0..samples {
            let step = per_sample + u64::from(rem > 0);
            rem = rem.saturating_sub(1);
            if step > 0 {
                for chip in &mut self.ay {
                    chip.clock_many(step as u32);
                }
            }
            let sum = self.ay[0].output() + self.ay[1].output() + self.ay[2].output();
            let raw = (sum * 3_200.0).clamp(f32::from(i16::MIN), f32::from(i16::MAX)) as i16;
            self.mono_scratch.push(self.dc_blocker.process(raw));
        }
    }

    fn render_frame(&mut self) {
        let bg_color = self.palette[0];
        self.framebuffer.clear(bg_color);
        let flip = self.flip_screen;
        let calorie = self.is_calorie();
        let sprite_ctrl = self.sprite_ctrl;
        let rgba = self.framebuffer.rgba_mut();

        // 1. Background image tilemap (16x16 grid of 16x16 tiles, gated by bg_image bit 4)
        if (self.bg_image & 0x10) != 0 {
            let map_base = usize::from(self.bg_image & 0x0F) << 9;
            for ty in 0..16usize {
                for tx in 0..16usize {
                    let tile_idx = map_base + ty * 16 + tx;
                    let raw_code = self.bg_maps[tile_idx & 0x1FFF];
                    let attr = self.bg_maps[(tile_idx + 0x100) & 0x1FFF];
                    let mut code = usize::from(raw_code);
                    let color = usize::from(attr & 0x0F);
                    let mut fx = false;
                    let mut fy = (attr & 0x80) != 0;
                    if calorie {
                        code |= usize::from((attr & 0x10) >> 4) << 8;
                        fx = (attr & 0x40) != 0;
                    }
                    let (sx, sy) = if flip {
                        fx = !fx;
                        fy = !fy;
                        ((15 - tx) as i32 * 16, (15 - ty) as i32 * 16 - VIS_Y_OFFSET)
                    } else {
                        (tx as i32 * 16, ty as i32 * 16 - VIS_Y_OFFSET)
                    };
                    draw_tile(
                        rgba,
                        SCREEN_WIDTH,
                        SCREEN_HEIGHT,
                        &self.bg_gfx,
                        code,
                        &self.palette,
                        color * 8,
                        sx,
                        sy,
                        fx,
                        fy,
                        None,
                    );
                }
            }
        }

        // 2. Foreground tilemap (32x32 8x8 tiles, transparent pen 0)
        for ty in 0..32usize {
            for tx in 0..32usize {
                let idx = ty * 32 + tx;
                let attr = self.color_ram[idx];
                let mut code =
                    usize::from(self.video_ram[idx]) | (usize::from((attr & 0x10) >> 4) << 8);
                let color = usize::from(attr & 0x0F);
                let mut fx = false;
                let mut fy = false;
                if calorie {
                    code |= usize::from((attr & 0x20) >> 5) << 9;
                    fx = (attr & 0x40) != 0;
                    fy = (attr & 0x80) != 0;
                }
                let (sx, sy) = if flip {
                    fx = !fx;
                    fy = !fy;
                    ((31 - tx) as i32 * 8, (31 - ty) as i32 * 8 - VIS_Y_OFFSET)
                } else {
                    (tx as i32 * 8, ty as i32 * 8 - VIS_Y_OFFSET)
                };
                draw_tile(
                    rgba,
                    SCREEN_WIDTH,
                    SCREEN_HEIGHT,
                    &self.fg_gfx,
                    code,
                    &self.palette,
                    color * 8,
                    sx,
                    sy,
                    fx,
                    fy,
                    Some(0),
                );
            }
        }

        // 3. Hardware sprites (sprites 31 down to 8; HTOTAL / 16 = 24 active slots)
        for sprite in (8..=31usize).rev() {
            let offs = sprite * 4;
            let mut code = usize::from(self.sprite_ram[offs]);
            let attr = self.sprite_ram[offs + 1];
            let color = usize::from(attr & 0x0F);
            let mut fx = (attr & 0x40) != 0;
            let mut fy = (attr & 0x80) != 0;
            let mut ypos = i32::from(self.sprite_ram[offs + 2]);
            let mut xpos = i32::from(self.sprite_ram[offs + 3]);

            let large = if calorie {
                (attr & 0x10) != 0
            } else {
                let rev = usize::from(sprite_ctrl[0] > sprite_ctrl[1]);
                let lo = usize::from(sprite_ctrl[rev]);
                let hi = usize::from(sprite_ctrl[rev ^ 1]);
                let idx = sprite >> 1;
                idx > lo && idx <= hi
            };
            if large {
                if (sprite & 1) != 0 {
                    continue;
                }
                code |= 0x40;
            }

            let vpos = if large { VBSTART - 16 } else { VBSTART };
            ypos = (vpos + 1) - ypos;
            if flip {
                xpos = vpos - xpos;
                ypos = vpos - ypos;
                fx = !fx;
                fy = !fy;
            }

            let gfx = if large { &self.spr32_gfx } else { &self.spr16_gfx };
            draw_tile(
                rgba,
                SCREEN_WIDTH,
                SCREEN_HEIGHT,
                gfx,
                code,
                &self.palette,
                color * 8,
                xpos,
                ypos - VIS_Y_OFFSET,
                fx,
                fy,
                Some(0),
            );
        }
    }
}

struct BombJackMainBus<'a> {
    board: &'a mut BombJackBoard,
}

impl Z80Bus for BombJackMainBus<'_> {
    fn fetch(&mut self, address: u16, at: u64) -> u8 {
        if self.board.is_calorie()
            && address < 0x8000
            && usize::from(address) < self.board.opcode_rom.len()
        {
            return self.board.opcode_rom[usize::from(address)];
        }
        self.read(address, at)
    }

    fn read(&mut self, address: u16, _at: u64) -> u8 {
        if self.board.is_calorie() {
            match address {
                0x0000..=0xBFFF => self.board.main_rom[usize::from(address)],
                0xC000..=0xFFFF => self.board.program_read(address - 0xC000),
            }
        } else {
            match address {
                0x0000..=0x7FFF => self.board.main_rom[usize::from(address)],
                0x8000..=0xBFFF => self.board.program_read(address - 0x8000),
                0xC000..=0xDFFF => self.board.main_rom[usize::from(address)],
                _ => 0xFF,
            }
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        if self.board.is_calorie() {
            if address >= 0xC000 {
                self.board.program_write(address - 0xC000, value);
            }
        } else if (0x8000..=0xBFFF).contains(&address) {
            self.board.program_write(address - 0x8000, value);
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.board.main_irq_pending
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.board.main_irq_pending = false;
        0xFF
    }

    fn nmi(&mut self, _at: u64) -> bool {
        if self.board.main_nmi_pending {
            self.board.main_nmi_pending = false;
            true
        } else {
            false
        }
    }
}

struct BombJackAudioBus<'a> {
    board: &'a mut BombJackBoard,
}

impl Z80Bus for BombJackAudioBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        if self.board.is_calorie() {
            match address {
                0x0000..=0x7FFF => self.board.audio_rom[usize::from(address & 0x3FFF)],
                0x8000..=0xBFFF => self.board.audio_ram[usize::from(address & 0x07FF)],
                0xC000..=0xFFFF => {
                    let v = self.board.sound_latch.read();
                    self.board.sound_latch.data = 0;
                    v
                }
            }
        } else {
            let a = address & 0x7FFF;
            match a {
                0x0000..=0x3FFF => self.board.audio_rom[usize::from(a)],
                0x4000..=0x5FFF => self.board.audio_ram[usize::from(a & 0x07FF)],
                0x6000..=0x7FFF => {
                    let v = self.board.sound_latch.read();
                    self.board.sound_latch.data = 0;
                    v
                }
                _ => 0xFF,
            }
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        if self.board.is_calorie() {
            if (0x8000..=0xBFFF).contains(&address) {
                self.board.audio_ram[usize::from(address & 0x07FF)] = value;
            }
        } else {
            let a = address & 0x7FFF;
            if (0x4000..=0x5FFF).contains(&a) {
                self.board.audio_ram[usize::from(a & 0x07FF)] = value;
            }
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        let p = (port & 0xFF) as u8;
        if (p & 1) == 0 {
            return 0xFF;
        }
        match p & 0x90 {
            0x00 => self.board.ay[0].read(self.board.ay_addr[0]),
            0x10 => self.board.ay[1].read(self.board.ay_addr[1]),
            0x80 => self.board.ay[2].read(self.board.ay_addr[2]),
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        let p = (port & 0xFF) as u8;
        let chip_idx = match p & 0x90 {
            0x00 => 0,
            0x10 => 1,
            0x80 => 2,
            _ => return 0,
        };
        if (p & 1) == 0 {
            self.board.ay_addr[chip_idx] = value & 0x0F;
        } else {
            self.board.ay[chip_idx].write(self.board.ay_addr[chip_idx], value);
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.board.audio_irq_pending
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.board.audio_irq_pending = false;
        0xFF
    }

    fn nmi(&mut self, _at: u64) -> bool {
        if self.board.audio_nmi_pending {
            self.board.audio_nmi_pending = false;
            true
        } else {
            false
        }
    }
}

impl ArcadeDriver for BombJackBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.rom_set
    }

    fn hardware_summary(&self) -> String {
        if self.is_calorie() {
            "Sega Calorie Kun (Bomb Jack hardware): 2x Z80 (4 / 3 MHz), 3x YM2149, 256x224"
                .to_owned()
        } else {
            "Tehkan Bomb Jack: 2x Z80 (4 / 3 MHz), 3x AY-3-8910, 256x224 ROT90".to_owned()
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.input = *input;
        self.mono_scratch.clear();

        let speed_pct = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        let main_frame_cycles = MAIN_CYCLES_PER_FRAME * speed_pct / 100;
        let main_per_slice = main_frame_cycles / (SLICES_PER_FRAME as u64);
        let sound_per_slice = SOUND_CYCLES_PER_FRAME / (SLICES_PER_FRAME as u64);
        let calorie = self.is_calorie();

        for slice in 0..SLICES_PER_FRAME {
            // VBlank occurs near slice 21 of 24 (scanline 240 of 264)
            if slice == 21 {
                if calorie {
                    self.main_irq_pending = true;
                    self.audio_irq_pending = true;
                } else {
                    if self.nmi_on {
                        self.main_nmi_pending = true;
                    }
                    self.audio_nmi_pending = true;
                }
            }

            let mut main_cpu = std::mem::take(&mut self.main_cpu);
            let target_main = main_cpu.cycles() + main_per_slice;
            {
                let mut bus = BombJackMainBus { board: self };
                main_cpu.run(&mut bus, target_main);
            }
            self.main_cpu = main_cpu;

            let mut audio_cpu = std::mem::take(&mut self.audio_cpu);
            let start_audio = audio_cpu.cycles();
            let target_audio = start_audio + sound_per_slice;
            {
                let mut bus = BombJackAudioBus { board: self };
                audio_cpu.run(&mut bus, target_audio);
            }
            let elapsed_audio = audio_cpu.cycles().saturating_sub(start_audio);
            self.audio_cpu = audio_cpu;

            self.step_ay_audio(elapsed_audio, render_audio);
        }

        if render_video {
            self.render_frame();
        }

        let target_samples = if render_audio && !self.mono_scratch.is_empty() {
            self.mono_scratch.len()
        } else {
            745
        };
        self.audio_mixer.begin_frame(target_samples);
        if render_audio && !self.mono_scratch.is_empty() {
            self.audio_mixer.mix_mono(&self.mono_scratch, route(0.13, ssg(3_200.0)));
        }
        self.audio_mixer.finish_frame(false);
        self.frame_count = self.frame_count.wrapping_add(1);
    }

    fn reset(&mut self) {
        self.main_cpu = crate::z80::power_on();
        self.audio_cpu = crate::z80::power_on();
        self.main_ram.fill(0);
        self.video_ram.fill(0);
        self.color_ram.fill(0);
        self.sprite_ram.fill(0);
        self.sprite_ctrl = [0; 2];
        self.palette_ram.fill(0);
        self.palette.fill([0, 0, 0, 0xFF]);
        self.audio_ram.fill(0);
        self.bg_image = 0;
        self.flip_screen = false;
        self.nmi_on = false;
        self.main_nmi_pending = false;
        self.main_irq_pending = false;
        self.audio_nmi_pending = false;
        self.audio_irq_pending = false;
        self.sound_latch.clear();
        self.ay = [Ym2149::ay38910(), Ym2149::ay38910(), Ym2149::ay38910()];
        self.ay_addr = [0; 3];
        self.ay_cycle_accum = 0;
        self.audio_sample_accum = 0;
        self.dc_blocker.reset();
        self.mono_scratch.clear();
        self.audio_mixer.reset();
        self.framebuffer.clear([0, 0, 0, 0xFF]);
        self.frame_count = 0;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame {
            width: self.framebuffer.width(),
            height: self.framebuffer.height(),
            rgba: self.framebuffer.rgba(),
        }
    }

    fn audio_samples(&self) -> &[i16] {
        self.audio_mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"BJCK", 1, |io, _| {
            self.main_cpu.state(io);
            self.audio_cpu.state(io);
            self.main_ram.state(io);
            self.video_ram.state(io);
            self.color_ram.state(io);
            self.sprite_ram.state(io);
            self.sprite_ctrl.state(io);
            self.palette_ram.state(io);
            self.audio_ram.state(io);
            self.bg_image.state(io);
            self.flip_screen.state(io);
            self.nmi_on.state(io);
            self.main_nmi_pending.state(io);
            self.main_irq_pending.state(io);
            self.audio_nmi_pending.state(io);
            self.audio_irq_pending.state(io);
            self.sound_latch.state(io);
            for chip in &mut self.ay {
                chip.state(io);
            }
            self.ay_addr.state(io);
            self.ay_cycle_accum.state(io);
            self.audio_sample_accum.state(io);
            self.dc_blocker.state(io);
            self.audio_mixer.state(io);
            self.frame_count.state(io);
            if io.loading() {
                self.rebuild_palette();
            }
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main_ram)
    }
}
