//! Data East Caveman Ninja / Edward Randy / RoboCop 2 / Mutant Fighter 68000 board driver (20 sets).
//!
//! Hardware architecture, memory maps, protection wiring, raster/VBlank IRQ timing,
//! playfield/sprite priority mixing, and HuC6280/Z80 sound subsystems are derived from
//! audited MAME `mame0289` (`BSD-3-Clause`): `src/mame/dataeast/cninja.cpp`,
//! `src/mame/dataeast/cninja_v.cpp`, `src/mame/dataeast/cninja.h`, and
//! `src/mame/shared/decospr.cpp`.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{MSM6295, YM2151, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_huc6280::irq as huc_irq;
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_oki6295::Oki6295;
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{
    Deco16Palette, decode_planar_gfx, frame_grid, optional_region, read_rom_u8, read_rom_u16,
    read_word_ram, require_region, stereo_frames_per_video_frame, write_word_ram,
};
use crate::dataeast::shared::{
    Deco16Ic, Deco16Size, DecoHucSoundBoard, DecoHucSoundConfig, DecoIrq, DecoMix, DecoProtChip,
    DecoScreen, DecoSpr, DecodedGfx, DrawFlags, deco56_decrypt_gfx, oki_bank_slice,
};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Driver family identifier registered in `cab-drivers`.
pub const DRIVER_ID: &str = "deco_cninja";

/// Human-readable hardware family name.
pub const FAMILY_NAME: &str =
    "Data East Caveman Ninja / Edward Randy / RoboCop 2 / Mutant Fighter 68000";

const CNINJA_TOTAL_LINES: u16 = 274;
const CNINJA_VIS_TOP: u16 = 8;
const CNINJA_VIS_BOTTOM: u16 = 247;

/// Hardware sub-board variant within the `cninja` family.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CninjaVariant {
    Cninja,
    Cninjau,
    Stoneage,
    Cninjabl,
    Edrandy,
    Edrandc,
    Robocop2,
    Mutantf,
}

impl CninjaVariant {
    fn from_shortname(name: &str) -> Self {
        match name {
            "edrandy" => Self::Edrandy,
            "edrandy2" | "edrandy1" | "edrandyj" => Self::Edrandc,
            "cninjau" => Self::Cninjau,
            "stoneage" => Self::Stoneage,
            "cninjabl" => Self::Cninjabl,
            "robocop2" | "robocop2u" | "robocop2ua" | "robocop2j" => Self::Robocop2,
            "mutantf" | "mutantf4" | "mutantf3" | "mutantf2" | "mutantf1" | "deathbrd" => {
                Self::Mutantf
            }
            _ => Self::Cninja,
        }
    }

    fn is_wide(self) -> bool {
        matches!(self, Self::Robocop2 | Self::Mutantf)
    }

    fn cpu_clock_hz(self) -> u32 {
        if self.is_wide() { 14_000_000 } else { 12_000_000 }
    }

    fn refresh_hz(self) -> f64 {
        if self.is_wide() { 7_000_000.0 / (442.0 * 274.0) } else { 6_000_000.0 / (376.0 * 274.0) }
    }
}

/// Computes the 15-bit DECO 104 / 146 address lines matching MAME `cninja_state::ioprot_r/w`
/// and `rohga_state::ioprot_r/w`.
#[inline]
pub(crate) fn deco_ioprot_addr(base: u32, byte_offset: u32) -> u16 {
    let real = base.wrapping_add(byte_offset);
    ((((real & 0x0003_C000) >> 3) | (real & 0x07FF)) & 0x7FFF) as u16
}

/// Decodes Data East 8x8 4bpp half-ROM byte-interleaved characters (`cninja` / `rohga` `charlayout`).
#[must_use]
pub(crate) fn decode_deco_byte_8x8_4bpp(rom: &[u8]) -> DecodedGfx {
    let half = (rom.len() * 8) / 2;
    let count = half / (16 * 8);
    let planes = [half + 8, half, 8, 0];
    let xoff = [0, 1, 2, 3, 4, 5, 6, 7];
    let yoff = [0, 16, 32, 48, 64, 80, 96, 112];
    decode_planar_gfx(rom, 8, 8, count, &planes, &xoff, &yoff, 16 * 8)
}

/// Decodes Data East 16x16 4bpp half-ROM byte-interleaved tiles/sprites (`cninja` / `rohga` `tilelayout`).
#[must_use]
pub(crate) fn decode_deco_byte_16x16_4bpp(rom: &[u8]) -> DecodedGfx {
    let half = (rom.len() * 8) / 2;
    let count = half / (64 * 8);
    let planes = [half + 8, half, 8, 0];
    let xoff = [256, 257, 258, 259, 260, 261, 262, 263, 0, 1, 2, 3, 4, 5, 6, 7];
    let yoff = [0, 16, 32, 48, 64, 80, 96, 112, 128, 144, 160, 176, 192, 208, 224, 240];
    decode_planar_gfx(rom, 16, 16, count, &planes, &xoff, &yoff, 64 * 8)
}

/// Renders alternate-format DECO 52 sprites (`mutantf`, `nitrobal`) into a raw 16-bit indexed
/// sprite bitmap (`col_hi = (spriteram[o + 2] & 0xFF) << 4`) matching MAME `decospr.cpp`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_alt_format_to_raw_bitmap(
    raw_buf: &mut [u16],
    width: usize,
    height: usize,
    gfx: &DecodedGfx,
    spriteram: &[u16],
    frame_number: u64,
    y_clip_top: i32,
    flip_screen: bool,
) {
    raw_buf.fill(0);
    if gfx.count == 0 || spriteram.len() < 4 {
        return;
    }
    let w_i32 = width as i32;
    let h_i32 = height as i32;
    let sizewords = spriteram.len() & !3;

    let mut offs = 0usize;
    while offs < sizewords {
        let raw_y = spriteram[offs];
        let flash = (raw_y & (1 << 13)) != 0;
        if !(flash && (frame_number & 1) != 0) {
            let sprite = i32::from(spriteram[offs + 3]);
            let raw_attr = spriteram[offs + 2];
            let colour = raw_attr & 0x00FF;
            let h = i32::from((raw_attr >> 12) & 0xF);
            let w = i32::from((raw_attr >> 8) & 0xF);
            let mut fx = (raw_y & (1 << 14)) == 0;
            let mut fy = (raw_y & (1 << 15)) == 0;
            let raw_x = spriteram[offs + 1];

            let (x, y, mult, mult2) = if !flip_screen {
                let mut x = i32::from(raw_x & 0x1FF);
                let mut y = i32::from(raw_y & 0x1FF);
                if x > 0x180 {
                    x -= 512;
                }
                if y > 0x180 {
                    y -= 512;
                }
                let mult = if fx {
                    x += 16 * w;
                    -16
                } else {
                    x -= 16;
                    16
                };
                let mult2 = if fy {
                    y += 16 * h;
                    -16
                } else {
                    y -= 16;
                    16
                };
                (x, y, mult, mult2)
            } else {
                fx = !fx;
                fy = !fy;
                let sx_sext = if (raw_x & 0x100) != 0 {
                    i32::from(raw_x & 0x1FF) - 512
                } else {
                    i32::from(raw_x & 0x1FF)
                };
                let sy_sext = if (raw_y & 0x100) != 0 {
                    i32::from(raw_y & 0x1FF) - 512
                } else {
                    i32::from(raw_y & 0x1FF)
                };
                let mut x = 304 - sx_sext;
                let mut y = 240 - sy_sext;
                if x >= 432 {
                    x -= 512;
                }
                if y >= 384 {
                    y -= 512;
                }
                let mult = if fx {
                    x += 16;
                    -16
                } else {
                    x -= 16 * w;
                    16
                };
                let mult2 = if fy {
                    y += 16;
                    -16
                } else {
                    y -= 16 * h;
                    16
                };
                (x, y, mult, mult2)
            };

            let col_hi = colour << 4;
            for xx in 0..w {
                for yy in 0..h {
                    let code = (sprite + yy + h * xx) as usize;
                    let xpos = x + mult * (w - xx);
                    let ypos = y + mult2 * (h - yy) - y_clip_top;
                    blit_raw_tile(
                        raw_buf, width, w_i32, h_i32, gfx, code, col_hi, fx, fy, xpos, ypos,
                    );
                    blit_raw_tile(
                        raw_buf,
                        width,
                        w_i32,
                        h_i32,
                        gfx,
                        code,
                        col_hi,
                        fx,
                        fy,
                        xpos,
                        ypos - 512,
                    );
                }
            }
        }
        offs += 4;
    }
}

#[allow(clippy::too_many_arguments)]
fn blit_raw_tile(
    raw_buf: &mut [u16],
    stride: usize,
    screen_w: i32,
    screen_h: i32,
    gfx: &DecodedGfx,
    code: usize,
    col_hi: u16,
    fx: bool,
    fy: bool,
    x0: i32,
    y0: i32,
) {
    if x0 >= screen_w || x0 + 16 <= 0 || y0 >= screen_h || y0 + 16 <= 0 {
        return;
    }
    let tile = gfx.tile(code);
    if tile.is_empty() {
        return;
    }
    for py in 0..16i32 {
        let sy = y0 + py;
        if sy < 0 || sy >= screen_h {
            continue;
        }
        let src_y = if fy { 15 - py } else { py } as usize;
        let src_row = src_y * 16;
        let dst_row = sy as usize * stride;
        for px in 0..16i32 {
            let sx = x0 + px;
            if sx < 0 || sx >= screen_w {
                continue;
            }
            let src_x = if fx { 15 - px } else { px } as usize;
            let pen = tile[src_row + src_x];
            if pen != 0 {
                raw_buf[dst_row + sx as usize] = col_hi | u16::from(pen);
            }
        }
    }
}

/// De-interleaves contiguous 0x80000-byte ROM chips into MAME's split-half `ROM_CONTINUE` layout
/// (first half of each chip in the lower half of the region, second half in the upper half).
fn unpack_half_split_rom(raw: &[u8]) -> Vec<u8> {
    let chip_size = 0x8_0000usize;
    let half_chip = 0x4_0000usize;
    if raw.len() < chip_size || !raw.len().is_multiple_of(chip_size) {
        return raw.to_vec();
    }
    let num_chips = raw.len() / chip_size;
    let region_half = num_chips * half_chip;
    let mut out = vec![0u8; raw.len()];
    for i in 0..num_chips {
        let src = i * chip_size;
        let dst0 = i * half_chip;
        let dst1 = region_half + dst0;
        out[dst0..dst0 + half_chip].copy_from_slice(&raw[src..src + half_chip]);
        out[dst1..dst1 + half_chip].copy_from_slice(&raw[src + half_chip..src + chip_size]);
    }
    out
}

/// Z80 + YM2151 + OKI6295 sound board used on `stoneage` and `cninjabl` bootlegs.
#[derive(Clone, Debug)]
struct BootlegZ80Sound {
    cpu: Z80Cpu,
    rom: Vec<u8>,
    ram: Vec<u8>,
    ym2151: Ym2151,
    oki: Oki6295,
    oki_rom: Vec<u8>,
    soundlatch: u8,
    nmi_pending: bool,
    ym_frac: u64,
    oki_frac: u64,
    ym_buf: Vec<i16>,
    oki_buf: Vec<i16>,
}

impl BootlegZ80Sound {
    fn new(rom: Vec<u8>, oki_rom: Vec<u8>) -> Self {
        let mut s = Self {
            cpu: crate::z80::power_on(),
            rom,
            ram: vec![0u8; 0x800],
            ym2151: Ym2151::new(),
            oki: Oki6295::new(true),
            oki_rom,
            soundlatch: 0,
            nmi_pending: false,
            ym_frac: 0,
            oki_frac: 0,
            ym_buf: Vec::with_capacity(2048),
            oki_buf: Vec::with_capacity(1024),
        };
        s.reset();
        s
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.ram.fill(0);
        self.ym2151.reset();
        self.oki.reset();
        self.soundlatch = 0;
        self.nmi_pending = false;
        self.ym_frac = 0;
        self.oki_frac = 0;
    }

    fn write_soundlatch(&mut self, val: u8) {
        self.soundlatch = val;
        self.nmi_pending = true;
    }

    fn step_frame(&mut self, refresh_hz: f64, render_audio: bool, mixer: &mut AudioMixer) {
        let slices = 8u64;
        let z80_cycles = (3_579_545.0 / refresh_hz).round() as u64;
        let per_slice = (z80_cycles / slices).max(1);
        let ym_rate = (32_220_000.0 / 9.0) / 64.0;
        let ym_q16 = ((ym_rate / (refresh_hz * slices as f64)) * 65536.0) as u64;
        let oki_rate = (32_220_000.0 / 32.0) / f64::from(self.oki.clocks_per_sample());
        let oki_q16 = ((oki_rate / (refresh_hz * slices as f64)) * 65536.0) as u64;

        self.ym_buf.clear();
        self.oki_buf.clear();

        for _ in 0..slices {
            let mut cpu = core::mem::take(&mut self.cpu);
            let target = cpu.cycles().saturating_add(per_slice);
            cpu.run(self, target);
            self.cpu = cpu;

            self.ym_frac += ym_q16;
            let n_ym = (self.ym_frac >> 16) as u32;
            self.ym_frac &= 0xFFFF;
            if render_audio {
                for _ in 0..n_ym {
                    let (l, r) = self.ym2151.step_sample();
                    self.ym_buf.push(l);
                    self.ym_buf.push(r);
                }
            } else {
                self.ym2151.step_timers_only(n_ym);
            }

            self.oki_frac += oki_q16;
            let n_oki = (self.oki_frac >> 16) as u32;
            self.oki_frac &= 0xFFFF;
            let slice = oki_bank_slice(&self.oki_rom, 0);
            for _ in 0..n_oki {
                let s = self.oki.step_sample(slice);
                if render_audio {
                    self.oki_buf.push(s);
                }
            }
        }

        if render_audio {
            if !self.ym_buf.is_empty() {
                mixer.mix_resampled_sum(&self.ym_buf, route(0.45, YM2151));
            }
            if !self.oki_buf.is_empty() {
                mixer.mix_resampled_mono(&self.oki_buf, route(0.75, MSM6295));
            }
        }
    }
}

impl Z80Bus for BootlegZ80Sound {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x7FFF => {
                if self.rom.is_empty() {
                    0xFF
                } else {
                    self.rom[(address as usize) % self.rom.len()]
                }
            }
            0x8000..=0x87FF => self.ram[(address - 0x8000) as usize],
            0x8800..=0x8801 => self.ym2151.read_port((address & 1) as u8),
            0x9800 => self.oki.read_status(),
            0xA000 => {
                self.nmi_pending = false;
                self.soundlatch
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0x8000..=0x87FF => self.ram[(address - 0x8000) as usize] = value,
            0x8800..=0x8801 => self.ym2151.write_port((address & 1) as u8, value),
            0x9800 => {
                let slice = oki_bank_slice(&self.oki_rom, 0);
                self.oki.write(value, slice);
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

    fn int(&mut self, _at: u64) -> bool {
        self.ym2151.irq()
    }

    fn nmi(&mut self, _at: u64) -> bool {
        self.nmi_pending
    }
}

impl Stateful for BootlegZ80Sound {
    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.ram.state(io);
        self.ym2151.state(io);
        self.oki.state(io);
        self.soundlatch.state(io);
        self.nmi_pending.state(io);
        self.ym_frac.state(io);
        self.oki_frac.state(io);
    }
}

#[allow(clippy::large_enum_variant)]
enum CninjaAudio {
    Huc(DecoHucSoundBoard),
    Z80(BootlegZ80Sound),
}

impl CninjaAudio {
    fn reset(&mut self) {
        match self {
            Self::Huc(h) => h.reset(),
            Self::Z80(z) => z.reset(),
        }
    }

    fn write_soundlatch(&mut self, val: u8) {
        match self {
            Self::Huc(h) => h.write_soundlatch(val),
            Self::Z80(z) => z.write_soundlatch(val),
        }
    }

    fn step_frame(&mut self, refresh_hz: f64, render_audio: bool, mixer: &mut AudioMixer) {
        match self {
            Self::Huc(h) => {
                h.step_frame(refresh_hz, render_audio, mixer);
            }
            Self::Z80(z) => z.step_frame(refresh_hz, render_audio, mixer),
        }
    }
}

impl Stateful for CninjaAudio {
    fn state(&mut self, io: &mut StateIo) {
        match self {
            Self::Huc(h) => h.state(io),
            Self::Z80(z) => z.state(io),
        }
    }
}

/// Complete emulated board state for the Data East `cninja` hardware family.
struct CninjaBoard {
    desc: &'static RomSetDesc,
    variant: CninjaVariant,
    config: DriverConfig,
    cpu: M68kCpu,
    main_rom: Vec<u8>,
    main_ram: Vec<u16>,
    tilegen: [Deco16Ic; 2],
    rowscroll: [Vec<u16>; 4],
    spriteram: [Vec<u16>; 2],
    spriteram_buf: [Vec<u16>; 2],
    sprgen: [DecoSpr; 2],
    raw_spr_buf: [Vec<u16>; 2],
    palette: Deco16Palette,
    irq: DecoIrq,
    ioprot: Option<DecoProtChip>,
    priority: u16,
    mutantf_vbl_irq: bool,
    in_vblank: bool,
    /// The interrupt level before its last change, and the cycle of the change: the 68000
    /// latches a level from the sample after it (`crate::m68k::Irqs`). Not saved.
    ipl_prev: u8,
    ipl_at: u64,
    /// The cycles this frame's VBLANK and the frame end at. Not saved.
    vblank_until: u64,
    frame_until: u64,
    input: FrameInput,
    chars: DecodedGfx,
    tiles1: DecodedGfx,
    tiles2: DecodedGfx,
    sprites1: DecodedGfx,
    sprites2: DecodedGfx,
    audio: CninjaAudio,
    mixer: AudioMixer,
    screen: DecoScreen,
    frame_count: u64,
}

/// Constructs a Data East `cninja` family board driver instance.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let variant = CninjaVariant::from_shortname(rom_set.desc.shortname);
    let main_rom = require_region(rom_set, "maincpu")?;
    let audio_rom = optional_region(rom_set, "audiocpu");
    let oki1_rom = optional_region(rom_set, "oki1");
    let oki2_rom = optional_region(rom_set, "oki2");

    let (mut chars_rom, mut tiles1_rom, tiles2_rom, sprites1_rom, sprites2_rom) =
        if variant == CninjaVariant::Cninjabl {
            let gfxtemp = require_region(rom_set, "gfxtemp")?;
            let mut ch = vec![0u8; 0x2_0000];
            ch[0x00000..0x10000].copy_from_slice(&gfxtemp[0x00_0000..0x01_0000]);
            ch[0x10000..0x20000].copy_from_slice(&gfxtemp[0x20_0000..0x21_0000]);
            for b in &mut ch {
                *b ^= 0xFF;
            }
            let mut t1 = vec![0u8; 0x8_0000];
            t1[0x00000..0x40000].copy_from_slice(&gfxtemp[0x04_0000..0x08_0000]);
            t1[0x40000..0x80000].copy_from_slice(&gfxtemp[0x24_0000..0x28_0000]);
            for b in &mut t1 {
                *b ^= 0xFF;
            }
            let mut t2 = vec![0u8; 0x10_0000];
            t2[0x00000..0x40000].copy_from_slice(&gfxtemp[0x0C_0000..0x10_0000]);
            t2[0x40000..0x80000].copy_from_slice(&gfxtemp[0x08_0000..0x0C_0000]);
            t2[0x80000..0xC0000].copy_from_slice(&gfxtemp[0x2C_0000..0x30_0000]);
            t2[0xC0000..0x10_0000].copy_from_slice(&gfxtemp[0x28_0000..0x2C_0000]);
            for b in &mut t2 {
                *b ^= 0xFF;
            }
            let mut s1 = vec![0u8; 0x20_0000];
            s1[0x00_0000..0x10_0000].copy_from_slice(&gfxtemp[0x10_0000..0x20_0000]);
            s1[0x10_0000..0x20_0000].copy_from_slice(&gfxtemp[0x30_0000..0x40_0000]);
            (ch, t1, t2, s1, Vec::new())
        } else {
            let ch = require_region(rom_set, "chars")?;
            let t1 = if let Some(raw) = rom_set.region("tiles1_raw") {
                unpack_half_split_rom(raw)
            } else {
                require_region(rom_set, "tiles1")?
            };
            let t2 = if let Some(raw) = rom_set.region("tiles2_raw") {
                unpack_half_split_rom(raw)
            } else {
                require_region(rom_set, "tiles2")?
            };
            let s1 = require_region(rom_set, "sprites1")?;
            let s2 = optional_region(rom_set, "sprites2");
            (ch, t1, t2, s1, s2)
        };

    if variant == CninjaVariant::Mutantf {
        // init_mutantf: copy 8x8 chars embedded in tiles1 into chars and decrypt both with DECO 56.
        if chars_rom.len() >= 0xA_0000 && tiles1_rom.len() >= 0x8_0000 {
            chars_rom.copy_within(0x1_0000..0x2_0000, 0x5_0000);
            chars_rom[0x1_0000..0x5_0000].copy_from_slice(&tiles1_rom[0x0_0000..0x4_0000]);
            chars_rom[0x6_0000..0xA_0000].copy_from_slice(&tiles1_rom[0x4_0000..0x8_0000]);
        }
        deco56_decrypt_gfx(&mut chars_rom);
        deco56_decrypt_gfx(&mut tiles1_rom);
    }

    let chars = decode_deco_byte_8x8_4bpp(&chars_rom);
    let tiles1 = decode_deco_byte_16x16_4bpp(&tiles1_rom);
    let tiles2 = decode_deco_byte_16x16_4bpp(&tiles2_rom);
    let sprites1 = decode_deco_byte_16x16_4bpp(&sprites1_rom);
    let sprites2 = decode_deco_byte_16x16_4bpp(&sprites2_rom);

    let (tg0_c0, tg0_c1, tg1_c0, tg1_c1) = if variant == CninjaVariant::Mutantf {
        // gfx_mutantf has colorbase 0 on all tile regions.
        (0x00, 0x30, 0x20, 0x40)
    } else {
        // gfx_cninja has colorbase 512 (0x20 << 4) on tiles2.
        (0x00, 0x10, 0x20, 0x50)
    };

    let mut tilegen = [
        Deco16Ic::new(Deco16Size::Size64x32, Deco16Size::Size64x32, tg0_c0, tg0_c1),
        Deco16Ic::new(Deco16Size::Size64x32, Deco16Size::Size64x32, tg1_c0, tg1_c1),
    ];

    match variant {
        CninjaVariant::Cninja | CninjaVariant::Cninjau | CninjaVariant::Cninjabl => {
            tilegen[0].layers[1].transmask = Some((0x00FF, 0xFF01));
        }
        CninjaVariant::Stoneage => {
            tilegen[0].layers[1].transmask = Some((0x00FF, 0xFF01));
            tilegen[0].layers[0].scrolldx_8 = (2, 2);
            tilegen[0].layers[1].scrolldx_16 = (-10, -10);
            tilegen[1].layers[1].scrolldx_16 = (-10, -10);
        }
        _ => {}
    }

    let mut sprgen = [DecoSpr::new(), DecoSpr::new()];
    if variant == CninjaVariant::Mutantf {
        sprgen[0].alt_format = true;
        sprgen[1].alt_format = true;
    }

    let ioprot = match variant {
        CninjaVariant::Cninja | CninjaVariant::Cninjau | CninjaVariant::Stoneage => {
            let mut p = DecoProtChip::new_deco104();
            p.set_use_magic_read_address_xor(true);
            Some(p)
        }
        CninjaVariant::Edrandy | CninjaVariant::Edrandc | CninjaVariant::Mutantf => {
            Some(DecoProtChip::new_deco146())
        }
        CninjaVariant::Robocop2 => {
            let mut p = DecoProtChip::new_deco146();
            p.set_use_magic_read_address_xor(true);
            Some(p)
        }
        CninjaVariant::Cninjabl => None,
    };

    let audio = match variant {
        CninjaVariant::Stoneage | CninjaVariant::Cninjabl => {
            CninjaAudio::Z80(BootlegZ80Sound::new(audio_rom, oki1_rom))
        }
        CninjaVariant::Mutantf => {
            let cfg = DecoHucSoundConfig {
                huc_clock_hz: 32_220_000 / 8,
                ym2151_clock_hz: 32_220_000 / 9,
                ym2203_clock_hz: 0,
                oki1_clock_hz: 32_220_000 / 32,
                oki1_pin7: true,
                oki2_clock_hz: 32_220_000 / 16,
                oki2_pin7: true,
                ym2151_irq_mask: huc_irq::IRQ2,
                ym2203_irq_mask: 0,
                soundlatch_irq_mask: huc_irq::IRQ1,
                soundlatch_triggers_nmi: false,
                enable_psg: false,
                mix: DecoMix { mono: true, ym2203: 0.60, ym2151: 0.45, oki: [0.75, 0.60] },
                ym2203_base: 0,
                ym2151_base: 0x11_0000,
                oki1_base: 0x12_0000,
                oki2_base: 0x13_0000,
                latch_base: 0x14_0000,
                ram_base: 0x1F_0000,
                ct2_switches_oki1_bank: false,
                ct1_switches_oki2_bank: true,
            };
            CninjaAudio::Huc(DecoHucSoundBoard::new(cfg, audio_rom, oki1_rom, oki2_rom))
        }
        _ => {
            let cfg = DecoHucSoundConfig {
                huc_clock_hz: 32_220_000 / 8,
                ym2151_clock_hz: 32_220_000 / 9,
                ym2203_clock_hz: 32_220_000 / 8,
                oki1_clock_hz: 32_220_000 / 32,
                oki1_pin7: true,
                oki2_clock_hz: 32_220_000 / 16,
                oki2_pin7: true,
                ym2151_irq_mask: huc_irq::IRQ2,
                ym2203_irq_mask: 0,
                soundlatch_irq_mask: huc_irq::IRQ1,
                soundlatch_triggers_nmi: false,
                enable_psg: false,
                mix: DecoMix { mono: true, ym2203: 0.60, ym2151: 0.45, oki: [0.75, 0.60] },
                ym2203_base: 0x10_0000,
                ym2151_base: 0x11_0000,
                oki1_base: 0x12_0000,
                oki2_base: 0x13_0000,
                latch_base: 0x14_0000,
                ram_base: 0x1F_0000,
                ct2_switches_oki1_bank: false,
                ct1_switches_oki2_bank: true,
            };
            CninjaAudio::Huc(DecoHucSoundBoard::new(cfg, audio_rom, oki1_rom, oki2_rom))
        }
    };

    let width = rom_set.desc.screen.width;
    let height = rom_set.desc.screen.height;
    let main_ram_words = if variant == CninjaVariant::Cninjabl { 0x4000 } else { 0x2000 };
    let px_count = (width as usize) * (height as usize);

    let mut board = CninjaBoard {
        desc: rom_set.desc,
        variant,
        config: *config,
        cpu: M68kCpu::new(),
        main_rom,
        main_ram: vec![0u16; main_ram_words],
        tilegen,
        rowscroll: [vec![0u16; 0x400], vec![0u16; 0x400], vec![0u16; 0x400], vec![0u16; 0x400]],
        spriteram: [vec![0u16; 0x400], vec![0u16; 0x400]],
        spriteram_buf: [vec![0u16; 0x400], vec![0u16; 0x400]],
        sprgen,
        raw_spr_buf: [vec![0u16; px_count], vec![0u16; px_count]],
        palette: Deco16Palette::new(2048),
        irq: DecoIrq::new(),
        ioprot,
        priority: 0,
        mutantf_vbl_irq: false,
        in_vblank: false,
        ipl_prev: 0,
        ipl_at: 0,
        vblank_until: 0,
        frame_until: 0,
        input: FrameInput::default(),
        chars,
        tiles1,
        tiles2,
        sprites1,
        sprites2,
        audio,
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        screen: DecoScreen::new(width, height),
        frame_count: 0,
    };
    board.reset();
    Ok(Box::new(board))
}

impl CninjaBoard {
    /// The interrupt level driven now.
    fn ipl_now(&self) -> u8 {
        if self.variant == CninjaVariant::Mutantf {
            if self.mutantf_vbl_irq { 6 } else { 0 }
        } else {
            self.irq.active_ipl(3, 4, 5)
        }
    }

    /// The level the 68000 latches at cycle `sample`.
    fn ipl_seen(&self, sample: u64) -> u8 {
        if sample > self.ipl_at { self.ipl_now() } else { self.ipl_prev }
    }

    /// VBLANK at the cycle `at` of a read: MAME's screen answers for the time of the read.
    fn vblank_at(&mut self, at: u64) {
        self.in_vblank = at < self.vblank_until || at >= self.frame_until;
    }

    fn port_inputs(&self) -> u16 {
        let mut v = 0xFFFFu16;
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        if p1.has(ArcadePad::UP) {
            v &= !0x0001;
        }
        if p1.has(ArcadePad::DOWN) {
            v &= !0x0002;
        }
        if p1.has(ArcadePad::LEFT) {
            v &= !0x0004;
        }
        if p1.has(ArcadePad::RIGHT) {
            v &= !0x0008;
        }
        if p1.has(ArcadePad::BTN1) {
            v &= !0x0010;
        }
        if p1.has(ArcadePad::BTN2) {
            v &= !0x0020;
        }
        if self.variant == CninjaVariant::Robocop2 && p1.has(ArcadePad::BTN3) {
            v &= !0x0040;
        }
        if p1.has(ArcadePad::START) {
            v &= !0x0080;
        }

        if p2.has(ArcadePad::UP) {
            v &= !0x0100;
        }
        if p2.has(ArcadePad::DOWN) {
            v &= !0x0200;
        }
        if p2.has(ArcadePad::LEFT) {
            v &= !0x0400;
        }
        if p2.has(ArcadePad::RIGHT) {
            v &= !0x0800;
        }
        if p2.has(ArcadePad::BTN1) {
            v &= !0x1000;
        }
        if p2.has(ArcadePad::BTN2) {
            v &= !0x2000;
        }
        if self.variant == CninjaVariant::Robocop2 && p2.has(ArcadePad::BTN3) {
            v &= !0x4000;
        }
        if p2.has(ArcadePad::START) {
            v &= !0x8000;
        }
        v
    }

    fn port_system(&self) -> u16 {
        let mut v = 0xFFF7u16;
        if self.input.pads[0].has(ArcadePad::COIN) {
            v &= !0x0001;
        }
        if self.input.pads[1].has(ArcadePad::COIN) {
            v &= !0x0002;
        }
        if self.input.service_active || self.input.pads[0].has(ArcadePad::SERVICE) {
            v &= !0x0004;
        }
        if self.in_vblank {
            v |= 0x0008;
        }
        v
    }

    fn port_dsw(&self) -> u16 {
        // Default DIPs matching MAME: 1C/1C, Normal difficulty, Demo Sounds ON (bit 15 = 0).
        let mut dsw: u16 = match self.variant {
            CninjaVariant::Edrandy | CninjaVariant::Edrandc | CninjaVariant::Robocop2 => 0x7FBF,
            _ => 0x7FFF,
        };
        let diff_bits: u16 = match self.config.difficulty {
            Difficulty::Default | Difficulty::Normal => 0x0C00,
            Difficulty::Easiest | Difficulty::Easy => 0x0800,
            Difficulty::Hard => 0x0400,
            Difficulty::Hardest => 0x0000,
        };
        if self.variant != CninjaVariant::Robocop2 {
            dsw = (dsw & !0x0C00) | diff_bits;
        }
        dsw
    }

    fn port_dsw3(&self) -> u16 {
        let mut dsw3 = 0x00FFu16;
        if self.variant == CninjaVariant::Robocop2 {
            let move_bits: u16 = match self.config.difficulty {
                Difficulty::Default | Difficulty::Normal => 0x000C,
                Difficulty::Easiest | Difficulty::Easy => 0x0008,
                Difficulty::Hard => 0x0004,
                Difficulty::Hardest => 0x0000,
            };
            dsw3 = (dsw3 & !0x000C) | move_bits;
        }
        dsw3
    }

    fn read_ioprot(&mut self, base: u32, byte_offset: u32) -> u16 {
        let pa = self.port_inputs();
        let pb = self.port_system();
        let pc = self.port_dsw();
        if let Some(prot) = self.ioprot.as_mut() {
            let addr = deco_ioprot_addr(base, byte_offset);
            let (val, _) = prot.read_data(addr, pa, pb, pc);
            val
        } else {
            0
        }
    }

    fn write_ioprot(&mut self, base: u32, byte_offset: u32, data: u16, mem_mask: u16) {
        let sound_cmd = if let Some(prot) = self.ioprot.as_mut() {
            let addr = deco_ioprot_addr(base, byte_offset);
            let (_, snd) = prot.write_data(addr, data, mem_mask);
            snd
        } else {
            None
        };
        if let Some(cmd) = sound_cmd {
            self.audio.write_soundlatch(cmd);
        }
    }

    fn read_word_hw(&mut self, addr: u32) -> u16 {
        let a = addr & 0x00FF_FFFE;
        match self.variant {
            CninjaVariant::Cninja | CninjaVariant::Cninjau | CninjaVariant::Stoneage => match a {
                0x00_0000..=0x0B_FFFF => read_rom_u16(&self.main_rom, a as usize),
                0x14_4000..=0x14_4FFF => self.tilegen[0].vram_r(0, ((a - 0x14_4000) >> 1) as usize),
                0x14_6000..=0x14_6FFF => self.tilegen[0].vram_r(1, ((a - 0x14_6000) >> 1) as usize),
                0x14_E000..=0x14_E7FF => {
                    read_word_ram(&self.rowscroll[1], ((a - 0x14_E000) >> 1) as usize)
                }
                0x15_4000..=0x15_4FFF => self.tilegen[1].vram_r(0, ((a - 0x15_4000) >> 1) as usize),
                0x15_6000..=0x15_6FFF => self.tilegen[1].vram_r(1, ((a - 0x15_6000) >> 1) as usize),
                0x15_C000..=0x15_C7FF => {
                    read_word_ram(&self.rowscroll[2], ((a - 0x15_C000) >> 1) as usize)
                }
                0x15_E000..=0x15_E7FF => {
                    read_word_ram(&self.rowscroll[3], ((a - 0x15_E000) >> 1) as usize)
                }
                0x18_4000..=0x18_7FFF => {
                    read_word_ram(&self.main_ram, ((a - 0x18_4000) >> 1) as usize)
                }
                0x19_0000..=0x19_0007 => u16::from(self.read_irq(((a - 0x19_0000) >> 1) as usize)),
                0x19_C000..=0x19_DFFF => {
                    self.palette.read_32_half(((a - 0x19_C000) >> 1) as usize, true)
                }
                0x1A_4000..=0x1A_47FF => {
                    read_word_ram(&self.spriteram[0], ((a - 0x1A_4000) >> 1) as usize)
                }
                0x1B_C000..=0x1B_FFFF => self.read_ioprot(0, a - 0x1B_C000),
                _ => 0,
            },
            CninjaVariant::Cninjabl => match a {
                0x00_0000..=0x0B_FFFF => read_rom_u16(&self.main_rom, a as usize),
                0x13_8000..=0x13_87FF => {
                    read_word_ram(&self.spriteram[0], ((a - 0x13_8000) >> 1) as usize)
                }
                0x14_4000..=0x14_4FFF => self.tilegen[0].vram_r(0, ((a - 0x14_4000) >> 1) as usize),
                0x14_6000..=0x14_6FFF => self.tilegen[0].vram_r(1, ((a - 0x14_6000) >> 1) as usize),
                0x14_E000..=0x14_E7FF => {
                    read_word_ram(&self.rowscroll[1], ((a - 0x14_E000) >> 1) as usize)
                }
                0x15_4000..=0x15_4FFF => self.tilegen[1].vram_r(0, ((a - 0x15_4000) >> 1) as usize),
                0x15_6000..=0x15_6FFF => self.tilegen[1].vram_r(1, ((a - 0x15_6000) >> 1) as usize),
                0x15_C000..=0x15_C7FF => {
                    read_word_ram(&self.rowscroll[2], ((a - 0x15_C000) >> 1) as usize)
                }
                0x15_E000..=0x15_E7FF => {
                    read_word_ram(&self.rowscroll[3], ((a - 0x15_E000) >> 1) as usize)
                }
                0x17_FF22 => self.port_dsw(),
                0x17_FF28 => self.port_system(),
                0x17_FF2C => self.port_inputs(),
                0x18_0000..=0x18_7FFF => {
                    read_word_ram(&self.main_ram, ((a - 0x18_0000) >> 1) as usize)
                }
                0x19_0000..=0x19_0007 => u16::from(self.read_irq(((a - 0x19_0000) >> 1) as usize)),
                0x19_C000..=0x19_DFFF => {
                    self.palette.read_32_half(((a - 0x19_C000) >> 1) as usize, true)
                }
                _ => 0,
            },
            CninjaVariant::Edrandy | CninjaVariant::Edrandc => match a {
                0x00_0000..=0x0F_FFFF => read_rom_u16(&self.main_rom, a as usize),
                0x14_4000..=0x14_4FFF => self.tilegen[0].vram_r(0, ((a - 0x14_4000) >> 1) as usize),
                0x14_6000..=0x14_6FFF => self.tilegen[0].vram_r(1, ((a - 0x14_6000) >> 1) as usize),
                0x14_C000..=0x14_C7FF => {
                    read_word_ram(&self.rowscroll[0], ((a - 0x14_C000) >> 1) as usize)
                }
                0x14_E000..=0x14_E7FF => {
                    read_word_ram(&self.rowscroll[1], ((a - 0x14_E000) >> 1) as usize)
                }
                0x15_4000..=0x15_4FFF => self.tilegen[1].vram_r(0, ((a - 0x15_4000) >> 1) as usize),
                0x15_6000..=0x15_6FFF => self.tilegen[1].vram_r(1, ((a - 0x15_6000) >> 1) as usize),
                0x15_C000..=0x15_C7FF => {
                    read_word_ram(&self.rowscroll[2], ((a - 0x15_C000) >> 1) as usize)
                }
                0x15_E000..=0x15_E7FF => {
                    read_word_ram(&self.rowscroll[3], ((a - 0x15_E000) >> 1) as usize)
                }
                0x18_8000..=0x18_9FFF => {
                    self.palette.read_32_half(((a - 0x18_8000) >> 1) as usize, true)
                }
                0x19_4000..=0x19_7FFF => {
                    read_word_ram(&self.main_ram, ((a - 0x19_4000) >> 1) as usize)
                }
                0x19_8000..=0x19_BFFF => self.read_ioprot(0x19_8000, a - 0x19_8000),
                0x1A_0000..=0x1A_3FFF => self.read_ioprot(0x1A_0000, a - 0x1A_0000),
                0x1A_4000..=0x1A_4007 => u16::from(self.read_irq(((a - 0x1A_4000) >> 1) as usize)),
                0x1B_C000..=0x1B_C7FF => {
                    read_word_ram(&self.spriteram[0], ((a - 0x1B_C000) >> 1) as usize)
                }
                _ => 0,
            },
            CninjaVariant::Robocop2 => match a {
                0x00_0000..=0x0F_FFFF => read_rom_u16(&self.main_rom, a as usize),
                0x14_4000..=0x14_4FFF => self.tilegen[0].vram_r(0, ((a - 0x14_4000) >> 1) as usize),
                0x14_6000..=0x14_6FFF => self.tilegen[0].vram_r(1, ((a - 0x14_6000) >> 1) as usize),
                0x14_C000..=0x14_C7FF => {
                    read_word_ram(&self.rowscroll[0], ((a - 0x14_C000) >> 1) as usize)
                }
                0x14_E000..=0x14_E7FF => {
                    read_word_ram(&self.rowscroll[1], ((a - 0x14_E000) >> 1) as usize)
                }
                0x15_4000..=0x15_4FFF => self.tilegen[1].vram_r(0, ((a - 0x15_4000) >> 1) as usize),
                0x15_6000..=0x15_6FFF => self.tilegen[1].vram_r(1, ((a - 0x15_6000) >> 1) as usize),
                0x15_C000..=0x15_C7FF => {
                    read_word_ram(&self.rowscroll[2], ((a - 0x15_C000) >> 1) as usize)
                }
                0x15_E000..=0x15_E7FF => {
                    read_word_ram(&self.rowscroll[3], ((a - 0x15_E000) >> 1) as usize)
                }
                0x18_0000..=0x18_07FF => {
                    read_word_ram(&self.spriteram[0], ((a - 0x18_0000) >> 1) as usize)
                }
                0x18_C000..=0x18_FFFF => self.read_ioprot(0, a - 0x18_C000),
                0x1A_8000..=0x1A_9FFF => {
                    self.palette.read_32_half(((a - 0x1A_8000) >> 1) as usize, true)
                }
                0x1B_0000..=0x1B_0007 => u16::from(self.read_irq(((a - 0x1B_0000) >> 1) as usize)),
                0x1B_8000..=0x1B_BFFF => {
                    read_word_ram(&self.main_ram, ((a - 0x1B_8000) >> 1) as usize)
                }
                0x1F_8000 => self.port_dsw3(),
                _ => 0,
            },
            CninjaVariant::Mutantf => match a {
                0x00_0000..=0x07_FFFF => read_rom_u16(&self.main_rom, a as usize),
                0x10_0000..=0x10_3FFF => {
                    read_word_ram(&self.main_ram, ((a - 0x10_0000) >> 1) as usize)
                }
                0x12_0000..=0x12_07FF => {
                    read_word_ram(&self.spriteram[0], ((a - 0x12_0000) >> 1) as usize)
                }
                0x14_0000..=0x14_07FF => {
                    read_word_ram(&self.spriteram[1], ((a - 0x14_0000) >> 1) as usize)
                }
                0x16_0000..=0x16_1FFF => {
                    self.palette.read_32_half(((a - 0x16_0000) >> 1) as usize, true)
                }
                0x1A_0000..=0x1A_3FFF => self.read_ioprot(0, a - 0x1A_0000),
                0x1C_0000 => 0xFFFF,
                0x30_4000..=0x30_5FFF => self.tilegen[0].vram_r(0, ((a - 0x30_4000) >> 1) as usize),
                0x30_6000..=0x30_7FFF => self.tilegen[0].vram_r(1, ((a - 0x30_6000) >> 1) as usize),
                0x30_8000..=0x30_87FF => {
                    read_word_ram(&self.rowscroll[0], ((a - 0x30_8000) >> 1) as usize)
                }
                0x30_A000..=0x30_A7FF => {
                    read_word_ram(&self.rowscroll[1], ((a - 0x30_A000) >> 1) as usize)
                }
                0x31_4000..=0x31_5FFF => self.tilegen[1].vram_r(0, ((a - 0x31_4000) >> 1) as usize),
                0x31_6000..=0x31_7FFF => self.tilegen[1].vram_r(1, ((a - 0x31_6000) >> 1) as usize),
                0x31_8000..=0x31_87FF => {
                    read_word_ram(&self.rowscroll[2], ((a - 0x31_8000) >> 1) as usize)
                }
                0x31_A000..=0x31_A7FF => {
                    read_word_ram(&self.rowscroll[3], ((a - 0x31_A000) >> 1) as usize)
                }
                _ => 0,
            },
        }
    }

    fn write_word_hw(&mut self, addr: u32, data: u16, mem_mask: u16) {
        let a = addr & 0x00FF_FFFE;
        match self.variant {
            CninjaVariant::Cninja | CninjaVariant::Cninjau | CninjaVariant::Stoneage => match a {
                0x14_0000..=0x14_000F => {
                    self.tilegen[0].control_w(((a - 0x14_0000) >> 1) as usize, data, mem_mask);
                }
                0x14_4000..=0x14_4FFF => {
                    self.tilegen[0].vram_w(0, ((a - 0x14_4000) >> 1) as usize, data, mem_mask);
                }
                0x14_6000..=0x14_6FFF => {
                    self.tilegen[0].vram_w(1, ((a - 0x14_6000) >> 1) as usize, data, mem_mask);
                }
                0x14_C000..=0x14_C7FF => {
                    write_word_ram(
                        &mut self.rowscroll[0],
                        ((a - 0x14_C000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x14_E000..=0x14_E7FF => {
                    write_word_ram(
                        &mut self.rowscroll[1],
                        ((a - 0x14_E000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x15_0000..=0x15_000F => {
                    self.tilegen[1].control_w(((a - 0x15_0000) >> 1) as usize, data, mem_mask);
                }
                0x15_4000..=0x15_4FFF => {
                    self.tilegen[1].vram_w(0, ((a - 0x15_4000) >> 1) as usize, data, mem_mask);
                }
                0x15_6000..=0x15_6FFF => {
                    self.tilegen[1].vram_w(1, ((a - 0x15_6000) >> 1) as usize, data, mem_mask);
                }
                0x15_C000..=0x15_C7FF => {
                    write_word_ram(
                        &mut self.rowscroll[2],
                        ((a - 0x15_C000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x15_E000..=0x15_E7FF => {
                    write_word_ram(
                        &mut self.rowscroll[3],
                        ((a - 0x15_E000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x18_4000..=0x18_7FFF => {
                    write_word_ram(
                        &mut self.main_ram,
                        ((a - 0x18_4000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x19_0000..=0x19_0007 => {
                    if (mem_mask & 0x00FF) != 0 {
                        self.write_irq(((a - 0x19_0000) >> 1) as usize, (data & 0xFF) as u8);
                    }
                }
                0x19_C000..=0x19_DFFF => {
                    self.palette.write_32_half(
                        ((a - 0x19_C000) >> 1) as usize,
                        data,
                        mem_mask,
                        true,
                    );
                }
                0x1A_4000..=0x1A_47FF => {
                    write_word_ram(
                        &mut self.spriteram[0],
                        ((a - 0x1A_4000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x1B_4000 => {
                    self.spriteram_buf[0].copy_from_slice(&self.spriteram[0]);
                }
                0x1B_C000..=0x1B_FFFF => self.write_ioprot(0, a - 0x1B_C000, data, mem_mask),
                _ => {}
            },
            CninjaVariant::Cninjabl => match a {
                0x13_8000..=0x13_87FF => {
                    write_word_ram(
                        &mut self.spriteram[0],
                        ((a - 0x13_8000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x14_0000..=0x14_000F => {
                    self.tilegen[0].control_w(((a - 0x14_0000) >> 1) as usize, data, mem_mask);
                }
                0x14_4000..=0x14_4FFF => {
                    self.tilegen[0].vram_w(0, ((a - 0x14_4000) >> 1) as usize, data, mem_mask);
                }
                0x14_6000..=0x14_6FFF => {
                    self.tilegen[0].vram_w(1, ((a - 0x14_6000) >> 1) as usize, data, mem_mask);
                }
                0x14_C000..=0x14_C7FF => {
                    write_word_ram(
                        &mut self.rowscroll[0],
                        ((a - 0x14_C000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x14_E000..=0x14_E7FF => {
                    write_word_ram(
                        &mut self.rowscroll[1],
                        ((a - 0x14_E000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x15_0000..=0x15_000F => {
                    self.tilegen[1].control_w(((a - 0x15_0000) >> 1) as usize, data, mem_mask);
                }
                0x15_4000..=0x15_4FFF => {
                    self.tilegen[1].vram_w(0, ((a - 0x15_4000) >> 1) as usize, data, mem_mask);
                }
                0x15_6000..=0x15_6FFF => {
                    self.tilegen[1].vram_w(1, ((a - 0x15_6000) >> 1) as usize, data, mem_mask);
                }
                0x15_C000..=0x15_C7FF => {
                    write_word_ram(
                        &mut self.rowscroll[2],
                        ((a - 0x15_C000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x15_E000..=0x15_E7FF => {
                    write_word_ram(
                        &mut self.rowscroll[3],
                        ((a - 0x15_E000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x17_FF2A => {
                    if (mem_mask & 0x00FF) != 0 {
                        self.audio.write_soundlatch((data & 0xFF) as u8);
                    }
                }
                0x18_0000..=0x18_7FFF => {
                    write_word_ram(
                        &mut self.main_ram,
                        ((a - 0x18_0000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x19_0000..=0x19_0007 => {
                    if (mem_mask & 0x00FF) != 0 {
                        self.write_irq(((a - 0x19_0000) >> 1) as usize, (data & 0xFF) as u8);
                    }
                }
                0x19_C000..=0x19_DFFF => {
                    self.palette.write_32_half(
                        ((a - 0x19_C000) >> 1) as usize,
                        data,
                        mem_mask,
                        true,
                    );
                }
                0x1B_4000 => {
                    self.spriteram_buf[0].copy_from_slice(&self.spriteram[0]);
                }
                _ => {}
            },
            CninjaVariant::Edrandy | CninjaVariant::Edrandc => match a {
                0x14_0000..=0x14_000F => {
                    self.tilegen[0].control_w(((a - 0x14_0000) >> 1) as usize, data, mem_mask);
                }
                0x14_4000..=0x14_4FFF => {
                    self.tilegen[0].vram_w(0, ((a - 0x14_4000) >> 1) as usize, data, mem_mask);
                }
                0x14_6000..=0x14_6FFF => {
                    self.tilegen[0].vram_w(1, ((a - 0x14_6000) >> 1) as usize, data, mem_mask);
                }
                0x14_C000..=0x14_C7FF => {
                    write_word_ram(
                        &mut self.rowscroll[0],
                        ((a - 0x14_C000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x14_E000..=0x14_E7FF => {
                    write_word_ram(
                        &mut self.rowscroll[1],
                        ((a - 0x14_E000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x15_0000..=0x15_000F => {
                    self.tilegen[1].control_w(((a - 0x15_0000) >> 1) as usize, data, mem_mask);
                }
                0x15_4000..=0x15_4FFF => {
                    self.tilegen[1].vram_w(0, ((a - 0x15_4000) >> 1) as usize, data, mem_mask);
                }
                0x15_6000..=0x15_6FFF => {
                    self.tilegen[1].vram_w(1, ((a - 0x15_6000) >> 1) as usize, data, mem_mask);
                }
                0x15_C000..=0x15_C7FF => {
                    write_word_ram(
                        &mut self.rowscroll[2],
                        ((a - 0x15_C000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x15_E000..=0x15_E7FF => {
                    write_word_ram(
                        &mut self.rowscroll[3],
                        ((a - 0x15_E000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x18_8000..=0x18_9FFF => {
                    self.palette.write_32_half(
                        ((a - 0x18_8000) >> 1) as usize,
                        data,
                        mem_mask,
                        true,
                    );
                }
                0x19_4000..=0x19_7FFF => {
                    write_word_ram(
                        &mut self.main_ram,
                        ((a - 0x19_4000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x19_8000..=0x19_BFFF => {
                    self.write_ioprot(0x19_8000, a - 0x19_8000, data, mem_mask)
                }
                0x1A_0000..=0x1A_3FFF => {
                    self.write_ioprot(0x1A_0000, a - 0x1A_0000, data, mem_mask)
                }
                0x1A_4000..=0x1A_4007 => {
                    if (mem_mask & 0x00FF) != 0 {
                        self.write_irq(((a - 0x1A_4000) >> 1) as usize, (data & 0xFF) as u8);
                    }
                }
                0x1A_C000 => {
                    self.spriteram_buf[0].copy_from_slice(&self.spriteram[0]);
                }
                0x1B_C000..=0x1B_C7FF => {
                    write_word_ram(
                        &mut self.spriteram[0],
                        ((a - 0x1B_C000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                _ => {}
            },
            CninjaVariant::Robocop2 => match a {
                0x14_0000..=0x14_000F => {
                    self.tilegen[0].control_w(((a - 0x14_0000) >> 1) as usize, data, mem_mask);
                }
                0x14_4000..=0x14_4FFF => {
                    self.tilegen[0].vram_w(0, ((a - 0x14_4000) >> 1) as usize, data, mem_mask);
                }
                0x14_6000..=0x14_6FFF => {
                    self.tilegen[0].vram_w(1, ((a - 0x14_6000) >> 1) as usize, data, mem_mask);
                }
                0x14_C000..=0x14_C7FF => {
                    write_word_ram(
                        &mut self.rowscroll[0],
                        ((a - 0x14_C000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x14_E000..=0x14_E7FF => {
                    write_word_ram(
                        &mut self.rowscroll[1],
                        ((a - 0x14_E000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x15_0000..=0x15_000F => {
                    self.tilegen[1].control_w(((a - 0x15_0000) >> 1) as usize, data, mem_mask);
                }
                0x15_4000..=0x15_4FFF => {
                    self.tilegen[1].vram_w(0, ((a - 0x15_4000) >> 1) as usize, data, mem_mask);
                }
                0x15_6000..=0x15_6FFF => {
                    self.tilegen[1].vram_w(1, ((a - 0x15_6000) >> 1) as usize, data, mem_mask);
                }
                0x15_C000..=0x15_C7FF => {
                    write_word_ram(
                        &mut self.rowscroll[2],
                        ((a - 0x15_C000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x15_E000..=0x15_E7FF => {
                    write_word_ram(
                        &mut self.rowscroll[3],
                        ((a - 0x15_E000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x18_0000..=0x18_07FF => {
                    write_word_ram(
                        &mut self.spriteram[0],
                        ((a - 0x18_0000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x18_C000..=0x18_FFFF => self.write_ioprot(0, a - 0x18_C000, data, mem_mask),
                0x19_8000 => {
                    self.spriteram_buf[0].copy_from_slice(&self.spriteram[0]);
                }
                0x1A_8000..=0x1A_9FFF => {
                    self.palette.write_32_half(
                        ((a - 0x1A_8000) >> 1) as usize,
                        data,
                        mem_mask,
                        true,
                    );
                }
                0x1B_0000..=0x1B_0007 => {
                    if (mem_mask & 0x00FF) != 0 {
                        self.write_irq(((a - 0x1B_0000) >> 1) as usize, (data & 0xFF) as u8);
                    }
                }
                0x1B_8000..=0x1B_BFFF => {
                    write_word_ram(
                        &mut self.main_ram,
                        ((a - 0x1B_8000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x1F_0000 => {
                    self.priority = (self.priority & !mem_mask) | (data & mem_mask);
                }
                _ => {}
            },
            CninjaVariant::Mutantf => match a {
                0x10_0000..=0x10_3FFF => {
                    write_word_ram(
                        &mut self.main_ram,
                        ((a - 0x10_0000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x12_0000..=0x12_07FF => {
                    write_word_ram(
                        &mut self.spriteram[0],
                        ((a - 0x12_0000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x14_0000..=0x14_07FF => {
                    write_word_ram(
                        &mut self.spriteram[1],
                        ((a - 0x14_0000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x16_0000..=0x16_1FFF => {
                    self.palette.write_32_half(
                        ((a - 0x16_0000) >> 1) as usize,
                        data,
                        mem_mask,
                        true,
                    );
                }
                0x18_0000 => {
                    self.priority = (self.priority & !mem_mask) | (data & mem_mask);
                }
                0x18_0002 => {
                    self.mutantf_vbl_irq = false;
                }
                0x1A_0000..=0x1A_3FFF => self.write_ioprot(0, a - 0x1A_0000, data, mem_mask),
                0x1C_0000 => {
                    self.spriteram_buf[0].copy_from_slice(&self.spriteram[0]);
                }
                0x1E_0000 => {
                    self.spriteram_buf[1].copy_from_slice(&self.spriteram[1]);
                }
                0x30_0000..=0x30_000F => {
                    self.tilegen[0].control_w(((a - 0x30_0000) >> 1) as usize, data, mem_mask);
                }
                0x30_4000..=0x30_5FFF => {
                    self.tilegen[0].vram_w(0, ((a - 0x30_4000) >> 1) as usize, data, mem_mask);
                }
                0x30_6000..=0x30_7FFF => {
                    self.tilegen[0].vram_w(1, ((a - 0x30_6000) >> 1) as usize, data, mem_mask);
                }
                0x30_8000..=0x30_87FF => {
                    write_word_ram(
                        &mut self.rowscroll[0],
                        ((a - 0x30_8000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x30_A000..=0x30_A7FF => {
                    write_word_ram(
                        &mut self.rowscroll[1],
                        ((a - 0x30_A000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x31_0000..=0x31_000F => {
                    self.tilegen[1].control_w(((a - 0x31_0000) >> 1) as usize, data, mem_mask);
                }
                0x31_4000..=0x31_5FFF => {
                    self.tilegen[1].vram_w(0, ((a - 0x31_4000) >> 1) as usize, data, mem_mask);
                }
                0x31_6000..=0x31_7FFF => {
                    self.tilegen[1].vram_w(1, ((a - 0x31_6000) >> 1) as usize, data, mem_mask);
                }
                0x31_8000..=0x31_87FF => {
                    write_word_ram(
                        &mut self.rowscroll[2],
                        ((a - 0x31_8000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                0x31_A000..=0x31_A7FF => {
                    write_word_ram(
                        &mut self.rowscroll[3],
                        ((a - 0x31_A000) >> 1) as usize,
                        data,
                        mem_mask,
                    );
                }
                _ => {}
            },
        }
    }

    fn read_irq(&mut self, reg: usize) -> u8 {
        match reg & 3 {
            1 => self.irq.scanline_r(),
            2 => self.irq.raster_irq_ack_r(),
            3 => self.irq.status_r(self.in_vblank),
            _ => 0,
        }
    }

    fn write_irq(&mut self, reg: usize, val: u8) {
        match reg & 3 {
            0 => self.irq.control_w(val),
            1 => self.irq.scanline_w(val),
            2 => self.irq.vblank_irq_ack_w(),
            _ => {}
        }
    }

    fn bank_offset(&self, chip: usize, layer: usize) -> u32 {
        let bv = u32::from(self.tilegen[chip].layers[layer].bankval);
        match self.variant {
            CninjaVariant::Robocop2 => {
                if chip == 0 && layer == 0 {
                    0
                } else {
                    (bv & 0x30) << 8
                }
            }
            CninjaVariant::Mutantf => {
                if chip == 0 && layer == 1 {
                    (bv & 0x20) << 9
                } else {
                    (bv & 0x30) << 8
                }
            }
            _ => {
                if chip == 1 {
                    if (bv & 0xF0) != 0 { 0x0000 } else { 0x1000 }
                } else {
                    0
                }
            }
        }
    }

    fn render_frame(&mut self) {
        let flip = self.tilegen[0].flip_screen();
        let no_cb = |_: &mut u32, _: &mut u32, _: usize, _: bool| {};
        let pri_cb = |raw_x: u16, _ext: bool| -> u8 {
            match raw_x & 0xC000 {
                0x0000 => 0x00,
                0x4000 => 0xF0,
                _ => 0xF0 | 0xCC,
            }
        };
        let col_cb = |raw_x: u16, _ext: bool| -> u16 { (raw_x >> 9) & 0x1F };

        match self.variant {
            CninjaVariant::Cninja | CninjaVariant::Cninjau | CninjaVariant::Stoneage => {
                self.sprgen[0].flip_screen = flip;
                self.screen.clear(self.palette.palette.get(512));

                let b1_1 = self.bank_offset(1, 1);
                let b1_0 = self.bank_offset(1, 0);
                self.tilegen[1].draw_playfield(
                    1,
                    &mut self.screen,
                    &self.palette.palette,
                    &self.chars,
                    &self.tiles2,
                    Some(&self.rowscroll[3]),
                    b1_1,
                    8,
                    DrawFlags::OPAQUE,
                    1,
                    0xFF,
                    no_cb,
                );
                self.tilegen[1].draw_playfield(
                    0,
                    &mut self.screen,
                    &self.palette.palette,
                    &self.chars,
                    &self.tiles2,
                    Some(&self.rowscroll[2]),
                    b1_0,
                    8,
                    DrawFlags::TRANSPARENT,
                    2,
                    0xFF,
                    no_cb,
                );
                self.tilegen[0].draw_playfield(
                    1,
                    &mut self.screen,
                    &self.palette.palette,
                    &self.chars,
                    &self.tiles1,
                    Some(&self.rowscroll[1]),
                    0,
                    8,
                    DrawFlags::LAYER1,
                    2,
                    0xFF,
                    no_cb,
                );
                self.tilegen[0].draw_playfield(
                    1,
                    &mut self.screen,
                    &self.palette.palette,
                    &self.chars,
                    &self.tiles1,
                    Some(&self.rowscroll[1]),
                    0,
                    8,
                    DrawFlags::LAYER0,
                    4,
                    0xFF,
                    no_cb,
                );
                self.sprgen[0].draw_sprites(
                    &mut self.screen,
                    &self.palette.palette,
                    &self.sprites1,
                    &self.spriteram_buf[0],
                    self.frame_count,
                    8,
                    768,
                    col_cb,
                    Some(pri_cb),
                );
                self.tilegen[0].draw_playfield(
                    0,
                    &mut self.screen,
                    &self.palette.palette,
                    &self.chars,
                    &self.tiles1,
                    Some(&self.rowscroll[0]),
                    0,
                    8,
                    DrawFlags::TRANSPARENT,
                    0,
                    0xFF,
                    no_cb,
                );
            }
            CninjaVariant::Cninjabl => {
                self.tilegen[1].layers[0].set_enable(true);
                self.tilegen[1].layers[1].set_enable(true);
                self.screen.clear(self.palette.palette.get(512));

                let b1_1 = self.bank_offset(1, 1);
                let b1_0 = self.bank_offset(1, 0);
                self.tilegen[1].draw_playfield(
                    1,
                    &mut self.screen,
                    &self.palette.palette,
                    &self.chars,
                    &self.tiles2,
                    Some(&self.rowscroll[3]),
                    b1_1,
                    8,
                    DrawFlags::OPAQUE,
                    1,
                    0xFF,
                    no_cb,
                );
                self.tilegen[1].draw_playfield(
                    0,
                    &mut self.screen,
                    &self.palette.palette,
                    &self.chars,
                    &self.tiles2,
                    Some(&self.rowscroll[2]),
                    b1_0,
                    8,
                    DrawFlags::TRANSPARENT,
                    2,
                    0xFF,
                    no_cb,
                );
                self.tilegen[0].draw_playfield(
                    1,
                    &mut self.screen,
                    &self.palette.palette,
                    &self.chars,
                    &self.tiles1,
                    Some(&self.rowscroll[1]),
                    0,
                    8,
                    DrawFlags::LAYER1,
                    2,
                    0xFF,
                    no_cb,
                );
                self.tilegen[0].draw_playfield(
                    1,
                    &mut self.screen,
                    &self.palette.palette,
                    &self.chars,
                    &self.tiles1,
                    Some(&self.rowscroll[1]),
                    0,
                    8,
                    DrawFlags::LAYER0,
                    4,
                    0xFF,
                    no_cb,
                );
                self.draw_cninjabl_sprites(flip);
                self.tilegen[0].draw_playfield(
                    0,
                    &mut self.screen,
                    &self.palette.palette,
                    &self.chars,
                    &self.tiles1,
                    Some(&self.rowscroll[0]),
                    0,
                    8,
                    DrawFlags::TRANSPARENT,
                    0,
                    0xFF,
                    no_cb,
                );
            }
            CninjaVariant::Edrandy | CninjaVariant::Edrandc => {
                self.sprgen[0].flip_screen = flip;
                self.screen.clear(self.palette.palette.get(0));

                let b1_1 = self.bank_offset(1, 1);
                let b1_0 = self.bank_offset(1, 0);
                self.tilegen[1].draw_playfield(
                    1,
                    &mut self.screen,
                    &self.palette.palette,
                    &self.chars,
                    &self.tiles2,
                    Some(&self.rowscroll[3]),
                    b1_1,
                    8,
                    DrawFlags::OPAQUE,
                    1,
                    0xFF,
                    no_cb,
                );
                self.tilegen[1].draw_playfield(
                    0,
                    &mut self.screen,
                    &self.palette.palette,
                    &self.chars,
                    &self.tiles2,
                    Some(&self.rowscroll[2]),
                    b1_0,
                    8,
                    DrawFlags::TRANSPARENT,
                    2,
                    0xFF,
                    no_cb,
                );
                self.tilegen[0].draw_playfield(
                    1,
                    &mut self.screen,
                    &self.palette.palette,
                    &self.chars,
                    &self.tiles1,
                    Some(&self.rowscroll[1]),
                    0,
                    8,
                    DrawFlags::TRANSPARENT,
                    4,
                    0xFF,
                    no_cb,
                );
                self.sprgen[0].draw_sprites(
                    &mut self.screen,
                    &self.palette.palette,
                    &self.sprites1,
                    &self.spriteram_buf[0],
                    self.frame_count,
                    8,
                    768,
                    col_cb,
                    Some(pri_cb),
                );
                self.tilegen[0].draw_playfield(
                    0,
                    &mut self.screen,
                    &self.palette.palette,
                    &self.chars,
                    &self.tiles1,
                    Some(&self.rowscroll[0]),
                    0,
                    8,
                    DrawFlags::TRANSPARENT,
                    0,
                    0xFF,
                    no_cb,
                );
            }
            CninjaVariant::Robocop2 => {
                self.sprgen[0].flip_screen = flip;
                self.screen.clear(self.palette.palette.get(0x200));

                let b0_1 = self.bank_offset(0, 1);
                let b1_0 = self.bank_offset(1, 0);
                let b1_1 = self.bank_offset(1, 1);
                let pri = self.priority;
                let mix_cb = |p: u16, p2: u16| (p & 0x070F) | ((p2 & 0x000F) << 4);

                if (pri & 4) == 0 {
                    self.tilegen[1].draw_playfield(
                        1,
                        &mut self.screen,
                        &self.palette.palette,
                        &self.chars,
                        &self.tiles2,
                        Some(&self.rowscroll[3]),
                        b1_1,
                        8,
                        DrawFlags::OPAQUE,
                        1,
                        0xFF,
                        no_cb,
                    );
                }

                if (pri & 8) != 0 {
                    self.tilegen[0].draw_playfield(
                        1,
                        &mut self.screen,
                        &self.palette.palette,
                        &self.chars,
                        &self.tiles1,
                        Some(&self.rowscroll[1]),
                        b0_1,
                        8,
                        DrawFlags::TRANSPARENT,
                        2,
                        0xFF,
                        no_cb,
                    );
                    if (pri & 4) != 0 {
                        self.tilegen[1].draw_combine_12(
                            &mut self.screen,
                            &self.palette.palette,
                            &self.tiles2,
                            Some(&self.rowscroll[2]),
                            b1_0,
                            b1_1,
                            8,
                            false,
                            4,
                            0xFF,
                            no_cb,
                            mix_cb,
                        );
                    } else {
                        self.tilegen[1].draw_playfield(
                            0,
                            &mut self.screen,
                            &self.palette.palette,
                            &self.chars,
                            &self.tiles2,
                            Some(&self.rowscroll[2]),
                            b1_0,
                            8,
                            DrawFlags::TRANSPARENT,
                            4,
                            0xFF,
                            no_cb,
                        );
                    }
                } else {
                    if (pri & 4) != 0 {
                        self.tilegen[1].draw_combine_12(
                            &mut self.screen,
                            &self.palette.palette,
                            &self.tiles2,
                            Some(&self.rowscroll[2]),
                            b1_0,
                            b1_1,
                            8,
                            false,
                            2,
                            0xFF,
                            no_cb,
                            mix_cb,
                        );
                    } else {
                        self.tilegen[1].draw_playfield(
                            0,
                            &mut self.screen,
                            &self.palette.palette,
                            &self.chars,
                            &self.tiles2,
                            Some(&self.rowscroll[2]),
                            b1_0,
                            8,
                            DrawFlags::TRANSPARENT,
                            2,
                            0xFF,
                            no_cb,
                        );
                    }
                    self.tilegen[0].draw_playfield(
                        1,
                        &mut self.screen,
                        &self.palette.palette,
                        &self.chars,
                        &self.tiles1,
                        Some(&self.rowscroll[1]),
                        b0_1,
                        8,
                        DrawFlags::TRANSPARENT,
                        4,
                        0xFF,
                        no_cb,
                    );
                }

                self.sprgen[0].draw_sprites(
                    &mut self.screen,
                    &self.palette.palette,
                    &self.sprites1,
                    &self.spriteram_buf[0],
                    self.frame_count,
                    8,
                    768,
                    col_cb,
                    Some(pri_cb),
                );
                self.tilegen[0].draw_playfield(
                    0,
                    &mut self.screen,
                    &self.palette.palette,
                    &self.chars,
                    &self.tiles1,
                    Some(&self.rowscroll[0]),
                    0,
                    8,
                    DrawFlags::TRANSPARENT,
                    0,
                    0xFF,
                    no_cb,
                );
            }
            CninjaVariant::Mutantf => {
                // Sprites are flipped relative to tilemaps.
                let spr_flip = !flip;
                self.sprgen[0].flip_screen = spr_flip;
                self.sprgen[1].flip_screen = spr_flip;
                let w = self.screen.width() as usize;
                let h = self.screen.height() as usize;

                draw_alt_format_to_raw_bitmap(
                    &mut self.raw_spr_buf[1],
                    w,
                    h,
                    &self.sprites2,
                    &self.spriteram_buf[1],
                    self.frame_count,
                    8,
                    spr_flip,
                );
                draw_alt_format_to_raw_bitmap(
                    &mut self.raw_spr_buf[0],
                    w,
                    h,
                    &self.sprites1,
                    &self.spriteram_buf[0],
                    self.frame_count,
                    8,
                    spr_flip,
                );

                self.screen.clear(self.palette.palette.get(0x400));
                let b0_0 = self.bank_offset(0, 0);
                let b0_1 = self.bank_offset(0, 1);
                let b1_0 = self.bank_offset(1, 0);
                let b1_1 = self.bank_offset(1, 1);

                self.tilegen[1].draw_playfield(
                    1,
                    &mut self.screen,
                    &self.palette.palette,
                    &self.chars,
                    &self.tiles2,
                    Some(&self.rowscroll[3]),
                    b1_1,
                    8,
                    DrawFlags::OPAQUE,
                    0,
                    0xFF,
                    no_cb,
                );
                self.tilegen[0].draw_playfield(
                    1,
                    &mut self.screen,
                    &self.palette.palette,
                    &self.chars,
                    &self.tiles1,
                    Some(&self.rowscroll[1]),
                    b0_1,
                    8,
                    DrawFlags::TRANSPARENT,
                    0,
                    0xFF,
                    no_cb,
                );
                self.tilegen[1].draw_playfield(
                    0,
                    &mut self.screen,
                    &self.palette.palette,
                    &self.chars,
                    &self.tiles2,
                    Some(&self.rowscroll[2]),
                    b1_0,
                    8,
                    DrawFlags::TRANSPARENT,
                    0,
                    0xFF,
                    no_cb,
                );

                if (self.priority & 1) != 0 {
                    self.sprgen[0].copy_sprite_bitmap(
                        &mut self.screen,
                        &self.palette.palette,
                        &self.raw_spr_buf[0],
                        0x0000,
                        0x0000,
                        0x100,
                        0x1FF,
                        0xFF,
                    );
                    self.sprgen[1].copy_sprite_bitmap(
                        &mut self.screen,
                        &self.palette.palette,
                        &self.raw_spr_buf[1],
                        0x0000,
                        0x0000,
                        1024 + 768,
                        0x0FF,
                        0x80,
                    );
                } else {
                    self.sprgen[1].copy_sprite_bitmap(
                        &mut self.screen,
                        &self.palette.palette,
                        &self.raw_spr_buf[1],
                        0x0000,
                        0x0000,
                        1024 + 768,
                        0x0FF,
                        0x80,
                    );
                    self.sprgen[0].copy_sprite_bitmap(
                        &mut self.screen,
                        &self.palette.palette,
                        &self.raw_spr_buf[0],
                        0x0000,
                        0x0000,
                        0x100,
                        0x1FF,
                        0xFF,
                    );
                }

                self.tilegen[0].draw_playfield(
                    0,
                    &mut self.screen,
                    &self.palette.palette,
                    &self.chars,
                    &self.tiles1,
                    Some(&self.rowscroll[0]),
                    b0_0,
                    8,
                    DrawFlags::TRANSPARENT,
                    0,
                    0xFF,
                    no_cb,
                );
            }
        }
    }

    fn draw_cninjabl_sprites(&mut self, flip: bool) {
        let buf = &self.spriteram_buf[0];
        let mut endoffs = 0x400usize - 4;
        for offs in (0..0x400 - 4).step_by(4) {
            if buf[offs + 1] == 0x180 {
                endoffs = offs;
                break;
            }
        }

        let screen_w = self.screen.width() as i32;
        let screen_h = self.screen.height() as i32;

        let mut offs = endoffs as isize;
        while offs >= 0 {
            let o = offs as usize;
            let mut sprite = i32::from(buf[o]);
            let raw_y = buf[o + 1];
            if sprite != 0 {
                let raw_x = buf[o + 2];
                let pri_mask: u8 = match raw_x & 0xC000 {
                    0x0000 => 0x00,
                    0x4000 => 0xF0,
                    _ => 0xF0 | 0xCC,
                };
                let flash = (raw_y & 0x1000) != 0;
                if !(flash && (self.frame_count & 1) != 0) {
                    let colour = usize::from((raw_x >> 9) & 0x1F);
                    let mut fx = (raw_y & 0x2000) != 0;
                    let mut fy = (raw_y & 0x4000) != 0;
                    let mut multi = (1i32 << ((raw_y & 0x0600) >> 9)) - 1;

                    let mut y = i32::from(raw_y) - multi * 16 + 4;
                    let mut x = i32::from(raw_x & 0x01FF);
                    y &= 0x01FF;
                    if x >= 256 {
                        x -= 512;
                    }
                    if y >= 256 {
                        y -= 512;
                    }
                    x = 240 - x;
                    y = 240 - y;

                    let inc = if fy {
                        -1
                    } else {
                        sprite += multi;
                        1
                    };
                    let mult = if flip {
                        y = 240 - y;
                        x = 240 - x;
                        fx = !fx;
                        fy = !fy;
                        16
                    } else {
                        -16
                    };

                    let col_base = 768 + (colour << 4);
                    while multi >= 0 {
                        let code = (sprite - multi * inc) as usize;
                        let ypos = y + mult * multi - 8;
                        let tile = self.sprites1.tile(code);
                        if !tile.is_empty()
                            && x < screen_w
                            && x + 16 > 0
                            && ypos < screen_h
                            && ypos + 16 > 0
                        {
                            for py in 0..16i32 {
                                let sy = ypos + py;
                                if sy < 0 || sy >= screen_h {
                                    continue;
                                }
                                let src_y = if fy { 15 - py } else { py } as usize;
                                let row = src_y * 16;
                                for px in 0..16i32 {
                                    let sx = x + px;
                                    if sx < 0 || sx >= screen_w {
                                        continue;
                                    }
                                    let src_x = if fx { 15 - px } else { px } as usize;
                                    let pen = tile[row + src_x];
                                    if pen == 0 {
                                        continue;
                                    }
                                    if (self.screen.priority_at(sx as u32, sy as u32) & pri_mask)
                                        == 0
                                    {
                                        self.screen.set_pixel_with_prio(
                                            sx as u32,
                                            sy as u32,
                                            self.palette.palette.get(col_base + usize::from(pen)),
                                            0x80,
                                            0xFF,
                                        );
                                    }
                                }
                            }
                        }
                        multi -= 1;
                    }
                }
            }
            offs -= 4;
        }
    }
}

impl M68kBus for CninjaBoard {
    fn read_byte(&mut self, addr: u32, at: u64) -> u8 {
        let a = addr & 0x00FF_FFFF;
        if a < self.main_rom.len() as u32 {
            return read_rom_u8(&self.main_rom, a as usize);
        }
        self.vblank_at(at);
        let w = self.read_word_hw(a);
        if (a & 1) == 0 { (w >> 8) as u8 } else { (w & 0xFF) as u8 }
    }

    fn read_word(&mut self, addr: u32, at: u64) -> u16 {
        self.vblank_at(at);
        self.read_word_hw(addr)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let a = addr & 0x00FF_FFFF;
        if (a & 1) == 0 {
            self.write_word_hw(a, u16::from(val) << 8, 0xFF00);
        } else {
            self.write_word_hw(a, u16::from(val), 0x00FF);
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.write_word_hw(addr, val, 0xFFFF);
    }

    fn ipl(&mut self, at: u64) -> u8 {
        self.ipl_seen(at.saturating_sub(4))
    }

    fn ipl_sampled(&mut self, sample: u64, _at: u64) -> u8 {
        self.ipl_seen(sample)
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if self.variant == CninjaVariant::Mutantf && level == 6 {
            self.mutantf_vbl_irq = false;
        }
        None
    }
}

impl ArcadeDriver for CninjaBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        match self.variant {
            CninjaVariant::Stoneage | CninjaVariant::Cninjabl => {
                "M68000 @ 12 MHz + Z80 + YM2151 + OKI6295, dual DECO16IC + DECO52".to_owned()
            }
            CninjaVariant::Mutantf => {
                "M68000 @ 14 MHz + HuC6280 + YM2151 + 2x OKI6295, dual DECO16IC + dual DECO52 (alt/alpha)".to_owned()
            }
            CninjaVariant::Robocop2 => {
                "M68000 @ 14 MHz + HuC6280 + YM2203 + YM2151 + 2x OKI6295, dual DECO16IC (8bpp) + DECO52".to_owned()
            }
            _ => {
                "M68000 @ 12 MHz + HuC6280 + YM2203 + YM2151 + 2x OKI6295, dual DECO16IC + DECO52".to_owned()
            }
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.input = *input;
        let refresh = self.variant.refresh_hz();
        // 376 or 442 x 274 pixels at 6 or 7 MHz (`cninja.cpp` `set_raw`): frames start at VBLANK
        // (line 248), none raised at power on; the 68000 runs on the frame grid.
        let (num, den) =
            if self.variant.is_wide() { (7_000_000, 442 * 274) } else { (6_000_000, 376 * 274) };
        let (start, span) = frame_grid(
            self.cpu.cycles(),
            self.variant.cpu_clock_hz(),
            self.config.cpu_speed_percent,
            num,
            den,
        );
        let lines = i64::from(CNINJA_TOTAL_LINES);
        // 34 lines of 274 are VBLANK (lines 248 to 7).
        self.vblank_until = (start + span * 34 / lines).max(0) as u64;
        self.frame_until = (start + span) as u64;

        let stereo_frames = stereo_frames_per_video_frame(DEFAULT_SAMPLE_RATE, refresh);
        self.mixer.begin_frame(stereo_frames);

        let mut cpu = core::mem::take(&mut self.cpu);
        for l in 0..CNINJA_TOTAL_LINES {
            let line = (CNINJA_VIS_BOTTOM + 1 + l) % CNINJA_TOTAL_LINES;
            let timed = start >= 0 || l > 0;

            let prev = self.ipl_now();
            if self.variant == CninjaVariant::Mutantf {
                if l == 0 && timed {
                    self.mutantf_vbl_irq = true;
                }
            } else if timed {
                self.irq.step_scanline(line, CNINJA_VIS_TOP, CNINJA_VIS_BOTTOM);
            }
            if self.ipl_now() != prev {
                self.ipl_prev = prev;
                self.ipl_at = (start + span * i64::from(l) / lines).max(0) as u64;
                cpu.invalidate_irq_cache();
            }
            let target = (start + span * (i64::from(l) + 1) / lines) as u64;
            crate::trace::run_m68k(&mut cpu, self, target, |_| true);
        }
        self.cpu = cpu;

        self.audio.step_frame(refresh, render_audio, &mut self.mixer);
        self.mixer.finish_frame(false);

        if render_video {
            self.render_frame();
        }
        self.frame_count = self.frame_count.wrapping_add(1);
    }

    fn reset(&mut self) {
        self.main_ram.fill(0);
        for tg in &mut self.tilegen {
            tg.reset();
        }
        for rs in &mut self.rowscroll {
            rs.fill(0);
        }
        for sr in &mut self.spriteram {
            sr.fill(0);
        }
        for sb in &mut self.spriteram_buf {
            sb.fill(0);
        }
        for sp in &mut self.sprgen {
            sp.reset();
        }
        self.palette.reset();
        self.irq.reset();
        if let Some(p) = &mut self.ioprot {
            p.reset();
        }
        self.priority = 0;
        self.mutantf_vbl_irq = false;
        self.in_vblank = false;
        self.audio.reset();
        self.mixer.reset();
        self.frame_count = 0;

        let mut cpu = core::mem::take(&mut self.cpu);
        crate::m68k::reset(&mut cpu, self);
        self.cpu = cpu;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        self.screen.video_frame()
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"CNJA", 1, |io, _| {
            self.cpu.state(io);
            self.main_ram.state(io);
            self.tilegen[0].state(io);
            self.tilegen[1].state(io);
            for rs in &mut self.rowscroll {
                rs.state(io);
            }
            for sr in &mut self.spriteram {
                sr.state(io);
            }
            for sb in &mut self.spriteram_buf {
                sb.state(io);
            }
            self.sprgen[0].state(io);
            self.sprgen[1].state(io);
            self.palette.state(io);
            self.irq.state(io);
            if let Some(p) = &mut self.ioprot {
                p.state(io);
            }
            self.priority.state(io);
            self.mutantf_vbl_irq.state(io);
            self.in_vblank.state(io);
            self.audio.state(io);
            self.frame_count.state(io);
        });
    }

    fn system_ram_words(&self) -> Option<&[u16]> {
        Some(&self.main_ram)
    }
}
