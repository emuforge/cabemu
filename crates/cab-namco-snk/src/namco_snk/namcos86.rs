//! Namco System 86 (`namcos86`) arcade board driver.
//!
//! Hardware architecture:
//! - Main CPU (`cpu1`): Motorola MC6809E @ `1.536 MHz` (`49.152 MHz / 32`)
//! - Sub CPU (`cpu2`): Motorola MC6809E @ `1.536 MHz` (`49.152 MHz / 32`)
//! - Sound / I/O MCU (`mcu`): Hitachi HD63701V0 @ `6.144 MHz` (`1.536 MHz` E-clock)
//!   running the real `cus60-60a1.mcu` internal ROM + per-game `mcusub` external ROM
//! - Video: Dual Namco CUS42/CUS43 dual-tilemap generators (4 scrolling 64x32 3bpp
//!   layers), CUS39 + CUS35/CUS48 127-sprite generator, resistor-weighted color PROMs
//!   with tile/sprite lookup PROMs (`288x224 @ 60.6061 Hz`)
//! - Audio: Yamaha YM2151 (OPM) @ `3.579545 MHz` (right channel connected to mono),
//!   Namco CUS30 8-voice wavetable PSG @ `24 kHz` mono, and optional Namco 63701X
//!   2-channel 8-bit voice sample player @ `6 kHz` (expansion board on `genpeitd`,
//!   `rthunder*`, and `wndrmomo`)
//!
//! Hardware details derived from audited MAME `mame0289` (`BSD-3-Clause`):
//! - `src/mame/namco/namcos86.h` / `namcos86.cpp` / `namcos86_v.cpp`
//! - `src/mame/namco/namco_cus4xtmap.h` / `namco_cus4xtmap.cpp`
//! - `src/mame/namco/namcos1_sprite.h` / `namcos1_sprite.cpp`
//! - `src/devices/sound/n63701x.h` / `n63701x.cpp`
//! - `src/devices/sound/namco.cpp`

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{NAMCO_15XX, YM2151, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_m6800::{Bus as M6800Bus, Cpu as M6800Cpu, Variant as M6800Variant, cc as m6800_cc};
use forge_m6809::{Bus as M6809Bus, Cpu as M6809Cpu};
use forge_namco_wsg::NamcoWsg;
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;

use super::namco_sys_common::{
    ClipRect, NamcoSpriteChip, REFRESH_HZ, SCREEN_HEIGHT, SCREEN_PIXELS, SCREEN_WIDTH,
    compute_4bit_resistor_lut, decode_namco_sprites,
};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Namco System 86.
pub const DRIVER_ID: &str = "namcos86";

const TOTAL_SCANLINES: u32 = 264;
const VBLANK_START_LINE: u32 = 240;
const CYCLES_PER_LINE: u32 = 96; // 49.152 MHz / 32 / (49.152 MHz / 8 / 384) = 96 E-cycles
const QUANTUM_CYCLES: u32 = 4; // Tight interleaving for rthunder/wndrmomo dual-6809 semaphores
const YM_CLOCK_HZ: u64 = 3_579_545;
const CPU_E_CLOCK_HZ: u64 = 1_536_000;
const YM_DENOM: u64 = 64 * CPU_E_CLOCK_HZ;
const VIS_MIN_X: i32 = 67;
const VIS_MIN_Y: i32 = 16;
const X_EXTENT: i32 = 67 + 354 + 1; // 422
const Y_EXTENT: i32 = 16 + 239 + 1; // 256

/// Per-game CUS41 address decoder / board variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BoardVariant {
    HopMappy,
    Roishtar,
    GenpeiTd,
    RThunder,
    WndrMomo,
}

impl BoardVariant {
    fn from_shortname(name: &str) -> Self {
        match name {
            "roishtar" => Self::Roishtar,
            "genpeitd" => Self::GenpeiTd,
            "rthunder" | "rthundera" | "rthunder2" | "rthunder1" | "rthunder0" => Self::RThunder,
            "wndrmomo" => Self::WndrMomo,
            _ => Self::HopMappy,
        }
    }

    fn has_expansion_board(self) -> bool {
        matches!(self, Self::GenpeiTd | Self::RThunder | Self::WndrMomo)
    }
}

/// Dual scrolling tilemap generator (CUS42 + CUS43).
#[derive(Clone, Debug)]
struct Cus4xTilegen {
    vram: [u8; 0x2000],
    xscroll: [u16; 2],
    yscroll: [u8; 2],
}

impl Default for Cus4xTilegen {
    fn default() -> Self {
        Self::new()
    }
}

impl Cus4xTilegen {
    const fn new() -> Self {
        Self { vram: [0; 0x2000], xscroll: [0; 2], yscroll: [0; 2] }
    }

    fn reset(&mut self) {
        self.vram.fill(0);
        self.xscroll = [0; 2];
        self.yscroll = [0; 2];
    }

    #[inline]
    fn read(&self, offset: usize) -> u8 {
        self.vram[offset & 0x1FFF]
    }

    #[inline]
    fn write(&mut self, offset: usize, data: u8) {
        self.vram[offset & 0x1FFF] = data;
    }

    #[inline]
    fn write_scroll(&mut self, layer: usize, reg: usize, data: u8) {
        match reg {
            0 => self.xscroll[layer] = (self.xscroll[layer] & 0x00FF) | (u16::from(data) << 8),
            1 => self.xscroll[layer] = (self.xscroll[layer] & 0xFF00) | u16::from(data),
            2 => self.yscroll[layer] = data,
            _ => {}
        }
    }
}

impl Stateful for Cus4xTilegen {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"C4XT", 1, |io, _| {
            self.vram.state(io);
            self.xscroll.state(io);
            self.yscroll.state(io);
        });
    }
}

/// One voice channel of the Namco 63701X 2-channel 8-bit voice sample player.
#[derive(Clone, Copy, Debug, Default)]
struct Voice63701x {
    select: u8,
    playing: bool,
    base_addr: usize,
    position: usize,
    volume: u8,
    silence_counter: u8,
}

impl Stateful for Voice63701x {
    fn state(&mut self, io: &mut StateIo) {
        self.select.state(io);
        self.playing.state(io);
        let mut base = self.base_addr as u32;
        let mut pos = self.position as u32;
        base.state(io);
        pos.state(io);
        if io.loading() {
            self.base_addr = base as usize;
            self.position = pos as usize;
        }
        self.volume.state(io);
        self.silence_counter.state(io);
    }
}

/// Namco 63701X 2-channel voice sample player (`6 MHz / 1000 = 6 kHz` native sample rate).
#[derive(Clone, Debug, Default)]
struct Namco63701x {
    voices: [Voice63701x; 2],
}

impl Namco63701x {
    const VOL_TABLE: [i32; 4] = [26, 84, 200, 258];

    fn reset(&mut self) {
        self.voices = [Voice63701x::default(); 2];
    }

    fn write(&mut self, offset: usize, data: u8, rom: &[u8]) {
        if rom.is_empty() {
            return;
        }
        let ch = (offset / 2) & 1;
        if (offset & 1) != 0 {
            self.voices[ch].select = data;
        } else if (self.voices[ch].select & 0x1F) != 0 {
            let v = &mut self.voices[ch];
            v.playing = true;
            v.base_addr = 0x10000 * usize::from((v.select & 0xE0) >> 5);
            let table_off = v.base_addr + 2 * usize::from((v.select & 0x1F) - 1);
            let hi = rom.get(table_off).copied().unwrap_or(0);
            let lo = rom.get(table_off + 1).copied().unwrap_or(0);
            v.position = (usize::from(hi) << 8) | usize::from(lo);
            v.volume = data >> 6;
            v.silence_counter = 0;
        }
    }

    fn step_sample(&mut self, rom: &[u8]) -> i16 {
        if rom.is_empty() {
            return 0;
        }
        let mut mix = 0i32;
        for v in &mut self.voices {
            if !v.playing {
                continue;
            }
            if v.silence_counter > 0 {
                v.silence_counter -= 1;
                continue;
            }
            let addr = v.base_addr + (v.position & 0xFFFF);
            v.position = v.position.wrapping_add(1);
            let data = rom.get(addr).copied().unwrap_or(0xFF);
            if data == 0xFF {
                v.playing = false;
            } else if data == 0x00 {
                let cnt_addr = v.base_addr + (v.position & 0xFFFF);
                v.position = v.position.wrapping_add(1);
                v.silence_counter = rom.get(cnt_addr).copied().unwrap_or(0);
            } else {
                let vol = Self::VOL_TABLE[usize::from(v.volume & 3)];
                mix += vol * (i32::from(data) - 0x80);
            }
        }
        mix.clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16
    }
}

impl Stateful for Namco63701x {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"N63X", 1, |io, _| {
            self.voices[0].state(io);
            self.voices[1].state(io);
        });
    }
}

/// Decodes a Namco System 86 3-bitplane tile ROM region (`tiles_0` or `tiles_1`) into
/// linear `8x8` pixel indices (`0..=7`), returning `(pixels, tile_count)`.
///
/// Mirrors `namcos86_state::init_namco86()` + `gfx_8x8x3_planar` from MAME `namcos86.cpp`.
fn decode_s86_tiles(raw: &[u8]) -> (Vec<u8>, usize) {
    let size = (raw.len() * 2) / 3;
    let plane_bytes = size / 2;
    let tile_count = plane_bytes / 8;
    if tile_count == 0 || plane_bytes * 3 > raw.len() {
        return (Vec::new(), 0);
    }

    let mut p0 = vec![0u8; plane_bytes];
    let mut p1 = vec![0u8; plane_bytes];
    let mut p2 = vec![0u8; plane_bytes];

    for i in 0..plane_bytes {
        let data1 = raw[i * 2];
        let data2 = raw[i * 2 + 1];
        p0[i] = (data1 << 4) | (data2 & 0x0F);
        p1[i] = (data1 & 0xF0) | (data2 >> 4);
        p2[i] = raw[size + i] ^ 0xFF;
    }

    // gfx_8x8x3_planar: MSB plane is RGN_FRAC(2,3)=p2, mid is p1, LSB is p0.
    let mut out = vec![0u8; tile_count * 64];
    for t in 0..tile_count {
        for y in 0..8usize {
            let b0 = p0[t * 8 + y];
            let b1 = p1[t * 8 + y];
            let b2 = p2[t * 8 + y];
            let row = t * 64 + y * 8;
            for x in 0..8usize {
                let shift = 7 - x;
                let pen =
                    (((b2 >> shift) & 1) << 2) | (((b1 >> shift) & 1) << 1) | ((b0 >> shift) & 1);
                out[row + x] = pen;
            }
        }
    }
    (out, tile_count)
}

/// Builds the 4096-entry RGBA8888 palette LUT from the System 86 PROM region (`0x1420` bytes).
fn build_s86_palette(proms: &[u8]) -> ([u32; 4096], [u8; 32]) {
    let lut = compute_4bit_resistor_lut(2200.0, 1000.0, 470.0, 220.0);
    let mut indirect = [0xFF00_0000u32; 512];
    for (i, slot) in indirect.iter_mut().enumerate() {
        let rg = proms.get(i).copied().unwrap_or(0);
        let bl = proms.get(i | 0x200).copied().unwrap_or(0);
        let r = u32::from(lut[usize::from(rg & 0x0F)]);
        let g = u32::from(lut[usize::from((rg >> 4) & 0x0F)]);
        let b = u32::from(lut[usize::from(bl & 0x0F)]);
        *slot = r | (g << 8) | (b << 16) | 0xFF00_0000;
    }

    let mut pens = [0xFF00_0000u32; 4096];
    for (i, slot) in pens[..2048].iter_mut().enumerate() {
        let idx = usize::from(proms.get(0x400 + i).copied().unwrap_or(0));
        *slot = indirect[idx];
    }
    for (i, slot) in pens[2048..].iter_mut().enumerate() {
        let idx = 256 + usize::from(proms.get(0xC00 + i).copied().unwrap_or(0));
        *slot = indirect[idx];
    }

    let mut tile_addr_prom = [0u8; 32];
    if proms.len() >= 0x1420 {
        tile_addr_prom.copy_from_slice(&proms[0x1400..0x1420]);
    }
    (pens, tile_addr_prom)
}

/// Default DIP switch `(DSWA, DSWB)` values per System 86 set.
fn default_dips(shortname: &str) -> (u8, u8) {
    match shortname {
        "roishtar" => (0xFF, 0xBF),
        "genpeitd" => (0xFF, 0xFC),
        "rthunder" => (0xFF, 0xDF),
        "rthundera" | "rthunder2" | "rthunder1" | "rthunder0" => (0xFF, 0xF8),
        "wndrmomo" => (0xFF, 0xFB),
        _ => (0xFF, 0xFF),
    }
}

/// Shared mutable board state accessed by CPU1, CPU2, and the HD63701 MCU.
struct S86Board {
    variant: BoardVariant,
    shortname: &'static str,

    // ROMs
    cpu1_rom: Vec<u8>,
    cpu2_rom: Vec<u8>,
    mcu_rom: Vec<u8>,
    mcusub_rom: Vec<u8>,
    bankeddata: Vec<u8>,
    voice_rom: Vec<u8>,

    // Shared & local RAM
    sharedram: [u8; 0x1800],
    mcu_ram: [u8; 0x0C00],         // 0x1400..=0x1FFF
    cus30_shared_ram: [u8; 0x2C0], // CUS30 0x140..=0x3FF

    // Video chips
    tilegen: [Cus4xTilegen; 2],
    spritegen: NamcoSpriteChip,
    tilebank: u8,
    backcolor: u8,

    // Sound chips
    ym2151: Ym2151,
    cus30: NamcoWsg,
    voice_63701x: Namco63701x,

    // Banking & control
    main_bank: u8,
    sub_bank: u8,
    wdog: u8,
    cpu1_irq_ack: bool,
    cpu2_irq_ack: bool,

    // Inputs & DIPs
    in0: u8,
    in1: u8,
    in2: u8,
    dswa: u8,
    dswb: u8,
}

impl S86Board {
    #[inline]
    fn cus30_read(&self, offset: usize) -> u8 {
        let off = offset & 0x3FF;
        if off < 0x140 {
            self.cus30.read_cus30(off as u16)
        } else {
            self.cus30_shared_ram[off - 0x140]
        }
    }

    #[inline]
    fn cus30_write(&mut self, offset: usize, data: u8) {
        let off = offset & 0x3FF;
        if off < 0x140 {
            self.cus30.write_cus30(off as u16, data);
        } else {
            self.cus30_shared_ram[off - 0x140] = data;
        }
    }

    #[inline]
    fn dsw0_r(&self) -> u8 {
        let a = self.dswa;
        let b = self.dswb;
        let rhi = ((a & 0x01) << 4) | ((a & 0x04) << 3) | ((a & 0x10) << 2) | ((a & 0x40) << 1);
        let rlo = (b & 0x01) | ((b & 0x04) >> 1) | ((b & 0x10) >> 2) | ((b & 0x40) >> 3);
        rhi | rlo
    }

    #[inline]
    fn dsw1_r(&self) -> u8 {
        let a = self.dswa;
        let b = self.dswb;
        let rhi = ((a & 0x02) << 3) | ((a & 0x08) << 2) | ((a & 0x20) << 1) | (a & 0x80);
        let rlo = ((b & 0x02) >> 1) | ((b & 0x08) >> 2) | ((b & 0x20) >> 3) | ((b & 0x80) >> 4);
        rhi | rlo
    }

    fn cus115_w(&mut self, offset: usize, data: u8) {
        if self.bankeddata.is_empty() {
            return;
        }
        match (offset & 0x1E00) >> 9 {
            reg @ 0..=3 => self.voice_63701x.write(reg, data, &self.voice_rom),
            4 => self.main_bank = data & 0x1F,
            _ => {}
        }
    }

    fn update_inputs(&mut self, input: &FrameInput, config: &DriverConfig) {
        let (mut dswa, dswb) = default_dips(self.shortname);
        if input.service_active || input.pads[0].has(ArcadePad::TEST) {
            dswa &= !0x80;
        }
        if config.dip_a != 0 {
            dswa = config.dip_a;
        }
        let dswb = if config.dip_b != 0 { config.dip_b } else { dswb };
        self.dswa = dswa;
        self.dswb = dswb;

        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let a1 = input.axes[0];
        let a2 = input.axes[1];
        let t1 = input.triggers[0];
        let t2 = input.triggers[1];
        const DEAD: i16 = 8_000;

        let p1_up = p1.has(ArcadePad::UP) || a1[1] > DEAD;
        let p1_down = p1.has(ArcadePad::DOWN) || a1[1] < -DEAD;
        let p1_left = p1.has(ArcadePad::LEFT) || a1[0] < -DEAD;
        let p1_right = p1.has(ArcadePad::RIGHT) || a1[0] > DEAD;

        let (p2_up, p2_down, p2_left, p2_right, p1_b1, p1_b2, p2_b1, p2_b2) =
            if self.variant == BoardVariant::Roishtar {
                // Twin-stick: right stick + face-button diamond + P2 D-pad.
                let ru = a1[3] > DEAD || p1.has(ArcadePad::BTN4) || p2.has(ArcadePad::UP);
                let rd = a1[3] < -DEAD || p1.has(ArcadePad::BTN1) || p2.has(ArcadePad::DOWN);
                let rl = a1[2] < -DEAD || p1.has(ArcadePad::BTN3) || p2.has(ArcadePad::LEFT);
                let rr = a1[2] > DEAD || p1.has(ArcadePad::BTN2) || p2.has(ArcadePad::RIGHT);
                let b1 = p1.has(ArcadePad::BTN1) || p1.has(ArcadePad::BTN6) || t1[1] > 128;
                let b2 = p1.has(ArcadePad::BTN2) || p1.has(ArcadePad::BTN5) || t1[0] > 128;
                (ru, rd, rl, rr, b1, b2, false, false)
            } else {
                let u2 = p2.has(ArcadePad::UP) || a2[1] > DEAD;
                let d2 = p2.has(ArcadePad::DOWN) || a2[1] < -DEAD;
                let l2 = p2.has(ArcadePad::LEFT) || a2[0] < -DEAD;
                let r2 = p2.has(ArcadePad::RIGHT) || a2[0] > DEAD;
                let b1 = p1.has(ArcadePad::BTN1) || t1[1] > 128;
                let b2 = p1.has(ArcadePad::BTN2) || t1[0] > 128;
                let p2b1 = p2.has(ArcadePad::BTN1) || t2[1] > 128;
                let p2b2 = p2.has(ArcadePad::BTN2) || t2[0] > 128;
                (u2, d2, l2, r2, b1, b2, p2b1, p2b2)
            };

        let mut in0 = 0xFFu8;
        if p2.has(ArcadePad::BTN3) {
            in0 &= !0x01;
        }
        if p1_b2 {
            in0 &= !0x02;
        }
        if p1_down {
            in0 &= !0x04;
        }
        if p2_down {
            in0 &= !0x08;
        }
        if p2_right {
            in0 &= !0x10;
        }
        if p1.has(ArcadePad::COIN) {
            in0 &= !0x20;
        }
        if p1.has(ArcadePad::START) {
            in0 &= !0x40;
        }
        if input.service_active {
            in0 &= !0x80;
        }

        let mut in1 = 0xFFu8;
        if p1.has(ArcadePad::BTN3) {
            in1 &= !0x01;
        }
        if p2_b2 {
            in1 &= !0x02;
        }
        if p1_up {
            in1 &= !0x04;
        }
        if p2_up {
            in1 &= !0x08;
        }
        if p1.has(ArcadePad::SERVICE) {
            in1 &= !0x10;
        }
        if p2.has(ArcadePad::COIN) {
            in1 &= !0x20;
        }
        if p2.has(ArcadePad::START) {
            in1 &= !0x40;
        }

        let mut in2 = 0xFFu8;
        if p1_b1 {
            in2 &= !0x08;
        }
        if p1_left {
            in2 &= !0x10;
        }
        if p1_right {
            in2 &= !0x20;
        }
        if p2_b1 {
            in2 &= !0x40;
        }
        if p2_left {
            in2 &= !0x80;
        }

        self.in0 = in0;
        self.in1 = in1;
        self.in2 = in2;
    }
}

struct Cpu1Bus<'a>(&'a mut S86Board);

impl M6809Bus for Cpu1Bus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        let a = usize::from(addr);
        match addr {
            0x0000..=0x1FFF => self.0.tilegen[0].read(a),
            0x2000..=0x3FFF => self.0.tilegen[1].read(a - 0x2000),
            0x4000..=0x43FF => self.0.cus30_read(a - 0x4000),
            0x4400..=0x57FF => self.0.sharedram[a - 0x4000],
            0x5800..=0x5FFF => self.0.spritegen.read(a - 0x5800),
            0x6000..=0x7FFF => {
                if !self.0.bankeddata.is_empty() {
                    let base = usize::from(self.0.main_bank & 0x1F) * 0x2000;
                    self.0.bankeddata.get(base + (a - 0x6000)).copied().unwrap_or(0xFF)
                } else {
                    let base = usize::from(self.0.main_bank & 0x03) * 0x2000;
                    self.0.cpu1_rom.get(base + (a - 0x6000)).copied().unwrap_or(0xFF)
                }
            }
            0x8000..=0xFFFF => self.0.cpu1_rom.get(a).copied().unwrap_or(0xFF),
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        let a = usize::from(addr);
        match addr {
            0x0000..=0x1FFF => self.0.tilegen[0].write(a, val),
            0x2000..=0x3FFF => self.0.tilegen[1].write(a - 0x2000, val),
            0x4000..=0x43FF => self.0.cus30_write(a - 0x4000, val),
            0x4400..=0x57FF => self.0.sharedram[a - 0x4000] = val,
            0x5800..=0x5FFF => self.0.spritegen.write(a - 0x5800, val),
            0x6000..=0x7FFF => self.0.cus115_w(a - 0x6000, val),
            0x8000 => {
                self.0.wdog |= 1;
                if self.0.wdog == 3 {
                    self.0.wdog = 0;
                }
            }
            0x8400 => self.0.cpu1_irq_ack = true,
            0x8800..=0x8FFF => self.0.tilebank = (((addr - 0x8800) >> 10) & 1) as u8,
            0x9000..=0x9002 => self.0.tilegen[0].write_scroll(0, a - 0x9000, val),
            0x9003 => {
                if self.0.bankeddata.is_empty() {
                    self.0.main_bank = val & 0x03;
                }
            }
            0x9004..=0x9006 => self.0.tilegen[0].write_scroll(1, a - 0x9004, val),
            0x9400..=0x9402 => self.0.tilegen[1].write_scroll(0, a - 0x9400, val),
            0x9404..=0x9406 => self.0.tilegen[1].write_scroll(1, a - 0x9404, val),
            0xA000 => self.0.backcolor = val,
            _ => {}
        }
    }
}

struct Cpu2Bus<'a>(&'a mut S86Board);

impl M6809Bus for Cpu2Bus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        let a = usize::from(addr);
        if addr >= 0x8000 {
            return self.0.cpu2_rom.get(a).copied().unwrap_or(0xFF);
        }
        match self.0.variant {
            BoardVariant::HopMappy => 0xFF,
            BoardVariant::Roishtar => match addr {
                0x0000..=0x17FF => self.0.sharedram[a],
                0x1800..=0x1FFF => self.0.spritegen.read(a - 0x1800),
                0x4000..=0x5FFF => self.0.tilegen[1].read(a - 0x4000),
                0x6000..=0x7FFF => self.0.tilegen[0].read(a - 0x6000),
                _ => 0xFF,
            },
            BoardVariant::GenpeiTd => match addr {
                0x0000..=0x1FFF => self.0.tilegen[0].read(a),
                0x2000..=0x3FFF => self.0.tilegen[1].read(a - 0x2000),
                0x4000..=0x57FF => self.0.sharedram[a - 0x4000],
                0x5800..=0x5FFF => self.0.spritegen.read(a - 0x5800),
                _ => 0xFF,
            },
            BoardVariant::RThunder => match addr {
                0x0000..=0x17FF => self.0.sharedram[a],
                0x1800..=0x1FFF => self.0.spritegen.read(a - 0x1800),
                0x2000..=0x3FFF => self.0.tilegen[0].read(a - 0x2000),
                0x4000..=0x5FFF => self.0.tilegen[1].read(a - 0x4000),
                0x6000..=0x7FFF => {
                    let base = usize::from(self.0.sub_bank & 0x03) * 0x2000;
                    self.0.cpu2_rom.get(base + (a - 0x6000)).copied().unwrap_or(0xFF)
                }
                _ => 0xFF,
            },
            BoardVariant::WndrMomo => match addr {
                0x2000..=0x37FF => self.0.sharedram[a - 0x2000],
                0x3800..=0x3FFF => self.0.spritegen.read(a - 0x3800),
                0x4000..=0x5FFF => self.0.tilegen[0].read(a - 0x4000),
                0x6000..=0x7FFF => self.0.tilegen[1].read(a - 0x6000),
                _ => 0xFF,
            },
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        let a = usize::from(addr);
        match self.0.variant {
            BoardVariant::HopMappy => match addr {
                0x9000 => {
                    self.0.wdog |= 2;
                    if self.0.wdog == 3 {
                        self.0.wdog = 0;
                    }
                }
                0x9400 => self.0.cpu2_irq_ack = true,
                _ => {}
            },
            BoardVariant::Roishtar => match addr {
                0x0000..=0x17FF => self.0.sharedram[a] = val,
                0x1800..=0x1FFF => self.0.spritegen.write(a - 0x1800, val),
                0x4000..=0x5FFF => self.0.tilegen[1].write(a - 0x4000, val),
                0x6000..=0x7FFF => self.0.tilegen[0].write(a - 0x6000, val),
                0xA000 => {
                    self.0.wdog |= 2;
                    if self.0.wdog == 3 {
                        self.0.wdog = 0;
                    }
                }
                0xB000 => self.0.cpu2_irq_ack = true,
                _ => {}
            },
            BoardVariant::GenpeiTd => match addr {
                0x0000..=0x1FFF => self.0.tilegen[0].write(a, val),
                0x2000..=0x3FFF => self.0.tilegen[1].write(a - 0x2000, val),
                0x4000..=0x57FF => self.0.sharedram[a - 0x4000] = val,
                0x5800..=0x5FFF => self.0.spritegen.write(a - 0x5800, val),
                0x8800 => self.0.cpu2_irq_ack = true,
                0xB000 => {
                    self.0.wdog |= 2;
                    if self.0.wdog == 3 {
                        self.0.wdog = 0;
                    }
                }
                _ => {}
            },
            BoardVariant::RThunder => match addr {
                0x0000..=0x17FF => self.0.sharedram[a] = val,
                0x1800..=0x1FFF => self.0.spritegen.write(a - 0x1800, val),
                0x2000..=0x3FFF => self.0.tilegen[0].write(a - 0x2000, val),
                0x4000..=0x5FFF => self.0.tilegen[1].write(a - 0x4000, val),
                0x8000 => {
                    self.0.wdog |= 2;
                    if self.0.wdog == 3 {
                        self.0.wdog = 0;
                    }
                }
                0x8800 => self.0.cpu2_irq_ack = true,
                0xD803 => self.0.sub_bank = val & 0x03,
                _ => {}
            },
            BoardVariant::WndrMomo => match addr {
                0x2000..=0x37FF => self.0.sharedram[a - 0x2000] = val,
                0x3800..=0x3FFF => self.0.spritegen.write(a - 0x3800, val),
                0x4000..=0x5FFF => self.0.tilegen[0].write(a - 0x4000, val),
                0x6000..=0x7FFF => self.0.tilegen[1].write(a - 0x6000, val),
                0xC000 => {
                    self.0.wdog |= 2;
                    if self.0.wdog == 3 {
                        self.0.wdog = 0;
                    }
                }
                0xC800 => self.0.cpu2_irq_ack = true,
                _ => {}
            },
        }
    }
}

struct McuBus<'a>(&'a mut S86Board);

impl McuBus<'_> {
    #[inline]
    fn io_base(&self) -> u16 {
        match self.0.variant {
            BoardVariant::HopMappy | BoardVariant::RThunder => 0x2000,
            BoardVariant::Roishtar => 0x6000,
            BoardVariant::GenpeiTd => 0x2800,
            BoardVariant::WndrMomo => 0x3800,
        }
    }
}

impl M6800Bus for McuBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        let a = usize::from(addr);
        match addr {
            0x1000..=0x13FF => self.0.cus30_read(a - 0x1000),
            0x1400..=0x1FFF => self.0.mcu_ram[a - 0x1400],
            0xF000..=0xFFFF => self.0.mcu_rom.get(a - 0xF000).copied().unwrap_or(0xFF),
            _ => {
                let io = self.io_base();
                if addr == io || addr == io + 1 {
                    return self.0.ym2151.read_port((addr - io) as u8);
                }
                if addr == io + 0x20 {
                    return self.0.in0;
                }
                if addr == io + 0x21 {
                    return self.0.in1;
                }
                if addr == io + 0x30 {
                    return self.0.dsw0_r();
                }
                if addr == io + 0x31 {
                    return self.0.dsw1_r();
                }
                match self.0.variant {
                    BoardVariant::HopMappy => {
                        if (0x8000..=0xBFFF).contains(&addr) {
                            self.0.mcusub_rom.get(a - 0x8000).copied().unwrap_or(0xFF)
                        } else {
                            0xFF
                        }
                    }
                    BoardVariant::Roishtar => {
                        if (0x2000..=0x3FFF).contains(&addr) {
                            self.0.mcusub_rom.get(a).copied().unwrap_or(0xFF)
                        } else if (0x8000..=0xBFFF).contains(&addr) {
                            self.0.mcusub_rom.get(0x4000 + (a - 0x8000)).copied().unwrap_or(0xFF)
                        } else {
                            0xFF
                        }
                    }
                    BoardVariant::GenpeiTd | BoardVariant::RThunder | BoardVariant::WndrMomo => {
                        if (0x4000..=0xBFFF).contains(&addr) {
                            self.0.mcusub_rom.get(a - 0x4000).copied().unwrap_or(0xFF)
                        } else {
                            0xFF
                        }
                    }
                }
            }
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        let a = usize::from(addr);
        match addr {
            0x1000..=0x13FF => self.0.cus30_write(a - 0x1000, val),
            0x1400..=0x1FFF => self.0.mcu_ram[a - 0x1400] = val,
            _ => {
                let io = self.io_base();
                if addr == io || addr == io + 1 {
                    self.0.ym2151.write_port((addr - io) as u8, val);
                }
            }
        }
    }

    fn read_port(&mut self, port: u8) -> u8 {
        match port {
            1 => self.0.in2,
            _ => 0xFF,
        }
    }
}

/// Namco System 86 (`namcos86`) arcade board driver.
pub struct NamcoS86Driver {
    desc: &'static RomSetDesc,
    config: DriverConfig,

    cpu1: M6809Cpu,
    cpu2: M6809Cpu,
    mcu: M6800Cpu,
    board: S86Board,

    // Decoded graphics & color PROM LUTs
    tiles_0: Vec<u8>,
    tiles_0_count: usize,
    tiles_1: Vec<u8>,
    tiles_1_count: usize,
    sprites: Vec<u8>,
    sprite_count: usize,
    palette_rgba: [u32; 4096],
    tile_addr_prom: [u8; 32],

    // Execution & audio sync state
    cpu1_debt: i32,
    cpu2_debt: i32,
    mcu_debt: i32,
    mcu_irq_hold: bool,
    ym_accum: u64,
    cus30_accum: u32,
    voice_accum: u32,
    audio_phase_accum: f64,

    // Scratch buffers
    ym_buf: Vec<i16>,
    cus30_buf: Vec<i16>,
    voice_buf: Vec<i16>,
    mixer: AudioMixer,
    pen_buf: Vec<u16>,
    pri_buf: Vec<u8>,
    framebuffer: Vec<u8>,
}

impl NamcoS86Driver {
    /// Instantiates a Namco System 86 driver from a validated ROM set and configuration.
    ///
    /// # Errors
    /// Returns an error if required ROM regions are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let variant = BoardVariant::from_shortname(rom_set.desc.shortname);
        let cpu1_rom = rom_set.require_region("cpu1")?.to_vec();
        let cpu2_rom = rom_set.require_region("cpu2")?.to_vec();
        let mcu_rom = rom_set.require_region("mcu")?.to_vec();
        let mcusub_rom = rom_set.require_region("mcusub")?.to_vec();
        let tiles_0_raw = rom_set.require_region("tiles_0")?;
        let tiles_1_raw = rom_set.require_region("tiles_1")?;
        let sprites_raw = rom_set.require_region("sprites")?;
        let proms = rom_set.require_region("proms")?;
        let bankeddata = rom_set.region("bankeddata").map(ToOwned::to_owned).unwrap_or_default();
        let voice_rom = rom_set.region("namco2").map(ToOwned::to_owned).unwrap_or_default();

        let (tiles_0, tiles_0_count) = decode_s86_tiles(tiles_0_raw);
        let (tiles_1, tiles_1_count) = decode_s86_tiles(tiles_1_raw);
        let (sprites, sprite_count) = decode_namco_sprites(sprites_raw);
        let (palette_rgba, tile_addr_prom) = build_s86_palette(proms);
        let (dswa, dswb) = default_dips(rom_set.desc.shortname);

        let board = S86Board {
            variant,
            shortname: rom_set.desc.shortname,
            cpu1_rom,
            cpu2_rom,
            mcu_rom,
            mcusub_rom,
            bankeddata,
            voice_rom,
            sharedram: [0; 0x1800],
            mcu_ram: [0; 0x0C00],
            cus30_shared_ram: [0; 0x2C0],
            tilegen: [Cus4xTilegen::new(), Cus4xTilegen::new()],
            spritegen: NamcoSpriteChip::new(),
            tilebank: 0,
            backcolor: 0,
            ym2151: Ym2151::new(),
            cus30: NamcoWsg::new_cus30(),
            voice_63701x: Namco63701x::default(),
            main_bank: 0,
            sub_bank: 0,
            wdog: 0,
            cpu1_irq_ack: false,
            cpu2_irq_ack: false,
            in0: 0xFF,
            in1: 0xFF,
            in2: 0xFF,
            dswa,
            dswb,
        };

        let mut driver = Self {
            desc: rom_set.desc,
            config: *config,
            cpu1: M6809Cpu::new(),
            cpu2: M6809Cpu::new(),
            mcu: M6800Cpu::new(M6800Variant::Hd63701),
            board,
            tiles_0,
            tiles_0_count,
            tiles_1,
            tiles_1_count,
            sprites,
            sprite_count,
            palette_rgba,
            tile_addr_prom,
            cpu1_debt: 0,
            cpu2_debt: 0,
            mcu_debt: 0,
            mcu_irq_hold: false,
            ym_accum: 0,
            cus30_accum: 0,
            voice_accum: 0,
            audio_phase_accum: 0.0,
            ym_buf: Vec::with_capacity(1024),
            cus30_buf: Vec::with_capacity(512),
            voice_buf: Vec::with_capacity(128),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            pen_buf: vec![0; SCREEN_PIXELS],
            pri_buf: vec![0; SCREEN_PIXELS],
            framebuffer: vec![0; SCREEN_PIXELS * 4],
        };
        driver.reset();
        Ok(driver)
    }

    fn step_quantum(&mut self, cycles: u32, render_audio: bool) {
        self.cpu1_debt += cycles as i32;
        while self.cpu1_debt > 0 {
            let mut bus = Cpu1Bus(&mut self.board);
            let used = self.cpu1.step(&mut bus);
            self.cpu1_debt -= used as i32;
            if self.board.cpu1_irq_ack {
                self.board.cpu1_irq_ack = false;
                self.cpu1.set_irq(false);
            }
        }

        self.cpu2_debt += cycles as i32;
        while self.cpu2_debt > 0 {
            let mut bus = Cpu2Bus(&mut self.board);
            let used = self.cpu2.step(&mut bus);
            self.cpu2_debt -= used as i32;
            if self.board.cpu2_irq_ack {
                self.board.cpu2_irq_ack = false;
                self.cpu2.set_irq(false);
            }
        }

        self.mcu_debt += cycles as i32;
        while self.mcu_debt > 0 {
            let prev_i = (self.mcu.cc & m6800_cc::I) != 0;
            let mut bus = McuBus(&mut self.board);
            let used = self.mcu.step(&mut bus);
            self.mcu_debt -= used as i32;
            if self.mcu_irq_hold && !prev_i && (self.mcu.cc & m6800_cc::I) != 0 {
                // Emulate HOLD_LINE: clear IRQ once the MCU accepts and vectors it.
                self.mcu_irq_hold = false;
                self.mcu.set_irq(false);
            }
        }

        // Advance YM2151 at its exact native FM sample rate (3.579545 MHz / 64).
        self.ym_accum += u64::from(cycles) * YM_CLOCK_HZ;
        while self.ym_accum >= YM_DENOM {
            self.ym_accum -= YM_DENOM;
            let (_l, r) = self.board.ym2151.step_sample();
            if render_audio {
                // System 86 PCB connects only the right YM2151 channel to mono output.
                self.ym_buf.push(r);
            }
        }

        // Advance CUS30 at 24 kHz (1 tick per 64 E-cycles).
        self.cus30_accum += cycles;
        while self.cus30_accum >= 64 {
            self.cus30_accum -= 64;
            let (l, _r) = self.board.cus30.tick_stereo();
            if render_audio {
                let s = (l * 28).clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16;
                self.cus30_buf.push(s);
            }
        }

        // Advance 63701X voice sample player at 6 kHz (1 tick per 256 E-cycles).
        if self.board.variant.has_expansion_board() {
            self.voice_accum += cycles;
            while self.voice_accum >= 256 {
                self.voice_accum -= 256;
                let s = self.board.voice_63701x.step_sample(&self.board.voice_rom);
                if render_audio {
                    self.voice_buf.push(s);
                }
            }
        }
    }

    fn draw_tilemap_layer(&mut self, chip_idx: usize, layer: usize, priority: u8) {
        let (tiles, tile_count, xoffs) = if chip_idx == 0 {
            (&self.tiles_0, self.tiles_0_count, 47i32)
        } else {
            (&self.tiles_1, self.tiles_1_count, 46i32)
        };
        if tile_count == 0 {
            return;
        }

        let tg = &self.board.tilegen[chip_idx];
        let vram_base = layer << 12;
        let flip = self.board.spritegen.flip_screen;
        let raw_sx = i32::from(tg.xscroll[layer] & 0x01FF);
        let raw_sy = i32::from(tg.yscroll[layer]);
        let adj = if layer == 0 { 0i32 } else { 2i32 };
        let dx = xoffs + adj;
        let dx_flipped = 422 - dx;
        let dy = -9i32;
        let dy_flipped = 9i32;

        let prom_layer_off = (layer & 1) << 4;
        let tilebank_bits = usize::from(self.board.tilebank & 1) << 11;

        for py in 0..SCREEN_HEIGHT {
            let screen_y = (py as i32) + VIS_MIN_Y;
            let map_y = if !flip {
                (screen_y + raw_sy - dy).rem_euclid(256) as usize
            } else {
                (Y_EXTENT - 1 - screen_y - dy_flipped - raw_sy).rem_euclid(256) as usize
            };
            let tile_row = (map_y >> 3) * 64;
            let fine_y = map_y & 7;
            let dst_row = py * SCREEN_WIDTH;

            for px in 0..SCREEN_WIDTH {
                let screen_x = (px as i32) + VIS_MIN_X;
                let map_x = if !flip {
                    (screen_x + raw_sx - dx).rem_euclid(512) as usize
                } else {
                    (X_EXTENT - 1 - screen_x - dx_flipped - raw_sx).rem_euclid(512) as usize
                };
                let tile_col = map_x >> 3;
                let fine_x = map_x & 7;
                let voff = vram_base + ((tile_row + tile_col) << 1);
                let lo = usize::from(tg.vram[voff]);
                let attr = usize::from(tg.vram[voff + 1]);
                let hi2 = attr & 0x03;

                let code = if chip_idx == 0 {
                    let bank_bits =
                        usize::from((self.tile_addr_prom[prom_layer_off + (hi2 << 2)] & 0x0E) >> 1);
                    lo | (bank_bits << 8) | tilebank_bits
                } else {
                    let bank_bits =
                        usize::from((self.tile_addr_prom[prom_layer_off + hi2] & 0xE0) >> 5);
                    lo | (bank_bits << 8)
                } % tile_count;

                let pen = tiles[code * 64 + fine_y * 8 + fine_x];
                if pen != 7 {
                    let idx = dst_row + px;
                    self.pen_buf[idx] = ((attr << 3) | usize::from(pen)) as u16;
                    self.pri_buf[idx] = priority;
                }
            }
        }
    }

    fn render_frame(&mut self) {
        let bg_pen = (8 * usize::from(self.board.backcolor) + 7) as u16;
        self.pen_buf.fill(bg_pen);
        self.pri_buf.fill(0);

        for pri in 0..8u8 {
            for i in (0..4usize).rev() {
                let chip = i >> 1;
                let layer = i & 1;
                let layer_pri = ((self.board.tilegen[chip].xscroll[layer] & 0x0E00) >> 9) as u8;
                if layer_pri == pri {
                    self.draw_tilemap_layer(chip, layer, pri);
                }
            }
        }

        let bank_sprites = (self.sprite_count / 8).max(1) as u32;
        self.board.spritegen.draw_sprites(
            &self.sprites,
            self.sprite_count,
            VIS_MIN_X,
            VIS_MIN_Y,
            ClipRect::FULL,
            2048,
            false,
            &mut self.pen_buf,
            &mut self.pri_buf,
            |code, bank| (code & (bank_sprites - 1)) + bank * bank_sprites,
        );

        for (i, &pen) in self.pen_buf.iter().enumerate() {
            let rgba = self.palette_rgba[usize::from(pen & 0x0FFF)].to_le_bytes();
            let o = i * 4;
            self.framebuffer[o..o + 4].copy_from_slice(&rgba);
        }
    }
}

impl ArcadeDriver for NamcoS86Driver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        if self.board.variant.has_expansion_board() {
            "Namco System 86 (2x MC6809E + HD63701V0, YM2151 + CUS30 + 63701X Voice, 4x CUS4X + Sprites)".to_owned()
        } else {
            "Namco System 86 (2x MC6809E + HD63701V0, YM2151 + CUS30, 4x CUS4X + Sprites)"
                .to_owned()
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.board.update_inputs(input, &self.config);
        self.ym_buf.clear();
        self.cus30_buf.clear();
        self.voice_buf.clear();

        let speed_pct = self.config.cpu_speed_percent.clamp(25, 400);
        let line_cycles = ((CYCLES_PER_LINE * speed_pct) / 100).max(QUANTUM_CYCLES);

        for line in 0..TOTAL_SCANLINES {
            if line == VBLANK_START_LINE {
                self.board.spritegen.copy_sprites_on_vblank();
                self.cpu1.set_irq(true);
                self.cpu2.set_irq(true);
                self.mcu.set_irq(true);
                self.mcu_irq_hold = true;
            }
            let mut rem = line_cycles;
            while rem > 0 {
                let chunk = rem.min(QUANTUM_CYCLES);
                self.step_quantum(chunk, render_audio);
                rem -= chunk;
            }
        }

        if render_video {
            self.render_frame();
        }

        // Exact fractional stereo sample count per 60.6061 Hz frame at 44,100 Hz.
        self.audio_phase_accum += f64::from(DEFAULT_SAMPLE_RATE) / REFRESH_HZ;
        let stereo_frames = self.audio_phase_accum as usize;
        self.audio_phase_accum -= stereo_frames as f64;

        self.mixer.begin_frame(stereo_frames);
        if render_audio {
            self.mixer.mix_resampled_mono(&self.ym_buf, route(0.60, YM2151));
            self.mixer.mix_resampled_mono(&self.cus30_buf, route(0.50 * 2.0, NAMCO_15XX));
            if self.board.variant.has_expansion_board() {
                self.mixer.mix_resampled_mono(&self.voice_buf, 256);
            }
        }
        let _ = self.mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        self.board.sharedram.fill(0);
        self.board.mcu_ram.fill(0);
        self.board.cus30_shared_ram.fill(0);
        self.board.tilegen[0].reset();
        self.board.tilegen[1].reset();
        self.board.spritegen.reset();
        self.board.tilebank = 0;
        self.board.backcolor = 0;
        self.board.ym2151.reset();
        self.board.cus30.reset(true);
        self.board.voice_63701x.reset();
        self.board.main_bank = 0;
        self.board.sub_bank = 0;
        self.board.wdog = 0;
        self.board.cpu1_irq_ack = false;
        self.board.cpu2_irq_ack = false;

        self.cpu1_debt = 0;
        self.cpu2_debt = 0;
        self.mcu_debt = 0;
        self.mcu_irq_hold = false;
        self.ym_accum = 0;
        self.cus30_accum = 0;
        self.voice_accum = 0;
        self.audio_phase_accum = 0.0;
        self.mixer.reset();

        {
            let mut bus = Cpu1Bus(&mut self.board);
            self.cpu1.reset(&mut bus);
        }
        {
            let mut bus = Cpu2Bus(&mut self.board);
            self.cpu2.reset(&mut bus);
        }
        {
            let mut bus = McuBus(&mut self.board);
            self.mcu.reset(&mut bus);
        }
        self.cpu1.set_irq(false);
        self.cpu2.set_irq(false);
        self.mcu.set_irq(false);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame {
            width: SCREEN_WIDTH as u32,
            height: SCREEN_HEIGHT as u32,
            rgba: &self.framebuffer,
        }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"NS86", 1, |io, _| {
            self.cpu1.state(io);
            self.cpu2.state(io);
            self.mcu.state(io);
            self.board.sharedram.state(io);
            self.board.mcu_ram.state(io);
            self.board.cus30_shared_ram.state(io);
            self.board.tilegen[0].state(io);
            self.board.tilegen[1].state(io);
            self.board.spritegen.state(io);
            self.board.tilebank.state(io);
            self.board.backcolor.state(io);
            self.board.ym2151.state(io);
            self.board.cus30.state(io);
            self.board.voice_63701x.state(io);
            self.board.main_bank.state(io);
            self.board.sub_bank.state(io);
            self.board.wdog.state(io);
            self.board.cpu1_irq_ack.state(io);
            self.board.cpu2_irq_ack.state(io);
            self.cpu1_debt.state(io);
            self.cpu2_debt.state(io);
            self.mcu_debt.state(io);
            self.mcu_irq_hold.state(io);
            self.ym_accum.state(io);
            self.cus30_accum.state(io);
            self.voice_accum.state(io);
            self.audio_phase_accum.state(io);
            self.mixer.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.board.sharedram)
    }
}

/// Factory constructor registered in [`crate::registry`].
///
/// # Errors
/// Returns an error if the ROM set cannot be instantiated on Namco System 86 hardware.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(NamcoS86Driver::new(rom_set, config)?))
}

#[cfg(test)]
mod tests {
    use super::super::namcos86_roms;
    use super::*;

    #[test]
    fn namcos86_manifest_contains_all_6_parents_and_5_clones() {
        assert_eq!(namcos86_roms::ALL_SETS.len(), 11);
        let parents = namcos86_roms::ALL_SETS.iter().filter(|d| d.parent.is_none()).count();
        let clones = namcos86_roms::ALL_SETS.iter().filter(|d| d.parent.is_some()).count();
        assert_eq!(parents, 6);
        assert_eq!(clones, 5);
    }

    #[test]
    fn namcos86_all_rom_entries_fit_within_declared_regions_and_have_unique_shortnames() {
        let mut names = std::collections::BTreeSet::new();
        for desc in namcos86_roms::ALL_SETS {
            assert!(names.insert(desc.shortname), "duplicate shortname {}", desc.shortname);
            assert_eq!(desc.driver_id, DRIVER_ID);
            for reg in desc.regions {
                for entry in reg.entries {
                    let end = entry.offset + entry.size;
                    assert!(
                        end <= reg.total_size,
                        "{}/{}/{} overflows {:#X} > {:#X}",
                        desc.shortname,
                        reg.name,
                        entry.name,
                        end,
                        reg.total_size
                    );
                }
            }
        }
    }

    #[test]
    fn namcos86_synthetic_board_runs_and_savestate_roundtrips_deterministically() {
        use cab_rom::{
            EmptyRomSource, RomEntry, RomFlags, RomRegionDesc, ScreenSpec, build_stored_zip,
            load_rom_set,
        };

        let mut cpu_rom = vec![0x12u8; 0x10000]; // 0x12 = M6809 NOP
        cpu_rom[0xFFFE] = 0x80;
        cpu_rom[0xFFFF] = 0x00;
        cpu_rom[0x8000] = 0x20; // BRA -2 (infinite loop)
        cpu_rom[0x8001] = 0xFE;

        let mut mcu_rom = vec![0x01u8; 0x1000]; // 0x01 = M6800 NOP
        mcu_rom[0x0FFE] = 0xF0;
        mcu_rom[0x0FFF] = 0x00;
        mcu_rom[0x0000] = 0x20; // BRA -2
        mcu_rom[0x0001] = 0xFE;

        let mcusub = vec![0x01u8; 0x8000];
        let tiles = vec![0u8; 0x6000];
        let sprites = vec![0xFFu8; 0x2000];
        let proms = vec![0u8; 0x1420];

        static TEST_REGIONS: &[RomRegionDesc] = &[
            RomRegionDesc {
                name: "cpu1",
                total_size: 0x10000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "cpu1.bin",
                    size: 0x10000,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc {
                name: "cpu2",
                total_size: 0x10000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "cpu2.bin",
                    size: 0x10000,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc {
                name: "tiles_0",
                total_size: 0x6000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "t0.bin",
                    size: 0x6000,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc {
                name: "tiles_1",
                total_size: 0x6000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "t1.bin",
                    size: 0x6000,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc {
                name: "sprites",
                total_size: 0x2000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "spr.bin",
                    size: 0x2000,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc {
                name: "proms",
                total_size: 0x1420,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "prom.bin",
                    size: 0x1420,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc {
                name: "mcu",
                total_size: 0x1000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "mcu.bin",
                    size: 0x1000,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
            RomRegionDesc {
                name: "mcusub",
                total_size: 0x8000,
                fill_byte: 0,
                entries: &[RomEntry {
                    name: "mcusub.bin",
                    size: 0x8000,
                    crc32: 0,
                    offset: 0,
                    flags: RomFlags::NONE,
                }],
            },
        ];
        static TEST_DESC: RomSetDesc = RomSetDesc {
            shortname: "rthunder",
            parent: None,
            bios: None,
            description: "Synthetic S86",
            year: "1986",
            manufacturer: "Namco",
            driver_id: DRIVER_ID,
            screen: ScreenSpec {
                width: 288,
                height: 224,
                refresh_hz: REFRESH_HZ,
                orientation: cab_rom::Orientation::Horizontal,
            },
            players: 2,
            buttons: 2,
            uses_pointer: false,
            uses_analog: false,
            regions: TEST_REGIONS,
        };

        let zip = build_stored_zip(&[
            ("cpu1.bin", &cpu_rom),
            ("cpu2.bin", &cpu_rom),
            ("t0.bin", &tiles),
            ("t1.bin", &tiles),
            ("spr.bin", &sprites),
            ("prom.bin", &proms),
            ("mcu.bin", &mcu_rom),
            ("mcusub.bin", &mcusub),
        ]);
        let loaded = load_rom_set(&TEST_DESC, &zip, &EmptyRomSource).unwrap();
        let mut drv = NamcoS86Driver::new(&loaded, &DriverConfig::default()).unwrap();
        let input = FrameInput::default();
        for _ in 0..4 {
            drv.step_frame(&input, true, true);
        }
        let mut save_io = StateIo::save();
        drv.state(&mut save_io);
        assert!(save_io.failed().is_none());
        let snap = save_io.into_bytes();
        for _ in 0..4 {
            drv.step_frame(&input, true, true);
        }
        let video_a = drv.video_frame().rgba.to_vec();
        let audio_a = drv.audio_samples().to_vec();

        let mut load_io = StateIo::load(snap);
        drv.state(&mut load_io);
        assert!(load_io.failed().is_none());
        for _ in 0..4 {
            drv.step_frame(&input, true, true);
        }
        assert_eq!(video_a, drv.video_frame().rgba);
        assert_eq!(audio_a, drv.audio_samples());
    }

    #[test]
    fn namcos86_63701x_voice_decoder_handles_samples_and_silence_compression() {
        let mut rom = vec![0xFFu8; 0x10000];
        // Sample 1 starts at 0x0100: [0x90, 0x00, 0x02, 0x70, 0xFF]
        rom[0] = 0x01;
        rom[1] = 0x00;
        rom[0x100] = 0x90;
        rom[0x101] = 0x00;
        rom[0x102] = 0x02;
        rom[0x103] = 0x70;
        rom[0x104] = 0xFF;

        let mut voice = Namco63701x::default();
        voice.write(1, 0x01, &rom); // select bank 0, sample 1
        voice.write(0, 0xC0, &rom); // trigger with max volume (3 -> 258)

        assert_eq!(voice.step_sample(&rom), 258 * 0x10);
        assert_eq!(voice.step_sample(&rom), 0); // 0x00 emits 0 and sets silence_counter = 2
        assert_eq!(voice.step_sample(&rom), 0); // silence 1
        assert_eq!(voice.step_sample(&rom), 0); // silence 2
        assert_eq!(voice.step_sample(&rom), -258 * 0x10);
        assert_eq!(voice.step_sample(&rom), 0); // 0xFF stops playback
        assert!(!voice.voices[0].playing);
    }
}
