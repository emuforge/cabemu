//! Mid-80s Technos Japan 6809/6502 arcade board family drivers:
//!
//! 1. `technos_renegade`: Renegade / Nekketsu Kouha Kunio-kun (`renegade.cpp`)
//!    M6502 main + MC6809 audio + optional MC68705P5 MCU + YM3526 + MSM5205.
//! 2. `technos_matmania`: Mat Mania / Exciting Hour / Mania Challenge (`matmania.cpp`)
//!    M6502 main + M6502/MC6809E audio + optional MC68705P5 MCU + dual AY-3-8910 / YM3526 + DAC.
//! 3. `technos_xain`: Xain'd Sleena / Solar-Warrior (`xain.cpp`, `xain_v.cpp`, `xain.h`)
//!    MC6809E main + MC6809E sub + MC6809 audio + optional MC68705P5 MCU + dual YM2203.
//! 4. `technos_vball`: U.S. Championship V'ball (`vball.cpp`)
//!    M6502 main + Z80 audio + YM2151 + OKI6295 (4-player and 2-player variants).
//! 5. `technos_spdodgeb`: Super Dodge Ball / Nekketsu Koukou Dodgeball Bu (`spdodgeb.cpp`)
//!    M6502 main + MC6809 audio + HD63701Y0 MCU + YM3812 + dual MSM5205.
//!
//! Hardware architecture derived from audited MAME `mame0289` BSD-3-Clause sources
//! (`src/mame/technos/*.cpp` and `src/mame/shared/taito68705.cpp`).
#![forbid(unsafe_code)]

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{
    DAC, DOUBLE, MSM5205, MSM6295, OPL, SSG, YM2151, YM2203_FM, YM2203_SSG, half, route,
};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_6502::{Bus as M6502Bus, Cpu as M6502Cpu, Variant as M6502Variant};
use forge_m6800::{Bus as M6800Bus, Cpu as M6800Cpu, Variant as M6800Variant, tcsr as m6800_tcsr};
use forge_m6809::{Bus as M6809Bus, Cpu as M6809Cpu};
use forge_msm5205::{BitWidth, Msm5205};
use forge_oki6295::Oki6295;
use forge_opl::Opl;
use forge_state::{StateIo, Stateful};
use forge_ym2149::Ym2149;
use forge_ym2151::Ym2151;
use forge_ym2203::Ym2203;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{
    GfxLayout, SoundLatch, Taito68705Mcu, blit_tile, decode_gfx_count, pal4bit, player_dirs,
    state_palette, technos_444_bgr,
};
use super::m6809_roms::ROM_SETS;
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Total scanlines per frame across all 5 Technos 12 MHz / 2 raster boards (`384 x 272`).
const TOTAL_SCANLINES: usize = 272;

/// Numerator for fractional 44.1 kHz frame sample accumulator (`44100 * 384 * 272`).
const AUDIO_FRAME_NUM: u64 = (DEFAULT_SAMPLE_RATE as u64) * 384 * 272;

/// Denominator for fractional 44.1 kHz frame sample accumulator (`6_000_000 Hz` pixel clock).
const AUDIO_FRAME_DEN: u64 = 6_000_000;

/// Returns all 5 mid-80s Technos 6809/6502 board driver factories.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    static DRIVERS: &[DriverFactory] = &[
        DriverFactory {
            driver_id: "technos_renegade",
            family_name: "Technos Renegade / Kunio-kun",
            create: create_renegade,
        },
        DriverFactory {
            driver_id: "technos_matmania",
            family_name: "Technos Mat Mania / Mania Challenge",
            create: create_matmania,
        },
        DriverFactory {
            driver_id: "technos_xain",
            family_name: "Technos Xain'd Sleena / Solar-Warrior",
            create: create_xain,
        },
        DriverFactory {
            driver_id: "technos_vball",
            family_name: "Technos U.S. Championship V'ball",
            create: create_vball,
        },
        DriverFactory {
            driver_id: "technos_spdodgeb",
            family_name: "Technos Super Dodge Ball",
            create: create_spdodgeb,
        },
    ];
    DRIVERS
}

/// Returns all 21 static ROM set descriptors for mid-80s Technos 6809/6502 boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    ROM_SETS.to_vec()
}

/// Computes the exact number of stereo output frames for this video frame using a fractional accumulator.
#[inline]
fn next_audio_frames(frac: &mut u64) -> usize {
    *frac = frac.wrapping_add(AUDIO_FRAME_NUM);
    let n = (*frac / AUDIO_FRAME_DEN) as usize;
    *frac %= AUDIO_FRAME_DEN;
    n
}

/// Scales a per-scanline CPU cycle budget by `cpu_speed_percent` (`50..=200`).
#[inline]
fn scale_cycles(base: u64, speed_pct: u32) -> u64 {
    let pct = u64::from(speed_pct.clamp(50, 200));
    ((base * pct) / 100).max(1)
}

/// Converts a 4-bit resistor-weighted Technos color PROM nibble (`0x0e, 0x1f, 0x43, 0x8f`) to 8-bit.
#[inline]
const fn weighted_4bit(nibble: u8) -> u8 {
    let b0 = if (nibble & 1) != 0 { 0x0E } else { 0 };
    let b1 = if (nibble & 2) != 0 { 0x1F } else { 0 };
    let b2 = if (nibble & 4) != 0 { 0x43 } else { 0 };
    let b3 = if (nibble & 8) != 0 { 0x8F } else { 0 };
    b0 + b1 + b2 + b3
}

/// Converts an MAME 0-based scanline (`0..272`) to Technos `vcount` (shared by `xain` and `vball`).
#[inline]
const fn technos_scanline_to_vcount(scanline: usize) -> usize {
    let vcount = scanline + 8;
    if vcount < 0x100 { vcount } else { (vcount - 0x18) | 0x100 }
}

/// Copies a ROM slice into a fixed-length vector, zero-padding if shorter.
fn copy_padded(src: &[u8], len: usize, fill: u8) -> Vec<u8> {
    let mut out = vec![fill; len];
    let n = src.len().min(len);
    out[..n].copy_from_slice(&src[..n]);
    out
}

/// Steps a `forge_6502::Cpu` until its cycle count reaches `target`: callers give each line's end on
/// the frame's grid, so an instruction that runs past a line's end shortens the next line.
fn step_6502(cpu: &mut M6502Cpu, bus: &mut impl M6502Bus, target: u64) {
    if crate::trace::active() {
        // The developer trace in MAME's 6502 layout: `PC A X Y P S cycles`; MAME shows P with
        // its B bit set.
        let mut lines = String::new();
        while cpu.cycles() < target && !cpu.halted() {
            lines.push_str(&format!(
                "{:04X} {:02X} {:02X} {:02X} {:02X} {:02X} {}\n",
                cpu.pc,
                cpu.a,
                cpu.x,
                cpu.y,
                cpu.p | 0x10,
                cpu.s,
                cpu.cycles()
            ));
            cpu.step(bus);
        }
        crate::trace::write_lines(&lines);
        return;
    }
    while cpu.cycles() < target && !cpu.halted() {
        cpu.step(bus);
    }
}

/// Steps a `forge_m6809::Cpu` for `cycles` E-clock cycles.
fn step_6809(cpu: &mut M6809Cpu, bus: &mut impl M6809Bus, cycles: u64) -> u64 {
    let mut ran = 0u64;
    while ran < cycles {
        ran += u64::from(cpu.step(bus));
    }
    ran
}

/// Writes one RGBA pixel into `fb` at `(x, y)` without bounds branching when clipped.
#[inline]
fn put_px(fb: &mut Framebuffer, x: usize, y: usize, col: [u8; 4]) {
    let w = fb.width() as usize;
    let h = fb.height() as usize;
    if x < w && y < h {
        let off = (y * w + x) * 4;
        fb.rgba_mut()[off..off + 4].copy_from_slice(&col);
    }
}

// ============================================================================
// 1. Technos Renegade / Nekketsu Kouha Kunio-kun (`renegade.cpp`)
// ============================================================================

const RENEGADE_CHAR_X: [usize; 8] = [1, 0, 65, 64, 129, 128, 193, 192];
const RENEGADE_CHAR_Y: [usize; 8] = [0, 8, 16, 24, 32, 40, 48, 56];
const RENEGADE_TILE_X: [usize; 16] =
    [3, 2, 1, 0, 131, 130, 129, 128, 259, 258, 257, 256, 387, 386, 385, 384];
const RENEGADE_TILE_Y: [usize; 16] =
    [0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120];

/// Decodes `chunks * 4` banks of 256 16x16 3bpp Renegade tiles/sprites into a flat atlas.
fn decode_renegade_16x16(rom: &[u8], chunks: usize) -> Vec<u8> {
    let layouts: [[usize; 3]; 4] = [
        [4, 0x8000 * 8, 0x8000 * 8 + 4],
        [0, 0xC000 * 8, 0xC000 * 8 + 4],
        [0x4000 * 8 + 4, 0x10000 * 8, 0x10000 * 8 + 4],
        [0x4000 * 8, 0x14000 * 8, 0x14000 * 8 + 4],
    ];
    let mut out = Vec::with_capacity(chunks * 4 * 256 * 256);
    for c in 0..chunks {
        let base = c * 0x18000;
        let slice = if base < rom.len() { &rom[base..] } else { &[] };
        for planes in &layouts {
            let layout = GfxLayout {
                width: 16,
                height: 16,
                plane_offsets: planes,
                x_offsets: &RENEGADE_TILE_X,
                y_offsets: &RENEGADE_TILE_Y,
                char_increment: 64 * 8,
            };
            out.extend_from_slice(&decode_gfx_count(slice, &layout, 256));
        }
    }
    out
}

struct RenegadeBoard {
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    adpcm_rom: Vec<u8>,
    work_ram: Vec<u8>,
    fg_vram: Vec<u8>,
    bg_vram: Vec<u8>,
    spriteram: Vec<u8>,
    pal_lo: Vec<u8>,
    pal_hi: Vec<u8>,
    palette: [[u8; 4]; 256],
    audio_ram: Vec<u8>,
    rom_bank: u8,
    scrollx: u16,
    flipscreen: bool,
    main_nmi: bool,
    main_irq: bool,
    vblank: bool,
    soundlatch: SoundLatch,
    mcu: Option<Taito68705Mcu>,
    opl: Opl,
    msm: Msm5205,
    adpcm_pos: u32,
    adpcm_end: u32,
    adpcm_playing: bool,
    audio_nmi: bool,
    in0: u8,
    in1: u8,
    dsw1: u8,
    dsw2_base: u8,
}

impl RenegadeBoard {
    fn new(
        main_rom: Vec<u8>,
        audio_rom: Vec<u8>,
        adpcm_rom: Vec<u8>,
        mcu_rom: Option<&[u8]>,
    ) -> Self {
        let mut msm = Msm5205::new();
        msm.set_bit_width(BitWidth::Bit4);
        msm.set_reset(true);
        Self {
            main_rom,
            audio_rom,
            adpcm_rom,
            work_ram: vec![0; 0x1800],
            fg_vram: vec![0; 0x0800],
            bg_vram: vec![0; 0x0800],
            spriteram: vec![0; 0x0200],
            pal_lo: vec![0; 0x0100],
            pal_hi: vec![0; 0x0100],
            palette: [[0, 0, 0, 0xFF]; 256],
            audio_ram: vec![0; 0x1000],
            rom_bank: 0,
            scrollx: 0,
            flipscreen: false,
            main_nmi: false,
            main_irq: false,
            vblank: false,
            soundlatch: SoundLatch::default(),
            mcu: mcu_rom.map(Taito68705Mcu::new),
            opl: Opl::ym3526(),
            msm,
            adpcm_pos: 0,
            adpcm_end: 0,
            adpcm_playing: false,
            audio_nmi: true,
            in0: 0xFF,
            in1: 0xFF,
            dsw1: 0xBF,
            dsw2_base: 0x8F,
        }
    }

    fn reset(&mut self) {
        self.work_ram.fill(0);
        self.fg_vram.fill(0);
        self.bg_vram.fill(0);
        self.spriteram.fill(0);
        self.pal_lo.fill(0);
        self.pal_hi.fill(0);
        self.palette.fill([0, 0, 0, 0xFF]);
        self.audio_ram.fill(0);
        self.rom_bank = 0;
        self.scrollx = 0;
        self.flipscreen = false;
        self.main_nmi = false;
        self.main_irq = false;
        self.vblank = false;
        self.soundlatch.reset();
        if let Some(mcu) = &mut self.mcu {
            mcu.reset();
        }
        self.opl.reset();
        self.msm.reset();
        self.msm.set_reset(true);
        self.adpcm_pos = 0;
        self.adpcm_end = 0;
        self.adpcm_playing = false;
        self.audio_nmi = true;
    }

    fn update_inputs(&mut self, input: &FrameInput, config: &DriverConfig) {
        let (u1, d1, l1, r1) = player_dirs(input, 0);
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let mut in0 = 0xFFu8;
        if r1 {
            in0 &= !0x01;
        }
        if l1 {
            in0 &= !0x02;
        }
        if u1 {
            in0 &= !0x04;
        }
        if d1 {
            in0 &= !0x08;
        }
        if p1.has(ArcadePad::BTN1) {
            in0 &= !0x10;
        }
        if p1.has(ArcadePad::BTN2) {
            in0 &= !0x20;
        }
        if p1.has(ArcadePad::START) {
            in0 &= !0x40;
        }
        if p2.has(ArcadePad::START) {
            in0 &= !0x80;
        }
        self.in0 = in0;

        let (u2, d2, l2, r2) = player_dirs(input, 1);
        let mut in1 = 0xFFu8;
        if r2 {
            in1 &= !0x01;
        }
        if l2 {
            in1 &= !0x02;
        }
        if u2 {
            in1 &= !0x04;
        }
        if d2 {
            in1 &= !0x08;
        }
        if p2.has(ArcadePad::BTN1) {
            in1 &= !0x10;
        }
        if p2.has(ArcadePad::BTN2) {
            in1 &= !0x20;
        }
        if p1.has(ArcadePad::COIN) {
            in1 &= !0x40;
        }
        if p2.has(ArcadePad::COIN) {
            in1 &= !0x80;
        }
        self.in1 = in1;

        let diff_bits = match config.difficulty {
            Difficulty::Easiest | Difficulty::Easy => 0x02,
            Difficulty::Default | Difficulty::Normal => 0x03,
            Difficulty::Hard => 0x01,
            Difficulty::Hardest => 0x00,
        };
        let mut dsw2 = diff_bits | 0x8C;
        if p1.has(ArcadePad::BTN3) {
            dsw2 &= !0x04;
        }
        if p2.has(ArcadePad::BTN3) {
            dsw2 &= !0x08;
        }
        if input.service_active || p1.has(ArcadePad::SERVICE) {
            dsw2 &= !0x80;
        }
        self.dsw2_base = dsw2;
        self.dsw1 = 0xBF;
    }

    fn read_dsw2(&self) -> u8 {
        let mut v = self.dsw2_base & !0x70;
        if let Some(mcu) = &self.mcu {
            if !mcu.host_semaphore_r() {
                v |= 0x10;
            }
            if !mcu.mcu_semaphore_r() {
                v |= 0x20;
            }
        }
        if self.vblank {
            v |= 0x40;
        }
        v
    }

    fn tick_adpcm(&mut self, clocks: u32) {
        self.msm.step_clocks(clocks);
        if self.msm.take_vck_edge() && self.adpcm_playing {
            if self.adpcm_pos >= self.adpcm_end {
                self.msm.set_reset(true);
                self.adpcm_playing = false;
                self.audio_nmi = true;
            } else {
                let byte_idx = (self.adpcm_pos / 2) as usize;
                let data = self.adpcm_rom.get(byte_idx).copied().unwrap_or(0);
                let nib = if (self.adpcm_pos & 1) != 0 { data & 0x0F } else { data >> 4 };
                self.msm.write_data(nib);
                self.adpcm_pos = self.adpcm_pos.wrapping_add(1);
            }
        }
    }
}

struct RenegadeMainBus<'a>(&'a mut RenegadeBoard);

impl M6502Bus for RenegadeMainBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        let b = &mut *self.0;
        match addr {
            0x0000..=0x17FF => b.work_ram[usize::from(addr)],
            0x1800..=0x1FFF => b.fg_vram[usize::from(addr - 0x1800)],
            0x2000..=0x27FF => b.spriteram[usize::from(addr & 0x01FF)],
            0x2800..=0x2FFF => b.bg_vram[usize::from(addr - 0x2800)],
            0x3000..=0x30FF => b.pal_lo[usize::from(addr - 0x3000)],
            0x3100..=0x31FF => b.pal_hi[usize::from(addr - 0x3100)],
            0x3800 => b.in0,
            0x3801 => b.in1,
            0x3802 => b.read_dsw2(),
            0x3803 => b.dsw1,
            0x3804 => b.mcu.as_mut().map_or(0xFF, Taito68705Mcu::data_r),
            0x3805 => {
                if let Some(mcu) = &mut b.mcu {
                    mcu.set_reset(true);
                    mcu.set_reset(false);
                }
                0
            }
            0x4000..=0x7FFF => {
                let off = usize::from(b.rom_bank & 1) * 0x4000 + usize::from(addr - 0x4000);
                b.main_rom[off]
            }
            0x8000..=0xFFFF => b.main_rom[usize::from(addr)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        let b = &mut *self.0;
        match addr {
            0x0000..=0x17FF => b.work_ram[usize::from(addr)] = val,
            0x1800..=0x1FFF => b.fg_vram[usize::from(addr - 0x1800)] = val,
            0x2000..=0x27FF => b.spriteram[usize::from(addr & 0x01FF)] = val,
            0x2800..=0x2FFF => b.bg_vram[usize::from(addr - 0x2800)] = val,
            0x3000..=0x30FF => {
                let idx = usize::from(addr - 0x3000);
                b.pal_lo[idx] = val;
                b.palette[idx] = technos_444_bgr(b.pal_hi[idx], b.pal_lo[idx]);
            }
            0x3100..=0x31FF => {
                let idx = usize::from(addr - 0x3100);
                b.pal_hi[idx] = val;
                b.palette[idx] = technos_444_bgr(b.pal_hi[idx], b.pal_lo[idx]);
            }
            0x3800 => b.scrollx = (b.scrollx & 0xFF00) | u16::from(val),
            0x3801 => b.scrollx = (b.scrollx & 0x00FF) | (u16::from(val) << 8),
            0x3802 => b.soundlatch.write(val),
            0x3803 => b.flipscreen = (val & 1) == 0,
            0x3804 => {
                if let Some(mcu) = &mut b.mcu {
                    mcu.data_w(val);
                    mcu.step_cycles(64);
                }
            }
            0x3805 => b.rom_bank = val & 1,
            0x3806 => b.main_nmi = false,
            0x3807 => b.main_irq = false,
            _ => {}
        }
    }

    fn nmi(&mut self) -> bool {
        self.0.main_nmi
    }

    fn irq(&mut self) -> bool {
        self.0.main_irq
    }
}

struct RenegadeAudioBus<'a>(&'a mut RenegadeBoard);

impl M6809Bus for RenegadeAudioBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        let b = &mut *self.0;
        match addr {
            0x0000..=0x0FFF => b.audio_ram[usize::from(addr)],
            0x1000..=0x17FF => b.soundlatch.read(),
            0x2800..=0x2FFF => b.opl.read_port((addr & 1) as u8),
            0x3800..=0x7FFF => 0x00,
            0x8000..=0xFFFF => b.audio_rom[usize::from(addr - 0x8000)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        let b = &mut *self.0;
        match addr {
            0x0000..=0x0FFF => b.audio_ram[usize::from(addr)] = val,
            0x1800..=0x1FFF => {
                b.msm.set_reset(false);
                b.adpcm_playing = true;
                b.audio_nmi = false;
            }
            0x2000..=0x27FF => {
                let chip_base = match val & 0x1C {
                    0x18 => 0u32,
                    0x14 => 0x8000 * 2,
                    0x0C => 0x10000 * 2,
                    _ => {
                        b.adpcm_pos = 0;
                        b.adpcm_end = 0;
                        return;
                    }
                };
                b.adpcm_pos = chip_base | (u32::from(val & 0x03) * 0x2000 * 2);
                b.adpcm_end = b.adpcm_pos + 0x2000 * 2;
                b.msm.set_s1_s2((val & 0x20) != 0, false);
            }
            0x2800..=0x2FFF => b.opl.write_port((addr & 1) as u8, val),
            0x3000..=0x37FF => {
                b.msm.set_reset(true);
                b.adpcm_playing = false;
                b.audio_nmi = true;
            }
            _ => {}
        }
    }
}

struct RenegadeDriver {
    desc: &'static RomSetDesc,
    config: DriverConfig,
    main_cpu: M6502Cpu,
    audio_cpu: M6809Cpu,
    board: RenegadeBoard,
    chars_gfx: Vec<u8>,
    chars_count: usize,
    tiles_gfx: Vec<u8>,
    tiles_count: usize,
    sprites_gfx: Vec<u8>,
    sprites_count: usize,
    fb: Framebuffer,
    mixer: AudioMixer,
    ym_buf: Vec<i16>,
    msm_buf: Vec<i16>,
    opl_clk_rem: u32,
    audio_frac: u64,
}

impl RenegadeDriver {
    fn render_frame(&mut self) {
        self.fb.clear([0, 0, 0, 0xFF]);
        let flip = self.board.flipscreen;
        let scrollx = i32::from(self.board.scrollx);

        // 1. Background 16x16 tilemap (64 x 16 = 1024 x 256), scrolldx(256, 0), scrolldy(10, 10).
        // Visible screen lines 19..257 map to framebuffer rows 0..238.
        for fb_y in 0..238usize {
            let screen_y = (fb_y + 19) as i32;
            let map_y =
                if flip { (265 - screen_y) & 0xFF } else { (screen_y - 10) & 0xFF } as usize;
            let tile_row = map_y >> 4;
            let py = map_y & 15;
            for fb_x in 0..256usize {
                let map_x = if flip {
                    (1023 - fb_x as i32 + scrollx) & 0x3FF
                } else {
                    (fb_x as i32 + scrollx - 256) & 0x3FF
                } as usize;
                let tile_col = map_x >> 4;
                let px = map_x & 15;
                let idx = tile_row * 64 + tile_col;
                let code = usize::from(self.board.bg_vram[idx]);
                let attr = self.board.bg_vram[idx + 0x400];
                let bank = usize::from(attr & 7);
                let color = usize::from(attr >> 5);
                let tile_idx = (bank * 256 + code) % self.tiles_count.max(1);
                let pen = self.tiles_gfx[tile_idx * 256 + py * 16 + px];
                let cidx = 192 + color * 8 + usize::from(pen);
                put_px(&mut self.fb, fb_x, fb_y, self.board.palette[cidx & 0xFF]);
            }
        }

        // 2. Sprites (16x16 or 16x32 big sprites, colors 128..159).
        for off in (0..self.board.spriteram.len()).step_by(4) {
            let mut sy = 234i32 - i32::from(self.board.spriteram[off]);
            let attr = self.board.spriteram[off + 1];
            let sprite_number = usize::from(self.board.spriteram[off + 2]);
            let mut sx = i32::from(self.board.spriteram[off + 3]);
            let bank = usize::from(attr & 0x0F);
            let color = usize::from((attr >> 4) & 0x03);
            let mut xflip = (attr & 0x40) != 0;

            if sx > 248 {
                sx -= 256;
            }
            if sy < 0 {
                sy += 256;
            }
            if flip {
                sx = 240 - sx;
                sy = 260 - sy;
                xflip = !xflip;
            }
            let dy_step = if flip { -16 } else { 16 };
            let cbase = 128 + color * 8;
            if (attr & 0x80) != 0 {
                blit_tile(
                    &mut self.fb,
                    &self.sprites_gfx,
                    self.sprites_count,
                    16,
                    16,
                    bank * 256 + (sprite_number | 1),
                    &self.board.palette,
                    cbase,
                    sx,
                    sy + dy_step - 19,
                    xflip,
                    flip,
                    Some(0),
                );
            } else {
                sy += dy_step;
            }
            blit_tile(
                &mut self.fb,
                &self.sprites_gfx,
                self.sprites_count,
                16,
                16,
                bank * 256 + sprite_number,
                &self.board.palette,
                cbase,
                sx,
                sy - 19,
                xflip,
                flip,
                Some(0),
            );
        }

        // 3. Foreground 8x8 text layer (32 x 32 = 256 x 256), scrolldy(10, 10), transparent pen 0.
        for fb_y in 0..238usize {
            let screen_y = (fb_y + 19) as i32;
            let map_y =
                if flip { (265 - screen_y) & 0xFF } else { (screen_y - 10) & 0xFF } as usize;
            let tile_row = map_y >> 3;
            let py = map_y & 7;
            for fb_x in 0..256usize {
                let map_x = if flip { 255 - fb_x } else { fb_x };
                let tile_col = map_x >> 3;
                let px = map_x & 7;
                let idx = tile_row * 32 + tile_col;
                let code_lo = usize::from(self.board.fg_vram[idx]);
                let attr = self.board.fg_vram[idx + 0x400];
                let code = ((usize::from(attr & 3) << 8) | code_lo) % self.chars_count.max(1);
                let pen = self.chars_gfx[code * 64 + py * 8 + px];
                if pen != 0 {
                    let color = usize::from(attr >> 6);
                    let cidx = color * 8 + usize::from(pen);
                    put_px(&mut self.fb, fb_x, fb_y, self.board.palette[cidx & 0xFF]);
                }
            }
        }
    }
}

impl ArcadeDriver for RenegadeDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        if self.board.mcu.is_some() {
            "Technos Renegade (M6502 1.5 MHz + MC6809 1.5 MHz + MC68705P5 MCU + YM3526 + MSM5205)"
                .to_owned()
        } else {
            "Technos Renegade bootleg (M6502 1.5 MHz + MC6809 1.5 MHz + YM3526 + MSM5205)"
                .to_owned()
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.board.update_inputs(input, &self.config);
        self.ym_buf.clear();
        self.msm_buf.clear();
        let main_per_line = scale_cycles(96, self.config.cpu_speed_percent);
        let main_base = self.main_cpu.cycles();

        for scanline in 0..TOTAL_SCANLINES {
            self.board.vblank = !(19..257).contains(&scanline);
            if scanline == 265 {
                self.board.main_nmi = true;
            }
            if scanline == 0x10 || (scanline > 0x20 && (scanline & 0x0F) == 8) {
                self.board.main_irq = true;
            }

            {
                let mut bus = RenegadeMainBus(&mut self.board);
                step_6502(
                    &mut self.main_cpu,
                    &mut bus,
                    main_base + main_per_line * (scanline as u64 + 1),
                );
            }
            if let Some(mcu) = &mut self.board.mcu {
                mcu.step_cycles(48);
            }
            {
                self.audio_cpu.set_irq(self.board.soundlatch.pending);
                self.audio_cpu.set_firq(self.board.opl.irq());
                self.audio_cpu.set_nmi(self.board.audio_nmi);
                let mut bus = RenegadeAudioBus(&mut self.board);
                step_6809(&mut self.audio_cpu, &mut bus, 96);
            }

            // 3 MHz YM3526 = 192 clocks per scanline; 72 clocks per sample = 9 MSM5205 clocks.
            self.opl_clk_rem += 192;
            while self.opl_clk_rem >= 72 {
                self.opl_clk_rem -= 72;
                if render_audio {
                    let s = self.board.opl.step_sample();
                    self.ym_buf.push(s);
                } else {
                    self.board.opl.step_timers_only(1);
                }
                self.board.tick_adpcm(9);
                if render_audio {
                    self.msm_buf.push(self.board.msm.output());
                }
            }
        }

        if render_video {
            self.render_frame();
        }
        let out_frames = next_audio_frames(&mut self.audio_frac);
        self.mixer.begin_frame(out_frames);
        if render_audio {
            self.mixer.mix_resampled_mono(&self.ym_buf, route(1.0, OPL));
            self.mixer.mix_resampled_mono(&self.msm_buf, route(1.0, MSM5205));
        }
        let _ = self.mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        self.board.reset();
        self.main_cpu = M6502Cpu::new(M6502Variant::Nmos);
        {
            let mut bus = RenegadeMainBus(&mut self.board);
            self.main_cpu.step(&mut bus);
        }
        self.audio_cpu = M6809Cpu::new();
        {
            let mut bus = RenegadeAudioBus(&mut self.board);
            self.audio_cpu.reset(&mut bus);
        }
        self.opl_clk_rem = 0;
        self.audio_frac = 0;
        self.mixer.reset();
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

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TREN", 1, |io, _| {
            self.main_cpu.state(io);
            self.audio_cpu.state(io);
            io.bytes(&mut self.board.work_ram);
            io.bytes(&mut self.board.fg_vram);
            io.bytes(&mut self.board.bg_vram);
            io.bytes(&mut self.board.spriteram);
            io.bytes(&mut self.board.pal_lo);
            io.bytes(&mut self.board.pal_hi);
            state_palette(&mut self.board.palette, io);
            io.bytes(&mut self.board.audio_ram);
            self.board.rom_bank.state(io);
            self.board.scrollx.state(io);
            self.board.flipscreen.state(io);
            self.board.main_nmi.state(io);
            self.board.main_irq.state(io);
            self.board.vblank.state(io);
            self.board.soundlatch.state(io);
            if let Some(mcu) = &mut self.board.mcu {
                mcu.state(io);
            }
            self.board.opl.state(io);
            self.board.msm.state(io);
            self.board.adpcm_pos.state(io);
            self.board.adpcm_end.state(io);
            self.board.adpcm_playing.state(io);
            self.board.audio_nmi.state(io);
            self.opl_clk_rem.state(io);
            self.audio_frac.state(io);
            self.mixer.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.board.work_ram)
    }
}

fn create_renegade(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let main_rom = copy_padded(rom_set.require_region("maincpu")?, 0x10000, 0x00);
    let audio_rom = copy_padded(rom_set.require_region("audiocpu")?, 0x08000, 0x00);
    let adpcm_rom = copy_padded(rom_set.require_region("adpcm")?, 0x18000, 0x00);
    let chars_rom = rom_set.require_region("chars")?;
    let tiles_rom = rom_set.require_region("tiles")?;
    let sprites_rom = rom_set.require_region("sprites")?;
    let mcu_rom = rom_set.region("mcu:mcu");

    let char_layout = GfxLayout {
        width: 8,
        height: 8,
        plane_offsets: &[2, 4, 6],
        x_offsets: &RENEGADE_CHAR_X,
        y_offsets: &RENEGADE_CHAR_Y,
        char_increment: 32 * 8,
    };
    let chars_gfx = decode_gfx_count(chars_rom, &char_layout, 1024);
    let tiles_gfx = decode_renegade_16x16(tiles_rom, 2);
    let sprites_gfx = decode_renegade_16x16(sprites_rom, 4);

    let mut drv = RenegadeDriver {
        desc: rom_set.desc,
        config: *config,
        main_cpu: M6502Cpu::new(M6502Variant::Nmos),
        audio_cpu: M6809Cpu::new(),
        board: RenegadeBoard::new(main_rom, audio_rom, adpcm_rom, mcu_rom),
        chars_gfx,
        chars_count: 1024,
        tiles_gfx,
        tiles_count: 8 * 256,
        sprites_gfx,
        sprites_count: 16 * 256,
        fb: Framebuffer::new(256, 238),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        ym_buf: Vec::with_capacity(1024),
        msm_buf: Vec::with_capacity(1024),
        opl_clk_rem: 0,
        audio_frac: 0,
    };
    drv.reset();
    Ok(Box::new(drv))
}

// ============================================================================
// 2. Technos Mat Mania / Exciting Hour / Mania Challenge (`matmania.cpp`)
// ============================================================================

const MATMANIA_CHAR_X: [usize; 8] = [0, 1, 2, 3, 4, 5, 6, 7];
const MATMANIA_CHAR_Y: [usize; 8] = [0, 8, 16, 24, 32, 40, 48, 56];
const MATMANIA_TILE_X: [usize; 16] =
    [128, 129, 130, 131, 132, 133, 134, 135, 0, 1, 2, 3, 4, 5, 6, 7];
const MATMANIA_TILE_Y: [usize; 16] =
    [0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120];

#[allow(clippy::large_enum_variant)]
enum MatmaniaAudio {
    /// Mat Mania / Exciting Hour: M6502 + dual AY-3-8910 + 8-bit DAC.
    Matmania {
        cpu: M6502Cpu,
        ram: Vec<u8>,
        ay1: Ym2149,
        ay1_addr: u8,
        ay2: Ym2149,
        ay2_addr: u8,
        nmi_enable: bool,
        nmi_pulse: bool,
    },
    /// Mania Challenge: MC6809E + YM3526 + 8-bit DAC.
    Maniach { cpu: M6809Cpu, ram: Vec<u8>, opl: Box<Opl>, opl_clk_rem: u32 },
}

struct MatmaniaBoard {
    is_maniach: bool,
    default_easy: bool,
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    work_ram: Vec<u8>,
    spriteram: Vec<u8>,
    videoram: [Vec<u8>; 3],
    colorram: [Vec<u8>; 3],
    paletteram: Vec<u8>,
    palette: [[u8; 4]; 80],
    pageselect: u8,
    scroll: u8,
    main_irq: bool,
    vblank: bool,
    soundlatch: SoundLatch,
    dac_val: u8,
    mcu: Option<Taito68705Mcu>,
    in0: u8,
    in1: u8,
    dsw1_base: u8,
    dsw2: u8,
    prev_coin1: bool,
    prev_coin2: bool,
}

impl MatmaniaBoard {
    fn new(
        is_maniach: bool,
        default_easy: bool,
        main_rom: Vec<u8>,
        audio_rom: Vec<u8>,
        proms: &[u8],
        mcu_rom: Option<&[u8]>,
    ) -> Self {
        let mut palette = [[0, 0, 0, 0xFF]; 80];
        for (i, slot) in palette.iter_mut().take(64).enumerate() {
            let rg = proms.get(i).copied().unwrap_or(0);
            let b = proms.get(i + 64).copied().unwrap_or(0);
            *slot =
                [weighted_4bit(rg & 0x0F), weighted_4bit(rg >> 4), weighted_4bit(b & 0x0F), 0xFF];
        }
        Self {
            is_maniach,
            default_easy,
            main_rom,
            audio_rom,
            work_ram: vec![0; 0x0780],
            spriteram: vec![0; 0x0060],
            videoram: [vec![0; 0x200], vec![0; 0x400], vec![0; 0x200]],
            colorram: [vec![0; 0x200], vec![0; 0x400], vec![0; 0x200]],
            paletteram: vec![0; 0x30],
            palette,
            pageselect: 0,
            scroll: 0,
            main_irq: false,
            vblank: false,
            soundlatch: SoundLatch::default(),
            dac_val: 0x80,
            mcu: mcu_rom.map(Taito68705Mcu::new),
            in0: 0xFF,
            in1: 0xFF,
            dsw1_base: 0x5F,
            dsw2: if default_easy { 0xFF } else { 0xFE },
            prev_coin1: false,
            prev_coin2: false,
        }
    }

    fn reset(&mut self) {
        self.work_ram.fill(0);
        self.spriteram.fill(0);
        for v in &mut self.videoram {
            v.fill(0);
        }
        for c in &mut self.colorram {
            c.fill(0);
        }
        self.paletteram.fill(0);
        for slot in self.palette.iter_mut().skip(64) {
            *slot = [0, 0, 0, 0xFF];
        }
        self.pageselect = 0;
        self.scroll = 0;
        self.main_irq = false;
        self.vblank = false;
        self.soundlatch.reset();
        self.dac_val = 0x80;
        if let Some(mcu) = &mut self.mcu {
            mcu.reset();
        }
        self.prev_coin1 = false;
        self.prev_coin2 = false;
    }

    fn write_paletteram(&mut self, offset: usize, data: u8) {
        if offset < self.paletteram.len() {
            self.paletteram[offset] = data;
            let idx = offset & 0x0F;
            let r = weighted_4bit(self.paletteram[idx]);
            let g = weighted_4bit(self.paletteram[idx | 0x10]);
            let b = weighted_4bit(self.paletteram[idx | 0x20]);
            self.palette[64 + idx] = [r, g, b, 0xFF];
        }
    }

    fn update_inputs(&mut self, input: &FrameInput, config: &DriverConfig) {
        let (u1, d1, l1, r1) = player_dirs(input, 0);
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let c1 = p1.has(ArcadePad::COIN);
        let c2 = p2.has(ArcadePad::COIN);
        let coin1_pulse = c1 && !self.prev_coin1;
        let coin2_pulse = c2 && !self.prev_coin2;
        self.prev_coin1 = c1;
        self.prev_coin2 = c2;

        let mut in0 = 0xFFu8;
        if r1 {
            in0 &= !0x01;
        }
        if l1 {
            in0 &= !0x02;
        }
        if u1 {
            in0 &= !0x04;
        }
        if d1 {
            in0 &= !0x08;
        }
        if p1.has(ArcadePad::BTN1) {
            in0 &= !0x10;
        }
        if p1.has(ArcadePad::BTN2) {
            in0 &= !0x20;
        }
        if coin2_pulse {
            in0 &= !0x40;
        }
        if coin1_pulse {
            in0 &= !0x80;
        }
        self.in0 = in0;

        let (u2, d2, l2, r2) = player_dirs(input, 1);
        let mut in1 = 0xFFu8;
        if r2 {
            in1 &= !0x01;
        }
        if l2 {
            in1 &= !0x02;
        }
        if u2 {
            in1 &= !0x04;
        }
        if d2 {
            in1 &= !0x08;
        }
        if p2.has(ArcadePad::BTN1) {
            in1 &= !0x10;
        }
        if p2.has(ArcadePad::BTN2) {
            in1 &= !0x20;
        }
        if p1.has(ArcadePad::START) {
            in1 &= !0x40;
        }
        if p2.has(ArcadePad::START) {
            in1 &= !0x80;
        }
        self.in1 = in1;

        let mut dsw1 = 0x5F; // Coin A 1C/1C, Coin B 1C/1C, Demo Sounds On, Upright, Service inactive
        if input.service_active || p1.has(ArcadePad::SERVICE) {
            dsw1 &= !0x40;
        }
        self.dsw1_base = dsw1;

        let diff_bits = match config.difficulty {
            Difficulty::Default => {
                if self.default_easy {
                    0x03
                } else {
                    0x02
                }
            }
            Difficulty::Easiest | Difficulty::Easy => 0x03,
            Difficulty::Normal => 0x02,
            Difficulty::Hard => 0x01,
            Difficulty::Hardest => 0x00,
        };
        self.dsw2 = 0xFC | diff_bits;
    }
}

struct MatmaniaMainBus<'a>(&'a mut MatmaniaBoard);

impl M6502Bus for MatmaniaMainBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        let b = &mut *self.0;
        if addr == 0xFFFF && b.main_irq {
            b.main_irq = false;
        }
        match addr {
            0x0000..=0x077F => b.work_ram[usize::from(addr)],
            0x0780..=0x07DF => b.spriteram[usize::from(addr - 0x0780)],
            0x1000..=0x13FF => b.videoram[1][usize::from(addr - 0x1000)],
            0x1400..=0x17FF => b.colorram[1][usize::from(addr - 0x1400)],
            0x2000..=0x21FF => b.videoram[0][usize::from(addr - 0x2000)],
            0x2200..=0x23FF => b.colorram[0][usize::from(addr - 0x2200)],
            0x2400..=0x25FF => b.videoram[2][usize::from(addr - 0x2400)],
            0x2600..=0x27FF => b.colorram[2][usize::from(addr - 0x2600)],
            0x3000 => b.in0,
            0x3010 => b.in1,
            0x3020 => b.dsw2,
            0x3030 => b.dsw1_base | if b.vblank { 0x00 } else { 0x80 },
            0x3040 if b.is_maniach => b.mcu.as_mut().map_or(0xFF, Taito68705Mcu::data_r),
            0x3041 if b.is_maniach => b.mcu.as_ref().map_or(0x03, |mcu| {
                (if mcu.mcu_semaphore_r() { 0x00 } else { 0x01 })
                    | (if mcu.host_semaphore_r() { 0x00 } else { 0x02 })
            }),
            0x4000..=0xFFFF => b.main_rom[usize::from(addr)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        let b = &mut *self.0;
        match addr {
            0x0000..=0x077F => b.work_ram[usize::from(addr)] = val,
            0x0780..=0x07DF => b.spriteram[usize::from(addr - 0x0780)] = val,
            0x1000..=0x13FF => b.videoram[1][usize::from(addr - 0x1000)] = val,
            0x1400..=0x17FF => b.colorram[1][usize::from(addr - 0x1400)] = val,
            0x2000..=0x21FF => b.videoram[0][usize::from(addr - 0x2000)] = val,
            0x2200..=0x23FF => b.colorram[0][usize::from(addr - 0x2200)] = val,
            0x2400..=0x25FF => b.videoram[2][usize::from(addr - 0x2400)] = val,
            0x2600..=0x27FF => b.colorram[2][usize::from(addr - 0x2600)] = val,
            0x3000 => b.pageselect = val,
            0x3010 => b.soundlatch.write(val),
            0x3020 => b.scroll = val,
            0x3040 if b.is_maniach => {
                if let Some(mcu) = &mut b.mcu {
                    mcu.data_w(val);
                    mcu.step_cycles(64);
                }
            }
            0x3050..=0x307F => b.write_paletteram(usize::from(addr - 0x3050), val),
            _ => {}
        }
    }

    fn irq(&mut self) -> bool {
        self.0.main_irq
    }
}

struct MatmaniaSoundBus6502<'a> {
    ram: &'a mut [u8],
    rom: &'a [u8],
    ay1: &'a mut Ym2149,
    ay1_addr: &'a mut u8,
    ay2: &'a mut Ym2149,
    ay2_addr: &'a mut u8,
    nmi_enable: &'a mut bool,
    nmi_pulse: &'a mut bool,
    soundlatch: &'a mut SoundLatch,
    dac_val: &'a mut u8,
}

impl M6502Bus for MatmaniaSoundBus6502<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x01FF => self.ram[usize::from(addr)],
            0x2007 => self.soundlatch.read(),
            0x8000..=0xFFFF => self.rom[usize::from(addr)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x01FF => self.ram[usize::from(addr)] = val,
            // MAME `ay8910_device::data_address_w`: offset 0 = DATA, offset 1 = ADDRESS.
            0x2000 => self.ay1.write(*self.ay1_addr, val),
            0x2001 => *self.ay1_addr = val & 0x0F,
            0x2002 => self.ay2.write(*self.ay2_addr, val),
            0x2003 => *self.ay2_addr = val & 0x0F,
            0x2004 => *self.dac_val = val,
            0x2005 => *self.nmi_enable = (val & 1) != 0,
            _ => {}
        }
    }

    fn nmi(&mut self) -> bool {
        if *self.nmi_pulse {
            *self.nmi_pulse = false;
            true
        } else {
            false
        }
    }

    fn irq(&mut self) -> bool {
        self.soundlatch.pending
    }
}

struct ManiachSoundBus6809<'a> {
    ram: &'a mut [u8],
    rom: &'a [u8],
    opl: &'a mut Opl,
    soundlatch: &'a mut SoundLatch,
    dac_val: &'a mut u8,
}

impl M6809Bus for ManiachSoundBus6809<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x0FFF => self.ram[usize::from(addr)],
            0x2000..=0x2001 => self.opl.read_port((addr & 1) as u8),
            0x2004 => self.soundlatch.read(),
            0x4000..=0xFFFF => self.rom[usize::from(addr)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x0FFF => self.ram[usize::from(addr)] = val,
            0x2000..=0x2001 => self.opl.write_port((addr & 1) as u8, val),
            0x2002 => *self.dac_val = val,
            _ => {}
        }
    }
}

struct MatmaniaDriver {
    desc: &'static RomSetDesc,
    config: DriverConfig,
    main_cpu: M6502Cpu,
    board: MatmaniaBoard,
    audio: MatmaniaAudio,
    chars_gfx: Vec<u8>,
    chars_count: usize,
    tiles_gfx: Vec<u8>,
    tiles_count: usize,
    sprites_gfx: Vec<u8>,
    sprites_count: usize,
    fb: Framebuffer,
    mixer: AudioMixer,
    audio_buf: Vec<i16>,
    audio_frac: u64,
}

impl MatmaniaDriver {
    fn render_frame(&mut self) {
        self.fb.clear([0, 0, 0, 0xFF]);

        // 1. Background 16x16 tilemap (16 cols x 32 rows = 256 x 512), scrolled vertically by `scroll`.
        let bank = if (self.board.pageselect & 1) != 0 { 2 } else { 0 };
        let vram = &self.board.videoram[bank];
        let cram = &self.board.colorram[bank];
        let scroll = usize::from(self.board.scroll);

        for fb_y in 0..240usize {
            let screen_y = fb_y + 8;
            let map_y = (screen_y + scroll) & 0x1FF;
            let sy = map_y >> 4;
            let flip_y = sy >= 16;
            let py = if flip_y { 15 - (map_y & 15) } else { map_y & 15 };
            for fb_x in 0..256usize {
                let sx = fb_x >> 4;
                let px = fb_x & 15;
                let offs = (15 - sx) * 32 + sy;
                let attr = cram[offs];
                let code = if self.board.is_maniach {
                    usize::from(vram[offs]) | (usize::from(attr & 0x03) << 8)
                } else {
                    usize::from(vram[offs]) | (usize::from(attr & 0x08) << 5)
                } % self.tiles_count.max(1);
                let color = usize::from((attr & 0x30) >> 4);
                let pen = self.tiles_gfx[code * 256 + py * 16 + px];
                let cidx = 32 + color * 8 + usize::from(pen);
                put_px(&mut self.fb, fb_x, fb_y, self.board.palette[cidx]);
            }
        }

        // 2. Sprites (`0x60` bytes = 24 sprites, 16x16, colors 64..79).
        for offs in (0..self.board.spriteram.len()).step_by(4) {
            let s0 = self.board.spriteram[offs];
            if (s0 & 0x01) == 0 {
                continue;
            }
            let code = usize::from(self.board.spriteram[offs + 1]) | (usize::from(s0 & 0xF0) << 4);
            let color = usize::from((s0 & 0x08) >> 3);
            let flip_x = (s0 & 0x04) != 0;
            let flip_y = (s0 & 0x02) != 0;
            let dx = 239i32 - i32::from(self.board.spriteram[offs + 3]);
            let dy = ((240i32 - i32::from(self.board.spriteram[offs + 2])) & 0xFF) - 8;
            blit_tile(
                &mut self.fb,
                &self.sprites_gfx,
                self.sprites_count,
                16,
                16,
                code,
                &self.board.palette,
                64 + color * 8,
                dx,
                dy,
                flip_x,
                flip_y,
                Some(0),
            );
        }

        // 3. Foreground 8x8 characters (32 x 32, colors 0..31, transparent pen 0).
        for offs in (0..self.board.videoram[1].len()).rev() {
            let sx = 31 - (offs / 32);
            let sy = offs % 32;
            let attr = self.board.colorram[1][offs];
            let code = usize::from(self.board.videoram[1][offs]) + 256 * usize::from(attr & 0x07);
            let color = usize::from((attr & 0x30) >> 4);
            blit_tile(
                &mut self.fb,
                &self.chars_gfx,
                self.chars_count,
                8,
                8,
                code,
                &self.board.palette,
                color * 8,
                (sx * 8) as i32,
                (sy * 8) as i32 - 8,
                false,
                false,
                Some(0),
            );
        }
    }
}

impl ArcadeDriver for MatmaniaDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        if self.board.is_maniach {
            "Technos Mania Challenge (M6502 1.5 MHz + MC6809E 1.5 MHz + MC68705P5 MCU + YM3526 + DAC)"
                .to_owned()
        } else {
            "Technos Mat Mania / Exciting Hour (M6502 1.5 MHz + M6502 1.0 MHz + 2x AY-3-8910 + DAC)"
                .to_owned()
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.board.update_inputs(input, &self.config);
        self.audio_buf.clear();
        let main_per_line = scale_cycles(96, self.config.cpu_speed_percent);
        let main_base = self.main_cpu.cycles();
        let audio_base = match &self.audio {
            MatmaniaAudio::Matmania { cpu, .. } => cpu.cycles(),
            MatmaniaAudio::Maniach { .. } => 0,
        };

        // The frame starts at VBLANK (line 248), where the inputs change and the main IRQ comes
        // (MAME `screen.cpp`): a coin seen in the IRQ is still held when the game reads it
        // again after its debounce delay later in the frame.
        for line in 0..TOTAL_SCANLINES {
            let scanline = (line + 248) % TOTAL_SCANLINES;
            self.board.vblank = !(8..248).contains(&scanline);
            if scanline == 248 {
                self.board.main_irq = true;
            }

            {
                let mut bus = MatmaniaMainBus(&mut self.board);
                step_6502(
                    &mut self.main_cpu,
                    &mut bus,
                    main_base + main_per_line * (line as u64 + 1),
                );
            }
            if let Some(mcu) = &mut self.board.mcu {
                mcu.step_cycles(48);
            }

            match &mut self.audio {
                MatmaniaAudio::Matmania {
                    cpu,
                    ram,
                    ay1,
                    ay1_addr,
                    ay2,
                    ay2_addr,
                    nmi_enable,
                    nmi_pulse,
                } => {
                    if *nmi_enable && scanline < 256 && (scanline & 0x0F) == 8 {
                        *nmi_pulse = true;
                    }
                    {
                        let mut bus = MatmaniaSoundBus6502 {
                            ram,
                            rom: &self.board.audio_rom,
                            ay1,
                            ay1_addr,
                            ay2,
                            ay2_addr,
                            nmi_enable,
                            nmi_pulse,
                            soundlatch: &mut self.board.soundlatch,
                            dac_val: &mut self.board.dac_val,
                        };
                        step_6502(cpu, &mut bus, audio_base + 64 * (line as u64 + 1));
                    }
                    // 1.5 MHz AY clock = 96 clocks/scanline = 3 samples at 46,875 Hz (32 clocks/sample).
                    for _ in 0..3 {
                        ay1.clock_many(32);
                        ay2.clock_many(32);
                        if render_audio {
                            let s1 = (ay1.output() * (SSG * 0.3) as f32) as i32;
                            let s2 = (ay2.output() * (SSG * 0.3) as f32) as i32;
                            let dac = (i32::from(self.board.dac_val) - 128) * route(0.4, DAC);
                            self.audio_buf.push((s1 + s2 + dac).clamp(-32768, 32767) as i16);
                        }
                    }
                }
                MatmaniaAudio::Maniach { cpu, ram, opl, opl_clk_rem } => {
                    cpu.set_irq(self.board.soundlatch.pending);
                    cpu.set_firq(opl.irq());
                    {
                        let mut bus = ManiachSoundBus6809 {
                            ram,
                            rom: &self.board.audio_rom,
                            opl: opl.as_mut(),
                            soundlatch: &mut self.board.soundlatch,
                            dac_val: &mut self.board.dac_val,
                        };
                        step_6809(cpu, &mut bus, 96);
                    }
                    *opl_clk_rem += 192;
                    while *opl_clk_rem >= 72 {
                        *opl_clk_rem -= 72;
                        if render_audio {
                            let fm = i32::from(opl.step_sample());
                            let dac = (i32::from(self.board.dac_val) - 128) * route(0.4, DAC);
                            self.audio_buf.push((fm + dac).clamp(-32768, 32767) as i16);
                        } else {
                            opl.step_timers_only(1);
                        }
                    }
                }
            }
        }

        if render_video {
            self.render_frame();
        }
        let out_frames = next_audio_frames(&mut self.audio_frac);
        self.mixer.begin_frame(out_frames);
        if render_audio {
            self.mixer.mix_resampled_mono(&self.audio_buf, 256);
        }
        let _ = self.mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        self.board.reset();
        self.main_cpu = M6502Cpu::new(M6502Variant::Nmos);
        {
            let mut bus = MatmaniaMainBus(&mut self.board);
            self.main_cpu.step(&mut bus);
        }
        match &mut self.audio {
            MatmaniaAudio::Matmania {
                cpu,
                ram,
                ay1,
                ay1_addr,
                ay2,
                ay2_addr,
                nmi_enable,
                nmi_pulse,
            } => {
                ram.fill(0);
                *ay1 = Ym2149::ay38910();
                *ay1_addr = 0;
                *ay2 = Ym2149::ay38910();
                *ay2_addr = 0;
                *nmi_enable = false;
                *nmi_pulse = false;
                *cpu = M6502Cpu::new(M6502Variant::Nmos);
                let mut bus = MatmaniaSoundBus6502 {
                    ram,
                    rom: &self.board.audio_rom,
                    ay1,
                    ay1_addr,
                    ay2,
                    ay2_addr,
                    nmi_enable,
                    nmi_pulse,
                    soundlatch: &mut self.board.soundlatch,
                    dac_val: &mut self.board.dac_val,
                };
                cpu.step(&mut bus);
            }
            MatmaniaAudio::Maniach { cpu, ram, opl, opl_clk_rem } => {
                ram.fill(0);
                opl.reset();
                *opl_clk_rem = 0;
                *cpu = M6809Cpu::new();
                let mut bus = ManiachSoundBus6809 {
                    ram,
                    rom: &self.board.audio_rom,
                    opl: opl.as_mut(),
                    soundlatch: &mut self.board.soundlatch,
                    dac_val: &mut self.board.dac_val,
                };
                cpu.reset(&mut bus);
            }
        }
        self.audio_frac = 0;
        self.mixer.reset();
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

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TMAT", 1, |io, _| {
            self.main_cpu.state(io);
            io.bytes(&mut self.board.work_ram);
            io.bytes(&mut self.board.spriteram);
            for v in &mut self.board.videoram {
                io.bytes(v);
            }
            for c in &mut self.board.colorram {
                io.bytes(c);
            }
            io.bytes(&mut self.board.paletteram);
            state_palette(&mut self.board.palette, io);
            self.board.pageselect.state(io);
            self.board.scroll.state(io);
            self.board.main_irq.state(io);
            self.board.vblank.state(io);
            self.board.soundlatch.state(io);
            self.board.dac_val.state(io);
            self.board.prev_coin1.state(io);
            self.board.prev_coin2.state(io);
            if let Some(mcu) = &mut self.board.mcu {
                mcu.state(io);
            }
            match &mut self.audio {
                MatmaniaAudio::Matmania {
                    cpu,
                    ram,
                    ay1,
                    ay1_addr,
                    ay2,
                    ay2_addr,
                    nmi_enable,
                    nmi_pulse,
                } => {
                    cpu.state(io);
                    io.bytes(ram);
                    ay1.state(io);
                    ay1_addr.state(io);
                    ay2.state(io);
                    ay2_addr.state(io);
                    nmi_enable.state(io);
                    nmi_pulse.state(io);
                }
                MatmaniaAudio::Maniach { cpu, ram, opl, opl_clk_rem } => {
                    cpu.state(io);
                    io.bytes(ram);
                    opl.state(io);
                    opl_clk_rem.state(io);
                }
            }
            self.audio_frac.state(io);
            self.mixer.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.board.work_ram)
    }
}

fn create_matmania(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let is_maniach = rom_set.desc.shortname.starts_with("maniach");
    let default_easy = is_maniach || rom_set.desc.shortname == "excthour";
    let main_rom = copy_padded(rom_set.require_region("maincpu")?, 0x10000, 0x00);
    let audio_rom = copy_padded(rom_set.require_region("audiocpu")?, 0x10000, 0x00);
    let chars_rom = rom_set.require_region("chars")?;
    let tiles_rom = rom_set.require_region("tiles")?;
    let sprites_rom = rom_set.require_region("sprites")?;
    let proms = rom_set.require_region("proms")?;
    let mcu_rom = rom_set.region("mcu:mcu");

    let char_layout = GfxLayout {
        width: 8,
        height: 8,
        plane_offsets: &[2 * 1024 * 64, 1024 * 64, 0],
        x_offsets: &MATMANIA_CHAR_X,
        y_offsets: &MATMANIA_CHAR_Y,
        char_increment: 8 * 8,
    };
    let chars_gfx = decode_gfx_count(chars_rom, &char_layout, 1024);

    let tiles_count = if is_maniach { 1024 } else { 512 };
    let tile_planes = [2 * tiles_count * 256, tiles_count * 256, 0];
    let tile_layout = GfxLayout {
        width: 16,
        height: 16,
        plane_offsets: &tile_planes,
        x_offsets: &MATMANIA_TILE_X,
        y_offsets: &MATMANIA_TILE_Y,
        char_increment: 32 * 8,
    };
    let tiles_gfx = decode_gfx_count(tiles_rom, &tile_layout, tiles_count);

    let sprite_planes =
        if is_maniach { [0, 3584 * 256, 2 * 3584 * 256] } else { [2 * 3584 * 256, 3584 * 256, 0] };
    let sprite_layout = GfxLayout {
        width: 16,
        height: 16,
        plane_offsets: &sprite_planes,
        x_offsets: &MATMANIA_TILE_X,
        y_offsets: &MATMANIA_TILE_Y,
        char_increment: 32 * 8,
    };
    let sprites_gfx = decode_gfx_count(sprites_rom, &sprite_layout, 3584);

    let audio = if is_maniach {
        MatmaniaAudio::Maniach {
            cpu: M6809Cpu::new(),
            ram: vec![0; 0x1000],
            opl: Box::new(Opl::ym3526()),
            opl_clk_rem: 0,
        }
    } else {
        MatmaniaAudio::Matmania {
            cpu: M6502Cpu::new(M6502Variant::Nmos),
            ram: vec![0; 0x0200],
            ay1: Ym2149::ay38910(),
            ay1_addr: 0,
            ay2: Ym2149::ay38910(),
            ay2_addr: 0,
            nmi_enable: false,
            nmi_pulse: false,
        }
    };

    let mut drv = MatmaniaDriver {
        desc: rom_set.desc,
        config: *config,
        main_cpu: M6502Cpu::new(M6502Variant::Nmos),
        board: MatmaniaBoard::new(is_maniach, default_easy, main_rom, audio_rom, proms, mcu_rom),
        audio,
        chars_gfx,
        chars_count: 1024,
        tiles_gfx,
        tiles_count,
        sprites_gfx,
        sprites_count: 3584,
        fb: Framebuffer::new(256, 240),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        audio_buf: Vec::with_capacity(1024),
        audio_frac: 0,
    };
    drv.reset();
    Ok(Box::new(drv))
}

// ============================================================================
// 3. Technos Xain'd Sleena / Solar-Warrior (`xain.cpp`, `xain_v.cpp`)
// ============================================================================

const XAIN_CHAR_X: [usize; 8] = [1, 0, 65, 64, 129, 128, 193, 192];
const XAIN_CHAR_Y: [usize; 8] = [0, 8, 16, 24, 32, 40, 48, 56];
const XAIN_TILE_X: [usize; 16] =
    [3, 2, 1, 0, 131, 130, 129, 128, 259, 258, 257, 256, 387, 386, 385, 384];
const XAIN_TILE_Y: [usize; 16] = [0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120];

fn decode_xain_16x16(rom: &[u8]) -> (Vec<u8>, usize) {
    let half_bits = (rom.len() / 2) * 8;
    let planes = [half_bits, half_bits + 4, 0, 4];
    let count = (rom.len() / 2) / 64;
    let layout = GfxLayout {
        width: 16,
        height: 16,
        plane_offsets: &planes,
        x_offsets: &XAIN_TILE_X,
        y_offsets: &XAIN_TILE_Y,
        char_increment: 64 * 8,
    };
    (decode_gfx_count(rom, &layout, count), count)
}

struct XainBoard {
    main_rom: Vec<u8>,
    sub_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    shared_ram: Vec<u8>,
    charram: Vec<u8>,
    bgram: [Vec<u8>; 2],
    spriteram: Vec<u8>,
    pal_lo: Vec<u8>,
    pal_hi: Vec<u8>,
    palette: [[u8; 4]; 512],
    audio_ram: Vec<u8>,
    main_bank: u8,
    sub_bank: u8,
    pri: u8,
    scrollx: [[u8; 2]; 2],
    scrolly: [[u8; 2]; 2],
    flipscreen: bool,
    vblank: bool,
    main_nmi: bool,
    main_firq: bool,
    main_irq: bool,
    sub_irq: bool,
    soundlatch: SoundLatch,
    mcu: Option<Taito68705Mcu>,
    ym1: Ym2203,
    ym2: Ym2203,
    in_p1: u8,
    in_p2: u8,
    dsw0: u8,
    dsw1: u8,
    coin3_active: bool,
}

impl XainBoard {
    fn new(
        main_rom: Vec<u8>,
        sub_rom: Vec<u8>,
        audio_rom: Vec<u8>,
        mcu_rom: Option<&[u8]>,
    ) -> Self {
        Self {
            main_rom,
            sub_rom,
            audio_rom,
            shared_ram: vec![0; 0x2000],
            charram: vec![0; 0x0800],
            bgram: [vec![0; 0x0800], vec![0; 0x0800]],
            spriteram: vec![0; 0x0180],
            pal_lo: vec![0; 0x0200],
            pal_hi: vec![0; 0x0200],
            palette: [[0, 0, 0, 0xFF]; 512],
            audio_ram: vec![0; 0x0800],
            main_bank: 0,
            sub_bank: 0,
            pri: 0,
            scrollx: [[0; 2]; 2],
            scrolly: [[0; 2]; 2],
            flipscreen: false,
            vblank: false,
            main_nmi: false,
            main_firq: false,
            main_irq: false,
            sub_irq: false,
            soundlatch: SoundLatch::default(),
            mcu: mcu_rom.map(Taito68705Mcu::new),
            ym1: Ym2203::new(),
            ym2: Ym2203::new(),
            in_p1: 0xFF,
            in_p2: 0xFF,
            dsw0: 0x3F,
            dsw1: 0xFF,
            coin3_active: false,
        }
    }

    fn reset(&mut self) {
        self.shared_ram.fill(0);
        self.charram.fill(0);
        self.bgram[0].fill(0);
        self.bgram[1].fill(0);
        self.spriteram.fill(0);
        self.pal_lo.fill(0);
        self.pal_hi.fill(0);
        self.palette.fill([0, 0, 0, 0xFF]);
        self.audio_ram.fill(0);
        self.main_bank = 0;
        self.sub_bank = 0;
        self.pri = 0;
        self.scrollx = [[0; 2]; 2];
        self.scrolly = [[0; 2]; 2];
        self.flipscreen = false;
        self.vblank = false;
        self.main_nmi = false;
        self.main_firq = false;
        self.main_irq = false;
        self.sub_irq = false;
        self.soundlatch.reset();
        if let Some(mcu) = &mut self.mcu {
            mcu.reset();
        }
        self.ym1.reset();
        self.ym2.reset();
    }

    fn update_inputs(&mut self, input: &FrameInput, config: &DriverConfig) {
        let (u1, d1, l1, r1) = player_dirs(input, 0);
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let mut v1 = 0xFFu8;
        if r1 {
            v1 &= !0x01;
        }
        if l1 {
            v1 &= !0x02;
        }
        if u1 {
            v1 &= !0x04;
        }
        if d1 {
            v1 &= !0x08;
        }
        if p1.has(ArcadePad::BTN1) {
            v1 &= !0x10;
        }
        if p1.has(ArcadePad::BTN2) {
            v1 &= !0x20;
        }
        if p1.has(ArcadePad::START) {
            v1 &= !0x40;
        }
        if p2.has(ArcadePad::START) {
            v1 &= !0x80;
        }
        self.in_p1 = v1;

        let (u2, d2, l2, r2) = player_dirs(input, 1);
        let mut v2 = 0xFFu8;
        if r2 {
            v2 &= !0x01;
        }
        if l2 {
            v2 &= !0x02;
        }
        if u2 {
            v2 &= !0x04;
        }
        if d2 {
            v2 &= !0x08;
        }
        if p2.has(ArcadePad::BTN1) {
            v2 &= !0x10;
        }
        if p2.has(ArcadePad::BTN2) {
            v2 &= !0x20;
        }
        if p1.has(ArcadePad::COIN) {
            v2 &= !0x40;
        }
        if p2.has(ArcadePad::COIN) {
            v2 &= !0x80;
        }
        self.in_p2 = v2;
        self.coin3_active = input.service_active || p1.has(ArcadePad::SERVICE);

        self.dsw0 = 0x3F;
        let diff_bits = match config.difficulty {
            Difficulty::Default | Difficulty::Easiest | Difficulty::Easy => 0x03,
            Difficulty::Normal => 0x02,
            Difficulty::Hard => 0x01,
            Difficulty::Hardest => 0x00,
        };
        self.dsw1 = 0xFC | diff_bits;
    }

    fn read_vblank_port(&self) -> u8 {
        let mut v = 0xC3u8; // bits 0..1 and 6..7 unused (active low = 1)
        if !self.coin3_active {
            v |= 0x04;
        }
        let mcu_status = match &self.mcu {
            Some(mcu) => {
                (if mcu.mcu_semaphore_r() { 0x00 } else { 0x01 })
                    | (if mcu.host_semaphore_r() { 0x00 } else { 0x02 })
            }
            None => 0x03,
        };
        v |= mcu_status << 3;
        if self.vblank {
            v |= 0x20;
        }
        v
    }

    #[inline]
    fn bg_scrollx(&self, layer: usize) -> i32 {
        i32::from(self.scrollx[layer][0]) | (i32::from(self.scrollx[layer][1]) << 8)
    }

    #[inline]
    fn bg_scrolly(&self, layer: usize) -> i32 {
        i32::from(self.scrolly[layer][0]) | (i32::from(self.scrolly[layer][1]) << 8)
    }
}

struct XainMainBus<'a>(&'a mut XainBoard);

impl M6809Bus for XainMainBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        let b = &mut *self.0;
        match addr {
            0x0000..=0x1FFF => b.shared_ram[usize::from(addr)],
            0x2000..=0x27FF => b.charram[usize::from(addr - 0x2000)],
            0x2800..=0x2FFF => b.bgram[1][usize::from(addr - 0x2800)],
            0x3000..=0x37FF => b.bgram[0][usize::from(addr - 0x3000)],
            0x3800..=0x397F => b.spriteram[usize::from(addr - 0x3800)],
            0x3A00 => b.in_p1,
            0x3A01 => b.in_p2,
            0x3A02 => b.dsw0,
            0x3A03 => b.dsw1,
            0x3A04 => b.mcu.as_mut().map_or(0xFF, Taito68705Mcu::data_r),
            0x3A05 => b.read_vblank_port(),
            0x3A06 => {
                if let Some(mcu) = &mut b.mcu {
                    mcu.set_reset(true);
                    mcu.set_reset(false);
                }
                0xFF
            }
            0x4000..=0x7FFF => {
                let off = usize::from(b.main_bank & 1) * 0x4000 + usize::from(addr - 0x4000);
                b.main_rom[off]
            }
            0x8000..=0xFFFF => b.main_rom[usize::from(addr)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        let b = &mut *self.0;
        match addr {
            0x0000..=0x1FFF => b.shared_ram[usize::from(addr)] = val,
            0x2000..=0x27FF => b.charram[usize::from(addr - 0x2000)] = val,
            0x2800..=0x2FFF => b.bgram[1][usize::from(addr - 0x2800)] = val,
            0x3000..=0x37FF => b.bgram[0][usize::from(addr - 0x3000)] = val,
            0x3800..=0x397F => b.spriteram[usize::from(addr - 0x3800)] = val,
            0x3A00..=0x3A01 => b.scrollx[1][usize::from(addr - 0x3A00)] = val,
            0x3A02..=0x3A03 => b.scrolly[1][usize::from(addr - 0x3A02)] = val,
            0x3A04..=0x3A05 => b.scrollx[0][usize::from(addr - 0x3A04)] = val,
            0x3A06..=0x3A07 => b.scrolly[0][usize::from(addr - 0x3A06)] = val,
            0x3A08 => b.soundlatch.write(val),
            0x3A09 => b.main_nmi = false,
            0x3A0A => b.main_firq = false,
            0x3A0B => b.main_irq = false,
            0x3A0C => b.sub_irq = true,
            0x3A0D => b.flipscreen = (val & 1) != 0,
            0x3A0E => {
                if let Some(mcu) = &mut b.mcu {
                    mcu.data_w(val);
                    mcu.step_cycles(64);
                }
            }
            0x3A0F => {
                b.pri = val & 7;
                b.main_bank = (val >> 3) & 1;
            }
            0x3C00..=0x3DFF => {
                let idx = usize::from(addr - 0x3C00);
                b.pal_lo[idx] = val;
                b.palette[idx] = technos_444_bgr(b.pal_hi[idx], b.pal_lo[idx]);
            }
            0x3E00..=0x3FFF => {
                let idx = usize::from(addr - 0x3E00);
                b.pal_hi[idx] = val;
                b.palette[idx] = technos_444_bgr(b.pal_hi[idx], b.pal_lo[idx]);
            }
            _ => {}
        }
    }
}

struct XainSubBus<'a>(&'a mut XainBoard);

impl M6809Bus for XainSubBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        let b = &mut *self.0;
        match addr {
            0x0000..=0x1FFF => b.shared_ram[usize::from(addr)],
            0x4000..=0x7FFF => {
                let off = usize::from(b.sub_bank & 1) * 0x4000 + usize::from(addr - 0x4000);
                b.sub_rom[off]
            }
            0x8000..=0xFFFF => b.sub_rom[usize::from(addr)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        let b = &mut *self.0;
        match addr {
            0x0000..=0x1FFF => b.shared_ram[usize::from(addr)] = val,
            0x2000 => b.main_irq = true,
            0x2800 => b.sub_irq = false,
            0x3000 => b.sub_bank = val & 1,
            _ => {}
        }
    }
}

struct XainAudioBus<'a>(&'a mut XainBoard);

impl M6809Bus for XainAudioBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        let b = &mut *self.0;
        match addr {
            0x0000..=0x07FF => b.audio_ram[usize::from(addr)],
            0x1000 => b.soundlatch.read(),
            0x2800..=0x2801 => b.ym1.read_port((addr & 1) as u8),
            0x3000..=0x3001 => b.ym2.read_port((addr & 1) as u8),
            0x4000..=0xFFFF => b.audio_rom[usize::from(addr)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        let b = &mut *self.0;
        match addr {
            0x0000..=0x07FF => b.audio_ram[usize::from(addr)] = val,
            0x2800..=0x2801 => b.ym1.write_port((addr & 1) as u8, val),
            0x3000..=0x3001 => b.ym2.write_port((addr & 1) as u8, val),
            _ => {}
        }
    }
}

struct XainDriver {
    desc: &'static RomSetDesc,
    config: DriverConfig,
    main_cpu: M6809Cpu,
    sub_cpu: M6809Cpu,
    audio_cpu: M6809Cpu,
    board: XainBoard,
    gfx1: Vec<u8>,
    gfx1_count: usize,
    gfx2: Vec<u8>,
    gfx2_count: usize,
    gfx3: Vec<u8>,
    gfx3_count: usize,
    gfx4: Vec<u8>,
    gfx4_count: usize,
    fb: Framebuffer,
    mixer: AudioMixer,
    ym1_buf: Vec<i16>,
    ym2_buf: Vec<i16>,
    ym1_clk_rem: u32,
    ym2_clk_rem: u32,
    audio_frac: u64,
}

impl XainDriver {
    fn draw_bg_scanline(&mut self, layer: usize, fb_y: usize, screen_y: i32, opaque: bool) {
        let (gfx, count, pal_base) = if layer == 0 {
            (&self.gfx3, self.gfx3_count, 384usize)
        } else {
            (&self.gfx2, self.gfx2_count, 256usize)
        };
        if count == 0 {
            return;
        }
        let flip = self.board.flipscreen;
        let sx_reg = self.board.bg_scrollx(layer);
        let sy_reg = self.board.bg_scrolly(layer);
        let map_y =
            if flip { (255 - screen_y - sy_reg) & 0x1FF } else { (screen_y + sy_reg) & 0x1FF }
                as usize;
        let row = map_y >> 4;
        let py = map_y & 15;
        let vram = &self.board.bgram[layer];

        for fb_x in 0..256usize {
            let map_x = if flip {
                (255 - fb_x as i32 - sx_reg) & 0x1FF
            } else {
                (fb_x as i32 + sx_reg) & 0x1FF
            } as usize;
            let col = map_x >> 4;
            let idx =
                (col & 0x0F) + ((row & 0x0F) << 4) + ((col & 0x10) << 4) + ((row & 0x10) << 5);
            let attr = vram[idx | 0x400];
            let code = (usize::from(vram[idx]) | (usize::from(attr & 7) << 8)) % count;
            let flip_x = (attr & 0x80) != 0;
            let px = if flip_x { 15 - (map_x & 15) } else { map_x & 15 };
            let pen = gfx[code * 256 + py * 16 + px];
            if opaque || pen != 0 {
                let color = usize::from((attr & 0x70) >> 4);
                let cidx = pal_base + color * 16 + usize::from(pen);
                put_px(&mut self.fb, fb_x, fb_y, self.board.palette[cidx & 0x1FF]);
            }
        }
    }

    fn draw_char_scanline(&mut self, fb_y: usize, screen_y: i32, opaque: bool) {
        if self.gfx1_count == 0 {
            return;
        }
        let flip = self.board.flipscreen;
        let map_y = if flip { (255 - screen_y) & 0xFF } else { screen_y & 0xFF } as usize;
        let row = map_y >> 3;
        let py = map_y & 7;
        for fb_x in 0..256usize {
            let map_x = if flip { 255 - fb_x } else { fb_x };
            let col = map_x >> 3;
            let px = map_x & 7;
            let idx = row * 32 + col;
            let attr = self.board.charram[idx | 0x400];
            let code = (usize::from(self.board.charram[idx]) | (usize::from(attr & 3) << 8))
                % self.gfx1_count;
            let pen = self.gfx1[code * 64 + py * 8 + px];
            if opaque || pen != 0 {
                let color = usize::from((attr & 0xE0) >> 5);
                let cidx = color * 16 + usize::from(pen);
                put_px(&mut self.fb, fb_x, fb_y, self.board.palette[cidx & 0x1FF]);
            }
        }
    }

    fn draw_sprites_scanline(&mut self, fb_y: usize, screen_y: i32) {
        if self.gfx4_count == 0 {
            return;
        }
        let flip = self.board.flipscreen;
        for offs in (0..self.board.spriteram.len()).step_by(4) {
            let attr = self.board.spriteram[offs + 1];
            let numtile =
                usize::from(self.board.spriteram[offs + 2]) | (usize::from(attr & 7) << 8);
            let color = usize::from((attr & 0x38) >> 3);
            let mut sx = 238i32 - i32::from(self.board.spriteram[offs + 3]);
            if sx <= -7 {
                sx += 256;
            }
            let mut sy = 240i32 - i32::from(self.board.spriteram[offs]);
            if sy <= -7 {
                sy += 256;
            }
            let mut flipx = (attr & 0x40) != 0;
            let mut flipy = false;
            if flip {
                sx = 238 - sx;
                sy = 240 - sy;
                flipx = !flipx;
                flipy = !flipy;
            }

            let parts: [(usize, i32); 2] = if (attr & 0x80) != 0 {
                [(numtile, if flipy { sy + 16 } else { sy - 16 }), (numtile + 1, sy)]
            } else {
                [(numtile, sy), (0, -1000)]
            };
            let count = if (attr & 0x80) != 0 { 2 } else { 1 };
            for &(tile, ty) in &parts[..count] {
                let dy = screen_y - ty;
                if !(0..16).contains(&dy) {
                    continue;
                }
                let py = if flipy { 15 - dy as usize } else { dy as usize };
                let tbase = (tile % self.gfx4_count) * 256 + py * 16;
                let cbase = 128 + color * 16;
                for px in 0..16usize {
                    let dx = sx + px as i32;
                    if !(0..256).contains(&dx) {
                        continue;
                    }
                    let src_x = if flipx { 15 - px } else { px };
                    let pen = self.gfx4[tbase + src_x];
                    if pen != 0 {
                        let cidx = cbase + usize::from(pen);
                        put_px(&mut self.fb, dx as usize, fb_y, self.board.palette[cidx & 0x1FF]);
                    }
                }
            }
        }
    }

    fn render_scanline(&mut self, scanline: usize) {
        if !(8..248).contains(&scanline) {
            return;
        }
        let fb_y = scanline - 8;
        let screen_y = scanline as i32;
        match self.board.pri & 7 {
            0 => {
                self.draw_bg_scanline(0, fb_y, screen_y, true);
                self.draw_bg_scanline(1, fb_y, screen_y, false);
                self.draw_sprites_scanline(fb_y, screen_y);
                self.draw_char_scanline(fb_y, screen_y, false);
            }
            1 => {
                self.draw_bg_scanline(1, fb_y, screen_y, true);
                self.draw_bg_scanline(0, fb_y, screen_y, false);
                self.draw_sprites_scanline(fb_y, screen_y);
                self.draw_char_scanline(fb_y, screen_y, false);
            }
            2 => {
                self.draw_char_scanline(fb_y, screen_y, true);
                self.draw_bg_scanline(0, fb_y, screen_y, false);
                self.draw_sprites_scanline(fb_y, screen_y);
                self.draw_bg_scanline(1, fb_y, screen_y, false);
            }
            3 => {
                self.draw_char_scanline(fb_y, screen_y, true);
                self.draw_bg_scanline(1, fb_y, screen_y, false);
                self.draw_sprites_scanline(fb_y, screen_y);
                self.draw_bg_scanline(0, fb_y, screen_y, false);
            }
            4 => {
                self.draw_bg_scanline(0, fb_y, screen_y, true);
                self.draw_char_scanline(fb_y, screen_y, false);
                self.draw_sprites_scanline(fb_y, screen_y);
                self.draw_bg_scanline(1, fb_y, screen_y, false);
            }
            5 => {
                self.draw_bg_scanline(1, fb_y, screen_y, true);
                self.draw_char_scanline(fb_y, screen_y, false);
                self.draw_sprites_scanline(fb_y, screen_y);
                self.draw_bg_scanline(0, fb_y, screen_y, false);
            }
            6 => {
                self.draw_bg_scanline(0, fb_y, screen_y, true);
                self.draw_sprites_scanline(fb_y, screen_y);
                self.draw_bg_scanline(1, fb_y, screen_y, false);
                self.draw_char_scanline(fb_y, screen_y, false);
            }
            _ => {
                self.draw_bg_scanline(1, fb_y, screen_y, true);
                self.draw_sprites_scanline(fb_y, screen_y);
                self.draw_bg_scanline(0, fb_y, screen_y, false);
                self.draw_char_scanline(fb_y, screen_y, false);
            }
        }
    }
}

impl ArcadeDriver for XainDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        if self.board.mcu.is_some() {
            "Technos Xain'd Sleena (3x MC6809 1.5 MHz + MC68705P5 MCU + 2x YM2203)".to_owned()
        } else {
            "Technos Xain'd Sleena bootleg (3x MC6809 1.5 MHz + 2x YM2203)".to_owned()
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.board.update_inputs(input, &self.config);
        self.ym1_buf.clear();
        self.ym2_buf.clear();
        let slice_main = scale_cycles(16, self.config.cpu_speed_percent);

        for scanline in 0..TOTAL_SCANLINES {
            let vcount_old = technos_scanline_to_vcount(if scanline == 0 {
                TOTAL_SCANLINES - 1
            } else {
                scanline - 1
            });
            let vcount = technos_scanline_to_vcount(scanline);

            if (vcount_old & 8) == 0 && (vcount & 8) != 0 {
                self.board.main_firq = true;
            }
            if vcount == 0xF8 {
                self.board.main_nmi = true;
            }
            self.board.vblank = vcount >= 247;

            // 6 tightly interleaved slices per scanline (16 E-cycles each = 96/line) for shared-RAM sync.
            for _ in 0..6 {
                {
                    self.main_cpu.set_nmi(self.board.main_nmi);
                    self.main_cpu.set_firq(self.board.main_firq);
                    self.main_cpu.set_irq(self.board.main_irq);
                    let mut bus = XainMainBus(&mut self.board);
                    step_6809(&mut self.main_cpu, &mut bus, slice_main);
                }
                {
                    self.sub_cpu.set_irq(self.board.sub_irq);
                    let mut bus = XainSubBus(&mut self.board);
                    step_6809(&mut self.sub_cpu, &mut bus, 16);
                }
                if let Some(mcu) = &mut self.board.mcu {
                    mcu.step_cycles(8);
                }
            }

            {
                self.audio_cpu.set_irq(self.board.soundlatch.pending);
                self.audio_cpu.set_firq(self.board.ym1.irq());
                let mut bus = XainAudioBus(&mut self.board);
                step_6809(&mut self.audio_cpu, &mut bus, 96);
            }

            // Dual YM2203 @ 3.0 MHz = 192 master clocks per scanline.
            self.ym1_clk_rem += 192;
            let cps1 = self.board.ym1.clocks_per_sample();
            while self.ym1_clk_rem >= cps1 {
                self.ym1_clk_rem -= cps1;
                if render_audio {
                    self.ym1_buf.push(half(
                        self.board
                            .ym1
                            .step_sample_mixed(route(0.40, YM2203_FM), route(0.50, YM2203_SSG)),
                    ));
                } else {
                    self.board.ym1.step_timers_only(1);
                }
            }
            self.ym2_clk_rem += 192;
            let cps2 = self.board.ym2.clocks_per_sample();
            while self.ym2_clk_rem >= cps2 {
                self.ym2_clk_rem -= cps2;
                if render_audio {
                    self.ym2_buf.push(half(
                        self.board
                            .ym2
                            .step_sample_mixed(route(0.40, YM2203_FM), route(0.50, YM2203_SSG)),
                    ));
                } else {
                    self.board.ym2.step_timers_only(1);
                }
            }

            if render_video {
                self.render_scanline(scanline);
            }
        }

        let out_frames = next_audio_frames(&mut self.audio_frac);
        self.mixer.begin_frame(out_frames);
        if render_audio {
            self.mixer.mix_resampled_mono(&self.ym1_buf, DOUBLE);
            self.mixer.mix_resampled_mono(&self.ym2_buf, DOUBLE);
        }
        let _ = self.mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        self.board.reset();
        self.main_cpu = M6809Cpu::new();
        {
            let mut bus = XainMainBus(&mut self.board);
            self.main_cpu.reset(&mut bus);
        }
        self.sub_cpu = M6809Cpu::new();
        {
            let mut bus = XainSubBus(&mut self.board);
            self.sub_cpu.reset(&mut bus);
        }
        self.audio_cpu = M6809Cpu::new();
        {
            let mut bus = XainAudioBus(&mut self.board);
            self.audio_cpu.reset(&mut bus);
        }
        self.ym1_clk_rem = 0;
        self.ym2_clk_rem = 0;
        self.audio_frac = 0;
        self.mixer.reset();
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

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TXAI", 1, |io, _| {
            self.main_cpu.state(io);
            self.sub_cpu.state(io);
            self.audio_cpu.state(io);
            io.bytes(&mut self.board.shared_ram);
            io.bytes(&mut self.board.charram);
            io.bytes(&mut self.board.bgram[0]);
            io.bytes(&mut self.board.bgram[1]);
            io.bytes(&mut self.board.spriteram);
            io.bytes(&mut self.board.pal_lo);
            io.bytes(&mut self.board.pal_hi);
            state_palette(&mut self.board.palette, io);
            io.bytes(&mut self.board.audio_ram);
            self.board.main_bank.state(io);
            self.board.sub_bank.state(io);
            self.board.pri.state(io);
            io.bytes(&mut self.board.scrollx[0]);
            io.bytes(&mut self.board.scrollx[1]);
            io.bytes(&mut self.board.scrolly[0]);
            io.bytes(&mut self.board.scrolly[1]);
            self.board.flipscreen.state(io);
            self.board.vblank.state(io);
            self.board.main_nmi.state(io);
            self.board.main_firq.state(io);
            self.board.main_irq.state(io);
            self.board.sub_irq.state(io);
            self.board.soundlatch.state(io);
            if let Some(mcu) = &mut self.board.mcu {
                mcu.state(io);
            }
            self.board.ym1.state(io);
            self.board.ym2.state(io);
            self.ym1_clk_rem.state(io);
            self.ym2_clk_rem.state(io);
            self.audio_frac.state(io);
            self.mixer.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.board.shared_ram)
    }
}

fn create_xain(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let main_rom = copy_padded(rom_set.require_region("maincpu")?, 0x10000, 0x00);
    let sub_rom = copy_padded(rom_set.require_region("sub")?, 0x10000, 0x00);
    let audio_rom = copy_padded(rom_set.require_region("audiocpu")?, 0x10000, 0x00);
    let mcu_rom = rom_set.region("mcu:mcu");

    let gfx1_rom = rom_set.require_region("gfx1")?;
    let char_layout = GfxLayout {
        width: 8,
        height: 8,
        plane_offsets: &[0, 2, 4, 6],
        x_offsets: &XAIN_CHAR_X,
        y_offsets: &XAIN_CHAR_Y,
        char_increment: 32 * 8,
    };
    let gfx1_count = gfx1_rom.len() / 32;
    let gfx1 = decode_gfx_count(gfx1_rom, &char_layout, gfx1_count);
    let (gfx2, gfx2_count) = decode_xain_16x16(rom_set.require_region("gfx2")?);
    let (gfx3, gfx3_count) = decode_xain_16x16(rom_set.require_region("gfx3")?);
    let (gfx4, gfx4_count) = decode_xain_16x16(rom_set.require_region("gfx4")?);

    let mut drv = XainDriver {
        desc: rom_set.desc,
        config: *config,
        main_cpu: M6809Cpu::new(),
        sub_cpu: M6809Cpu::new(),
        audio_cpu: M6809Cpu::new(),
        board: XainBoard::new(main_rom, sub_rom, audio_rom, mcu_rom),
        gfx1,
        gfx1_count,
        gfx2,
        gfx2_count,
        gfx3,
        gfx3_count,
        gfx4,
        gfx4_count,
        fb: Framebuffer::new(256, 240),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        ym1_buf: Vec::with_capacity(1024),
        ym2_buf: Vec::with_capacity(1024),
        ym1_clk_rem: 0,
        ym2_clk_rem: 0,
        audio_frac: 0,
    };
    drv.reset();
    Ok(Box::new(drv))
}

// ============================================================================
// 4. Technos U.S. Championship V'ball (`vball.cpp`)
// ============================================================================

struct VballBoard {
    is_4p: bool,
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    oki_rom: Vec<u8>,
    color_proms: Vec<u8>,
    work_ram: Vec<u8>,
    spriteram: Vec<u8>,
    videoram: Vec<u8>,
    attribram: Vec<u8>,
    audio_ram: Vec<u8>,
    palette: [[u8; 4]; 256],
    main_bank: u8,
    gfxset: u8,
    scrollx_hi: u16,
    scrollx_lo: u8,
    scrolly_hi: u16,
    scrolly_lo: u8,
    bgprombank: u8,
    spprombank: u8,
    flipscreen: bool,
    vblank: bool,
    main_nmi: bool,
    main_irq: bool,
    soundlatch: SoundLatch,
    z80_nmi_trigger: bool,
    ym2151: Ym2151,
    oki: Oki6295,
    in_p: [u8; 4],
    system_base: u8,
    dsw1: u8,
    dsw2: u8,
}

impl VballBoard {
    fn new(
        is_4p: bool,
        main_rom: Vec<u8>,
        audio_rom: Vec<u8>,
        oki_rom: Vec<u8>,
        color_proms: Vec<u8>,
    ) -> Self {
        let mut board = Self {
            is_4p,
            main_rom,
            audio_rom,
            oki_rom,
            color_proms,
            work_ram: vec![0; 0x0800],
            spriteram: vec![0; 0x0100],
            videoram: vec![0; 0x1000],
            attribram: vec![0; 0x1000],
            audio_ram: vec![0; 0x0800],
            palette: [[0, 0, 0, 0xFF]; 256],
            main_bank: 0,
            gfxset: 0,
            scrollx_hi: 0,
            scrollx_lo: 0,
            scrolly_hi: 0,
            scrolly_lo: 0,
            bgprombank: 0xFF,
            spprombank: 0xFF,
            flipscreen: false,
            vblank: false,
            main_nmi: false,
            main_irq: false,
            soundlatch: SoundLatch::default(),
            z80_nmi_trigger: false,
            ym2151: Ym2151::new(),
            oki: Oki6295::new(true),
            in_p: [0xFF; 4],
            system_base: 0xF7,
            dsw1: if is_4p { 0x43 } else { 0xFC },
            dsw2: 0xBF,
        };
        board.set_bgprombank(0);
        board.set_spprombank(0);
        board
    }

    fn reset(&mut self) {
        self.work_ram.fill(0);
        self.spriteram.fill(0);
        self.videoram.fill(0);
        self.attribram.fill(0);
        self.audio_ram.fill(0);
        self.main_bank = 0;
        self.gfxset = 0;
        self.scrollx_hi = 0;
        self.scrollx_lo = 0;
        self.scrolly_hi = 0;
        self.scrolly_lo = 0;
        self.bgprombank = 0xFF;
        self.spprombank = 0xFF;
        self.set_bgprombank(0);
        self.set_spprombank(0);
        self.flipscreen = false;
        self.vblank = false;
        self.main_nmi = false;
        self.main_irq = false;
        self.soundlatch.reset();
        self.z80_nmi_trigger = false;
        self.ym2151.reset();
        self.oki.reset();
    }

    fn set_bgprombank(&mut self, bank: u8) {
        let bank = bank & 7;
        if self.bgprombank == bank {
            return;
        }
        let base = usize::from(bank) * 0x80;
        for (i, slot) in self.palette[..128].iter_mut().enumerate() {
            let idx = base + i;
            let r = pal4bit(self.color_proms.get(idx).copied().unwrap_or(0));
            let g = pal4bit(self.color_proms.get(0x0800 + idx).copied().unwrap_or(0));
            let b = pal4bit(self.color_proms.get(0x1000 + idx).copied().unwrap_or(0));
            *slot = [r, g, b, 0xFF];
        }
        self.bgprombank = bank;
    }

    fn set_spprombank(&mut self, bank: u8) {
        let bank = bank & 7;
        if self.spprombank == bank {
            return;
        }
        let base = 0x0400 + usize::from(bank) * 0x80;
        for (i, slot) in self.palette[128..256].iter_mut().enumerate() {
            let idx = base + i;
            let r = pal4bit(self.color_proms.get(idx).copied().unwrap_or(0));
            let g = pal4bit(self.color_proms.get(0x0800 + idx).copied().unwrap_or(0));
            let b = pal4bit(self.color_proms.get(0x1000 + idx).copied().unwrap_or(0));
            *slot = [r, g, b, 0xFF];
        }
        self.spprombank = bank;
    }

    fn encode_player(&self, input: &FrameInput, player: usize) -> u8 {
        if !self.is_4p && player >= 2 {
            return 0xFF;
        }
        let (up, down, left, right) = player_dirs(input, player);
        let pad = input.pads[player];
        let mut v = 0xFFu8;
        if right {
            v &= !0x01;
        }
        if left {
            v &= !0x02;
        }
        if up {
            v &= !0x04;
        }
        if down {
            v &= !0x08;
        }
        if pad.has(ArcadePad::BTN1) {
            v &= !0x10;
        }
        if pad.has(ArcadePad::BTN2) {
            v &= !0x20;
        }
        if pad.has(ArcadePad::START) {
            v &= !0x80;
        }
        v
    }

    fn update_inputs(&mut self, input: &FrameInput, config: &DriverConfig) {
        self.in_p = std::array::from_fn(|p| self.encode_player(input, p));
        let mut sys = 0xF7u8;
        if input.pads[0].has(ArcadePad::COIN) {
            sys &= !0x01;
        }
        if input.pads[1].has(ArcadePad::COIN) {
            sys &= !0x02;
        }
        if input.service_active || input.pads[0].has(ArcadePad::SERVICE) {
            sys &= !0x04;
        }
        self.system_base = sys;

        self.dsw1 = if self.is_4p {
            let diff = match config.difficulty {
                Difficulty::Easiest | Difficulty::Easy => 0x02,
                Difficulty::Default | Difficulty::Normal => 0x03,
                Difficulty::Hard => 0x01,
                Difficulty::Hardest => 0x00,
            };
            0x40 | diff
        } else {
            let diff = match config.difficulty {
                Difficulty::Easiest | Difficulty::Easy => 0x04,
                Difficulty::Normal => 0x00,
                Difficulty::Hard => 0x08,
                Difficulty::Default | Difficulty::Hardest => 0x0C,
            };
            0xF0 | diff
        };
        self.dsw2 = 0xBF;
    }
}

struct VballMainBus<'a>(&'a mut VballBoard);

impl M6502Bus for VballMainBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        let b = &mut *self.0;
        match addr {
            0x0000..=0x07FF => b.work_ram[usize::from(addr)],
            0x0800..=0x08FF => b.spriteram[usize::from(addr - 0x0800)],
            0x1000 => b.in_p[0],
            0x1001 => b.in_p[1],
            0x1002 => (b.system_base & !0x08) | if b.vblank { 0x08 } else { 0x00 },
            0x1003 => b.dsw1,
            0x1004 => b.dsw2,
            0x1005 => b.in_p[2],
            0x1006 => b.in_p[3],
            0x2000..=0x2FFF => b.videoram[usize::from(addr - 0x2000)],
            0x3000..=0x3FFF => b.attribram[usize::from(addr - 0x3000)],
            0x4000..=0x7FFF => {
                let off = usize::from(b.main_bank & 1) * 0x4000 + usize::from(addr - 0x4000);
                b.main_rom[off]
            }
            0x8000..=0xFFFF => b.main_rom[usize::from(addr)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        let b = &mut *self.0;
        match addr {
            0x0000..=0x07FF => b.work_ram[usize::from(addr)] = val,
            0x0800..=0x08FF => b.spriteram[usize::from(addr - 0x0800)] = val,
            0x1008 => {
                b.flipscreen = (val & 1) == 0;
                b.scrollx_hi = u16::from(val & 0x02) << 7;
                b.set_bgprombank((val >> 2) & 0x07);
                b.set_spprombank((val >> 5) & 0x07);
            }
            0x1009 => {
                b.main_bank = val & 1;
                b.gfxset = (val & 0x20) ^ 0x20;
                b.scrolly_hi = u16::from(val & 0x40) << 2;
            }
            0x100A => b.main_nmi = false,
            0x100B => b.main_irq = false,
            0x100C => b.scrollx_lo = val,
            0x100D => {
                b.soundlatch.write(val);
                b.z80_nmi_trigger = true;
            }
            0x100E => b.scrolly_lo = val,
            0x2000..=0x2FFF => b.videoram[usize::from(addr - 0x2000)] = val,
            0x3000..=0x3FFF => b.attribram[usize::from(addr - 0x3000)] = val,
            _ => {}
        }
    }

    fn nmi(&mut self) -> bool {
        self.0.main_nmi
    }

    fn irq(&mut self) -> bool {
        self.0.main_irq
    }
}

struct VballAudioBus<'a>(&'a mut VballBoard);

impl Z80Bus for VballAudioBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        let b = &mut *self.0;
        match addr {
            0x0000..=0x7FFF => b.audio_rom[usize::from(addr)],
            0x8000..=0x87FF => b.audio_ram[usize::from(addr - 0x8000)],
            0x8800..=0x8801 => b.ym2151.read_port((addr & 1) as u8),
            0x9800..=0x9803 => b.oki.read_status(),
            0xA000 => b.soundlatch.read(),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        let b = &mut *self.0;
        match addr {
            0x8000..=0x87FF => b.audio_ram[usize::from(addr - 0x8000)] = val,
            0x8800..=0x8801 => b.ym2151.write_port((addr & 1) as u8, val),
            0x9800..=0x9803 => b.oki.write(val, &b.oki_rom),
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
        self.0.ym2151.irq()
    }
}

struct VballDriver {
    desc: &'static RomSetDesc,
    config: DriverConfig,
    main_cpu: M6502Cpu,
    audio_cpu: Z80Cpu,
    board: VballBoard,
    bg_gfx: Vec<u8>,
    bg_count: usize,
    spr_gfx: Vec<u8>,
    spr_count: usize,
    fb: Framebuffer,
    mixer: AudioMixer,
    ym_buf: Vec<i16>,
    oki_buf: Vec<i16>,
    z80_clk_acc: u64,
    ym_clk_acc: u64,
    oki_clk_acc: u64,
    audio_frac: u64,
}

impl VballDriver {
    fn render_bg_scanline(&mut self, scanline: usize) {
        if !(8..248).contains(&scanline) || self.bg_count == 0 {
            return;
        }
        let fb_y = scanline - 8;
        let flip = self.board.flipscreen;
        let scrollx = i32::from(self.board.scrollx_hi) + i32::from(self.board.scrollx_lo) + 4;
        let scrolly = i32::from(self.board.scrolly_hi) + i32::from(self.board.scrolly_lo);
        let screen_y = scanline as i32;
        let map_y =
            if flip { (255 - screen_y - scrolly) & 0x1FF } else { (screen_y + scrolly) & 0x1FF }
                as usize;
        let row = map_y >> 3;
        let py = map_y & 7;
        let gfxset_off = usize::from(self.board.gfxset) << 8;

        for fb_x in 0..256usize {
            let map_x = if flip {
                (255 - fb_x as i32 - scrollx) & 0x1FF
            } else {
                (fb_x as i32 + scrollx) & 0x1FF
            } as usize;
            let col = map_x >> 3;
            let px = map_x & 7;
            let idx =
                (col & 0x1F) + ((row & 0x1F) << 5) + ((col & 0x20) << 5) + ((row & 0x20) << 6);
            let attr = self.board.attribram[idx];
            let code = (usize::from(self.board.videoram[idx])
                + (usize::from(attr & 0x1F) << 8)
                + gfxset_off)
                % self.bg_count;
            let color = usize::from((attr >> 5) & 7);
            let pen = self.bg_gfx[code * 64 + py * 8 + px];
            let cidx = color * 16 + usize::from(pen);
            put_px(&mut self.fb, fb_x, fb_y, self.board.palette[cidx & 0xFF]);
        }
    }

    fn render_sprites(&mut self) {
        if self.spr_count == 0 {
            return;
        }
        let flip = self.board.flipscreen;
        for i in (0..self.board.spriteram.len()).step_by(4) {
            let attr = self.board.spriteram[i + 1];
            let which = usize::from(self.board.spriteram[i + 2]) + (usize::from(attr & 0x07) << 8);
            let mut sx = ((i32::from(self.board.spriteram[i + 3]) + 8) & 0xFF) - 7;
            let mut sy = 240i32 - i32::from(self.board.spriteram[i]);
            let double_y = (attr & 0x80) != 0;
            let color = usize::from((attr & 0x38) >> 3);
            let mut flipx = (attr & 0x40) == 0;
            let mut flipy = false;
            let mut dy = -16i32;

            if flip {
                sx = 240 - sx;
                sy = 240 - sy;
                flipx = !flipx;
                flipy = !flipy;
                dy = -dy;
            }

            let cbase = 128 + color * 16;
            if double_y {
                blit_tile(
                    &mut self.fb,
                    &self.spr_gfx,
                    self.spr_count,
                    16,
                    16,
                    which,
                    &self.board.palette,
                    cbase,
                    sx,
                    sy + dy - 8,
                    flipx,
                    flipy,
                    Some(0),
                );
                blit_tile(
                    &mut self.fb,
                    &self.spr_gfx,
                    self.spr_count,
                    16,
                    16,
                    which + 1,
                    &self.board.palette,
                    cbase,
                    sx,
                    sy - 8,
                    flipx,
                    flipy,
                    Some(0),
                );
            } else {
                blit_tile(
                    &mut self.fb,
                    &self.spr_gfx,
                    self.spr_count,
                    16,
                    16,
                    which,
                    &self.board.palette,
                    cbase,
                    sx,
                    sy - 8,
                    flipx,
                    flipy,
                    Some(0),
                );
            }
        }
    }
}

impl ArcadeDriver for VballDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        if self.board.is_4p {
            "Technos U.S. Championship V'ball 4P (M6502 2 MHz + Z80 3.58 MHz + YM2151 + OKI6295)"
                .to_owned()
        } else {
            "Technos U.S. Championship V'ball 2P (M6502 2 MHz + Z80 3.58 MHz + YM2151 + OKI6295)"
                .to_owned()
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.board.update_inputs(input, &self.config);
        self.ym_buf.clear();
        self.oki_buf.clear();
        let main_per_line = scale_cycles(128, self.config.cpu_speed_percent);
        let main_base = self.main_cpu.cycles();

        for scanline in 0..TOTAL_SCANLINES {
            self.board.vblank = !(8..248).contains(&scanline);
            let vcount_old = technos_scanline_to_vcount(if scanline == 0 {
                TOTAL_SCANLINES - 1
            } else {
                scanline - 1
            });
            let vcount = technos_scanline_to_vcount(scanline);

            if (vcount_old & 8) == 0 && (vcount & 8) != 0 {
                self.board.main_irq = true;
            }
            if vcount == 0xF8 {
                self.board.main_nmi = true;
            }

            {
                let mut bus = VballMainBus(&mut self.board);
                step_6502(
                    &mut self.main_cpu,
                    &mut bus,
                    main_base + main_per_line * (scanline as u64 + 1),
                );
            }
            if self.board.z80_nmi_trigger {
                self.board.z80_nmi_trigger = false;
                self.audio_cpu.nmi();
            }

            // Z80 & YM2151 @ 3.579545 MHz over 15,625 Hz line rate -> 3_579_545 / 15_625 ticks/line.
            self.z80_clk_acc += 3_579_545;
            let z80_ticks = self.z80_clk_acc / 15_625;
            self.z80_clk_acc %= 15_625;
            {
                let target = self.audio_cpu.cycles().saturating_add(z80_ticks);
                let mut bus = VballAudioBus(&mut self.board);
                self.audio_cpu.run(&mut bus, target);
            }

            self.ym_clk_acc += z80_ticks;
            while self.ym_clk_acc >= 64 {
                self.ym_clk_acc -= 64;
                if render_audio {
                    let (l, r) = self.board.ym2151.step_sample();
                    self.ym_buf.push(l);
                    self.ym_buf.push(r);
                } else {
                    self.board.ym2151.step_timers_only(1);
                }
            }

            // OKI6295 @ 1.056 MHz / 132 = 8,000 Hz -> 8_000 / 15_625 samples per scanline.
            self.oki_clk_acc += 8_000;
            while self.oki_clk_acc >= 15_625 {
                self.oki_clk_acc -= 15_625;
                let s = self.board.oki.step_sample(&self.board.oki_rom);
                if render_audio {
                    self.oki_buf.push(s);
                }
            }

            if render_video {
                self.render_bg_scanline(scanline);
            }
        }

        if render_video {
            self.render_sprites();
        }

        let out_frames = next_audio_frames(&mut self.audio_frac);
        self.mixer.begin_frame(out_frames);
        if render_audio {
            self.mixer.mix_resampled_stereo(&self.ym_buf, route(0.60, YM2151));
            self.mixer.mix_resampled_mono(&self.oki_buf, route(1.0, MSM6295));
        }
        let _ = self.mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        self.board.reset();
        self.main_cpu = M6502Cpu::new(M6502Variant::Nmos);
        {
            let mut bus = VballMainBus(&mut self.board);
            self.main_cpu.step(&mut bus);
        }
        self.audio_cpu = crate::z80::power_on();
        self.audio_cpu.reset();
        self.z80_clk_acc = 0;
        self.ym_clk_acc = 0;
        self.oki_clk_acc = 0;
        self.audio_frac = 0;
        self.mixer.reset();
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

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TVBL", 1, |io, _| {
            self.main_cpu.state(io);
            self.audio_cpu.state(io);
            io.bytes(&mut self.board.work_ram);
            io.bytes(&mut self.board.spriteram);
            io.bytes(&mut self.board.videoram);
            io.bytes(&mut self.board.attribram);
            io.bytes(&mut self.board.audio_ram);
            state_palette(&mut self.board.palette, io);
            self.board.main_bank.state(io);
            self.board.gfxset.state(io);
            self.board.scrollx_hi.state(io);
            self.board.scrollx_lo.state(io);
            self.board.scrolly_hi.state(io);
            self.board.scrolly_lo.state(io);
            self.board.bgprombank.state(io);
            self.board.spprombank.state(io);
            self.board.flipscreen.state(io);
            self.board.vblank.state(io);
            self.board.main_nmi.state(io);
            self.board.main_irq.state(io);
            self.board.soundlatch.state(io);
            self.board.z80_nmi_trigger.state(io);
            self.board.ym2151.state(io);
            self.board.oki.state(io);
            self.z80_clk_acc.state(io);
            self.ym_clk_acc.state(io);
            self.oki_clk_acc.state(io);
            self.audio_frac.state(io);
            self.mixer.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.board.work_ram)
    }
}

fn create_vball(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let is_4p = rom_set.desc.players >= 4;
    let main_rom = copy_padded(rom_set.require_region("maincpu")?, 0x10000, 0x00);
    let audio_rom = copy_padded(rom_set.require_region("audiocpu")?, 0x08000, 0x00);
    let oki_rom = copy_padded(rom_set.require_region("oki")?, 0x40000, 0x00);
    let color_proms = copy_padded(rom_set.require_region("color_proms")?, 0x1800, 0x00);

    let fg_rom = rom_set.require_region("fg_tiles")?;
    let bg_layout = GfxLayout {
        width: 8,
        height: 8,
        plane_offsets: &[0, 2, 4, 6],
        x_offsets: &XAIN_CHAR_X,
        y_offsets: &XAIN_CHAR_Y,
        char_increment: 32 * 8,
    };
    let bg_count = fg_rom.len() / 32;
    let bg_gfx = decode_gfx_count(fg_rom, &bg_layout, bg_count);
    let (spr_gfx, spr_count) = decode_xain_16x16(rom_set.require_region("sprites")?);

    let mut drv = VballDriver {
        desc: rom_set.desc,
        config: *config,
        main_cpu: M6502Cpu::new(M6502Variant::Nmos),
        audio_cpu: crate::z80::power_on(),
        board: VballBoard::new(is_4p, main_rom, audio_rom, oki_rom, color_proms),
        bg_gfx,
        bg_count,
        spr_gfx,
        spr_count,
        fb: Framebuffer::new(256, 240),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        ym_buf: Vec::with_capacity(2048),
        oki_buf: Vec::with_capacity(256),
        z80_clk_acc: 0,
        ym_clk_acc: 0,
        oki_clk_acc: 0,
        audio_frac: 0,
    };
    drv.reset();
    Ok(Box::new(drv))
}

// ============================================================================
// 5. Technos Super Dodge Ball / Nekketsu Koukou Dodgeball Bu (`spdodgeb.cpp`)
// ============================================================================

/// Hitachi HD63701Y0 MCU wrapper for Super Dodge Ball (`22ja-0.162`).
///
/// Maps the HD63701Y0 internal register space (`$0000..=$0027`, including Ports 1-7
/// and Timer 1), 256-byte internal RAM (`$0040..=$013F`), external host latch
/// (`$8080` R, `$8081..=$8085` W), and 16 KiB internal EPROM (`$C000..=$FFFF`).
struct SpdodgebMcu {
    cpu: M6800Cpu,
    hw: SpdodgebMcuHw,
}

struct SpdodgebMcuHw {
    rom: Vec<u8>,
    ram: [u8; 256],
    ddr: [u8; 7],
    port_out: [u8; 7],
    rp5cr: u8,
    p6csr: u8,
    tcsr: u8,
    counter: u16,
    counter_latch: u8,
    ocr: u16,
    icr: u16,
    tcsr_read_flags: u8,
    tcsr_dirty: bool,
    counter_dirty: bool,
    ocr_dirty: bool,
    io_regs: [u8; 16],
    p1_in: u8,
    p2_in: u8,
    in1_in: u8,
    mculatch: SoundLatch,
    inputs: [u8; 5],
    mcu_status: u8,
}

impl SpdodgebMcuHw {
    fn new(rom: &[u8]) -> Self {
        Self {
            rom: copy_padded(rom, 0x4000, 0xFF),
            ram: [0; 256],
            ddr: [0; 7],
            port_out: [0; 7],
            rp5cr: 0xC0,
            p6csr: 0,
            tcsr: 0,
            counter: 0,
            counter_latch: 0,
            ocr: 0xFFFF,
            icr: 0,
            tcsr_read_flags: 0,
            tcsr_dirty: false,
            counter_dirty: false,
            ocr_dirty: false,
            io_regs: [0; 16],
            p1_in: 0xFF,
            p2_in: 0xFF,
            in1_in: 0x3F,
            mculatch: SoundLatch::default(),
            inputs: [0; 5],
            mcu_status: 0,
        }
    }

    fn reset(&mut self) {
        self.ram.fill(0);
        self.ddr.fill(0);
        self.port_out.fill(0);
        self.rp5cr = 0xC0;
        self.p6csr = 0;
        self.tcsr = 0;
        self.counter = 0;
        self.counter_latch = 0;
        self.ocr = 0xFFFF;
        self.icr = 0;
        self.tcsr_read_flags = 0;
        self.tcsr_dirty = false;
        self.counter_dirty = false;
        self.ocr_dirty = false;
        self.io_regs.fill(0);
        self.mculatch.reset();
        self.inputs = [0; 5];
        self.mcu_status = 0;
    }

    #[inline]
    fn update_p5_status(&mut self) {
        let out = (self.port_out[4] & self.ddr[4]) | (!self.ddr[4]);
        self.mcu_status = out & 0xC0;
    }
}

impl M6800Bus for SpdodgebMcuHw {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000 => self.ddr[0],
            0x0001 => self.ddr[1],
            0x0002 => (self.port_out[0] & self.ddr[0]) | (!self.ddr[0]),
            0x0003 => (self.port_out[1] & self.ddr[1]) | (self.p1_in & !self.ddr[1]),
            0x0004 => self.ddr[2],
            0x0005 => self.ddr[3],
            0x0006 => (self.port_out[2] & self.ddr[2]) | (!self.ddr[2]),
            0x0007 => (self.port_out[3] & self.ddr[3]) | (!self.ddr[3]),
            0x0008 => {
                self.tcsr_read_flags |=
                    self.tcsr & (m6800_tcsr::ICF | m6800_tcsr::OCF | m6800_tcsr::TOF);
                self.tcsr
            }
            0x0009 => {
                if (self.tcsr_read_flags & m6800_tcsr::TOF) != 0 {
                    self.tcsr &= !m6800_tcsr::TOF;
                    self.tcsr_read_flags &= !m6800_tcsr::TOF;
                    self.tcsr_dirty = true;
                }
                self.counter_latch = self.counter as u8;
                (self.counter >> 8) as u8
            }
            0x000A => self.counter_latch,
            0x000B => (self.ocr >> 8) as u8,
            0x000C => self.ocr as u8,
            0x000D => {
                if (self.tcsr_read_flags & m6800_tcsr::ICF) != 0 {
                    self.tcsr &= !m6800_tcsr::ICF;
                    self.tcsr_read_flags &= !m6800_tcsr::ICF;
                    self.tcsr_dirty = true;
                }
                (self.icr >> 8) as u8
            }
            0x000E => self.icr as u8,
            0x000F..=0x0013 => self.io_regs[usize::from(addr - 0x000F)],
            0x0014 => self.rp5cr,
            0x0015 => (self.port_out[4] & self.ddr[4]) | (self.in1_in & !self.ddr[4]),
            0x0016 => self.ddr[5],
            0x0017 => (self.port_out[5] & self.ddr[5]) | (self.p2_in & !self.ddr[5]),
            0x0018 => self.port_out[6],
            0x0019..=0x001F => self.io_regs[usize::from(addr - 0x0014)],
            0x0020 => self.ddr[4],
            0x0021 => self.p6csr,
            0x0040..=0x013F if (self.rp5cr & 0x40) != 0 => self.ram[usize::from(addr - 0x0040)],
            0x8080 => self.mculatch.read(),
            0xC000..=0xFFFF => self.rom[usize::from(addr - 0xC000)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000 => self.ddr[0] = val,
            0x0001 => self.ddr[1] = val,
            0x0002 => self.port_out[0] = val,
            0x0003 => self.port_out[1] = val,
            0x0004 => self.ddr[2] = val,
            0x0005 => self.ddr[3] = val,
            0x0006 => self.port_out[2] = val,
            0x0007 => self.port_out[3] = val,
            0x0008 => {
                self.tcsr = (self.tcsr & 0xE0) | (val & 0x1F);
                self.tcsr_dirty = true;
            }
            0x0009 => {
                self.counter = 0xFFF8;
                self.counter_dirty = true;
            }
            0x000A => {}
            0x000B => {
                self.ocr = (self.ocr & 0x00FF) | (u16::from(val) << 8);
                self.ocr_dirty = true;
                if (self.tcsr_read_flags & m6800_tcsr::OCF) != 0 {
                    self.tcsr &= !m6800_tcsr::OCF;
                    self.tcsr_read_flags &= !m6800_tcsr::OCF;
                    self.tcsr_dirty = true;
                }
            }
            0x000C => {
                self.ocr = (self.ocr & 0xFF00) | u16::from(val);
                self.ocr_dirty = true;
                if (self.tcsr_read_flags & m6800_tcsr::OCF) != 0 {
                    self.tcsr &= !m6800_tcsr::OCF;
                    self.tcsr_read_flags &= !m6800_tcsr::OCF;
                    self.tcsr_dirty = true;
                }
            }
            0x000F..=0x0013 => self.io_regs[usize::from(addr - 0x000F)] = val,
            0x0014 => self.rp5cr = val,
            0x0015 => {
                self.port_out[4] = val;
                self.update_p5_status();
            }
            0x0016 => self.ddr[5] = val,
            0x0017 => self.port_out[5] = val,
            0x0018 => self.port_out[6] = val,
            0x0019..=0x001F => self.io_regs[usize::from(addr - 0x0014)] = val,
            0x0020 => {
                self.ddr[4] = val;
                self.update_p5_status();
            }
            0x0021 => self.p6csr = val,
            0x0040..=0x013F if (self.rp5cr & 0x40) != 0 => {
                self.ram[usize::from(addr - 0x0040)] = val;
            }
            0x8081..=0x8085 => self.inputs[usize::from(addr - 0x8081)] = val,
            _ => {}
        }
    }
}

impl SpdodgebMcu {
    fn new(rom: &[u8]) -> Self {
        let mut cpu = M6800Cpu::new(M6800Variant::Hd63701);
        cpu.internal_peripherals = false;
        let mut mcu = Self { cpu, hw: SpdodgebMcuHw::new(rom) };
        mcu.reset();
        mcu
    }

    fn reset(&mut self) {
        self.hw.reset();
        self.cpu = M6800Cpu::new(M6800Variant::Hd63701);
        self.cpu.internal_peripherals = false;
        self.cpu.reset(&mut self.hw);
    }

    fn pulse_nmi(&mut self) {
        self.cpu.set_nmi(true);
        self.cpu.set_nmi(false);
    }

    fn step_cycles(&mut self, cycles: u64) {
        let mut ran = 0u64;
        while ran < cycles {
            self.hw.tcsr = self.cpu.tcsr;
            self.hw.counter = self.cpu.counter;
            self.hw.ocr = self.cpu.ocr;
            self.hw.icr = self.cpu.icr;
            self.hw.tcsr_dirty = false;
            self.hw.counter_dirty = false;
            self.hw.ocr_dirty = false;
            ran += u64::from(self.cpu.step(&mut self.hw));
            if self.hw.tcsr_dirty {
                self.cpu.tcsr = self.hw.tcsr;
            }
            if self.hw.counter_dirty {
                self.cpu.counter = self.hw.counter;
            }
            if self.hw.ocr_dirty {
                self.cpu.ocr = self.hw.ocr;
            }
        }
    }

    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        io.bytes(&mut self.hw.ram);
        io.bytes(&mut self.hw.ddr);
        io.bytes(&mut self.hw.port_out);
        self.hw.rp5cr.state(io);
        self.hw.p6csr.state(io);
        self.hw.tcsr.state(io);
        self.hw.counter.state(io);
        self.hw.counter_latch.state(io);
        self.hw.ocr.state(io);
        self.hw.icr.state(io);
        self.hw.tcsr_read_flags.state(io);
        io.bytes(&mut self.hw.io_regs);
        self.hw.mculatch.state(io);
        io.bytes(&mut self.hw.inputs);
        self.hw.mcu_status.state(io);
    }
}

struct SpdodgebBoard {
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    adpcm_rom: Vec<u8>,
    work_ram: Vec<u8>,
    spriteram: Vec<u8>,
    videoram: Vec<u8>,
    audio_ram: Vec<u8>,
    palette: Vec<[u8; 4]>,
    main_bank: u8,
    lastscroll: u16,
    tile_palbank: u8,
    sprite_palbank: u8,
    flipscreen: bool,
    vblank: bool,
    main_nmi_pulse: bool,
    main_irq: bool,
    soundlatch: SoundLatch,
    mcu: SpdodgebMcu,
    opl: Opl,
    msm: [Msm5205; 2],
    adpcm_pos: [u32; 2],
    adpcm_end: [u32; 2],
    adpcm_idle: [u8; 2],
    adpcm_data: [i16; 2],
    in0_base: u8,
    dsw: u8,
}

impl SpdodgebBoard {
    fn new(
        main_rom: Vec<u8>,
        audio_rom: Vec<u8>,
        adpcm_rom: Vec<u8>,
        mcu_rom: &[u8],
        proms: &[u8],
    ) -> Self {
        let mut palette = vec![[0, 0, 0, 0xFF]; 1024];
        for (i, slot) in palette.iter_mut().enumerate() {
            let rg = proms.get(i).copied().unwrap_or(0);
            let b = proms.get(i + 1024).copied().unwrap_or(0);
            *slot =
                [weighted_4bit(rg & 0x0F), weighted_4bit(rg >> 4), weighted_4bit(b & 0x0F), 0xFF];
        }
        let mut msm0 = Msm5205::new();
        msm0.set_bit_width(BitWidth::Bit4);
        msm0.set_s1_s2(true, false); // S48_4B (~8 kHz @ 384 kHz)
        let mut msm1 = Msm5205::new();
        msm1.set_bit_width(BitWidth::Bit4);
        msm1.set_s1_s2(true, false);

        Self {
            main_rom,
            audio_rom,
            adpcm_rom,
            work_ram: vec![0; 0x1000],
            spriteram: vec![0; 0x0100],
            videoram: vec![0; 0x1000],
            audio_ram: vec![0; 0x1000],
            palette,
            main_bank: 0,
            lastscroll: 0,
            tile_palbank: 0,
            sprite_palbank: 0,
            flipscreen: false,
            vblank: false,
            main_nmi_pulse: false,
            main_irq: false,
            soundlatch: SoundLatch::default(),
            mcu: SpdodgebMcu::new(mcu_rom),
            opl: Opl::ym3812(),
            msm: [msm0, msm1],
            adpcm_pos: [0; 2],
            adpcm_end: [0; 2],
            adpcm_idle: [1; 2],
            adpcm_data: [-1; 2],
            in0_base: 0xFC,
            dsw: 0xFF,
        }
    }

    fn reset(&mut self) {
        self.work_ram.fill(0);
        self.spriteram.fill(0);
        self.videoram.fill(0);
        self.audio_ram.fill(0);
        self.main_bank = 0;
        self.lastscroll = 0;
        self.tile_palbank = 0;
        self.sprite_palbank = 0;
        self.flipscreen = false;
        self.vblank = false;
        self.main_nmi_pulse = false;
        self.main_irq = false;
        self.soundlatch.reset();
        self.mcu.reset();
        self.opl.reset();
        for chip in 0..2 {
            self.msm[chip].reset();
            self.msm[chip].set_s1_s2(true, false);
            self.msm[chip].set_reset(true);
            self.adpcm_pos[chip] = 0;
            self.adpcm_end[chip] = 0;
            self.adpcm_idle[chip] = 1;
            self.adpcm_data[chip] = -1;
        }
    }

    fn update_inputs(&mut self, input: &FrameInput, config: &DriverConfig) {
        let diff_bits = match config.difficulty {
            Difficulty::Easiest | Difficulty::Easy => 0x80,
            Difficulty::Default | Difficulty::Normal => 0xC0,
            Difficulty::Hard => 0x40,
            Difficulty::Hardest => 0x00,
        };
        let mut in0 = diff_bits | 0x3C;
        if input.pads[0].has(ArcadePad::COIN) {
            in0 &= !0x08;
        }
        if input.pads[1].has(ArcadePad::COIN) {
            in0 &= !0x10;
        }
        if input.service_active || input.pads[0].has(ArcadePad::SERVICE) {
            in0 &= !0x20;
        }
        self.in0_base = in0;
        self.dsw = 0xFF;

        let (u1, d1, l1, r1) = player_dirs(input, 0);
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let mut mp1 = 0xFFu8;
        if r1 {
            mp1 &= !0x01;
        }
        if l1 {
            mp1 &= !0x02;
        }
        if u1 {
            mp1 &= !0x04;
        }
        if d1 {
            mp1 &= !0x08;
        }
        if p1.has(ArcadePad::BTN1) {
            mp1 &= !0x10;
        }
        if p1.has(ArcadePad::BTN2) {
            mp1 &= !0x20;
        }
        if p1.has(ArcadePad::START) {
            mp1 &= !0x40;
        }
        if p2.has(ArcadePad::START) {
            mp1 &= !0x80;
        }
        self.mcu.hw.p1_in = mp1;

        let (u2, d2, l2, r2) = player_dirs(input, 1);
        let mut mp2 = 0xFFu8;
        if r2 {
            mp2 &= !0x01;
        }
        if l2 {
            mp2 &= !0x02;
        }
        if u2 {
            mp2 &= !0x04;
        }
        if d2 {
            mp2 &= !0x08;
        }
        if p2.has(ArcadePad::BTN1) {
            mp2 &= !0x10;
        }
        if p2.has(ArcadePad::BTN2) {
            mp2 &= !0x20;
        }
        self.mcu.hw.p2_in = mp2;
        self.mcu.hw.in1_in = 0x3F;
    }

    fn tick_adpcm_vck(&mut self, chip: usize) {
        if self.adpcm_idle[chip] != 0 {
            return;
        }
        if self.adpcm_pos[chip] >= self.adpcm_end[chip] || self.adpcm_pos[chip] >= 0x10000 {
            self.adpcm_idle[chip] = 1;
            self.msm[chip].set_reset(true);
        } else if self.adpcm_data[chip] != -1 {
            self.msm[chip].write_data((self.adpcm_data[chip] & 0x0F) as u8);
            self.adpcm_data[chip] = -1;
        } else {
            let off = chip * 0x10000 + self.adpcm_pos[chip] as usize;
            let byte = self.adpcm_rom.get(off).copied().unwrap_or(0);
            self.adpcm_pos[chip] = self.adpcm_pos[chip].wrapping_add(1);
            self.adpcm_data[chip] = i16::from(byte);
            self.msm[chip].write_data(byte >> 4);
        }
        let _ = self.msm[chip].step_vck();
    }
}

struct SpdodgebMainBus<'a>(&'a mut SpdodgebBoard);

impl M6502Bus for SpdodgebMainBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        let b = &mut *self.0;
        if addr == 0xFFFF && b.main_irq {
            b.main_irq = false;
        }
        match addr {
            0x0000..=0x0FFF => b.work_ram[usize::from(addr)],
            0x1000..=0x10FF => b.spriteram[usize::from(addr - 0x1000)],
            0x2000..=0x2FFF => b.videoram[usize::from(addr - 0x2000)],
            0x3000 => {
                let mut v = b.in0_base & !0x03;
                if b.vblank {
                    v |= 0x01;
                }
                if (b.mcu.hw.mcu_status & 0x80) != 0 {
                    v |= 0x02;
                }
                v
            }
            0x3001 => b.dsw,
            0x3801..=0x3805 => b.mcu.hw.inputs[usize::from(addr - 0x3801)],
            0x4000..=0x7FFF => {
                let off = usize::from(b.main_bank & 1) * 0x4000 + usize::from(addr - 0x4000);
                b.main_rom[off]
            }
            0x8000..=0xFFFF => b.main_rom[usize::from(addr)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        let b = &mut *self.0;
        match addr {
            0x0000..=0x0FFF => b.work_ram[usize::from(addr)] = val,
            0x1000..=0x10FF => b.spriteram[usize::from(addr - 0x1000)] = val,
            0x2000..=0x2FFF => b.videoram[usize::from(addr - 0x2000)] = val,
            0x3002 => b.soundlatch.write(val),
            0x3004 => b.lastscroll = (b.lastscroll & 0x0100) | u16::from(val),
            0x3005 => {
                b.mcu.pulse_nmi();
                b.mcu.step_cycles(64);
            }
            0x3006 => {
                b.flipscreen = (val & 0x01) != 0;
                b.main_bank = ((val ^ 0x02) >> 1) & 1;
                b.lastscroll = (b.lastscroll & 0x00FF) | (u16::from(val & 0x04) << 6);
                b.tile_palbank = (val & 0x30) >> 4;
                b.sprite_palbank = (val & 0xC0) >> 6;
            }
            0x3800 => {
                b.mcu.hw.mculatch.write(val);
                b.mcu.step_cycles(64);
            }
            _ => {}
        }
    }

    fn nmi(&mut self) -> bool {
        if self.0.main_nmi_pulse {
            self.0.main_nmi_pulse = false;
            true
        } else {
            false
        }
    }

    fn irq(&mut self) -> bool {
        self.0.main_irq
    }
}

struct SpdodgebAudioBus<'a>(&'a mut SpdodgebBoard);

impl M6809Bus for SpdodgebAudioBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        let b = &mut *self.0;
        match addr {
            0x0000..=0x0FFF => b.audio_ram[usize::from(addr)],
            0x1000 => b.soundlatch.read(),
            0x2800..=0x2801 => b.opl.read_port((addr & 1) as u8),
            0x8000..=0xFFFF => b.audio_rom[usize::from(addr - 0x8000)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        let b = &mut *self.0;
        match addr {
            0x0000..=0x0FFF => b.audio_ram[usize::from(addr)] = val,
            0x2800..=0x2801 => b.opl.write_port((addr & 1) as u8, val),
            0x3800..=0x3807 => {
                let offset = usize::from(addr - 0x3800);
                let chip = offset & 1;
                match offset / 2 {
                    3 => {
                        b.adpcm_idle[chip] = 1;
                        b.msm[chip].set_reset(true);
                    }
                    2 => {
                        b.adpcm_pos[chip] = u32::from(val & 0x7F) * 0x200;
                    }
                    1 => {
                        b.adpcm_end[chip] = u32::from(val & 0x7F) * 0x200;
                    }
                    0 => {
                        b.adpcm_idle[chip] = 0;
                        b.msm[chip].set_reset(false);
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
}

struct SpdodgebDriver {
    desc: &'static RomSetDesc,
    config: DriverConfig,
    main_cpu: M6502Cpu,
    audio_cpu: M6809Cpu,
    board: SpdodgebBoard,
    bg_gfx: Vec<u8>,
    bg_count: usize,
    spr_gfx: Vec<u8>,
    spr_count: usize,
    fb: Framebuffer,
    mixer: AudioMixer,
    ym_buf: Vec<i16>,
    msm_buf: Vec<i16>,
    opl_clk_rem: u32,
    msm_vck_acc: u64,
    audio_frac: u64,
}

impl SpdodgebDriver {
    fn render_bg_scanline(&mut self, scanline: usize) {
        if scanline >= 240 || self.bg_count == 0 {
            return;
        }
        let flip = self.board.flipscreen;
        let scrollx = i32::from(self.board.lastscroll) + 5;
        let map_y =
            if flip { (239 - scanline as i32) & 0xFF } else { scanline as i32 & 0xFF } as usize;
        let row = map_y >> 3;
        let py = map_y & 7;
        let pal_bank = usize::from(self.board.tile_palbank) * 8;

        for fb_x in 0..256usize {
            let map_x = if flip {
                (255 - fb_x as i32 - scrollx) & 0x1FF
            } else {
                (fb_x as i32 + scrollx) & 0x1FF
            } as usize;
            let col = map_x >> 3;
            let px = map_x & 7;
            let idx = (col & 0x1F) + ((row & 0x1F) << 5) + ((col & 0x20) << 5);
            let code_lo = usize::from(self.board.videoram[idx]);
            let attr = self.board.videoram[idx + 0x800];
            let code = (code_lo + (usize::from(attr & 0x1F) << 8)) % self.bg_count;
            let color = usize::from((attr & 0xE0) >> 5) + pal_bank;
            let pen = self.bg_gfx[code * 64 + py * 8 + px];
            let cidx = color * 16 + usize::from(pen);
            put_px(&mut self.fb, fb_x, scanline, self.board.palette[cidx & 0x3FF]);
        }
    }

    fn render_sprites(&mut self) {
        if self.spr_count == 0 {
            return;
        }
        let flip = self.board.flipscreen;
        let sp_bank = usize::from(self.board.sprite_palbank) * 8;
        for i in (0..self.board.spriteram.len()).step_by(4) {
            let attr = self.board.spriteram[i + 1];
            let mut which =
                usize::from(self.board.spriteram[i + 2]) + (usize::from(attr & 0x07) << 8);
            let mut sx = i32::from(self.board.spriteram[i + 3]);
            let mut sy = 240i32 - i32::from(self.board.spriteram[i]);
            let double_y = (attr & 0x80) != 0;
            let color = usize::from((attr & 0x38) >> 3) + sp_bank;
            let mut flipx = (attr & 0x40) == 0;
            let mut flipy = false;
            let mut dy = -16i32;

            if flip {
                sx = 240 - sx;
                sy = 240 - sy;
                flipx = !flipx;
                flipy = !flipy;
                dy = -dy;
            }
            if sx < -8 {
                sx += 256;
            } else if sx > 248 {
                sx -= 256;
            }

            let cbase = 0x200 + color * 16;
            if double_y {
                if flip {
                    if sy > 240 {
                        sy -= 256;
                    }
                } else if sy < 0 {
                    sy += 256;
                }
                which &= !1;
                blit_tile(
                    &mut self.fb,
                    &self.spr_gfx,
                    self.spr_count,
                    16,
                    16,
                    which,
                    &self.board.palette,
                    cbase,
                    sx,
                    sy + dy,
                    flipx,
                    flipy,
                    Some(0),
                );
                blit_tile(
                    &mut self.fb,
                    &self.spr_gfx,
                    self.spr_count,
                    16,
                    16,
                    which + 1,
                    &self.board.palette,
                    cbase,
                    sx,
                    sy,
                    flipx,
                    flipy,
                    Some(0),
                );
            } else {
                if sy < -8 {
                    sy += 256;
                } else if sy > 248 {
                    sy -= 256;
                }
                blit_tile(
                    &mut self.fb,
                    &self.spr_gfx,
                    self.spr_count,
                    16,
                    16,
                    which,
                    &self.board.palette,
                    cbase,
                    sx,
                    sy,
                    flipx,
                    flipy,
                    Some(0),
                );
            }
        }
    }
}

impl ArcadeDriver for SpdodgebDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Technos Super Dodge Ball (M6502 2 MHz + MC6809 1.5 MHz + HD63701Y0 MCU + YM3812 + 2x MSM5205)"
            .to_owned()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.board.update_inputs(input, &self.config);
        self.ym_buf.clear();
        self.msm_buf.clear();
        let main_per_line = scale_cycles(128, self.config.cpu_speed_percent);
        let main_base = self.main_cpu.cycles();

        for scanline in 0..TOTAL_SCANLINES {
            self.board.vblank = scanline >= 240;
            if scanline == 256 {
                self.board.main_nmi_pulse = true;
            } else if (scanline % 8) == 0 {
                self.board.main_irq = true;
            }

            {
                let mut bus = SpdodgebMainBus(&mut self.board);
                step_6502(
                    &mut self.main_cpu,
                    &mut bus,
                    main_base + main_per_line * (scanline as u64 + 1),
                );
            }
            self.board.mcu.step_cycles(64);
            {
                self.audio_cpu.set_irq(self.board.soundlatch.pending);
                self.audio_cpu.set_firq(self.board.opl.irq());
                let mut bus = SpdodgebAudioBus(&mut self.board);
                step_6809(&mut self.audio_cpu, &mut bus, 96);
            }

            // YM3812 @ 3 MHz (192 clocks/line -> 41,666.67 Hz).
            self.opl_clk_rem += 192;
            while self.opl_clk_rem >= 72 {
                self.opl_clk_rem -= 72;
                if render_audio {
                    self.ym_buf.push(self.board.opl.step_sample());
                } else {
                    self.board.opl.step_timers_only(1);
                }
            }

            // Dual MSM5205 @ 384 kHz / 48 = 8,000 Hz VCK ticks over 15,625 Hz scanlines.
            self.msm_vck_acc += 8_000;
            while self.msm_vck_acc >= 15_625 {
                self.msm_vck_acc -= 15_625;
                self.board.tick_adpcm_vck(0);
                self.board.tick_adpcm_vck(1);
                if render_audio {
                    let s = (i32::from(self.board.msm[0].output())
                        + i32::from(self.board.msm[1].output()))
                        / 2;
                    self.msm_buf.push(s.clamp(-32768, 32767) as i16);
                }
            }

            if render_video {
                self.render_bg_scanline(scanline);
            }
        }

        if render_video {
            self.render_sprites();
        }

        let out_frames = next_audio_frames(&mut self.audio_frac);
        self.mixer.begin_frame(out_frames);
        if render_audio {
            self.mixer.mix_resampled_mono(&self.ym_buf, route(1.0, OPL));
            self.mixer.mix_resampled_mono(&self.msm_buf, route(0.50, MSM5205 * 2.0));
        }
        let _ = self.mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        self.board.reset();
        self.main_cpu = M6502Cpu::new(M6502Variant::Nmos);
        {
            let mut bus = SpdodgebMainBus(&mut self.board);
            self.main_cpu.step(&mut bus);
        }
        self.audio_cpu = M6809Cpu::new();
        {
            let mut bus = SpdodgebAudioBus(&mut self.board);
            self.audio_cpu.reset(&mut bus);
        }
        self.opl_clk_rem = 0;
        self.msm_vck_acc = 0;
        self.audio_frac = 0;
        self.mixer.reset();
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

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TSPD", 1, |io, _| {
            self.main_cpu.state(io);
            self.audio_cpu.state(io);
            io.bytes(&mut self.board.work_ram);
            io.bytes(&mut self.board.spriteram);
            io.bytes(&mut self.board.videoram);
            io.bytes(&mut self.board.audio_ram);
            self.board.main_bank.state(io);
            self.board.lastscroll.state(io);
            self.board.tile_palbank.state(io);
            self.board.sprite_palbank.state(io);
            self.board.flipscreen.state(io);
            self.board.vblank.state(io);
            self.board.main_nmi_pulse.state(io);
            self.board.main_irq.state(io);
            self.board.soundlatch.state(io);
            self.board.mcu.state(io);
            self.board.opl.state(io);
            self.board.msm[0].state(io);
            self.board.msm[1].state(io);
            self.board.adpcm_pos.state(io);
            self.board.adpcm_end.state(io);
            self.board.adpcm_idle.state(io);
            self.board.adpcm_data.state(io);
            self.opl_clk_rem.state(io);
            self.msm_vck_acc.state(io);
            self.audio_frac.state(io);
            self.mixer.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.board.work_ram)
    }
}

fn create_spdodgeb(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let main_rom = copy_padded(rom_set.require_region("maincpu")?, 0x10000, 0x00);
    let audio_rom = copy_padded(rom_set.require_region("audiocpu")?, 0x08000, 0x00);
    let adpcm_rom = copy_padded(rom_set.require_region("adpcm")?, 0x20000, 0x00);
    let mcu_rom = rom_set.require_region("mcu")?;
    let proms = rom_set.require_region("proms")?;

    let text_rom = rom_set.require_region("text")?;
    let bg_layout = GfxLayout {
        width: 8,
        height: 8,
        plane_offsets: &[0, 2, 4, 6],
        x_offsets: &XAIN_CHAR_X,
        y_offsets: &XAIN_CHAR_Y,
        char_increment: 32 * 8,
    };
    let bg_count = text_rom.len() / 32;
    let bg_gfx = decode_gfx_count(text_rom, &bg_layout, bg_count);
    let (spr_gfx, spr_count) = decode_xain_16x16(rom_set.require_region("sprites")?);

    let mut drv = SpdodgebDriver {
        desc: rom_set.desc,
        config: *config,
        main_cpu: M6502Cpu::new(M6502Variant::Nmos),
        audio_cpu: M6809Cpu::new(),
        board: SpdodgebBoard::new(main_rom, audio_rom, adpcm_rom, mcu_rom, proms),
        bg_gfx,
        bg_count,
        spr_gfx,
        spr_count,
        fb: Framebuffer::new(256, 240),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        ym_buf: Vec::with_capacity(1024),
        msm_buf: Vec::with_capacity(256),
        opl_clk_rem: 0,
        msm_vck_acc: 0,
        audio_frac: 0,
    };
    drv.reset();
    Ok(Box::new(drv))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_counts_match_five_drivers_and_twenty_one_sets() {
        let drvs = drivers();
        let sets = rom_sets();
        assert_eq!(drvs.len(), 5);
        assert_eq!(sets.len(), 21);

        let parents = sets.iter().filter(|s| s.parent.is_none()).count();
        let clones = sets.iter().filter(|s| s.parent.is_some()).count();
        assert_eq!(parents, 6);
        assert_eq!(clones, 15);

        for set in &sets {
            assert!(
                drvs.iter().any(|d| d.driver_id == set.driver_id),
                "missing driver '{}' for set '{}'",
                set.driver_id,
                set.shortname
            );
        }
    }

    #[test]
    fn renegade_three_button_controls_map_cleanly() {
        let mut board =
            RenegadeBoard::new(vec![0; 0x10000], vec![0; 0x8000], vec![0; 0x18000], None);
        let mut input = FrameInput::default();
        input.pads[0] = ArcadePad(ArcadePad::BTN1 | ArcadePad::BTN2 | ArcadePad::BTN3);
        input.axes[0][0] = 20_000; // Right via analog stick
        board.update_inputs(&input, &DriverConfig::default());
        assert_eq!(board.in0 & 0x01, 0, "P1 Right active low");
        assert_eq!(board.in0 & 0x10, 0, "P1 BTN1 (Left Attack) active low");
        assert_eq!(board.in0 & 0x20, 0, "P1 BTN2 (Jump) active low");
        assert_eq!(board.read_dsw2() & 0x04, 0, "P1 BTN3 (Right Attack) active low");
    }

    #[test]
    fn vball_supports_4p_and_2p_input_modes() {
        let mut b4 = VballBoard::new(
            true,
            vec![0; 0x10000],
            vec![0; 0x8000],
            vec![0; 0x40000],
            vec![0; 0x1800],
        );
        let mut b2 = VballBoard::new(
            false,
            vec![0; 0x10000],
            vec![0; 0x8000],
            vec![0; 0x40000],
            vec![0; 0x1800],
        );
        let mut input = FrameInput::default();
        input.pads[2] = ArcadePad(ArcadePad::BTN1 | ArcadePad::START);
        input.pads[3] = ArcadePad(ArcadePad::BTN2 | ArcadePad::LEFT);
        b4.update_inputs(&input, &DriverConfig::default());
        b2.update_inputs(&input, &DriverConfig::default());

        assert_eq!(b4.in_p[2] & 0x90, 0, "4P set reads P3 BTN1 + START3");
        assert_eq!(b4.in_p[3] & 0x22, 0, "4P set reads P4 BTN2 + LEFT");
        assert_eq!(b2.in_p[2], 0xFF, "2P set keeps P3 unused");
        assert_eq!(b2.in_p[3], 0xFF, "2P set keeps P4 unused");
    }

    #[test]
    fn spdodgeb_hd63701y0_port5_drives_mcu_busy() {
        let mut rom = vec![0xFF; 0x4000];
        // Reset vector -> $C000
        rom[0x3FFE] = 0xC0;
        rom[0x3FFF] = 0x00;
        let mut mcu = SpdodgebMcu::new(&rom);
        // Set P5DDR ($0020) bits 6..7 output, write P5DR ($0015) = 0x80 -> busy bit 7 set.
        mcu.hw.write(0x0020, 0xC0);
        mcu.hw.write(0x0015, 0x80);
        assert_eq!(mcu.hw.mcu_status, 0x80);
        mcu.hw.write(0x0015, 0x00);
        assert_eq!(mcu.hw.mcu_status, 0x00);
    }
}
