//! Early 8-bit Konami arcade board drivers (1983-1984).
//!
//! Hardware families implemented in this module (from audited BSD-3-Clause MAME `mame0289`
//! driver sources):
//! - `megazone`: Mega Zone (Konami GX319, 1983) - Konami-1 + Z80 + I8039 DAC + AY-3-8910 + R-2R
//!   DAC, 288x224 `Rotate90` (`megazone.cpp`)
//! - `pandoras`: Pandora's Palace (Konami GX328, 1984) - Dual MC6809E + Z80 + I8039 MCU +
//!   AY-3-8910 + R-2R DAC, 256x224 `Rotate90` (`pandoras.cpp`)
//! - `tp84`: Time Pilot '84 (Konami GX388, 1984) - Dual MC6809E + Z80 + 3x SN76489A, 256x224
//!   `Rotate90`, 3-PROM RGB444 palette with scanline sprite multiplexing (`tp84.cpp`)
//! - `circusc`: Circus Charlie (Konami GX380, 1984) - Konami-1 + Z80 + 2x SN76489A + R-2R DAC,
//!   256x224 `Rotate90`, buffered sprite RAM (`circusc.cpp`)
//! - `mikie`: Mikie (Konami GX469, 1984) - MC6809E + Z80 + 2x SN76489A, 256x224 `Rotate270`,
//!   3-PROM RGB444 palette (`mikie.cpp`)
//! - `sbasketb`: Super Basketball (Konami GX405, 1984) - Konami-1 / MC6809E + Z80 + SN76489A +
//!   VLM5030 + R-2R DAC, 256x224 `Rotate90`, 3-PROM RGB444 palette (`sbasketb.cpp`)

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{DAC, DOUBLE, SN76489, SSG, half, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer, Palette};
use forge_m6809::{Bus as M6809Bus, cc as m6809_cc};
use forge_mcs48::{Bus as Mcs48Bus, Cpu as Mcs48Cpu, Model as Mcs48Model};
use forge_sn76489::{Kind as SnKind, Psg as Sn76489};
use forge_state::{StateIo, Stateful};
use forge_vlm5030::Vlm5030;
use forge_ym2149::Ym2149;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::shared::{
    DcBlocker, Konami1Cpu, ay8910_channel_f32, decode_konami_rgb332_prom,
    decode_konami_rgb444_3prom, load_region_padded, plot_pixel, samples_for_frame, scale_cycles,
};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Driver factories for the 6 early Konami 1983-1984 arcade boards.
pub static DRIVERS: &[DriverFactory] = &[
    DriverFactory {
        driver_id: "megazone",
        family_name: "Konami Mega Zone (GX319)",
        create: create_megazone,
    },
    DriverFactory {
        driver_id: "pandoras",
        family_name: "Konami Pandora's Palace (GX328)",
        create: create_pandoras,
    },
    DriverFactory {
        driver_id: "tp84",
        family_name: "Konami Time Pilot '84 (GX388)",
        create: create_tp84,
    },
    DriverFactory {
        driver_id: "circusc",
        family_name: "Konami Circus Charlie (GX380)",
        create: create_circusc,
    },
    DriverFactory { driver_id: "mikie", family_name: "Konami Mikie (GX469)", create: create_mikie },
    DriverFactory {
        driver_id: "sbasketb",
        family_name: "Konami Super Basketball (GX405)",
        create: create_sbasketb,
    },
];

// ---------------------------------------------------------------------------
// Shared internal helpers (input, graphics decoding, RC filter, M6809 HOLD)
// ---------------------------------------------------------------------------

/// Analog stick deadzone threshold (~25%) for mapping modern gamepad sticks to arcade directions.
const STICK_DEADZONE: i16 = 8192;

/// Combines digital D-pad switches and left analog stick axes for `player` (`0..4`).
#[inline]
fn read_pad(input: &FrameInput, player: usize) -> ArcadePad {
    let mut bits = input.pads.get(player).copied().unwrap_or_default().0;
    if let Some(axes) = input.axes.get(player) {
        if axes[0] < -STICK_DEADZONE {
            bits |= ArcadePad::LEFT;
        } else if axes[0] > STICK_DEADZONE {
            bits |= ArcadePad::RIGHT;
        }
        if axes[1] > STICK_DEADZONE {
            bits |= ArcadePad::UP;
        } else if axes[1] < -STICK_DEADZONE {
            bits |= ArcadePad::DOWN;
        }
    }
    ArcadePad(bits)
}

/// Builds the standard active-low Konami 8-bit system input byte (`KONAMI8_SYSTEM_UNK`).
#[inline]
fn konami_system_port(input: &FrameInput) -> u8 {
    let p1 = read_pad(input, 0);
    let p2 = read_pad(input, 1);
    let mut v = 0xFFu8;
    if p1.has(ArcadePad::COIN) {
        v &= !0x01;
    }
    if p2.has(ArcadePad::COIN) {
        v &= !0x02;
    }
    if input.service_active || p1.has(ArcadePad::SERVICE) {
        v &= !0x04;
    }
    if p1.has(ArcadePad::START) || p1.has(ArcadePad::TEST) {
        v &= !0x08;
    }
    if p2.has(ArcadePad::START) || p1.has(ArcadePad::TEST) {
        v &= !0x10;
    }
    v
}

/// Builds a standard active-low Konami 8-bit player joystick/button input byte.
#[inline]
fn konami_player_port(input: &FrameInput, player: usize, buttons: u8, two_way: bool) -> u8 {
    let pad = read_pad(input, player);
    let mut v = 0xFFu8;
    if pad.has(ArcadePad::LEFT) {
        v &= !0x01;
    }
    if pad.has(ArcadePad::RIGHT) {
        v &= !0x02;
    }
    if !two_way {
        if pad.has(ArcadePad::UP) {
            v &= !0x04;
        }
        if pad.has(ArcadePad::DOWN) {
            v &= !0x08;
        }
    }
    if buttons >= 1 && pad.has(ArcadePad::BTN1) {
        v &= !0x10;
    }
    if buttons >= 2 && pad.has(ArcadePad::BTN2) {
        v &= !0x20;
    }
    if buttons >= 3 && pad.has(ArcadePad::BTN3) {
        v &= !0x40;
    }
    v
}

/// Applies [`Difficulty`] to a standard Konami DSW2 byte (bits 5..=6: `0x60` Easy .. `0x00` Hardest).
#[inline]
const fn apply_difficulty_dsw(base: u8, diff: Difficulty) -> u8 {
    match diff {
        Difficulty::Default => base,
        Difficulty::Easiest | Difficulty::Easy => (base & !0x60) | 0x60,
        Difficulty::Normal => (base & !0x60) | 0x40,
        Difficulty::Hard => (base & !0x60) | 0x20,
        Difficulty::Hardest => base & !0x60,
    }
}

/// Steps a [`Konami1Cpu`] by one instruction while honoring MAME-style `HOLD_LINE` semantics for
/// `hold_irq` and `hold_firq` (lines held asserted until actually serviced, then cleared).
///
/// When `hold_irq` (or `hold_firq`) is `false`, the corresponding CPU pin is left untouched so
/// level-triggered `ASSERT_LINE` interrupts can coexist on the other line.
#[inline]
fn step_m6809_hold(
    cpu: &mut Konami1Cpu,
    bus: &mut impl M6809Bus,
    hold_irq: &mut bool,
    hold_firq: &mut bool,
) -> u32 {
    if *hold_firq {
        cpu.set_firq(true);
    }
    if *hold_irq {
        cpu.set_irq(true);
    }
    let take_firq = *hold_firq && (cpu.cpu.cc & m6809_cc::F) == 0;
    let take_irq = *hold_irq && !take_firq && (cpu.cpu.cc & m6809_cc::I) == 0;
    let cycles = cpu.step(bus);
    if take_firq {
        *hold_firq = false;
        cpu.set_firq(false);
    }
    if take_irq {
        *hold_irq = false;
        cpu.set_irq(false);
    }
    cycles
}

/// Reads a single MSB-first bit at bit offset `bit` from `rom` (matching MAME `gfx_layout`).
#[inline]
fn read_rom_bit(rom: &[u8], bit: usize) -> u8 {
    let byte = rom.get(bit >> 3).copied().unwrap_or(0);
    (byte >> (7 - (bit & 7))) & 1
}

/// Bit-offset layout matching a MAME `gfx_layout` descriptor.
struct GfxLayout<'a> {
    start_byte: usize,
    width: usize,
    height: usize,
    count: usize,
    planes: &'a [usize],
    xoffset: &'a [usize],
    yoffset: &'a [usize],
    charincrement: usize,
}

/// Pre-decoded chunky 1-byte-per-pixel tile or sprite ROM sheet.
#[derive(Clone, Debug)]
struct GfxSheet {
    width: usize,
    height: usize,
    count: usize,
    pixels: Vec<u8>,
}

impl GfxSheet {
    /// Decodes a ROM slice using exact MAME `gfx_layout` bit offsets (`planes` ordered MSB to LSB).
    fn decode(rom: &[u8], layout: &GfxLayout<'_>) -> Self {
        let count = layout.count.max(1);
        let tile_pixels = layout.width * layout.height;
        let mut pixels = vec![0u8; count * tile_pixels];
        let base_bit = layout.start_byte * 8;
        let num_planes = layout.planes.len();

        for code in 0..count {
            let char_bit = base_bit + code * layout.charincrement;
            let dst_tile = code * tile_pixels;
            for (y, &yoff) in layout.yoffset.iter().enumerate() {
                let row_bit = char_bit + yoff;
                let dst_row = dst_tile + y * layout.width;
                for (x, &xoff) in layout.xoffset.iter().enumerate() {
                    let px_bit = row_bit + xoff;
                    let mut val = 0u8;
                    for (p, &poff) in layout.planes.iter().enumerate() {
                        let bit = read_rom_bit(rom, px_bit + poff);
                        val |= bit << (num_planes - 1 - p);
                    }
                    pixels[dst_row + x] = val;
                }
            }
        }
        Self { width: layout.width, height: layout.height, count, pixels }
    }

    /// Decodes MAME's `gfx_8x8x4_packed_msb` (8x8, 4bpp, high nibble left, low nibble right).
    fn decode_8x8x4_packed_msb(rom: &[u8]) -> Self {
        let count = (rom.len() / 32).max(1);
        let mut pixels = vec![0u8; count * 64];
        for code in 0..count {
            let src_base = code * 32;
            let dst_base = code * 64;
            for i in 0..32 {
                let b = rom.get(src_base + i).copied().unwrap_or(0);
                pixels[dst_base + i * 2] = (b >> 4) & 0x0F;
                pixels[dst_base + i * 2 + 1] = b & 0x0F;
            }
        }
        Self { width: 8, height: 8, count, pixels }
    }

    /// Decodes MAME's `gfx_16x16x4_packed_msb` (16x16, 4bpp, high nibble left, low nibble right).
    fn decode_16x16x4_packed_msb(rom: &[u8]) -> Self {
        let count = (rom.len() / 128).max(1);
        let mut pixels = vec![0u8; count * 256];
        for code in 0..count {
            let src_base = code * 128;
            let dst_base = code * 256;
            for i in 0..128 {
                let b = rom.get(src_base + i).copied().unwrap_or(0);
                pixels[dst_base + i * 2] = (b >> 4) & 0x0F;
                pixels[dst_base + i * 2 + 1] = b & 0x0F;
            }
        }
        Self { width: 16, height: 16, count, pixels }
    }

    /// Returns the decoded pixel color index at `(x, y)` inside tile/sprite `code`.
    #[inline]
    fn pixel(&self, code: usize, x: usize, y: usize) -> u8 {
        let idx = code % self.count;
        self.pixels[(idx * self.height + y) * self.width + x]
    }
}

/// Configurable single-pole RC low-pass filter matching MAME `FILTER_RC::LOWPASS_3R`.
#[derive(Clone, Debug)]
struct FilterRc3R {
    r1: f64,
    r2: f64,
    r3: f64,
    c_pf: f64,
    k: f32,
    gain: f32,
    state: f32,
}

impl FilterRc3R {
    fn new(r1: f64, r2: f64, r3: f64) -> Self {
        let mut f = Self { r1, r2, r3, c_pf: 0.0, k: 1.0, gain: 1.0, state: 0.0 };
        f.set_capacitance_pf(0.0);
        f
    }

    fn reset(&mut self) {
        self.state = 0.0;
        self.set_capacitance_pf(0.0);
    }

    fn set_capacitance_pf(&mut self, c_pf: f64) {
        self.c_pf = c_pf;
        let r_eff = (self.r1 * self.r2) / (self.r1 + self.r2) + self.r3;
        self.gain = (self.r2 / (self.r1 + self.r2)) as f32;
        if c_pf > 0.0 {
            let c_f = c_pf * 1e-12;
            let dt = 1.0 / f64::from(DEFAULT_SAMPLE_RATE);
            self.k = (1.0 - (-dt / (r_eff * c_f)).exp()) as f32;
        } else {
            self.k = 1.0;
        }
    }

    #[inline]
    fn step(&mut self, x: f32) -> f32 {
        let target = x * self.gain;
        self.state += self.k * (target - self.state);
        if self.state.abs() < 1e-12 {
            self.state = 0.0;
        }
        self.state
    }
}

impl Stateful for FilterRc3R {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"FRC3", 1, |io, _| {
            self.c_pf.state(io);
            self.state.state(io);
            if io.loading() {
                let c = self.c_pf;
                self.set_capacitance_pf(c);
            }
        });
    }
}

// ===========================================================================
// 1. Mega Zone (`megazone`, `megazonej`, `megazonei`, `megazoneh`, `megazonea`, `megazoneb`)
//    Audited source: MAME `src/mame/konami/megazone.cpp`
// ===========================================================================

const MEGAZONE_WIDTH: u32 = 288;
const MEGAZONE_HEIGHT: u32 = 224;
const MEGAZONE_REFRESH_HZ: f64 = 18_432_000.0 / 3.0 / (384.0 * 264.0);
const MEGAZONE_MAIN_CLOCK: u32 = 18_432_000 / 12; // 1.536 MHz
const MEGAZONE_AUDIO_CLOCK: u32 = 18_432_000 / 6; // 3.072 MHz
const MEGAZONE_DAC_MCYCLE_HZ: u32 = 14_318_181 / 2 / 15; // 7.15909 MHz / 15 = 477.273 kHz
const MEGAZONE_AY_CLOCK: u32 = 14_318_181 / 8; // 1.789772 MHz

/// Konami Mega Zone (GX319, 1983) arcade board driver.
struct MegaZoneDriver {
    desc: &'static RomSetDesc,
    config: DriverConfig,
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    dac_rom: Vec<u8>,
    tiles: GfxSheet,
    sprites: GfxSheet,
    palette: Palette,
    sprite_clut: [u8; 0x100],
    tile_clut: [u8; 0x100],
    // CPUs & audio chips
    main_cpu: Konami1Cpu,
    audio_cpu: Z80Cpu,
    dac_cpu: Mcs48Cpu,
    ay: Ym2149,
    ay_addr: u8,
    filters: [FilterRc3R; 3],
    ay_dc: DcBlocker,
    dac_dc: DcBlocker,
    dac_val: u8,
    // Memory
    videoram0: [u8; 0x400],
    videoram1: [u8; 0x400],
    colorram0: [u8; 0x400],
    colorram1: [u8; 0x400],
    spriteram: [u8; 0x400],
    sharedram: [u8; 0x800],
    // Video & interrupt latches
    scrollx: u8,
    scrolly: u8,
    flipscreen: bool,
    irq_mask: bool,
    main_hold_irq: bool,
    z80_irq_pending: bool,
    i8039_irq: bool,
    i8039_status: u8,
    soundlatch: u8,
    // Timing accumulators
    main_cyc_acc: u64,
    z80_cyc_acc: u64,
    dac_cyc_acc: u64,
    ay_clk_acc: u64,
    sample_frac: f64,
    // Output buffers
    tmp_bg: Vec<[u8; 4]>,
    fb: Framebuffer,
    mixer: AudioMixer,
    audio_buf: Vec<i16>,
}

struct MegaZoneMainBus<'a> {
    main_rom: &'a [u8],
    videoram0: &'a mut [u8; 0x400],
    videoram1: &'a mut [u8; 0x400],
    colorram0: &'a mut [u8; 0x400],
    colorram1: &'a mut [u8; 0x400],
    spriteram: &'a mut [u8; 0x400],
    sharedram: &'a mut [u8; 0x800],
    scrollx: &'a mut u8,
    scrolly: &'a mut u8,
    flipscreen: &'a mut bool,
    irq_mask: &'a mut bool,
}

impl M6809Bus for MegaZoneMainBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x2000..=0x23FF => self.videoram0[usize::from(addr & 0x3FF)],
            0x2400..=0x27FF => self.videoram1[usize::from(addr & 0x3FF)],
            0x2800..=0x2BFF => self.colorram0[usize::from(addr & 0x3FF)],
            0x2C00..=0x2FFF => self.colorram1[usize::from(addr & 0x3FF)],
            0x3000..=0x33FF => self.spriteram[usize::from(addr & 0x3FF)],
            0x3800..=0x3FFF => self.sharedram[usize::from(addr & 0x7FF)],
            0x4000..=0xFFFF => self.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x0007 => {
                let bit = (val & 1) != 0;
                match addr & 7 {
                    5 => *self.flipscreen = bit,
                    7 => *self.irq_mask = bit,
                    _ => {}
                }
            }
            0x0800 => {} // Watchdog reset
            0x1000 => *self.scrolly = val,
            0x1800 => *self.scrollx = val,
            0x2000..=0x23FF => self.videoram0[usize::from(addr & 0x3FF)] = val,
            0x2400..=0x27FF => self.videoram1[usize::from(addr & 0x3FF)] = val,
            0x2800..=0x2BFF => self.colorram0[usize::from(addr & 0x3FF)] = val,
            0x2C00..=0x2FFF => self.colorram1[usize::from(addr & 0x3FF)] = val,
            0x3000..=0x33FF => self.spriteram[usize::from(addr & 0x3FF)] = val,
            0x3800..=0x3FFF => self.sharedram[usize::from(addr & 0x7FF)] = val,
            _ => {}
        }
    }
}

struct MegaZoneAudioBus<'a> {
    audio_rom: &'a [u8],
    sharedram: &'a mut [u8; 0x800],
    ay: &'a mut Ym2149,
    ay_addr: &'a mut u8,
    filters: &'a mut [FilterRc3R; 3],
    i8039_irq: &'a mut bool,
    i8039_status: u8,
    soundlatch: &'a mut u8,
    irq_pending: &'a mut bool,
    in0: u8,
    in1: u8,
    in2: u8,
    dsw1: u8,
    dsw2: u8,
}

impl Z80Bus for MegaZoneAudioBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x1FFF => self.audio_rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0x6000 => self.in0,
            0x6001 => self.in1,
            0x6002 => self.in2,
            0x8000 => self.dsw2,
            0x8001 => self.dsw1,
            0xE000..=0xE7FF => self.sharedram[usize::from(address & 0x7FF)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0x2000 => *self.i8039_irq = true,
            0x4000 => *self.soundlatch = value,
            0xA000 | 0xC000 | 0xC001 => {}
            0xE000..=0xE7FF => self.sharedram[usize::from(address & 0x7FF)] = value,
            _ => {}
        }
    }

    fn input(&mut self, port: u16, at: u64) -> u8 {
        match port & 0xFF {
            0x00..=0x02 => {
                // AY Port A: upper 4 bits = timer, low 3 bits = I8039 status
                let clock = (at.saturating_mul(7159)) / 12288;
                let timer = ((clock / 512) & 0x0F) as u8;
                self.ay.set_port_a((timer << 4) | (self.i8039_status & 0x07));
                self.ay.read(*self.ay_addr)
            }
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        match port & 0xFF {
            0x00 => *self.ay_addr = value & 0x0F,
            0x02 => {
                let reg = *self.ay_addr;
                self.ay.write(reg, value);
                if reg == 15 {
                    let mut d = value;
                    for flt in self.filters.iter_mut() {
                        let mut c_pf = 0.0;
                        if (d & 1) != 0 {
                            c_pf += 10_000.0;
                        }
                        if (d & 2) != 0 {
                            c_pf += 220_000.0;
                        }
                        flt.set_capacitance_pf(c_pf);
                        d >>= 2;
                    }
                }
            }
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        *self.irq_pending
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        *self.irq_pending = false;
        0xFF
    }
}

struct MegaZoneDacBus<'a> {
    dac_rom: &'a [u8],
    soundlatch: u8,
    dac_val: &'a mut u8,
    i8039_irq: &'a mut bool,
    i8039_status: &'a mut u8,
}

impl Mcs48Bus for MegaZoneDacBus<'_> {
    fn program(&mut self, address: u16, _at: u64) -> u8 {
        self.dac_rom.get(usize::from(address & 0xFFF)).copied().unwrap_or(0xFF)
    }

    fn read_external(&mut self, _address: u8, _at: u64) -> u8 {
        self.soundlatch
    }

    fn bus_input(&mut self, _at: u64) -> u8 {
        self.soundlatch
    }

    fn output(&mut self, port: u8, value: u8, _at: u64) {
        if port == 1 {
            *self.dac_val = value;
        } else if port == 2 {
            if (value & 0x80) == 0 {
                *self.i8039_irq = false;
            }
            *self.i8039_status = (value >> 4) & 0x07;
        }
    }

    fn int(&mut self, _at: u64) -> bool {
        *self.i8039_irq
    }
}

fn create_megazone(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let main_rom_full = load_region_padded(rom_set, "maincpu", 0x10000);
    let main_rom = main_rom_full[..0x10000].to_vec();
    let audio_rom = load_region_padded(rom_set, "audiocpu", 0x2000);
    let dac_rom = load_region_padded(rom_set, "daccpu", 0x1000);
    let sprite_rom = load_region_padded(rom_set, "sprites", 0x8000);
    let tile_rom = load_region_padded(rom_set, "tiles", 0x4000);
    let proms = load_region_padded(rom_set, "proms", 0x220);

    let palette = decode_konami_rgb332_prom(&proms[0..0x20]);
    let mut sprite_clut = [0u8; 0x100];
    let mut tile_clut = [0u8; 0x100];
    for ((s, t), (&ps, &pt)) in sprite_clut
        .iter_mut()
        .zip(tile_clut.iter_mut())
        .zip(proms[0x20..0x120].iter().zip(&proms[0x120..0x220]))
    {
        *s = ps & 0x0F;
        *t = (pt & 0x0F) | 0x10;
    }

    let half_bits = (sprite_rom.len() / 2) * 8;
    let sprite_planes = [half_bits + 4, half_bits, 4, 0];
    let sprite_xoff = [0, 1, 2, 3, 64, 65, 66, 67, 128, 129, 130, 131, 192, 193, 194, 195];
    let sprite_yoff = [0, 8, 16, 24, 32, 40, 48, 56, 256, 264, 272, 280, 288, 296, 304, 312];
    let sprites = GfxSheet::decode(
        &sprite_rom,
        &GfxLayout {
            start_byte: 0,
            width: 16,
            height: 16,
            count: 256,
            planes: &sprite_planes,
            xoffset: &sprite_xoff,
            yoffset: &sprite_yoff,
            charincrement: 512,
        },
    );
    let tiles = GfxSheet::decode_8x8x4_packed_msb(&tile_rom);

    let mut drv = MegaZoneDriver {
        desc: rom_set.desc,
        config: *config,
        main_rom,
        audio_rom,
        dac_rom,
        tiles,
        sprites,
        palette,
        sprite_clut,
        tile_clut,
        main_cpu: Konami1Cpu::new(true, 0x0000),
        audio_cpu: crate::z80::power_on(),
        dac_cpu: Mcs48Cpu::new(Mcs48Model::I8049),
        ay: Ym2149::ay38910(),
        ay_addr: 0,
        filters: [
            FilterRc3R::new(1000.0, 2200.0, 200.0),
            FilterRc3R::new(1000.0, 2200.0, 200.0),
            FilterRc3R::new(1000.0, 2200.0, 200.0),
        ],
        ay_dc: DcBlocker::new(),
        dac_dc: DcBlocker::new(),
        dac_val: 0x80,
        videoram0: [0; 0x400],
        videoram1: [0; 0x400],
        colorram0: [0; 0x400],
        colorram1: [0; 0x400],
        spriteram: [0; 0x400],
        sharedram: [0; 0x800],
        scrollx: 0,
        scrolly: 0,
        flipscreen: false,
        irq_mask: false,
        main_hold_irq: false,
        z80_irq_pending: false,
        i8039_irq: false,
        i8039_status: 0,
        soundlatch: 0,
        main_cyc_acc: 0,
        z80_cyc_acc: 0,
        dac_cyc_acc: 0,
        ay_clk_acc: 0,
        sample_frac: 0.0,
        tmp_bg: vec![[0, 0, 0, 0xFF]; 256 * 256],
        fb: Framebuffer::new(MEGAZONE_WIDTH, MEGAZONE_HEIGHT),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        audio_buf: Vec::with_capacity(1024),
    };
    drv.reset();
    Ok(Box::new(drv))
}

impl MegaZoneDriver {
    fn render_video(&mut self) {
        // 1. Render background tilemap (videoram0/colorram0) into 256x256 buffer.
        for offs in 0..0x400 {
            let mut sx = offs & 31;
            let mut sy = offs >> 5;
            let attr = self.colorram0[offs];
            let mut flipx = (attr & 0x40) != 0;
            let mut flipy = (attr & 0x20) != 0;
            if self.flipscreen {
                sx = 31 - sx;
                sy = 31 - sy;
                flipx = !flipx;
                flipy = !flipy;
            }
            let code = usize::from(self.videoram0[offs]) + if (attr & 0x80) != 0 { 256 } else { 0 };
            let clut_base = usize::from(attr & 0x0F) << 4;
            let base_x = sx * 8;
            let base_y = sy * 8;
            for py in 0..8 {
                let ty = if flipy { 7 - py } else { py };
                let row_off = (base_y + py) * 256 + base_x;
                for px in 0..8 {
                    let tx = if flipx { 7 - px } else { px };
                    let pen = usize::from(self.tiles.pixel(code, tx, ty));
                    let pal_idx = usize::from(self.tile_clut[clut_base + pen]);
                    self.tmp_bg[row_off + px] = self.palette.get(pal_idx);
                }
            }
        }

        // 2. Copy scrolled tmp_bg onto 288x224 framebuffer (visible y = 16..240).
        let (scroll_dx, scroll_dy) = if self.flipscreen {
            (i32::from(self.scrolly), i32::from(self.scrollx))
        } else {
            (-i32::from(self.scrolly) + 32, -i32::from(self.scrollx))
        };
        let fb_rgba = self.fb.rgba_mut();
        for fy in 0..MEGAZONE_HEIGHT as i32 {
            let my = fy + 16;
            let src_y = (my - scroll_dy).rem_euclid(256) as usize;
            let src_row = src_y * 256;
            let dst_row = (fy as usize) * (MEGAZONE_WIDTH as usize);
            for mx in 0..MEGAZONE_WIDTH as i32 {
                let src_x = (mx - scroll_dx).rem_euclid(256) as usize;
                let rgba = self.tmp_bg[src_row + src_x];
                let off = (dst_row + mx as usize) * 4;
                fb_rgba[off..off + 4].copy_from_slice(&rgba);
            }
        }

        // 3. Draw sprites (reverse order: offs = 0x3FC down to 0x000).
        for offs in (0..0x400).step_by(4).rev() {
            let mut sx = i32::from(self.spriteram[offs + 3]);
            let mut sy = 255 - i32::from(self.spriteram[offs + 1].wrapping_add(16));
            let attr = self.spriteram[offs];
            let clut_base = usize::from(attr & 0x0F) << 4;
            let flipx = (attr & 0x40) == 0;
            let flipy = (attr & 0x80) != 0;
            let code = usize::from(self.spriteram[offs + 2]);
            if self.flipscreen {
                sx -= 11;
                sy += 2;
            } else {
                sx += 32;
            }
            for py in 0..16 {
                let fy = sy + py as i32 - 16;
                if !(0..MEGAZONE_HEIGHT as i32).contains(&fy) {
                    continue;
                }
                let ty = if flipy { 15 - py } else { py };
                for px in 0..16 {
                    let fx = sx + px as i32;
                    if !(0..MEGAZONE_WIDTH as i32).contains(&fx) {
                        continue;
                    }
                    let tx = if flipx { 15 - px } else { px };
                    let pen = usize::from(self.sprites.pixel(code, tx, ty));
                    let clut_val = self.sprite_clut[clut_base + pen];
                    if clut_val != 0 {
                        plot_pixel(&mut self.fb, fx, fy, self.palette.get(usize::from(clut_val)));
                    }
                }
            }
        }

        // 4. Draw 6-column score/credit overlay (videoram1/colorram1).
        for y in 0..32usize {
            let row_base = y * 32;
            for x in 0..6usize {
                let offs = row_base + x;
                let attr = self.colorram1[offs];
                let mut sx = x;
                let mut sy = y;
                let mut flipx = (attr & 0x40) != 0;
                let mut flipy = (attr & 0x20) != 0;
                if self.flipscreen {
                    sx = 35 - sx;
                    sy = 31 - sy;
                    flipx = !flipx;
                    flipy = !flipy;
                }
                let code =
                    usize::from(self.videoram1[offs]) + if (attr & 0x80) != 0 { 256 } else { 0 };
                let clut_base = usize::from(attr & 0x0F) << 4;
                let base_x = (sx * 8) as i32;
                let base_y = (sy * 8) as i32 - 16;
                for py in 0..8 {
                    let fy = base_y + py as i32;
                    if !(0..MEGAZONE_HEIGHT as i32).contains(&fy) {
                        continue;
                    }
                    let ty = if flipy { 7 - py } else { py };
                    for px in 0..8 {
                        let fx = base_x + px as i32;
                        let tx = if flipx { 7 - px } else { px };
                        let pen = usize::from(self.tiles.pixel(code, tx, ty));
                        let pal_idx = usize::from(self.tile_clut[clut_base + pen]);
                        plot_pixel(&mut self.fb, fx, fy, self.palette.get(pal_idx));
                    }
                }
            }
        }
    }
}

impl ArcadeDriver for MegaZoneDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Konami-1 @ 1.54 MHz, Z80 @ 3.07 MHz, I8039 @ 7.16 MHz, AY-3-8910 + 8-bit DAC".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let in0 = konami_system_port(input);
        let in1 = konami_player_port(input, 0, 1, false);
        let in2 = konami_player_port(input, 1, 1, false);
        let dsw1 = if self.config.free_play { 0xF0 } else { 0xFF };
        let dsw2 = apply_difficulty_dsw(0x5B, self.config.difficulty);

        let sample_count = samples_for_frame(MEGAZONE_REFRESH_HZ, &mut self.sample_frac);
        let vblank_sample = (sample_count * 240) / 264;
        let main_hz = u64::from(scale_cycles(MEGAZONE_MAIN_CLOCK, self.config.cpu_speed_percent));
        let sr = u64::from(DEFAULT_SAMPLE_RATE);

        self.audio_buf.clear();
        for s in 0..sample_count {
            if s == vblank_sample {
                if self.irq_mask {
                    self.main_hold_irq = true;
                }
                self.z80_irq_pending = true;
            }

            // Step Main Konami-1 CPU
            self.main_cyc_acc += main_hz;
            let main_step = (self.main_cyc_acc / sr) as u32;
            self.main_cyc_acc %= sr;
            if main_step > 0 {
                let mut bus = MegaZoneMainBus {
                    main_rom: &self.main_rom,
                    videoram0: &mut self.videoram0,
                    videoram1: &mut self.videoram1,
                    colorram0: &mut self.colorram0,
                    colorram1: &mut self.colorram1,
                    spriteram: &mut self.spriteram,
                    sharedram: &mut self.sharedram,
                    scrollx: &mut self.scrollx,
                    scrolly: &mut self.scrolly,
                    flipscreen: &mut self.flipscreen,
                    irq_mask: &mut self.irq_mask,
                };
                let mut done = 0u32;
                let mut dummy_firq = false;
                while done < main_step {
                    done = done.saturating_add(step_m6809_hold(
                        &mut self.main_cpu,
                        &mut bus,
                        &mut self.main_hold_irq,
                        &mut dummy_firq,
                    ));
                }
            }

            // Step Z80 audio/IO CPU
            self.z80_cyc_acc += u64::from(MEGAZONE_AUDIO_CLOCK);
            let z80_step = self.z80_cyc_acc / sr;
            self.z80_cyc_acc %= sr;
            if z80_step > 0 {
                let target = self.audio_cpu.cycles().saturating_add(z80_step);
                let mut bus = MegaZoneAudioBus {
                    audio_rom: &self.audio_rom,
                    sharedram: &mut self.sharedram,
                    ay: &mut self.ay,
                    ay_addr: &mut self.ay_addr,
                    filters: &mut self.filters,
                    i8039_irq: &mut self.i8039_irq,
                    i8039_status: self.i8039_status,
                    soundlatch: &mut self.soundlatch,
                    irq_pending: &mut self.z80_irq_pending,
                    in0,
                    in1,
                    in2,
                    dsw1,
                    dsw2,
                };
                self.audio_cpu.run(&mut bus, target);
            }

            // Step I8039 DAC CPU
            self.dac_cyc_acc += u64::from(MEGAZONE_DAC_MCYCLE_HZ);
            let dac_step = self.dac_cyc_acc / sr;
            self.dac_cyc_acc %= sr;
            if dac_step > 0 {
                let target = self.dac_cpu.cycles().saturating_add(dac_step);
                let mut bus = MegaZoneDacBus {
                    dac_rom: &self.dac_rom,
                    soundlatch: self.soundlatch,
                    dac_val: &mut self.dac_val,
                    i8039_irq: &mut self.i8039_irq,
                    i8039_status: &mut self.i8039_status,
                };
                self.dac_cpu.run(&mut bus, target);
            }

            // Step AY-3-8910
            self.ay_clk_acc += u64::from(MEGAZONE_AY_CLOCK);
            let ay_step = (self.ay_clk_acc / sr) as u32;
            self.ay_clk_acc %= sr;
            if ay_step > 0 {
                self.ay.clock_many(ay_step);
            }

            if render_audio {
                let mut ay_sum = 0.0f32;
                for ch in 0..3 {
                    let raw = ay8910_channel_f32(&self.ay, ch);
                    ay_sum += self.filters[ch].step(raw);
                }
                let ay_ac = self.ay_dc.step(ay_sum) * 0.30 * SSG as f32;
                let dac_ac =
                    self.dac_dc.step((f32::from(self.dac_val) - 128.0) * route(0.25, DAC) as f32);
                self.audio_buf.push((ay_ac + dac_ac).clamp(-32767.0, 32767.0) as i16);
            }
        }

        if render_video {
            self.render_video();
        }
        if render_audio {
            self.mixer.begin_frame(self.audio_buf.len());
            self.mixer.mix_mono(&self.audio_buf, 256);
            let _ = self.mixer.finish_frame(false);
        } else {
            self.mixer.begin_frame(0);
            let _ = self.mixer.finish_frame(false);
        }
    }

    fn reset(&mut self) {
        self.videoram0.fill(0);
        self.videoram1.fill(0);
        self.colorram0.fill(0);
        self.colorram1.fill(0);
        self.spriteram.fill(0);
        self.sharedram.fill(0);
        self.scrollx = 0;
        self.scrolly = 0;
        self.flipscreen = false;
        self.irq_mask = false;
        self.main_hold_irq = false;
        self.z80_irq_pending = false;
        self.i8039_irq = false;
        self.i8039_status = 0;
        self.soundlatch = 0;
        self.dac_val = 0x80;
        self.ay_addr = 0;
        self.ay = Ym2149::ay38910();
        for f in &mut self.filters {
            f.reset();
        }
        self.ay_dc.reset();
        self.dac_dc.reset();
        self.main_cyc_acc = 0;
        self.z80_cyc_acc = 0;
        self.dac_cyc_acc = 0;
        self.ay_clk_acc = 0;
        self.sample_frac = 0.0;
        self.mixer.reset();

        self.main_cpu = Konami1Cpu::new(true, 0x0000);
        let mut bus = MegaZoneMainBus {
            main_rom: &self.main_rom,
            videoram0: &mut self.videoram0,
            videoram1: &mut self.videoram1,
            colorram0: &mut self.colorram0,
            colorram1: &mut self.colorram1,
            spriteram: &mut self.spriteram,
            sharedram: &mut self.sharedram,
            scrollx: &mut self.scrollx,
            scrolly: &mut self.scrolly,
            flipscreen: &mut self.flipscreen,
            irq_mask: &mut self.irq_mask,
        };
        self.main_cpu.reset(&mut bus);
        self.audio_cpu.reset();
        self.dac_cpu = Mcs48Cpu::new(Mcs48Model::I8049);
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
        io.section(*b"MGZN", 1, |io, _| {
            self.main_cpu.state(io);
            self.audio_cpu.state(io);
            self.dac_cpu.state(io);
            self.ay.state(io);
            self.ay_addr.state(io);
            for f in &mut self.filters {
                f.state(io);
            }
            self.ay_dc.state(io);
            self.dac_dc.state(io);
            self.dac_val.state(io);
            self.videoram0.state(io);
            self.videoram1.state(io);
            self.colorram0.state(io);
            self.colorram1.state(io);
            self.spriteram.state(io);
            self.sharedram.state(io);
            self.scrollx.state(io);
            self.scrolly.state(io);
            self.flipscreen.state(io);
            self.irq_mask.state(io);
            self.main_hold_irq.state(io);
            self.z80_irq_pending.state(io);
            self.i8039_irq.state(io);
            self.i8039_status.state(io);
            self.soundlatch.state(io);
            self.main_cyc_acc.state(io);
            self.z80_cyc_acc.state(io);
            self.dac_cyc_acc.state(io);
            self.ay_clk_acc.state(io);
            self.sample_frac.state(io);
            self.mixer.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.sharedram)
    }
}

// ===========================================================================
// 2. Pandora's Palace (`pandoras`)
//    Audited source: MAME `src/mame/konami/pandoras.cpp`
// ===========================================================================

const PANDORAS_WIDTH: u32 = 256;
const PANDORAS_HEIGHT: u32 = 224;
const PANDORAS_REFRESH_HZ: f64 = 60.0;
const PANDORAS_MAIN_CLOCK: u32 = 18_432_000 / 6; // 3.072 MHz (CPU A & CPU B)
const PANDORAS_AUDIO_CLOCK: u32 = 14_318_181 / 8; // 1.789772 MHz (Z80 & AY-3-8910)
const PANDORAS_MCU_MCYCLE_HZ: u32 = 14_318_181 / 2 / 15; // 477.273 kHz

/// Konami Pandora's Palace (GX328, 1984) arcade board driver.
struct PandorasDriver {
    desc: &'static RomSetDesc,
    config: DriverConfig,
    main_rom: Vec<u8>,
    sub_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    mcu_rom: Vec<u8>,
    tiles: GfxSheet,
    sprites: GfxSheet,
    palette: Palette,
    sprite_clut: [u8; 0x100],
    tile_clut: [u8; 0x100],
    // CPUs & sound chips
    main_cpu: Konami1Cpu,
    sub_cpu: Konami1Cpu,
    audio_cpu: Z80Cpu,
    mcu: Mcs48Cpu,
    ay: Ym2149,
    ay_addr: u8,
    ay_dc: DcBlocker,
    dac_dc: DcBlocker,
    dac_val: u8,
    // Memory
    spriteram: [u8; 0x1000],
    colorram: [u8; 0x400],
    videoram: [u8; 0x400],
    shared_ab: [u8; 0x800],
    audio_ram: [u8; 0x400],
    // Latches & interrupt lines
    scrolly: u8,
    flipscreen: bool,
    irq_enable_a: bool,
    irq_enable_b: bool,
    sub_in_reset: bool,
    sub_reset_pulse: bool,
    clear_irq_a: bool,
    clear_irq_b: bool,
    firq_old_a: u8,
    firq_old_b: u8,
    hold_firq_a: bool,
    hold_firq_b: bool,
    z80_irq_pending: bool,
    mcu_irq: bool,
    i8039_status: u8,
    soundlatch: u8,
    soundlatch2: u8,
    // Timing accumulators
    cpu_cyc_acc: u64,
    z80_cyc_acc: u64,
    mcu_cyc_acc: u64,
    ay_clk_acc: u64,
    sample_frac: f64,
    // Output buffers
    fb: Framebuffer,
    mixer: AudioMixer,
    audio_buf: Vec<i16>,
}

struct PandorasLatchState<'a> {
    irq_enable_a: &'a mut bool,
    irq_enable_b: &'a mut bool,
    clear_irq_a: &'a mut bool,
    clear_irq_b: &'a mut bool,
    flipscreen: &'a mut bool,
    sub_in_reset: &'a mut bool,
    sub_reset_pulse: &'a mut bool,
}

impl PandorasLatchState<'_> {
    fn write_ls259(&mut self, offset: u16, val: u8) {
        let bit = (val & 1) != 0;
        match offset & 7 {
            0 => {
                *self.irq_enable_a = bit;
                if !bit {
                    *self.clear_irq_a = true;
                }
            }
            5 => *self.flipscreen = bit,
            6 => {
                *self.irq_enable_b = bit;
                if !bit {
                    *self.clear_irq_b = true;
                }
            }
            7 => {
                let next_reset = !bit;
                if *self.sub_in_reset && !next_reset {
                    *self.sub_reset_pulse = true;
                }
                *self.sub_in_reset = next_reset;
            }
            _ => {}
        }
    }
}

struct PandorasMasterBus<'a> {
    main_rom: &'a [u8],
    spriteram: &'a mut [u8; 0x1000],
    colorram: &'a mut [u8; 0x400],
    videoram: &'a mut [u8; 0x400],
    shared_ab: &'a mut [u8; 0x800],
    scrolly: &'a mut u8,
    z80_irq_pending: &'a mut bool,
    soundlatch: &'a mut u8,
    firq_old_b: &'a mut u8,
    hold_firq_b: &'a mut bool,
    latch: PandorasLatchState<'a>,
}

impl M6809Bus for PandorasMasterBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x0FFF => self.spriteram[usize::from(addr)],
            0x1000..=0x13FF => self.colorram[usize::from(addr & 0x3FF)],
            0x1400..=0x17FF => self.videoram[usize::from(addr & 0x3FF)],
            0x4000..=0x5FFF | 0x8000..=0xFFFF => {
                self.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF)
            }
            0x6000..=0x67FF => self.shared_ab[usize::from(addr & 0x7FF)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x0FFF => self.spriteram[usize::from(addr)] = val,
            0x1000..=0x13FF => self.colorram[usize::from(addr & 0x3FF)] = val,
            0x1400..=0x17FF => self.videoram[usize::from(addr & 0x3FF)] = val,
            0x1800..=0x1807 => self.latch.write_ls259(addr, val),
            0x1A00 => *self.scrolly = val,
            0x1C00 => *self.z80_irq_pending = true,
            0x1E00 => *self.soundlatch = val,
            0x2000 => {
                if *self.firq_old_b == 0 && val != 0 {
                    *self.hold_firq_b = true;
                }
                *self.firq_old_b = val;
            }
            0x2001 => {} // Watchdog reset
            0x6000..=0x67FF => self.shared_ab[usize::from(addr & 0x7FF)] = val,
            _ => {}
        }
    }
}

struct PandorasSlaveBus<'a> {
    sub_rom: &'a [u8],
    spriteram: &'a mut [u8; 0x1000],
    colorram: &'a mut [u8; 0x400],
    videoram: &'a mut [u8; 0x400],
    shared_ab: &'a mut [u8; 0x800],
    firq_old_a: &'a mut u8,
    hold_firq_a: &'a mut bool,
    latch: PandorasLatchState<'a>,
    system: u8,
    p1: u8,
    p2: u8,
    dsw1: u8,
    dsw2: u8,
    dsw3: u8,
}

impl M6809Bus for PandorasSlaveBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x0FFF => self.spriteram[usize::from(addr)],
            0x1000..=0x13FF => self.colorram[usize::from(addr & 0x3FF)],
            0x1400..=0x17FF => self.videoram[usize::from(addr & 0x3FF)],
            0x1800 => self.dsw1,
            0x1A00 => self.system,
            0x1A01 => self.p1,
            0x1A02 => self.p2,
            0x1A03 => self.dsw3,
            0x1C00 => self.dsw2,
            0x1E00 => 0xFF,
            0xC000..=0xC7FF => self.shared_ab[usize::from(addr & 0x7FF)],
            0xE000..=0xFFFF => self.sub_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x0FFF => self.spriteram[usize::from(addr)] = val,
            0x1000..=0x13FF => self.colorram[usize::from(addr & 0x3FF)] = val,
            0x1400..=0x17FF => self.videoram[usize::from(addr & 0x3FF)] = val,
            0x1800..=0x1807 => self.latch.write_ls259(addr, val),
            0x8000 => {} // Watchdog reset
            0xA000 => {
                if *self.firq_old_a == 0 && val != 0 {
                    *self.hold_firq_a = true;
                }
                *self.firq_old_a = val;
            }
            0xC000..=0xC7FF => self.shared_ab[usize::from(addr & 0x7FF)] = val,
            _ => {}
        }
    }
}

struct PandorasAudioBus<'a> {
    audio_rom: &'a [u8],
    audio_ram: &'a mut [u8; 0x400],
    ay: &'a mut Ym2149,
    ay_addr: &'a mut u8,
    soundlatch: u8,
    soundlatch2: &'a mut u8,
    mcu_irq: &'a mut bool,
    i8039_status: u8,
    irq_pending: &'a mut bool,
}

impl Z80Bus for PandorasAudioBus<'_> {
    fn read(&mut self, address: u16, at: u64) -> u8 {
        match address {
            0x0000..=0x1FFF => self.audio_rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0x2000..=0x23FF => self.audio_ram[usize::from(address & 0x3FF)],
            0x4000 => self.soundlatch,
            0x6001 => {
                self.ay.set_port_a(self.i8039_status);
                self.ay.set_port_b(((at / 512) & 0x0F) as u8);
                self.ay.read(*self.ay_addr)
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0x2000..=0x23FF => self.audio_ram[usize::from(address & 0x3FF)] = value,
            0x6000 => *self.ay_addr = value & 0x0F,
            0x6002 => self.ay.write(*self.ay_addr, value),
            0x8000 => *self.mcu_irq = true,
            0xA000 => *self.soundlatch2 = value,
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
        *self.irq_pending
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        *self.irq_pending = false;
        0xFF
    }
}

struct PandorasMcuBus<'a> {
    mcu_rom: &'a [u8],
    soundlatch2: u8,
    dac_val: &'a mut u8,
    mcu_irq: &'a mut bool,
    i8039_status: &'a mut u8,
}

impl Mcs48Bus for PandorasMcuBus<'_> {
    fn program(&mut self, address: u16, _at: u64) -> u8 {
        self.mcu_rom.get(usize::from(address & 0xFFF)).copied().unwrap_or(0xFF)
    }

    fn read_external(&mut self, _address: u8, _at: u64) -> u8 {
        self.soundlatch2
    }

    fn bus_input(&mut self, _at: u64) -> u8 {
        self.soundlatch2
    }

    fn output(&mut self, port: u8, value: u8, _at: u64) {
        if port == 1 {
            *self.dac_val = value;
        } else if port == 2 {
            if (value & 0x80) == 0 {
                *self.mcu_irq = false;
            }
            *self.i8039_status = (value >> 5) & 1;
        }
    }

    fn int(&mut self, _at: u64) -> bool {
        *self.mcu_irq
    }
}

fn create_pandoras(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let main_rom = load_region_padded(rom_set, "maincpu", 0x10000);
    let sub_rom = load_region_padded(rom_set, "sub", 0x10000);
    let audio_rom = load_region_padded(rom_set, "audiocpu", 0x2000);
    let mcu_rom = load_region_padded(rom_set, "mcu", 0x1000);
    let sprite_rom = load_region_padded(rom_set, "sprites", 0x6000);
    let tile_rom = load_region_padded(rom_set, "tiles", 0x4000);
    let proms = load_region_padded(rom_set, "proms", 0x220);

    let palette = decode_konami_rgb332_prom(&proms[0..0x20]);
    let mut sprite_clut = [0u8; 0x100];
    let mut tile_clut = [0u8; 0x100];
    for ((s, t), (&ps, &pt)) in sprite_clut
        .iter_mut()
        .zip(tile_clut.iter_mut())
        .zip(proms[0x20..0x120].iter().zip(&proms[0x120..0x220]))
    {
        *s = ps & 0x0F;
        *t = (pt & 0x0F) | 0x10;
    }

    let sprite_planes = [0, 1, 2, 3];
    let sprite_xoff = [
        15 * 4,
        14 * 4,
        13 * 4,
        12 * 4,
        11 * 4,
        10 * 4,
        9 * 4,
        8 * 4,
        7 * 4,
        6 * 4,
        5 * 4,
        4 * 4,
        3 * 4,
        2 * 4,
        4,
        0,
    ];
    let sprite_yoff = [
        15 * 64,
        14 * 64,
        13 * 64,
        12 * 64,
        11 * 64,
        10 * 64,
        9 * 64,
        8 * 64,
        7 * 64,
        6 * 64,
        5 * 64,
        4 * 64,
        3 * 64,
        2 * 64,
        64,
        0,
    ];
    let sprites = GfxSheet::decode(
        &sprite_rom,
        &GfxLayout {
            start_byte: 0,
            width: 16,
            height: 16,
            count: sprite_rom.len() / 128,
            planes: &sprite_planes,
            xoffset: &sprite_xoff,
            yoffset: &sprite_yoff,
            charincrement: 1024,
        },
    );
    let tiles = GfxSheet::decode_8x8x4_packed_msb(&tile_rom);

    let mut drv = PandorasDriver {
        desc: rom_set.desc,
        config: *config,
        main_rom,
        sub_rom,
        audio_rom,
        mcu_rom,
        tiles,
        sprites,
        palette,
        sprite_clut,
        tile_clut,
        main_cpu: Konami1Cpu::new(false, 0x0000),
        sub_cpu: Konami1Cpu::new(false, 0x0000),
        audio_cpu: crate::z80::power_on(),
        mcu: Mcs48Cpu::new(Mcs48Model::I8049),
        ay: Ym2149::ay38910(),
        ay_addr: 0,
        ay_dc: DcBlocker::new(),
        dac_dc: DcBlocker::new(),
        dac_val: 0x80,
        spriteram: [0; 0x1000],
        colorram: [0; 0x400],
        videoram: [0; 0x400],
        shared_ab: [0; 0x800],
        audio_ram: [0; 0x400],
        scrolly: 0,
        flipscreen: false,
        irq_enable_a: false,
        irq_enable_b: false,
        sub_in_reset: true,
        sub_reset_pulse: false,
        clear_irq_a: false,
        clear_irq_b: false,
        firq_old_a: 0,
        firq_old_b: 0,
        hold_firq_a: false,
        hold_firq_b: false,
        z80_irq_pending: false,
        mcu_irq: false,
        i8039_status: 0,
        soundlatch: 0,
        soundlatch2: 0,
        cpu_cyc_acc: 0,
        z80_cyc_acc: 0,
        mcu_cyc_acc: 0,
        ay_clk_acc: 0,
        sample_frac: 0.0,
        fb: Framebuffer::new(PANDORAS_WIDTH, PANDORAS_HEIGHT),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        audio_buf: Vec::with_capacity(1024),
    };
    drv.reset();
    Ok(Box::new(drv))
}

impl PandorasDriver {
    fn apply_pending_irq_clears(&mut self) {
        if self.clear_irq_a {
            self.clear_irq_a = false;
            self.main_cpu.set_irq(false);
        }
        if self.clear_irq_b {
            self.clear_irq_b = false;
            self.sub_cpu.set_irq(false);
        }
    }

    fn draw_tilemap_category(&mut self, category: u8) {
        let scrolly = usize::from(self.scrolly);
        let flip = self.flipscreen;
        for fy in 0..PANDORAS_HEIGHT as usize {
            let my = fy + 16;
            let uy = if flip { 255 - my } else { my };
            let src_y = (uy + scrolly) & 0xFF;
            let tile_y = src_y >> 3;
            let fine_y = src_y & 7;
            for mx in 0..PANDORAS_WIDTH as usize {
                let ux = if flip { 255 - mx } else { mx };
                let tile_x = ux >> 3;
                let fine_x = ux & 7;
                let idx = tile_y * 32 + tile_x;
                let attr = self.colorram[idx];
                if ((attr >> 5) & 1) != category {
                    continue;
                }
                let code = usize::from(self.videoram[idx]) + (usize::from(attr & 0x10) << 4);
                let clut_base = usize::from(attr & 0x0F) << 4;
                let flipx = (attr & 0x40) != 0;
                let flipy = (attr & 0x80) != 0;
                let tx = if flipx { 7 - fine_x } else { fine_x };
                let ty = if flipy { 7 - fine_y } else { fine_y };
                let pen = usize::from(self.tiles.pixel(code, tx, ty));
                let pal_idx = usize::from(self.tile_clut[clut_base + pen]);
                plot_pixel(&mut self.fb, mx as i32, fy as i32, self.palette.get(pal_idx));
            }
        }
    }

    fn render_video(&mut self) {
        self.fb.clear([0, 0, 0, 0xFF]);
        // Layer 0 category 1 (behind sprites)
        self.draw_tilemap_category(1);

        // Sprites from &spriteram[0x800..0x900]
        for offs in (0..0x100).step_by(4) {
            let base = 0x800 + offs;
            let sx = i32::from(self.spriteram[base + 1]);
            let sy = 240 - i32::from(self.spriteram[base]);
            let code = usize::from(self.spriteram[base + 2]);
            let attr = self.spriteram[base + 3];
            let clut_base = usize::from(attr & 0x0F) << 4;
            let flipx = (attr & 0x40) == 0;
            let flipy = (attr & 0x80) == 0;
            for py in 0..16 {
                let fy = sy + py as i32 - 16;
                if !(0..PANDORAS_HEIGHT as i32).contains(&fy) {
                    continue;
                }
                let ty = if flipy { 15 - py } else { py };
                for px in 0..16 {
                    let fx = sx + px as i32;
                    if !(0..PANDORAS_WIDTH as i32).contains(&fx) {
                        continue;
                    }
                    let tx = if flipx { 15 - px } else { px };
                    let pen = usize::from(self.sprites.pixel(code, tx, ty));
                    let clut_val = self.sprite_clut[clut_base + pen];
                    if clut_val != 0 {
                        plot_pixel(&mut self.fb, fx, fy, self.palette.get(usize::from(clut_val)));
                    }
                }
            }
        }

        // Layer 0 category 0 (in front of sprites)
        self.draw_tilemap_category(0);
    }
}

impl ArcadeDriver for PandorasDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Dual MC6809E @ 3.07 MHz, Z80 @ 1.79 MHz, I8039 @ 7.16 MHz, AY-3-8910 + 8-bit DAC"
            .to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let system = konami_system_port(input);
        let p1 = konami_player_port(input, 0, 1, false);
        let p2 = konami_player_port(input, 1, 1, false);
        let dsw1 = if self.config.free_play { 0xF0 } else { 0xFF };
        let dsw2 = apply_difficulty_dsw(0x5B, self.config.difficulty);
        let dsw3 = 0xFFu8;

        let sample_count = samples_for_frame(PANDORAS_REFRESH_HZ, &mut self.sample_frac);
        let vblank_sample = (sample_count * 240) / 256;
        let cpu_hz = u64::from(scale_cycles(PANDORAS_MAIN_CLOCK, self.config.cpu_speed_percent));
        let sr = u64::from(DEFAULT_SAMPLE_RATE);

        self.audio_buf.clear();
        for s in 0..sample_count {
            if s == vblank_sample {
                if self.irq_enable_a {
                    self.main_cpu.set_irq(true);
                }
                if self.irq_enable_b {
                    self.sub_cpu.set_irq(true);
                }
            }

            // Step CPU A & CPU B interleaved
            self.cpu_cyc_acc += cpu_hz;
            let cpu_step = (self.cpu_cyc_acc / sr) as u32;
            self.cpu_cyc_acc %= sr;
            if cpu_step > 0 {
                // Master CPU A
                {
                    let mut bus = PandorasMasterBus {
                        main_rom: &self.main_rom,
                        spriteram: &mut self.spriteram,
                        colorram: &mut self.colorram,
                        videoram: &mut self.videoram,
                        shared_ab: &mut self.shared_ab,
                        scrolly: &mut self.scrolly,
                        z80_irq_pending: &mut self.z80_irq_pending,
                        soundlatch: &mut self.soundlatch,
                        firq_old_b: &mut self.firq_old_b,
                        hold_firq_b: &mut self.hold_firq_b,
                        latch: PandorasLatchState {
                            irq_enable_a: &mut self.irq_enable_a,
                            irq_enable_b: &mut self.irq_enable_b,
                            clear_irq_a: &mut self.clear_irq_a,
                            clear_irq_b: &mut self.clear_irq_b,
                            flipscreen: &mut self.flipscreen,
                            sub_in_reset: &mut self.sub_in_reset,
                            sub_reset_pulse: &mut self.sub_reset_pulse,
                        },
                    };
                    let mut done = 0u32;
                    let mut dummy_irq = false;
                    while done < cpu_step {
                        done = done.saturating_add(step_m6809_hold(
                            &mut self.main_cpu,
                            &mut bus,
                            &mut dummy_irq,
                            &mut self.hold_firq_a,
                        ));
                        if *bus.latch.clear_irq_a {
                            *bus.latch.clear_irq_a = false;
                            self.main_cpu.set_irq(false);
                        }
                        if *bus.latch.clear_irq_b {
                            *bus.latch.clear_irq_b = false;
                            self.sub_cpu.set_irq(false);
                        }
                    }
                }
                self.apply_pending_irq_clears();

                // Check if Sub CPU B was just released from reset
                if self.sub_reset_pulse {
                    self.sub_reset_pulse = false;
                    self.sub_cpu = Konami1Cpu::new(false, 0x0000);
                    self.hold_firq_b = false;
                    let mut sbus = PandorasSlaveBus {
                        sub_rom: &self.sub_rom,
                        spriteram: &mut self.spriteram,
                        colorram: &mut self.colorram,
                        videoram: &mut self.videoram,
                        shared_ab: &mut self.shared_ab,
                        firq_old_a: &mut self.firq_old_a,
                        hold_firq_a: &mut self.hold_firq_a,
                        latch: PandorasLatchState {
                            irq_enable_a: &mut self.irq_enable_a,
                            irq_enable_b: &mut self.irq_enable_b,
                            clear_irq_a: &mut self.clear_irq_a,
                            clear_irq_b: &mut self.clear_irq_b,
                            flipscreen: &mut self.flipscreen,
                            sub_in_reset: &mut self.sub_in_reset,
                            sub_reset_pulse: &mut self.sub_reset_pulse,
                        },
                        system,
                        p1,
                        p2,
                        dsw1,
                        dsw2,
                        dsw3,
                    };
                    self.sub_cpu.reset(&mut sbus);
                }

                // Slave CPU B (runs only when not held in reset by LS259 Q7)
                if !self.sub_in_reset {
                    {
                        let mut sbus = PandorasSlaveBus {
                            sub_rom: &self.sub_rom,
                            spriteram: &mut self.spriteram,
                            colorram: &mut self.colorram,
                            videoram: &mut self.videoram,
                            shared_ab: &mut self.shared_ab,
                            firq_old_a: &mut self.firq_old_a,
                            hold_firq_a: &mut self.hold_firq_a,
                            latch: PandorasLatchState {
                                irq_enable_a: &mut self.irq_enable_a,
                                irq_enable_b: &mut self.irq_enable_b,
                                clear_irq_a: &mut self.clear_irq_a,
                                clear_irq_b: &mut self.clear_irq_b,
                                flipscreen: &mut self.flipscreen,
                                sub_in_reset: &mut self.sub_in_reset,
                                sub_reset_pulse: &mut self.sub_reset_pulse,
                            },
                            system,
                            p1,
                            p2,
                            dsw1,
                            dsw2,
                            dsw3,
                        };
                        let mut done = 0u32;
                        let mut dummy_irq = false;
                        while done < cpu_step {
                            done = done.saturating_add(step_m6809_hold(
                                &mut self.sub_cpu,
                                &mut sbus,
                                &mut dummy_irq,
                                &mut self.hold_firq_b,
                            ));
                            if *sbus.latch.clear_irq_a {
                                *sbus.latch.clear_irq_a = false;
                                self.main_cpu.set_irq(false);
                            }
                            if *sbus.latch.clear_irq_b {
                                *sbus.latch.clear_irq_b = false;
                                self.sub_cpu.set_irq(false);
                            }
                        }
                    }
                    self.apply_pending_irq_clears();
                }
            }

            // Step Audio Z80
            self.z80_cyc_acc += u64::from(PANDORAS_AUDIO_CLOCK);
            let z80_step = self.z80_cyc_acc / sr;
            self.z80_cyc_acc %= sr;
            if z80_step > 0 {
                let target = self.audio_cpu.cycles().saturating_add(z80_step);
                let mut bus = PandorasAudioBus {
                    audio_rom: &self.audio_rom,
                    audio_ram: &mut self.audio_ram,
                    ay: &mut self.ay,
                    ay_addr: &mut self.ay_addr,
                    soundlatch: self.soundlatch,
                    soundlatch2: &mut self.soundlatch2,
                    mcu_irq: &mut self.mcu_irq,
                    i8039_status: self.i8039_status,
                    irq_pending: &mut self.z80_irq_pending,
                };
                self.audio_cpu.run(&mut bus, target);
            }

            // Step I8039 MCU
            self.mcu_cyc_acc += u64::from(PANDORAS_MCU_MCYCLE_HZ);
            let mcu_step = self.mcu_cyc_acc / sr;
            self.mcu_cyc_acc %= sr;
            if mcu_step > 0 {
                let target = self.mcu.cycles().saturating_add(mcu_step);
                let mut bus = PandorasMcuBus {
                    mcu_rom: &self.mcu_rom,
                    soundlatch2: self.soundlatch2,
                    dac_val: &mut self.dac_val,
                    mcu_irq: &mut self.mcu_irq,
                    i8039_status: &mut self.i8039_status,
                };
                self.mcu.run(&mut bus, target);
            }

            // Step AY-3-8910
            self.ay_clk_acc += u64::from(PANDORAS_AUDIO_CLOCK);
            let ay_step = (self.ay_clk_acc / sr) as u32;
            self.ay_clk_acc %= sr;
            if ay_step > 0 {
                self.ay.clock_many(ay_step);
            }

            if render_audio {
                let ay_raw = ay8910_channel_f32(&self.ay, 0)
                    + ay8910_channel_f32(&self.ay, 1)
                    + ay8910_channel_f32(&self.ay, 2);
                let ay_ac = self.ay_dc.step(ay_raw) * 0.40 * SSG as f32;
                let dac_ac =
                    self.dac_dc.step((f32::from(self.dac_val) - 128.0) * route(0.12, DAC) as f32);
                self.audio_buf.push((ay_ac + dac_ac).clamp(-32767.0, 32767.0) as i16);
            }
        }

        if render_video {
            self.render_video();
        }
        if render_audio {
            self.mixer.begin_frame(self.audio_buf.len());
            self.mixer.mix_mono(&self.audio_buf, 256);
            let _ = self.mixer.finish_frame(false);
        } else {
            self.mixer.begin_frame(0);
            let _ = self.mixer.finish_frame(false);
        }
    }

    fn reset(&mut self) {
        self.spriteram.fill(0);
        self.colorram.fill(0);
        self.videoram.fill(0);
        self.shared_ab.fill(0);
        self.audio_ram.fill(0);
        self.scrolly = 0;
        self.flipscreen = false;
        self.irq_enable_a = false;
        self.irq_enable_b = false;
        self.sub_in_reset = true;
        self.sub_reset_pulse = false;
        self.clear_irq_a = false;
        self.clear_irq_b = false;
        self.firq_old_a = 0;
        self.firq_old_b = 0;
        self.hold_firq_a = false;
        self.hold_firq_b = false;
        self.z80_irq_pending = false;
        self.mcu_irq = false;
        self.i8039_status = 0;
        self.soundlatch = 0;
        self.soundlatch2 = 0;
        self.ay_addr = 0;
        self.ay = Ym2149::ay38910();
        self.ay_dc.reset();
        self.dac_dc.reset();
        self.dac_val = 0x80;
        self.cpu_cyc_acc = 0;
        self.z80_cyc_acc = 0;
        self.mcu_cyc_acc = 0;
        self.ay_clk_acc = 0;
        self.sample_frac = 0.0;
        self.mixer.reset();

        self.main_cpu = Konami1Cpu::new(false, 0x0000);
        self.sub_cpu = Konami1Cpu::new(false, 0x0000);
        {
            let mut bus = PandorasMasterBus {
                main_rom: &self.main_rom,
                spriteram: &mut self.spriteram,
                colorram: &mut self.colorram,
                videoram: &mut self.videoram,
                shared_ab: &mut self.shared_ab,
                scrolly: &mut self.scrolly,
                z80_irq_pending: &mut self.z80_irq_pending,
                soundlatch: &mut self.soundlatch,
                firq_old_b: &mut self.firq_old_b,
                hold_firq_b: &mut self.hold_firq_b,
                latch: PandorasLatchState {
                    irq_enable_a: &mut self.irq_enable_a,
                    irq_enable_b: &mut self.irq_enable_b,
                    clear_irq_a: &mut self.clear_irq_a,
                    clear_irq_b: &mut self.clear_irq_b,
                    flipscreen: &mut self.flipscreen,
                    sub_in_reset: &mut self.sub_in_reset,
                    sub_reset_pulse: &mut self.sub_reset_pulse,
                },
            };
            self.main_cpu.reset(&mut bus);
        }
        {
            let mut sbus = PandorasSlaveBus {
                sub_rom: &self.sub_rom,
                spriteram: &mut self.spriteram,
                colorram: &mut self.colorram,
                videoram: &mut self.videoram,
                shared_ab: &mut self.shared_ab,
                firq_old_a: &mut self.firq_old_a,
                hold_firq_a: &mut self.hold_firq_a,
                latch: PandorasLatchState {
                    irq_enable_a: &mut self.irq_enable_a,
                    irq_enable_b: &mut self.irq_enable_b,
                    clear_irq_a: &mut self.clear_irq_a,
                    clear_irq_b: &mut self.clear_irq_b,
                    flipscreen: &mut self.flipscreen,
                    sub_in_reset: &mut self.sub_in_reset,
                    sub_reset_pulse: &mut self.sub_reset_pulse,
                },
                system: 0xFF,
                p1: 0xFF,
                p2: 0xFF,
                dsw1: 0xFF,
                dsw2: 0x5B,
                dsw3: 0xFF,
            };
            self.sub_cpu.reset(&mut sbus);
        }
        self.audio_cpu.reset();
        self.mcu = Mcs48Cpu::new(Mcs48Model::I8049);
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
        io.section(*b"PAND", 1, |io, _| {
            self.main_cpu.state(io);
            self.sub_cpu.state(io);
            self.audio_cpu.state(io);
            self.mcu.state(io);
            self.ay.state(io);
            self.ay_addr.state(io);
            self.ay_dc.state(io);
            self.dac_dc.state(io);
            self.dac_val.state(io);
            self.spriteram.state(io);
            self.colorram.state(io);
            self.videoram.state(io);
            self.shared_ab.state(io);
            self.audio_ram.state(io);
            self.scrolly.state(io);
            self.flipscreen.state(io);
            self.irq_enable_a.state(io);
            self.irq_enable_b.state(io);
            self.sub_in_reset.state(io);
            self.sub_reset_pulse.state(io);
            self.clear_irq_a.state(io);
            self.clear_irq_b.state(io);
            self.firq_old_a.state(io);
            self.firq_old_b.state(io);
            self.hold_firq_a.state(io);
            self.hold_firq_b.state(io);
            self.z80_irq_pending.state(io);
            self.mcu_irq.state(io);
            self.i8039_status.state(io);
            self.soundlatch.state(io);
            self.soundlatch2.state(io);
            self.cpu_cyc_acc.state(io);
            self.z80_cyc_acc.state(io);
            self.mcu_cyc_acc.state(io);
            self.ay_clk_acc.state(io);
            self.sample_frac.state(io);
            self.mixer.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.shared_ab)
    }
}

// ===========================================================================
// 3. Time Pilot '84 (`tp84`, `tp84a`, `tp84b`)
//    Audited source: MAME `src/mame/konami/tp84.cpp`
// ===========================================================================

const TP84_WIDTH: u32 = 256;
const TP84_HEIGHT: u32 = 224;
const TP84_REFRESH_HZ: f64 = 60.0;
const TP84_MAIN_CLOCK: u32 = 18_432_000 / 12; // 1.536 MHz (CPU 1 & Sub CPU)
const TP84_AUDIO_CLOCK: u32 = 14_318_181 / 4; // 3.579545 MHz
const TP84_SN_CLOCK: u32 = 14_318_181 / 8; // 1.789772 MHz

/// Konami Time Pilot '84 (GX388, 1984) arcade board driver.
struct Tp84Driver {
    desc: &'static RomSetDesc,
    config: DriverConfig,
    is_tp84b: bool,
    is_tp84a: bool,
    main_rom: Vec<u8>,
    sub_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    tiles: GfxSheet,
    sprites: GfxSheet,
    palette: Palette,
    char_clut: [u8; 0x100],
    sprite_clut: [u8; 0x100],
    // CPUs & audio
    main_cpu: Konami1Cpu,
    sub_cpu: Konami1Cpu,
    audio_cpu: Z80Cpu,
    sn: [Sn76489; 3],
    sn_clock_pos: u64,
    // Memory
    bg_videoram: [u8; 0x400],
    fg_videoram: [u8; 0x400],
    bg_colorram: [u8; 0x400],
    fg_colorram: [u8; 0x400],
    sharedram: [u8; 0x800],
    sub_ram: [u8; 0x800], // 0x67A0..=0x67FF = spriteram (0x7A0..0x800)
    audio_ram: [u8; 0x400],
    // Video & interrupt registers
    palette_bank: u8,
    scroll_x: u8,
    scroll_y: u8,
    flipscreen_x: bool,
    flipscreen_y: bool,
    irq_enable: bool,
    sub_irq_mask: bool,
    clear_main_irq: bool,
    clear_sub_irq: bool,
    z80_irq_pending: bool,
    soundlatch: u8,
    current_vpos: u8,
    // Timing accumulators
    cpu_cyc_acc: u64,
    z80_cyc_acc: u64,
    sn_clk_acc: u64,
    sample_frac: f64,
    // Output buffers
    fb: Framebuffer,
    mixer: AudioMixer,
}

struct Tp84MainBus<'a> {
    is_tp84b: bool,
    main_rom: &'a [u8],
    bg_videoram: &'a mut [u8; 0x400],
    fg_videoram: &'a mut [u8; 0x400],
    bg_colorram: &'a mut [u8; 0x400],
    fg_colorram: &'a mut [u8; 0x400],
    sharedram: &'a mut [u8; 0x800],
    palette_bank: &'a mut u8,
    scroll_x: &'a mut u8,
    scroll_y: &'a mut u8,
    flipscreen_x: &'a mut bool,
    flipscreen_y: &'a mut bool,
    irq_enable: &'a mut bool,
    clear_main_irq: &'a mut bool,
    z80_irq_pending: &'a mut bool,
    soundlatch: &'a mut u8,
    system: u8,
    p1: u8,
    p2: u8,
    dsw1: u8,
    dsw2: u8,
}

impl Tp84MainBus<'_> {
    fn write_ls259(&mut self, offset: u16, val: u8) {
        let bit = (val & 1) != 0;
        match offset & 7 {
            0 => {
                *self.irq_enable = bit;
                if !bit {
                    *self.clear_main_irq = true;
                }
            }
            4 => *self.flipscreen_x = bit,
            5 => *self.flipscreen_y = bit,
            _ => {}
        }
    }
}

impl M6809Bus for Tp84MainBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        if self.is_tp84b {
            match addr {
                0x0000..=0x03FF => self.bg_videoram[usize::from(addr & 0x3FF)],
                0x0400..=0x07FF => self.fg_videoram[usize::from(addr & 0x3FF)],
                0x0800..=0x0BFF => self.bg_colorram[usize::from(addr & 0x3FF)],
                0x0C00..=0x0FFF => self.fg_colorram[usize::from(addr & 0x3FF)],
                0x1000..=0x17FF => self.sharedram[usize::from(addr & 0x7FF)],
                0x1A00 => self.system,
                0x1A20 => self.p1,
                0x1A40 => self.p2,
                0x1A60 => self.dsw1,
                0x1C00 => self.dsw2,
                0x8000..=0xFFFF => self.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
                _ => 0xFF,
            }
        } else {
            match addr {
                0x2800 => self.system,
                0x2820 => self.p1,
                0x2840 => self.p2,
                0x2860 => self.dsw1,
                0x3000 => self.dsw2,
                0x4000..=0x43FF => self.bg_videoram[usize::from(addr & 0x3FF)],
                0x4400..=0x47FF => self.fg_videoram[usize::from(addr & 0x3FF)],
                0x4800..=0x4BFF => self.bg_colorram[usize::from(addr & 0x3FF)],
                0x4C00..=0x4FFF => self.fg_colorram[usize::from(addr & 0x3FF)],
                0x5000..=0x57FF => self.sharedram[usize::from(addr & 0x7FF)],
                0x8000..=0xFFFF => self.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
                _ => 0xFF,
            }
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        if self.is_tp84b {
            match addr {
                0x0000..=0x03FF => self.bg_videoram[usize::from(addr & 0x3FF)] = val,
                0x0400..=0x07FF => self.fg_videoram[usize::from(addr & 0x3FF)] = val,
                0x0800..=0x0BFF => self.bg_colorram[usize::from(addr & 0x3FF)] = val,
                0x0C00..=0x0FFF => self.fg_colorram[usize::from(addr & 0x3FF)] = val,
                0x1000..=0x17FF => self.sharedram[usize::from(addr & 0x7FF)] = val,
                0x1800 => {} // Watchdog
                0x1A00 => *self.palette_bank = val,
                0x1C00..=0x1C07 => self.write_ls259(addr, val),
                0x1E00 => *self.z80_irq_pending = true,
                0x1E80 => *self.soundlatch = val,
                0x1F00 => *self.scroll_x = val,
                0x1F80 => *self.scroll_y = val,
                _ => {}
            }
        } else {
            match addr {
                0x2000 => {} // Watchdog
                0x2800 => *self.palette_bank = val,
                0x3000..=0x3007 => self.write_ls259(addr, val),
                0x3800 => *self.z80_irq_pending = true,
                0x3A00 => *self.soundlatch = val,
                0x3C00 => *self.scroll_x = val,
                0x3E00 => *self.scroll_y = val,
                0x4000..=0x43FF => self.bg_videoram[usize::from(addr & 0x3FF)] = val,
                0x4400..=0x47FF => self.fg_videoram[usize::from(addr & 0x3FF)] = val,
                0x4800..=0x4BFF => self.bg_colorram[usize::from(addr & 0x3FF)] = val,
                0x4C00..=0x4FFF => self.fg_colorram[usize::from(addr & 0x3FF)] = val,
                0x5000..=0x57FF => self.sharedram[usize::from(addr & 0x7FF)] = val,
                _ => {}
            }
        }
    }
}

struct Tp84SubBus<'a> {
    sub_rom: &'a [u8],
    sub_ram: &'a mut [u8; 0x800],
    sharedram: &'a mut [u8; 0x800],
    sub_irq_mask: &'a mut bool,
    clear_sub_irq: &'a mut bool,
    vpos: u8,
}

impl M6809Bus for Tp84SubBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x2000 => self.vpos,
            0x6000..=0x67FF => self.sub_ram[usize::from(addr & 0x7FF)],
            0x8000..=0x87FF => self.sharedram[usize::from(addr & 0x7FF)],
            0xE000..=0xFFFF => self.sub_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x4000 => {
                let enable = (val & 1) != 0;
                *self.sub_irq_mask = enable;
                if !enable {
                    *self.clear_sub_irq = true;
                }
            }
            0x6000..=0x67FF => self.sub_ram[usize::from(addr & 0x7FF)] = val,
            0x8000..=0x87FF => self.sharedram[usize::from(addr & 0x7FF)] = val,
            _ => {}
        }
    }
}

struct Tp84AudioBus<'a> {
    audio_rom: &'a [u8],
    audio_ram: &'a mut [u8; 0x400],
    sn: &'a mut [Sn76489; 3],
    sn_clock_pos: u64,
    soundlatch: u8,
    irq_pending: &'a mut bool,
}

impl Z80Bus for Tp84AudioBus<'_> {
    fn read(&mut self, address: u16, at: u64) -> u8 {
        match address {
            0x0000..=0x3FFF => self.audio_rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0x4000..=0x43FF => self.audio_ram[usize::from(address & 0x3FF)],
            0x6000 => self.soundlatch,
            0x8000 => ((at / 1024) & 0x0F) as u8,
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0x4000..=0x43FF => self.audio_ram[usize::from(address & 0x3FF)] = value,
            0xA000..=0xA1FF | 0xC000 => {}
            0xC001 => {
                let _ = self.sn[0].write(value, self.sn_clock_pos);
            }
            0xC003 => {
                let _ = self.sn[1].write(value, self.sn_clock_pos);
            }
            0xC004 => {
                let _ = self.sn[2].write(value, self.sn_clock_pos);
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
        *self.irq_pending
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        *self.irq_pending = false;
        0xFF
    }
}

fn create_tp84(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let main_rom = load_region_padded(rom_set, "cpu1", 0x10000);
    let sub_rom = load_region_padded(rom_set, "sub", 0x10000);
    let audio_rom = load_region_padded(rom_set, "audiocpu", 0x4000);
    let tile_rom = load_region_padded(rom_set, "tiles", 0x4000);
    let sprite_rom = load_region_padded(rom_set, "sprites", 0x8000);
    let proms = load_region_padded(rom_set, "proms", 0x500);

    let palette = decode_konami_rgb444_3prom(&proms[0..0x300], 256);
    let mut char_clut = [0u8; 0x100];
    let mut sprite_clut = [0u8; 0x100];
    for ((c, s), (&pc, &ps)) in char_clut
        .iter_mut()
        .zip(sprite_clut.iter_mut())
        .zip(proms[0x300..0x400].iter().zip(&proms[0x400..0x500]))
    {
        *c = pc & 0x0F;
        *s = ps & 0x0F;
    }

    let char_planes = [4, 0];
    let char_xoff = [0, 1, 2, 3, 64, 65, 66, 67];
    let char_yoff = [0, 8, 16, 24, 32, 40, 48, 56];
    let tiles = GfxSheet::decode(
        &tile_rom,
        &GfxLayout {
            start_byte: 0,
            width: 8,
            height: 8,
            count: tile_rom.len() / 16,
            planes: &char_planes,
            xoffset: &char_xoff,
            yoffset: &char_yoff,
            charincrement: 128,
        },
    );

    let half_bits = (sprite_rom.len() / 2) * 8;
    let sprite_planes = [half_bits + 4, half_bits, 4, 0];
    let sprite_xoff = [0, 1, 2, 3, 64, 65, 66, 67, 128, 129, 130, 131, 192, 193, 194, 195];
    let sprite_yoff = [0, 8, 16, 24, 32, 40, 48, 56, 256, 264, 272, 280, 288, 296, 304, 312];
    let sprites = GfxSheet::decode(
        &sprite_rom,
        &GfxLayout {
            start_byte: 0,
            width: 16,
            height: 16,
            count: 256,
            planes: &sprite_planes,
            xoffset: &sprite_xoff,
            yoffset: &sprite_yoff,
            charincrement: 512,
        },
    );

    let is_tp84b = rom_set.desc.shortname.eq_ignore_ascii_case("tp84b");
    let is_tp84a = rom_set.desc.shortname.eq_ignore_ascii_case("tp84a");

    let mut drv = Tp84Driver {
        desc: rom_set.desc,
        config: *config,
        is_tp84b,
        is_tp84a,
        main_rom,
        sub_rom,
        audio_rom,
        tiles,
        sprites,
        palette,
        char_clut,
        sprite_clut,
        main_cpu: Konami1Cpu::new(false, 0x0000),
        sub_cpu: Konami1Cpu::new(false, 0x0000),
        audio_cpu: crate::z80::power_on(),
        sn: [Sn76489::new(SnKind::Ti), Sn76489::new(SnKind::Ti), Sn76489::new(SnKind::Ti)],
        sn_clock_pos: 0,
        bg_videoram: [0; 0x400],
        fg_videoram: [0; 0x400],
        bg_colorram: [0; 0x400],
        fg_colorram: [0; 0x400],
        sharedram: [0; 0x800],
        sub_ram: [0; 0x800],
        audio_ram: [0; 0x400],
        palette_bank: 0,
        scroll_x: 0,
        scroll_y: 0,
        flipscreen_x: false,
        flipscreen_y: false,
        irq_enable: false,
        sub_irq_mask: false,
        clear_main_irq: false,
        clear_sub_irq: false,
        z80_irq_pending: false,
        soundlatch: 0,
        current_vpos: 0,
        cpu_cyc_acc: 0,
        z80_cyc_acc: 0,
        sn_clk_acc: 0,
        sample_frac: 0.0,
        fb: Framebuffer::new(TP84_WIDTH, TP84_HEIGHT),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
    };
    drv.reset();
    Ok(Box::new(drv))
}

impl Tp84Driver {
    fn render_scanline(&mut self, my: usize) {
        let fy = my - 16;
        let pb = self.palette_bank;
        let pb_hi = usize::from(pb & 0x07) << 4;
        let pb_char_hi = usize::from(pb & 0x18) << 3;
        let flipx = self.flipscreen_x;
        let flipy = self.flipscreen_y;
        let uy = if flipy { 255 - my } else { my };
        let bg_sy = (uy + usize::from(self.scroll_y)) & 0xFF;
        let bg_ty = bg_sy >> 3;
        let bg_fine_y = bg_sy & 7;
        let scroll_x = usize::from(self.scroll_x);

        // 1. Background tilemap row
        for mx in 0..TP84_WIDTH as usize {
            let ux = if flipx { 255 - mx } else { mx };
            let bg_sx = (ux + scroll_x) & 0xFF;
            let idx = bg_ty * 32 + (bg_sx >> 3);
            let attr = self.bg_colorram[idx];
            let code = (usize::from(attr & 0x30) << 4) | usize::from(self.bg_videoram[idx]);
            let tx = if (attr & 0x40) != 0 { 7 - (bg_sx & 7) } else { bg_sx & 7 };
            let ty = if (attr & 0x80) != 0 { 7 - bg_fine_y } else { bg_fine_y };
            let pen = usize::from(self.tiles.pixel(code, tx, ty));
            let clut_idx = pb_char_hi | (usize::from(attr & 0x0F) << 2) | (pen & 3);
            let pal_idx = 0x80 | pb_hi | usize::from(self.char_clut[clut_idx]);
            plot_pixel(&mut self.fb, mx as i32, fy as i32, self.palette.get(pal_idx));
        }

        // 2. Sprites overlapping scanline `my` (spriteram is sub_ram[0x7A0..0x800], reverse order)
        let sr = &self.sub_ram[0x7A0..0x800];
        for offs in (0..0x60).step_by(4).rev() {
            let sy = 240 - i32::from(sr[offs + 3]);
            let rel_y = my as i32 - sy;
            if !(0..16).contains(&rel_y) {
                continue;
            }
            let sx = i32::from(sr[offs]);
            let code = usize::from(sr[offs + 1]);
            let attr = sr[offs + 2];
            let color_lo = usize::from(attr & 0x0F) << 4;
            let sflipx = (attr & 0x40) == 0;
            let sflipy = (attr & 0x80) != 0;
            let ty = if sflipy { 15 - rel_y as usize } else { rel_y as usize };
            for px in 0..16 {
                let fx = sx + px as i32;
                if !(0..TP84_WIDTH as i32).contains(&fx) {
                    continue;
                }
                let tx = if sflipx { 15 - px } else { px };
                let pen = usize::from(self.sprites.pixel(code, tx, ty));
                let clut_val = self.sprite_clut[color_lo | pen];
                if clut_val != 0 {
                    let pal_idx = pb_hi | usize::from(clut_val);
                    plot_pixel(&mut self.fb, fx, fy as i32, self.palette.get(pal_idx));
                }
            }
        }

        // 3. Foreground status bars: left 16px (0..16) and right 16px (240..256)
        let fg_ty = uy >> 3;
        let fg_fine_y = uy & 7;
        for mx in (0..16usize).chain(240..256usize) {
            let ux = if flipx { 255 - mx } else { mx };
            let idx = fg_ty * 32 + (ux >> 3);
            let attr = self.fg_colorram[idx];
            let code = (usize::from(attr & 0x30) << 4) | usize::from(self.fg_videoram[idx]);
            let tx = if (attr & 0x40) != 0 { 7 - (ux & 7) } else { ux & 7 };
            let ty = if (attr & 0x80) != 0 { 7 - fg_fine_y } else { fg_fine_y };
            let pen = usize::from(self.tiles.pixel(code, tx, ty));
            let clut_idx = pb_char_hi | (usize::from(attr & 0x0F) << 2) | (pen & 3);
            let pal_idx = 0x80 | pb_hi | usize::from(self.char_clut[clut_idx]);
            plot_pixel(&mut self.fb, mx as i32, fy as i32, self.palette.get(pal_idx));
        }
    }
}

impl ArcadeDriver for Tp84Driver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Dual MC6809E @ 1.54 MHz, Z80 @ 3.58 MHz, 3x SN76489A @ 1.79 MHz".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let system = konami_system_port(input);
        let p1 = konami_player_port(input, 0, 2, false);
        let p2 = konami_player_port(input, 1, 2, false);
        let dsw1 = if self.config.free_play { 0xF0 } else { 0xFF };
        let base_dsw2 = if self.is_tp84a { 0x33 } else { 0x32 };
        let dsw2 = apply_difficulty_dsw(base_dsw2, self.config.difficulty);

        let sample_count = samples_for_frame(TP84_REFRESH_HZ, &mut self.sample_frac);
        let cpu_hz = u64::from(scale_cycles(TP84_MAIN_CLOCK, self.config.cpu_speed_percent));
        let sr = u64::from(DEFAULT_SAMPLE_RATE);

        // Execute 256 scanlines so Sub CPU sees accurate beam vpos and mid-screen sprite writes.
        for line in 0..256usize {
            self.current_vpos = line as u8;
            if line == 240 {
                if self.irq_enable {
                    self.main_cpu.set_irq(true);
                }
                if self.sub_irq_mask {
                    self.sub_cpu.set_irq(true);
                }
            }

            // 60 Hz * 256 lines = 15360 lines/sec
            self.cpu_cyc_acc += cpu_hz;
            let cpu_step = (self.cpu_cyc_acc / 15_360) as u32;
            self.cpu_cyc_acc %= 15_360;
            if cpu_step > 0 {
                // Step main CPU and sub CPU in 2 interleaved sub-slices per scanline
                let half = (cpu_step / 2).max(1);
                let mut rem = cpu_step;
                while rem > 0 {
                    let slice = rem.min(half);
                    rem -= slice;
                    {
                        let mut mbus = Tp84MainBus {
                            is_tp84b: self.is_tp84b,
                            main_rom: &self.main_rom,
                            bg_videoram: &mut self.bg_videoram,
                            fg_videoram: &mut self.fg_videoram,
                            bg_colorram: &mut self.bg_colorram,
                            fg_colorram: &mut self.fg_colorram,
                            sharedram: &mut self.sharedram,
                            palette_bank: &mut self.palette_bank,
                            scroll_x: &mut self.scroll_x,
                            scroll_y: &mut self.scroll_y,
                            flipscreen_x: &mut self.flipscreen_x,
                            flipscreen_y: &mut self.flipscreen_y,
                            irq_enable: &mut self.irq_enable,
                            clear_main_irq: &mut self.clear_main_irq,
                            z80_irq_pending: &mut self.z80_irq_pending,
                            soundlatch: &mut self.soundlatch,
                            system,
                            p1,
                            p2,
                            dsw1,
                            dsw2,
                        };
                        let mut done = 0u32;
                        while done < slice {
                            done = done.saturating_add(self.main_cpu.step(&mut mbus));
                            if *mbus.clear_main_irq {
                                *mbus.clear_main_irq = false;
                                self.main_cpu.set_irq(false);
                            }
                        }
                    }
                    {
                        let mut sbus = Tp84SubBus {
                            sub_rom: &self.sub_rom,
                            sub_ram: &mut self.sub_ram,
                            sharedram: &mut self.sharedram,
                            sub_irq_mask: &mut self.sub_irq_mask,
                            clear_sub_irq: &mut self.clear_sub_irq,
                            vpos: self.current_vpos,
                        };
                        let mut done = 0u32;
                        while done < slice {
                            done = done.saturating_add(self.sub_cpu.step(&mut sbus));
                            if *sbus.clear_sub_irq {
                                *sbus.clear_sub_irq = false;
                                self.sub_cpu.set_irq(false);
                            }
                        }
                    }
                }
            }

            if render_video && (16..240).contains(&line) {
                self.render_scanline(line);
            }

            // Step Z80 + SN76489 clocks for audio samples falling in this scanline
            let s0 = (line * sample_count) / 256;
            let s1 = ((line + 1) * sample_count) / 256;
            for _ in s0..s1 {
                self.sn_clk_acc += u64::from(TP84_SN_CLOCK);
                let sn_step = self.sn_clk_acc / sr;
                self.sn_clk_acc %= sr;
                self.sn_clock_pos = self.sn_clock_pos.saturating_add(sn_step);

                self.z80_cyc_acc += u64::from(TP84_AUDIO_CLOCK);
                let z80_step = self.z80_cyc_acc / sr;
                self.z80_cyc_acc %= sr;
                if z80_step > 0 {
                    let target = self.audio_cpu.cycles().saturating_add(z80_step);
                    let mut abus = Tp84AudioBus {
                        audio_rom: &self.audio_rom,
                        audio_ram: &mut self.audio_ram,
                        sn: &mut self.sn,
                        sn_clock_pos: self.sn_clock_pos,
                        soundlatch: self.soundlatch,
                        irq_pending: &mut self.z80_irq_pending,
                    };
                    self.audio_cpu.run(&mut abus, target);
                }
            }
        }

        for chip in &mut self.sn {
            chip.run_to(self.sn_clock_pos);
        }
        if render_audio {
            self.mixer.begin_frame(sample_count);
            for chip in &self.sn {
                self.mixer.mix_resampled_stereo(chip.samples(), route(0.75, SN76489));
            }
            let _ = self.mixer.finish_frame(false);
        } else {
            self.mixer.begin_frame(0);
            let _ = self.mixer.finish_frame(false);
        }
        for chip in &mut self.sn {
            chip.clear();
        }
    }

    fn reset(&mut self) {
        self.bg_videoram.fill(0);
        self.fg_videoram.fill(0);
        self.bg_colorram.fill(0);
        self.fg_colorram.fill(0);
        self.sharedram.fill(0);
        self.sub_ram.fill(0);
        self.audio_ram.fill(0);
        self.palette_bank = 0;
        self.scroll_x = 0;
        self.scroll_y = 0;
        self.flipscreen_x = false;
        self.flipscreen_y = false;
        self.irq_enable = false;
        self.sub_irq_mask = false;
        self.clear_main_irq = false;
        self.clear_sub_irq = false;
        self.z80_irq_pending = false;
        self.soundlatch = 0;
        self.current_vpos = 0;
        self.sn = [Sn76489::new(SnKind::Ti), Sn76489::new(SnKind::Ti), Sn76489::new(SnKind::Ti)];
        self.sn_clock_pos = 0;
        self.cpu_cyc_acc = 0;
        self.z80_cyc_acc = 0;
        self.sn_clk_acc = 0;
        self.sample_frac = 0.0;
        self.mixer.reset();

        self.main_cpu = Konami1Cpu::new(false, 0x0000);
        self.sub_cpu = Konami1Cpu::new(false, 0x0000);
        {
            let mut mbus = Tp84MainBus {
                is_tp84b: self.is_tp84b,
                main_rom: &self.main_rom,
                bg_videoram: &mut self.bg_videoram,
                fg_videoram: &mut self.fg_videoram,
                bg_colorram: &mut self.bg_colorram,
                fg_colorram: &mut self.fg_colorram,
                sharedram: &mut self.sharedram,
                palette_bank: &mut self.palette_bank,
                scroll_x: &mut self.scroll_x,
                scroll_y: &mut self.scroll_y,
                flipscreen_x: &mut self.flipscreen_x,
                flipscreen_y: &mut self.flipscreen_y,
                irq_enable: &mut self.irq_enable,
                clear_main_irq: &mut self.clear_main_irq,
                z80_irq_pending: &mut self.z80_irq_pending,
                soundlatch: &mut self.soundlatch,
                system: 0xFF,
                p1: 0xFF,
                p2: 0xFF,
                dsw1: 0xFF,
                dsw2: 0x32,
            };
            self.main_cpu.reset(&mut mbus);
        }
        {
            let mut sbus = Tp84SubBus {
                sub_rom: &self.sub_rom,
                sub_ram: &mut self.sub_ram,
                sharedram: &mut self.sharedram,
                sub_irq_mask: &mut self.sub_irq_mask,
                clear_sub_irq: &mut self.clear_sub_irq,
                vpos: 0,
            };
            self.sub_cpu.reset(&mut sbus);
        }
        self.audio_cpu.reset();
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
        io.section(*b"TP84", 1, |io, _| {
            self.main_cpu.state(io);
            self.sub_cpu.state(io);
            self.audio_cpu.state(io);
            for chip in &mut self.sn {
                chip.state(io);
            }
            self.sn_clock_pos.state(io);
            self.bg_videoram.state(io);
            self.fg_videoram.state(io);
            self.bg_colorram.state(io);
            self.fg_colorram.state(io);
            self.sharedram.state(io);
            self.sub_ram.state(io);
            self.audio_ram.state(io);
            self.palette_bank.state(io);
            self.scroll_x.state(io);
            self.scroll_y.state(io);
            self.flipscreen_x.state(io);
            self.flipscreen_y.state(io);
            self.irq_enable.state(io);
            self.sub_irq_mask.state(io);
            self.clear_main_irq.state(io);
            self.clear_sub_irq.state(io);
            self.z80_irq_pending.state(io);
            self.soundlatch.state(io);
            self.current_vpos.state(io);
            self.cpu_cyc_acc.state(io);
            self.z80_cyc_acc.state(io);
            self.sn_clk_acc.state(io);
            self.sample_frac.state(io);
            self.mixer.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.sharedram)
    }
}

// ===========================================================================
// 4. Circus Charlie (`circusc`, `circusc2`, `circusc3`, `circusc4`, `circuscc`, `circusce`)
//    Audited source: MAME `src/mame/konami/circusc.cpp`
// ===========================================================================

const CIRCUSC_WIDTH: u32 = 256;
const CIRCUSC_HEIGHT: u32 = 224;
const CIRCUSC_REFRESH_HZ: f64 = 18_432_000.0 / 3.0 / (384.0 * 264.0);
const CIRCUSC_MAIN_CLOCK: u32 = 18_432_000 / 12; // 1.536 MHz
const CIRCUSC_AUDIO_CLOCK: u32 = 14_318_181 / 4; // 3.579545 MHz
const CIRCUSC_SN_CLOCK: u32 = 14_318_181 / 8; // 1.789772 MHz

/// Konami Circus Charlie (GX380, 1984) arcade board driver.
struct CircuscDriver {
    desc: &'static RomSetDesc,
    config: DriverConfig,
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    tiles: GfxSheet,
    sprites: GfxSheet,
    palette: Palette,
    char_clut: [u8; 0x100],
    sprite_clut: [u8; 0x100],
    // CPUs & audio
    main_cpu: Konami1Cpu,
    audio_cpu: Z80Cpu,
    sn: [Sn76489; 2],
    sn_clock_pos: u64,
    sn_latch: u8,
    dac_val: u8,
    dac_dc: DcBlocker,
    // Memory
    ram: [u8; 0x1000],
    colorram: [u8; 0x400],
    videoram: [u8; 0x400],
    spriteram: [u8; 0x200],
    spriteram_buf: [u8; 0x100],
    extra_ram: [u8; 0x600],
    audio_ram: [u8; 0x400],
    // Latches & interrupts
    scroll: u8,
    flipscreen: bool,
    spritebank: bool,
    irq_mask: bool,
    clear_main_irq: bool,
    z80_irq_pending: bool,
    soundlatch: u8,
    // Timing accumulators
    main_cyc_acc: u64,
    z80_cyc_acc: u64,
    sn_clk_acc: u64,
    sample_frac: f64,
    // Output buffers
    fb: Framebuffer,
    mixer: AudioMixer,
    dac_buf: Vec<i16>,
}

struct CircuscMainBus<'a> {
    main_rom: &'a [u8],
    ram: &'a mut [u8; 0x1000],
    colorram: &'a mut [u8; 0x400],
    videoram: &'a mut [u8; 0x400],
    spriteram: &'a mut [u8; 0x200],
    extra_ram: &'a mut [u8; 0x600],
    scroll: &'a mut u8,
    flipscreen: &'a mut bool,
    spritebank: &'a mut bool,
    irq_mask: &'a mut bool,
    clear_main_irq: &'a mut bool,
    z80_irq_pending: &'a mut bool,
    soundlatch: &'a mut u8,
    system: u8,
    p1: u8,
    p2: u8,
    dsw1: u8,
    dsw2: u8,
}

impl M6809Bus for CircuscMainBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x1000..=0x13FF => match addr & 3 {
                0 => self.system,
                1 => self.p1,
                2 => self.p2,
                _ => 0xFF,
            },
            0x1400..=0x17FF => self.dsw1,
            0x1800..=0x1BFF => self.dsw2,
            0x2000..=0x2FFF => self.ram[usize::from(addr & 0xFFF)],
            0x3000..=0x33FF => self.colorram[usize::from(addr & 0x3FF)],
            0x3400..=0x37FF => self.videoram[usize::from(addr & 0x3FF)],
            0x3800..=0x39FF => self.spriteram[usize::from(addr - 0x3800)],
            0x3A00..=0x3FFF => self.extra_ram[usize::from(addr - 0x3A00)],
            0x6000..=0xFFFF => self.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x03FF => {
                let bit = (val & 1) != 0;
                match addr & 7 {
                    0 => *self.flipscreen = bit,
                    1 => {
                        *self.irq_mask = bit;
                        if !bit {
                            *self.clear_main_irq = true;
                        }
                    }
                    5 => *self.spritebank = bit,
                    _ => {}
                }
            }
            0x0400..=0x07FF => {} // Watchdog reset
            0x0800..=0x0BFF => *self.soundlatch = val,
            0x0C00..=0x0FFF => *self.z80_irq_pending = true,
            0x1C00..=0x1FFF => *self.scroll = val,
            0x2000..=0x2FFF => self.ram[usize::from(addr & 0xFFF)] = val,
            0x3000..=0x33FF => self.colorram[usize::from(addr & 0x3FF)] = val,
            0x3400..=0x37FF => self.videoram[usize::from(addr & 0x3FF)] = val,
            0x3800..=0x39FF => self.spriteram[usize::from(addr - 0x3800)] = val,
            0x3A00..=0x3FFF => self.extra_ram[usize::from(addr - 0x3A00)] = val,
            _ => {}
        }
    }
}

struct CircuscAudioBus<'a> {
    audio_rom: &'a [u8],
    audio_ram: &'a mut [u8; 0x400],
    sn: &'a mut [Sn76489; 2],
    sn_clock_pos: u64,
    sn_latch: &'a mut u8,
    dac_val: &'a mut u8,
    soundlatch: u8,
    irq_pending: &'a mut bool,
}

impl Z80Bus for CircuscAudioBus<'_> {
    fn read(&mut self, address: u16, at: u64) -> u8 {
        match address {
            0x0000..=0x3FFF => self.audio_rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0x4000..=0x5FFF => self.audio_ram[usize::from(address & 0x3FF)],
            0x6000..=0x7FFF => self.soundlatch,
            0x8000..=0x9FFF => ((at >> 9) & 0x1E) as u8,
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0x4000..=0x5FFF => self.audio_ram[usize::from(address & 0x3FF)] = value,
            0xA000..=0xBFFF => match address & 7 {
                0 => *self.sn_latch = value,
                1 => {
                    let _ = self.sn[0].write(*self.sn_latch, self.sn_clock_pos);
                }
                2 => {
                    let _ = self.sn[1].write(*self.sn_latch, self.sn_clock_pos);
                }
                3 => *self.dac_val = value,
                _ => {}
            },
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
        *self.irq_pending
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        *self.irq_pending = false;
        0xFF
    }
}

fn create_circusc(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let main_rom = load_region_padded(rom_set, "maincpu", 0x10000);
    let audio_rom = load_region_padded(rom_set, "audiocpu", 0x4000);
    let tile_rom = load_region_padded(rom_set, "tiles", 0x4000);
    let sprite_rom = load_region_padded(rom_set, "sprites", 0xC000);
    let proms = load_region_padded(rom_set, "proms", 0x220);

    let palette = decode_konami_rgb332_prom(&proms[0..0x20]);
    let mut char_clut = [0u8; 0x100];
    let mut sprite_clut = [0u8; 0x100];
    for ((c, s), (&pc, &ps)) in char_clut
        .iter_mut()
        .zip(sprite_clut.iter_mut())
        .zip(proms[0x20..0x120].iter().zip(&proms[0x120..0x220]))
    {
        // Circus Charlie: chars at 0x020 (upper 16 palette entries), sprites at 0x120 (lower 16)
        *c = (pc & 0x0F) + 0x10;
        *s = ps & 0x0F;
    }

    let tiles = GfxSheet::decode_8x8x4_packed_msb(&tile_rom);
    let sprites = GfxSheet::decode_16x16x4_packed_msb(&sprite_rom);

    let mut drv = CircuscDriver {
        desc: rom_set.desc,
        config: *config,
        main_rom,
        audio_rom,
        tiles,
        sprites,
        palette,
        char_clut,
        sprite_clut,
        main_cpu: Konami1Cpu::new(true, 0x0000),
        audio_cpu: crate::z80::power_on(),
        sn: [Sn76489::new(SnKind::Ti), Sn76489::new(SnKind::Ti)],
        sn_clock_pos: 0,
        sn_latch: 0,
        dac_val: 0x80,
        dac_dc: DcBlocker::new(),
        ram: [0; 0x1000],
        colorram: [0; 0x400],
        videoram: [0; 0x400],
        spriteram: [0; 0x200],
        spriteram_buf: [0; 0x100],
        extra_ram: [0; 0x600],
        audio_ram: [0; 0x400],
        scroll: 0,
        flipscreen: false,
        spritebank: false,
        irq_mask: false,
        clear_main_irq: false,
        z80_irq_pending: false,
        soundlatch: 0,
        main_cyc_acc: 0,
        z80_cyc_acc: 0,
        sn_clk_acc: 0,
        sample_frac: 0.0,
        fb: Framebuffer::new(CIRCUSC_WIDTH, CIRCUSC_HEIGHT),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        dac_buf: Vec::with_capacity(1024),
    };
    drv.reset();
    Ok(Box::new(drv))
}

impl CircuscDriver {
    fn draw_tilemap_category(&mut self, category: u8) {
        let scroll = usize::from(self.scroll);
        let flip = self.flipscreen;
        for fy in 0..CIRCUSC_HEIGHT as usize {
            let my = fy + 16;
            let uy = if flip { 255 - my } else { my };
            for mx in 0..CIRCUSC_WIDTH as usize {
                let ux = if flip { 255 - mx } else { mx };
                let col = ux >> 3;
                let fine_x = ux & 7;
                let col_scroll = if col < 10 { 0 } else { scroll };
                let src_y = (uy + col_scroll) & 0xFF;
                let idx = (src_y >> 3) * 32 + col;
                let attr = self.colorram[idx];
                if ((attr >> 4) & 1) != category {
                    continue;
                }
                let code = usize::from(self.videoram[idx]) + (usize::from(attr & 0x20) << 3);
                let clut_base = usize::from(attr & 0x0F) << 4;
                let tx = if (attr & 0x40) != 0 { 7 - fine_x } else { fine_x };
                let ty = if (attr & 0x80) != 0 { 7 - (src_y & 7) } else { src_y & 7 };
                let pen = usize::from(self.tiles.pixel(code, tx, ty));
                let pal_idx = usize::from(self.char_clut[clut_base + pen]);
                plot_pixel(&mut self.fb, mx as i32, fy as i32, self.palette.get(pal_idx));
            }
        }
    }

    fn render_video(&mut self) {
        self.fb.clear(self.palette.get(0));
        self.draw_tilemap_category(1);

        // Sprites from buffered spriteram
        for offs in (0..0x100).step_by(4) {
            let attr = self.spriteram_buf[offs + 1];
            let code = usize::from(self.spriteram_buf[offs]) + (usize::from(attr & 0x20) << 3);
            let clut_base = usize::from(attr & 0x0F) << 4;
            let mut sx = i32::from(self.spriteram_buf[offs + 2]);
            let mut sy = i32::from(self.spriteram_buf[offs + 3]);
            let mut flipx = (attr & 0x40) != 0;
            let mut flipy = (attr & 0x80) != 0;
            if self.flipscreen {
                sx = 240 - sx;
                sy = 240 - sy;
                flipx = !flipx;
                flipy = !flipy;
            }
            for py in 0..16 {
                let fy = sy + py as i32 - 16;
                if !(0..CIRCUSC_HEIGHT as i32).contains(&fy) {
                    continue;
                }
                let ty = if flipy { 15 - py } else { py };
                for px in 0..16 {
                    let fx = sx + px as i32;
                    if !(0..CIRCUSC_WIDTH as i32).contains(&fx) {
                        continue;
                    }
                    let tx = if flipx { 15 - px } else { px };
                    let pen = usize::from(self.sprites.pixel(code, tx, ty));
                    let clut_val = self.sprite_clut[clut_base + pen];
                    if clut_val != 0 {
                        plot_pixel(&mut self.fb, fx, fy, self.palette.get(usize::from(clut_val)));
                    }
                }
            }
        }

        self.draw_tilemap_category(0);
    }
}

impl ArcadeDriver for CircuscDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Konami-1 @ 1.54 MHz, Z80 @ 3.58 MHz, 2x SN76489A @ 1.79 MHz + 8-bit DAC".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let system = konami_system_port(input);
        let p1 = konami_player_port(input, 0, 1, true);
        let p2 = konami_player_port(input, 1, 1, true);
        let dsw1 = if self.config.free_play { 0x00 } else { 0xFF };
        let dsw2 = apply_difficulty_dsw(0x4B, self.config.difficulty);

        let sample_count = samples_for_frame(CIRCUSC_REFRESH_HZ, &mut self.sample_frac);
        let vblank_sample = (sample_count * 240) / 264;
        let main_hz = u64::from(scale_cycles(CIRCUSC_MAIN_CLOCK, self.config.cpu_speed_percent));
        let sr = u64::from(DEFAULT_SAMPLE_RATE);

        self.dac_buf.clear();
        for s in 0..sample_count {
            if s == vblank_sample {
                if render_video {
                    self.render_video();
                }
                if self.irq_mask {
                    self.main_cpu.set_irq(true);
                }
                let src_off = if self.spritebank { 0x100 } else { 0x000 };
                self.spriteram_buf.copy_from_slice(&self.spriteram[src_off..src_off + 0x100]);
            }

            // Step Main Konami-1 CPU
            self.main_cyc_acc += main_hz;
            let main_step = (self.main_cyc_acc / sr) as u32;
            self.main_cyc_acc %= sr;
            if main_step > 0 {
                let mut bus = CircuscMainBus {
                    main_rom: &self.main_rom,
                    ram: &mut self.ram,
                    colorram: &mut self.colorram,
                    videoram: &mut self.videoram,
                    spriteram: &mut self.spriteram,
                    extra_ram: &mut self.extra_ram,
                    scroll: &mut self.scroll,
                    flipscreen: &mut self.flipscreen,
                    spritebank: &mut self.spritebank,
                    irq_mask: &mut self.irq_mask,
                    clear_main_irq: &mut self.clear_main_irq,
                    z80_irq_pending: &mut self.z80_irq_pending,
                    soundlatch: &mut self.soundlatch,
                    system,
                    p1,
                    p2,
                    dsw1,
                    dsw2,
                };
                let mut done = 0u32;
                while done < main_step {
                    done = done.saturating_add(self.main_cpu.step(&mut bus));
                    if *bus.clear_main_irq {
                        *bus.clear_main_irq = false;
                        self.main_cpu.set_irq(false);
                    }
                }
            }

            // Step SN76489 clock & Z80 audio CPU
            self.sn_clk_acc += u64::from(CIRCUSC_SN_CLOCK);
            let sn_step = self.sn_clk_acc / sr;
            self.sn_clk_acc %= sr;
            self.sn_clock_pos = self.sn_clock_pos.saturating_add(sn_step);

            self.z80_cyc_acc += u64::from(CIRCUSC_AUDIO_CLOCK);
            let z80_step = self.z80_cyc_acc / sr;
            self.z80_cyc_acc %= sr;
            if z80_step > 0 {
                let target = self.audio_cpu.cycles().saturating_add(z80_step);
                let mut abus = CircuscAudioBus {
                    audio_rom: &self.audio_rom,
                    audio_ram: &mut self.audio_ram,
                    sn: &mut self.sn,
                    sn_clock_pos: self.sn_clock_pos,
                    sn_latch: &mut self.sn_latch,
                    dac_val: &mut self.dac_val,
                    soundlatch: self.soundlatch,
                    irq_pending: &mut self.z80_irq_pending,
                };
                self.audio_cpu.run(&mut abus, target);
            }

            if render_audio {
                let dac_ac = self.dac_dc.step((f32::from(self.dac_val) - 128.0) * 128.0);
                self.dac_buf.push(dac_ac.clamp(-32767.0, 32767.0) as i16);
            }
        }

        for chip in &mut self.sn {
            chip.run_to(self.sn_clock_pos);
        }
        if render_audio {
            self.mixer.begin_frame(sample_count);
            // What the resistors of MAME's `circusc.cpp` leave of each chip, times its 10.
            self.mixer.mix_resampled_stereo(self.sn[0].samples(), route(2.26, SN76489));
            self.mixer.mix_resampled_stereo(self.sn[1].samples(), route(2.26, SN76489));
            self.mixer.mix_mono(&self.dac_buf, 256);
            let _ = self.mixer.finish_frame(false);
        } else {
            self.mixer.begin_frame(0);
            let _ = self.mixer.finish_frame(false);
        }
        for chip in &mut self.sn {
            chip.clear();
        }
    }

    fn reset(&mut self) {
        self.ram.fill(0);
        self.colorram.fill(0);
        self.videoram.fill(0);
        self.spriteram.fill(0);
        self.spriteram_buf.fill(0);
        self.extra_ram.fill(0);
        self.audio_ram.fill(0);
        self.scroll = 0;
        self.flipscreen = false;
        self.spritebank = false;
        self.irq_mask = false;
        self.clear_main_irq = false;
        self.z80_irq_pending = false;
        self.soundlatch = 0;
        self.sn = [Sn76489::new(SnKind::Ti), Sn76489::new(SnKind::Ti)];
        self.sn_clock_pos = 0;
        self.sn_latch = 0;
        self.dac_val = 0x80;
        self.dac_dc.reset();
        self.main_cyc_acc = 0;
        self.z80_cyc_acc = 0;
        self.sn_clk_acc = 0;
        self.sample_frac = 0.0;
        self.mixer.reset();

        self.main_cpu = Konami1Cpu::new(true, 0x0000);
        let mut bus = CircuscMainBus {
            main_rom: &self.main_rom,
            ram: &mut self.ram,
            colorram: &mut self.colorram,
            videoram: &mut self.videoram,
            spriteram: &mut self.spriteram,
            extra_ram: &mut self.extra_ram,
            scroll: &mut self.scroll,
            flipscreen: &mut self.flipscreen,
            spritebank: &mut self.spritebank,
            irq_mask: &mut self.irq_mask,
            clear_main_irq: &mut self.clear_main_irq,
            z80_irq_pending: &mut self.z80_irq_pending,
            soundlatch: &mut self.soundlatch,
            system: 0xFF,
            p1: 0xFF,
            p2: 0xFF,
            dsw1: 0xFF,
            dsw2: 0x4B,
        };
        self.main_cpu.reset(&mut bus);
        self.audio_cpu.reset();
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
        io.section(*b"CRCC", 1, |io, _| {
            self.main_cpu.state(io);
            self.audio_cpu.state(io);
            self.sn[0].state(io);
            self.sn[1].state(io);
            self.sn_clock_pos.state(io);
            self.sn_latch.state(io);
            self.dac_val.state(io);
            self.dac_dc.state(io);
            self.ram.state(io);
            self.colorram.state(io);
            self.videoram.state(io);
            self.spriteram.state(io);
            self.spriteram_buf.state(io);
            self.extra_ram.state(io);
            self.audio_ram.state(io);
            self.scroll.state(io);
            self.flipscreen.state(io);
            self.spritebank.state(io);
            self.irq_mask.state(io);
            self.clear_main_irq.state(io);
            self.z80_irq_pending.state(io);
            self.soundlatch.state(io);
            self.main_cyc_acc.state(io);
            self.z80_cyc_acc.state(io);
            self.sn_clk_acc.state(io);
            self.sample_frac.state(io);
            self.mixer.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.ram)
    }
}

// ===========================================================================
// 5. Mikie (`mikie`, `mikiej`, `mikiek`, `mikiehs`)
//    Audited source: MAME `src/mame/konami/mikie.cpp`
// ===========================================================================

const MIKIE_WIDTH: u32 = 256;
const MIKIE_HEIGHT: u32 = 224;
const MIKIE_REFRESH_HZ: f64 = 60.59;
const MIKIE_MAIN_CLOCK: u32 = 18_432_000 / 12; // 1.536 MHz
const MIKIE_AUDIO_CLOCK: u32 = 14_318_181 / 4; // 3.579545 MHz
const MIKIE_SN1_CLOCK: u32 = 14_318_181 / 8; // 1.789772 MHz
const MIKIE_SN2_CLOCK: u32 = 14_318_181 / 4; // 3.579545 MHz

/// Konami Mikie (GX469, 1984) arcade board driver.
struct MikieDriver {
    desc: &'static RomSetDesc,
    config: DriverConfig,
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    tiles: GfxSheet,
    sprites: [GfxSheet; 2],
    palette: Palette,
    char_clut: [u8; 0x100],
    sprite_clut: [u8; 0x100],
    // CPUs & audio
    main_cpu: Konami1Cpu,
    audio_cpu: Z80Cpu,
    sn1: Sn76489,
    sn2: Sn76489,
    sn1_clock_pos: u64,
    sn2_clock_pos: u64,
    // Memory
    zp_ram: [u8; 0x100],
    spriteram: [u8; 0x90], // 0x2800..=0x288F (36 sprites)
    work_ram: [u8; 0xF70], // 0x2890..=0x37FF
    colorram: [u8; 0x400],
    videoram: [u8; 0x400],
    audio_ram: [u8; 0x400],
    // Latches & interrupts
    palettebank: u8,
    flipscreen: bool,
    irq_mask: bool,
    clear_main_irq: bool,
    sh_irq_pin: bool,
    z80_irq_pending: bool,
    soundlatch: u8,
    // Timing accumulators
    main_cyc_acc: u64,
    z80_cyc_acc: u64,
    sn1_clk_acc: u64,
    sn2_clk_acc: u64,
    sample_frac: f64,
    // Output buffers
    fb: Framebuffer,
    mixer: AudioMixer,
}

struct MikieMainBus<'a> {
    main_rom: &'a [u8],
    zp_ram: &'a mut [u8; 0x100],
    spriteram: &'a mut [u8; 0x90],
    work_ram: &'a mut [u8; 0xF70],
    colorram: &'a mut [u8; 0x400],
    videoram: &'a mut [u8; 0x400],
    palettebank: &'a mut u8,
    flipscreen: &'a mut bool,
    irq_mask: &'a mut bool,
    clear_main_irq: &'a mut bool,
    sh_irq_pin: &'a mut bool,
    z80_irq_pending: &'a mut bool,
    soundlatch: &'a mut u8,
    system: u8,
    p1: u8,
    p2: u8,
    dsw1: u8,
    dsw2: u8,
    dsw3: u8,
}

impl M6809Bus for MikieMainBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x00FF => self.zp_ram[usize::from(addr)],
            0x2400 => self.system,
            0x2401 => self.p1,
            0x2402 => self.p2,
            0x2403 => self.dsw3,
            0x2500 => self.dsw1,
            0x2501 => self.dsw2,
            0x2800..=0x288F => self.spriteram[usize::from(addr - 0x2800)],
            0x2890..=0x37FF => self.work_ram[usize::from(addr - 0x2890)],
            0x3800..=0x3BFF => self.colorram[usize::from(addr & 0x3FF)],
            0x3C00..=0x3FFF => self.videoram[usize::from(addr & 0x3FF)],
            0x4000..=0xFFFF => self.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x00FF => self.zp_ram[usize::from(addr)] = val,
            0x2000..=0x2007 => {
                let bit = (val & 1) != 0;
                match addr & 7 {
                    2 => {
                        if !*self.sh_irq_pin && bit {
                            *self.z80_irq_pending = true;
                        }
                        *self.sh_irq_pin = bit;
                    }
                    6 => *self.flipscreen = bit,
                    7 => {
                        *self.irq_mask = bit;
                        if !bit {
                            *self.clear_main_irq = true;
                        }
                    }
                    _ => {}
                }
            }
            0x2100 | 0x2300 => {}
            0x2200 => *self.palettebank = val & 0x07,
            0x2400 => *self.soundlatch = val,
            0x2800..=0x288F => self.spriteram[usize::from(addr - 0x2800)] = val,
            0x2890..=0x37FF => self.work_ram[usize::from(addr - 0x2890)] = val,
            0x3800..=0x3BFF => self.colorram[usize::from(addr & 0x3FF)] = val,
            0x3C00..=0x3FFF => self.videoram[usize::from(addr & 0x3FF)] = val,
            _ => {}
        }
    }
}

struct MikieAudioBus<'a> {
    audio_rom: &'a [u8],
    audio_ram: &'a mut [u8; 0x400],
    sn1: &'a mut Sn76489,
    sn2: &'a mut Sn76489,
    sn1_clock_pos: u64,
    sn2_clock_pos: u64,
    soundlatch: u8,
    irq_pending: &'a mut bool,
}

impl Z80Bus for MikieAudioBus<'_> {
    fn read(&mut self, address: u16, at: u64) -> u8 {
        match address {
            0x0000..=0x3FFF => self.audio_rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0x4000..=0x43FF => self.audio_ram[usize::from(address & 0x3FF)],
            0x8003 => self.soundlatch,
            0x8005 => (at / 512) as u8,
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0x4000..=0x43FF => self.audio_ram[usize::from(address & 0x3FF)] = value,
            0x8002 => {
                let _ = self.sn1.write(value, self.sn1_clock_pos);
            }
            0x8004 => {
                let _ = self.sn2.write(value, self.sn2_clock_pos);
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
        *self.irq_pending
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        *self.irq_pending = false;
        0xFF
    }
}

fn create_mikie(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let main_rom = load_region_padded(rom_set, "maincpu", 0x10000);
    let audio_rom = load_region_padded(rom_set, "audiocpu", 0x4000);
    let tile_rom = load_region_padded(rom_set, "tiles", 0x4000);
    let sprite_rom = load_region_padded(rom_set, "sprites", 0x10000);
    let proms = load_region_padded(rom_set, "proms", 0x500);

    let palette = decode_konami_rgb444_3prom(&proms[0..0x300], 256);
    let mut char_clut = [0u8; 0x100];
    let mut sprite_clut = [0u8; 0x100];
    for ((c, s), (&pc, &ps)) in char_clut
        .iter_mut()
        .zip(sprite_clut.iter_mut())
        .zip(proms[0x300..0x400].iter().zip(&proms[0x400..0x500]))
    {
        *c = pc & 0x0F;
        *s = ps & 0x0F;
    }

    let tiles = GfxSheet::decode_8x8x4_packed_msb(&tile_rom);
    let sprite_planes = [0, 4, 256 * 128 * 8, 256 * 128 * 8 + 4];
    let sprite_xoff = [
        32 * 8,
        32 * 8 + 1,
        32 * 8 + 2,
        32 * 8 + 3,
        16 * 8,
        16 * 8 + 1,
        16 * 8 + 2,
        16 * 8 + 3,
        0,
        1,
        2,
        3,
        48 * 8,
        48 * 8 + 1,
        48 * 8 + 2,
        48 * 8 + 3,
    ];
    let sprite_yoff = [
        0,
        16,
        32,
        48,
        64,
        80,
        96,
        112,
        32 * 16,
        33 * 16,
        34 * 16,
        35 * 16,
        36 * 16,
        37 * 16,
        38 * 16,
        39 * 16,
    ];
    let spr_bank0 = GfxSheet::decode(
        &sprite_rom,
        &GfxLayout {
            start_byte: 0,
            width: 16,
            height: 16,
            count: 256,
            planes: &sprite_planes,
            xoffset: &sprite_xoff,
            yoffset: &sprite_yoff,
            charincrement: 128 * 8,
        },
    );
    let spr_bank1 = GfxSheet::decode(
        &sprite_rom,
        &GfxLayout {
            start_byte: 1,
            width: 16,
            height: 16,
            count: 256,
            planes: &sprite_planes,
            xoffset: &sprite_xoff,
            yoffset: &sprite_yoff,
            charincrement: 128 * 8,
        },
    );

    let mut drv = MikieDriver {
        desc: rom_set.desc,
        config: *config,
        main_rom,
        audio_rom,
        tiles,
        sprites: [spr_bank0, spr_bank1],
        palette,
        char_clut,
        sprite_clut,
        main_cpu: Konami1Cpu::new(false, 0x0000),
        audio_cpu: crate::z80::power_on(),
        sn1: Sn76489::new(SnKind::Ti),
        sn2: Sn76489::new(SnKind::Ti),
        sn1_clock_pos: 0,
        sn2_clock_pos: 0,
        zp_ram: [0; 0x100],
        spriteram: [0; 0x90],
        work_ram: [0; 0xF70],
        colorram: [0; 0x400],
        videoram: [0; 0x400],
        audio_ram: [0; 0x400],
        palettebank: 0,
        flipscreen: false,
        irq_mask: false,
        clear_main_irq: false,
        sh_irq_pin: false,
        z80_irq_pending: false,
        soundlatch: 0,
        main_cyc_acc: 0,
        z80_cyc_acc: 0,
        sn1_clk_acc: 0,
        sn2_clk_acc: 0,
        sample_frac: 0.0,
        fb: Framebuffer::new(MIKIE_WIDTH, MIKIE_HEIGHT),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
    };
    drv.reset();
    Ok(Box::new(drv))
}

impl MikieDriver {
    fn draw_tilemap_category(&mut self, category: u8) {
        let bank_base = usize::from(self.palettebank & 0x07) << 5;
        let flip = self.flipscreen;
        for fy in 0..MIKIE_HEIGHT as usize {
            let my = fy + 16;
            let uy = if flip { 255 - my } else { my };
            let tile_y = uy >> 3;
            let fine_y = uy & 7;
            for mx in 0..MIKIE_WIDTH as usize {
                let ux = if flip { 255 - mx } else { mx };
                let idx = tile_y * 32 + (ux >> 3);
                let attr = self.colorram[idx];
                let tile_cat = u8::from((attr & 0x10) != 0);
                if tile_cat != category {
                    continue;
                }
                let code = usize::from(self.videoram[idx]) + (usize::from(attr & 0x20) << 3);
                let clut_base = usize::from(attr & 0x0F) << 4;
                let tx = if (attr & 0x40) != 0 { 7 - (ux & 7) } else { ux & 7 };
                let ty = if (attr & 0x80) != 0 { 7 - fine_y } else { fine_y };
                let pen = usize::from(self.tiles.pixel(code, tx, ty));
                let pal_idx = bank_base | 0x10 | usize::from(self.char_clut[clut_base + pen]);
                plot_pixel(&mut self.fb, mx as i32, fy as i32, self.palette.get(pal_idx));
            }
        }
    }

    fn render_video(&mut self) {
        self.fb.clear([0, 0, 0, 0xFF]);
        self.draw_tilemap_category(0);

        let bank_base = usize::from(self.palettebank & 0x07) << 5;
        for offs in (0..0x90).step_by(4) {
            let b0 = self.spriteram[offs];
            let b1 = self.spriteram[offs + 1];
            let b2 = self.spriteram[offs + 2];
            let b3 = self.spriteram[offs + 3];
            let gfxbank = usize::from((b2 & 0x40) != 0);
            let code = usize::from(b2 & 0x3F)
                + (usize::from(b2 & 0x80) >> 1)
                + (usize::from(b0 & 0x40) << 1);
            let clut_base = usize::from(b0 & 0x0F) << 4;
            let sx = i32::from(b3);
            let mut sy = 244 - i32::from(b1);
            let flipx = (b0 & 0x10) == 0;
            let mut flipy = (b0 & 0x20) != 0;
            if self.flipscreen {
                sy = 242 - sy;
                flipy = !flipy;
            }
            for py in 0..16 {
                let fy = sy + py as i32 - 16;
                if !(0..MIKIE_HEIGHT as i32).contains(&fy) {
                    continue;
                }
                let ty = if flipy { 15 - py } else { py };
                for px in 0..16 {
                    let fx = sx + px as i32;
                    if !(0..MIKIE_WIDTH as i32).contains(&fx) {
                        continue;
                    }
                    let tx = if flipx { 15 - px } else { px };
                    let pen = usize::from(self.sprites[gfxbank].pixel(code, tx, ty));
                    if pen != 0 {
                        let pal_idx = bank_base | usize::from(self.sprite_clut[clut_base + pen]);
                        plot_pixel(&mut self.fb, fx, fy, self.palette.get(pal_idx));
                    }
                }
            }
        }

        self.draw_tilemap_category(1);
    }
}

impl ArcadeDriver for MikieDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "MC6809E @ 1.54 MHz, Z80 @ 3.58 MHz, SN76489A @ 1.79 MHz + SN76489A @ 3.58 MHz".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let system = konami_system_port(input);
        let p1 = konami_player_port(input, 0, 2, false);
        let p2 = konami_player_port(input, 1, 2, false);
        let dsw1 = if self.config.free_play { 0xF0 } else { 0xFF };
        let dsw2 = apply_difficulty_dsw(0x7B, self.config.difficulty);
        let dsw3 = 0xFEu8;

        let sample_count = samples_for_frame(MIKIE_REFRESH_HZ, &mut self.sample_frac);
        let vblank_sample = (sample_count * 240) / 256;
        let main_hz = u64::from(scale_cycles(MIKIE_MAIN_CLOCK, self.config.cpu_speed_percent));
        let sr = u64::from(DEFAULT_SAMPLE_RATE);

        for s in 0..sample_count {
            if s == vblank_sample && self.irq_mask {
                self.main_cpu.set_irq(true);
            }

            self.main_cyc_acc += main_hz;
            let main_step = (self.main_cyc_acc / sr) as u32;
            self.main_cyc_acc %= sr;
            if main_step > 0 {
                let mut bus = MikieMainBus {
                    main_rom: &self.main_rom,
                    zp_ram: &mut self.zp_ram,
                    spriteram: &mut self.spriteram,
                    work_ram: &mut self.work_ram,
                    colorram: &mut self.colorram,
                    videoram: &mut self.videoram,
                    palettebank: &mut self.palettebank,
                    flipscreen: &mut self.flipscreen,
                    irq_mask: &mut self.irq_mask,
                    clear_main_irq: &mut self.clear_main_irq,
                    sh_irq_pin: &mut self.sh_irq_pin,
                    z80_irq_pending: &mut self.z80_irq_pending,
                    soundlatch: &mut self.soundlatch,
                    system,
                    p1,
                    p2,
                    dsw1,
                    dsw2,
                    dsw3,
                };
                let mut done = 0u32;
                while done < main_step {
                    done = done.saturating_add(self.main_cpu.step(&mut bus));
                    if *bus.clear_main_irq {
                        *bus.clear_main_irq = false;
                        self.main_cpu.set_irq(false);
                    }
                }
            }

            self.sn1_clk_acc += u64::from(MIKIE_SN1_CLOCK);
            let sn1_step = self.sn1_clk_acc / sr;
            self.sn1_clk_acc %= sr;
            self.sn1_clock_pos = self.sn1_clock_pos.saturating_add(sn1_step);

            self.sn2_clk_acc += u64::from(MIKIE_SN2_CLOCK);
            let sn2_step = self.sn2_clk_acc / sr;
            self.sn2_clk_acc %= sr;
            self.sn2_clock_pos = self.sn2_clock_pos.saturating_add(sn2_step);

            self.z80_cyc_acc += u64::from(MIKIE_AUDIO_CLOCK);
            let z80_step = self.z80_cyc_acc / sr;
            self.z80_cyc_acc %= sr;
            if z80_step > 0 {
                let target = self.audio_cpu.cycles().saturating_add(z80_step);
                let mut abus = MikieAudioBus {
                    audio_rom: &self.audio_rom,
                    audio_ram: &mut self.audio_ram,
                    sn1: &mut self.sn1,
                    sn2: &mut self.sn2,
                    sn1_clock_pos: self.sn1_clock_pos,
                    sn2_clock_pos: self.sn2_clock_pos,
                    soundlatch: self.soundlatch,
                    irq_pending: &mut self.z80_irq_pending,
                };
                self.audio_cpu.run(&mut abus, target);
            }
        }

        if render_video {
            self.render_video();
        }
        self.sn1.run_to(self.sn1_clock_pos);
        self.sn2.run_to(self.sn2_clock_pos);
        if render_audio {
            self.mixer.begin_frame(sample_count);
            self.mixer.mix_resampled_stereo(self.sn1.samples(), route(0.60, SN76489));
            self.mixer.mix_resampled_stereo(self.sn2.samples(), route(0.60, SN76489));
            let _ = self.mixer.finish_frame(false);
        } else {
            self.mixer.begin_frame(0);
            let _ = self.mixer.finish_frame(false);
        }
        self.sn1.clear();
        self.sn2.clear();
    }

    fn reset(&mut self) {
        self.zp_ram.fill(0);
        self.spriteram.fill(0);
        self.work_ram.fill(0);
        self.colorram.fill(0);
        self.videoram.fill(0);
        self.audio_ram.fill(0);
        self.palettebank = 0;
        self.flipscreen = false;
        self.irq_mask = false;
        self.clear_main_irq = false;
        self.sh_irq_pin = false;
        self.z80_irq_pending = false;
        self.soundlatch = 0;
        self.sn1 = Sn76489::new(SnKind::Ti);
        self.sn2 = Sn76489::new(SnKind::Ti);
        self.sn1_clock_pos = 0;
        self.sn2_clock_pos = 0;
        self.main_cyc_acc = 0;
        self.z80_cyc_acc = 0;
        self.sn1_clk_acc = 0;
        self.sn2_clk_acc = 0;
        self.sample_frac = 0.0;
        self.mixer.reset();

        self.main_cpu = Konami1Cpu::new(false, 0x0000);
        let mut bus = MikieMainBus {
            main_rom: &self.main_rom,
            zp_ram: &mut self.zp_ram,
            spriteram: &mut self.spriteram,
            work_ram: &mut self.work_ram,
            colorram: &mut self.colorram,
            videoram: &mut self.videoram,
            palettebank: &mut self.palettebank,
            flipscreen: &mut self.flipscreen,
            irq_mask: &mut self.irq_mask,
            clear_main_irq: &mut self.clear_main_irq,
            sh_irq_pin: &mut self.sh_irq_pin,
            z80_irq_pending: &mut self.z80_irq_pending,
            soundlatch: &mut self.soundlatch,
            system: 0xFF,
            p1: 0xFF,
            p2: 0xFF,
            dsw1: 0xFF,
            dsw2: 0x7B,
            dsw3: 0xFE,
        };
        self.main_cpu.reset(&mut bus);
        self.audio_cpu.reset();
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
        io.section(*b"MIKI", 1, |io, _| {
            self.main_cpu.state(io);
            self.audio_cpu.state(io);
            self.sn1.state(io);
            self.sn2.state(io);
            self.sn1_clock_pos.state(io);
            self.sn2_clock_pos.state(io);
            self.zp_ram.state(io);
            self.spriteram.state(io);
            self.work_ram.state(io);
            self.colorram.state(io);
            self.videoram.state(io);
            self.audio_ram.state(io);
            self.palettebank.state(io);
            self.flipscreen.state(io);
            self.irq_mask.state(io);
            self.clear_main_irq.state(io);
            self.sh_irq_pin.state(io);
            self.z80_irq_pending.state(io);
            self.soundlatch.state(io);
            self.main_cyc_acc.state(io);
            self.z80_cyc_acc.state(io);
            self.sn1_clk_acc.state(io);
            self.sn2_clk_acc.state(io);
            self.sample_frac.state(io);
            self.mixer.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram)
    }
}

// ===========================================================================
// 6. Super Basketball (`sbasketb`, `sbasketh`, `sbasketg`, `sbaskete`)
//    Audited source: MAME `src/mame/konami/sbasketb.cpp`, `trackfld_a.cpp`
// ===========================================================================

const SBASKETB_WIDTH: u32 = 256;
const SBASKETB_HEIGHT: u32 = 224;
const SBASKETB_REFRESH_HZ: f64 = 60.0;
const SBASKETB_MAIN_CLOCK: u32 = 18_432_000 / 12; // 1.536 MHz
const SBASKETB_AUDIO_CLOCK: u32 = 14_318_181 / 4; // 3.579545 MHz
const SBASKETB_SN_CLOCK: u32 = 14_318_181 / 8; // 1.789772 MHz

/// Konami Super Basketball (GX405, 1984) arcade board driver.
struct SbasketbDriver {
    desc: &'static RomSetDesc,
    config: DriverConfig,
    encrypted: bool,
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    vlm_rom: Vec<u8>,
    tiles: GfxSheet,
    sprites: GfxSheet,
    palette: Palette,
    char_clut: [u8; 0x100],
    sprite_clut: [u8; 0x100],
    // CPUs & audio chips
    main_cpu: Konami1Cpu,
    audio_cpu: Z80Cpu,
    sn: Sn76489,
    sn_clock_pos: u64,
    sn_latch: u8,
    vlm: Vlm5030,
    dac_val: u8,
    dac_dc: DcBlocker,
    // Memory
    ram: [u8; 0x1000],
    colorram: [u8; 0x400],
    videoram: [u8; 0x400],
    spriteram: [u8; 0x200],
    extra_ram: [u8; 0x200],
    audio_ram: [u8; 0x400],
    // Latches & interrupts
    scroll: u8,
    palettebank: u8,
    flipscreen: bool,
    spriteram_select: bool,
    irq_mask: bool,
    main_hold_irq: bool,
    clear_main_irq: bool,
    z80_irq_pending: bool,
    soundlatch: u8,
    // Timing accumulators
    main_cyc_acc: u64,
    z80_cyc_acc: u64,
    sn_clk_acc: u64,
    sample_frac: f64,
    // Output buffers
    fb: Framebuffer,
    mixer: AudioMixer,
    dac_vlm_buf: Vec<i16>,
}

struct SbasketbMainBus<'a> {
    main_rom: &'a [u8],
    ram: &'a mut [u8; 0x1000],
    colorram: &'a mut [u8; 0x400],
    videoram: &'a mut [u8; 0x400],
    spriteram: &'a mut [u8; 0x200],
    extra_ram: &'a mut [u8; 0x200],
    scroll: &'a mut u8,
    palettebank: &'a mut u8,
    flipscreen: &'a mut bool,
    spriteram_select: &'a mut bool,
    irq_mask: &'a mut bool,
    clear_main_irq: &'a mut bool,
    z80_irq_pending: &'a mut bool,
    soundlatch: &'a mut u8,
    system: u8,
    p1: u8,
    p2: u8,
    dsw1: u8,
    dsw2: u8,
}

impl M6809Bus for SbasketbMainBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x2000..=0x2FFF => self.ram[usize::from(addr & 0xFFF)],
            0x3000..=0x33FF => self.colorram[usize::from(addr & 0x3FF)],
            0x3400..=0x37FF => self.videoram[usize::from(addr & 0x3FF)],
            0x3800..=0x39FF => self.spriteram[usize::from(addr - 0x3800)],
            0x3A00..=0x3BFF => self.extra_ram[usize::from(addr - 0x3A00)],
            0x3C10 | 0x3E03 => 0xFF,
            0x3E00 => self.system,
            0x3E01 => self.p1,
            0x3E02 => self.p2,
            0x3E80 => self.dsw2,
            0x3F00 => self.dsw1,
            0x6000..=0xFFFF => self.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x2000..=0x2FFF => self.ram[usize::from(addr & 0xFFF)] = val,
            0x3000..=0x33FF => self.colorram[usize::from(addr & 0x3FF)] = val,
            0x3400..=0x37FF => self.videoram[usize::from(addr & 0x3FF)] = val,
            0x3800..=0x39FF => self.spriteram[usize::from(addr - 0x3800)] = val,
            0x3A00..=0x3BFF => self.extra_ram[usize::from(addr - 0x3A00)] = val,
            0x3C00 => {} // Watchdog reset
            0x3C20 => *self.palettebank = val,
            0x3C80..=0x3C87 => {
                let bit = (val & 1) != 0;
                match addr & 7 {
                    0 => *self.flipscreen = bit,
                    1 => {
                        *self.irq_mask = bit;
                        if !bit {
                            *self.clear_main_irq = true;
                        }
                    }
                    5 => *self.spriteram_select = bit,
                    _ => {}
                }
            }
            0x3D00 => *self.soundlatch = val,
            0x3D80 => *self.z80_irq_pending = true,
            0x3F80 => *self.scroll = val,
            _ => {}
        }
    }
}

struct SbasketbAudioBus<'a> {
    audio_rom: &'a [u8],
    vlm_rom: &'a [u8],
    audio_ram: &'a mut [u8; 0x400],
    sn: &'a mut Sn76489,
    sn_clock_pos: u64,
    sn_latch: &'a mut u8,
    vlm: &'a mut Vlm5030,
    dac_val: &'a mut u8,
    soundlatch: u8,
    irq_pending: &'a mut bool,
}

impl Z80Bus for SbasketbAudioBus<'_> {
    fn read(&mut self, address: u16, at: u64) -> u8 {
        match address {
            0x0000..=0x1FFF => self.audio_rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0x4000..=0x43FF => self.audio_ram[usize::from(address & 0x3FF)],
            0x6000 => self.soundlatch,
            0x8000 => {
                let timer = ((at / 1024) & 0x03) as u8;
                let busy = if !self.vlm_rom.is_empty() && self.vlm.bsy() { 0x04 } else { 0x00 };
                timer | busy
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0x4000..=0x43FF => self.audio_ram[usize::from(address & 0x3FF)] = value,
            0xA000 => self.vlm.write_data(value),
            0xC000..=0xDFFF => {
                self.vlm.set_st((address & 0x0010) != 0, self.vlm_rom);
                self.vlm.set_rst((address & 0x0020) != 0);
            }
            0xE000 => *self.dac_val = value,
            0xE001 => *self.sn_latch = value,
            0xE002 => {
                let _ = self.sn.write(*self.sn_latch, self.sn_clock_pos);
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
        *self.irq_pending
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        *self.irq_pending = false;
        0xFF
    }
}

fn create_sbasketb(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let main_rom = load_region_padded(rom_set, "maincpu", 0x10000);
    let audio_rom = load_region_padded(rom_set, "audiocpu", 0x2000);
    let vlm_rom = load_region_padded(rom_set, "vlm", 0x10000);
    let tile_rom = load_region_padded(rom_set, "tiles", 0x4000);
    let sprite_rom = load_region_padded(rom_set, "sprites", 0xC000);
    let proms = load_region_padded(rom_set, "proms", 0x500);

    let palette = decode_konami_rgb444_3prom(&proms[0..0x300], 256);
    let mut char_clut = [0u8; 0x100];
    let mut sprite_clut = [0u8; 0x100];
    for ((c, s), (&pc, &ps)) in char_clut
        .iter_mut()
        .zip(sprite_clut.iter_mut())
        .zip(proms[0x300..0x400].iter().zip(&proms[0x400..0x500]))
    {
        *c = (pc & 0x0F) | 0xF0;
        *s = ps & 0x0F;
    }

    let tiles = GfxSheet::decode_8x8x4_packed_msb(&tile_rom);
    let sprites = GfxSheet::decode_16x16x4_packed_msb(&sprite_rom);
    // Version H (`sbasketh`) uses an unprotected MC6809E; versions I/G/E use Konami-1.
    let encrypted = !rom_set.desc.shortname.eq_ignore_ascii_case("sbasketh");

    let mut drv = SbasketbDriver {
        desc: rom_set.desc,
        config: *config,
        encrypted,
        main_rom,
        audio_rom,
        vlm_rom,
        tiles,
        sprites,
        palette,
        char_clut,
        sprite_clut,
        main_cpu: Konami1Cpu::new(encrypted, 0x0000),
        audio_cpu: crate::z80::power_on(),
        sn: Sn76489::new(SnKind::Ti),
        sn_clock_pos: 0,
        sn_latch: 0,
        vlm: Vlm5030::new(SBASKETB_AUDIO_CLOCK),
        dac_val: 0x80,
        dac_dc: DcBlocker::new(),
        ram: [0; 0x1000],
        colorram: [0; 0x400],
        videoram: [0; 0x400],
        spriteram: [0; 0x200],
        extra_ram: [0; 0x200],
        audio_ram: [0; 0x400],
        scroll: 0,
        palettebank: 0,
        flipscreen: false,
        spriteram_select: false,
        irq_mask: false,
        main_hold_irq: false,
        clear_main_irq: false,
        z80_irq_pending: false,
        soundlatch: 0,
        main_cyc_acc: 0,
        z80_cyc_acc: 0,
        sn_clk_acc: 0,
        sample_frac: 0.0,
        fb: Framebuffer::new(SBASKETB_WIDTH, SBASKETB_HEIGHT),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        dac_vlm_buf: Vec::with_capacity(1024),
    };
    drv.reset();
    Ok(Box::new(drv))
}

impl SbasketbDriver {
    fn render_video(&mut self) {
        let scroll = usize::from(self.scroll);
        let flip = self.flipscreen;

        // 1. Background tilemap (columns 0..6 fixed scoreboard, columns 6..32 scrolled vertically)
        for fy in 0..SBASKETB_HEIGHT as usize {
            let my = fy + 16;
            let uy = if flip { 255 - my } else { my };
            for mx in 0..SBASKETB_WIDTH as usize {
                let ux = if flip { 255 - mx } else { mx };
                let col = ux >> 3;
                let fine_x = ux & 7;
                let col_scroll = if col < 6 { 0 } else { scroll };
                let src_y = (uy + col_scroll) & 0xFF;
                let idx = (src_y >> 3) * 32 + col;
                let attr = self.colorram[idx];
                let code = usize::from(self.videoram[idx]) + (usize::from(attr & 0x20) << 3);
                let clut_base = usize::from(attr & 0x0F) << 4;
                let tx = if (attr & 0x40) != 0 { 7 - fine_x } else { fine_x };
                let ty = if (attr & 0x80) != 0 { 7 - (src_y & 7) } else { src_y & 7 };
                let pen = usize::from(self.tiles.pixel(code, tx, ty));
                let pal_idx = usize::from(self.char_clut[clut_base + pen]);
                plot_pixel(&mut self.fb, mx as i32, fy as i32, self.palette.get(pal_idx));
            }
        }

        // 2. Sprites (64 entries from selected 256-byte bank)
        let base = if self.spriteram_select { 0x100 } else { 0x000 };
        let pal_bank = usize::from(self.palettebank & 0x0F) << 4;
        for i in 0..64 {
            let offs = base + i * 4;
            let mut sx = i32::from(self.spriteram[offs + 2]);
            let mut sy = i32::from(self.spriteram[offs + 3]);
            if sx == 0 && sy == 0 {
                continue;
            }
            let attr = self.spriteram[offs + 1];
            let code = usize::from(self.spriteram[offs]) | (usize::from(attr & 0x20) << 3);
            let clut_base = usize::from(attr & 0x0F) << 4;
            let mut flipx = (attr & 0x40) != 0;
            let mut flipy = (attr & 0x80) != 0;
            if flip {
                sx = 240 - sx;
                sy = 240 - sy;
                flipx = !flipx;
                flipy = !flipy;
            }
            for py in 0..16 {
                let fy = sy + py as i32 - 16;
                if !(0..SBASKETB_HEIGHT as i32).contains(&fy) {
                    continue;
                }
                let ty = if flipy { 15 - py } else { py };
                for px in 0..16 {
                    let fx = sx + px as i32;
                    if !(0..SBASKETB_WIDTH as i32).contains(&fx) {
                        continue;
                    }
                    let tx = if flipx { 15 - px } else { px };
                    let pen = usize::from(self.sprites.pixel(code, tx, ty));
                    if pen != 0 {
                        let pal_idx = pal_bank | usize::from(self.sprite_clut[clut_base + pen]);
                        plot_pixel(&mut self.fb, fx, fy, self.palette.get(pal_idx));
                    }
                }
            }
        }
    }
}

impl ArcadeDriver for SbasketbDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        let cpu = if self.encrypted { "Konami-1" } else { "MC6809E" };
        format!("{cpu} @ 1.54 MHz, Z80 @ 3.58 MHz, SN76489A + VLM5030 + 8-bit DAC")
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let system = konami_system_port(input);
        let p1 = konami_player_port(input, 0, 3, false);
        let p2 = konami_player_port(input, 1, 3, false);
        let dsw1 = if self.config.free_play { 0x00 } else { 0xFF };
        let dsw2 = apply_difficulty_dsw(0x60, self.config.difficulty);

        let sample_count = samples_for_frame(SBASKETB_REFRESH_HZ, &mut self.sample_frac);
        let vblank_sample = (sample_count * 240) / 256;
        let main_hz = u64::from(scale_cycles(SBASKETB_MAIN_CLOCK, self.config.cpu_speed_percent));
        let sr = u64::from(DEFAULT_SAMPLE_RATE);

        self.dac_vlm_buf.clear();
        for s in 0..sample_count {
            if s == vblank_sample && self.irq_mask {
                self.main_hold_irq = true;
            }

            // Step Main CPU
            self.main_cyc_acc += main_hz;
            let main_step = (self.main_cyc_acc / sr) as u32;
            self.main_cyc_acc %= sr;
            if main_step > 0 {
                let mut bus = SbasketbMainBus {
                    main_rom: &self.main_rom,
                    ram: &mut self.ram,
                    colorram: &mut self.colorram,
                    videoram: &mut self.videoram,
                    spriteram: &mut self.spriteram,
                    extra_ram: &mut self.extra_ram,
                    scroll: &mut self.scroll,
                    palettebank: &mut self.palettebank,
                    flipscreen: &mut self.flipscreen,
                    spriteram_select: &mut self.spriteram_select,
                    irq_mask: &mut self.irq_mask,
                    clear_main_irq: &mut self.clear_main_irq,
                    z80_irq_pending: &mut self.z80_irq_pending,
                    soundlatch: &mut self.soundlatch,
                    system,
                    p1,
                    p2,
                    dsw1,
                    dsw2,
                };
                let mut done = 0u32;
                let mut dummy_firq = false;
                while done < main_step {
                    done = done.saturating_add(step_m6809_hold(
                        &mut self.main_cpu,
                        &mut bus,
                        &mut self.main_hold_irq,
                        &mut dummy_firq,
                    ));
                    if *bus.clear_main_irq {
                        *bus.clear_main_irq = false;
                        self.main_hold_irq = false;
                        self.main_cpu.set_irq(false);
                    }
                }
            }

            // Step SN76489 clock & Audio Z80
            self.sn_clk_acc += u64::from(SBASKETB_SN_CLOCK);
            let sn_step = self.sn_clk_acc / sr;
            self.sn_clk_acc %= sr;
            self.sn_clock_pos = self.sn_clock_pos.saturating_add(sn_step);

            self.z80_cyc_acc += u64::from(SBASKETB_AUDIO_CLOCK);
            let z80_step = self.z80_cyc_acc / sr;
            self.z80_cyc_acc %= sr;
            if z80_step > 0 {
                let target = self.audio_cpu.cycles().saturating_add(z80_step);
                let mut abus = SbasketbAudioBus {
                    audio_rom: &self.audio_rom,
                    vlm_rom: &self.vlm_rom,
                    audio_ram: &mut self.audio_ram,
                    sn: &mut self.sn,
                    sn_clock_pos: self.sn_clock_pos,
                    sn_latch: &mut self.sn_latch,
                    vlm: &mut self.vlm,
                    dac_val: &mut self.dac_val,
                    soundlatch: self.soundlatch,
                    irq_pending: &mut self.z80_irq_pending,
                };
                self.audio_cpu.run(&mut abus, target);
            }

            let vlm_sample = if !self.vlm_rom.is_empty() {
                self.vlm.step_output_sample(&self.vlm_rom, DEFAULT_SAMPLE_RATE)
            } else {
                0
            };
            if render_audio {
                let dac_ac =
                    self.dac_dc.step((f32::from(self.dac_val) - 128.0) * route(0.40, DAC) as f32);
                self.dac_vlm_buf.push(half(dac_ac as i32 + i32::from(vlm_sample)));
            }
        }

        if render_video {
            self.render_video();
        }
        self.sn.run_to(self.sn_clock_pos);
        if render_audio {
            self.mixer.begin_frame(sample_count);
            self.mixer.mix_resampled_stereo(self.sn.samples(), route(1.0, SN76489));
            self.mixer.mix_mono(&self.dac_vlm_buf, DOUBLE);
            let _ = self.mixer.finish_frame(false);
        } else {
            self.mixer.begin_frame(0);
            let _ = self.mixer.finish_frame(false);
        }
        self.sn.clear();
    }

    fn reset(&mut self) {
        self.ram.fill(0);
        self.colorram.fill(0);
        self.videoram.fill(0);
        self.spriteram.fill(0);
        self.extra_ram.fill(0);
        self.audio_ram.fill(0);
        self.scroll = 0;
        self.palettebank = 0;
        self.flipscreen = false;
        self.spriteram_select = false;
        self.irq_mask = false;
        self.main_hold_irq = false;
        self.clear_main_irq = false;
        self.z80_irq_pending = false;
        self.soundlatch = 0;
        self.sn = Sn76489::new(SnKind::Ti);
        self.sn_clock_pos = 0;
        self.sn_latch = 0;
        self.vlm.reset();
        self.dac_val = 0x80;
        self.dac_dc.reset();
        self.main_cyc_acc = 0;
        self.z80_cyc_acc = 0;
        self.sn_clk_acc = 0;
        self.sample_frac = 0.0;
        self.mixer.reset();

        self.main_cpu = Konami1Cpu::new(self.encrypted, 0x0000);
        let mut bus = SbasketbMainBus {
            main_rom: &self.main_rom,
            ram: &mut self.ram,
            colorram: &mut self.colorram,
            videoram: &mut self.videoram,
            spriteram: &mut self.spriteram,
            extra_ram: &mut self.extra_ram,
            scroll: &mut self.scroll,
            palettebank: &mut self.palettebank,
            flipscreen: &mut self.flipscreen,
            spriteram_select: &mut self.spriteram_select,
            irq_mask: &mut self.irq_mask,
            clear_main_irq: &mut self.clear_main_irq,
            z80_irq_pending: &mut self.z80_irq_pending,
            soundlatch: &mut self.soundlatch,
            system: 0xFF,
            p1: 0xFF,
            p2: 0xFF,
            dsw1: 0xFF,
            dsw2: 0x60,
        };
        self.main_cpu.reset(&mut bus);
        self.audio_cpu.reset();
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
        io.section(*b"SBKB", 1, |io, _| {
            self.main_cpu.state(io);
            self.audio_cpu.state(io);
            self.sn.state(io);
            self.sn_clock_pos.state(io);
            self.sn_latch.state(io);
            self.vlm.state(io);
            self.dac_val.state(io);
            self.dac_dc.state(io);
            self.ram.state(io);
            self.colorram.state(io);
            self.videoram.state(io);
            self.spriteram.state(io);
            self.extra_ram.state(io);
            self.audio_ram.state(io);
            self.scroll.state(io);
            self.palettebank.state(io);
            self.flipscreen.state(io);
            self.spriteram_select.state(io);
            self.irq_mask.state(io);
            self.main_hold_irq.state(io);
            self.clear_main_irq.state(io);
            self.z80_irq_pending.state(io);
            self.soundlatch.state(io);
            self.main_cyc_acc.state(io);
            self.z80_cyc_acc.state(io);
            self.sn_clk_acc.state(io);
            self.sample_frac.state(io);
            self.mixer.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.ram)
    }
}
